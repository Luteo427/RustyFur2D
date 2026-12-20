# Записи 1220001–1221000

[По модулям](README.md) · [Предыдущий том](symbols-1220.md) · [Следующий том](symbols-1222.md)

<a id="sym-1220001"></a>

## TRangeBound::IsClosed

Source/Runtime/Core/Public/Math/RangeBound.h, строка 130 · function

```
UE_FORCEINLINE_HINT bool TRangeBound::IsClosed() const
```

AST · строки 130–133

```
132 Возвращает (Type != ERangeBoundTypes::Open)
```

<a id="sym-1220002"></a>

## TRangeBound::IsExclusive

Source/Runtime/Core/Public/Math/RangeBound.h, строка 140 · function

```
UE_FORCEINLINE_HINT bool TRangeBound::IsExclusive() const
```

AST · строки 140–143

```
142 Возвращает (Type == ERangeBoundTypes::Exclusive)
```

<a id="sym-1220003"></a>

## TRangeBound::IsInclusive

Source/Runtime/Core/Public/Math/RangeBound.h, строка 150 · function

```
UE_FORCEINLINE_HINT bool TRangeBound::IsInclusive() const
```

AST · строки 150–153

```
152 Возвращает (Type == ERangeBoundTypes::Inclusive)
```

<a id="sym-1220004"></a>

## TRangeBound::IsOpen

Source/Runtime/Core/Public/Math/RangeBound.h, строка 160 · function

```
UE_FORCEINLINE_HINT bool TRangeBound::IsOpen() const
```

AST · строки 160–163

```
162 Возвращает (Type == ERangeBoundTypes::Open)
```

<a id="sym-1220005"></a>

## operator <<

Source/Runtime/Core/Public/Math/RangeBound.h, строка 174 · function

```
class:FArchive & operator <<(class FArchive & Ar,TRangeBound & Bound)
```

Границы Ctags · строки 174–177

```
176 Возвращает Ar << (uint8&)Bound.Type << Bound.Value
```

<a id="sym-1220006"></a>

## GetTypeHash

Source/Runtime/Core/Public/Math/RangeBound.h, строка 185 · function

```
uint32 GetTypeHash(const TRangeBound & Bound)
```

AST · строки 185–188

```
187 Возвращает (GetTypeHash((uint8)Bound.Type) + 23 * GetTypeHash(Bound.Value))
```

<a id="sym-1220007"></a>

## TRangeBound::Exclusive

Source/Runtime/Core/Public/Math/RangeBound.h, строка 198 · function

```
TRangeBound TRangeBound::Exclusive(ElementValueOrConstRef Value)
```

AST · строки 198–206

```
200 Объявляет — TRangeBound Result;
202 Записывает в Result.Type значение ERangeBoundTypes::Exclusive
203 Записывает в Result.Value значение Value
205 Возвращает Result
```

<a id="sym-1220008"></a>

## TRangeBound::Inclusive

Source/Runtime/Core/Public/Math/RangeBound.h, строка 214 · function

```
TRangeBound TRangeBound::Inclusive(ElementValueOrConstRef Value)
```

AST · строки 214–222

```
216 Объявляет — TRangeBound Result;
218 Записывает в Result.Type значение ERangeBoundTypes::Inclusive
219 Записывает в Result.Value значение Value
221 Возвращает Result
```

<a id="sym-1220009"></a>

## TRangeBound::Open

Source/Runtime/Core/Public/Math/RangeBound.h, строка 229 · function

```
TRangeBound TRangeBound::Open()
```

AST · строки 229–236

```
231 Объявляет — TRangeBound Result;
233 Записывает в Result.Type значение ERangeBoundTypes::Open
235 Возвращает Result
```

<a id="sym-1220010"></a>

## TRangeBound::FlipInclusion

Source/Runtime/Core/Public/Math/RangeBound.h, строка 247 · function

```
TRangeBound TRangeBound::FlipInclusion(const TRangeBound & Bound)
```

AST · строки 247–260

```
249 Если (Bound.IsExclusive())
251   Возвращает Inclusive(Bound.Value)
254 Если (Bound.IsInclusive())
256   Возвращает Exclusive(Bound.Value)
259 Возвращает Bound
```

<a id="sym-1220011"></a>

## TRangeBound::MaxLower

Source/Runtime/Core/Public/Math/RangeBound.h, строка 269 · function

```
const TRangeBound & TRangeBound::MaxLower(const TRangeBound & A,const TRangeBound & B)
```

Границы Ctags · строки 269–278

```
271 Если (A.IsOpen())
271   Возвращает B
272 Если (B.IsOpen())
272   Возвращает A
273 Если (A.Value > B.Value)
273   Возвращает A
274 Если (B.Value > A.Value)
274   Возвращает B
275 Если (A.IsExclusive())
275   Возвращает A
277 Возвращает B
```

<a id="sym-1220012"></a>

## TRangeBound::MaxUpper

Source/Runtime/Core/Public/Math/RangeBound.h, строка 287 · function

```
const TRangeBound & TRangeBound::MaxUpper(const TRangeBound & A,const TRangeBound & B)
```

Границы Ctags · строки 287–296

```
289 Если (A.IsOpen())
289   Возвращает A
290 Если (B.IsOpen())
290   Возвращает B
291 Если (A.Value > B.Value)
291   Возвращает A
292 Если (B.Value > A.Value)
292   Возвращает B
293 Если (A.IsInclusive())
293   Возвращает A
295 Возвращает B
```

<a id="sym-1220013"></a>

## TRangeBound::MinLower

Source/Runtime/Core/Public/Math/RangeBound.h, строка 305 · function

```
const TRangeBound & TRangeBound::MinLower(const TRangeBound & A,const TRangeBound & B)
```

Границы Ctags · строки 305–314

```
307 Если (A.IsOpen())
307   Возвращает A
308 Если (B.IsOpen())
308   Возвращает B
309 Если (A.Value < B.Value)
309   Возвращает A
310 Если (B.Value < A.Value)
310   Возвращает B
311 Если (A.IsInclusive())
311   Возвращает A
313 Возвращает B
```

<a id="sym-1220014"></a>

## TRangeBound::MinUpper

Source/Runtime/Core/Public/Math/RangeBound.h, строка 323 · function

```
const TRangeBound & TRangeBound::MinUpper(const TRangeBound & A,const TRangeBound & B)
```

Границы Ctags · строки 323–332

```
325 Если (A.IsOpen())
325   Возвращает B
326 Если (B.IsOpen())
326   Возвращает A
327 Если (A.Value < B.Value)
327   Возвращает A
328 Если (B.Value < A.Value)
328   Возвращает B
329 Если (A.IsExclusive())
329   Возвращает A
331 Возвращает B
```

<a id="sym-1220015"></a>

## TRangeSet::TRangeSet

Source/Runtime/Core/Public/Math/RangeSet.h, строка 27 · function

```
TRangeSet::TRangeSet()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1220016"></a>

## TRangeSet::~TRangeSet

Source/Runtime/Core/Public/Math/RangeSet.h, строка 30 · prototype

```
TRangeSet::~TRangeSet()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1220017"></a>

## TRangeSet::Add

Source/Runtime/Core/Public/Math/RangeSet.h, строка 42 · function

```
void TRangeSet::Add(RangeType Range)
```

AST · строки 42–60

```
44 Цикл — for (int32 Index = 0; Index < Ranges.Num(); ++Index)
46   Объявляет — const RangeType& Current = Ranges[Index];
48   Если (Current.Adjoins(Range) || Current.Overlaps(Range))
50     Записывает в Range значение RangeType( BoundsType::MinLower(Current.GetLowerBound(), Range.GetLowerBound()), BoundsType::MaxUpper(Current.GetUpperBound(), Range.GetUpperBound()) )
55     Вызывает Ranges.RemoveAtSwap(Index--)
59 Вызывает Ranges.Add(Range)
```

<a id="sym-1220018"></a>

## TRangeSet::Merge

Source/Runtime/Core/Public/Math/RangeSet.h, строка 67 · function

```
void TRangeSet::Merge(const TRangeSet & Other)
```

AST · строки 67–73

```
69 Цикл — for (typename TArray<RangeType>::TConstIterator It(Other.Ranges); It; ++It)
71   Вызывает Add(*It)
```

<a id="sym-1220019"></a>

## TRangeSet::Empty

Source/Runtime/Core/Public/Math/RangeSet.h, строка 106 · function

```
void TRangeSet::Empty()
```

Передаёт управление Ranges.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает Ranges.Empty()
```

<a id="sym-1220020"></a>

## TRangeSet::Contains

Source/Runtime/Core/Public/Math/RangeSet.h, строка 119 · function

```
bool TRangeSet::Contains(ElementValueOrConstRef Element) const
```

AST · строки 119–130

```
121 Цикл — for (typename TArray<RangeType>::TConstIterator It(Ranges); It; ++It)
123   Если (It->Contains(Element))
125     Возвращает true
129 Возвращает false
```

<a id="sym-1220021"></a>

## TRangeSet::Contains

Source/Runtime/Core/Public/Math/RangeSet.h, строка 138 · function

```
bool TRangeSet::Contains(const RangeType & Range) const
```

AST · строки 138–149

```
140 Цикл — for (typename TArray<RangeType>::TConstIterator It(Ranges); It; ++It)
142   Если (It->Contains(Range))
144     Возвращает true
148 Возвращает false
```

<a id="sym-1220022"></a>

## TRangeSet::GetMinBound

Source/Runtime/Core/Public/Math/RangeSet.h, строка 157 · function

```
BoundsType TRangeSet::GetMinBound() const
```

AST · строки 157–171

```
159 Объявляет — BoundsType Result;
161 Если (Ranges.Num())
163   Записывает в Result значение Ranges[0].GetLowerBound()
164   Цикл — for (int32 i = 1; i < Ranges.Num(); i++)
166     Записывает в Result значение BoundsType::MinLower(Result, Ranges[i].GetLowerBound())
170 Возвращает Result
```

<a id="sym-1220023"></a>

## TRangeSet::GetMinBoundValue

Source/Runtime/Core/Public/Math/RangeSet.h, строка 181 · function

```
ElementType TRangeSet::GetMinBoundValue() const
```

AST · строки 181–184

```
183 Возвращает GetMinBound().GetValue()
```

<a id="sym-1220024"></a>

## TRangeSet::GetMaxBound

Source/Runtime/Core/Public/Math/RangeSet.h, строка 192 · function

```
BoundsType TRangeSet::GetMaxBound() const
```

AST · строки 192–206

```
194 Объявляет — BoundsType Result;
196 Если (Ranges.Num())
198   Записывает в Result значение Ranges[0].GetUpperBound()
199   Цикл — for (int32 i = 1; i < Ranges.Num(); i++)
201     Записывает в Result значение BoundsType::MaxUpper(Result, Ranges[i].GetUpperBound())
205 Возвращает Result
```

<a id="sym-1220025"></a>

## TRangeSet::GetMaxBoundValue

Source/Runtime/Core/Public/Math/RangeSet.h, строка 216 · function

```
ElementType TRangeSet::GetMaxBoundValue() const
```

AST · строки 216–219

```
218 Возвращает GetMaxBound().GetValue()
```

<a id="sym-1220026"></a>

## TRangeSet::GetRanges

Source/Runtime/Core/Public/Math/RangeSet.h, строка 229 · function

```
const void TRangeSet::GetRanges(TArray<RangeType,Allocator> & OutRanges) const
```

Выполняет присваивание OutRanges из Ranges. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в OutRanges значение Ranges
```

<a id="sym-1220027"></a>

## TRangeSet::HasMinBound

Source/Runtime/Core/Public/Math/RangeSet.h, строка 240 · function

```
bool TRangeSet::HasMinBound() const
```

AST · строки 240–243

```
242 Возвращает GetMinBound().IsClosed()
```

<a id="sym-1220028"></a>

## TRangeSet::HasMaxBound

Source/Runtime/Core/Public/Math/RangeSet.h, строка 251 · function

```
bool TRangeSet::HasMaxBound() const
```

AST · строки 251–254

```
253 Возвращает GetMaxBound().IsClosed()
```

<a id="sym-1220029"></a>

## TRangeSet::IsEmpty

Source/Runtime/Core/Public/Math/RangeSet.h, строка 261 · function

```
bool TRangeSet::IsEmpty() const
```

AST · строки 261–264

```
263 Возвращает (Ranges.Num() == 0)
```

<a id="sym-1220030"></a>

## TRangeSet::Overlaps

Source/Runtime/Core/Public/Math/RangeSet.h, строка 272 · function

```
bool TRangeSet::Overlaps(const RangeType & Range) const
```

AST · строки 272–283

```
274 Цикл — for (typename TArray<RangeType>::TConstIterator It(Ranges); It; ++It)
276   Если (It->Overlaps(Range))
278     Возвращает true
282 Возвращает false
```

<a id="sym-1220031"></a>

## TRangeSet::Overlaps

Source/Runtime/Core/Public/Math/RangeSet.h, строка 293 · function

```
bool TRangeSet::Overlaps(const TRangeSet & Other) const
```

AST · строки 293–304

```
295 Цикл — for (typename TArray<RangeType>::TConstIterator It(Other.Ranges); It; ++It)
297   Если (Overlaps(*It))
299     Возвращает true
303 Возвращает false
```

<a id="sym-1220032"></a>

## operator <<

Source/Runtime/Core/Public/Math/RangeSet.h, строка 315 · function

```
class:FArchive & operator <<(class FArchive & Ar,TRangeSet & RangeSet)
```

Границы Ctags · строки 315–318

```
317 Возвращает Ar << RangeSet.Ranges
```

<a id="sym-1220033"></a>

## UE::Math::TRay::TRay

Source/Runtime/Core/Public/Math/Ray.h, строка 32 · function

```
UE::Math::TRay::TRay()
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Init()
```

<a id="sym-1220034"></a>

## UE::Math::TRay::TRay

Source/Runtime/Core/Public/Math/Ray.h, строка 41 · function

```
UE::Math::TRay::TRay(EForceInit)
```

Передаёт управление Init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает Init()
```

<a id="sym-1220035"></a>

## UE::Math::TRay::TRay

Source/Runtime/Core/Public/Math/Ray.h, строка 54 · function

```
UE::Math::TRay::TRay(const TVector<T> & Origin,const TVector<T> & Direction,bool bDirectionIsNormalized=false)
```

AST · строки 54–62

```
56 Записывает в this->Origin значение Origin
57 Записывает в this->Direction значение Direction
58 Если (bDirectionIsNormalized == false)
60   Вызывает this->Direction.Normalize()
```

<a id="sym-1220036"></a>

## UE::Math::TRay::Init

Source/Runtime/Core/Public/Math/Ray.h, строка 68 · function

```
void UE::Math::TRay::Init()
```

AST · строки 68–72

```
70 Записывает в Origin значение TVector<T>::ZeroVector
71 Записывает в Direction значение TVector<T>(0, 0, 1)
```

<a id="sym-1220037"></a>

## UE::Math::TRay::operator ==

Source/Runtime/Core/Public/Math/Ray.h, строка 80 · function

```
bool UE::Math::TRay::operator ==(const TRay<T> & Other) const
```

AST · строки 80–83

```
82 Возвращает (Origin == Other.Origin) && (Direction == Other.Direction)
```

<a id="sym-1220038"></a>

## UE::Math::TRay::operator !=

Source/Runtime/Core/Public/Math/Ray.h, строка 91 · function

```
bool UE::Math::TRay::operator !=(const TRay<T> & Other) const
```

AST · строки 91–94

```
93 Возвращает !(*this == Other)
```

<a id="sym-1220039"></a>

## UE::Math::TRay::PointAt

Source/Runtime/Core/Public/Math/Ray.h, строка 105 · function

```
TVector<T> UE::Math::TRay::PointAt(T RayParameter) const
```

AST · строки 105–108

```
107 Возвращает Origin + RayParameter * Direction
```

<a id="sym-1220040"></a>

## UE::Math::TRay::GetParameter

Source/Runtime/Core/Public/Math/Ray.h, строка 116 · function

```
T UE::Math::TRay::GetParameter(const TVector<T> & Point) const
```

AST · строки 116–119

```
118 Возвращает TVector<T>::DotProduct((Point - Origin), Direction)
```

<a id="sym-1220041"></a>

## UE::Math::TRay::DistSquared

Source/Runtime/Core/Public/Math/Ray.h, строка 127 · function

```
T UE::Math::TRay::DistSquared(const TVector<T> & Point) const
```

AST · строки 127–139

```
129 Объявляет — T RayParameter = TVector<T>::DotProduct((Point - Origin), Direction);
130 Если (RayParameter < 0)
132   Возвращает TVector<T>::DistSquared(Origin, Point)
134 Иначе
136   Объявляет — TVector<T> ProjectionPt = Origin + RayParameter * Direction;
137   Возвращает TVector<T>::DistSquared(ProjectionPt, Point)
```

<a id="sym-1220042"></a>

## UE::Math::TRay::Dist

Source/Runtime/Core/Public/Math/Ray.h, строка 147 · function

```
T UE::Math::TRay::Dist(const TVector<T> & Point) const
```

AST · строки 147–150

```
149 Возвращает FMath::Sqrt(DistSquared(Point))
```

<a id="sym-1220043"></a>

## UE::Math::TRay::ClosestPoint

Source/Runtime/Core/Public/Math/Ray.h, строка 157 · function

```
TVector<T> UE::Math::TRay::ClosestPoint(const TVector<T> & Point) const
```

AST · строки 157–168

```
159 Объявляет — T RayParameter = TVector<T>::DotProduct((Point - Origin), Direction);
160 Если (RayParameter < 0)
162   Возвращает Origin
164 Иначе
166   Возвращает Origin + RayParameter * Direction
```

<a id="sym-1220044"></a>

## UE::Math::TRay::ToString

Source/Runtime/Core/Public/Math/Ray.h, строка 179 · function

```
FString UE::Math::TRay::ToString() const
```

AST · строки 179–182

```
181 Возвращает FString::Printf(TEXT("Origin=(%s), Direction=(%s)"), *Origin.ToString(), *Direction.ToString())
```

<a id="sym-1220045"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Ray.h, строка 192 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TRay<T> & Ray)
```

Границы Ctags · строки 192–195

```
194 Возвращает Ar << Ray.Origin << Ray.Direction
```

<a id="sym-1220046"></a>

## UE::Math::TRay::Serialize

Source/Runtime/Core/Public/Math/Ray.h, строка 198 · function

```
bool UE::Math::TRay::Serialize(FArchive & Ar)
```

AST · строки 198–202

```
200 Операция — Ar << *this
201 Возвращает true
```

<a id="sym-1220047"></a>

## UE::Math::TRay::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Ray.h, строка 204 · function

```
bool UE::Math::TRay::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 204–219

```
206 Если (std::is_same_v<T, float>)
208   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Ray, Ray3f, Ray3d)
210 Иначе
210   Если (std::is_same_v<T, double>)
212     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Ray, Ray3d, Ray3f)
214   Иначе
216     Операция — static_assert(sizeof(T) == 0, "Unimplemented");
217     Возвращает false
```

<a id="sym-1220048"></a>

## UE::Math::TRay::TRay

Source/Runtime/Core/Public/Math/Ray.h, строка 223 · function

```
UE::Math::TRay::TRay(const TRay<FArg> & From)
```

AST · строки 223–226

```
224 Инициализирует — : TRay<T>(TVector<T>(From.Origin), TVector<T>(From.Direction), true)
225 Пустое тело функции.
```

<a id="sym-1220049"></a>

## UE::Math::TRotationAboutPointMatrix::TRotationAboutPointMatrix

Source/Runtime/Core/Public/Math/RotationAboutPointMatrix.h, строка 28 · prototype

```
UE::Math::TRotationAboutPointMatrix::TRotationAboutPointMatrix(const TRotator<T> & Rot,const TVector<T> & Origin)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220053)

Комментарий исходника

```
Constructor.

@param Rot rotation
@param Origin about which to rotate.
```

<a id="sym-1220050"></a>

## UE::Math::TRotationAboutPointMatrix::TRotationAboutPointMatrix

Source/Runtime/Core/Public/Math/RotationAboutPointMatrix.h, строка 32 · function

```
UE::Math::TRotationAboutPointMatrix::TRotationAboutPointMatrix(const TRotationAboutPointMatrix<FArg> & From)
```

AST · строки 32–35

```
33 Инициализирует — : TRotationTranslationMatrix<T>(From)
34 Пустое тело функции.
```

<a id="sym-1220051"></a>

## UE::Math::TRotationAboutPointMatrix::Make

Source/Runtime/Core/Public/Math/RotationAboutPointMatrix.h, строка 38 · function

```
TMatrix<T> UE::Math::TRotationAboutPointMatrix::Make(const TRotator<T> & Rot,const TVector<T> & Origin)
```

Возвращает результат TRotationAboutPointMatrix с аргументами Rot, Origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает TRotationAboutPointMatrix(Rot, Origin)
```

<a id="sym-1220052"></a>

## UE::Math::TRotationAboutPointMatrix::Make

Source/Runtime/Core/Public/Math/RotationAboutPointMatrix.h, строка 44 · function

```
TMatrix<T> UE::Math::TRotationAboutPointMatrix::Make(const TQuat<T> & Rot,const TVector<T> & Origin)
```

AST · строки 44–47

```
46 Возвращает TRotationAboutPointMatrix(Rot.Rotator(), Origin)
```

<a id="sym-1220053"></a>

## UE::Math::TRotationAboutPointMatrix::TRotationAboutPointMatrix

Source/Runtime/Core/Public/Math/RotationAboutPointMatrix.h, строка 51 · function

```
UE::Math::TRotationAboutPointMatrix::TRotationAboutPointMatrix(const TRotator<T> & Rot,const TVector<T> & Origin)
```

AST · строки 51–63

```
52 Инициализирует — : TRotationTranslationMatrix<T>(Rot, Origin)
56 Объявляет — TVector<T> XAxis(M[0][0], M[1][0], M[2][0]);
57 Объявляет — TVector<T> YAxis(M[0][1], M[1][1], M[2][1]);
58 Объявляет — TVector<T> ZAxis(M[0][2], M[1][2], M[2][2]);
60 Обновляет M[3][0] операцией -= с XAxis | Origin
61 Обновляет M[3][1] операцией -= с YAxis | Origin
62 Обновляет M[3][2] операцией -= с ZAxis | Origin
```

<a id="sym-1220054"></a>

## UE::Math::TRotationMatrix::TRotationMatrix

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 28 · function

```
UE::Math::TRotationMatrix::TRotationMatrix(const TRotator<T> & Rot)
```

AST · строки 28–30

```
29 Инициализирует — : TRotationTranslationMatrix<T>(Rot, TVector<T>::ZeroVector)
30 Пустое тело функции.
```

<a id="sym-1220055"></a>

## UE::Math::TRotationMatrix::Make

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 33 · function

```
TMatrix<T> UE::Math::TRotationMatrix::Make(TRotator<T> const & Rot)
```

Возвращает результат TRotationMatrix с аргументами Rot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TRotationMatrix(Rot)
```

<a id="sym-1220056"></a>

## UE::Math::TRotationMatrix::Make

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 39 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::Make(TQuat<T> const & Rot)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220066)

Комментарий исходника

```
Matrix factory. Return an TMatrix<T> so we don't have type conversion issues in expressions.
```

<a id="sym-1220057"></a>

## UE::Math::TRotationMatrix::MakeFromX

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 42 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromX(TVector<T> const & XAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220067)

Комментарий исходника

```
Builds a rotation matrix given only a XAxis. Y and Z are unspecified but will be orthonormal. XAxis need not be normalized.
```

<a id="sym-1220058"></a>

## UE::Math::TRotationMatrix::MakeFromY

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 45 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromY(TVector<T> const & YAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220068)

Комментарий исходника

```
Builds a rotation matrix given only a YAxis. X and Z are unspecified but will be orthonormal. YAxis need not be normalized.
```

<a id="sym-1220059"></a>

## UE::Math::TRotationMatrix::MakeFromZ

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 48 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromZ(TVector<T> const & ZAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220069)

Комментарий исходника

```
Builds a rotation matrix given only a ZAxis. X and Y are unspecified but will be orthonormal. ZAxis need not be normalized.
```

<a id="sym-1220060"></a>

## UE::Math::TRotationMatrix::MakeFromXY

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 51 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromXY(TVector<T> const & XAxis,TVector<T> const & YAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220070)

Комментарий исходника

```
Builds a matrix with given X and Y axes. X will remain fixed, Y may be changed minimally to enforce orthogonality. Z will be computed. Inputs need not be normalized.
```

<a id="sym-1220061"></a>

## UE::Math::TRotationMatrix::MakeFromXZ

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 54 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromXZ(TVector<T> const & XAxis,TVector<T> const & ZAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220071)

Комментарий исходника

```
Builds a matrix with given X and Z axes. X will remain fixed, Z may be changed minimally to enforce orthogonality. Y will be computed. Inputs need not be normalized.
```

<a id="sym-1220062"></a>

## UE::Math::TRotationMatrix::MakeFromYX

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 57 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromYX(TVector<T> const & YAxis,TVector<T> const & XAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220072)

Комментарий исходника

```
Builds a matrix with given Y and X axes. Y will remain fixed, X may be changed minimally to enforce orthogonality. Z will be computed. Inputs need not be normalized.
```

<a id="sym-1220063"></a>

## UE::Math::TRotationMatrix::MakeFromYZ

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 60 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromYZ(TVector<T> const & YAxis,TVector<T> const & ZAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220073)

Комментарий исходника

```
Builds a matrix with given Y and Z axes. Y will remain fixed, Z may be changed minimally to enforce orthogonality. X will be computed. Inputs need not be normalized.
```

<a id="sym-1220064"></a>

## UE::Math::TRotationMatrix::MakeFromZX

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 63 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromZX(TVector<T> const & ZAxis,TVector<T> const & XAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220074)

Комментарий исходника

```
Builds a matrix with given Z and X axes. Z will remain fixed, X may be changed minimally to enforce orthogonality. Y will be computed. Inputs need not be normalized.
```

<a id="sym-1220065"></a>

## UE::Math::TRotationMatrix::MakeFromZY

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 66 · prototype

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromZY(TVector<T> const & ZAxis,TVector<T> const & YAxis)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220075)

Комментарий исходника

```
Builds a matrix with given Z and Y axes. Z will remain fixed, Y may be changed minimally to enforce orthogonality. X will be computed. Inputs need not be normalized.
```

<a id="sym-1220066"></a>

## UE::Math::TRotationMatrix::Make

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 70 · function

```
TMatrix<T> UE::Math::TRotationMatrix::Make(TQuat<T> const & Rot)
```

AST · строки 70–73

```
72 Возвращает TQuatRotationTranslationMatrix<T>(Rot, TVector<T>::ZeroVector)
```

<a id="sym-1220067"></a>

## UE::Math::TRotationMatrix::MakeFromX

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 76 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromX(TVector<T> const & XAxis)
```

AST · строки 76–87

```
78 Объявляет — TVector<T> const NewX = XAxis.GetSafeNormal();
81 Объявляет — TVector<T> const UpVector = (FMath::Abs(NewX.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0);
83 Объявляет — const TVector<T> NewY = (UpVector ^ NewX).GetSafeNormal();
84 Объявляет — const TVector<T> NewZ = NewX ^ NewY;
86 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220068"></a>

## UE::Math::TRotationMatrix::MakeFromY

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 90 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromY(TVector<T> const & YAxis)
```

AST · строки 90–101

```
92 Объявляет — TVector<T> const NewY = YAxis.GetSafeNormal();
95 Объявляет — TVector<T> const UpVector = (FMath::Abs(NewY.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0);
97 Объявляет — const TVector<T> NewZ = (UpVector ^ NewY).GetSafeNormal();
98 Объявляет — const TVector<T> NewX = NewY ^ NewZ;
100 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220069"></a>

## UE::Math::TRotationMatrix::MakeFromZ

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 104 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromZ(TVector<T> const & ZAxis)
```

AST · строки 104–115

```
106 Объявляет — TVector<T> const NewZ = ZAxis.GetSafeNormal();
109 Объявляет — TVector<T> const UpVector = (FMath::Abs(NewZ.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0);
111 Объявляет — const TVector<T> NewX = (UpVector ^ NewZ).GetSafeNormal();
112 Объявляет — const TVector<T> NewY = NewZ ^ NewX;
114 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220070"></a>

## UE::Math::TRotationMatrix::MakeFromXY

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 118 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromXY(TVector<T> const & XAxis,TVector<T> const & YAxis)
```

AST · строки 118–134

```
120 Объявляет — TVector<T> NewX = XAxis.GetSafeNormal();
121 Объявляет — TVector<T> Norm = YAxis.GetSafeNormal();
124 Если (FMath::IsNearlyEqual(FMath::Abs(NewX | Norm), T(1.f)))
127   Записывает в Norm значение (FMath::Abs(NewX.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0)
130 Объявляет — const TVector<T> NewZ = (NewX ^ Norm).GetSafeNormal();
131 Объявляет — const TVector<T> NewY = NewZ ^ NewX;
133 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220071"></a>

## UE::Math::TRotationMatrix::MakeFromXZ

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 137 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromXZ(TVector<T> const & XAxis,TVector<T> const & ZAxis)
```

AST · строки 137–153

```
139 Объявляет — TVector<T> const NewX = XAxis.GetSafeNormal();
140 Объявляет — TVector<T> Norm = ZAxis.GetSafeNormal();
143 Если (FMath::IsNearlyEqual(FMath::Abs(NewX | Norm), T(1.f)))
146   Записывает в Norm значение (FMath::Abs(NewX.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0)
149 Объявляет — const TVector<T> NewY = (Norm ^ NewX).GetSafeNormal();
150 Объявляет — const TVector<T> NewZ = NewX ^ NewY;
152 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220072"></a>

## UE::Math::TRotationMatrix::MakeFromYX

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 156 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromYX(TVector<T> const & YAxis,TVector<T> const & XAxis)
```

AST · строки 156–172

```
158 Объявляет — TVector<T> const NewY = YAxis.GetSafeNormal();
159 Объявляет — TVector<T> Norm = XAxis.GetSafeNormal();
162 Если (FMath::IsNearlyEqual(FMath::Abs(NewY | Norm), T(1.f)))
165   Записывает в Norm значение (FMath::Abs(NewY.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0)
168 Объявляет — const TVector<T> NewZ = (Norm ^ NewY).GetSafeNormal();
169 Объявляет — const TVector<T> NewX = NewY ^ NewZ;
171 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220073"></a>

## UE::Math::TRotationMatrix::MakeFromYZ

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 175 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromYZ(TVector<T> const & YAxis,TVector<T> const & ZAxis)
```

AST · строки 175–191

```
177 Объявляет — TVector<T> const NewY = YAxis.GetSafeNormal();
178 Объявляет — TVector<T> Norm = ZAxis.GetSafeNormal();
181 Если (FMath::IsNearlyEqual(FMath::Abs(NewY | Norm), T(1.f)))
184   Записывает в Norm значение (FMath::Abs(NewY.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0)
187 Объявляет — const TVector<T> NewX = (NewY ^ Norm).GetSafeNormal();
188 Объявляет — const TVector<T> NewZ = NewX ^ NewY;
190 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220074"></a>

## UE::Math::TRotationMatrix::MakeFromZX

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 194 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromZX(TVector<T> const & ZAxis,TVector<T> const & XAxis)
```

AST · строки 194–210

```
196 Объявляет — TVector<T> const NewZ = ZAxis.GetSafeNormal();
197 Объявляет — TVector<T> Norm = XAxis.GetSafeNormal();
200 Если (FMath::IsNearlyEqual(FMath::Abs(NewZ | Norm), T(1.f)))
203   Записывает в Norm значение (FMath::Abs(NewZ.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0)
206 Объявляет — const TVector<T> NewY = (NewZ ^ Norm).GetSafeNormal();
207 Объявляет — const TVector<T> NewX = NewY ^ NewZ;
209 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220075"></a>

## UE::Math::TRotationMatrix::MakeFromZY

Source/Runtime/Core/Public/Math/RotationMatrix.h, строка 213 · function

```
TMatrix<T> UE::Math::TRotationMatrix::MakeFromZY(TVector<T> const & ZAxis,TVector<T> const & YAxis)
```

AST · строки 213–229

```
215 Объявляет — TVector<T> const NewZ = ZAxis.GetSafeNormal();
216 Объявляет — TVector<T> Norm = YAxis.GetSafeNormal();
219 Если (FMath::IsNearlyEqual(FMath::Abs(NewZ | Norm), T(1.f)))
222   Записывает в Norm значение (FMath::Abs(NewZ.Z) < (1.f - UE_KINDA_SMALL_NUMBER)) ? TVector<T>(0, 0, 1.f) : TVector<T>(1.f, 0, 0)
225 Объявляет — const TVector<T> NewX = (Norm ^ NewZ).GetSafeNormal();
226 Объявляет — const TVector<T> NewY = NewZ ^ NewX;
228 Возвращает TMatrix<T>(NewX, NewY, NewZ, TVector<T>::ZeroVector)
```

<a id="sym-1220076"></a>

## UE::Math::TRotationTranslationMatrix::TRotationTranslationMatrix

Source/Runtime/Core/Public/Math/RotationTranslationMatrix.h, строка 27 · prototype

```
UE::Math::TRotationTranslationMatrix::TRotationTranslationMatrix(const TRotator<T> & Rot,const TVector<T> & Origin)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220079)

Комментарий исходника

```
Constructor.

@param Rot rotation
@param Origin translation to apply
```

<a id="sym-1220077"></a>

## UE::Math::TRotationTranslationMatrix::TRotationTranslationMatrix

Source/Runtime/Core/Public/Math/RotationTranslationMatrix.h, строка 31 · function

```
UE::Math::TRotationTranslationMatrix::TRotationTranslationMatrix(const TRotationTranslationMatrix<FArg> & From)
```

AST · строки 31–34

```
32 Инициализирует — : TMatrix<T>(From)
33 Пустое тело функции.
```

<a id="sym-1220078"></a>

## UE::Math::TRotationTranslationMatrix::Make

Source/Runtime/Core/Public/Math/RotationTranslationMatrix.h, строка 37 · function

```
TMatrix<T> UE::Math::TRotationTranslationMatrix::Make(const TRotator<T> & Rot,const TVector<T> & Origin)
```

Возвращает результат TRotationTranslationMatrix с аргументами Rot, Origin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TRotationTranslationMatrix(Rot, Origin)
```

<a id="sym-1220079"></a>

## UE::Math::TRotationTranslationMatrix::TRotationTranslationMatrix

Source/Runtime/Core/Public/Math/RotationTranslationMatrix.h, строка 45 · function

```
UE::Math::TRotationTranslationMatrix::TRotationTranslationMatrix(const TRotator<T> & Rot,const TVector<T> & Origin)
```

AST · строки 45–91

```
47 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS && (!PLATFORM_CPU_ARM_FAMILY)
49   Объявляет — const TVectorRegisterType<T> Angles = MakeVectorRegister(Rot.Pitch, Rot.Yaw, Rot.Roll, 0.0f);
50   Объявляет — const TVectorRegisterType<T> HalfAngles = VectorMultiply(Angles, GlobalVectorConstants::DEG_TO_RAD);
52   Объявляет — union { TVectorRegisterType<T> v; T f[4]; } SinAngles, CosAngles;
53   Вызывает VectorSinCos(&SinAngles.v, &CosAngles.v, &HalfAngles)
55   Объявляет — const T SP = SinAngles.f[0];
56   Объявляет — const T SY = SinAngles.f[1];
57   Объявляет — const T SR = SinAngles.f[2];
58   Объявляет — const T CP = CosAngles.f[0];
59   Объявляет — const T CY = CosAngles.f[1];
60   Объявляет — const T CR = CosAngles.f[2];
62   Ветка препроцессора — #else
64     Объявляет — T SP, SY, SR;
65     Объявляет — T CP, CY, CR;
66     Вызывает FMath::SinCos(&SP, &CP, (T)FMath::DegreesToRadians(Rot.Pitch))
67     Вызывает FMath::SinCos(&SY, &CY, (T)FMath::DegreesToRadians(Rot.Yaw))
68     Вызывает FMath::SinCos(&SR, &CR, (T)FMath::DegreesToRadians(Rot.Roll))
72 Записывает в M[0][0] значение CP * CY
73 Записывает в M[0][1] значение CP * SY
74 Записывает в M[0][2] значение SP
75 Записывает в M[0][3] значение 0.f
77 Записывает в M[1][0] значение SR * SP * CY - CR * SY
78 Записывает в M[1][1] значение SR * SP * SY + CR * CY
79 Записывает в M[1][2] значение - SR * CP
80 Записывает в M[1][3] значение 0.f
82 Записывает в M[2][0] значение -( CR * SP * CY + SR * SY )
83 Записывает в M[2][1] значение CY * SR - CR * SP * SY
84 Записывает в M[2][2] значение CR * CP
85 Записывает в M[2][3] значение 0.f
87 Записывает в M[3][0] значение Origin.X
88 Записывает в M[3][1] значение Origin.Y
89 Записывает в M[3][2] значение Origin.Z
90 Записывает в M[3][3] значение 1.f
```

<a id="sym-1220080"></a>

## UE::Math::TRotator::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Rotator.h, строка 62 · function

```
void UE::Math::TRotator::DiagnosticCheckNaN() const
```

AST · строки 62–68

```
64 Если (ContainsNaN())
66   Вызывает logOrEnsureNanError(TEXT("TRotator contains NaN: %s"), *ToString())
```

<a id="sym-1220081"></a>

## UE::Math::TRotator::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/Rotator.h, строка 70 · function

```
void UE::Math::TRotator::DiagnosticCheckNaN(const TCHAR * Message) const
```

AST · строки 70–76

```
72 Если (ContainsNaN())
74   Вызывает logOrEnsureNanError(TEXT("%s: TRotator contains NaN: %s"), Message, *ToString())
```

<a id="sym-1220082"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 85 · prototype

```
UE::Math::TRotator::TRotator()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1220083"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 92 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TRotator::TRotator(T InF)
```

Комментарий исходника

```
Constructor

@param InF Value to set all components to.
```

<a id="sym-1220084"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 101 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TRotator::TRotator(T InPitch,T InYaw,T InRoll)
```

Комментарий исходника

```
Constructor.

@param InPitch Pitch in degrees.
@param InYaw Yaw in degrees.
@param InRoll Roll in degrees.
```

<a id="sym-1220085"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 108 · prototype

```
UE_FORCEINLINE_HINT UE::Math::TRotator::TRotator(EForceInit)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220139)

Комментарий исходника

```
Constructor.

@param EForceInit Force Init Enum.
```

<a id="sym-1220086"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 115 · prototype

```
UE::Math::TRotator::TRotator(const TQuat<T> & Quat)
```

Комментарий исходника

```
Constructor.

@param Quat Quaternion used to specify rotation.
```

<a id="sym-1220087"></a>

## UE::Math::TRotator::operator +

Source/Runtime/Core/Public/Math/Rotator.h, строка 127 · prototype

```
TRotator UE::Math::TRotator::operator +(const TRotator<T> & R) const
```

Комментарий исходника

```
Get the result of adding a rotator to this.

@param R The other rotator.
@return The result of adding a rotator to this.
```

<a id="sym-1220088"></a>

## UE::Math::TRotator::operator -

Source/Runtime/Core/Public/Math/Rotator.h, строка 135 · prototype

```
TRotator UE::Math::TRotator::operator -(const TRotator<T> & R) const
```

Комментарий исходника

```
Get the result of subtracting a rotator from this.

@param R The other rotator.
@return The result of subtracting a rotator from this.
```

<a id="sym-1220089"></a>

## UE::Math::TRotator::operator *

Source/Runtime/Core/Public/Math/Rotator.h, строка 144 · function

```
UE_FORCEINLINE_HINT TRotator UE::Math::TRotator::operator *(FArg Scale) const
```

Возвращает результат TRotator с аргументами Pitch * Scale, Yaw * Scale, Roll * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает TRotator(Pitch * Scale, Yaw * Scale, Roll * Scale)
```

<a id="sym-1220090"></a>

## UE::Math::TRotator::operator *=

Source/Runtime/Core/Public/Math/Rotator.h, строка 156 · function

```
TRotator UE::Math::TRotator::operator *=(FArg Scale)
```

AST · строки 156–161

```
158 Записывает в Pitch значение Pitch * Scale
158 Записывает в Yaw значение Yaw * Scale
158 Записывает в Roll значение Roll * Scale
159 Вызывает DiagnosticCheckNaN()
160 Возвращает *this
```

<a id="sym-1220091"></a>

## UE::Math::TRotator::operator ==

Source/Runtime/Core/Public/Math/Rotator.h, строка 172 · prototype

```
bool UE::Math::TRotator::operator ==(const TRotator<T> & R) const
```

Комментарий исходника

```
Checks whether two rotators are identical. This checks each component for exact equality.

@param R The other rotator.
@return true if two rotators are identical, otherwise false.
@see Equals()
```

<a id="sym-1220092"></a>

## UE::Math::TRotator::operator !=

Source/Runtime/Core/Public/Math/Rotator.h, строка 180 · prototype

```
bool UE::Math::TRotator::operator !=(const TRotator<T> & V) const
```

Комментарий исходника

```
Checks whether two rotators are different.

@param V The other rotator.
@return true if two rotators are different, otherwise false.
```

<a id="sym-1220093"></a>

## UE::Math::TRotator::operator +=

Source/Runtime/Core/Public/Math/Rotator.h, строка 190 · prototype

```
TRotator UE::Math::TRotator::operator +=(const TRotator<T> & R)
```

Комментарий исходника

```
Adds another rotator to this.

@param R The other rotator.
@return Copy of rotator after addition.
```

<a id="sym-1220094"></a>

## UE::Math::TRotator::operator -=

Source/Runtime/Core/Public/Math/Rotator.h, строка 198 · prototype

```
TRotator UE::Math::TRotator::operator -=(const TRotator<T> & R)
```

Комментарий исходника

```
Subtracts another rotator from this.

@param R The other rotator.
@return Copy of rotator after subtraction.
```

<a id="sym-1220095"></a>

## UE::Math::TRotator::IsNearlyZero

Source/Runtime/Core/Public/Math/Rotator.h, строка 211 · prototype

```
bool UE::Math::TRotator::IsNearlyZero(T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220146)

Комментарий исходника

```
Checks whether rotator is nearly zero within specified tolerance, when treated as an orientation.
This means that TRotator(0, 0, 360) is "zero", because it is the same final orientation as the zero rotator.

@param Tolerance Error Tolerance.
@return true if rotator is nearly zero, within specified tolerance, otherwise false.
```

<a id="sym-1220096"></a>

## UE::Math::TRotator::IsZero

Source/Runtime/Core/Public/Math/Rotator.h, строка 219 · prototype

```
bool UE::Math::TRotator::IsZero() const
```

Комментарий исходника

```
Checks whether this has exactly zero rotation, when treated as an orientation.
This means that TRotator(0, 0, 360) is "zero", because it is the same final orientation as the zero rotator.

@return true if this has exactly zero rotation, otherwise false.
```

<a id="sym-1220097"></a>

## UE::Math::TRotator::Equals

Source/Runtime/Core/Public/Math/Rotator.h, строка 232 · prototype

```
bool UE::Math::TRotator::Equals(const TRotator<T> & R,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220148)

Комментарий исходника

```
Checks whether two rotators are equal within specified tolerance, when treated as an orientation.
This means that TRotator(0, 0, 360).Equals(TRotator(0,0,0)) is true, because they represent the same final orientation.
It can compare only wound rotators (i.e. multiples of 360 degrees) that end up in a same rotation
Rotators that represent the same final rotation, but get there via different intermediate rotations aren't equal
i.e. TRotator(0, 45, 0).Equals(TRotator(180, 135, 180)) is false

@param R The other rotator.
@param Tolerance Error Tolerance.
@return true if two rotators are equal, within specified tolerance, otherwise false.
```

<a id="sym-1220098"></a>

## UE::Math::TRotator::EqualsOrientation

Source/Runtime/Core/Public/Math/Rotator.h, строка 246 · prototype

```
bool UE::Math::TRotator::EqualsOrientation(const TRotator<T> & R,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220149)

Комментарий исходника

```
Checks whether two rotators have the same orientation within the specified tolerance, without requiring similar angles or wound multiples of 360.
Unlike Equals(), it can compare Rotators that represent the same final orientation, but get there via different intermediate rotations.
i.e. If we compare two rotators with different angles, but same orientation like so:
A = TRotator(0, 45, 0)
B = TRotator(180, 135, 180)
Then A.EqualsOrientation(B) would be TRUE while A.Equals(B) would be FALSE

@param R The other rotator.
@param Tolerance Error Tolerance.
@return true if two rotators are equal, within specified tolerance, otherwise false.
```

<a id="sym-1220099"></a>

## UE::Math::TRotator::Add

Source/Runtime/Core/Public/Math/Rotator.h, строка 256 · prototype

```
TRotator UE::Math::TRotator::Add(T DeltaPitch,T DeltaYaw,T DeltaRoll)
```

Комментарий исходника

```
Adds to each component of the rotator.

@param DeltaPitch Change in pitch. (+/-)
@param DeltaYaw Change in yaw. (+/-)
@param DeltaRoll Change in roll. (+/-)
@return Copy of rotator after addition.
```

<a id="sym-1220100"></a>

## UE::Math::TRotator::GetInverse

Source/Runtime/Core/Public/Math/Rotator.h, строка 261 · prototype

```
TRotator UE::Math::TRotator::GetInverse() const
```

Комментарий исходника

```
Returns the inverse of the rotator.
```

<a id="sym-1220101"></a>

## UE::Math::TRotator::GridSnap

Source/Runtime/Core/Public/Math/Rotator.h, строка 269 · prototype

```
TRotator UE::Math::TRotator::GridSnap(const TRotator<T> & RotGrid) const
```

Комментарий исходника

```
Get the rotation, snapped to specified degree segments.

@param RotGrid A Rotator specifying how to snap each component.
@return Snapped version of rotation.
```

<a id="sym-1220102"></a>

## UE::Math::TRotator::Vector

Source/Runtime/Core/Public/Math/Rotator.h, строка 276 · prototype

```
TVector<T> UE::Math::TRotator::Vector() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197364)

Комментарий исходника

```
Convert a rotation into a unit vector facing in its direction.

@return Rotation as a unit direction vector.
```

<a id="sym-1220103"></a>

## UE::Math::TRotator::Quaternion

Source/Runtime/Core/Public/Math/Rotator.h, строка 283 · prototype

```
TQuat<T> UE::Math::TRotator::Quaternion() const
```

Комментарий исходника

```
Get Rotation as a quaternion.

@return Rotation as a quaternion.
```

<a id="sym-1220104"></a>

## UE::Math::TRotator::Euler

Source/Runtime/Core/Public/Math/Rotator.h, строка 290 · prototype

```
TVector<T> UE::Math::TRotator::Euler() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197368)

Комментарий исходника

```
Convert a Rotator into floating-point Euler angles (in degrees). Rotator now stored in degrees.

@return Rotation as a Euler angle vector.
```

<a id="sym-1220105"></a>

## UE::Math::TRotator::RotateVector

Source/Runtime/Core/Public/Math/Rotator.h, строка 298 · prototype

```
TVector<T> UE::Math::TRotator::RotateVector(const UE::Math::TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197371)

Комментарий исходника

```
Rotate a vector rotated by this rotator.

@param V The vector to rotate.
@return The rotated vector.
```

<a id="sym-1220106"></a>

## UE::Math::TRotator::UnrotateVector

Source/Runtime/Core/Public/Math/Rotator.h, строка 306 · prototype

```
TVector<T> UE::Math::TRotator::UnrotateVector(const UE::Math::TVector<T> & V) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197370)

Комментарий исходника

```
Returns the vector rotated by the inverse of this rotator.

@param V The vector to rotate.
@return The rotated vector.
```

<a id="sym-1220107"></a>

## UE::Math::TRotator::Clamp

Source/Runtime/Core/Public/Math/Rotator.h, строка 313 · prototype

```
TRotator<T> UE::Math::TRotator::Clamp() const
```

Комментарий исходника

```
Gets the rotation values so they fall within the range [0,360]

@return Clamped version of rotator.
```

<a id="sym-1220108"></a>

## UE::Math::TRotator::GetNormalized

Source/Runtime/Core/Public/Math/Rotator.h, строка 320 · prototype

```
TRotator<T> UE::Math::TRotator::GetNormalized() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220159)

Комментарий исходника

```
Create a copy of this rotator and normalize, removes all winding and creates the "shortest route" rotation. 

@return Normalized copy of this rotator
```

<a id="sym-1220109"></a>

## UE::Math::TRotator::GetDenormalized

Source/Runtime/Core/Public/Math/Rotator.h, строка 327 · prototype

```
TRotator<T> UE::Math::TRotator::GetDenormalized() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220160)

Комментарий исходника

```
Create a copy of this rotator and denormalize, clamping each axis to 0 - 360. 

@return Denormalized copy of this rotator
```

<a id="sym-1220110"></a>

## UE::Math::TRotator::GetComponentForAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 330 · prototype

```
T UE::Math::TRotator::GetComponentForAxis(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220162)

Комментарий исходника

```
Get a specific component of the vector, given a specific axis by enum
```

<a id="sym-1220111"></a>

## UE::Math::TRotator::SetComponentForAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 333 · prototype

```
void UE::Math::TRotator::SetComponentForAxis(EAxis::Type Axis,T Component)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220163)

Комментарий исходника

```
Set a specified componet of the vector, given a specific axis by enum
```

<a id="sym-1220112"></a>

## UE::Math::TRotator::Normalize

Source/Runtime/Core/Public/Math/Rotator.h, строка 338 · prototype

```
void UE::Math::TRotator::Normalize()
```

[Разбор связанной реализации](symbols-1221.md#sym-1220161)

Комментарий исходника

```
In-place normalize, removes all winding and creates the "shortest route" rotation.
```

<a id="sym-1220113"></a>

## UE::Math::TRotator::GetWindingAndRemainder

Source/Runtime/Core/Public/Math/Rotator.h, строка 347 · prototype

```
void UE::Math::TRotator::GetWindingAndRemainder(TRotator<T> & Winding,TRotator<T> & Remainder) const
```

Комментарий исходника

```
Decompose this Rotator into a Winding part (multiples of 360) and a Remainder part. 
Remainder will always be in [-180, 180] range.

@param Winding[Out] the Winding part of this Rotator
@param Remainder[Out] the Remainder
```

<a id="sym-1220114"></a>

## UE::Math::TRotator::GetManhattanDistance

Source/Runtime/Core/Public/Math/Rotator.h, строка 354 · prototype

```
T UE::Math::TRotator::GetManhattanDistance(const TRotator<T> & Rotator) const
```

Комментарий исходника

```
Return the manhattan distance in degrees between this Rotator and the passed in one.
@param Rotator[In] the Rotator we are comparing with.
@return Distance(Manhattan) between the two rotators.
```

<a id="sym-1220115"></a>

## UE::Math::TRotator::GetEquivalentRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 361 · prototype

```
TRotator UE::Math::TRotator::GetEquivalentRotator() const
```

Комментарий исходника

```
Return a Rotator that has the same rotation but has different degree values for Yaw, Pitch, and Roll.
This rotator should be within -180,180 range,
@return A Rotator with the same rotation but different degrees.
```

<a id="sym-1220116"></a>

## UE::Math::TRotator::SetClosestToMe

Source/Runtime/Core/Public/Math/Rotator.h, строка 370 · prototype

```
void UE::Math::TRotator::SetClosestToMe(TRotator & MakeClosest) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220170)

Комментарий исходника

```
Modify if necessary the passed in rotator to be the closest rotator to it based upon it's equivalent.
This Rotator should be within (-180, 180], usually just constructed from a Matrix or a Quaternion.

@param MakeClosest[In/Out] the Rotator we want to make closest to us. Should be between 
(-180, 180]. This Rotator may change if we need to use different degree values to make it closer.
```

<a id="sym-1220117"></a>

## UE::Math::TRotator::ToString

Source/Runtime/Core/Public/Math/Rotator.h, строка 377 · prototype

```
FString UE::Math::TRotator::ToString() const
```

Комментарий исходника

```
Get a textual representation of the vector.

@return Text describing the vector.
```

<a id="sym-1220118"></a>

## UE::Math::TRotator::ToCompactString

Source/Runtime/Core/Public/Math/Rotator.h, строка 380 · prototype

```
FString UE::Math::TRotator::ToCompactString() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220165)

Комментарий исходника

```
Get a short textural representation of this vector, for compact readable logging.
```

<a id="sym-1220119"></a>

## UE::Math::TRotator::InitFromString

Source/Runtime/Core/Public/Math/Rotator.h, строка 389 · prototype

```
bool UE::Math::TRotator::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220166)

Комментарий исходника

```
Initialize this Rotator based on an FString. The String is expected to contain P=, Y=, R=.
The TRotator will be bogus when InitFromString returns false.

@param InSourceString	FString containing the rotator values.
@return true if the P,Y,R values were read successfully; false otherwise.
```

<a id="sym-1220120"></a>

## UE::Math::TRotator::ContainsNaN

Source/Runtime/Core/Public/Math/Rotator.h, строка 396 · prototype

```
bool UE::Math::TRotator::ContainsNaN() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220167)

Комментарий исходника

```
Utility to check if there are any non-finite values (NaN or Inf) in this Rotator.

@return true if there are any non-finite values in this Rotator, otherwise false.
```

<a id="sym-1220121"></a>

## UE::Math::TRotator::SerializeCompressed

Source/Runtime/Core/Public/Math/Rotator.h, строка 403 · prototype

```
void UE::Math::TRotator::SerializeCompressed(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197353)

Комментарий исходника

```
Serializes the rotator compressed for e.g. network transmission.

@param	Ar	Archive to serialize to/ from
```

<a id="sym-1220122"></a>

## UE::Math::TRotator::SerializeCompressedShort

Source/Runtime/Core/Public/Math/Rotator.h, строка 410 · prototype

```
void UE::Math::TRotator::SerializeCompressedShort(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197354)

Комментарий исходника

```
Serializes the rotator compressed for e.g. network transmission (use shorts though).

@param	Ar	Archive to serialize to/ from
```

<a id="sym-1220123"></a>

## UE::Math::TRotator::NetSerialize

Source/Runtime/Core/Public/Math/Rotator.h, строка 414 · prototype

```
bool UE::Math::TRotator::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197352)

<a id="sym-1220124"></a>

## UE::Math::TRotator::ClampAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 424 · prototype

```
T UE::Math::TRotator::ClampAxis(T Angle)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220153)

Комментарий исходника

```
Clamps an angle to the range of [0, 360).

@param Angle The angle to clamp.
@return The clamped angle.
```

<a id="sym-1220125"></a>

## UE::Math::TRotator::NormalizeAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 432 · prototype

```
T UE::Math::TRotator::NormalizeAxis(T Angle)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220154)

Комментарий исходника

```
Clamps an angle to the range of (-180, 180].

@param Angle The Angle to clamp.
@return The clamped angle.
```

<a id="sym-1220126"></a>

## UE::Math::TRotator::CompressAxisToByte

Source/Runtime/Core/Public/Math/Rotator.h, строка 440 · prototype

```
uint8 UE::Math::TRotator::CompressAxisToByte(T Angle)
```

Комментарий исходника

```
Compresses a floating point angle into a byte.

@param Angle The angle to compress.
@return The angle as a byte.
```

<a id="sym-1220127"></a>

## UE::Math::TRotator::DecompressAxisFromByte

Source/Runtime/Core/Public/Math/Rotator.h, строка 448 · prototype

```
T UE::Math::TRotator::DecompressAxisFromByte(uint8 Angle)
```

Комментарий исходника

```
Decompress a word into a floating point angle.

@param Angle The word angle.
@return The decompressed angle.
```

<a id="sym-1220128"></a>

## UE::Math::TRotator::CompressAxisToShort

Source/Runtime/Core/Public/Math/Rotator.h, строка 456 · prototype

```
uint16 UE::Math::TRotator::CompressAxisToShort(T Angle)
```

Комментарий исходника

```
Compress a floating point angle into a word.

@param Angle The angle to compress.
@return The decompressed angle.
```

<a id="sym-1220129"></a>

## UE::Math::TRotator::DecompressAxisFromShort

Source/Runtime/Core/Public/Math/Rotator.h, строка 464 · prototype

```
T UE::Math::TRotator::DecompressAxisFromShort(uint16 Angle)
```

Комментарий исходника

```
Decompress a short into a floating point angle.

@param Angle The word angle.
@return The decompressed angle.
```

<a id="sym-1220130"></a>

## UE::Math::TRotator::MakeFromEuler

Source/Runtime/Core/Public/Math/Rotator.h, строка 472 · prototype

```
TRotator UE::Math::TRotator::MakeFromEuler(const TVector<T> & Euler)
```

Комментарий исходника

```
Convert a vector of floating-point Euler angles (in degrees) into a Rotator. Rotator now stored in degrees

@param Euler Euler angle vector.
@return A rotator from a Euler angle.
```

<a id="sym-1220131"></a>

## UE::Math::TRotator::Serialize

Source/Runtime/Core/Public/Math/Rotator.h, строка 477 · function

```
bool UE::Math::TRotator::Serialize(FArchive & Ar)
```

AST · строки 477–481

```
479 Операция — Ar << *this
480 Возвращает true
```

<a id="sym-1220132"></a>

## UE::Math::TRotator::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Rotator.h, строка 483 · function

```
bool UE::Math::TRotator::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 483–493

```
485 Если (std::is_same_v<T, float>)
487   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Rotator, Rotator3f, Rotator3d)
489 Иначе
491   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Rotator, Rotator3d, Rotator3f)
```

<a id="sym-1220133"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 497 · function

```
UE::Math::TRotator::TRotator(const TRotator<FArg> & From)
```

AST · строки 497–500

```
498 Инициализирует — : TRotator<T>((T)From.Pitch, (T)From.Yaw, (T)From.Roll)
499 Пустое тело функции.
```

<a id="sym-1220134"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Rotator.h, строка 519 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TRotator<float> & R)
```

Границы Ctags · строки 519–523

```
521 Операция — Ar << R.Pitch << R.Yaw << R.Roll
522 Возвращает Ar
```

<a id="sym-1220135"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Rotator.h, строка 525 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TRotator<double> & R)
```

Границы Ctags · строки 525–540

```
527 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
529   Операция — Ar << R.Pitch << R.Yaw << R.Roll
531 Иначе
533   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
535   Объявляет — float Pitch, Yaw, Roll;
536   Операция — Ar << Pitch << Yaw << Roll
537   Записывает в R значение TRotator<double>(Pitch, Yaw, Roll)
539 Возвращает Ar
```

<a id="sym-1220136"></a>

## UE::Math::operator *

Source/Runtime/Core/Public/Math/Rotator.h, строка 553 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::operator *(FArg Scale,const TRotator<T> & R)
```

AST с фрагментами · строки 553–556

```
555 Возвращает R.operator*( Scale )
```

<a id="sym-1220137"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 559 · function

```
UE::Math::TRotator::TRotator(T InF)
```

AST · строки 559–563

```
560 Инициализирует — : Pitch(InF), Yaw(InF), Roll(InF)
562 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220138"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 566 · function

```
UE::Math::TRotator::TRotator(T InPitch,T InYaw,T InRoll)
```

AST · строки 566–570

```
567 Инициализирует — : Pitch(InPitch), Yaw(InYaw), Roll(InRoll)
569 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220139"></a>

## UE::Math::TRotator::TRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 573 · function

```
UE_FORCEINLINE_HINT UE::Math::TRotator::TRotator(EForceInit)
```

Границы Ctags · строки 573–575

```
575 Пустое тело функции.
```

<a id="sym-1220140"></a>

## UE::Math::TRotator::operator +

Source/Runtime/Core/Public/Math/Rotator.h, строка 578 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::TRotator::operator +(const TRotator<T> & R) const
```

Возвращает результат TRotator с аргументами  Pitch+R.Pitch, Yaw+R.Yaw, Roll+R.Roll . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 578–581

```
580 Возвращает TRotator( Pitch+R.Pitch, Yaw+R.Yaw, Roll+R.Roll )
```

<a id="sym-1220141"></a>

## UE::Math::TRotator::operator -

Source/Runtime/Core/Public/Math/Rotator.h, строка 584 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::TRotator::operator -(const TRotator<T> & R) const
```

Возвращает результат TRotator с аргументами  Pitch-R.Pitch, Yaw-R.Yaw, Roll-R.Roll . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 584–587

```
586 Возвращает TRotator( Pitch-R.Pitch, Yaw-R.Yaw, Roll-R.Roll )
```

<a id="sym-1220142"></a>

## UE::Math::TRotator::operator ==

Source/Runtime/Core/Public/Math/Rotator.h, строка 590 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TRotator::operator ==(const TRotator<T> & R) const
```

AST · строки 590–593

```
592 Возвращает Pitch==R.Pitch && Yaw==R.Yaw && Roll==R.Roll
```

<a id="sym-1220143"></a>

## UE::Math::TRotator::operator !=

Source/Runtime/Core/Public/Math/Rotator.h, строка 596 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TRotator::operator !=(const TRotator<T> & V) const
```

AST · строки 596–599

```
598 Возвращает Pitch!=V.Pitch || Yaw!=V.Yaw || Roll!=V.Roll
```

<a id="sym-1220144"></a>

## UE::Math::TRotator::operator +=

Source/Runtime/Core/Public/Math/Rotator.h, строка 602 · function

```
TRotator<T> UE::Math::TRotator::operator +=(const TRotator<T> & R)
```

AST · строки 602–607

```
604 Обновляет Pitch операцией += с R.Pitch
604 Обновляет Yaw операцией += с R.Yaw
604 Обновляет Roll операцией += с R.Roll
605 Вызывает DiagnosticCheckNaN()
606 Возвращает *this
```

<a id="sym-1220145"></a>

## UE::Math::TRotator::operator -=

Source/Runtime/Core/Public/Math/Rotator.h, строка 610 · function

```
TRotator<T> UE::Math::TRotator::operator -=(const TRotator<T> & R)
```

AST · строки 610–615

```
612 Обновляет Pitch операцией -= с R.Pitch
612 Обновляет Yaw операцией -= с R.Yaw
612 Обновляет Roll операцией -= с R.Roll
613 Вызывает DiagnosticCheckNaN()
614 Возвращает *this
```

<a id="sym-1220146"></a>

## UE::Math::TRotator::IsNearlyZero

Source/Runtime/Core/Public/Math/Rotator.h, строка 618 · function

```
bool UE::Math::TRotator::IsNearlyZero(T Tolerance) const
```

AST · строки 618–631

```
620 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
621   Объявляет — const TVectorRegisterType<T> RegA = VectorLoadFloat3_W0(this);
622   Объявляет — const TVectorRegisterType<T> Norm = VectorNormalizeRotator(RegA);
623   Объявляет — const TVectorRegisterType<T> AbsNorm = VectorAbs(Norm);
624   Возвращает !VectorAnyGreaterThan(AbsNorm, VectorLoadFloat1(&Tolerance))
625   Ветка препроцессора — #else
626     Возвращает FMath::Abs(NormalizeAxis(Pitch))<=Tolerance && FMath::Abs(NormalizeAxis(Yaw))<=Tolerance && FMath::Abs(NormalizeAxis(Roll))<=Tolerance
```

<a id="sym-1220147"></a>

## UE::Math::TRotator::IsZero

Source/Runtime/Core/Public/Math/Rotator.h, строка 634 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TRotator::IsZero() const
```

AST · строки 634–637

```
636 Возвращает (ClampAxis(Pitch)==0.f) && (ClampAxis(Yaw)==0.f) && (ClampAxis(Roll)==0.f)
```

<a id="sym-1220148"></a>

## UE::Math::TRotator::Equals

Source/Runtime/Core/Public/Math/Rotator.h, строка 640 · function

```
bool UE::Math::TRotator::Equals(const TRotator<T> & R,T Tolerance) const
```

AST · строки 640–653

```
642 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
643   Объявляет — const TVectorRegisterType<T> RegA = VectorLoadFloat3_W0(this);
644   Объявляет — const TVectorRegisterType<T> RegB = VectorLoadFloat3_W0(&R);
645   Объявляет — const TVectorRegisterType<T> NormDelta = VectorNormalizeRotator(VectorSubtract(RegA, RegB));
646   Объявляет — const TVectorRegisterType<T> AbsNormDelta = VectorAbs(NormDelta);
647   Возвращает !VectorAnyGreaterThan(AbsNormDelta, VectorLoadFloat1(&Tolerance))
648   Ветка препроцессора — #else
649     Возвращает (FMath::Abs(NormalizeAxis(Pitch - R.Pitch)) <= Tolerance) && (FMath::Abs(NormalizeAxis(Yaw - R.Yaw)) <= Tolerance) && (FMath::Abs(NormalizeAxis(Roll - R.Roll)) <= Tolerance)
```

<a id="sym-1220149"></a>

## UE::Math::TRotator::EqualsOrientation

Source/Runtime/Core/Public/Math/Rotator.h, строка 656 · function

```
bool UE::Math::TRotator::EqualsOrientation(const TRotator<T> & R,T Tolerance) const
```

AST · строки 656–659

```
658 Возвращает Quaternion().AngularDistance(R.Quaternion()) <= Tolerance
```

<a id="sym-1220150"></a>

## UE::Math::TRotator::Add

Source/Runtime/Core/Public/Math/Rotator.h, строка 662 · function

```
TRotator<T> UE::Math::TRotator::Add(T DeltaPitch,T DeltaYaw,T DeltaRoll)
```

AST · строки 662–669

```
664 Обновляет Yaw операцией += с DeltaYaw
665 Обновляет Pitch операцией += с DeltaPitch
666 Обновляет Roll операцией += с DeltaRoll
667 Вызывает DiagnosticCheckNaN()
668 Возвращает *this
```

<a id="sym-1220151"></a>

## UE::Math::TRotator::GridSnap

Source/Runtime/Core/Public/Math/Rotator.h, строка 672 · function

```
TRotator<T> UE::Math::TRotator::GridSnap(const TRotator<T> & RotGrid) const
```

AST · строки 672–680

```
674 Возвращает TRotator ( FMath::GridSnap(Pitch,RotGrid.Pitch), FMath::GridSnap(Yaw, RotGrid.Yaw), FMath::GridSnap(Roll, RotGrid.Roll) )
```

<a id="sym-1220152"></a>

## UE::Math::TRotator::Clamp

Source/Runtime/Core/Public/Math/Rotator.h, строка 683 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::TRotator::Clamp() const
```

Границы Ctags · строки 683–686

```
685 Возвращает TRotator(ClampAxis(Pitch), ClampAxis(Yaw), ClampAxis(Roll))
```

<a id="sym-1220153"></a>

## UE::Math::TRotator::ClampAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 689 · function

```
T UE::Math::TRotator::ClampAxis(T Angle)
```

AST · строки 689–701

```
692 Записывает в Angle значение FMath::Fmod(Angle, (T)360.0)
694 Если (Angle < (T)0.0)
697   Обновляет Angle операцией += с (T)360.0
700 Возвращает Angle
```

<a id="sym-1220154"></a>

## UE::Math::TRotator::NormalizeAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 704 · function

```
T UE::Math::TRotator::NormalizeAxis(T Angle)
```

AST · строки 704–716

```
707 Записывает в Angle значение ClampAxis(Angle)
709 Если (Angle > (T)180.0)
712   Обновляет Angle операцией -= с (T)360.0
715 Возвращает Angle
```

<a id="sym-1220155"></a>

## UE::Math::TRotator::CompressAxisToByte

Source/Runtime/Core/Public/Math/Rotator.h, строка 719 · function

```
UE_FORCEINLINE_HINT uint8 UE::Math::TRotator::CompressAxisToByte(T Angle)
```

AST · строки 719–723

```
722 Возвращает FMath::RoundToInt(Angle * (T)256.f / (T)360.f) & 0xFF
```

<a id="sym-1220156"></a>

## UE::Math::TRotator::DecompressAxisFromByte

Source/Runtime/Core/Public/Math/Rotator.h, строка 726 · function

```
UE_FORCEINLINE_HINT T UE::Math::TRotator::DecompressAxisFromByte(uint8 Angle)
```

AST · строки 726–730

```
729 Возвращает (Angle * (T)360.f / (T)256.f)
```

<a id="sym-1220157"></a>

## UE::Math::TRotator::CompressAxisToShort

Source/Runtime/Core/Public/Math/Rotator.h, строка 733 · function

```
UE_FORCEINLINE_HINT uint16 UE::Math::TRotator::CompressAxisToShort(T Angle)
```

AST · строки 733–737

```
736 Возвращает FMath::RoundToInt(Angle * (T)65536.f / (T)360.f) & 0xFFFF
```

<a id="sym-1220158"></a>

## UE::Math::TRotator::DecompressAxisFromShort

Source/Runtime/Core/Public/Math/Rotator.h, строка 740 · function

```
UE_FORCEINLINE_HINT T UE::Math::TRotator::DecompressAxisFromShort(uint16 Angle)
```

AST · строки 740–744

```
743 Возвращает (Angle * (T)360.f / (T)65536.f)
```

<a id="sym-1220159"></a>

## UE::Math::TRotator::GetNormalized

Source/Runtime/Core/Public/Math/Rotator.h, строка 747 · function

```
TRotator<T> UE::Math::TRotator::GetNormalized() const
```

AST · строки 747–752

```
749 Объявляет — TRotator Rot = *this;
750 Вызывает Rot.Normalize()
751 Возвращает Rot
```

<a id="sym-1220160"></a>

## UE::Math::TRotator::GetDenormalized

Source/Runtime/Core/Public/Math/Rotator.h, строка 755 · function

```
TRotator<T> UE::Math::TRotator::GetDenormalized() const
```

AST · строки 755–762

```
757 Объявляет — TRotator Rot = *this;
758 Записывает в Rot.Pitch значение ClampAxis(Rot.Pitch)
759 Записывает в Rot.Yaw значение ClampAxis(Rot.Yaw)
760 Записывает в Rot.Roll значение ClampAxis(Rot.Roll)
761 Возвращает Rot
```

<a id="sym-1220161"></a>

## UE::Math::TRotator::Normalize

Source/Runtime/Core/Public/Math/Rotator.h, строка 765 · function

```
void UE::Math::TRotator::Normalize()
```

AST · строки 765–777

```
767 Ветка препроцессора — #if PLATFORM_ENABLE_VECTORINTRINSICS
768   Объявляет — TVectorRegisterType<T> VRotator = VectorLoadFloat3_W0(this);
769   Записывает в VRotator значение VectorNormalizeRotator(VRotator)
770   Вызывает VectorStoreFloat3(VRotator, this)
771   Ветка препроцессора — #else
772     Записывает в Pitch значение NormalizeAxis(Pitch)
773     Записывает в Yaw значение NormalizeAxis(Yaw)
774     Записывает в Roll значение NormalizeAxis(Roll)
776 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220162"></a>

## UE::Math::TRotator::GetComponentForAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 780 · function

```
T UE::Math::TRotator::GetComponentForAxis(EAxis::Type Axis) const
```

AST · строки 780–794

```
782 Выбор ветви — switch (Axis)
784   Ветка EAxis::X
785     Возвращает Roll
786   Ветка EAxis::Y
787     Возвращает Pitch
788   Ветка EAxis::Z
789     Возвращает Yaw
790   Ветка EAxis::None
791   Ветка default
792     Возвращает 0.f
```

<a id="sym-1220163"></a>

## UE::Math::TRotator::SetComponentForAxis

Source/Runtime/Core/Public/Math/Rotator.h, строка 797 · function

```
void UE::Math::TRotator::SetComponentForAxis(EAxis::Type Axis,T Component)
```

AST · строки 797–814

```
799 Выбор ветви — switch (Axis)
801   Ветка EAxis::X
802     Записывает в Roll значение Component
803     Выходит из ближайшего цикла или switch — break;
804   Ветка EAxis::Y
805     Записывает в Pitch значение Component
806     Выходит из ближайшего цикла или switch — break;
807   Ветка EAxis::Z
808     Записывает в Yaw значение Component
809     Выходит из ближайшего цикла или switch — break;
810   Ветка EAxis::None
811   Ветка default
812     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1220164"></a>

## UE::Math::TRotator::ToString

Source/Runtime/Core/Public/Math/Rotator.h, строка 817 · function

```
UE_FORCEINLINE_HINT FString UE::Math::TRotator::ToString() const
```

AST · строки 817–820

```
819 Возвращает FString::Printf(TEXT("P=%f Y=%f R=%f"), Pitch, Yaw, Roll )
```

<a id="sym-1220165"></a>

## UE::Math::TRotator::ToCompactString

Source/Runtime/Core/Public/Math/Rotator.h, строка 823 · function

```
FString UE::Math::TRotator::ToCompactString() const
```

AST · строки 823–857

```
825 Если ( IsNearlyZero() )
827   Возвращает FString("R(0)")
830 Объявляет — FString ReturnString("R(");
831 Объявляет — bool bIsEmptyString = true;
832 Если ( !FMath::IsNearlyZero(Pitch) )
834   Обновляет ReturnString операцией += с FString::Printf(TEXT("P=%.2f"), Pitch)
835   Записывает в bIsEmptyString значение false
837 Если ( !FMath::IsNearlyZero(Yaw) )
839   Если ( !bIsEmptyString )
841     Обновляет ReturnString операцией += с FString(", ")
843   Обновляет ReturnString операцией += с FString::Printf(TEXT("Y=%.2f"), Yaw)
844   Записывает в bIsEmptyString значение false
846 Если ( !FMath::IsNearlyZero(Roll) )
848   Если ( !bIsEmptyString )
850     Обновляет ReturnString операцией += с FString(", ")
852   Обновляет ReturnString операцией += с FString::Printf(TEXT("R=%.2f"), Roll)
853   Записывает в bIsEmptyString значение false
855 Обновляет ReturnString операцией += с FString(")")
856 Возвращает ReturnString
```

<a id="sym-1220166"></a>

## UE::Math::TRotator::InitFromString

Source/Runtime/Core/Public/Math/Rotator.h, строка 860 · function

```
bool UE::Math::TRotator::InitFromString(const FString & InSourceString)
```

AST · строки 860–868

```
862 Записывает в Pitch значение Yaw = Roll = 0
865 Объявляет — const bool bSuccessful = FParse::Value( *InSourceString, TEXT("P=") , Pitch ) && FParse::Value( *InSourceString, TEXT("Y="), Yaw ) && FParse::Value( *InSourceString, TEXT("R="), Roll );
866 Вызывает DiagnosticCheckNaN()
867 Возвращает bSuccessful
```

<a id="sym-1220167"></a>

## UE::Math::TRotator::ContainsNaN

Source/Runtime/Core/Public/Math/Rotator.h, строка 871 · function

```
bool UE::Math::TRotator::ContainsNaN() const
```

AST · строки 871–876

```
873 Возвращает (!FMath::IsFinite(Pitch) || !FMath::IsFinite(Yaw) || !FMath::IsFinite(Roll))
```

<a id="sym-1220168"></a>

## UE::Math::TRotator::GetManhattanDistance

Source/Runtime/Core/Public/Math/Rotator.h, строка 879 · function

```
UE_FORCEINLINE_HINT T UE::Math::TRotator::GetManhattanDistance(const TRotator<T> & Rotator) const
```

AST · строки 879–882

```
881 Возвращает FMath::Abs<T>(Yaw - Rotator.Yaw) + FMath::Abs<T>(Pitch - Rotator.Pitch) + FMath::Abs<T>(Roll - Rotator.Roll)
```

<a id="sym-1220169"></a>

## UE::Math::TRotator::GetEquivalentRotator

Source/Runtime/Core/Public/Math/Rotator.h, строка 885 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::TRotator::GetEquivalentRotator() const
```

Возвращает результат TRotator с аргументами 180.0f - Pitch,Yaw + 180.0f, Roll + 180.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 885–888

```
887 Возвращает TRotator(180.0f - Pitch,Yaw + 180.0f, Roll + 180.0f)
```

<a id="sym-1220170"></a>

## UE::Math::TRotator::SetClosestToMe

Source/Runtime/Core/Public/Math/Rotator.h, строка 891 · function

```
void UE::Math::TRotator::SetClosestToMe(TRotator & MakeClosest) const
```

AST · строки 891–898

```
893 Объявляет — TRotator OtherChoice = MakeClosest.GetEquivalentRotator();
894 Объявляет — T FirstDiff = GetManhattanDistance(MakeClosest);
895 Объявляет — T SecondDiff = GetManhattanDistance(OtherChoice);
896 Если (SecondDiff < FirstDiff)
897   Записывает в MakeClosest значение OtherChoice
```

<a id="sym-1220171"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Rotator.h, строка 908 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FRotator3f)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1220172"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Rotator.h, строка 913 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FRotator3d)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1220173"></a>

## FRotator3f::Quaternion

Source/Runtime/Core/Public/Math/Rotator.h, строка 916 · prototype

```
FQuat4f FRotator3f::Quaternion() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197366)

Комментарий исходника

```
Forward declare all explicit specializations (in UnrealMath.cpp)
```

<a id="sym-1220174"></a>

## FRotator3d::Quaternion

Source/Runtime/Core/Public/Math/Rotator.h, строка 917 · prototype

```
FQuat4d FRotator3d::Quaternion() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197367)

Комментарий исходника

```
Forward declare all explicit specializations (in UnrealMath.cpp)
```

<a id="sym-1220175"></a>

## TCustomLerp::Lerp

Source/Runtime/Core/Public/Math/Rotator.h, строка 931 · function

```
UE_FORCEINLINE_HINT RotatorType TCustomLerp::Lerp(const RotatorType & A,const RotatorType & B,const U & Alpha)
```

AST · строки 931–934

```
933 Возвращает A + (B - A).GetNormalized() * Alpha
```

<a id="sym-1220176"></a>

## FMath::LerpRange

Source/Runtime/Core/Public/Math/Rotator.h, строка 938 · function

```
UE_FORCEINLINE_HINT UE::Math::TRotator<T> FMath::LerpRange(const UE::Math::TRotator<T> & A,const UE::Math::TRotator<T> & B,U Alpha)
```

Границы Ctags · строки 938–942

```
941 Возвращает (A * ((T)1.0 - (T)Alpha) + B * Alpha).GetNormalized()
```

<a id="sym-1220177"></a>

## FMath::ClampAngle

Source/Runtime/Core/Public/Math/Rotator.h, строка 945 · function

```
T FMath::ClampAngle(T AngleDegrees,T MinAngleDegrees,T MaxAngleDegrees)
```

AST · строки 945–963

```
947 Объявляет — const T MaxDelta = UE::Math::TRotator<T>::ClampAxis(MaxAngleDegrees - MinAngleDegrees) * 0.5f;
948 Объявляет — const T RangeCenter = UE::Math::TRotator<T>::ClampAxis(MinAngleDegrees + MaxDelta);
949 Объявляет — const T DeltaFromCenter = UE::Math::TRotator<T>::NormalizeAxis(AngleDegrees - RangeCenter);
952 Если (DeltaFromCenter > MaxDelta)
954   Возвращает UE::Math::TRotator<T>::NormalizeAxis(RangeCenter + MaxDelta)
956 Иначе
956   Если (DeltaFromCenter < -MaxDelta)
958     Возвращает UE::Math::TRotator<T>::NormalizeAxis(RangeCenter - MaxDelta)
962 Возвращает UE::Math::TRotator<T>::NormalizeAxis(AngleDegrees)
```

<a id="sym-1220178"></a>

## LegendrePolynomial

Source/Runtime/Core/Public/Math/SHMath.h, строка 22 · prototype

```
float LegendrePolynomial(int32 L,int32 M,float X)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197270)

<a id="sym-1220179"></a>

## SHGetLuminanceFactors

Source/Runtime/Core/Public/Math/SHMath.h, строка 24 · prototype

```
FLinearColor SHGetLuminanceFactors()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197271)

<a id="sym-1220180"></a>

## SHGetBasisIndex

Source/Runtime/Core/Public/Math/SHMath.h, строка 27 · function

```
UE_FORCEINLINE_HINT int32 SHGetBasisIndex(int32 L,int32 M)
```

AST · строки 27–30

```
29 Возвращает L * (L + 1) + M
```

<a id="sym-1220181"></a>

## TSHVector::TSHVector

Source/Runtime/Core/Public/Math/SHMath.h, строка 49 · function

```
TSHVector::TSHVector()
```

AST · строки 49–52

```
51 Вызывает FMemory::Memzero(V,sizeof(V))
```

<a id="sym-1220182"></a>

## TSHVector::TSHVector

Source/Runtime/Core/Public/Math/SHMath.h, строка 54 · function

```
TSHVector::TSHVector(float V0,float V1,float V2,float V3)
```

AST · строки 54–62

```
56 Вызывает FMemory::Memzero(V,sizeof(V))
58 Записывает в V[0] значение V0
59 Записывает в V[1] значение V1
60 Записывает в V[2] значение V2
61 Записывает в V[3] значение V3
```

<a id="sym-1220183"></a>

## TSHVector::TSHVector

Source/Runtime/Core/Public/Math/SHMath.h, строка 64 · function

```
TSHVector::TSHVector(const FVector4f & Vector)
```

AST · строки 64–72

```
66 Вызывает FMemory::Memzero(V,sizeof(V))
68 Записывает в V[0] значение Vector.X
69 Записывает в V[1] значение Vector.Y
70 Записывает в V[2] значение Vector.Z
71 Записывает в V[3] значение Vector.W
```

<a id="sym-1220184"></a>

## TSHVector::TSHVector

Source/Runtime/Core/Public/Math/SHMath.h, строка 76 · function

```
TSHVector::TSHVector(const TSHVector<OtherOrder> & Other)
```

AST · строки 76–87

```
78 Если (Order <= OtherOrder)
80   Вызывает FMemory::Memcpy(V, Other.V, sizeof(V))
82 Иначе
84   Вызывает FMemory::Memzero(V)
85   Вызывает FMemory::Memcpy(V, Other.V, sizeof(V))
```

<a id="sym-1220185"></a>

## operator *

Source/Runtime/Core/Public/Math/SHMath.h, строка 91 · function

```
TSHVector operator *(const TSHVector & A,const float & B)
```

AST · строки 91–105

```
93 Объявляет — const VectorRegister4Float ReplicatedScalar = VectorLoadFloat1(&B);
95 Объявляет — TSHVector Result;
96 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
98   Объявляет — VectorRegister4Float MulResult = VectorMultiply( VectorLoadAligned(&A.V[BasisIndex * NumComponentsPerSIMDVector]), ReplicatedScalar );
102   Вызывает VectorStoreAligned(MulResult, &Result.V[BasisIndex * NumComponentsPerSIMDVector])
104 Возвращает Result
```

<a id="sym-1220186"></a>

## operator /

Source/Runtime/Core/Public/Math/SHMath.h, строка 108 · function

```
TSHVector operator /(const TSHVector & A,const float & Scalar)
```

AST · строки 108–123

```
110 Объявляет — const float B = (1.0f / Scalar);
111 Объявляет — const VectorRegister4Float ReplicatedScalar = VectorLoadFloat1(&B);
113 Объявляет — TSHVector Result;
114 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
116   Объявляет — VectorRegister4Float MulResult = VectorMultiply( VectorLoadAligned(&A.V[BasisIndex * NumComponentsPerSIMDVector]), ReplicatedScalar );
120   Вызывает VectorStoreAligned(MulResult, &Result.V[BasisIndex * NumComponentsPerSIMDVector])
122 Возвращает Result
```

<a id="sym-1220187"></a>

## operator +

Source/Runtime/Core/Public/Math/SHMath.h, строка 126 · function

```
TSHVector operator +(const TSHVector & A,const TSHVector & B)
```

AST · строки 126–139

```
128 Объявляет — TSHVector Result;
129 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
131   Объявляет — VectorRegister4Float AddResult = VectorAdd( VectorLoadAligned(&A.V[BasisIndex * NumComponentsPerSIMDVector]), VectorLoadAligned(&B.V[BasisIndex * NumComponentsPerSIMDVector]) );
136   Вызывает VectorStoreAligned(AddResult, &Result.V[BasisIndex * NumComponentsPerSIMDVector])
138 Возвращает Result
```

<a id="sym-1220188"></a>

## operator -

Source/Runtime/Core/Public/Math/SHMath.h, строка 142 · function

```
TSHVector operator -(const TSHVector & A,const TSHVector & B)
```

AST · строки 142–155

```
144 Объявляет — TSHVector Result;
145 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
147   Объявляет — VectorRegister4Float SubResult = VectorSubtract( VectorLoadAligned(&A.V[BasisIndex * NumComponentsPerSIMDVector]), VectorLoadAligned(&B.V[BasisIndex * NumComponentsPerSIMDVector]) );
152   Вызывает VectorStoreAligned(SubResult, &Result.V[BasisIndex * NumComponentsPerSIMDVector])
154 Возвращает Result
```

<a id="sym-1220189"></a>

## Dot

Source/Runtime/Core/Public/Math/SHMath.h, строка 158 · function

```
float Dot(const TSHVector & A,const TSHVector & B)
```

AST · строки 158–174

```
160 Объявляет — VectorRegister4Float ReplicatedResult = VectorZero();
161 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
163   Записывает в ReplicatedResult значение VectorAdd( ReplicatedResult, VectorDot4( VectorLoadAligned(&A.V[BasisIndex * NumComponentsPerSIMDVector]), VectorLoadAligned(&B.V[BasisIndex * NumComponentsPerSIMDVector]) ) )
171 Объявляет — float Result;
172 Вызывает VectorStoreFloat1(ReplicatedResult,&Result)
173 Возвращает Result
```

<a id="sym-1220190"></a>

## TSHVector::operator +=

Source/Runtime/Core/Public/Math/SHMath.h, строка 179 · function

```
TSHVector & TSHVector::operator +=(const TSHVector & B)
```

Границы Ctags · строки 179–191

```
181 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
183   Объявляет — VectorRegister4Float AddResult = VectorAdd( VectorLoadAligned(&V[BasisIndex * NumComponentsPerSIMDVector]), VectorLoadAligned(&B.V[BasisIndex * NumComponentsPerSIMDVector]) );
188   Вызывает VectorStoreAligned(AddResult, &V[BasisIndex * NumComponentsPerSIMDVector])
190 Возвращает *this
```

<a id="sym-1220191"></a>

## TSHVector::operator -=

Source/Runtime/Core/Public/Math/SHMath.h, строка 196 · function

```
TSHVector & TSHVector::operator -=(const TSHVector & B)
```

Границы Ctags · строки 196–208

```
198 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
200   Объявляет — VectorRegister4Float SubResult = VectorSubtract( VectorLoadAligned(&V[BasisIndex * NumComponentsPerSIMDVector]), VectorLoadAligned(&B.V[BasisIndex * NumComponentsPerSIMDVector]) );
205   Вызывает VectorStoreAligned(SubResult, &V[BasisIndex * NumComponentsPerSIMDVector])
207 Возвращает *this
```

<a id="sym-1220192"></a>

## TSHVector::operator /=

Source/Runtime/Core/Public/Math/SHMath.h, строка 214 · function

```
TSHVector & TSHVector::operator /=(const float & Scalar)
```

Границы Ctags · строки 214–228

```
216 Объявляет — const float B = (1.0f/Scalar);
217 Объявляет — const VectorRegister4Float ReplicatedScalar = VectorLoadFloat1(&B);
219 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
221   Объявляет — VectorRegister4Float MulResult = VectorMultiply( VectorLoadAligned(&V[BasisIndex * NumComponentsPerSIMDVector]), ReplicatedScalar );
225   Вызывает VectorStoreAligned(MulResult, &V[BasisIndex * NumComponentsPerSIMDVector])
227 Возвращает *this
```

<a id="sym-1220193"></a>

## TSHVector::operator *=

Source/Runtime/Core/Public/Math/SHMath.h, строка 234 · function

```
TSHVector & TSHVector::operator *=(const float & B)
```

Границы Ctags · строки 234–247

```
236 Объявляет — const VectorRegister4Float ReplicatedScalar = VectorLoadFloat1(&B);
238 Цикл — for(int32 BasisIndex = 0;BasisIndex < NumSIMDVectors;BasisIndex++)
240   Объявляет — VectorRegister4Float MulResult = VectorMultiply( VectorLoadAligned(&V[BasisIndex * NumComponentsPerSIMDVector]), ReplicatedScalar );
244   Вызывает VectorStoreAligned(MulResult, &V[BasisIndex * NumComponentsPerSIMDVector])
246 Возвращает *this
```

<a id="sym-1220194"></a>

## operator <<

Source/Runtime/Core/Public/Math/SHMath.h, строка 249 · function

```
FArchive & operator <<(FArchive & Ar,TSHVector & SH)
```

Границы Ctags · строки 249–257

```
251 Цикл — for (int32 BasisIndex = 0; BasisIndex < MaxSHBasis; BasisIndex++)
253   Операция — Ar << SH.V[BasisIndex]
256 Возвращает Ar
```

<a id="sym-1220195"></a>

## TSHVector::CalcIntegral

Source/Runtime/Core/Public/Math/SHMath.h, строка 260 · function

```
float TSHVector::CalcIntegral() const
```

AST · строки 260–263

```
262 Возвращает V[0] * ConstantBasisIntegral
```

<a id="sym-1220196"></a>

## TSHVector::Normalize

Source/Runtime/Core/Public/Math/SHMath.h, строка 266 · function

```
void TSHVector::Normalize()
```

AST · строки 266–273

```
268 Объявляет — const float Integral = CalcIntegral();
269 Если (Integral > UE_DELTA)
271   Обновляет *this операцией /= с Integral
```

<a id="sym-1220197"></a>

## TSHVector::ApplyWindowing

Source/Runtime/Core/Public/Math/SHMath.h, строка 275 · function

```
void TSHVector::ApplyWindowing(float Lambda)
```

AST · строки 275–289

```
280 Цикл — for (int32 l = 0; l < TSHVector::MaxSHOrder; l++)
282   Объявляет — const float BandScaleFactor = 1.0f / (1.0f + Lambda * float(l * l * (l + 1) * (l + 1)));
284   Цикл — for (int32 m = -l; m <= l; m++)
286     Обновляет V[SHGetBasisIndex(l, m)] операцией *= с BandScaleFactor
```

<a id="sym-1220198"></a>

## TSHVector::AreFloatsValid

Source/Runtime/Core/Public/Math/SHMath.h, строка 291 · function

```
bool TSHVector::AreFloatsValid() const
```

AST · строки 291–301

```
293 Объявляет — bool bValid = true;
295 Цикл — for (int32 BasisIndex = 0; BasisIndex < MaxSHBasis; BasisIndex++)
297   Записывает в bValid значение bValid && FMath::IsFinite(V[BasisIndex]) && !FMath::IsNaN(V[BasisIndex])
300 Возвращает bValid
```

<a id="sym-1220199"></a>

## TSHVector::GetMaximumDirection

Source/Runtime/Core/Public/Math/SHMath.h, строка 304 · function

```
FVector TSHVector::GetMaximumDirection() const
```

AST · строки 304–308

```
307 Возвращает FVector(-V[3], -V[1], V[2]).GetSafeNormal()
```

<a id="sym-1220200"></a>

## TSHVector::CalcDiffuseTransfer

Source/Runtime/Core/Public/Math/SHMath.h, строка 310 · function

```
TSHVector TSHVector::CalcDiffuseTransfer(const FVector & Normal)
```

AST · строки 310–342

```
312 Объявляет — TSHVector Result = SHBasisFunction(Normal);
316 Объявляет — float L0 = UE_PI;
317 Объявляет — float L1 = 2 * UE_PI / 3;
318 Объявляет — float L2 = UE_PI / 4;
321 Цикл — for(int32 BasisIndex = 0;BasisIndex < MaxSHBasis;BasisIndex++)
323   Объявляет — float Scale = 1.0f;
325   Если (BasisIndex < 1)
327     Записывает в Scale значение L0
329   Иначе
329     Если (BasisIndex < 4)
331       Записывает в Scale значение L1
333     Иначе
335       Записывает в Scale значение L2
338   Обновляет Result.V[BasisIndex] операцией *= с Scale
341 Возвращает Result
```

<a id="sym-1220201"></a>

## TSHVector::SHBasisFunction

Source/Runtime/Core/Public/Math/SHMath.h, строка 345 · function

```
TSHVector TSHVector::SHBasisFunction(const FVector & Vector)
```

AST · строки 345–382

```
347 Объявляет — TSHVector Result;
350 Цикл — for (int32 BasisIndex = 0; BasisIndex < TSHVector::MaxSHBasis; BasisIndex++)
352   Записывает в Result.V[BasisIndex] значение NormalizationConstants[BasisIndex]
358 Если (FMath::Abs(Vector.X) > UE_KINDA_SMALL_NUMBER || FMath::Abs(Vector.Y) > UE_KINDA_SMALL_NUMBER)
360   Объявляет — const float Phi = (float)FMath::Atan2(Vector.Y, Vector.X);
362   Цикл — for (int32 BandIndex = 1; BandIndex < TSHVector::MaxSHOrder; BandIndex++)
364     Объявляет — const float SinPhiM = FMath::Sin((float)BandIndex * Phi);
365     Объявляет — const float CosPhiM = FMath::Cos((float)BandIndex * Phi);
367     Цикл — for (int32 RecurrentBandIndex = BandIndex; RecurrentBandIndex < TSHVector::MaxSHOrder; RecurrentBandIndex++)
369       Обновляет Result.V[SHGetBasisIndex(RecurrentBandIndex, -BandIndex)] операцией *= с SinPhiM
370       Обновляет Result.V[SHGetBasisIndex(RecurrentBandIndex, +BandIndex)] операцией *= с CosPhiM
376 Цикл — for (int32 BasisIndex = 1; BasisIndex < TSHVector::MaxSHBasis; BasisIndex++)
378   Обновляет Result.V[BasisIndex] операцией *= с LegendrePolynomial(BasisL[BasisIndex], FMath::Abs(BasisM[BasisIndex]), (float)Vector.Z)
381 Возвращает Result
```

<a id="sym-1220202"></a>

## TSHVector::AmbientFunction

Source/Runtime/Core/Public/Math/SHMath.h, строка 385 · function

```
TSHVector TSHVector::AmbientFunction()
```

AST · строки 385–390

```
387 Объявляет — TSHVector AmbientFunctionSH;
388 Записывает в AmbientFunctionSH.V[0] значение 1.0f / (2.0f * FMath::Sqrt(UE_PI))
389 Возвращает AmbientFunctionSH
```

<a id="sym-1220203"></a>

## TSHVector::FindWindowingLambda

Source/Runtime/Core/Public/Math/SHMath.h, строка 392 · function

```
float TSHVector::FindWindowingLambda(const TSHVector & Vector,float TargetLaplacian)
```

AST · строки 392–456

```
397 Объявляет — float TableL[TSHVector::MaxSHOrder];
398 Объявляет — float TableB[TSHVector::MaxSHOrder];
400 Записывает в TableL[0] значение 0.0f
401 Записывает в TableB[0] значение 0.0f
403 Цикл — for (int32 l = 1; l < TSHVector::MaxSHOrder; l++)
405   Записывает в TableL[l] значение float(l * l * (l + 1) * (l + 1))
407   Объявляет — float B = 0.0f;
408   Цикл — for (int32 m = -1; m <= l; m++)
410     Объявляет — float Coefficient = Vector.V[SHGetBasisIndex(l, m)];
411     Обновляет B операцией += с Coefficient * Coefficient
413   Записывает в TableB[l] значение B
416 Объявляет — float SquaredLaplacian = 0.0f;
418 Цикл — for (int32 l = 1; l < TSHVector::MaxSHOrder; ++l)
420   Обновляет SquaredLaplacian операцией += с TableL[l] * TableB[l]
423 Объявляет — const float TargetSquaredLaplacian = TargetLaplacian * TargetLaplacian;
424 Если (SquaredLaplacian <= TargetSquaredLaplacian)
426   Возвращает 0.0f
429 Объявляет — float Lambda = 0.0f;
431 Объявляет — const uint32 IterationLimit = 100;
432 Цикл — for (uint32 i = 0; i < IterationLimit; i++)
434   Объявляет — float f = 0.0f;
435   Объявляет — float fd = 0.0f;
437   Цикл — for (int32 l = 1; l < TSHVector::MaxSHOrder; ++l)
439     Объявляет — float Temp = 1.0f + Lambda * TableL[l];
440     Обновляет f операцией += с TableL[l] * TableB[l] / (Temp * Temp)
441     Обновляет fd операцией += с (2.0f * TableL[l] * TableL[l] * TableB[l]) / (Temp * Temp * Temp)
444   Записывает в f значение TargetSquaredLaplacian - f
446   Объявляет — float delta = -f / fd;
447   Обновляет Lambda операцией += с delta
449   Если (FMath::Abs(delta) < UE_KINDA_SMALL_NUMBER)
451     Выходит из ближайшего цикла или switch — break;
455 Возвращает Lambda
```

<a id="sym-1220204"></a>

## TSHVector::SHBasisFunction

Source/Runtime/Core/Public/Math/SHMath.h, строка 462 · function

```
TSHVector<2> TSHVector::SHBasisFunction(const FVector & Vector)
```

AST · строки 462–470

```
464 Объявляет — TSHVector<2> Result;
465 Записывает в Result.V[0] значение 0.282095f
466 Записывает в Result.V[1] значение -0.488603f * (float)Vector.Y
467 Записывает в Result.V[2] значение 0.488603f * (float)Vector.Z
468 Записывает в Result.V[3] значение -0.488603f * (float)Vector.X
469 Возвращает Result
```

<a id="sym-1220205"></a>

## TSHVector::SHBasisFunction

Source/Runtime/Core/Public/Math/SHMath.h, строка 474 · function

```
TSHVector<3> TSHVector::SHBasisFunction(const FVector & Vector)
```

AST · строки 474–489

```
476 Объявляет — TSHVector<3> Result;
477 Записывает в Result.V[0] значение 0.282095f
478 Записывает в Result.V[1] значение -0.488603f * (float)Vector.Y
479 Записывает в Result.V[2] значение 0.488603f * (float)Vector.Z
480 Записывает в Result.V[3] значение -0.488603f * (float)Vector.X
482 Объявляет — FVector VectorSquared = Vector * Vector;
483 Записывает в Result.V[4] значение 1.092548f * float(Vector.X * Vector.Y)
484 Записывает в Result.V[5] значение -1.092548f * float(Vector.Y * Vector.Z)
485 Записывает в Result.V[6] значение 0.315392f * float(3.0f * VectorSquared.Z - 1.0f)
486 Записывает в Result.V[7] значение -1.092548f * float(Vector.X * Vector.Z)
487 Записывает в Result.V[8] значение 0.546274f * float(VectorSquared.X - VectorSquared.Y)
488 Возвращает Result
```

<a id="sym-1220206"></a>

## TSHVectorRGB::TSHVectorRGB

Source/Runtime/Core/Public/Math/SHMath.h, строка 501 · function

```
TSHVectorRGB::TSHVectorRGB()
```

AST · строки 501–501

```
501 Пустое тело функции.
```

<a id="sym-1220207"></a>

## TSHVectorRGB::TSHVectorRGB

Source/Runtime/Core/Public/Math/SHMath.h, строка 504 · function

```
TSHVectorRGB::TSHVectorRGB(const TSHVectorRGB<OtherOrder> & Other)
```

AST · строки 504–509

```
506 Записывает в R значение (TSHVector<MaxSHOrder>)Other.R
507 Записывает в G значение (TSHVector<MaxSHOrder>)Other.G
508 Записывает в B значение (TSHVector<MaxSHOrder>)Other.B
```

<a id="sym-1220208"></a>

## TSHVectorRGB::GetLuminance

Source/Runtime/Core/Public/Math/SHMath.h, строка 512 · function

```
TSHVector<MaxSHOrder> TSHVectorRGB::GetLuminance() const
```

AST · строки 512–517

```
514 Объявляет — static const FLinearColor LuminanceFactors = SHGetLuminanceFactors();
516 Возвращает R * LuminanceFactors.R + G * LuminanceFactors.G + B * LuminanceFactors.B
```

<a id="sym-1220209"></a>

## TSHVectorRGB::Desaturate

Source/Runtime/Core/Public/Math/SHMath.h, строка 519 · function

```
void TSHVectorRGB::Desaturate(float DesaturateFraction)
```

AST · строки 519–526

```
521 Объявляет — TSHVector<MaxSHOrder> Desaturated = GetLuminance() * DesaturateFraction;
523 Записывает в R значение R * (1 - DesaturateFraction) + Desaturated
524 Записывает в G значение G * (1 - DesaturateFraction) + Desaturated
525 Записывает в B значение B * (1 - DesaturateFraction) + Desaturated
```

<a id="sym-1220210"></a>

## TSHVectorRGB::CalcIntegral

Source/Runtime/Core/Public/Math/SHMath.h, строка 529 · function

```
FLinearColor TSHVectorRGB::CalcIntegral() const
```

AST · строки 529–537

```
531 Объявляет — FLinearColor Result;
532 Записывает в Result.R значение R.CalcIntegral()
533 Записывает в Result.G значение G.CalcIntegral()
534 Записывает в Result.B значение B.CalcIntegral()
535 Записывает в Result.A значение 1.0f
536 Возвращает Result
```

<a id="sym-1220211"></a>

## TSHVectorRGB::ApplyWindowing

Source/Runtime/Core/Public/Math/SHMath.h, строка 539 · function

```
void TSHVectorRGB::ApplyWindowing(float Lambda)
```

AST · строки 539–544

```
541 Вызывает R.ApplyWindowing(Lambda)
542 Вызывает G.ApplyWindowing(Lambda)
543 Вызывает B.ApplyWindowing(Lambda)
```

<a id="sym-1220212"></a>

## TSHVectorRGB::AreFloatsValid

Source/Runtime/Core/Public/Math/SHMath.h, строка 546 · function

```
bool TSHVectorRGB::AreFloatsValid() const
```

AST · строки 546–549

```
548 Возвращает R.AreFloatsValid() && G.AreFloatsValid() && B.AreFloatsValid()
```

<a id="sym-1220213"></a>

## operator *

Source/Runtime/Core/Public/Math/SHMath.h, строка 553 · function

```
TSHVectorRGB operator *(const TSHVectorRGB & A,const float & Scalar)
```

AST · строки 553–560

```
555 Объявляет — TSHVectorRGB Result;
556 Записывает в Result.R значение A.R * Scalar
557 Записывает в Result.G значение A.G * Scalar
558 Записывает в Result.B значение A.B * Scalar
559 Возвращает Result
```

<a id="sym-1220214"></a>

## operator *

Source/Runtime/Core/Public/Math/SHMath.h, строка 564 · function

```
TSHVectorRGB operator *(const float & Scalar,const TSHVectorRGB & A)
```

AST · строки 564–571

```
566 Объявляет — TSHVectorRGB Result;
567 Записывает в Result.R значение A.R * Scalar
568 Записывает в Result.G значение A.G * Scalar
569 Записывает в Result.B значение A.B * Scalar
570 Возвращает Result
```

<a id="sym-1220215"></a>

## operator *

Source/Runtime/Core/Public/Math/SHMath.h, строка 574 · function

```
TSHVectorRGB operator *(const TSHVectorRGB & A,const FLinearColor & Color)
```

AST · строки 574–581

```
576 Объявляет — TSHVectorRGB Result;
577 Записывает в Result.R значение A.R * Color.R
578 Записывает в Result.G значение A.G * Color.G
579 Записывает в Result.B значение A.B * Color.B
580 Возвращает Result
```

<a id="sym-1220216"></a>

## operator *

Source/Runtime/Core/Public/Math/SHMath.h, строка 584 · function

```
TSHVectorRGB operator *(const FLinearColor & Color,const TSHVectorRGB & A)
```

AST · строки 584–591

```
586 Объявляет — TSHVectorRGB Result;
587 Записывает в Result.R значение A.R * Color.R
588 Записывает в Result.G значение A.G * Color.G
589 Записывает в Result.B значение A.B * Color.B
590 Возвращает Result
```

<a id="sym-1220217"></a>

## operator /

Source/Runtime/Core/Public/Math/SHMath.h, строка 594 · function

```
TSHVectorRGB operator /(const TSHVectorRGB & A,const float & InB)
```

AST · строки 594–601

```
596 Объявляет — TSHVectorRGB Result;
597 Записывает в Result.R значение A.R / InB
598 Записывает в Result.G значение A.G / InB
599 Записывает в Result.B значение A.B / InB
600 Возвращает Result
```

<a id="sym-1220218"></a>

## operator +

Source/Runtime/Core/Public/Math/SHMath.h, строка 604 · function

```
TSHVectorRGB operator +(const TSHVectorRGB & A,const TSHVectorRGB & InB)
```

AST · строки 604–611

```
606 Объявляет — TSHVectorRGB Result;
607 Записывает в Result.R значение A.R + InB.R
608 Записывает в Result.G значение A.G + InB.G
609 Записывает в Result.B значение A.B + InB.B
610 Возвращает Result
```

<a id="sym-1220219"></a>

## operator -

Source/Runtime/Core/Public/Math/SHMath.h, строка 614 · function

```
TSHVectorRGB operator -(const TSHVectorRGB & A,const TSHVectorRGB & InB)
```

AST · строки 614–621

```
616 Объявляет — TSHVectorRGB Result;
617 Записывает в Result.R значение A.R - InB.R
618 Записывает в Result.G значение A.G - InB.G
619 Записывает в Result.B значение A.B - InB.B
620 Возвращает Result
```

<a id="sym-1220220"></a>

## Dot

Source/Runtime/Core/Public/Math/SHMath.h, строка 624 · function

```
FLinearColor Dot(const TSHVectorRGB & A,const TSHVector<MaxSHOrder> & InB)
```

AST · строки 624–632

```
626 Объявляет — FLinearColor Result;
627 Записывает в Result.R значение Dot(A.R,InB)
628 Записывает в Result.G значение Dot(A.G,InB)
629 Записывает в Result.B значение Dot(A.B,InB)
630 Записывает в Result.A значение 1.0f
631 Возвращает Result
```

<a id="sym-1220221"></a>

## TSHVectorRGB::operator +=

Source/Runtime/Core/Public/Math/SHMath.h, строка 638 · function

```
TSHVectorRGB & TSHVectorRGB::operator +=(const TSHVectorRGB & InB)
```

Границы Ctags · строки 638–645

```
640 Обновляет R операцией += с InB.R
641 Обновляет G операцией += с InB.G
642 Обновляет B операцией += с InB.B
644 Возвращает *this
```

<a id="sym-1220222"></a>

## TSHVectorRGB::operator -=

Source/Runtime/Core/Public/Math/SHMath.h, строка 650 · function

```
TSHVectorRGB & TSHVectorRGB::operator -=(const TSHVectorRGB & InB)
```

Границы Ctags · строки 650–657

```
652 Обновляет R операцией -= с InB.R
653 Обновляет G операцией -= с InB.G
654 Обновляет B операцией -= с InB.B
656 Возвращает *this
```

<a id="sym-1220223"></a>

## TSHVectorRGB::operator *=

Source/Runtime/Core/Public/Math/SHMath.h, строка 662 · function

```
TSHVectorRGB & TSHVectorRGB::operator *=(const float & Scalar)
```

Границы Ctags · строки 662–669

```
664 Обновляет R операцией *= с Scalar
665 Обновляет G операцией *= с Scalar
666 Обновляет B операцией *= с Scalar
668 Возвращает *this
```

<a id="sym-1220224"></a>

## operator <<

Source/Runtime/Core/Public/Math/SHMath.h, строка 671 · function

```
FArchive & operator <<(FArchive & Ar,TSHVectorRGB & SH)
```

Границы Ctags · строки 671–674

```
673 Возвращает Ar << SH.R << SH.G << SH.B
```

<a id="sym-1220225"></a>

## TSHVectorRGB::AddIncomingRadiance

Source/Runtime/Core/Public/Math/SHMath.h, строка 677 · function

```
void TSHVectorRGB::AddIncomingRadiance(const FLinearColor & IncomingRadiance,float Weight,const FVector4 & WorldSpaceDirection)
```

AST · строки 677–680

```
679 Обновляет *this операцией += с TSHVector<MaxSHOrder>::SHBasisFunction(WorldSpaceDirection) * (IncomingRadiance * Weight)
```

<a id="sym-1220226"></a>

## TSHVectorRGB::AddAmbient

Source/Runtime/Core/Public/Math/SHMath.h, строка 683 · function

```
void TSHVectorRGB::AddAmbient(const FLinearColor & Intensity)
```

AST · строки 683–686

```
685 Обновляет *this операцией += с TSHVector<MaxSHOrder>::AmbientFunction() * Intensity
```

<a id="sym-1220227"></a>

## operator *

Source/Runtime/Core/Public/Math/SHMath.h, строка 691 · function

```
TSHVectorRGB<Order> operator *(const TSHVector<Order> & A,const FLinearColor & B)
```

AST · строки 691–699

```
693 Объявляет — TSHVectorRGB<Order> Result;
694 Записывает в Result.R значение A * B.R
695 Записывает в Result.G значение A * B.G
696 Записывает в Result.B значение A * B.B
698 Возвращает Result
```

<a id="sym-1220228"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 35 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister()
```

[Разбор связанной реализации](symbols-1221.md#sym-1220240)

Комментарий исходника

```
default constructor
```

<a id="sym-1220229"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 38 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister(const ScalarRegister & VectorValue)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220241)

Комментарий исходника

```
Copy Constructor
```

<a id="sym-1220230"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 41 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister(const float & ScalarValue)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220242)

Комментарий исходника

```
Constructor using float value
```

<a id="sym-1220231"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 47 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister(RegisterType VectorValue)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220243)

Комментарий исходника

```
Constructor

@param RegisterType float4 vector register type
```

<a id="sym-1220232"></a>

## ScalarRegister::operator *

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 56 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister ScalarRegister::operator *(const ScalarRegister & RHS) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220244)

Комментарий исходника

```
Gets the result of multiplying a scalar register to this.

@param RHS The scalar register to multiply this by.

@return The result of multiplication.
```

<a id="sym-1220233"></a>

## ScalarRegister::operator +

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 65 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister ScalarRegister::operator +(const ScalarRegister & RHS) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220245)

Комментарий исходника

```
Gets the result of adding a scalar register to this.

@param RHS The scalar register to add.

@return The result of addition.
```

<a id="sym-1220234"></a>

## ScalarRegister::operator +=

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 74 · prototype

```
ScalarRegister & ScalarRegister::operator +=(const ScalarRegister & RHS)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220246)

Комментарий исходника

```
Adds to this scalar register.

@param RHS The scalar register to add to this.

@return Reference to this after addition.
```

<a id="sym-1220235"></a>

## ScalarRegister::operator -=

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 83 · prototype

```
ScalarRegister & ScalarRegister::operator -=(const ScalarRegister & RHS)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220247)

Комментарий исходника

```
Subtracts another scalar register from this.

@param RHS The other scalar register.

@return reference to this after subtraction.
```

<a id="sym-1220236"></a>

## ScalarRegister::operator -

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 92 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister ScalarRegister::operator -(const ScalarRegister & RHS) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220248)

Комментарий исходника

```
Gets the result of subtracting a scalar register to this.

@param RHS The scalar register to subtract.

@return The result of subtraction.
```

<a id="sym-1220237"></a>

## ScalarRegister::operator =

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 99 · prototype

```
ScalarRegister & ScalarRegister::operator =(const ScalarRegister & RHS)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220249)

Комментарий исходника

```
assignment operator

@param RHS a ScalarRegister
```

<a id="sym-1220238"></a>

## ScalarRegister::operator =

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 105 · prototype

```
ScalarRegister & ScalarRegister::operator =(const RegisterType & RHS)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220250)

Комментарий исходника

```
assignment operator

@param RHS a RegisterType
```

<a id="sym-1220239"></a>

## ScalarRegister::operator RegisterType

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 110 · prototype

```
UE_FORCEINLINE_HINT ScalarRegister::operator RegisterType() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220251)

Комментарий исходника

```
ScalarRegister to RegisterType conversion operator.
```

<a id="sym-1220240"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 113 · function

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister()
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-1220241"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 117 · function

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister(const ScalarRegister & VectorValue)
```

Выполняет присваивание Value из VectorValue.Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Value значение VectorValue.Value
```

<a id="sym-1220242"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 122 · function

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister(const float & ScalarValue)
```

AST · строки 122–125

```
124 Записывает в Value значение VectorLoadFloat1(&ScalarValue)
```

<a id="sym-1220243"></a>

## ScalarRegister::ScalarRegister

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 127 · function

```
UE_FORCEINLINE_HINT ScalarRegister::ScalarRegister(RegisterType VectorValue)
```

Выполняет присваивание Value из VectorValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в Value значение VectorValue
```

<a id="sym-1220244"></a>

## ScalarRegister::operator *

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 132 · function

```
UE_FORCEINLINE_HINT ScalarRegister ScalarRegister::operator *(const ScalarRegister & RHS) const
```

Границы Ctags · строки 132–135

```
134 Возвращает ScalarRegister(VectorMultiply(Value, RHS.Value))
```

<a id="sym-1220245"></a>

## ScalarRegister::operator +

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 137 · function

```
UE_FORCEINLINE_HINT ScalarRegister ScalarRegister::operator +(const ScalarRegister & RHS) const
```

Границы Ctags · строки 137–140

```
139 Возвращает ScalarRegister(VectorAdd(Value, RHS.Value))
```

<a id="sym-1220246"></a>

## ScalarRegister::operator +=

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 142 · function

```
ScalarRegister & ScalarRegister::operator +=(const ScalarRegister & RHS)
```

Границы Ctags · строки 142–146

```
144 Записывает в Value значение VectorAdd(Value, RHS.Value)
145 Возвращает *this
```

<a id="sym-1220247"></a>

## ScalarRegister::operator -=

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 148 · function

```
ScalarRegister & ScalarRegister::operator -=(const ScalarRegister & RHS)
```

Границы Ctags · строки 148–152

```
150 Записывает в Value значение VectorSubtract(Value, RHS.Value)
151 Возвращает *this
```

<a id="sym-1220248"></a>

## ScalarRegister::operator -

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 154 · function

```
UE_FORCEINLINE_HINT ScalarRegister ScalarRegister::operator -(const ScalarRegister & RHS) const
```

Границы Ctags · строки 154–157

```
156 Возвращает ScalarRegister(VectorSubtract(Value, RHS.Value))
```

<a id="sym-1220249"></a>

## ScalarRegister::operator =

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 160 · function

```
ScalarRegister & ScalarRegister::operator =(const ScalarRegister & RHS)
```

Границы Ctags · строки 160–164

```
162 Записывает в Value значение RHS.Value
163 Возвращает *this
```

<a id="sym-1220250"></a>

## ScalarRegister::operator =

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 166 · function

```
ScalarRegister & ScalarRegister::operator =(const RegisterType & RHS)
```

Границы Ctags · строки 166–170

```
168 Записывает в Value значение RHS
169 Возвращает *this
```

<a id="sym-1220251"></a>

## ScalarRegister::operator RegisterType

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 172 · function

```
UE_FORCEINLINE_HINT ScalarRegister::operator RegisterType() const
```

Границы Ctags · строки 172–175

```
174 Возвращает Value
```

<a id="sym-1220252"></a>

## ScalarMin

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 185 · function

```
UE_FORCEINLINE_HINT ScalarRegister ScalarMin(const ScalarRegister & A,const ScalarRegister & B)
```

AST · строки 185–188

```
187 Возвращает ScalarRegister(VectorMin(A.Value, B.Value))
```

<a id="sym-1220253"></a>

## ScalarMax

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 191 · function

```
UE_FORCEINLINE_HINT ScalarRegister ScalarMax(const ScalarRegister & A,const ScalarRegister & B)
```

AST · строки 191–194

```
193 Возвращает ScalarRegister(VectorMax(A.Value, B.Value))
```

<a id="sym-1220254"></a>

## TCustomLerp::Lerp

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 202 · function

```
ScalarRegister TCustomLerp::Lerp(const ScalarRegister & A,const ScalarRegister & B,const ScalarRegister & Alpha)
```

AST · строки 202–206

```
204 Объявляет — const ScalarRegister::RegisterType Delta = VectorSubtract(B.Value, A.Value);
205 Возвращает ScalarRegister(VectorMultiplyAdd(Alpha.Value, Delta, A.Value))
```

<a id="sym-1220255"></a>

## ScalarReciprocal

Source/Runtime/Core/Public/Math/ScalarRegister.h, строка 215 · function

```
UE_FORCEINLINE_HINT ScalarRegister ScalarReciprocal(const ScalarRegister & A)
```

AST · строки 215–218

```
217 Возвращает ScalarRegister(VectorReciprocalAccurate(A.Value))
```

<a id="sym-1220256"></a>

## UE::Math::TScaleMatrix::TScaleMatrix

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 24 · prototype

```
UE::Math::TScaleMatrix::TScaleMatrix(T Scale)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220261)

Комментарий исходника

```
@param Scale uniform scale to apply to matrix.
```

<a id="sym-1220257"></a>

## UE::Math::TScaleMatrix::TScaleMatrix

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 29 · prototype

```
UE::Math::TScaleMatrix::TScaleMatrix(const TVector<T> & Scale)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220262)

Комментарий исходника

```
@param Scale Non-uniform scale to apply to matrix.
```

<a id="sym-1220258"></a>

## UE::Math::TScaleMatrix::TScaleMatrix

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 33 · function

```
UE::Math::TScaleMatrix::TScaleMatrix(const TScaleMatrix<FArg> & From)
```

AST · строки 33–36

```
34 Инициализирует — : TMatrix<T>(From)
35 Пустое тело функции.
```

<a id="sym-1220259"></a>

## UE::Math::TScaleMatrix::Make

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 39 · function

```
TMatrix<T> UE::Math::TScaleMatrix::Make(T Scale)
```

AST · строки 39–42

```
41 Возвращает TScaleMatrix<T>(Scale)
```

<a id="sym-1220260"></a>

## UE::Math::TScaleMatrix::Make

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 45 · function

```
TMatrix<T> UE::Math::TScaleMatrix::Make(const TVector<T> & Scale)
```

AST · строки 45–48

```
47 Возвращает TScaleMatrix<T>(Scale)
```

<a id="sym-1220261"></a>

## UE::Math::TScaleMatrix::TScaleMatrix

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 56 · function

```
UE::Math::TScaleMatrix::TScaleMatrix(T Scale)
```

AST · строки 56–63

```
57 Инициализирует — : TMatrix<T>( TPlane<T>(Scale, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Scale, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, Scale, 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f) )
63 Пустое тело функции.
```

<a id="sym-1220262"></a>

## UE::Math::TScaleMatrix::TScaleMatrix

Source/Runtime/Core/Public/Math/ScaleMatrix.h, строка 67 · function

```
UE::Math::TScaleMatrix::TScaleMatrix(const TVector<T> & Scale)
```

AST · строки 67–74

```
68 Инициализирует — : TMatrix<T>( TPlane<T>(Scale.X, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, Scale.Y, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, Scale.Z, 0.0f), TPlane<T>(0.0f, 0.0f, 0.0f, 1.0f) )
74 Пустое тело функции.
```

<a id="sym-1220263"></a>

## UE::Math::TScaleRotationTranslationMatrix::TScaleRotationTranslationMatrix

Source/Runtime/Core/Public/Math/ScaleRotationTranslationMatrix.h, строка 28 · prototype

```
UE::Math::TScaleRotationTranslationMatrix::TScaleRotationTranslationMatrix(const TVector<T> & Scale,const TRotator<T> & Rot,const TVector<T> & Origin)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220266)

Комментарий исходника

```
Constructor.

@param Scale scale to apply to matrix
@param Rot rotation
@param Origin translation to apply
```

<a id="sym-1220264"></a>

## UE::Math::TScaleRotationTranslationMatrix::TScaleRotationTranslationMatrix

Source/Runtime/Core/Public/Math/ScaleRotationTranslationMatrix.h, строка 32 · function

```
UE::Math::TScaleRotationTranslationMatrix::TScaleRotationTranslationMatrix(const TScaleRotationTranslationMatrix<FArg> & From)
```

AST · строки 32–35

```
33 Инициализирует — : TMatrix<T>(From)
34 Пустое тело функции.
```

<a id="sym-1220265"></a>

## UE::Math::__anon756455e90111::GetSinCos

Source/Runtime/Core/Public/Math/ScaleRotationTranslationMatrix.h, строка 41 · function

```
void UE::Math::__anon756455e90111::GetSinCos(T & S,T & C,T Degrees)
```

AST · строки 41–67

```
43 Если (Degrees == 0.f)
45   Записывает в S значение 0.f
46   Записывает в C значение 1.f
48 Иначе
48   Если (Degrees == 90.f)
50     Записывает в S значение 1.f
51     Записывает в C значение 0.f
53   Иначе
53     Если (Degrees == 180.f)
55       Записывает в S значение 0.f
56       Записывает в C значение -1.f
58     Иначе
58       Если (Degrees == 270.f)
60         Записывает в S значение -1.f
61         Записывает в C значение 0.f
63       Иначе
65         Вызывает FMath::SinCos(&S, &C, FMath::DegreesToRadians(Degrees))
```

<a id="sym-1220266"></a>

## UE::Math::TScaleRotationTranslationMatrix::TScaleRotationTranslationMatrix

Source/Runtime/Core/Public/Math/ScaleRotationTranslationMatrix.h, строка 71 · function

```
UE::Math::TScaleRotationTranslationMatrix::TScaleRotationTranslationMatrix(const TVector<T> & Scale,const TRotator<T> & Rot,const TVector<T> & Origin)
```

AST · строки 71–98

```
73 Объявляет — T SP, SY, SR;
74 Объявляет — T CP, CY, CR;
75 Вызывает GetSinCos(SP, CP, (T)Rot.Pitch)
76 Вызывает GetSinCos(SY, CY, (T)Rot.Yaw)
77 Вызывает GetSinCos(SR, CR, (T)Rot.Roll)
79 Записывает в M[0][0] значение (CP * CY) * Scale.X
80 Записывает в M[0][1] значение (CP * SY) * Scale.X
81 Записывает в M[0][2] значение (SP) * Scale.X
82 Записывает в M[0][3] значение 0.f
84 Записывает в M[1][0] значение (SR * SP * CY - CR * SY) * Scale.Y
85 Записывает в M[1][1] значение (SR * SP * SY + CR * CY) * Scale.Y
86 Записывает в M[1][2] значение (- SR * CP) * Scale.Y
87 Записывает в M[1][3] значение 0.f
89 Записывает в M[2][0] значение ( -( CR * SP * CY + SR * SY ) ) * Scale.Z
90 Записывает в M[2][1] значение (CY * SR - CR * SP * SY) * Scale.Z
91 Записывает в M[2][2] значение (CR * CP) * Scale.Z
92 Записывает в M[2][3] значение 0.f
94 Записывает в M[3][0] значение Origin.X
95 Записывает в M[3][1] значение Origin.Y
96 Записывает в M[3][2] значение Origin.Z
97 Записывает в M[3][3] значение 1.f
```

<a id="sym-1220267"></a>

## FSobol::Evaluate

Source/Runtime/Core/Public/Math/Sobol.h, строка 55 · prototype

```
float FSobol::Evaluate(int32 Index,int32 Dim,int32 Seed=0)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197272)

Комментарий исходника

```
Evaluate Sobol number from one of the traditional Sobol dimensions at the given index

@param Index - The index to evaluate.
@param Dim - The Sobol dimension to use (0-15).
@param Seed - A 24-bit random seed when reusing the same dimension
@return The Sobol result at the given Index
```

<a id="sym-1220268"></a>

## FSobol::Next

Source/Runtime/Core/Public/Math/Sobol.h, строка 65 · prototype

```
float FSobol::Next(int32 Index,int32 Dim,float Value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197273)

Комментарий исходника

```
Evaluate next Sobol number from one of the traditional Sobol dimensions

@param Index - The index for the Sobol number to generate.
@param Dim - The Sobol dimension to use (0-15)
@param Value - The value for the Sobol number at Index-1.
@return The Sobol result at the given Index
```

<a id="sym-1220269"></a>

## FSobol::Evaluate

Source/Runtime/Core/Public/Math/Sobol.h, строка 77 · prototype

```
FVector2D FSobol::Evaluate(int32 Index,int32 CellBits,FIntPoint Cell,FIntPoint Seed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197274)

Комментарий исходника

```
Evaluate Sobol number from within a 2D cell at given index

@param Index - The index to evaluate.
@param Cell - Integer cell coordinates.
@param CellBits - Number of bits in cell coordinates.
@param Seed - A 24-bit per component 2D seed for shuffling values
@return The 2D Sobol result in the range 0-1 given Index
```

<a id="sym-1220270"></a>

## FSobol::Next

Source/Runtime/Core/Public/Math/Sobol.h, строка 87 · prototype

```
FVector2D FSobol::Next(int32 Index,int32 CellBits,FVector2D Value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197275)

Комментарий исходника

```
Evaluate next Sobol number from within a 2D cell

@param Index - The index for the Sobol number to generate.
@param CellBits - Number of bits in cell coordinates.
@param Value - The value for the Sobol number at Index-1.
@return The 2D Sobol result in the range 0-1 given Index
```

<a id="sym-1220271"></a>

## FSobol::Evaluate

Source/Runtime/Core/Public/Math/Sobol.h, строка 99 · prototype

```
FVector FSobol::Evaluate(int32 Index,int32 CellBits,FIntVector Cell,FIntVector Seed)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197276)

Комментарий исходника

```
Evaluate Sobol number from within a 3D cell at given index

@param Index - The index to evaluate.
@param Cell - Integer cell coordinates.
@param CellBits - Number of bits in cell coordinates.
@param Seed - A seed for shuffling values (0-1)
@return The Sobol result given Index
```

<a id="sym-1220272"></a>

## FSobol::Next

Source/Runtime/Core/Public/Math/Sobol.h, строка 109 · prototype

```
FVector FSobol::Next(int32 Index,int32 CellBits,FVector Value)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197277)

Комментарий исходника

```
Evaluate next Sobol number from within a 3D cell

@param Index - The index for the Sobol number to generate.
@param CellBits - Number of bits in cell coordinates.
@param Value - The value for the Sobol number at Index-1.
@return The Sobol result at given Index
```

<a id="sym-1220273"></a>

## FSobol::ComputeGPUSpatialSeed

Source/Runtime/Core/Public/Math/Sobol.h, строка 112 · prototype

```
uint16 FSobol::ComputeGPUSpatialSeed(int32 x,int32 y,int32 Index)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197278)

Комментарий исходника

```
Return value for GSystemTextures.SobolSampling
```

<a id="sym-1220274"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 41 · prototype

```
UE::Math::TSphere::TSphere()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1220275"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 48 · function

```
UE::Math::TSphere::TSphere(int32)
```

AST · строки 48–51

```
49 Инициализирует — : Center(0.0f, 0.0f, 0.0f) , W(0)
51 Пустое тело функции.
```

<a id="sym-1220276"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 59 · function

```
UE::Math::TSphere::TSphere(TVector<T> InV,T InW)
```

AST · строки 59–62

```
60 Инициализирует — : Center(InV) , W(InW)
62 Пустое тело функции.
```

<a id="sym-1220277"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 69 · function

```
UE::Math::TSphere::TSphere(EForceInit)
```

AST · строки 69–72

```
70 Инициализирует — : Center(ForceInit) , W(0.0f)
72 Пустое тело функции.
```

<a id="sym-1220278"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 80 · prototype

```
UE::Math::TSphere::TSphere(const TVector<T> * Points,int32 Count)
```

Комментарий исходника

```
Constructor.

@param Points Pointer to list of points this sphere must contain.
@param Count How many points are in the list.
```

<a id="sym-1220279"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 89 · prototype

```
UE::Math::TSphere::TSphere(const TSphere<T> * Spheres,int32 Count)
```

Комментарий исходника

```
Constructor.

@param Spheres Pointer to list of spheres this sphere must contain.
@param Count How many points are in the list.
```

<a id="sym-1220280"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 93 · function

```
UE::Math::TSphere::TSphere(const TSphere<FArg> & From)
```

AST · строки 93–96

```
94 Инициализирует — : TSphere<T>(TVector<T>(From.Center), T(From.W))
95 Пустое тело функции.
```

<a id="sym-1220281"></a>

## UE::Math::TSphere::Equals

Source/Runtime/Core/Public/Math/Sphere.h, строка 105 · function

```
bool UE::Math::TSphere::Equals(const TSphere<T> & Sphere,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 105–108

```
107 Возвращает Center.Equals(Sphere.Center, Tolerance) && FMath::Abs(W - Sphere.W) <= Tolerance
```

<a id="sym-1220282"></a>

## UE::Math::TSphere::operator ==

Source/Runtime/Core/Public/Math/Sphere.h, строка 116 · function

```
bool UE::Math::TSphere::operator ==(const TSphere<T> & Other) const
```

AST · строки 116–119

```
118 Возвращает Center == Other.Center && W == Other.W
```

<a id="sym-1220283"></a>

## UE::Math::TSphere::operator !=

Source/Runtime/Core/Public/Math/Sphere.h, строка 127 · function

```
bool UE::Math::TSphere::operator !=(const TSphere<T> & Other) const
```

AST · строки 127–130

```
129 Возвращает !(*this == Other)
```

<a id="sym-1220284"></a>

## UE::Math::TSphere::operator +

Source/Runtime/Core/Public/Math/Sphere.h, строка 138 · function

```
TSphere<T> UE::Math::TSphere::operator +(const TSphere<T> & Other) const
```

AST · строки 138–141

```
140 Возвращает TSphere<T>(*this) += Other
```

<a id="sym-1220285"></a>

## UE::Math::TSphere::operator +=

Source/Runtime/Core/Public/Math/Sphere.h, строка 149 · prototype

```
TSphere<T> & UE::Math::TSphere::operator +=(const TSphere<T> & Other)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220299)

Комментарий исходника

```
Adds to this sphere to include a new bounding volume.

@param Other the bounding volume to increase the bounding volume to.
@return Reference to this bounding volume after resizing to include the other bounding volume.
```

<a id="sym-1220286"></a>

## UE::Math::TSphere::IsInside

Source/Runtime/Core/Public/Math/Sphere.h, строка 158 · function

```
bool UE::Math::TSphere::IsInside(const TSphere<T> & Other,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 158–166

```
160 Если (W > Other.W + Tolerance)
162   Возвращает false
165 Возвращает (Center - Other.Center).SizeSquared() <= FMath::Square(Other.W + Tolerance - W)
```

<a id="sym-1220287"></a>

## UE::Math::TSphere::IsInside

Source/Runtime/Core/Public/Math/Sphere.h, строка 174 · function

```
bool UE::Math::TSphere::IsInside(const FVector & In,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 174–177

```
176 Возвращает (Center - In).SizeSquared() <= FMath::Square(W + Tolerance)
```

<a id="sym-1220288"></a>

## UE::Math::TSphere::Intersects

Source/Runtime/Core/Public/Math/Sphere.h, строка 186 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TSphere::Intersects(const TSphere<T> & Other,T Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 186–189

```
188 Возвращает (Center - Other.Center).SizeSquared() <= FMath::Square(FMath::Max(0.f, Other.W + W + Tolerance))
```

<a id="sym-1220289"></a>

## UE::Math::TSphere::TransformBy

Source/Runtime/Core/Public/Math/Sphere.h, строка 197 · prototype

```
TSphere<T> UE::Math::TSphere::TransformBy(const TMatrix<T> & M) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220297)

Комментарий исходника

```
Get result of Transforming sphere by Matrix.

@param M Matrix to transform by.
@return Result of transformation.
```

<a id="sym-1220290"></a>

## UE::Math::TSphere::TransformBy

Source/Runtime/Core/Public/Math/Sphere.h, строка 205 · prototype

```
TSphere<T> UE::Math::TSphere::TransformBy(const FTransform & M) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220298)

Комментарий исходника

```
Get result of Transforming sphere with Transform.

@param M Transform information.
@return Result of transformation.
```

<a id="sym-1220291"></a>

## UE::Math::TSphere::GetVolume

Source/Runtime/Core/Public/Math/Sphere.h, строка 212 · function

```
T UE::Math::TSphere::GetVolume() const
```

AST · строки 212–215

```
214 Возвращает (4.f / 3.f) * UE_PI * (W * W * W)
```

<a id="sym-1220292"></a>

## UE::Math::TSphere::ToString

Source/Runtime/Core/Public/Math/Sphere.h, строка 222 · function

```
FString UE::Math::TSphere::ToString() const
```

AST · строки 222–225

```
224 Возвращает FString::Printf(TEXT("Center=(%s), Radius=(%s)"), *Center.ToString(), *LexToSanitizedString(W))
```

<a id="sym-1220293"></a>

## UE::Math::TSphere::Serialize

Source/Runtime/Core/Public/Math/Sphere.h, строка 228 · function

```
bool UE::Math::TSphere::Serialize(FArchive & Ar)
```

AST · строки 228–232

```
230 Операция — Ar << *this
231 Возвращает true
```

<a id="sym-1220294"></a>

## UE::Math::TSphere::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/Sphere.h, строка 234 · function

```
bool UE::Math::TSphere::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 234–249

```
236 Если (std::is_same_v<T, float>)
238   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Sphere, Sphere3f, Sphere3d)
240 Иначе
240   Если (std::is_same_v<T, double>)
242     Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Sphere, Sphere3d, Sphere3f)
244   Иначе
246     Операция — static_assert(sizeof(T) == 0, "Unimplemented");
247     Возвращает false
```

<a id="sym-1220295"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Sphere.h, строка 261 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TSphere<float> & Sphere)
```

Границы Ctags · строки 261–265

```
263 Операция — Ar << Sphere.Center << Sphere.W
264 Возвращает Ar
```

<a id="sym-1220296"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/Sphere.h, строка 275 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TSphere<double> & Sphere)
```

Границы Ctags · строки 275–293

```
277 Операция — Ar << Sphere.Center
279 Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
281   Операция — Ar << Sphere.W
283 Иначе
285   Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
287   Объявляет — float SW;
288   Операция — Ar << SW
289   Записывает в Sphere.W значение (double)SW
292 Возвращает Ar
```

<a id="sym-1220297"></a>

## UE::Math::TSphere::TransformBy

Source/Runtime/Core/Public/Math/Sphere.h, строка 296 · function

```
TSphere<T> UE::Math::TSphere::TransformBy(const TMatrix<T> & M) const
```

AST · строки 296–310

```
298 Объявляет — TSphere<T> Result;
300 Объявляет — TVector4<T> TransformedCenter = M.TransformPosition(this->Center);
301 Записывает в Result.Center значение TVector<T>(TransformedCenter.X, TransformedCenter.Y, TransformedCenter.Z)
303 Объявляет — const TVector<T> XAxis(M.M[0][0], M.M[0][1], M.M[0][2]);
304 Объявляет — const TVector<T> YAxis(M.M[1][0], M.M[1][1], M.M[1][2]);
305 Объявляет — const TVector<T> ZAxis(M.M[2][0], M.M[2][1], M.M[2][2]);
307 Записывает в Result.W значение FMath::Sqrt(FMath::Max(XAxis | XAxis, FMath::Max(YAxis | YAxis, ZAxis | ZAxis))) * W
309 Возвращает Result
```

<a id="sym-1220298"></a>

## UE::Math::TSphere::TransformBy

Source/Runtime/Core/Public/Math/Sphere.h, строка 314 · function

```
TSphere<T> UE::Math::TSphere::TransformBy(const FTransform & M) const
```

AST · строки 314–322

```
316 Объявляет — TSphere<T> Result;
318 Записывает в Result.Center значение M.TransformPosition(this->Center)
319 Записывает в Result.W значение M.GetMaximumAxisScale() * W
321 Возвращает Result
```

<a id="sym-1220299"></a>

## UE::Math::TSphere::operator +=

Source/Runtime/Core/Public/Math/Sphere.h, строка 325 · function

```
TSphere<T> & UE::Math::TSphere::operator +=(const TSphere<T> & Other)
```

Границы Ctags · строки 325–365

```
327 Если (W == 0.f)
329   Записывает в *this значение Other
330   Возвращает *this
333 Объявляет — TVector<T> ToOther = Other.Center - Center;
334 Объявляет — T DistSqr = ToOther.SizeSquared();
336 Если (FMath::Square(W - Other.W) + UE_KINDA_SMALL_NUMBER >= DistSqr)
339   Если (W < Other.W)
341     Записывает в *this значение Other
344 Иначе
346   Объявляет — T Dist = FMath::Sqrt(DistSqr);
348   Объявляет — TSphere<T> NewSphere;
349   Записывает в NewSphere.W значение (Dist + Other.W + W) * 0.5f
350   Записывает в NewSphere.Center значение Center
352   Если (Dist > UE_SMALL_NUMBER)
354     Обновляет NewSphere.Center операцией += с ToOther * ((NewSphere.W - W) / Dist)
358   Вызывает checkSlow(Other.IsInside(NewSphere, 1.f))
359   Вызывает checkSlow(IsInside(NewSphere, 1.f))
361   Записывает в *this значение NewSphere
364 Возвращает *this
```

<a id="sym-1220300"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 368 · prototype

```
UE::Math::TSphere::TSphere(const TVector<float> * Points,int32 Count)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197280)

Комментарий исходника

```
Forward declarations for complex constructors.
```

<a id="sym-1220301"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 369 · prototype

```
UE::Math::TSphere::TSphere(const TVector<double> * Points,int32 Count)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197281)

Комментарий исходника

```
Forward declarations for complex constructors.
```

<a id="sym-1220302"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 370 · prototype

```
UE::Math::TSphere::TSphere(const TSphere<float> * Spheres,int32 Count)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197283)

Комментарий исходника

```
Forward declarations for complex constructors.
```

<a id="sym-1220303"></a>

## UE::Math::TSphere::TSphere

Source/Runtime/Core/Public/Math/Sphere.h, строка 371 · prototype

```
UE::Math::TSphere::TSphere(const TSphere<double> * Spheres,int32 Count)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197284)

Комментарий исходника

```
Forward declarations for complex constructors.
```

<a id="sym-1220304"></a>

## FMath::ComputeBoundingSphereForCone

Source/Runtime/Core/Public/Math/Sphere.h, строка 394 · function

```
UE::Math::TSphere<FReal> FMath::ComputeBoundingSphereForCone(UE::Math::TVector<FReal> const & ConeOrigin,UE::Math::TVector<FReal> const & ConeDirection,FReal ConeRadius,FReal CosConeAngle,FReal SinConeAngle)
```

AST · строки 394–407

```
397 Объявляет — const FReal COS_PI_OVER_4 = 0.70710678118f;
398 Если (CosConeAngle < COS_PI_OVER_4)
400   Возвращает UE::Math::TSphere<FReal>(ConeOrigin + ConeDirection * ConeRadius * CosConeAngle, ConeRadius * SinConeAngle)
402 Иначе
404   Объявляет — const FReal BoundingRadius = ConeRadius / (2.0f * CosConeAngle);
405   Возвращает UE::Math::TSphere<FReal>(ConeOrigin + ConeDirection * BoundingRadius, BoundingRadius)
```

<a id="sym-1220305"></a>

## SpringMath::SmoothingTimeToDamping

Source/Runtime/Core/Public/Math/SpringMath.h, строка 21 · function

```
float SpringMath::SmoothingTimeToDamping(float SmoothingTime)
```

AST · строки 21–24

```
23 Возвращает 4.0f / FMath::Max(SmoothingTime, UE_SMALL_NUMBER)
```

<a id="sym-1220306"></a>

## SpringMath::DampingToSmoothingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 26 · function

```
float SpringMath::DampingToSmoothingTime(float Damping)
```

AST · строки 26–29

```
28 Возвращает 4.0f / FMath::Max(Damping, UE_SMALL_NUMBER)
```

<a id="sym-1220307"></a>

## SpringMath::ScaleDivMax

Source/Runtime/Core/Public/Math/SpringMath.h, строка 32 · function

```
FVector SpringMath::ScaleDivMax(FVector Lhs,FVector Rhs)
```

AST · строки 32–38

```
34 Возвращает FVector( Lhs.X / FMath::Max(Rhs.X, UE_SMALL_NUMBER), Lhs.Y / FMath::Max(Rhs.Y, UE_SMALL_NUMBER), Lhs.Z / FMath::Max(Rhs.Z, UE_SMALL_NUMBER))
```

<a id="sym-1220308"></a>

## SpringMath::ScaleLog

Source/Runtime/Core/Public/Math/SpringMath.h, строка 41 · function

```
FVector SpringMath::ScaleLog(FVector V)
```

AST · строки 41–47

```
43 Возвращает FVector( FMath::Loge(FMath::Max(V.X, UE_SMALL_NUMBER)), FMath::Loge(FMath::Max(V.Y, UE_SMALL_NUMBER)), FMath::Loge(FMath::Max(V.Z, UE_SMALL_NUMBER)))
```

<a id="sym-1220309"></a>

## SpringMath::ScaleExp

Source/Runtime/Core/Public/Math/SpringMath.h, строка 50 · function

```
FVector SpringMath::ScaleExp(FVector V,double Max=10.0)
```

AST · строки 50–56

```
52 Возвращает FVector( FMath::Exp(FMath::Min(V.X, Max)), FMath::Exp(FMath::Min(V.Y, Max)), FMath::Exp(FMath::Min(V.Z, Max)))
```

<a id="sym-1220310"></a>

## SpringMath::ScaleEerp

Source/Runtime/Core/Public/Math/SpringMath.h, строка 59 · function

```
FVector SpringMath::ScaleEerp(FVector A,FVector B,double Alpha)
```

AST · строки 59–62

```
61 Возвращает ScaleExp(FMath::Lerp(ScaleLog(A), ScaleLog(B), Alpha))
```

<a id="sym-1220311"></a>

## SpringMath::AngleGetShortestArcWith

Source/Runtime/Core/Public/Math/SpringMath.h, строка 65 · function

```
float SpringMath::AngleGetShortestArcWith(float A,float B)
```

AST · строки 65–68

```
67 Возвращает FMath::FindDeltaAngleRadians(B, A) + B
```

<a id="sym-1220312"></a>

## SpringMath::LambertWLower

Source/Runtime/Core/Public/Math/SpringMath.h, строка 71 · function

```
float SpringMath::LambertWLower(const float X)
```

AST · строки 71–119

```
74 Объявляет — const float XValid = FMath::Clamp(X, -1.0f / UE_EULERS_NUMBER + UE_SMALL_NUMBER, -UE_SMALL_NUMBER);
76 Объявляет — const float Redx = 0.625529587f * 0.588108778f + XValid;
79 Если (Redx <= 0.09765625f)
81   Объявляет — const float R = FMath::Sqrt(Redx);
82   Объявляет — float W = -3.30250000e+2f;
83   Записывает в W значение W * R + 3.53563141e+2f
84   Записывает в W значение W * R - 1.91617889e+2f
85   Записывает в W значение W * R + 4.94172478e+1f
86   Записывает в W значение W * R - 1.23464909e+1f
87   Записывает в W значение W * R - 1.38704872e+0f
88   Записывает в W значение W * R - 1.99431837e+0f
89   Записывает в W значение W * R - 1.81044364e+0f
90   Записывает в W значение W * R - 2.33166337e+0f
91   Записывает в W значение W * R - 1.00000000e+0f
92   Возвращает W
95 Иначе
97   Объявляет — const float C0 = +1.68090820e-1f;
98   Объявляет — const float C1 = -2.96497345e-3f;
99   Объявляет — const float C2 = -2.87322998e-2f;
100   Объявляет — const float C3 = +7.07275391e-1f;
102   Объявляет — const float S = FMath::Log2(-XValid) * -UE_LN2 - 1.0f;
103   Объявляет — float T = FMath::Sqrt(S);
104   Объявляет — float W = -1.0f - S - (1.0f / (FMath::Exp2(C2 * T) * (C1 * T) + C3 / T + C0));
106   Если (XValid > -0x1.0p-116f)
108     Объявляет — const float E = FMath::Exp2(W / UE_LN2 + 32.0f);
109     Записывает в W значение -(W * E - 0x1.0p32f * XValid) / (W * E + E) + W
111   Иначе
113     Записывает в T значение W / (1.0f + W)
114     Записывает в W значение T * FMath::Loge(XValid / W) + T
117   Возвращает W
```

<a id="sym-1220313"></a>

## SpringMath::SmoothingTimeToHalfLife

Source/Runtime/Core/Public/Math/SpringMath.h, строка 127 · function

```
float SpringMath::SmoothingTimeToHalfLife(float SmoothingTime)
```

AST · строки 127–130

```
129 Возвращает SmoothingTime * UE_LN2
```

<a id="sym-1220314"></a>

## SpringMath::HalfLifeToSmoothingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 137 · function

```
float SpringMath::HalfLifeToSmoothingTime(float HalfLife)
```

AST · строки 137–140

```
139 Возвращает HalfLife / UE_LN2
```

<a id="sym-1220315"></a>

## SpringMath::SmoothingTimeToStrength

Source/Runtime/Core/Public/Math/SpringMath.h, строка 147 · function

```
float SpringMath::SmoothingTimeToStrength(float SmoothingTime)
```

AST · строки 147–150

```
149 Возвращает 2.0f / FMath::Max(SmoothingTime, UE_SMALL_NUMBER)
```

<a id="sym-1220316"></a>

## SpringMath::StrengthToSmoothingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 157 · function

```
float SpringMath::StrengthToSmoothingTime(float Strength)
```

AST · строки 157–160

```
159 Возвращает 2.0f / FMath::Max(Strength, UE_SMALL_NUMBER)
```

<a id="sym-1220317"></a>

## SpringMath::CriticalSpringDamper

Source/Runtime/Core/Public/Math/SpringMath.h, строка 173 · function

```
void SpringMath::CriticalSpringDamper(T & InOutX,T & InOutV,T TargetX,float SmoothingTime,float DeltaTime)
```

AST · строки 173–194

```
180 Если (SmoothingTime < UE_SMALL_NUMBER)
182   Записывает в InOutX значение TargetX
183   Записывает в InOutV значение T(0)
184   Завершает вызов без значения
187 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
188 Объявляет — T J0 = InOutX - TargetX;
189 Объявляет — T J1 = InOutV + J0 * Y;
190 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
192 Записывает в InOutX значение EyDt * (J0 + J1 * DeltaTime) + TargetX
193 Записывает в InOutV значение EyDt * (InOutV - J1 * Y * DeltaTime)
```

<a id="sym-1220318"></a>

## SpringMath::CriticalSpringDamperAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 204 · function

```
void SpringMath::CriticalSpringDamperAngle(float & InOutAngleRadians,float & InOutAngularVelocityRadians,float TargetAngleRadians,float SmoothingTime,float DeltaTime)
```

AST · строки 204–226

```
211 Если (SmoothingTime < UE_SMALL_NUMBER)
213   Записывает в InOutAngleRadians значение TargetAngleRadians
214   Записывает в InOutAngularVelocityRadians значение 0.0f
215   Завершает вызов без значения
218 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
220 Объявляет — float J0 = FMath::FindDeltaAngleRadians(TargetAngleRadians, InOutAngleRadians);
221 Объявляет — float J1 = InOutAngularVelocityRadians + J0 * Y;
222 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
224 Записывает в InOutAngleRadians значение EyDt * (J0 + J1 * DeltaTime) + TargetAngleRadians
225 Записывает в InOutAngularVelocityRadians значение EyDt * (InOutAngularVelocityRadians - J1 * Y * DeltaTime)
```

<a id="sym-1220319"></a>

## SpringMath::CriticalSpringDamperQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 236 · function

```
void SpringMath::CriticalSpringDamperQuat(FQuat & InOutRotation,FVector & InOutAngularVelocityRadians,const FQuat & TargetRotation,float SmoothingTime,float DeltaTime)
```

AST · строки 236–259

```
243 Если (SmoothingTime < UE_SMALL_NUMBER)
245   Записывает в InOutRotation значение TargetRotation
246   Записывает в InOutAngularVelocityRadians значение FVector::ZeroVector
247   Завершает вызов без значения
250 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
252 Объявляет — FVector J0 = (InOutRotation * TargetRotation.Inverse()).GetShortestArcWith(FQuat::Identity).ToRotationVector();
253 Объявляет — FVector J1 = InOutAngularVelocityRadians + J0 * Y;
255 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
257 Записывает в InOutRotation значение FQuat::MakeFromRotationVector(EyDt * (J0 + J1 * DeltaTime)) * TargetRotation
258 Записывает в InOutAngularVelocityRadians значение EyDt * (InOutAngularVelocityRadians - J1 * Y * DeltaTime)
```

<a id="sym-1220320"></a>

## SpringMath::CriticalSpringDamperScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 269 · function

```
void SpringMath::CriticalSpringDamperScale(FVector & InOutScale,FVector & InOutScalarVelocity,const FVector & TargetScale,float SmoothingTime,float DeltaTime)
```

AST · строки 269–292

```
276 Если (SmoothingTime < UE_SMALL_NUMBER)
278   Записывает в InOutScale значение TargetScale
279   Записывает в InOutScalarVelocity значение FVector::ZeroVector
280   Завершает вызов без значения
283 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
285 Объявляет — FVector J0 = ScaleLog(ScaleDivMax(InOutScale, TargetScale));
286 Объявляет — FVector J1 = InOutScalarVelocity + J0 * Y;
288 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
290 Записывает в InOutScale значение ScaleExp(EyDt * (J0 + J1 * DeltaTime))* TargetScale
291 Записывает в InOutScalarVelocity значение EyDt * (InOutScalarVelocity - J1 * Y * DeltaTime)
```

<a id="sym-1220321"></a>

## SpringMath::CriticalDecay

Source/Runtime/Core/Public/Math/SpringMath.h, строка 304 · function

```
void SpringMath::CriticalDecay(T & InOutX,T & InOutV,float SmoothingTime,float DeltaTime)
```

AST · строки 304–324

```
310 Если (SmoothingTime < UE_SMALL_NUMBER)
312   Записывает в InOutX значение T(0)
313   Записывает в InOutV значение T(0)
314   Завершает вызов без значения
317 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
318 Объявляет — T J0 = InOutX;
319 Объявляет — T J1 = InOutV + J0 * Y;
320 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
322 Записывает в InOutX значение EyDt * (J0 + J1 * DeltaTime)
323 Записывает в InOutV значение EyDt * (InOutV - J1 * Y * DeltaTime)
```

<a id="sym-1220322"></a>

## SpringMath::CriticalDecayAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 333 · function

```
void SpringMath::CriticalDecayAngle(float & InOutAngleRadians,float & InOutAngularVelocityRadians,float SmoothingTime,float DeltaTime)
```

AST · строки 333–354

```
339 Если (SmoothingTime < UE_SMALL_NUMBER)
341   Записывает в InOutAngleRadians значение 0.0f
342   Записывает в InOutAngularVelocityRadians значение 0.0f
343   Завершает вызов без значения
346 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
348 Объявляет — float J0 = InOutAngleRadians;
349 Объявляет — float J1 = InOutAngularVelocityRadians + J0 * Y;
350 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
352 Записывает в InOutAngleRadians значение EyDt * (J0 + J1 * DeltaTime)
353 Записывает в InOutAngularVelocityRadians значение EyDt * (InOutAngularVelocityRadians - J1 * Y * DeltaTime)
```

<a id="sym-1220323"></a>

## SpringMath::CriticalDecayQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 363 · function

```
void SpringMath::CriticalDecayQuat(FQuat & InOutRotation,FVector & InOutAngularVelocityRadians,float SmoothingTime,float DeltaTime)
```

AST · строки 363–385

```
369 Если (SmoothingTime < UE_SMALL_NUMBER)
371   Записывает в InOutRotation значение FQuat::Identity
372   Записывает в InOutAngularVelocityRadians значение FVector::ZeroVector
373   Завершает вызов без значения
376 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
378 Объявляет — FVector J0 = InOutRotation.GetShortestArcWith(FQuat::Identity).ToRotationVector();
379 Объявляет — FVector J1 = InOutAngularVelocityRadians + J0 * Y;
381 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
383 Записывает в InOutRotation значение FQuat::MakeFromRotationVector(EyDt * (J0 + J1 * DeltaTime))
384 Записывает в InOutAngularVelocityRadians значение EyDt * (InOutAngularVelocityRadians - J1 * Y * DeltaTime)
```

<a id="sym-1220324"></a>

## SpringMath::CriticalDecayScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 394 · function

```
void SpringMath::CriticalDecayScale(FVector & InOutScale,FVector & InOutScalarVelocity,float SmoothingTime,float DeltaTime)
```

AST · строки 394–416

```
400 Если (SmoothingTime < UE_SMALL_NUMBER)
402   Записывает в InOutScale значение FVector::OneVector
403   Записывает в InOutScalarVelocity значение FVector::ZeroVector
404   Завершает вызов без значения
407 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
409 Объявляет — FVector J0 = ScaleLog(InOutScale);
410 Объявляет — FVector J1 = InOutScalarVelocity + J0 * Y;
412 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
414 Записывает в InOutScale значение ScaleExp(EyDt * (J0 + J1 * DeltaTime))
415 Записывает в InOutScalarVelocity значение EyDt * (InOutScalarVelocity - J1 * Y * DeltaTime)
```

<a id="sym-1220325"></a>

## SpringMath::CriticalDoubleSpringDamper

Source/Runtime/Core/Public/Math/SpringMath.h, строка 431 · function

```
void SpringMath::CriticalDoubleSpringDamper(T & InOutX,T & InOutV,T & InOutXi,T & InOutVi,T TargetX,float SmoothingTime,float DeltaTime)
```

AST · строки 431–442

```
440 Вызывает CriticalSpringDamper(InOutXi, InOutVi, TargetX, SmoothingTime / 2.0f, DeltaTime)
441 Вызывает CriticalSpringDamper(InOutX, InOutV, InOutXi, SmoothingTime / 2.0f, DeltaTime)
```

<a id="sym-1220326"></a>

## SpringMath::CriticalDoubleSpringDamperAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 454 · function

```
void SpringMath::CriticalDoubleSpringDamperAngle(float & InOutAngleRadians,float & InOutAngularVelocityRadians,float & InOutIntermediateAngleRadians,float & InOutIntermediateAngularVelocityRadians,float TargetAngleRadians,float SmoothingTime,float DeltaTime)
```

AST · строки 454–465

```
463 Вызывает CriticalSpringDamperAngle(InOutIntermediateAngleRadians, InOutIntermediateAngularVelocityRadians, TargetAngleRadians, SmoothingTime / 2.0f, DeltaTime)
464 Вызывает CriticalSpringDamperAngle(InOutAngleRadians, InOutAngularVelocityRadians, InOutIntermediateAngleRadians, SmoothingTime / 2.0f, DeltaTime)
```

<a id="sym-1220327"></a>

## SpringMath::CriticalDoubleSpringDamperQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 477 · function

```
void SpringMath::CriticalDoubleSpringDamperQuat(FQuat & InOutRotation,FVector & InOutAngularVelocityRadians,FQuat & InOutIntermediateRotation,FVector & InOutIntermediateAngularVelocityRadians,const FQuat & TargetRotation,float SmoothingTime,float DeltaTime)
```

AST · строки 477–488

```
486 Вызывает CriticalSpringDamperQuat(InOutIntermediateRotation, InOutIntermediateAngularVelocityRadians, TargetRotation, SmoothingTime / 2.0f, DeltaTime)
487 Вызывает CriticalSpringDamperQuat(InOutRotation, InOutAngularVelocityRadians, InOutIntermediateRotation, SmoothingTime / 2.0f, DeltaTime)
```

<a id="sym-1220328"></a>

## SpringMath::CriticalDoubleSpringDamperScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 500 · function

```
void SpringMath::CriticalDoubleSpringDamperScale(FVector & InOutScale,FVector & InOutScalarVelocity,FVector & InOutIntermediateScale,FVector & InOutIntermediateScalarVelocity,const FVector & TargetScale,float SmoothingTime,float DeltaTime)
```

AST · строки 500–511

```
509 Вызывает CriticalSpringDamperScale(InOutIntermediateScale, InOutIntermediateScalarVelocity, TargetScale, SmoothingTime / 2.0f, DeltaTime)
510 Вызывает CriticalSpringDamperScale(InOutScale, InOutScalarVelocity, InOutIntermediateScale, SmoothingTime / 2.0f, DeltaTime)
```

<a id="sym-1220329"></a>

## SpringMath::VelocitySpringDamperF

Source/Runtime/Core/Public/Math/SpringMath.h, строка 525 · function

```
void SpringMath::VelocitySpringDamperF(TFloat & InOutX,TFloat & InOutV,TFloat & InOutXi,TFloat TargetX,TFloat MaxSpeed,float SmoothingTime,float DeltaTime)
```

AST · строки 525–552

```
534 Операция — static_assert(std::is_floating_point_v<TFloat>, "TFloat must be floating point");
536 Записывает в MaxSpeed значение FMath::Max(MaxSpeed, 0.0f)
538 Объявляет — TFloat XDiff = ((TargetX - InOutXi) > 0.0f ? 1.0f : -1.0f) * MaxSpeed;
542 Объявляет — float TGoalFuture = SmoothingTime;
543 Объявляет — TFloat XGoalFuture = FMath::Abs(TargetX - InOutXi) > TGoalFuture * MaxSpeed ? InOutXi + XDiff * TGoalFuture : TargetX;
547 Вызывает CriticalSpringDamper(InOutX, InOutV, XGoalFuture, SmoothingTime, DeltaTime)
549 Записывает в InOutXi значение FMath::Abs(TargetX - InOutXi) > DeltaTime * MaxSpeed ? InOutXi + XDiff * DeltaTime : TargetX
```

<a id="sym-1220330"></a>

## SpringMath::VelocitySpringDamper

Source/Runtime/Core/Public/Math/SpringMath.h, строка 567 · function

```
void SpringMath::VelocitySpringDamper(TVector & InOutX,TVector & InOutV,TVector & InOutXi,TVector TargetX,float MaxSpeed,float SmoothingTime,float DeltaTime)
```

AST · строки 567–592

```
576 Объявляет — TVector XDiff = TargetX - InOutXi;
577 Объявляет — float XDiffLength = XDiff.Length();
578 Объявляет — TVector XDiffDir = XDiffLength > FLT_EPSILON ? XDiff / XDiffLength : TVector::ZeroVector;
582 Объявляет — float TGoalFuture = SmoothingTime;
583 Объявляет — TVector XGoalFuture = XDiffLength > TGoalFuture * MaxSpeed ? InOutXi + (XDiffDir * MaxSpeed) * TGoalFuture : TargetX;
587 Вызывает CriticalSpringDamper(InOutX, InOutV, XGoalFuture, SmoothingTime, DeltaTime)
589 Записывает в InOutXi значение XDiffLength > DeltaTime * MaxSpeed ? InOutXi + XDiffDir * MaxSpeed * DeltaTime : TargetX
```

<a id="sym-1220331"></a>

## SpringMath::SpringCharacterUpdate

Source/Runtime/Core/Public/Math/SpringMath.h, строка 607 · function

```
void SpringMath::SpringCharacterUpdate(TVector & InOutPosition,TVector & InOutVelocity,TVector & InOutAcceleration,const TVector & TargetVelocity,float SmoothingTime,float DeltaTime,float VDeadzone=1e-2f,float ADeadzone=1e-4f)
```

AST · строки 607–637

```
617 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
618 Объявляет — TVector J0 = InOutVelocity - TargetVelocity;
619 Объявляет — TVector J1 = InOutAcceleration + J0 * Y;
620 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
622 Записывает в InOutPosition значение EyDt * (((-J1) / (Y * Y)) + ((-J0 - J1 * DeltaTime) / Y)) + (J1 / (Y * Y)) + J0 / Y + TargetVelocity * DeltaTime + InOutPosition
624 Записывает в InOutVelocity значение EyDt * (J0 + J1 * DeltaTime) + TargetVelocity
625 Записывает в InOutAcceleration значение EyDt * (InOutAcceleration - J1 * Y * DeltaTime)
627 Если ((TargetVelocity - InOutVelocity).SquaredLength() < FMath::Square(VDeadzone))
630   Записывает в InOutVelocity значение TargetVelocity
632   Если (InOutAcceleration.SquaredLength() < FMath::Square(ADeadzone))
634     Записывает в InOutAcceleration значение TVector::ZeroVector
```

<a id="sym-1220332"></a>

## SpringMath::SpringCharacterPredict

Source/Runtime/Core/Public/Math/SpringMath.h, строка 656 · function

```
void SpringMath::SpringCharacterPredict(TArrayView<TVector> OutPredictedPositions,TArrayView<TVector> OutPredictedVelocities,TArrayView<TVector> OutPredictedAccelerations,const TVector & CurrentPosition,const TVector & CurrentVelocity,const TVector & CurrentAcceleration,const TVector & TargetVelocity,float SmoothingTime,float SecondsPerPredictionStep,float VDeadzone=1e-2f,float ADeadzone=1e-4f)
```

AST · строки 656–687

```
669 Объявляет — int32 PredictCount = OutPredictedPositions.Num();
670 Вызывает check(PredictCount > 0)
671 Вызывает check(OutPredictedVelocities.Num() == PredictCount)
672 Вызывает check(OutPredictedAccelerations.Num() == PredictCount)
674 Цикл — for (int32 i = 0; i < PredictCount; i++)
676   Записывает в OutPredictedPositions[i] значение CurrentPosition
677   Записывает в OutPredictedVelocities[i] значение CurrentVelocity
678   Записывает в OutPredictedAccelerations[i] значение CurrentAcceleration
681 Цикл — for (int32 i = 0; i < PredictCount; i++)
683   Объявляет — const float PredictTime = (float)(i + 1) * SecondsPerPredictionStep;
684   Вызывает SpringCharacterUpdate(OutPredictedPositions[i], OutPredictedVelocities[i], OutPredictedAccelerations[i], TargetVelocity, SmoothingTime, PredictTime, VDeadzone, ADeadzone)
```

<a id="sym-1220333"></a>

## SpringMath::SpringCharacterStoppingInflectionTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 690 · function

```
TOptional<float> SpringMath::SpringCharacterStoppingInflectionTime(const float InitialVelocity,const float InitialAcceleration,const float SmoothingTime)
```

AST · строки 690–703

```
692 Объявляет — const float V = InitialVelocity;
693 Объявляет — const float A = InitialAcceleration;
694 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
695 Объявляет — const float Denom = A + V * Y;
697 Если (FMath::Abs(Denom) < UE_SMALL_NUMBER)
699   Возвращает TOptional<float>()
702 Возвращает -V / Denom > 0.0f ? -V / Denom : TOptional<float>()
```

<a id="sym-1220334"></a>

## SpringMath::SpringCharacterStoppingDistance

Source/Runtime/Core/Public/Math/SpringMath.h, строка 706 · function

```
float SpringMath::SpringCharacterStoppingDistance(const float InitialVelocity,const float InitialAcceleration,const float SmoothingTime)
```

AST · строки 706–730

```
708 Объявляет — const float V = InitialVelocity;
709 Объявляет — const float A = InitialAcceleration;
710 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
712 Если (FMath::Abs(A) < UE_SMALL_NUMBER)
714   Возвращает 2.0f * FMath::Abs(V) / FMath::Max(Y, UE_SMALL_NUMBER)
717 Объявляет — const float I0 = (V * Y * 2 + A) / FMath::Max(Y * Y, UE_SMALL_NUMBER);
719 Объявляет — const TOptional<float> T = SpringCharacterStoppingInflectionTime(V, A, SmoothingTime);
721 Если (!T.IsSet())
723   Возвращает FMath::Abs(I0)
725 Иначе
727   Объявляет — const float IT = (FMath::Exp(-Y * T.GetValue()) / FMath::Max(Y * Y, UE_SMALL_NUMBER)) * (T.GetValue() * A * Y + V * Y * (T.GetValue() * Y + 2.0f) + A);
728   Возвращает FMath::Abs(I0 - IT) + FMath::Abs(IT)
```

<a id="sym-1220335"></a>

## SpringMath::SpringCharacterStoppingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 733 · function

```
float SpringMath::SpringCharacterStoppingTime(const float InitialVelocity,const float SmoothingTime,const float VelocityThreshold=10.0f)
```

AST · строки 733–740

```
735 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
737 Объявляет — const float VRatio = FMath::Abs(VelocityThreshold) / FMath::Max(FMath::Abs(InitialVelocity), UE_SMALL_NUMBER);
739 Возвращает -(LambertWLower(-VRatio / UE_EULERS_NUMBER) + 1.0f) / FMath::Max(Y, UE_SMALL_NUMBER)
```

<a id="sym-1220336"></a>

## SpringMath::SpringCharacterSmoothingTimeFromStoppingDistance

Source/Runtime/Core/Public/Math/SpringMath.h, строка 743 · function

```
float SpringMath::SpringCharacterSmoothingTimeFromStoppingDistance(const float InitialVelocity,const float StoppingDistance)
```

AST · строки 743–746

```
745 Возвращает DampingToSmoothingTime(4.0f * FMath::Abs(InitialVelocity) / FMath::Max(StoppingDistance, UE_SMALL_NUMBER))
```

<a id="sym-1220337"></a>

## SpringMath::SpringCharacterSmoothingTimeFromStoppingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 749 · function

```
float SpringMath::SpringCharacterSmoothingTimeFromStoppingTime(const float InitialVelocity,const float StoppingTime,const float VelocityThreshold=10.0f)
```

AST · строки 749–754

```
751 Объявляет — const float VRatio = FMath::Clamp(FMath::Abs(VelocityThreshold) / FMath::Max(FMath::Abs(InitialVelocity), UE_SMALL_NUMBER), UE_SMALL_NUMBER, 1.0f - UE_SMALL_NUMBER);
753 Возвращает DampingToSmoothingTime(2.0f * -(LambertWLower(-VRatio / UE_EULERS_NUMBER) + 1.0f) / FMath::Max(StoppingTime, UE_SMALL_NUMBER))
```

<a id="sym-1220338"></a>

## SpringMath::SpringCharacterStartingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 757 · function

```
float SpringMath::SpringCharacterStartingTime(const float TargetVelocity,const float SmoothingTime,const float VelocityThreshold=10.0f)
```

AST · строки 757–765

```
759 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
762 Объявляет — const float VRatio = FMath::Abs(VelocityThreshold) / FMath::Max(FMath::Abs(TargetVelocity), UE_SMALL_NUMBER);
764 Возвращает -(LambertWLower(-VRatio / UE_EULERS_NUMBER) + 1.0f) / FMath::Max(Y, UE_SMALL_NUMBER)
```

<a id="sym-1220339"></a>

## SpringMath::SpringCharacterStartingDistance

Source/Runtime/Core/Public/Math/SpringMath.h, строка 768 · function

```
float SpringMath::SpringCharacterStartingDistance(const float TargetVelocity,const float SmoothingTime,const float VelocityThreshold=10.0f)
```

AST · строки 768–775

```
770 Объявляет — const float V = FMath::Abs(TargetVelocity);
771 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
772 Объявляет — const float T = SpringCharacterStartingTime(V, SmoothingTime, VelocityThreshold);
774 Возвращает FMath::Exp(-Y * T) * ((2.0f * V) / FMath::Max(Y, UE_SMALL_NUMBER) + V * T) - (2.0f * V) / FMath::Max(Y, UE_SMALL_NUMBER) + V * T
```

<a id="sym-1220340"></a>

## SpringMath::SpringCharacterSmoothingTimeFromStartingTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 778 · function

```
float SpringMath::SpringCharacterSmoothingTimeFromStartingTime(const float TargetVelocity,const float StartingTime,const float VelocityThreshold=10.0f)
```

Возвращает результат SpringCharacterSmoothingTimeFromStoppingTime с аргументами TargetVelocity, StartingTime, VelocityThreshold. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–782

```
781 Возвращает SpringCharacterSmoothingTimeFromStoppingTime(TargetVelocity, StartingTime, VelocityThreshold)
```

<a id="sym-1220341"></a>

## SpringMath::SpringCharacterSmoothingTimeFromStartingDistance

Source/Runtime/Core/Public/Math/SpringMath.h, строка 785 · function

```
float SpringMath::SpringCharacterSmoothingTimeFromStartingDistance(const float TargetVelocity,const float StartingDistance,const float VelocityThreshold=10.0f)
```

AST · строки 785–793

```
787 Объявляет — const float VRatio = FMath::Abs(VelocityThreshold) / FMath::Max(FMath::Abs(TargetVelocity), UE_SMALL_NUMBER);
789 Объявляет — const float W = -(LambertWLower(-VRatio / UE_EULERS_NUMBER) + 1.0f);
791 Объявляет — const float V = FMath::Abs(TargetVelocity);
792 Возвращает DampingToSmoothingTime((2.0f * FMath::Exp(-W) * V * (2.0f + W) + 2.0f * V * (W - 2.0f)) / FMath::Max(StartingDistance, UE_SMALL_NUMBER))
```

<a id="sym-1220342"></a>

## SpringMath::SpringCharacterMaximumAccelerationTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 796 · function

```
TOptional<float> SpringMath::SpringCharacterMaximumAccelerationTime(const float InitialVelocity,const float InitialAcceleration,const float TargetVelocity,const float SmoothingTime)
```

AST · строки 796–808

```
798 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
799 Объявляет — const float J0 = InitialVelocity - TargetVelocity;
800 Объявляет — const float J1 = InitialAcceleration + J0 * Y;
801 Объявляет — const float Denom = J1 * Y;
802 Если (FMath::Abs(Denom) < UE_SMALL_NUMBER)
804   Возвращает TOptional<float>()
807 Возвращает (J1 + InitialAcceleration) / Denom > 0.0f ? (J1 + InitialAcceleration) / Denom : TOptional<float>()
```

<a id="sym-1220343"></a>

## SpringMath::SpringCharacterMaximumAcceleration

Source/Runtime/Core/Public/Math/SpringMath.h, строка 811 · function

```
float SpringMath::SpringCharacterMaximumAcceleration(const float InitialVelocity,const float InitialAcceleration,const float TargetVelocity,const float SmoothingTime)
```

AST · строки 811–826

```
813 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
814 Объявляет — const float J0 = InitialVelocity - TargetVelocity;
815 Объявляет — const float J1 = InitialAcceleration + J0 * Y;
816 Объявляет — const TOptional<float> T = SpringCharacterMaximumAccelerationTime(InitialVelocity, InitialAcceleration, TargetVelocity, SmoothingTime);
818 Если (T.IsSet())
820   Возвращает FMath::Max(FMath::Abs(InitialAcceleration), FMath::Abs(FMath::Exp(-Y * T.GetValue()) * (InitialAcceleration - J1 * Y * T.GetValue())))
822 Иначе
824   Возвращает FMath::Abs(InitialAcceleration)
```

<a id="sym-1220344"></a>

## SpringMath::SpringCharacterSmoothingTimeFromMaximumAcceleration

Source/Runtime/Core/Public/Math/SpringMath.h, строка 829 · function

```
float SpringMath::SpringCharacterSmoothingTimeFromMaximumAcceleration(const float InitialVelocity,const float TargetVelocity,const float MaximumAcceleration)
```

AST · строки 829–832

```
831 Возвращает DampingToSmoothingTime(2.0f * ((FMath::Abs(MaximumAcceleration) / FMath::Max(FMath::Abs(TargetVelocity - InitialVelocity), UE_SMALL_NUMBER)) * UE_EULERS_NUMBER))
```

<a id="sym-1220345"></a>

## SpringMath::SpringCharacterMaximumAngularVelocityTime

Source/Runtime/Core/Public/Math/SpringMath.h, строка 835 · function

```
TOptional<float> SpringMath::SpringCharacterMaximumAngularVelocityTime(const float InitialAngle,const float InitialAngularVelocity,const float TargetAngle,const float SmoothingTime)
```

AST · строки 835–847

```
837 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
838 Объявляет — const float J0 = FMath::FindDeltaAngleRadians(TargetAngle, InitialAngle);
839 Объявляет — const float J1 = InitialAngularVelocity + J0 * Y;
840 Объявляет — const float Denom = J1 * Y;
841 Если (FMath::Abs(Denom) < UE_SMALL_NUMBER)
843   Возвращает TOptional<float>()
846 Возвращает (J1 + InitialAngularVelocity) / Denom > 0.0f ? (J1 + InitialAngularVelocity) / Denom : TOptional<float>()
```

<a id="sym-1220346"></a>

## SpringMath::SpringCharacterMaximumAngularVelocity

Source/Runtime/Core/Public/Math/SpringMath.h, строка 850 · function

```
float SpringMath::SpringCharacterMaximumAngularVelocity(const float InitialAngle,const float InitialAngularVelocity,const float TargetAngle,const float SmoothingTime)
```

AST · строки 850–865

```
852 Объявляет — const float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
853 Объявляет — const float J0 = FMath::FindDeltaAngleRadians(TargetAngle, InitialAngle);
854 Объявляет — const float J1 = InitialAngularVelocity + J0 * Y;
855 Объявляет — const TOptional<float> T = SpringCharacterMaximumAngularVelocityTime(InitialAngle, InitialAngularVelocity, TargetAngle, SmoothingTime);
857 Если (T.IsSet())
859   Возвращает FMath::Max(FMath::Abs(InitialAngularVelocity), FMath::Abs(FMath::Exp(-Y * T.GetValue()) * (InitialAngularVelocity - J1 * Y * T.GetValue())))
861 Иначе
863   Возвращает FMath::Abs(InitialAngularVelocity)
```

<a id="sym-1220347"></a>

## SpringMath::SpringCharacterSmoothingTimeFromMaximumAngularVelocity

Source/Runtime/Core/Public/Math/SpringMath.h, строка 868 · function

```
float SpringMath::SpringCharacterSmoothingTimeFromMaximumAngularVelocity(const float InitialAngle,const float TargetAngle,const float MaximumAngularVelocity)
```

AST · строки 868–871

```
870 Возвращает DampingToSmoothingTime(2.0f * ((FMath::Abs(MaximumAngularVelocity) / FMath::Max(FMath::Abs(FMath::FindDeltaAngleRadians(InitialAngle, TargetAngle)), UE_SMALL_NUMBER)) * UE_EULERS_NUMBER))
```

<a id="sym-1220348"></a>

## SpringMath::VelocitySpringCharacterUpdate

Source/Runtime/Core/Public/Math/SpringMath.h, строка 890 · function

```
void SpringMath::VelocitySpringCharacterUpdate(TVector & InOutPosition,TVector & InOutVelocity,TVector & InOutVelocityIntermediate,TVector & InOutAcceleration,TVector TargetVelocity,float SmoothingTime,float MaxAcceleration,float DeltaTime,float VDeadzone=1e-2f,float ADeadzone=1e-4f)
```

AST · строки 890–936

```
902 Объявляет — TVector VDiff = TargetVelocity - InOutVelocityIntermediate;
903 Объявляет — float VDiffLength = VDiff.Length();
904 Объявляет — TVector VDiffDir = VDiffLength > 0.0001f ? VDiff / VDiffLength : TVector::ZeroVector;
908 Объявляет — float TGoalFuture = SmoothingTime;
909 Объявляет — TVector MaxVFuture = VDiffLength > TGoalFuture * MaxAcceleration ? InOutVelocityIntermediate + (VDiffDir * MaxAcceleration) * TGoalFuture : TargetVelocity;
913 Объявляет — float Y = SmoothingTimeToDamping(SmoothingTime) / 2.0f;
914 Объявляет — TVector J0 = InOutVelocity - MaxVFuture;
915 Объявляет — TVector J1 = InOutAcceleration + J0 * Y;
916 Объявляет — float EyDt = FMath::InvExpApprox(Y * DeltaTime);
918 Записывает в InOutPosition значение EyDt * (((-J1) / (Y * Y)) + ((-J0 - J1 * DeltaTime) / Y)) + (J1 / (Y * Y)) + J0 / Y + MaxVFuture * DeltaTime + InOutPosition
920 Записывает в InOutVelocity значение EyDt * (J0 + J1 * DeltaTime) + MaxVFuture
921 Записывает в InOutAcceleration значение EyDt * (InOutAcceleration - J1 * Y * DeltaTime)
922 Записывает в InOutVelocityIntermediate значение VDiffLength > DeltaTime * MaxAcceleration ? InOutVelocityIntermediate + VDiffDir * MaxAcceleration * DeltaTime : TargetVelocity
926 Если ((TargetVelocity - InOutVelocity).SquaredLength() < FMath::Square(VDeadzone))
929   Записывает в InOutVelocity значение TargetVelocity
931   Если (InOutAcceleration.SquaredLength() < FMath::Square(ADeadzone))
933     Записывает в InOutAcceleration значение TVector::ZeroVector
```

<a id="sym-1220349"></a>

## SpringMath::VelocitySpringCharacterPredict

Source/Runtime/Core/Public/Math/SpringMath.h, строка 958 · function

```
void SpringMath::VelocitySpringCharacterPredict(TArrayView<TVector> OutPredictedPositions,TArrayView<TVector> OutPredictedVelocities,TArrayView<TVector> OutPredictedIntermediateVelocities,TArrayView<TVector> OutPredictedAccelerations,const TVector & CurrentPosition,const TVector & CurrentVelocity,const TVector & CurrentIntermediateVelocity,const TVector & CurrentAcceleration,const TVector & TargetVelocity,float SmoothingTime,float MaxAcceleration,float SecondsPerPredictionStep,float VDeadzone=1e-2f,float ADeadzone=1e-4f)
```

AST · строки 958–1002

```
974 Объявляет — int32 PredictCount = OutPredictedPositions.Num();
975 Вызывает check(PredictCount > 0)
976 Вызывает check(OutPredictedVelocities.Num() == PredictCount)
977 Вызывает check(OutPredictedAccelerations.Num() == PredictCount)
978 Вызывает check(OutPredictedIntermediateVelocities.Num() == PredictCount)
980 Цикл — for (int32 i = 0; i < PredictCount; i++)
982   Записывает в OutPredictedPositions[i] значение CurrentPosition
983   Записывает в OutPredictedVelocities[i] значение CurrentVelocity
984   Записывает в OutPredictedIntermediateVelocities[i] значение CurrentIntermediateVelocity
985   Записывает в OutPredictedAccelerations[i] значение CurrentAcceleration
988 Цикл — for (int32 i = 0; i < PredictCount; i++)
990   Объявляет — const float PredictTime = (float)(i + 1) * SecondsPerPredictionStep;
991   Вызывает VelocitySpringCharacterUpdate(OutPredictedPositions[i], OutPredictedVelocities[i], OutPredictedIntermediateVelocities[i], OutPredictedAccelerations[i], TargetVelocity, SmoothingTime, MaxAcceleration, PredictTime, VDeadzone, ADeadzone)
```

<a id="sym-1220350"></a>

## SpringMath::CriticalSpringDamperQuatPredict

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1015 · function

```
void SpringMath::CriticalSpringDamperQuatPredict(TArrayView<FQuat> OutPredictedRotations,TArrayView<FVector> OutPredictedAngularVelocities,int32 PredictCount,const FQuat & CurrentRotation,const FVector & CurrentAngularVelocity,const FQuat & TargetRotation,float SmoothingTime,float SecondsPerPredictionStep)
```

AST · строки 1015–1033

```
1019 Вызывает check(OutPredictedRotations.Num() == PredictCount)
1020 Вызывает check(OutPredictedAngularVelocities.Num() == PredictCount)
1022 Цикл — for (int32 i = 0; i < PredictCount; i++)
1024   Записывает в OutPredictedRotations[i] значение CurrentRotation
1025   Записывает в OutPredictedAngularVelocities[i] значение CurrentAngularVelocity
1028 Цикл — for (int32 i = 0; i < PredictCount; i++)
1030   Объявляет — const float PredictTime = (float)(i + 1) * SecondsPerPredictionStep;
1031   Вызывает CriticalSpringDamperQuat(OutPredictedRotations[i], OutPredictedAngularVelocities[i], TargetRotation, SmoothingTime, PredictTime)
```

<a id="sym-1220351"></a>

## SpringMath::ExponentialSmoothingApproxQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1043 · function

```
void SpringMath::ExponentialSmoothingApproxQuat(FQuat & InOutRotation,const FQuat & InTargetRotation,const float InDeltaTime,const float SmoothingTime)
```

AST · строки 1043–1053

```
1045 Если (SmoothingTime > UE_SMALL_NUMBER)
1047   Записывает в InOutRotation значение FQuat::Slerp(InOutRotation, InTargetRotation, 1.0f - FMath::InvExpApprox(InDeltaTime / SmoothingTime))
1049 Иначе
1051   Записывает в InOutRotation значение InTargetRotation
```

<a id="sym-1220352"></a>

## SpringMath::ExponentialSmoothingApproxAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1063 · function

```
void SpringMath::ExponentialSmoothingApproxAngle(float & InOutAngleRadians,const float & InTargetAngleRadians,const float InDeltaTime,const float SmoothingTime)
```

AST · строки 1063–1073

```
1065 Если (SmoothingTime > UE_SMALL_NUMBER)
1067   Обновляет InOutAngleRadians операцией += с FMath::FindDeltaAngleRadians(InOutAngleRadians, InTargetAngleRadians) * (1.0f - FMath::InvExpApprox(InDeltaTime / SmoothingTime))
1069 Иначе
1071   Записывает в InOutAngleRadians значение InTargetAngleRadians
```

<a id="sym-1220353"></a>

## SpringMath::ExponentialSmoothingApproxScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1083 · function

```
void SpringMath::ExponentialSmoothingApproxScale(FVector & InOutScale,const FVector & InTargetScale,const float InDeltaTime,const float SmoothingTime)
```

AST · строки 1083–1093

```
1085 Если (SmoothingTime > UE_SMALL_NUMBER)
1087   Записывает в InOutScale значение ScaleEerp(InOutScale, InTargetScale, 1.0f - FMath::InvExpApprox(InDeltaTime / SmoothingTime))
1089 Иначе
1091   Записывает в InOutScale значение InTargetScale
```

<a id="sym-1220354"></a>

## SpringMath::TrackVelocity

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1103 · function

```
void SpringMath::TrackVelocity(TValue & InOutValue,TValue & InOutVelocity,const TValue & InValue,float DeltaTime)
```

AST · строки 1103–1107

```
1105 Записывает в InOutVelocity значение DeltaTime > UE_SMALL_NUMBER ? (InValue - InOutValue) / DeltaTime : TValue(0.0)
1106 Записывает в InOutValue значение InValue
```

<a id="sym-1220355"></a>

## SpringMath::TrackVelocityQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1116 · function

```
void SpringMath::TrackVelocityQuat(FQuat & InOutValue,FVector & InOutVelocity,FQuat InValue,float DeltaTime)
```

AST · строки 1116–1120

```
1118 Записывает в InOutVelocity значение DeltaTime > UE_SMALL_NUMBER ? (InValue * InOutValue.Inverse()).GetShortestArcWith(FQuat::Identity).ToRotationVector() / DeltaTime : FVector::ZeroVector
1119 Записывает в InOutValue значение InValue
```

<a id="sym-1220356"></a>

## SpringMath::TrackVelocityAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1129 · function

```
void SpringMath::TrackVelocityAngle(float & InOutValue,float & InOutVelocity,float InValue,float DeltaTime)
```

AST · строки 1129–1133

```
1131 Записывает в InOutVelocity значение DeltaTime > UE_SMALL_NUMBER ? FMath::FindDeltaAngleRadians(InOutValue, InValue) / DeltaTime : 0.0f
1132 Записывает в InOutValue значение InValue
```

<a id="sym-1220357"></a>

## SpringMath::TrackVelocityScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1142 · function

```
void SpringMath::TrackVelocityScale(FVector & InOutValue,FVector & InOutVelocity,FVector InValue,float DeltaTime)
```

AST · строки 1142–1146

```
1144 Записывает в InOutVelocity значение DeltaTime > UE_SMALL_NUMBER ? ScaleLog(ScaleDivMax(InValue, InOutValue)) / DeltaTime : FVector::ZeroVector
1145 Записывает в InOutValue значение InValue
```

<a id="sym-1220358"></a>

## SpringMath::SpringInertializeApply

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1159 · function

```
void SpringMath::SpringInertializeApply(TValue & InOutValue,TValue & InOutVelocity,const TValue & InValueOffset,const TValue & InVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1159–1174

```
1167 Объявляет — TValue ValueOffset = InValueOffset;
1168 Объявляет — TValue VelocityOffset = InVelocityOffset;
1170 Вызывает CriticalDecay<TValue>(ValueOffset, VelocityOffset, SmoothingTime, TimeSinceTransition)
1172 Обновляет InOutValue операцией += с ValueOffset
1173 Обновляет InOutVelocity операцией += с VelocityOffset
```

<a id="sym-1220359"></a>

## SpringMath::SpringInertializeTransition

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1188 · function

```
void SpringMath::SpringInertializeTransition(TValue & InOutValueOffset,TValue & InOutVelocityOffset,const TValue & InSrcValue,const TValue & InSrcVelocity,const TValue & InDstValue,const TValue & InDstVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1188–1205

```
1198 Объявляет — TValue ValueOffset = InOutValueOffset;
1199 Объявляет — TValue VelocityOffset = InOutVelocityOffset;
1201 Вызывает CriticalDecay<TValue>(ValueOffset, VelocityOffset, SmoothingTime, TimeSinceTransition)
1203 Записывает в InOutValueOffset значение InSrcValue + ValueOffset - InDstValue
1204 Записывает в InOutVelocityOffset значение InSrcVelocity + VelocityOffset - InDstVelocity
```

<a id="sym-1220360"></a>

## SpringMath::SpringInertializeApplyQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1216 · function

```
void SpringMath::SpringInertializeApplyQuat(FQuat & InOutRotation,FVector & InOutAngularVelocity,const FQuat & InRotationOffset,const FVector & InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1216–1231

```
1224 Объявляет — FQuat RotationOffset = InRotationOffset;
1225 Объявляет — FVector AngularVelocityOffset = InAngularVelocityOffset;
1227 Вызывает CriticalDecayQuat(RotationOffset, AngularVelocityOffset, SmoothingTime, TimeSinceTransition)
1229 Записывает в InOutRotation значение RotationOffset * InOutRotation
1230 Обновляет InOutAngularVelocity операцией += с AngularVelocityOffset
```

<a id="sym-1220361"></a>

## SpringMath::SpringInertializeTransitionQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1244 · function

```
void SpringMath::SpringInertializeTransitionQuat(FQuat & InOutRotationOffset,FVector & InOutAngularVelocityOffset,const FQuat & InSrcRotation,const FVector & InSrcAngularVelocity,const FQuat & InDstRotation,const FVector & InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1244–1261

```
1254 Объявляет — FQuat RotationOffset = InOutRotationOffset;
1255 Объявляет — FVector AngularVelocityOffset = InOutAngularVelocityOffset;
1257 Вызывает CriticalDecayQuat(RotationOffset, AngularVelocityOffset, SmoothingTime, TimeSinceTransition)
1259 Записывает в InOutRotationOffset значение InSrcRotation * RotationOffset * InDstRotation.Inverse()
1260 Записывает в InOutAngularVelocityOffset значение InSrcAngularVelocity + AngularVelocityOffset - InDstAngularVelocity
```

<a id="sym-1220362"></a>

## SpringMath::SpringInertializeApplyAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1272 · function

```
void SpringMath::SpringInertializeApplyAngle(float & InOutAngle,float & InOutAngularVelocity,float InAngleOffset,float InAngularVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1272–1287

```
1280 Объявляет — float AngleOffset = InAngleOffset;
1281 Объявляет — float AngularVelocityOffset = InAngularVelocityOffset;
1283 Вызывает CriticalDecayAngle(AngleOffset, AngularVelocityOffset, SmoothingTime, TimeSinceTransition)
1285 Обновляет InOutAngle операцией += с AngleOffset
1286 Обновляет InOutAngularVelocity операцией += с AngularVelocityOffset
```

<a id="sym-1220363"></a>

## SpringMath::SpringInertializeTransitionAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1300 · function

```
void SpringMath::SpringInertializeTransitionAngle(float & InOutAngleOffset,float & InOutAngularVelocityOffset,float InSrcAngle,float InSrcAngularVelocity,float InDstAngle,float InDstAngularVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1300–1317

```
1310 Объявляет — float AngleOffset = InOutAngleOffset;
1311 Объявляет — float AngularVelocityOffset = InOutAngularVelocityOffset;
1313 Вызывает CriticalDecayAngle(AngleOffset, AngularVelocityOffset, SmoothingTime, TimeSinceTransition)
1315 Записывает в InOutAngleOffset значение FMath::FindDeltaAngleRadians(InDstAngle, InSrcAngle + AngleOffset)
1316 Записывает в InOutAngularVelocityOffset значение InSrcAngularVelocity + AngularVelocityOffset - InDstAngularVelocity
```

<a id="sym-1220364"></a>

## SpringMath::SpringInertializeApplyScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1328 · function

```
void SpringMath::SpringInertializeApplyScale(FVector & InOutScale,FVector & InOutScalarVelocity,const FVector & InScaleOffset,const FVector & InScalarVelocityOffset,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1328–1343

```
1336 Объявляет — FVector ScaleOffset = InScaleOffset;
1337 Объявляет — FVector ScalarVelocityOffset = InScalarVelocityOffset;
1339 Вызывает CriticalDecayScale(ScaleOffset, ScalarVelocityOffset, SmoothingTime, TimeSinceTransition)
1341 Записывает в InOutScale значение ScaleOffset * InOutScale
1342 Обновляет InOutScalarVelocity операцией += с ScalarVelocityOffset
```

<a id="sym-1220365"></a>

## SpringMath::SpringInertializeTransitionScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1356 · function

```
void SpringMath::SpringInertializeTransitionScale(FVector & InOutScaleOffset,FVector & InOutScalarVelocityOffset,const FVector & InSrcScale,const FVector & InSrcScalarVelocity,const FVector & InDstScale,const FVector & InDstScalarVelocity,float TimeSinceTransition,float SmoothingTime)
```

AST · строки 1356–1373

```
1366 Объявляет — FVector ScaleOffset = InOutScaleOffset;
1367 Объявляет — FVector ScalarVelocityOffset = InOutScalarVelocityOffset;
1369 Вызывает CriticalDecayScale(ScaleOffset, ScalarVelocityOffset, SmoothingTime, TimeSinceTransition)
1371 Записывает в InOutScaleOffset значение ScaleDivMax(InSrcScale * ScaleOffset, InDstScale)
1372 Записывает в InOutScalarVelocityOffset значение InSrcScalarVelocity + ScalarVelocityOffset - InDstScalarVelocity
```

<a id="sym-1220366"></a>

## SpringMath::CubicDecayWeights

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1376 · function

```
void SpringMath::CubicDecayWeights(float & OutW0,float & OutW1,float & OutW2,float & OutW3,const float Time,const float BlendTime)
```

AST · строки 1376–1384

```
1378 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1379 Объявляет — float T = FMath::Clamp(Time / NonZeroBlendTime, 0.0f, 1.0f);
1380 Записывает в OutW0 значение 2.0f * T * T * T - 3.0f * T * T + 1.0f
1381 Записывает в OutW1 значение (T * T * T - 2.0f * T * T + T) * BlendTime
1382 Записывает в OutW2 значение (6.0f * T * T - 6.0f * T) / NonZeroBlendTime
1383 Записывает в OutW3 значение 3.0f * T * T - 4.0f * T + 1.0f
```

<a id="sym-1220367"></a>

## SpringMath::CubicInertializeApply

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1397 · function

```
void SpringMath::CubicInertializeApply(TValue & InOutValue,TValue & InOutVelocity,const TValue & InValueOffset,const TValue & InVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 1397–1410

```
1405 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1406 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1408 Обновляет InOutValue операцией += с W0 * InValueOffset + W1 * InVelocityOffset
1409 Обновляет InOutVelocity операцией += с W2 * InValueOffset + W3 * InVelocityOffset
```

<a id="sym-1220368"></a>

## SpringMath::CubicInertializeTransition

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1424 · function

```
void SpringMath::CubicInertializeTransition(TValue & InOutValueOffset,TValue & InOutVelocityOffset,const TValue & InSrcValue,const TValue & InSrcVelocity,const TValue & InDstValue,const TValue & InDstVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 1424–1442

```
1434 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1435 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1437 Объявляет — TValue Value = InSrcValue + W0 * InOutValueOffset + W1 * InOutVelocityOffset;
1438 Объявляет — TValue Velocity = InSrcVelocity + W2 * InOutValueOffset + W3 * InOutVelocityOffset;
1440 Записывает в InOutValueOffset значение Value - InDstValue
1441 Записывает в InOutVelocityOffset значение Velocity - InDstVelocity
```

<a id="sym-1220369"></a>

## SpringMath::CubicInertializeApplyQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1453 · function

```
void SpringMath::CubicInertializeApplyQuat(FQuat & InOutRotation,FVector & InOutAngularVelocity,const FQuat & InRotationOffset,const FVector & InAngularVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 1453–1466

```
1461 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1462 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1464 Записывает в InOutRotation значение FQuat::MakeFromRotationVector(W0 * InRotationOffset.ToRotationVector() + W1 * InAngularVelocityOffset) * InOutRotation
1465 Обновляет InOutAngularVelocity операцией += с W2 * InRotationOffset.ToRotationVector() + W3 * InAngularVelocityOffset
```

<a id="sym-1220370"></a>

## SpringMath::CubicInertializeTransitionQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1479 · function

```
void SpringMath::CubicInertializeTransitionQuat(FQuat & InOutRotationOffset,FVector & InOutAngularVelocityOffset,const FQuat & InSrcRotation,const FVector & InSrcAngularVelocity,const FQuat & InDstRotation,const FVector & InDstAngularVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 1479–1497

```
1489 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1490 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1492 Объявляет — FQuat Value = FQuat::MakeFromRotationVector(W0 * InOutRotationOffset.ToRotationVector() + W1 * InOutAngularVelocityOffset) * InSrcRotation;
1493 Объявляет — FVector Velocity = InSrcAngularVelocity + W2 * InOutRotationOffset.ToRotationVector() + W3 * InOutAngularVelocityOffset;
1495 Записывает в InOutRotationOffset значение (Value * InDstRotation.Inverse()).GetShortestArcWith(FQuat::Identity)
1496 Записывает в InOutAngularVelocityOffset значение Velocity - InDstAngularVelocity
```

<a id="sym-1220371"></a>

## SpringMath::CubicInertializeApplyAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1508 · function

```
void SpringMath::CubicInertializeApplyAngle(float & InOutAngle,float & InOutAngularVelocity,float InAngleOffset,float InAngularVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 1508–1521

```
1516 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1517 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1519 Обновляет InOutAngle операцией += с W0 * InAngleOffset + W1 * InAngularVelocityOffset
1520 Обновляет InOutAngularVelocity операцией += с W2 * InAngleOffset + W3 * InAngularVelocityOffset
```

<a id="sym-1220372"></a>

## SpringMath::CubicInertializeTransitionAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1534 · function

```
void SpringMath::CubicInertializeTransitionAngle(float & InOutAngleOffset,float & InOutAngularVelocityOffset,float InSrcAngle,float InSrcAngularVelocity,float InDstAngle,float InDstAngularVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 1534–1552

```
1544 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1545 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1547 Объявляет — float Value = InSrcAngle + W0 * InOutAngleOffset + W1 * InOutAngularVelocityOffset;
1548 Объявляет — float Velocity = InSrcAngularVelocity + W2 * InOutAngleOffset + W3 * InOutAngularVelocityOffset;
1550 Записывает в InOutAngleOffset значение FMath::FindDeltaAngleRadians(InDstAngle, Value)
1551 Записывает в InOutAngularVelocityOffset значение Velocity - InDstAngularVelocity
```

<a id="sym-1220373"></a>

## SpringMath::CubicInertializeApplyScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1563 · function

```
void SpringMath::CubicInertializeApplyScale(FVector & InOutScale,FVector & InOutScalarVelocity,const FVector & InScaleOffset,const FVector & InScalarVelocityOffset,float TimeSinceTransition,float BlendTime)
```

AST · строки 1563–1576

```
1571 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1572 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1574 Записывает в InOutScale значение ScaleExp(W0 * ScaleLog(InScaleOffset) + W1 * InScalarVelocityOffset) * InOutScale
1575 Обновляет InOutScalarVelocity операцией += с W2 * ScaleLog(InScaleOffset) + W3 * InScalarVelocityOffset
```

<a id="sym-1220374"></a>

## SpringMath::CubicInertializeTransitionScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1589 · function

```
void SpringMath::CubicInertializeTransitionScale(FVector & InOutScaleOffset,FVector & InOutScalarVelocityOffset,const FVector & InSrcScale,const FVector & InSrcScalarVelocity,const FVector & InDstScale,const FVector & InDstScalarVelocity,float TimeSinceTransition,float BlendTime)
```

AST · строки 1589–1607

```
1599 Объявляет — float W0 = 0.0f, W1 = 0.0f, W2 = 0.0f, W3 = 0.0f;
1600 Вызывает CubicDecayWeights(W0, W1, W2, W3, TimeSinceTransition, BlendTime)
1602 Объявляет — FVector Value = ScaleExp(W0 * ScaleLog(InOutScaleOffset) + W1 * InOutScalarVelocityOffset) * InSrcScale;
1603 Объявляет — FVector Velocity = InSrcScalarVelocity + W2 * ScaleLog(InOutScaleOffset) + W3 * InOutScalarVelocityOffset;
1605 Записывает в InOutScaleOffset значение ScaleDivMax(Value, InDstScale)
1606 Записывает в InOutScalarVelocityOffset значение Velocity - InDstScalarVelocity
```

<a id="sym-1220375"></a>

## SpringMath::DeadBlendExtrapolate

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1617 · function

```
void SpringMath::DeadBlendExtrapolate(TValue & InOutValue,TValue & InOutVelocity,const float Time,const float SmoothingTime)
```

AST · строки 1617–1627

```
1623 Объявляет — float NonZeroSmoothingTime = FMath::Max(SmoothingTime, UE_SMALL_NUMBER);
1624 Объявляет — float Decay = FMath::InvExpApprox(Time / NonZeroSmoothingTime);
1625 Записывает в InOutValue значение InOutValue + ((InOutVelocity * NonZeroSmoothingTime) * (1.0f - Decay))
1626 Записывает в InOutVelocity значение InOutVelocity * Decay
```

<a id="sym-1220376"></a>

## SpringMath::DeadBlendExtrapolateQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1636 · function

```
void SpringMath::DeadBlendExtrapolateQuat(FQuat & InOutValue,FVector & InOutVelocity,const float Time,const float SmoothingTime)
```

AST · строки 1636–1646

```
1642 Объявляет — float NonZeroSmoothingTime = FMath::Max(SmoothingTime, UE_SMALL_NUMBER);
1643 Объявляет — float Decay = FMath::InvExpApprox(Time / NonZeroSmoothingTime);
1644 Записывает в InOutValue значение InOutValue * FQuat::MakeFromRotationVector((InOutVelocity * NonZeroSmoothingTime) * (1.0f - Decay))
1645 Записывает в InOutVelocity значение InOutVelocity * Decay
```

<a id="sym-1220377"></a>

## SpringMath::DeadBlendExtrapolateScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1655 · function

```
void SpringMath::DeadBlendExtrapolateScale(FVector & InOutValue,FVector & InOutVelocity,const float Time,const float SmoothingTime)
```

AST · строки 1655–1665

```
1661 Объявляет — float NonZeroSmoothingTime = FMath::Max(SmoothingTime, UE_SMALL_NUMBER);
1662 Объявляет — float Decay = FMath::InvExpApprox(Time / NonZeroSmoothingTime);
1663 Записывает в InOutValue значение InOutValue * ScaleExp((InOutVelocity * NonZeroSmoothingTime) * (1.0f - Decay))
1664 Записывает в InOutVelocity значение InOutVelocity * Decay
```

<a id="sym-1220378"></a>

## SpringMath::DeadBlendApply

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1679 · function

```
void SpringMath::DeadBlendApply(TValue & InOutValue,TValue & InOutVelocity,const TValue & InValueTransition,const TValue & InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1679–1697

```
1688 Объявляет — TValue ExtrapolatedValue = InValueTransition, ExtrapolatedVelocity = InVelocityTransition;
1689 Вызывает DeadBlendExtrapolate(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1691 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1692 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1694 Записывает в InOutValue значение FMath::Lerp(ExtrapolatedValue, InOutValue, Alpha)
1695 Записывает в InOutVelocity значение FMath::Lerp(ExtrapolatedVelocity, InOutVelocity, Alpha) + (TimeSinceTransition < BlendTime) * ((InOutValue - ExtrapolatedValue) / NonZeroBlendTime)
```

<a id="sym-1220379"></a>

## SpringMath::DeadBlendTransition

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1710 · function

```
void SpringMath::DeadBlendTransition(TValue & InOutValueTransition,TValue & InOutVelocityTransition,const TValue & InSrcValue,const TValue & InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1710–1728

```
1719 Объявляет — TValue ExtrapolatedValue = InOutValueTransition, ExtrapolatedVelocity = InOutVelocityTransition;
1720 Вызывает DeadBlendExtrapolate(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1722 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1723 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1725 Записывает в InOutValueTransition значение FMath::Lerp(ExtrapolatedValue, InSrcValue, Alpha)
1726 Записывает в InOutVelocityTransition значение FMath::Lerp(ExtrapolatedVelocity, InSrcVelocity, Alpha) + (TimeSinceTransition < BlendTime) * ((InSrcValue - ExtrapolatedValue) / NonZeroBlendTime)
```

<a id="sym-1220380"></a>

## SpringMath::DeadBlendApplyQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1740 · function

```
void SpringMath::DeadBlendApplyQuat(FQuat & InOutValue,FVector & InOutVelocity,const FQuat & InValueTransition,const FVector & InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1740–1761

```
1749 Объявляет — FQuat ExtrapolatedValue = InValueTransition;
1749 Объявляет — FVector ExtrapolatedVelocity = InVelocityTransition;
1750 Вызывает DeadBlendExtrapolateQuat(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1752 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1753 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1755 Объявляет — FQuat Direction = (InValueTransition * InOutValue.Inverse()).GetShortestArcWith(FQuat::Identity);
1756 Объявляет — FVector Diff = (InOutValue * ExtrapolatedValue.Inverse()).GetShortestArcWith(Direction).ToRotationVector();
1758 Записывает в InOutValue значение FQuat::MakeFromRotationVector(Diff * Alpha) * ExtrapolatedValue
1759 Записывает в InOutVelocity значение FMath::Lerp(ExtrapolatedVelocity, InOutVelocity, Alpha) + (TimeSinceTransition < BlendTime) * (Diff / NonZeroBlendTime)
```

<a id="sym-1220381"></a>

## SpringMath::DeadBlendTransitionQuat

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1773 · function

```
void SpringMath::DeadBlendTransitionQuat(FQuat & InOutValueTransition,FVector & InOutVelocityTransition,const FQuat & InSrcValue,const FVector & InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1773–1794

```
1782 Объявляет — FQuat ExtrapolatedValue = InOutValueTransition;
1782 Объявляет — FVector ExtrapolatedVelocity = InOutVelocityTransition;
1783 Вызывает DeadBlendExtrapolateQuat(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1785 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1786 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1788 Объявляет — FQuat Direction = (InOutValueTransition * InSrcValue.Inverse()).GetShortestArcWith(FQuat::Identity);
1789 Объявляет — FVector Diff = (InSrcValue * ExtrapolatedValue.Inverse()).GetShortestArcWith(Direction).ToRotationVector();
1791 Записывает в InOutValueTransition значение FQuat::MakeFromRotationVector(Diff * Alpha) * ExtrapolatedValue
1792 Записывает в InOutVelocityTransition значение FMath::Lerp(ExtrapolatedVelocity, InSrcVelocity, Alpha) + (TimeSinceTransition < BlendTime) * (Diff / NonZeroBlendTime)
```

<a id="sym-1220382"></a>

## SpringMath::DeadBlendApplyAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1806 · function

```
void SpringMath::DeadBlendApplyAngle(float & InOutValue,float & InOutVelocity,const float & InValueTransition,const float & InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1806–1827

```
1815 Объявляет — float ExtrapolatedValue = InValueTransition, ExtrapolatedVelocity = InVelocityTransition;
1816 Вызывает DeadBlendExtrapolate(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1818 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1819 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1821 Объявляет — float Direction = FMath::FindDeltaAngleRadians(ExtrapolatedValue, InValueTransition);
1822 Объявляет — float Diff = AngleGetShortestArcWith(FMath::FindDeltaAngleRadians(ExtrapolatedValue, InOutValue), Direction);
1824 Записывает в InOutValue значение (Diff * Alpha) + ExtrapolatedValue
1825 Записывает в InOutVelocity значение FMath::Lerp(ExtrapolatedVelocity, InOutVelocity, Alpha) + (TimeSinceTransition < BlendTime) * (Diff / NonZeroBlendTime)
```

<a id="sym-1220383"></a>

## SpringMath::DeadBlendTransitionAngle

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1839 · function

```
void SpringMath::DeadBlendTransitionAngle(float & InOutValueTransition,float & InOutVelocityTransition,const float & InSrcValue,const float & InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1839–1860

```
1848 Объявляет — float ExtrapolatedValue = InOutValueTransition, ExtrapolatedVelocity = InOutVelocityTransition;
1849 Вызывает DeadBlendExtrapolate(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1851 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1852 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1854 Объявляет — float Direction = FMath::FindDeltaAngleRadians(ExtrapolatedValue, InOutValueTransition);
1855 Объявляет — float Diff = AngleGetShortestArcWith(FMath::FindDeltaAngleRadians(ExtrapolatedValue, InSrcValue), Direction);
1857 Записывает в InOutValueTransition значение (Diff * Alpha) + ExtrapolatedValue
1858 Записывает в InOutVelocityTransition значение FMath::Lerp(ExtrapolatedVelocity, InSrcVelocity, Alpha) + (TimeSinceTransition < BlendTime) * (Diff / NonZeroBlendTime)
```

<a id="sym-1220384"></a>

## SpringMath::DeadBlendApplyScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1872 · function

```
void SpringMath::DeadBlendApplyScale(FVector & InOutValue,FVector & InOutVelocity,const FVector & InValueTransition,const FVector & InVelocityTransition,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1872–1890

```
1881 Объявляет — FVector ExtrapolatedValue = InValueTransition, ExtrapolatedVelocity = InVelocityTransition;
1882 Вызывает DeadBlendExtrapolateScale(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1884 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1885 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1887 Записывает в InOutValue значение ScaleEerp(ExtrapolatedValue, InOutValue, Alpha)
1888 Записывает в InOutVelocity значение FMath::Lerp(ExtrapolatedVelocity, InOutVelocity, Alpha) + (TimeSinceTransition < BlendTime) * (ScaleLog(ScaleDivMax(InOutValue, ExtrapolatedValue)) / NonZeroBlendTime)
```

<a id="sym-1220385"></a>

## SpringMath::DeadBlendTransitionScale

Source/Runtime/Core/Public/Math/SpringMath.h, строка 1902 · function

```
void SpringMath::DeadBlendTransitionScale(FVector & InOutValueTransition,FVector & InOutVelocityTransition,const FVector & InSrcValue,const FVector & InSrcVelocity,float TimeSinceTransition,float BlendTime,float SmoothingTime)
```

AST · строки 1902–1920

```
1911 Объявляет — FVector ExtrapolatedValue = InOutValueTransition, ExtrapolatedVelocity = InOutVelocityTransition;
1912 Вызывает DeadBlendExtrapolateScale(ExtrapolatedValue, ExtrapolatedVelocity, TimeSinceTransition, SmoothingTime)
1914 Объявляет — float NonZeroBlendTime = FMath::Max(BlendTime, UE_SMALL_NUMBER);
1915 Объявляет — float Alpha = FMath::Clamp(TimeSinceTransition / NonZeroBlendTime, 0.0f, 1.0f);
1917 Записывает в InOutValueTransition значение ScaleEerp(ExtrapolatedValue, InSrcValue, Alpha)
1918 Записывает в InOutVelocityTransition значение FMath::Lerp(ExtrapolatedVelocity, InSrcVelocity, Alpha) + (TimeSinceTransition < BlendTime) * (ScaleLog(ScaleDivMax(InSrcValue, ExtrapolatedValue)) / NonZeroBlendTime)
```

<a id="sym-1220386"></a>

## FStaticSpatialIndex::FastSphereAABBIntersection

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 33 · function

```
bool FStaticSpatialIndex::FastSphereAABBIntersection(const typename Profile::FVector & InCenter,const typename Profile::FReal InRadiusSquared,const typename Profile::FBox & InBox)
```

AST · строки 33–37

```
35 Объявляет — const typename Profile::FVector ClosestPoint = Profile::FVector::Max(InBox.Min, Profile::FVector::Min(InCenter, InBox.Max));
36 Возвращает (ClosestPoint - InCenter).SizeSquared() <= InRadiusSquared
```

<a id="sym-1220387"></a>

## FStaticSpatialIndex::FSphere::FSphere

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 41 · function

```
FStaticSpatialIndex::FSphere::FSphere(const FVector & InCenter,const FVector::FReal InRadius)
```

AST · строки 41–44

```
42 Инициализирует — : Center(InCenter) , Radius(InRadius)
44 Пустое тело функции.
```

<a id="sym-1220388"></a>

## FStaticSpatialIndex::FCone::FCone

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 52 · function

```
FStaticSpatialIndex::FCone::FCone(const FVector & InCenter,const FVector & InAxis,const FVector::FReal InRadius,const FVector::FReal InAngle)
```

AST · строки 52–56

```
53 Инициализирует — : FSphere(InCenter, InRadius) , Axis(InAxis) , Angle(InAngle)
56 Пустое тело функции.
```

<a id="sym-1220389"></a>

## FStaticSpatialIndex::FastConeAABBIntersection

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 63 · function

```
bool FStaticSpatialIndex::FastConeAABBIntersection(const typename Profile::FVector & InCenter,const typename Profile::FReal InRadiusSquared,const typename Profile::FVector & InAxis,const typename Profile::FReal InAngle,const typename Profile::FReal InSinHalfAngle,const typename Profile::FReal InCosHalfAngle,const typename Profile::FBox & InBox)
```

AST · строки 63–159

```
65 Если (FastSphereAABBIntersection<Profile>(InCenter, InRadiusSquared, InBox))
67   Если (Profile::Is3D)
69     Объявляет — const typename Profile::FVector BoxExtent = InBox.GetExtent();
70     Объявляет — const typename Profile::FReal BoxExtentSizeSqr = BoxExtent.SizeSquared();
71     Объявляет — const typename Profile::FReal BoxExtentSize = FMath::Sqrt(BoxExtentSizeSqr);
72     Объявляет — const typename Profile::FVector U = InCenter - (BoxExtentSize / InSinHalfAngle) * InAxis;
74     Объявляет — typename Profile::FVector D = InBox.GetCenter() - U;
75     Объявляет — typename Profile::FReal DSqr = D | D;
76     Объявляет — typename Profile::FReal E = InAxis | D;
78     Если (E > 0.0f && E * E >= DSqr * FMath::Square(InCosHalfAngle))
80       Записывает в D значение InBox.GetCenter() - InCenter
81       Записывает в DSqr значение D | D
82       Записывает в E значение -(InAxis | D)
83       Если (E > 0.0f && E * E >= DSqr * FMath::Square(InSinHalfAngle))
85         Возвращает DSqr <= BoxExtentSizeSqr
88       Возвращает true
91     Возвращает false
93   Иначе
95     Объявляет — const FVector2D CenterToMinXMinY((FVector2D(InBox.Min.X, InBox.Min.Y) - InCenter).GetSafeNormal());
96     Объявляет — const FVector2D CenterToMaxXMinY((FVector2D(InBox.Max.X, InBox.Min.Y) - InCenter).GetSafeNormal());
97     Объявляет — const FVector2D CenterToMaxXMaxY((FVector2D(InBox.Max.X, InBox.Max.Y) - InCenter).GetSafeNormal());
98     Объявляет — const FVector2D CenterToMinXMaxY((FVector2D(InBox.Min.X, InBox.Max.Y) - InCenter).GetSafeNormal());
100     Если (InAngle <= 180.0f)
102       Объявляет — const typename Profile::FReal SinAngleMinXMinY = FVector2D::CrossProduct(InAxis, CenterToMinXMinY);
103       Объявляет — const typename Profile::FReal SinAngleMaxXMinY = FVector2D::CrossProduct(InAxis, CenterToMaxXMinY);
104       Объявляет — const typename Profile::FReal SinAngleMaxXMaxY = FVector2D::CrossProduct(InAxis, CenterToMaxXMaxY);
105       Объявляет — const typename Profile::FReal SinAngleMinXMaxY = FVector2D::CrossProduct(InAxis, CenterToMinXMaxY);
107       Если (SinAngleMinXMinY < -InSinHalfAngle && SinAngleMaxXMinY < -InSinHalfAngle && SinAngleMaxXMaxY < -InSinHalfAngle && SinAngleMinXMaxY < -InSinHalfAngle)
109         Возвращает false
112       Если (SinAngleMinXMinY > InSinHalfAngle && SinAngleMaxXMinY > InSinHalfAngle && SinAngleMaxXMaxY > InSinHalfAngle && SinAngleMinXMaxY > InSinHalfAngle)
114         Возвращает false
117       Объявляет — const typename Profile::FReal CosAngleMinXMinY = FVector2D::DotProduct(InAxis, CenterToMinXMinY);
118       Объявляет — const typename Profile::FReal CosAngleMaxXMinY = FVector2D::DotProduct(InAxis, CenterToMaxXMinY);
119       Объявляет — const typename Profile::FReal CosAngleMaxXMaxY = FVector2D::DotProduct(InAxis, CenterToMaxXMaxY);
120       Объявляет — const typename Profile::FReal CosAngleMinXMaxY = FVector2D::DotProduct(InAxis, CenterToMinXMaxY);
122       Если (CosAngleMinXMinY < 0 && CosAngleMaxXMinY < 0 && CosAngleMaxXMaxY < 0 && CosAngleMinXMaxY < 0)
124         Возвращает false
127       Возвращает true
129     Иначе
131       Объявляет — const typename Profile::FReal CosAngleMinXMinY = FVector2D::DotProduct(InAxis,CenterToMinXMinY);
132       Объявляет — const typename Profile::FReal CosAngleMaxXMinY = FVector2D::DotProduct(InAxis,CenterToMaxXMinY);
133       Объявляет — const typename Profile::FReal CosAngleMaxXMaxY = FVector2D::DotProduct(InAxis,CenterToMaxXMaxY);
134       Объявляет — const typename Profile::FReal CosAngleMinXMaxY = FVector2D::DotProduct(InAxis,CenterToMinXMaxY);
136       Если (CosAngleMinXMinY >= 0 || CosAngleMaxXMinY >= 0 || CosAngleMaxXMaxY >= 0 || CosAngleMinXMaxY >= 0)
138         Возвращает true
141       Объявляет — const typename Profile::FReal InvInSinHalfAngle = FMath::Sin((360.0 - InAngle) * 0.5 * UE_PI / 180.0);
142       Объявляет — const typename Profile::FReal InvSinAngleMinXMinY = FVector2D::CrossProduct(-InAxis, CenterToMinXMinY);
143       Объявляет — const typename Profile::FReal InvSinAngleMaxXMinY = FVector2D::CrossProduct(-InAxis, CenterToMaxXMinY);
144       Объявляет — const typename Profile::FReal InvSinAngleMaxXMaxY = FVector2D::CrossProduct(-InAxis, CenterToMaxXMaxY);
145       Объявляет — const typename Profile::FReal InvSinAngleMinXMaxY = FVector2D::CrossProduct(-InAxis, CenterToMinXMaxY);
147       Если (InvSinAngleMinXMinY > -InvInSinHalfAngle && InvSinAngleMaxXMinY > -InvInSinHalfAngle && InvSinAngleMaxXMaxY > -InvInSinHalfAngle && InvSinAngleMinXMaxY > -InvInSinHalfAngle && InvSinAngleMinXMinY < InvInSinHalfAngle && InvSinAngleMaxXMinY < InvInSinHalfAngle && InvSinAngleMaxXMaxY < InvInSinHalfAngle && InvSinAngleMinXMaxY < InvInSinHalfAngle)
150         Возвращает false
153       Возвращает true
158 Возвращает false
```

<a id="sym-1220390"></a>

## TStaticSpatialIndexDataInterface::~TStaticSpatialIndexDataInterface

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 165 · prototype

```
TStaticSpatialIndexDataInterface::~TStaticSpatialIndexDataInterface()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1220391"></a>

## TStaticSpatialIndexDataInterface::GetNumBox

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 166 · prototype

```
int32 TStaticSpatialIndexDataInterface::GetNumBox() const
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1220392"></a>

## TStaticSpatialIndexDataInterface::GetBox

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 167 · prototype

```
const typename Profile::FBox & TStaticSpatialIndexDataInterface::GetBox(uint32 InIndex) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1220393"></a>

## TStaticSpatialIndexDataInterface::GetBoxes

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 168 · prototype

```
const typename Profile::FBox * TStaticSpatialIndexDataInterface::GetBoxes(uint32 InIndex,uint32 & OutStride) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1220394"></a>

## TStaticSpatialIndexDataInterface::GetAllocatedSize

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 169 · prototype

```
uint32 TStaticSpatialIndexDataInterface::GetAllocatedSize() const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1220395"></a>

## TStaticSpatialIndex::TStaticSpatialIndex

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 178 · function

```
TStaticSpatialIndex::TStaticSpatialIndex()
```

AST · строки 178–180

```
179 Инициализирует — : SpatialIndex(*this)
180 Пустое тело функции.
```

<a id="sym-1220396"></a>

## TStaticSpatialIndex::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 182 · function

```
void TStaticSpatialIndex::Init(const TArray<TPair<FBox,ValueType>> & InElements)
```

AST · строки 182–186

```
184 Записывает в Elements значение InElements
185 Вызывает InitSpatialIndex()
```

<a id="sym-1220397"></a>

## TStaticSpatialIndex::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 188 · function

```
void TStaticSpatialIndex::Init(TArray<TPair<FBox,ValueType>> && InElements)
```

AST · строки 188–192

```
190 Записывает в Elements значение MoveTemp(InElements)
191 Вызывает InitSpatialIndex()
```

<a id="sym-1220398"></a>

## TStaticSpatialIndex::ForEachElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 195 · function

```
void TStaticSpatialIndex::ForEachElement(Func InFunc) const
```

AST · строки 195–203

```
197 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
199 Вызывает SpatialIndex.ForEachElement([this, &Invoker](uint32 ValueIndex) { return Invoker(Elements[ValueIndex].Value); })
```

<a id="sym-1220399"></a>

## TStaticSpatialIndex::ForEachElement::__anon93648d9b0302

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 200 · function

```
TStaticSpatialIndex::ForEachElement::__anon93648d9b0302(uint32 ValueIndex)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [this, &Invoker]
201 Возвращает Invoker(Elements[ValueIndex].Value)
```

<a id="sym-1220400"></a>

## TStaticSpatialIndex::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 206 · function

```
void TStaticSpatialIndex::ForEachIntersectingElement(const FBox & InBox,Func InFunc) const
```

AST · строки 206–214

```
208 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
210 Вызывает SpatialIndex.ForEachIntersectingElement(InBox, [this, &Invoker](uint32 ValueIndex) { return Invoker(Elements[ValueIndex].Value); })
```

<a id="sym-1220401"></a>

## TStaticSpatialIndex::ForEachIntersectingElement::__anon93648d9b0402

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 211 · function

```
TStaticSpatialIndex::ForEachIntersectingElement::__anon93648d9b0402(uint32 ValueIndex)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this, &Invoker]
212 Возвращает Invoker(Elements[ValueIndex].Value)
```

<a id="sym-1220402"></a>

## TStaticSpatialIndex::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 217 · function

```
void TStaticSpatialIndex::ForEachIntersectingElement(const FStaticSpatialIndex::FSphere & InSphere,Func InFunc) const
```

AST · строки 217–225

```
219 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
221 Вызывает SpatialIndex.ForEachIntersectingElement(InSphere, [this, &Invoker](uint32 ValueIndex) { return Invoker(Elements[ValueIndex].Value); })
```

<a id="sym-1220403"></a>

## TStaticSpatialIndex::ForEachIntersectingElement::__anon93648d9b0502

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 222 · function

```
TStaticSpatialIndex::ForEachIntersectingElement::__anon93648d9b0502(uint32 ValueIndex)
```

Лямбда AST · строки 222–224

```
221 Захват лямбды — [this, &Invoker]
223 Возвращает Invoker(Elements[ValueIndex].Value)
```

<a id="sym-1220404"></a>

## TStaticSpatialIndex::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 228 · function

```
void TStaticSpatialIndex::ForEachIntersectingElement(const FStaticSpatialIndex::FCone & InCone,Func InFunc) const
```

AST · строки 228–236

```
230 Объявляет — TOverrideVoidReturnInvoker Invoker(true, InFunc);
232 Вызывает SpatialIndex.ForEachIntersectingElement(InCone, [this, &Invoker](uint32 ValueIndex) { return Invoker(Elements[ValueIndex].Value); })
```

<a id="sym-1220405"></a>

## TStaticSpatialIndex::ForEachIntersectingElement::__anon93648d9b0602

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 233 · function

```
TStaticSpatialIndex::ForEachIntersectingElement::__anon93648d9b0602(uint32 ValueIndex)
```

Лямбда AST · строки 233–235

```
232 Захват лямбды — [this, &Invoker]
234 Возвращает Invoker(Elements[ValueIndex].Value)
```

<a id="sym-1220406"></a>

## TStaticSpatialIndex::AddReferencedObjects

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 238 · function

```
void TStaticSpatialIndex::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 238–247

```
240 Если (TIsPointerOrObjectPtrToBaseOf<ValueType, UObject>::Value)
242   Перебор — for (TPair<FBox, ValueType>& Element : Elements)
244     Вызывает Collector.AddReferencedObject(Element.Value)
```

<a id="sym-1220407"></a>

## TStaticSpatialIndex::GetNumBox

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 250 · function

```
int32 TStaticSpatialIndex::GetNumBox() const
```

Возвращает результат Elements.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Elements.Num()
```

<a id="sym-1220408"></a>

## TStaticSpatialIndex::GetBox

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 255 · function

```
const FBox & TStaticSpatialIndex::GetBox(uint32 InIndex) const
```

Границы Ctags · строки 255–258

```
257 Возвращает Elements[InIndex].Key
```

<a id="sym-1220409"></a>

## TStaticSpatialIndex::GetBoxes

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 260 · function

```
const FBox * TStaticSpatialIndex::GetBoxes(uint32 InIndex,uint32 & OutStride) const
```

AST · строки 260–264

```
262 Записывает в OutStride значение Elements.GetTypeSize()
263 Возвращает &Elements[InIndex].Key
```

<a id="sym-1220410"></a>

## TStaticSpatialIndex::GetAllocatedSize

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 266 · function

```
uint32 TStaticSpatialIndex::GetAllocatedSize() const
```

AST · строки 266–269

```
268 Возвращает sizeof(*this) + Elements.GetAllocatedSize() + SpatialIndex.GetAllocatedSize()
```

<a id="sym-1220411"></a>

## TStaticSpatialIndex::InitSpatialIndex

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 272 · function

```
void TStaticSpatialIndex::InitSpatialIndex()
```

AST · строки 272–287

```
275 Если (ElementsSorter::NeedSort)
277   Объявляет — FBox ElementsBox(ForceInit);
278   Вызывает Algo::ForEach(Elements, [&ElementsBox](const TPair<FBox, ValueType>& Element) { ElementsBox += Element.Key; })
280   Объявляет — ElementsSorter Sorter;
281   Вызывает Sorter.Init(ElementsBox)
282   Вызывает Elements.Sort([&Sorter](const TPair<FBox, ValueType>& A, const TPair<FBox, ValueType>B) { return Sorter.Sort(A.Key, B.Key); })
286 Вызывает SpatialIndex.Init()
```

<a id="sym-1220412"></a>

## TStaticSpatialIndex::InitSpatialIndex::__anon93648d9b0702

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 278 · function

```
TStaticSpatialIndex::InitSpatialIndex::__anon93648d9b0702(const TPair<FBox, ValueType>& Element)
```

Лямбда AST · строки 278–278

```
278 Захват лямбды — [&ElementsBox]
278 Обновляет ElementsBox операцией += с Element.Key
```

<a id="sym-1220413"></a>

## TStaticSpatialIndex::InitSpatialIndex::__anon93648d9b0802

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 282 · function

```
TStaticSpatialIndex::InitSpatialIndex::__anon93648d9b0802(const TPair<FBox, ValueType>& A, const TPair<FBox, ValueType>B)
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [&Sorter]
282 Возвращает Sorter.Sort(A.Key, B.Key)
```

<a id="sym-1220414"></a>

## FStaticSpatialIndex::TImpl::TImpl

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 299 · function

```
FStaticSpatialIndex::TImpl::TImpl(const TStaticSpatialIndexDataInterface<Profile> & InDataInterface)
```

AST · строки 299–301

```
300 Инициализирует — : DataInterface(InDataInterface)
301 Пустое тело функции.
```

<a id="sym-1220415"></a>

## FStaticSpatialIndex::TListImpl::TListImpl

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 314 · function

```
FStaticSpatialIndex::TListImpl::TListImpl(const TStaticSpatialIndexDataInterface<Profile> & InDataInterface)
```

AST · строки 314–316

```
315 Инициализирует — : TImpl<Profile>(InDataInterface)
316 Пустое тело функции.
```

<a id="sym-1220416"></a>

## FStaticSpatialIndex::TListImpl::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 318 · function

```
void FStaticSpatialIndex::TListImpl::Init()
```

AST · строки 318–318

```
318 Пустое тело функции.
```

<a id="sym-1220417"></a>

## FStaticSpatialIndex::TListImpl::ForEachElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 320 · function

```
bool FStaticSpatialIndex::TListImpl::ForEachElement(TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 320–330

```
322 Цикл — for (int32 ValueIndex = 0; ValueIndex < this->DataInterface.GetNumBox(); ValueIndex++)
324   Если (!InFunc(ValueIndex))
326     Возвращает false
329 Возвращает true
```

<a id="sym-1220418"></a>

## FStaticSpatialIndex::TListImpl::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 332 · function

```
bool FStaticSpatialIndex::TListImpl::ForEachIntersectingElement(const FBox & InBox,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 332–348

```
334 Объявляет — uint32 BoxStride;
335 Объявляет — const FBox* Box = this->DataInterface.GetBoxes(0, BoxStride);
336 Цикл — for (int32 ValueIndex = 0; ValueIndex < this->DataInterface.GetNumBox(); ValueIndex++, *(uint8**)&Box += BoxStride)
338   Если (Box->Intersect(InBox))
340     Если (!InFunc(ValueIndex))
342       Возвращает false
346 Возвращает true
```

<a id="sym-1220419"></a>

## FStaticSpatialIndex::TListImpl::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 350 · function

```
bool FStaticSpatialIndex::TListImpl::ForEachIntersectingElement(const FStaticSpatialIndex::FSphere & InSphere,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 350–367

```
352 Объявляет — const typename Profile::FReal RadiusSquared = FMath::Square(InSphere.Radius);
354 Объявляет — uint32 BoxStride;
355 Объявляет — const FBox* Box = this->DataInterface.GetBoxes(0, BoxStride);
356 Цикл — for (int32 ValueIndex = 0; ValueIndex < this->DataInterface.GetNumBox(); ValueIndex++, *(uint8**)&Box += BoxStride)
358   Если (FastSphereAABBIntersection<Profile>(FVector(InSphere.Center), RadiusSquared, *Box))
360     Если (!InFunc(ValueIndex))
362       Возвращает false
366 Возвращает true
```

<a id="sym-1220420"></a>

## FStaticSpatialIndex::TListImpl::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 369 · function

```
bool FStaticSpatialIndex::TListImpl::ForEachIntersectingElement(const FStaticSpatialIndex::FCone & InCone,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 369–388

```
371 Объявляет — const typename Profile::FReal RadiusSquared = FMath::Square(InCone.Radius);
372 Объявляет — const typename Profile::FReal HalfSinAngle = FMath::Sin(InCone.Angle * 0.5 * UE_PI / 180.0);
373 Объявляет — const typename Profile::FReal HalfCosAngle = FMath::Cos(InCone.Angle * 0.5 * UE_PI / 180.0);
375 Объявляет — uint32 BoxStride;
376 Объявляет — const FBox* Box = this->DataInterface.GetBoxes(0, BoxStride);
377 Цикл — for (int32 ValueIndex = 0; ValueIndex < this->DataInterface.GetNumBox(); ValueIndex++, *(uint8**)&Box += BoxStride)
379   Если (FastConeAABBIntersection<Profile>(FVector(InCone.Center), RadiusSquared, InCone.Axis, InCone.Angle, HalfSinAngle, HalfCosAngle, *Box))
381     Если (!InFunc(ValueIndex))
383       Возвращает false
387 Возвращает true
```

<a id="sym-1220421"></a>

## FStaticSpatialIndex::TListImpl::GetAllocatedSize

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 390 · function

```
uint32 FStaticSpatialIndex::TListImpl::GetAllocatedSize() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает sizeof(*this)
```

<a id="sym-1220422"></a>

## FStaticSpatialIndex::TRTreeImpl::TRTreeImpl

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 403 · function

```
FStaticSpatialIndex::TRTreeImpl::TRTreeImpl(const TStaticSpatialIndexDataInterface<Profile> & InDataInterface)
```

AST · строки 403–405

```
404 Инициализирует — : TImpl<Profile>(InDataInterface)
405 Пустое тело функции.
```

<a id="sym-1220423"></a>

## FStaticSpatialIndex::TRTreeImpl::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 407 · function

```
void FStaticSpatialIndex::TRTreeImpl::Init()
```

AST · строки 407–482

```
409 Если (this->DataInterface.GetNumBox())
412   Объявляет — FNode* CurrentNode = nullptr;
413   Объявляет — FBox CurrentNodeBox(ForceInit);
414   Объявляет — TArray<FNode> Nodes;
416   Цикл — for (int32 ElementIndex = 0; ElementIndex < this->DataInterface.GetNumBox(); ElementIndex++)
418     Объявляет — const FBox& Element = this->DataInterface.GetBox(ElementIndex);
420     Если (!CurrentNode || (CurrentNode->Content.template Get<typename FNode::FLeafType>().Num() >= MaxNumElementsPerLeaf))
422       Если (CurrentNode)
424         Записывает в CurrentNode->BoxMin значение CurrentNodeBox.Min
425         Записывает в CurrentNode->BoxMax значение CurrentNodeBox.Max
426         Вызывает CurrentNodeBox.Init()
429       Записывает в CurrentNode значение &Nodes.Emplace_GetRef()
430       Вызывает CurrentNode->Content.template Emplace<typename FNode::FLeafType>()
433     Обновляет CurrentNodeBox операцией += с Element
434     Вызывает CurrentNode->Content.template Get<typename FNode::FLeafType>().Add(ElementIndex)
437   Вызывает check(CurrentNode)
439   Записывает в CurrentNode->BoxMin значение CurrentNodeBox.Min
440   Записывает в CurrentNode->BoxMax значение CurrentNodeBox.Max
441   Вызывает CurrentNodeBox.Init()
444   Цикл с условием — while (Nodes.Num() > 1)
446     Записывает в CurrentNode значение nullptr
447     Объявляет — TArray<FNode> TopNodes;
449     Перебор — for (FNode& Node : Nodes)
451       Если (!CurrentNode || (CurrentNode->Content.template Get<typename FNode::FNodeType>().Num() >= MaxNumElementsPerNode))
453         Если (CurrentNode)
455           Записывает в CurrentNode->BoxMin значение CurrentNodeBox.Min
456           Записывает в CurrentNode->BoxMax значение CurrentNodeBox.Max
457           Вызывает CurrentNode->Content.template Get<typename FNode::FNodeType>().Shrink()
458           Вызывает CurrentNodeBox.Init()
461         Записывает в CurrentNode значение &TopNodes.Emplace_GetRef()
462         Вызывает CurrentNode->Content.template Emplace<typename FNode::FNodeType>()
465       Обновляет CurrentNodeBox операцией += с Node.GetBox()
466       Вызывает CurrentNode->Content.template Get<typename FNode::FNodeType>().Add(MoveTemp(Node))
469     Вызывает check(CurrentNode)
471     Записывает в CurrentNode->BoxMin значение CurrentNodeBox.Min
472     Записывает в CurrentNode->BoxMax значение CurrentNodeBox.Max
473     Вызывает CurrentNode->Content.template Get<typename FNode::FNodeType>().Shrink()
474     Вызывает CurrentNodeBox.Init()
476     Записывает в Nodes значение MoveTemp(TopNodes)
479   Вызывает check(Nodes.Num() == 1)
480   Записывает в RootNode значение MoveTemp(Nodes[0])
```

<a id="sym-1220424"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 484 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachElement(TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

Возвращает результат ForEachElementRecursive с аргументами &RootNode, InFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–487

```
486 Возвращает ForEachElementRecursive(&RootNode, InFunc)
```

<a id="sym-1220425"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 489 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElement(const FBox & InBox,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

Возвращает результат ForEachIntersectingElementRecursive с аргументами &RootNode, InBox, InFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 489–492

```
491 Возвращает ForEachIntersectingElementRecursive(&RootNode, InBox, InFunc)
```

<a id="sym-1220426"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 494 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElement(const FStaticSpatialIndex::FSphere & InSphere,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 494–498

```
496 Объявляет — const typename Profile::FReal RadiusSquared = FMath::Square(InSphere.Radius);
497 Возвращает ForEachIntersectingElementRecursive(&RootNode, FVector(InSphere.Center), RadiusSquared, InFunc)
```

<a id="sym-1220427"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElement

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 500 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElement(const FStaticSpatialIndex::FCone & InCone,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 500–506

```
502 Объявляет — const typename Profile::FReal RadiusSquared = FMath::Square(InCone.Radius);
503 Объявляет — const typename Profile::FReal HalfSinAngle = FMath::Sin(InCone.Angle * 0.5 * UE_PI / 180.0);
504 Объявляет — const typename Profile::FReal HalfCosAngle = FMath::Cos(InCone.Angle * 0.5 * UE_PI / 180.0);
505 Возвращает ForEachIntersectingElementRecursive(&RootNode, FVector(InCone.Center), RadiusSquared, FVector(InCone.Axis), InCone.Angle, HalfSinAngle, HalfCosAngle, InFunc)
```

<a id="sym-1220428"></a>

## FStaticSpatialIndex::TRTreeImpl::GetAllocatedSize

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 508 · function

```
uint32 FStaticSpatialIndex::TRTreeImpl::GetAllocatedSize() const
```

AST · строки 508–532

```
510 Объявляет — TFunction<uint32(const FNode*, uint32)> GetAllocatedSizeRecursive = [this, &GetAllocatedSizeRecursive](const FNode* Node, uint32 BaseSize) { uint32 AllocatedSize = BaseSize; if (Node->Content.template IsType<typename FNode::FNodeType>()) { AllocatedSize += Node->Content.template Get<typename FNode::FNodeType>().GetAllocatedSize(); for (auto& ChildNode : Node->Content.template Get<typename FNode::FNodeType>()) { AllocatedSize += GetAllocatedSizeRecursive(&ChildNode, sizeof(FNode)); } } else { AllocatedSize += Node->Content.template Get<typename FNode::FLeafType>().GetAllocatedSize(); } return AllocatedSize; };
531 Возвращает GetAllocatedSizeRecursive(&RootNode, sizeof(*this))
```

<a id="sym-1220429"></a>

## FStaticSpatialIndex::TRTreeImpl::GetAllocatedSize::__anon93648d9b0902

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 511 · function

```
FStaticSpatialIndex::TRTreeImpl::GetAllocatedSize::__anon93648d9b0902(const FNode* Node, uint32 BaseSize)
```

Лямбда AST · строки 511–529

```
510 Захват лямбды — [this, &GetAllocatedSizeRecursive]
512 Объявляет — uint32 AllocatedSize = BaseSize;
514 Если (Node->Content.template IsType<typename FNode::FNodeType>())
516   Обновляет AllocatedSize операцией += с Node->Content.template Get<typename FNode::FNodeType>().GetAllocatedSize()
518   Перебор — for (auto& ChildNode : Node->Content.template Get<typename FNode::FNodeType>())
520     Обновляет AllocatedSize операцией += с GetAllocatedSizeRecursive(&ChildNode, sizeof(FNode))
523 Иначе
525   Обновляет AllocatedSize операцией += с Node->Content.template Get<typename FNode::FLeafType>().GetAllocatedSize()
528 Возвращает AllocatedSize
```

<a id="sym-1220430"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::FLeafType

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 543 · function

```
FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::FLeafType()
```

AST · строки 543–546

```
544 Инициализирует — : StartIndex(0) , NumElements(0)
546 Пустое тело функции.
```

<a id="sym-1220431"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::Add

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 548 · function

```
void FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::Add(uint32 InIndex)
```

AST · строки 548–557

```
550 Если (!NumElements)
552   Записывает в StartIndex значение InIndex
555 Вызывает check((StartIndex + NumElements) == InIndex)
556 Операция — NumElements++
```

<a id="sym-1220432"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::Num

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 559 · function

```
uint32 FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::Num() const
```

AST · строки 559–559

```
559 Возвращает NumElements
```

<a id="sym-1220433"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::GetAllocatedSize

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 560 · function

```
uint32 FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::GetAllocatedSize() const
```

Возвращает результат sizeof с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–560

```
560 Возвращает sizeof(*this)
```

<a id="sym-1220434"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::TIterator

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 564 · function

```
FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::TIterator(uint32 InValue)
```

AST · строки 564–564

```
564 Инициализирует — : Value(InValue)
564 Пустое тело функции.
```

<a id="sym-1220435"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::operator ++

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 565 · function

```
uint32 FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::operator ++()
```

AST · строки 565–565

```
565 Возвращает Value++
```

<a id="sym-1220436"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::operator *

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 566 · function

```
uint32 FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::operator *() const
```

AST · строки 566–566

```
566 Возвращает Value
```

<a id="sym-1220437"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::operator !=

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 567 · function

```
bool FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::TIterator::operator !=(const TIterator & Other) const
```

Результат определяет оператор != для левого операнда Value и правого операнда Other.Value.

AST · строки 567–567

```
567 Возвращает Value != Other.Value
```

<a id="sym-1220438"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::begin

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 571 · function

```
TIterator FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::begin()
```

Возвращает результат TIterator с аргументами StartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–571

```
571 Возвращает TIterator(StartIndex)
```

<a id="sym-1220439"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::begin

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 572 · function

```
TIterator FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::begin() const
```

Возвращает результат TIterator с аргументами StartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 572–572

```
572 Возвращает TIterator(StartIndex)
```

<a id="sym-1220440"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::end

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 573 · function

```
TIterator FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::end()
```

Возвращает результат TIterator с аргументами StartIndex + NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–573

```
573 Возвращает TIterator(StartIndex + NumElements)
```

<a id="sym-1220441"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::end

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 574 · function

```
TIterator FStaticSpatialIndex::TRTreeImpl::FNode::FLeafType::end() const
```

Возвращает результат TIterator с аргументами StartIndex + NumElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–574

```
574 Возвращает TIterator(StartIndex + NumElements)
```

<a id="sym-1220442"></a>

## FStaticSpatialIndex::TRTreeImpl::FNode::GetBox

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 579 · function

```
FBoxType FStaticSpatialIndex::TRTreeImpl::FNode::GetBox() const
```

Возвращает результат FBoxType с аргументами BoxMin, BoxMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–579

```
579 Возвращает FBoxType(BoxMin, BoxMax)
```

<a id="sym-1220443"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachElementRecursive

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 587 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachElementRecursive(const FNode * InNode,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 587–611

```
589 Если (InNode->Content.template IsType<typename FNode::FNodeType>())
591   Перебор — for (auto& ChildNode : InNode->Content.template Get<typename FNode::FNodeType>())
593     Если (!ForEachElementRecursive(&ChildNode, InFunc))
595       Возвращает false
599 Иначе
601   Перебор — for (uint32 ValueIndex : InNode->Content.template Get<typename FNode::FLeafType>())
603     Если (!InFunc(ValueIndex))
605       Возвращает false
609 Возвращает true
```

<a id="sym-1220444"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElementRecursive

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 613 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElementRecursive(const FNode * InNode,const FBox & InBox,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 613–647

```
615 Если (InNode->Content.template IsType<typename FNode::FNodeType>())
617   Перебор — for (auto& ChildNode : InNode->Content.template Get<typename FNode::FNodeType>())
619     Если (ChildNode.GetBox().Intersect(InBox))
621       Если (!ForEachIntersectingElementRecursive(&ChildNode, InBox, InFunc))
623         Возвращает false
628 Иначе
630   Объявляет — uint32 BoxStride;
631   Объявляет — const FBox* Box = this->DataInterface.GetBoxes(InNode->Content.template Get<typename FNode::FLeafType>().StartIndex, BoxStride);
633   Перебор — for (uint32 ValueIndex : InNode->Content.template Get<typename FNode::FLeafType>())
635     Если (Box->Intersect(InBox))
637       Если (!InFunc(ValueIndex))
639         Возвращает false
643     Обновляет *(uint8**)&Box операцией += с BoxStride
646 Возвращает true
```

<a id="sym-1220445"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElementRecursive

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 649 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElementRecursive(const FNode * InNode,const FVector & InSphereCenter,typename Profile::FReal InRadiusSquared,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 649–683

```
651 Если (InNode->Content.template IsType<typename FNode::FNodeType>())
653   Перебор — for (auto& ChildNode : InNode->Content.template Get<typename FNode::FNodeType>())
655     Если (FastSphereAABBIntersection<Profile>(FVector(InSphereCenter), InRadiusSquared, ChildNode.GetBox()))
657       Если (!ForEachIntersectingElementRecursive(&ChildNode, InSphereCenter, InRadiusSquared, InFunc))
659         Возвращает false
664 Иначе
666   Объявляет — uint32 BoxStride;
667   Объявляет — const FBox* Box = this->DataInterface.GetBoxes(InNode->Content.template Get<typename FNode::FLeafType>().StartIndex, BoxStride);
669   Перебор — for (uint32 ValueIndex : InNode->Content.template Get<typename FNode::FLeafType>())
671     Если (FastSphereAABBIntersection<Profile>(FVector(InSphereCenter), InRadiusSquared, *Box))
673       Если (!InFunc(ValueIndex))
675         Возвращает false
679     Обновляет *(uint8**)&Box операцией += с BoxStride
682 Возвращает true
```

<a id="sym-1220446"></a>

## FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElementRecursive

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 685 · function

```
bool FStaticSpatialIndex::TRTreeImpl::ForEachIntersectingElementRecursive(const FNode * InNode,const FVector & InConeCenter,typename Profile::FReal InRadiusSquared,const FVector & InAxis,float InAngle,float InSinHalfAngle,float InCosHalfAngle,TFunctionRef<bool (uint32 InValueIndex)> InFunc) const
```

AST · строки 685–719

```
687 Если (InNode->Content.template IsType<typename FNode::FNodeType>())
689   Перебор — for (auto& ChildNode : InNode->Content.template Get<typename FNode::FNodeType>())
691     Если (FastSphereAABBIntersection<Profile>(FVector(InConeCenter), InRadiusSquared, ChildNode.GetBox()))
693       Если (!ForEachIntersectingElementRecursive(&ChildNode, InConeCenter, InRadiusSquared, InAxis, InAngle, InSinHalfAngle, InCosHalfAngle, InFunc))
695         Возвращает false
700 Иначе
702   Объявляет — uint32 BoxStride;
703   Объявляет — const FBox* Box = this->DataInterface.GetBoxes(InNode->Content.template Get<typename FNode::FLeafType>().StartIndex, BoxStride);
705   Перебор — for (uint32 ValueIndex : InNode->Content.template Get<typename FNode::FLeafType>())
707     Если (FastConeAABBIntersection<Profile>(FVector(InConeCenter), InRadiusSquared, InAxis, InAngle, InSinHalfAngle, InCosHalfAngle, *Box))
709       Если (!InFunc(ValueIndex))
711         Возвращает false
715     Обновляет *(uint8**)&Box операцией += с BoxStride
718 Возвращает true
```

<a id="sym-1220447"></a>

## FStaticSpatialIndex::TNodeSorterNoSort::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 729 · function

```
void FStaticSpatialIndex::TNodeSorterNoSort::Init(const FBox & SortBox)
```

AST · строки 729–729

```
729 Пустое тело функции.
```

<a id="sym-1220448"></a>

## FStaticSpatialIndex::TNodeSorterNoSort::Sort

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 730 · function

```
bool FStaticSpatialIndex::TNodeSorterNoSort::Sort(const FBox & A,const FBox & B)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 730–730

```
730 Возвращает false
```

<a id="sym-1220449"></a>

## FStaticSpatialIndex::TNodeSorterMinX::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 739 · function

```
void FStaticSpatialIndex::TNodeSorterMinX::Init(const FBox & SortBox)
```

AST · строки 739–739

```
739 Пустое тело функции.
```

<a id="sym-1220450"></a>

## FStaticSpatialIndex::TNodeSorterMinX::Sort

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 740 · function

```
bool FStaticSpatialIndex::TNodeSorterMinX::Sort(const FBox & A,const FBox & B)
```

Результат определяет оператор < для левого операнда A.Min.X и правого операнда B.Min.X.

AST · строки 740–740

```
740 Возвращает A.Min.X < B.Min.X
```

<a id="sym-1220451"></a>

## FStaticSpatialIndex::TNodeSorterMorton::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 752 · function

```
void FStaticSpatialIndex::TNodeSorterMorton::Init(const FBox & SortBox)
```

AST · строки 752–753

```
753 Пустое тело функции.
```

<a id="sym-1220452"></a>

## FStaticSpatialIndex::TNodeSorterMorton::Sort

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 755 · function

```
bool FStaticSpatialIndex::TNodeSorterMorton::Sort(const FBox & A,const FBox & B)
```

AST · строки 755–776

```
757 Объявляет — FIntPoint CellPosA;
758 Записывает в CellPosA.X значение int32(A.GetCenter().X / (FReal)BucketSize)
759 Записывает в CellPosA.Y значение int32(A.GetCenter().Y / (FReal)BucketSize)
760 Если (Profile::Is3D)
762   Записывает в CellPosA.Z значение int32(A.GetCenter().Z / (FReal)BucketSize)
764 Объявляет — const uint32 MortonCodeA = MortonEncode(CellPosA);
766 Объявляет — FIntPoint CellPosB;
767 Записывает в CellPosB.X значение int32(B.GetCenter().X / (FReal)BucketSize)
768 Записывает в CellPosB.Y значение int32(B.GetCenter().Y / (FReal)BucketSize)
769 Если (Profile::Is3D)
771   Записывает в CellPosB.Z значение int32(B.GetCenter().Z / (FReal)BucketSize)
773 Объявляет — const uint32 MortonCodeB = MortonEncode(CellPosB);
775 Возвращает MortonCodeA < MortonCodeB
```

<a id="sym-1220453"></a>

## FStaticSpatialIndex::TNodeSorterMorton::MortonEncode

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 779 · function

```
uint32 FStaticSpatialIndex::TNodeSorterMorton::MortonEncode(const FIntPoint & Point)
```

AST · строки 779–789

```
781 Если (Profile::Is3D)
783   Возвращает FMath::MortonCode3(Point.X) | (FMath::MortonCode3(Point.Y) << 1) | (FMath::MortonCode3(Point.Z) << 2)
785 Иначе
787   Возвращает FMath::MortonCode2(Point.X) | (FMath::MortonCode2(Point.Y) << 1)
```

<a id="sym-1220454"></a>

## FStaticSpatialIndex::TNodeSorterHilbert::Init

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 801 · function

```
void FStaticSpatialIndex::TNodeSorterHilbert::Init(const FBox & SortBox)
```

AST · строки 801–806

```
803 Объявляет — const FReal MaxExtent = SortBox.GetExtent().GetMax();
804 Объявляет — const uint32 NumBuckets = FMath::CeilToInt32(MaxExtent / (FReal)BucketSize);
805 Записывает в HilbertOrder значение 1 + FMath::CeilLogTwo(NumBuckets)
```

<a id="sym-1220455"></a>

## FStaticSpatialIndex::TNodeSorterHilbert::Sort

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 808 · function

```
bool FStaticSpatialIndex::TNodeSorterHilbert::Sort(const FBox & A,const FBox & B)
```

AST · строки 808–813

```
810 Объявляет — const int32 HilbertCodeA = HilbertEncode({ int32(A.GetCenter().X / (FReal)BucketSize), int32(A.GetCenter().Y / (FReal)BucketSize) }, HilbertOrder);
811 Объявляет — const int32 HilbertCodeB = HilbertEncode({ int32(B.GetCenter().X / (FReal)BucketSize), int32(B.GetCenter().Y / (FReal)BucketSize) }, HilbertOrder);
812 Возвращает HilbertCodeA < HilbertCodeB
```

<a id="sym-1220456"></a>

## FStaticSpatialIndex::TNodeSorterHilbert::HilbertEncode

Source/Runtime/Core/Public/Math/StaticSpatialIndex.h, строка 816 · function

```
uint32 FStaticSpatialIndex::TNodeSorterHilbert::HilbertEncode(const FIntVector2 & Point,uint32 Order)
```

AST · строки 816–829

```
818 Объявляет — uint32 Result = 0;
820 Объявляет — uint32 State = 0;
821 Цикл — for (int32 i = Order - 1; i >= 0; i--)
823   Объявляет — uint32 Row = 4 * State | 2 * ((Point.X >> i) & 1) | ((Point.Y >> i) & 1);
824   Записывает в Result значение (Result << 2) | ((0x361e9cb4 >> 2 * Row) & 3)
825   Записывает в State значение (0x8fe65831 >> 2 * Row) & 3
828 Возвращает Result
```

<a id="sym-1220457"></a>

## FStatisticalValue::FStatisticalValue

Source/Runtime/Core/Public/Math/StatisticalFloat.h, строка 14 · function

```
FStatisticalValue::FStatisticalValue()
```

AST · строки 14–20

```
15 Инициализирует — : MinValue() , MaxValue() , Accumulator() , NumSamples()
19 Пустое тело функции.
```

<a id="sym-1220458"></a>

## FStatisticalValue::AddSample

Source/Runtime/Core/Public/Math/StatisticalFloat.h, строка 22 · function

```
void FStatisticalValue::AddSample(T Value)
```

AST · строки 22–35

```
24 Если (NumSamples == 0)
26   Записывает в MinValue значение MaxValue = Value
28 Иначе
30   Записывает в MinValue значение FMath::Min(MinValue, Value)
31   Записывает в MaxValue значение FMath::Max(MaxValue, Value)
33 Обновляет Accumulator операцией += с Value
34 Операция — ++NumSamples
```

<a id="sym-1220459"></a>

## FStatisticalValue::GetMinValue

Source/Runtime/Core/Public/Math/StatisticalFloat.h, строка 37 · function

```
T FStatisticalValue::GetMinValue() const
```

AST · строки 37–40

```
39 Возвращает MinValue
```

<a id="sym-1220460"></a>

## FStatisticalValue::GetMaxValue

Source/Runtime/Core/Public/Math/StatisticalFloat.h, строка 42 · function

```
T FStatisticalValue::GetMaxValue() const
```

AST · строки 42–45

```
44 Возвращает MaxValue
```

<a id="sym-1220461"></a>

## FStatisticalValue::GetAvgValue

Source/Runtime/Core/Public/Math/StatisticalFloat.h, строка 47 · function

```
T FStatisticalValue::GetAvgValue() const
```

AST · строки 47–50

```
49 Возвращает (NumSamples > 0) ? (Accumulator / (double)NumSamples) : T()
```

<a id="sym-1220462"></a>

## FStatisticalValue::GetCount

Source/Runtime/Core/Public/Math/StatisticalFloat.h, строка 52 · function

```
int32 FStatisticalValue::GetCount() const
```

AST · строки 52–55

```
54 Возвращает NumSamples
```

<a id="sym-1220463"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Transform.h, строка 39 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FTransform3f)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1220464"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/Core/Public/Math/Transform.h, строка 40 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(FTransform3d)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1220465"></a>

## UE::Math::GetTypeHash

Source/Runtime/Core/Public/Math/Transform.h, строка 51 · function

```
uint32 UE::Math::GetTypeHash(const TTransform<T> & Transform)
```

AST · строки 51–58

```
53 Объявляет — uint32 Hash = GetTypeHash(Transform.GetTranslation());
54 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Transform.GetRotation()))
55 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Transform.GetScale3D()))
57 Возвращает Hash
```

<a id="sym-1220466"></a>

## TransformConverter::Convert

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 240 · function

```
const TransformType & TransformConverter::Convert(const TransformType & Transform)
```

Границы Ctags · строки 240–243

```
242 Возвращает Transform
```

<a id="sym-1220467"></a>

## TransformConverter::Convert

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 250 · function

```
TransformType TransformConverter::Convert(const OtherTransformType & Transform)
```

Возвращает результат TransformType с аргументами Transform. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает TransformType(Transform)
```

<a id="sym-1220468"></a>

## TransformCast

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 262 · function

```
decltype(auto) TransformCast(const TransformType & Transform)
```

AST · строки 262–265

```
264 Возвращает TransformConverter<ResultType>::Convert(Transform)
```

<a id="sym-1220469"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 293 · function

```
ConcatenateRules<TransformTypeA,TransformTypeB>::ResultType Concatenate(const TransformTypeA & LHS,const TransformTypeB & RHS)
```

AST · строки 293–299

```
295 Операция — typedef typename ConcatenateRules<TransformTypeA, TransformTypeB>::ResultType ReturnType;
298 Возвращает Concatenate(TransformCast<ReturnType>(LHS), TransformCast<ReturnType>(RHS))
```

<a id="sym-1220470"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 305 · function

```
ReturnType Concatenate(const LHSType & LHS,const RHSType & RHS)
```

AST · строки 305–308

```
307 Возвращает Concatenate(TransformCast<ReturnType>(LHS), TransformCast<ReturnType>(RHS))
```

<a id="sym-1220471"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 319 · function

```
decltype(LHS.Concatenate (RHS)) Concatenate(const TransformType & LHS,const TransformType & RHS)
```

Возвращает результат LHS.Concatenate с аргументами RHS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–324

```
323 Возвращает LHS.Concatenate(RHS)
```

<a id="sym-1220472"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 336 · function

```
decltype(auto) Concatenate(const TransformType1 & TransformAToB,const TransformType2 & TransformBToC,TransformTypeRest &&...TransformCToRest)
```

AST · строки 336–339

```
338 Возвращает Concatenate(Concatenate(TransformAToB, TransformBToC), Forward<TransformTypeRest>(TransformCToRest)...)
```

<a id="sym-1220473"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 349 · function

```
decltype(Transform.Inverse ()) Inverse(const TransformType & Transform)
```

Возвращает результат Transform.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает Transform.Inverse()
```

<a id="sym-1220474"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 358 · function

```
PositionType TransformPoint(const TransformType & Transform,const PositionType & Point)
```

Возвращает результат Transform.TransformPoint с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 358–361

```
360 Возвращает Transform.TransformPoint(Point)
```

<a id="sym-1220475"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 367 · function

```
VectorType TransformVector(const TransformType & Transform,const VectorType & Vector)
```

Возвращает результат Transform.TransformVector с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает Transform.TransformVector(Vector)
```

<a id="sym-1220476"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 388 · function

```
FloatType Concatenate(FloatType LHS,FloatType RHS)
```

AST · строки 388–391

```
390 Возвращает LHS * RHS
```

<a id="sym-1220477"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 401 · function

```
FloatType Inverse(FloatType Scale)
```

AST · строки 401–404

```
403 Возвращает 1.0f / Scale
```

<a id="sym-1220478"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 410 · function

```
UE::Math::TVector<PositionType> TransformPoint(float Transform,const UE::Math::TVector<PositionType> & Point)
```

AST · строки 410–413

```
412 Возвращает Transform * Point
```

<a id="sym-1220479"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 416 · function

```
UE::Math::TVector<PositionType> TransformPoint(double Transform,const UE::Math::TVector<PositionType> & Point)
```

AST · строки 416–419

```
418 Возвращает Transform * Point
```

<a id="sym-1220480"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 425 · function

```
UE::Math::TVector<VectorType> TransformVector(float Transform,const UE::Math::TVector<VectorType> & Vector)
```

AST · строки 425–428

```
427 Возвращает Transform * Vector
```

<a id="sym-1220481"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus.h, строка 431 · function

```
UE::Math::TVector<VectorType> TransformVector(double Transform,const UE::Math::TVector<VectorType> & Vector)
```

AST · строки 431–434

```
433 Возвращает Transform * Vector
```

<a id="sym-1220482"></a>

## UE::Math::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 45 · function

```
UE::Math::TVector2<T> UE::Math::Concatenate(const UE::Math::TVector2<T> & LHS,const UE::Math::TVector2<T> & RHS)
```

AST · строки 45–48

```
47 Возвращает LHS + RHS
```

<a id="sym-1220483"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 55 · function

```
UE::Math::TVector2<T> Inverse(const UE::Math::TVector2<T> & Transform)
```

AST · строки 55–58

```
57 Возвращает -Transform
```

<a id="sym-1220484"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 62 · function

```
UE::Math::TVector2<T> TransformPoint(const UE::Math::TVector2<T> & Transform,const UE::Math::TVector2<T> & Point)
```

AST · строки 62–65

```
64 Возвращает Transform + Point
```

<a id="sym-1220485"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 69 · function

```
const UE::Math::TVector2<T> & TransformVector(const UE::Math::TVector2<T> & Transform,const UE::Math::TVector2<T> & Vector)
```

Границы Ctags · строки 69–72

```
71 Возвращает Vector
```

<a id="sym-1220486"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 85 · function

```
UE::Math::TVector2<PositionType> TransformPoint(float Transform,const UE::Math::TVector2<PositionType> & Point)
```

AST · строки 85–88

```
87 Возвращает Transform * Point
```

<a id="sym-1220487"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 91 · function

```
UE::Math::TVector2<PositionType> TransformPoint(double Transform,const UE::Math::TVector2<PositionType> & Point)
```

AST · строки 91–94

```
93 Возвращает Transform * Point
```

<a id="sym-1220488"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 100 · function

```
UE::Math::TVector2<VectorType> TransformVector(float Transform,const UE::Math::TVector2<VectorType> & Vector)
```

AST · строки 100–103

```
102 Возвращает Transform * Vector
```

<a id="sym-1220489"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 106 · function

```
UE::Math::TVector2<VectorType> TransformVector(double Transform,const UE::Math::TVector2<VectorType> & Vector)
```

AST · строки 106–109

```
108 Возвращает Transform * Vector
```

<a id="sym-1220490"></a>

## TScale2::TScale2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 122 · function

```
TScale2::TScale2()
```

AST · строки 122–122

```
122 Инициализирует — : Scale(1.0f, 1.0f)
122 Пустое тело функции.
```

<a id="sym-1220491"></a>

## TScale2::TScale2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 124 · function

```
TScale2::TScale2(T InScale)
```

AST · строки 124–124

```
124 Инициализирует — :Scale(InScale, InScale)
124 Пустое тело функции.
```

<a id="sym-1220492"></a>

## TScale2::TScale2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 126 · function

```
TScale2::TScale2(T InScaleX,T InScaleY)
```

AST · строки 126–126

```
126 Инициализирует — :Scale(InScaleX, InScaleY)
126 Пустое тело функции.
```

<a id="sym-1220493"></a>

## TScale2::TScale2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 129 · function

```
TScale2::TScale2(const UE::Math::TVector2<ArgType> & InScale)
```

AST · строки 129–129

```
129 Инициализирует — :Scale(InScale)
129 Пустое тело функции.
```

<a id="sym-1220494"></a>

## TScale2::TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 133 · function

```
UE::Math::TVector2<ArgType> TScale2::TransformPoint(const UE::Math::TVector2<ArgType> & Point) const
```

AST · строки 133–136

```
135 Возвращает UE::Math::TVector2<ArgType>(Scale) * Point
```

<a id="sym-1220495"></a>

## TScale2::TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 140 · function

```
UE::Math::TVector2<ArgType> TScale2::TransformVector(const UE::Math::TVector2<ArgType> & Vector) const
```

Возвращает результат TransformPoint с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает TransformPoint(Vector)
```

<a id="sym-1220496"></a>

## TScale2::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 146 · function

```
TScale2 TScale2::Concatenate(const TScale2 & RHS) const
```

Возвращает результат TScale2 с аргументами Scale * RHS.Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает TScale2(Scale * RHS.Scale)
```

<a id="sym-1220497"></a>

## TScale2::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 151 · function

```
TScale2 TScale2::Inverse() const
```

Возвращает результат TScale2 с аргументами 1.0f / Scale.X, 1.0f / Scale.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает TScale2(1.0f / Scale.X, 1.0f / Scale.Y)
```

<a id="sym-1220498"></a>

## TScale2::operator ==

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 157 · function

```
bool TScale2::operator ==(const TScale2 & Other) const
```

Результат определяет оператор == для левого операнда Scale и правого операнда Other.Scale.

AST · строки 157–160

```
159 Возвращает Scale == Other.Scale
```

<a id="sym-1220499"></a>

## TScale2::operator !=

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 163 · function

```
bool TScale2::operator !=(const TScale2 & Other) const
```

AST · строки 163–166

```
165 Возвращает !operator==(Other)
```

<a id="sym-1220500"></a>

## TScale2::GetVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 169 · function

```
const Vector2Type & TScale2::GetVector() const
```

Границы Ctags · строки 169–172

```
171 Возвращает Scale
```

<a id="sym-1220501"></a>

## TShear2::TShear2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 207 · function

```
TShear2::TShear2()
```

AST · строки 207–207

```
207 Инициализирует — :Shear(0, 0)
207 Пустое тело функции.
```

<a id="sym-1220502"></a>

## TShear2::TShear2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 209 · function

```
TShear2::TShear2(T ShearX,T ShearY)
```

AST · строки 209–209

```
209 Инициализирует — :Shear(ShearX, ShearY)
209 Пустое тело функции.
```

<a id="sym-1220503"></a>

## TShear2::TShear2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 212 · function

```
TShear2::TShear2(const UE::Math::TVector2<VType> & InShear)
```

AST · строки 212–212

```
212 Инициализирует — :Shear((Vector2Type)InShear)
212 Пустое тело функции.
```

<a id="sym-1220504"></a>

## TShear2::FromShearAngles

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 220 · function

```
TShear2 TShear2::FromShearAngles(const UE::Math::TVector2<VType> & InShearAngles)
```

AST · строки 220–229

```
225 Объявляет — T ShearX = InShearAngles.X == 0 ? 0 : (1.0f / FMath::Tan(FMath::DegreesToRadians(90 - FMath::Clamp<T>((T)InShearAngles.X, -89.0f, 89.0f))));
226 Объявляет — T ShearY = InShearAngles.Y == 0 ? 0 : (1.0f / FMath::Tan(FMath::DegreesToRadians(90 - FMath::Clamp<T>((T)InShearAngles.Y, -89.0f, 89.0f))));
228 Возвращает TShear2(ShearX, ShearY)
```

<a id="sym-1220505"></a>

## TShear2::TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 237 · function

```
UE::Math::TVector2<ArgType> TShear2::TransformPoint(const UE::Math::TVector2<ArgType> & Point) const
```

AST · строки 237–240

```
239 Возвращает Point + UE::Math::TVector2<ArgType>(Point.Y, Point.X) * UE::Math::TVector2<ArgType>(Shear)
```

<a id="sym-1220506"></a>

## TShear2::TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 243 · function

```
UE::Math::TVector2<ArgType> TShear2::TransformVector(const UE::Math::TVector2<ArgType> & Vector) const
```

Возвращает результат TransformPoint с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает TransformPoint(Vector)
```

<a id="sym-1220507"></a>

## TShear2::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 254 · prototype

```
TMatrix2x2<T> TShear2::Concatenate(const TShear2 & RHS) const
```

Комментарий исходника

```
Concatenate two shears. The result is NOT a shear, but must be represented by a generalized 2x2 transform.
Defer the implementation until we can declare a 2x2 matrix.
[1 YYA] * [1 YYB] == [1+YYA*XXB YYB*YYA]
[XXA 1]   [XXB 1]    [XXA+XXB XXA*XXB+1]
```

<a id="sym-1220508"></a>

## TShear2::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 262 · prototype

```
TMatrix2x2<T> TShear2::Inverse() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220547)

Комментарий исходника

```
Invert the shear. The result is NOT a shear, but must be represented by a generalized 2x2 transform.
Defer the implementation until we can declare a 2x2 matrix.
[1 YY]^-1  == 1/(1-YY*XX) * [1 -YY]
[XX 1]                      [-XX 1]
```

<a id="sym-1220509"></a>

## TShear2::operator ==

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 266 · function

```
bool TShear2::operator ==(const TShear2 & Other) const
```

Результат определяет оператор == для левого операнда Shear и правого операнда Other.Shear.

AST · строки 266–269

```
268 Возвращает Shear == Other.Shear
```

<a id="sym-1220510"></a>

## TShear2::operator !=

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 272 · function

```
bool TShear2::operator !=(const TShear2 & Other) const
```

AST · строки 272–275

```
274 Возвращает !operator==(Other)
```

<a id="sym-1220511"></a>

## TShear2::GetVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 278 · function

```
const Vector2Type & TShear2::GetVector() const
```

Границы Ctags · строки 278–281

```
280 Возвращает Shear
```

<a id="sym-1220512"></a>

## TQuat2::TQuat2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 311 · function

```
TQuat2::TQuat2()
```

AST · строки 311–311

```
311 Инициализирует — :Rot(1.0f, 0.0f)
311 Пустое тело функции.
```

<a id="sym-1220513"></a>

## TQuat2::TQuat2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 313 · function

```
TQuat2::TQuat2(T RotRadians)
```

AST · строки 313–313

```
313 Инициализирует — :Rot(FMath::Cos(RotRadians), FMath::Sin(RotRadians))
313 Пустое тело функции.
```

<a id="sym-1220514"></a>

## TQuat2::TQuat2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 316 · function

```
TQuat2::TQuat2(const UE::Math::TVector2<VType> & InRot)
```

AST · строки 316–316

```
316 Инициализирует — :Rot((Vector2Type)InRot)
316 Пустое тело функции.
```

<a id="sym-1220515"></a>

## TQuat2::TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 330 · function

```
UE::Math::TVector2<ArgType> TQuat2::TransformPoint(const UE::Math::TVector2<ArgType> & Point) const
```

AST · строки 330–335

```
332 Возвращает UE::Math::TVector2<ArgType>( Point.X * (ArgType)Rot.X - Point.Y * (ArgType)Rot.Y, Point.X * (ArgType)Rot.Y + Point.Y * (ArgType)Rot.X)
```

<a id="sym-1220516"></a>

## TQuat2::TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 340 · function

```
UE::Math::TVector2<ArgType> TQuat2::TransformVector(const UE::Math::TVector2<ArgType> & Vector) const
```

Возвращает результат TransformPoint с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает TransformPoint(Vector)
```

<a id="sym-1220517"></a>

## TQuat2::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 358 · function

```
TQuat2 TQuat2::Concatenate(const TQuat2 & RHS) const
```

AST · строки 358–361

```
360 Возвращает TQuat2(TransformPoint(FVector2D(RHS.Rot)))
```

<a id="sym-1220518"></a>

## TQuat2::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 367 · function

```
TQuat2 TQuat2::Inverse() const
```

AST · строки 367–370

```
369 Возвращает TQuat2(Vector2Type(Rot.X, -Rot.Y))
```

<a id="sym-1220519"></a>

## TQuat2::operator ==

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 373 · function

```
bool TQuat2::operator ==(const TQuat2 & Other) const
```

Результат определяет оператор == для левого операнда Rot и правого операнда Other.Rot.

AST · строки 373–376

```
375 Возвращает Rot == Other.Rot
```

<a id="sym-1220520"></a>

## TQuat2::operator !=

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 379 · function

```
bool TQuat2::operator !=(const TQuat2 & Other) const
```

AST · строки 379–382

```
381 Возвращает !operator==(Other)
```

<a id="sym-1220521"></a>

## TQuat2::GetVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 385 · function

```
const Vector2Type & TQuat2::GetVector() const
```

Границы Ctags · строки 385–385

```
385 Возвращает Rot
```

<a id="sym-1220522"></a>

## TMatrix2x2::TMatrix2x2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 412 · function

```
TMatrix2x2::TMatrix2x2()
```

AST · строки 412–416

```
414 Записывает в M[0][0] значение 1
414 Записывает в M[0][1] значение 0
415 Записывает в M[1][0] значение 0
415 Записывает в M[1][1] значение 1
```

<a id="sym-1220523"></a>

## TMatrix2x2::TMatrix2x2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 418 · function

```
TMatrix2x2::TMatrix2x2(T m00,T m01,T m10,T m11)
```

AST · строки 418–423

```
420 Записывает в M[0][0] значение m00
420 Записывает в M[0][1] значение m01
421 Записывает в M[1][0] значение m10
421 Записывает в M[1][1] значение m11
422 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220524"></a>

## TMatrix2x2::TMatrix2x2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 427 · function

```
TMatrix2x2::TMatrix2x2(T UniformScale)
```

AST · строки 427–432

```
429 Записывает в M[0][0] значение UniformScale
429 Записывает в M[0][1] значение 0
430 Записывает в M[1][0] значение 0
430 Записывает в M[1][1] значение UniformScale
431 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220525"></a>

## TMatrix2x2::TMatrix2x2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 435 · function

```
TMatrix2x2::TMatrix2x2(const TScale2<T> & Scale)
```

AST · строки 435–442

```
437 Объявляет — T ScaleX = (T)Scale.GetVector().X;
438 Объявляет — T ScaleY = (T)Scale.GetVector().Y;
439 Записывает в M[0][0] значение ScaleX
439 Записывает в M[0][1] значение 0
440 Записывает в M[1][0] значение 0
440 Записывает в M[1][1] значение ScaleY
441 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220526"></a>

## TMatrix2x2::TMatrix2x2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 445 · function

```
TMatrix2x2::TMatrix2x2(const TShear2<T> & Shear)
```

AST · строки 445–452

```
447 Объявляет — T XX = (T)Shear.GetVector().X;
448 Объявляет — T YY = (T)Shear.GetVector().Y;
449 Записывает в M[0][0] значение 1
449 Записывает в M[0][1] значение YY
450 Записывает в M[1][0] значение XX
450 Записывает в M[1][1] значение 1
451 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220527"></a>

## TMatrix2x2::TMatrix2x2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 455 · function

```
TMatrix2x2::TMatrix2x2(const TQuat2<T> & Rotation)
```

AST · строки 455–462

```
457 Объявляет — T CosAngle = (T)Rotation.GetVector().X;
458 Объявляет — T SinAngle = (T)Rotation.GetVector().Y;
459 Записывает в M[0][0] значение CosAngle
459 Записывает в M[0][1] значение SinAngle
460 Записывает в M[1][0] значение -SinAngle
460 Записывает в M[1][1] значение CosAngle
461 Вызывает DiagnosticCheckNaN()
```

<a id="sym-1220528"></a>

## TMatrix2x2::TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 470 · function

```
UE::Math::TVector2<ArgType> TMatrix2x2::TransformPoint(const UE::Math::TVector2<ArgType> & Point) const
```

AST · строки 470–475

```
472 Возвращает UE::Math::TVector2<ArgType>( Point.X * (ArgType)M[0][0] + Point.Y * (ArgType)M[1][0], Point.X * (ArgType)M[0][1] + Point.Y * (ArgType)M[1][1])
```

<a id="sym-1220529"></a>

## TMatrix2x2::TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 480 · function

```
UE::Math::TVector2<ArgType> TMatrix2x2::TransformVector(const UE::Math::TVector2<ArgType> & Vector) const
```

Возвращает результат TransformPoint с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает TransformPoint(Vector)
```

<a id="sym-1220530"></a>

## TMatrix2x2::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 489 · function

```
TMatrix2x2 TMatrix2x2::Concatenate(const TMatrix2x2 & RHS) const
```

AST · строки 489–500

```
491 Объявляет — T A, B, C, D;
492 Вызывает GetMatrix(A, B, C, D)
493 Объявляет — T E, F, G, H;
494 Вызывает RHS.GetMatrix(E, F, G, H)
495 Объявляет — TMatrix2x2 Result = TMatrix2x2( A*E + B*G, A*F + B*H, C*E + D*G, C*F + D*H);
498 Вызывает Result.DiagnosticCheckNaN()
499 Возвращает Result
```

<a id="sym-1220531"></a>

## TMatrix2x2::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 504 · function

```
TMatrix2x2 TMatrix2x2::Inverse() const
```

AST · строки 504–514

```
506 Объявляет — T A, B, C, D;
507 Вызывает GetMatrix(A, B, C, D)
508 Объявляет — T InvDet = InverseDeterminant();
509 Объявляет — TMatrix2x2 Result = TMatrix2x2( D*InvDet, -B*InvDet, -C*InvDet, A*InvDet);
512 Вызывает Result.DiagnosticCheckNaN()
513 Возвращает Result
```

<a id="sym-1220532"></a>

## TMatrix2x2::operator ==

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 517 · function

```
bool TMatrix2x2::operator ==(const TMatrix2x2 & RHS) const
```

AST · строки 517–528

```
519 Объявляет — T A, B, C, D;
520 Вызывает GetMatrix(A, B, C, D)
521 Объявляет — T E, F, G, H;
522 Вызывает RHS.GetMatrix(E, F, G, H)
523 Возвращает FMath::IsNearlyEqual(A, E, UE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(B, F, UE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(C, G, UE_KINDA_SMALL_NUMBER) && FMath::IsNearlyEqual(D, H, UE_KINDA_SMALL_NUMBER)
```

<a id="sym-1220533"></a>

## TMatrix2x2::operator !=

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 531 · function

```
bool TMatrix2x2::operator !=(const TMatrix2x2 & Other) const
```

AST · строки 531–534

```
533 Возвращает !operator==(Other)
```

<a id="sym-1220534"></a>

## TMatrix2x2::GetMatrix

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 536 · function

```
void TMatrix2x2::GetMatrix(float & A,float & B,float & C,float & D) const
```

AST · строки 536–540

```
538 Записывает в A значение (float)M[0][0]
538 Записывает в B значение (float)M[0][1]
539 Записывает в C значение (float)M[1][0]
539 Записывает в D значение (float)M[1][1]
```

<a id="sym-1220535"></a>

## TMatrix2x2::GetMatrix

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 542 · function

```
void TMatrix2x2::GetMatrix(double & A,double & B,double & C,double & D) const
```

AST · строки 542–546

```
544 Записывает в A значение (double)M[0][0]
544 Записывает в B значение (double)M[0][1]
545 Записывает в C значение (double)M[1][0]
545 Записывает в D значение (double)M[1][1]
```

<a id="sym-1220536"></a>

## TMatrix2x2::Determinant

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 548 · function

```
T TMatrix2x2::Determinant() const
```

AST · строки 548–553

```
550 Объявляет — T A, B, C, D;
551 Вызывает GetMatrix(A, B, C, D)
552 Возвращает (A*D - B*C)
```

<a id="sym-1220537"></a>

## TMatrix2x2::InverseDeterminant

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 555 · function

```
T TMatrix2x2::InverseDeterminant() const
```

AST · строки 555–560

```
557 Объявляет — T Det = Determinant();
558 Вызывает checkSlow(Det != 0.0f)
559 Возвращает 1.0f / Det
```

<a id="sym-1220538"></a>

## TMatrix2x2::GetScaleSquared

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 563 · function

```
TScale2<T> TMatrix2x2::GetScaleSquared() const
```

AST · строки 563–568

```
565 Объявляет — T A, B, C, D;
566 Вызывает GetMatrix(A, B, C, D)
567 Возвращает TScale2<T>(A*A + B*B, C*C + D*D)
```

<a id="sym-1220539"></a>

## TMatrix2x2::GetScale

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 571 · function

```
TScale2<T> TMatrix2x2::GetScale() const
```

AST · строки 571–575

```
573 Объявляет — TScale2<T> ScaleSquared = GetScaleSquared();
574 Возвращает TScale2<T>(FMath::Sqrt(ScaleSquared.GetVector().X), FMath::Sqrt(ScaleSquared.GetVector().Y))
```

<a id="sym-1220540"></a>

## TMatrix2x2::GetRotationAngle

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 578 · function

```
T TMatrix2x2::GetRotationAngle() const
```

AST · строки 578–583

```
580 Объявляет — T A, B, C, D;
581 Вызывает GetMatrix(A, B, C, D)
582 Возвращает FMath::Atan(C / D)
```

<a id="sym-1220541"></a>

## TMatrix2x2::IsIdentity

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 586 · function

```
bool TMatrix2x2::IsIdentity() const
```

AST · строки 586–590

```
588 Возвращает M[0][0] == 1.0f && M[0][1] == 0.0f && M[1][0] == 0.0f && M[1][1] == 1.0f
```

<a id="sym-1220542"></a>

## TMatrix2x2::IsNearlyIdentity

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 592 · function

```
bool TMatrix2x2::IsNearlyIdentity(T ErrorTolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 592–599

```
594 Возвращает FMath::IsNearlyEqual(M[0][0], 1.0f, ErrorTolerance) && FMath::IsNearlyEqual(M[0][1], 0.0f, ErrorTolerance) && FMath::IsNearlyEqual(M[1][0], 0.0f, ErrorTolerance) && FMath::IsNearlyEqual(M[1][1], 1.0f, ErrorTolerance)
```

<a id="sym-1220543"></a>

## TMatrix2x2::ContainsNaN

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 601 · function

```
bool TMatrix2x2::ContainsNaN() const
```

AST · строки 601–607

```
603 Возвращает (!FMath::IsFinite(M[0][0]) || !FMath::IsFinite(M[0][1]) || !FMath::IsFinite(M[1][0]) || !FMath::IsFinite(M[1][1]))
```

<a id="sym-1220544"></a>

## TMatrix2x2::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 610 · function

```
void TMatrix2x2::DiagnosticCheckNaN() const
```

AST · строки 610–616

```
612 Если (ContainsNaN())
614   Вызывает logOrEnsureNanError(TEXT("Matrix2x2 contains NaN"))
```

<a id="sym-1220545"></a>

## TMatrix2x2::DiagnosticCheckNaN

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 618 · function

```
UE_FORCEINLINE_HINT void TMatrix2x2::DiagnosticCheckNaN() const
```

AST · строки 618–618

```
618 Пустое тело функции.
```

<a id="sym-1220546"></a>

## TShear2::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 632 · function

```
TMatrix2x2<T> TShear2::Concatenate(const TShear2<T> & RHS) const
```

AST · строки 632–641

```
634 Объявляет — T XXA = (T)Shear.X;
635 Объявляет — T YYA = (T)Shear.Y;
636 Объявляет — T XXB = (T)RHS.Shear.X;
637 Объявляет — T YYB = (T)RHS.Shear.Y;
638 Возвращает TMatrix2x2<T>( 1+YYA*XXB, YYB*YYA, XXA+XXB, XXA*XXB+1)
```

<a id="sym-1220547"></a>

## TShear2::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 644 · function

```
TMatrix2x2<T> TShear2::Inverse() const
```

AST · строки 644–650

```
646 Объявляет — T InvDet = 1.0f / T(1.0f - Shear.X*Shear.Y);
647 Возвращает TMatrix2x2<T>( InvDet, T(-Shear.Y * InvDet), T(-Shear.X * InvDet), InvDet)
```

<a id="sym-1220548"></a>

## TTransform2::TTransform2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 691 · function

```
TTransform2::TTransform2(const UE::Math::TVector2<VType> & Translation=UE::Math::TVector2<VType> (0.f,0.f))
```

AST · строки 691–694

```
692 Инициализирует — : Trans((Vector2Type)Translation)
693 Пустое тело функции.
```

<a id="sym-1220549"></a>

## TTransform2::TTransform2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 698 · function

```
TTransform2::TTransform2(T UniformScale,const UE::Math::TVector2<VType> & Translation=UE::Math::TVector2<VType> (0.f,0.f))
```

AST · строки 698–701

```
699 Инициализирует — : M(TScale2<T>(UniformScale)), Trans((Vector2Type)Translation)
700 Пустое тело функции.
```

<a id="sym-1220550"></a>

## TTransform2::TTransform2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 705 · function

```
TTransform2::TTransform2(const TScale2<T> & Scale,const UE::Math::TVector2<VType> & Translation=UE::Math::TVector2<VType> (0.f,0.f))
```

AST · строки 705–708

```
706 Инициализирует — : M(Scale), Trans((Vector2Type)Translation)
707 Пустое тело функции.
```

<a id="sym-1220551"></a>

## TTransform2::TTransform2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 712 · function

```
TTransform2::TTransform2(const TShear2<T> & Shear,const UE::Math::TVector2<VType> & Translation=UE::Math::TVector2<VType> (0.f,0.f))
```

AST · строки 712–715

```
713 Инициализирует — : M(Shear), Trans((Vector2Type)Translation)
714 Пустое тело функции.
```

<a id="sym-1220552"></a>

## TTransform2::TTransform2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 719 · function

```
TTransform2::TTransform2(const TQuat2<T> & Rot,const UE::Math::TVector2<VType> & Translation=UE::Math::TVector2<VType> (0.f,0.f))
```

AST · строки 719–722

```
720 Инициализирует — : M(Rot), Trans((Vector2Type)Translation)
721 Пустое тело функции.
```

<a id="sym-1220553"></a>

## TTransform2::TTransform2

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 726 · function

```
TTransform2::TTransform2(const TMatrix2x2<T> & Transform,const UE::Math::TVector2<VType> & Translation=UE::Math::TVector2<VType> (0.f,0.f))
```

AST · строки 726–729

```
727 Инициализирует — : M(Transform), Trans((Vector2Type)Translation)
728 Пустое тело функции.
```

<a id="sym-1220554"></a>

## TTransform2::TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 735 · function

```
UE::Math::TVector2<VType> TTransform2::TransformPoint(const UE::Math::TVector2<VType> & Point) const
```

AST · строки 735–738

```
737 Возвращает (UE::Math::TVector2<VType>) ::TransformPoint(Trans, ::TransformPoint(M, (Vector2Type)Point))
```

<a id="sym-1220555"></a>

## TTransform2::TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 744 · function

```
UE::Math::TVector2<VType> TTransform2::TransformVector(const UE::Math::TVector2<VType> & Vector) const
```

AST · строки 744–747

```
746 Возвращает (UE::Math::TVector2<VType>) ::TransformVector(M, (Vector2Type)Vector)
```

<a id="sym-1220556"></a>

## TTransform2::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 756 · function

```
TTransform2 TTransform2::Concatenate(const TTransform2 & RHS) const
```

AST · строки 756–761

```
758 Возвращает TTransform2( ::Concatenate(M, RHS.M), ::Concatenate(::TransformPoint(RHS.M, Trans), RHS.Trans))
```

<a id="sym-1220557"></a>

## TTransform2::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 791 · function

```
TTransform2 TTransform2::Inverse() const
```

AST · строки 791–796

```
793 Объявляет — Matrix2Type InvM = ::Inverse(M);
794 Объявляет — Vector2Type InvTrans = ::TransformPoint(InvM, ::Inverse(Trans));
795 Возвращает TTransform2(InvM, InvTrans)
```

<a id="sym-1220558"></a>

## TTransform2::operator ==

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 799 · function

```
bool TTransform2::operator ==(const TTransform2 & Other) const
```

AST · строки 799–802

```
801 Возвращает M == Other.M && Trans == Other.Trans
```

<a id="sym-1220559"></a>

## TTransform2::operator !=

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 805 · function

```
bool TTransform2::operator !=(const TTransform2 & Other) const
```

AST · строки 805–808

```
807 Возвращает !operator==(Other)
```

<a id="sym-1220560"></a>

## TTransform2::GetMatrix

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 811 · function

```
const Matrix2Type & TTransform2::GetMatrix() const
```

Границы Ctags · строки 811–811

```
811 Возвращает M
```

<a id="sym-1220561"></a>

## TTransform2::GetTranslation

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 814 · function

```
const FVector2D TTransform2::GetTranslation() const
```

AST · строки 814–814

```
814 Возвращает (FVector2D)Trans
```

<a id="sym-1220562"></a>

## TTransform2::SetTranslation

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 817 · function

```
void TTransform2::SetTranslation(const UE::Math::TVector2<VType> & InTrans)
```

AST · строки 817–817

```
817 Записывает в Trans значение (Vector2Type)InTrans
```

<a id="sym-1220563"></a>

## TTransform2::IsIdentity

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 822 · function

```
bool TTransform2::IsIdentity() const
```

AST · строки 822–825

```
824 Возвращает M.IsIdentity() && Trans == Vector2Type::ZeroVector
```

<a id="sym-1220564"></a>

## TTransform2::To3DMatrix

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 830 · function

```
UE::Math::TMatrix<T> TTransform2::To3DMatrix() const
```

AST · строки 830–841

```
832 Объявляет — T A, B, C, D;
833 Вызывает M.GetMatrix(A, B, C, D)
835 Возвращает UE::Math::TMatrix<T>( UE::Math::TPlane<T>( A, B, 0.0f, 0.0f), UE::Math::TPlane<T>( C, D, 0.0f, 0.0f), UE::Math::TPlane<T>( 0.0f, 0.0f, 1.0f, 0.0f), UE::Math::TPlane<T>(Trans.X, Trans.Y, 0.0f, 1.0f) )
```

<a id="sym-1220565"></a>

## TTransform2::ContainsNaN

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 844 · function

```
bool TTransform2::ContainsNaN() const
```

AST · строки 844–847

```
846 Возвращает M.ContainsNaN() || Trans.ContainsNaN()
```

<a id="sym-1220566"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 871 · function

```
TTransform2<T> Concatenate(const TScale2<T> & Scale,const UE::Math::TVector2<V> & Translation)
```

AST · строки 871–874

```
873 Возвращает TTransform2<T>(Scale, Translation)
```

<a id="sym-1220567"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 878 · function

```
TTransform2<T> Concatenate(const TShear2<T> & Shear,const UE::Math::TVector2<V> & Translation)
```

AST · строки 878–881

```
880 Возвращает TTransform2<T>(Shear, Translation)
```

<a id="sym-1220568"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 885 · function

```
TTransform2<T> Concatenate(const TQuat2<T> & Rot,const UE::Math::TVector2<V> & Translation)
```

AST · строки 885–888

```
887 Возвращает TTransform2<T>(Rot, Translation)
```

<a id="sym-1220569"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 892 · function

```
TTransform2<T> Concatenate(const TMatrix2x2<T> & Transform,const UE::Math::TVector2<V> & Translation)
```

AST · строки 892–895

```
894 Возвращает TTransform2<T>(Transform, Translation)
```

<a id="sym-1220570"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 899 · function

```
TTransform2<T> Concatenate(const TTransform2<T> & Transform,const UE::Math::TVector2<V> & Translation)
```

AST · строки 899–902

```
901 Возвращает TTransform2<T>(Transform.GetMatrix(), Concatenate((UE::Math::TVector2<T>)Transform.GetTranslation(), (UE::Math::TVector2<T>)Translation))
```

<a id="sym-1220571"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 906 · function

```
TTransform2<T> Concatenate(const UE::Math::TVector2<V> & Translation,const TScale2<T> & Scale)
```

AST · строки 906–909

```
908 Возвращает TTransform2<T>(Scale, ::TransformPoint(Scale, Translation))
```

<a id="sym-1220572"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 913 · function

```
TTransform2<T> Concatenate(const UE::Math::TVector2<V> & Translation,const TShear2<T> & Shear)
```

AST · строки 913–916

```
915 Возвращает TTransform2<T>(Shear, ::TransformPoint(Shear, Translation))
```

<a id="sym-1220573"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 920 · function

```
TTransform2<T> Concatenate(const UE::Math::TVector2<V> & Translation,const TQuat2<T> & Rot)
```

AST · строки 920–923

```
922 Возвращает TTransform2<T>(Rot, ::TransformPoint(Rot, Translation))
```

<a id="sym-1220574"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 927 · function

```
TTransform2<T> Concatenate(const UE::Math::TVector2<V> & Translation,const TMatrix2x2<T> & Transform)
```

AST · строки 927–930

```
929 Возвращает TTransform2<T>(Transform, ::TransformPoint(Transform, Translation))
```

<a id="sym-1220575"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus2D.h, строка 934 · function

```
TTransform2<T> Concatenate(const UE::Math::TVector2<V> & Translation,const TTransform2<T> & Transform)
```

AST · строки 934–937

```
936 Возвращает TTransform2<T>(Transform.GetMatrix(), Concatenate(::TransformPoint(Transform.GetMatrix(), (UE::Math::TVector2<T>)Translation), (UE::Math::TVector2<T>)Transform.GetTranslation()))
```

<a id="sym-1220576"></a>

## TScale::TScale

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 46 · function

```
TScale::TScale()
```

AST · строки 46–46

```
46 Инициализирует — :Scale(1.0f)
46 Пустое тело функции.
```

<a id="sym-1220577"></a>

## TScale::TScale

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 48 · function

```
TScale::TScale(T InScale)
```

AST · строки 48–48

```
48 Инициализирует — :Scale(InScale)
48 Пустое тело функции.
```

<a id="sym-1220578"></a>

## TScale::TScale

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 51 · function

```
TScale::TScale(const UE::Math::TVector<VType> & InScale)
```

AST · строки 51–51

```
51 Инициализирует — : Scale((Vector3Type)InScale)
51 Пустое тело функции.
```

<a id="sym-1220579"></a>

## TScale::GetVector

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 53 · function

```
const Vector3Type & TScale::GetVector() const
```

Границы Ctags · строки 53–56

```
55 Возвращает Scale
```

<a id="sym-1220580"></a>

## TScale::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 58 · function

```
TScale TScale::Concatenate(const TScale & RHS) const
```

AST · строки 58–61

```
60 Возвращает TScale(Scale * RHS.GetVector())
```

<a id="sym-1220581"></a>

## TScale::Inverse

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 63 · function

```
TScale TScale::Inverse() const
```

AST · строки 63–66

```
65 Возвращает TScale(Vector3Type(1.0f / Scale.X, 1.0f / Scale.Y, 1.0f / Scale.Z))
```

<a id="sym-1220582"></a>

## TransformConverter::Convert

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 78 · function

```
FRotator3f TransformConverter::Convert(const FMatrix44f & Transform)
```

Возвращает результат Transform.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает Transform.Rotator()
```

<a id="sym-1220583"></a>

## TransformConverter::Convert

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 82 · function

```
FRotator3d TransformConverter::Convert(const FMatrix44d & Transform)
```

Возвращает результат Transform.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает Transform.Rotator()
```

<a id="sym-1220584"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 99 · function

```
decltype(Transform.ToMatrix ()) ToMatrix(const TransformType & Transform)
```

Возвращает результат Transform.ToMatrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Transform.ToMatrix()
```

<a id="sym-1220585"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 110 · function

```
const UE::Math::TMatrix<float> & ToMatrix(const UE::Math::TMatrix<float> & Transform)
```

Границы Ctags · строки 110–113

```
112 Возвращает Transform
```

<a id="sym-1220586"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 115 · function

```
const UE::Math::TMatrix<double> & ToMatrix(const UE::Math::TMatrix<double> & Transform)
```

Границы Ctags · строки 115–118

```
117 Возвращает Transform
```

<a id="sym-1220587"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 126 · function

```
UE::Math::TMatrix<float> ToMatrix(float Scale)
```

AST · строки 126–129

```
128 Возвращает UE::Math::TScaleMatrix<float>(Scale)
```

<a id="sym-1220588"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 131 · function

```
UE::Math::TMatrix<double> ToMatrix(double Scale)
```

AST · строки 131–134

```
133 Возвращает UE::Math::TScaleMatrix<double>(Scale)
```

<a id="sym-1220589"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 142 · function

```
UE::Math::TMatrix<float> ToMatrix(const TScale<float> & Scale)
```

AST · строки 142–145

```
144 Возвращает UE::Math::TScaleMatrix<float>(UE::Math::TVector<float>(Scale.GetVector()))
```

<a id="sym-1220590"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 146 · function

```
UE::Math::TMatrix<double> ToMatrix(const TScale<double> & Scale)
```

AST · строки 146–149

```
148 Возвращает UE::Math::TScaleMatrix<double>(UE::Math::TVector<double>(Scale.GetVector()))
```

<a id="sym-1220591"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 157 · function

```
UE::Math::TMatrix<float> ToMatrix(const UE::Math::TVector<float> & Translation)
```

AST · строки 157–160

```
159 Возвращает UE::Math::TTranslationMatrix<float>(UE::Math::TVector<float>(Translation))
```

<a id="sym-1220592"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 161 · function

```
UE::Math::TMatrix<double> ToMatrix(const UE::Math::TVector<double> & Translation)
```

AST · строки 161–164

```
163 Возвращает UE::Math::TTranslationMatrix<double>(UE::Math::TVector<double>(Translation))
```

<a id="sym-1220593"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 172 · function

```
UE::Math::TMatrix<float> ToMatrix(const UE::Math::TRotator<float> & Rotation)
```

AST · строки 172–175

```
174 Возвращает UE::Math::TRotationMatrix<float>(UE::Math::TRotator<float>(Rotation))
```

<a id="sym-1220594"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 176 · function

```
UE::Math::TMatrix<double> ToMatrix(const UE::Math::TRotator<double> & Rotation)
```

AST · строки 176–179

```
178 Возвращает UE::Math::TRotationMatrix<double>(UE::Math::TRotator<double>(Rotation))
```

<a id="sym-1220595"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 187 · function

```
UE::Math::TMatrix<float> ToMatrix(const UE::Math::TQuat<float> & Rotation)
```

AST · строки 187–190

```
189 Возвращает UE::Math::TRotationMatrix<float>::Make(UE::Math::TQuat<float>(Rotation))
```

<a id="sym-1220596"></a>

## ToMatrix

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 191 · function

```
UE::Math::TMatrix<double> ToMatrix(const UE::Math::TQuat<double> & Rotation)
```

AST · строки 191–194

```
193 Возвращает UE::Math::TRotationMatrix<double>::Make(UE::Math::TQuat<double>(Rotation))
```

<a id="sym-1220597"></a>

## TransformConverter::Convert

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 206 · function

```
decltype((FMatrix44f)ToMatrix (Transform)) TransformConverter::Convert(const OtherTransformType & Transform)
```

AST · строки 206–209

```
208 Возвращает (FMatrix44f)ToMatrix(Transform)
```

<a id="sym-1220598"></a>

## TransformConverter::Convert

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 216 · function

```
decltype((FMatrix44d)ToMatrix (Transform)) TransformConverter::Convert(const OtherTransformType & Transform)
```

AST · строки 216–219

```
218 Возвращает (FMatrix44d)ToMatrix(Transform)
```

<a id="sym-1220599"></a>

## UE::Math::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 285 · function

```
UE::Math::TMatrix<T> UE::Math::Concatenate(const UE::Math::TMatrix<T> & LHS,const UE::Math::TMatrix<T> & RHS)
```

AST · строки 285–288

```
287 Возвращает LHS * RHS
```

<a id="sym-1220600"></a>

## UE::Math::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 299 · function

```
UE::Math::TVector<T> UE::Math::Concatenate(const UE::Math::TVector<T> & LHS,const UE::Math::TVector<T> & RHS)
```

AST · строки 299–302

```
301 Возвращает LHS + RHS
```

<a id="sym-1220601"></a>

## UE::Math::Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 316 · function

```
UE::Math::TQuat<T> UE::Math::Concatenate(const UE::Math::TQuat<T> & LHS,const UE::Math::TQuat<T> & RHS)
```

AST · строки 316–319

```
318 Возвращает RHS * LHS
```

<a id="sym-1220602"></a>

## Concatenate

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 332 · function

```
UE::Math::TRotator<T> Concatenate(const UE::Math::TRotator<T> & LHS,const UE::Math::TRotator<T> & RHS)
```

AST · строки 332–336

```
335 Возвращает TransformCast<UE::Math::TRotator<T>>(Concatenate(TransformCast<UE::Math::TMatrix<T>>(LHS), TransformCast<UE::Math::TMatrix<T>>(RHS)))
```

<a id="sym-1220603"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 354 · function

```
UE::Math::TMatrix<T> Inverse(const UE::Math::TMatrix<T> & Transform)
```

Возвращает результат Transform.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает Transform.Inverse()
```

<a id="sym-1220604"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 367 · function

```
UE::Math::TRotator<T> Inverse(const UE::Math::TRotator<T> & Transform)
```

AST · строки 367–371

```
369 Объявляет — UE::Math::TVector<T> EulerAngles = Transform.Euler();
370 Возвращает UE::Math::TRotator<T>::MakeFromEuler(UE::Math::TVector<T>(-EulerAngles.Z, -EulerAngles.Y, -EulerAngles.X))
```

<a id="sym-1220605"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 381 · function

```
UE::Math::TQuat<T> Inverse(const UE::Math::TQuat<T> & Transform)
```

Возвращает результат Transform.Inverse без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает Transform.Inverse()
```

<a id="sym-1220606"></a>

## Inverse

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 394 · function

```
UE::Math::TVector<T> Inverse(const UE::Math::TVector<T> & Transform)
```

AST · строки 394–397

```
396 Возвращает -Transform
```

<a id="sym-1220607"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 410 · function

```
UE::Math::TVector<T> TransformPoint(const UE::Math::TMatrix<T> & Transform,const UE::Math::TVector<T> & Point)
```

Возвращает результат Transform.TransformPosition с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает Transform.TransformPosition(Point)
```

<a id="sym-1220608"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 419 · function

```
UE::Math::TVector<T> TransformPoint(const UE::Math::TQuat<T> & Transform,const UE::Math::TVector<T> & Point)
```

Возвращает результат Transform.RotateVector с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает Transform.RotateVector(Point)
```

<a id="sym-1220609"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 428 · function

```
UE::Math::TVector<T> TransformVector(const UE::Math::TQuat<T> & Transform,const UE::Math::TVector<T> & Vector)
```

Возвращает результат Transform.RotateVector с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает Transform.RotateVector(Vector)
```

<a id="sym-1220610"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 437 · function

```
UE::Math::TVector<T> TransformPoint(const UE::Math::TRotator<T> & Transform,const UE::Math::TVector<T> & Point)
```

Возвращает результат Transform.RotateVector с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает Transform.RotateVector(Point)
```

<a id="sym-1220611"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 446 · function

```
UE::Math::TVector<T> TransformVector(const UE::Math::TRotator<T> & Transform,const UE::Math::TVector<T> & Vector)
```

Возвращает результат Transform.RotateVector с аргументами Vector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–449

```
448 Возвращает Transform.RotateVector(Vector)
```

<a id="sym-1220612"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 455 · function

```
UE::Math::TVector<T> TransformPoint(const UE::Math::TVector<T> & Transform,const UE::Math::TVector<T> & Point)
```

AST · строки 455–458

```
457 Возвращает Transform + Point
```

<a id="sym-1220613"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 464 · function

```
const UE::Math::TVector<T> & TransformVector(const UE::Math::TVector<T> & Transform,const UE::Math::TVector<T> & Vector)
```

Границы Ctags · строки 464–467

```
466 Возвращает Vector
```

<a id="sym-1220614"></a>

## TransformPoint

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 473 · function

```
UE::Math::TVector<T> TransformPoint(const TScale<T> & Transform,const UE::Math::TVector<T> & Point)
```

AST · строки 473–476

```
475 Возвращает Transform.GetVector() * Point
```

<a id="sym-1220615"></a>

## TransformVector

Source/Runtime/Core/Public/Math/TransformCalculus3D.h, строка 482 · function

```
UE::Math::TVector<T> TransformVector(const TScale<T> & Transform,const UE::Math::TVector<T> & Vector)
```

AST · строки 482–485

```
484 Возвращает Transform.GetVector() * Vector
```

<a id="sym-1220616"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Scale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 61 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_Scale3D() const
```

AST · строки 61–67

```
63 Если (Scale3D.ContainsNaN())
65   Вызывает logOrEnsureNanError(TEXT("TTransform<T> Scale3D contains NaN: %s"), *Scale3D.ToString())
```

<a id="sym-1220617"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Translate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 69 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_Translate() const
```

AST · строки 69–75

```
71 Если (Translation.ContainsNaN())
73   Вызывает logOrEnsureNanError(TEXT("TTransform<T> Translation contains NaN: %s"), *Translation.ToString())
```

<a id="sym-1220618"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Rotate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 77 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_Rotate() const
```

AST · строки 77–83

```
79 Если (Rotation.ContainsNaN())
81   Вызывает logOrEnsureNanError(TEXT("TTransform<T> Rotation contains NaN: %s"), *Rotation.ToString())
```

<a id="sym-1220619"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_All

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 85 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_All() const
```

AST · строки 85–90

```
87 Вызывает DiagnosticCheckNaN_Scale3D()
88 Вызывает DiagnosticCheckNaN_Rotate()
89 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220620"></a>

## UE::Math::TTransform::DiagnosticCheck_IsValid

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 92 · function

```
void UE::Math::TTransform::DiagnosticCheck_IsValid() const
```

AST · строки 92–100

```
94 Вызывает DiagnosticCheckNaN_All()
95 Если (!IsValid())
97   Вызывает logOrEnsureNanError(TEXT("TTransform<T> transform is not valid: %s"), *ToHumanReadableString())
```

<a id="sym-1220621"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Translate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 102 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_Translate() const
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1220622"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Rotate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 103 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_Rotate() const
```

AST · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1220623"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Scale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 104 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_Scale3D() const
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-1220624"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_All

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 105 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_All() const
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1220625"></a>

## UE::Math::TTransform::DiagnosticCheck_IsValid

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 106 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheck_IsValid() const
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1220626"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 110 · function

```
UE::Math::TTransform::TTransform()
```

AST · строки 110–115

```
111 Инициализирует — : Rotation(0.f, 0.f, 0.f, 1.f) , Translation(0.f) , Scale3D(TVector<T>::OneVector)
114 Пустое тело функции.
```

<a id="sym-1220627"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 122 · function

```
UE::Math::TTransform::TTransform(const TVector<T> & InTranslation)
```

AST · строки 122–128

```
123 Инициализирует — : Rotation(TQuat<T>::Identity), Translation(InTranslation), Scale3D(TVector<T>::OneVector)
127 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220628"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 133 · function

```
UE::Math::TTransform::TTransform(ENoInit)
```

AST · строки 133–145

```
137 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
139   Объявляет — T qnan = FMath::Log2(-5.3f);
140   Вызывает check(FMath::IsNaN(qnan))
141   Записывает в Translation.X значение Translation.Y = Translation.Z = qnan
142   Записывает в Rotation.X значение Rotation.Y = Rotation.Z = Rotation.W = qnan
143   Записывает в Scale3D.X значение Scale3D.Y = Scale3D.Z = qnan
```

<a id="sym-1220629"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 152 · function

```
UE::Math::TTransform::TTransform(const TQuat<T> & InRotation)
```

AST · строки 152–158

```
153 Инициализирует — : Rotation(InRotation), Translation(TVector<T>::ZeroVector), Scale3D(TVector<T>::OneVector)
157 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220630"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 165 · function

```
UE::Math::TTransform::TTransform(const TRotator<T> & InRotation)
```

AST · строки 165–171

```
166 Инициализирует — : Rotation(InRotation), Translation(TVector<T>::ZeroVector), Scale3D(TVector<T>::OneVector)
170 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220631"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 180 · function

```
UE::Math::TTransform::TTransform(const TQuat<T> & InRotation,const TVector<T> & InTranslation,const TVector<T> & InScale3D=TVector<T>::OneVector)
```

AST · строки 180–186

```
181 Инициализирует — : Rotation(InRotation), Translation(InTranslation), Scale3D(InScale3D)
185 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220632"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 195 · function

```
UE::Math::TTransform::TTransform(const TRotator<T> & InRotation,const TVector<T> & InTranslation,const TVector<T> & InScale3D=TVector<T>::OneVector)
```

AST · строки 195–201

```
196 Инициализирует — : Rotation(InRotation), Translation(InTranslation), Scale3D(InScale3D)
200 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220633"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 206 · function

```
UE::Math::TTransform::TTransform(const TMatrix<T> & InMatrix)
```

AST · строки 206–210

```
208 Вызывает SetFromMatrix(InMatrix)
209 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220634"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 213 · function

```
UE::Math::TTransform::TTransform(const TVector<T> & InX,const TVector<T> & InY,const TVector<T> & InZ,const TVector<T> & InTranslation)
```

AST · строки 213–217

```
215 Вызывает SetFromMatrix(TMatrix<T>(InX, InY, InZ, InTranslation))
216 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220635"></a>

## UE::Math::TTransform::DebugPrint

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 222 · prototype

```
void UE::Math::TTransform::DebugPrint() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197286) · [вариант 2](symbols-1198.md#sym-1197296)

Комментарий исходника

```
Does a debugf of the contents of this Transform.
```

<a id="sym-1220636"></a>

## UE::Math::TTransform::DebugEqualMatrix

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 225 · prototype

```
bool UE::Math::TTransform::DebugEqualMatrix(const TMatrix<T> & Matrix) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197294) · [вариант 2](symbols-1198.md#sym-1197304)

Комментарий исходника

```
Debug purpose only *
```

<a id="sym-1220637"></a>

## UE::Math::TTransform::ToHumanReadableString

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 228 · prototype

```
FString UE::Math::TTransform::ToHumanReadableString() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197287) · [вариант 2](symbols-1198.md#sym-1197297)

Комментарий исходника

```
Convert TTransform<T> contents to a string
```

<a id="sym-1220638"></a>

## UE::Math::TTransform::ToString

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 230 · prototype

```
FString UE::Math::TTransform::ToString() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197288) · [вариант 2](symbols-1198.md#sym-1197298)

<a id="sym-1220639"></a>

## UE::Math::TTransform::InitFromString

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 233 · prototype

```
bool UE::Math::TTransform::InitFromString(const FString & InSourceString)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197289) · [вариант 2](symbols-1198.md#sym-1197299)

Комментарий исходника

```
Acceptable form: "%f,%f,%f|%f,%f,%f|%f,%f,%f"
```

<a id="sym-1220640"></a>

## UE::Math::TTransform::ToMatrixWithScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 238 · function

```
TMatrix<T> UE::Math::TTransform::ToMatrixWithScale() const
```

AST · строки 238–290

```
240 Объявляет — TMatrix<T> OutMatrix;
242 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
244   Вызывает check(IsRotationNormalized())
246 Записывает в OutMatrix.M[3][0] значение Translation.X
247 Записывает в OutMatrix.M[3][1] значение Translation.Y
248 Записывает в OutMatrix.M[3][2] значение Translation.Z
250 Объявляет — const FReal x2 = Rotation.X + Rotation.X;
251 Объявляет — const FReal y2 = Rotation.Y + Rotation.Y;
252 Объявляет — const FReal z2 = Rotation.Z + Rotation.Z;
254 Объявляет — const FReal xx2 = Rotation.X * x2;
255 Объявляет — const FReal yy2 = Rotation.Y * y2;
256 Объявляет — const FReal zz2 = Rotation.Z * z2;
258 Записывает в OutMatrix.M[0][0] значение (1.0f - (yy2 + zz2)) * Scale3D.X
259 Записывает в OutMatrix.M[1][1] значение (1.0f - (xx2 + zz2)) * Scale3D.Y
260 Записывает в OutMatrix.M[2][2] значение (1.0f - (xx2 + yy2)) * Scale3D.Z
263 Объявляет — const FReal yz2 = Rotation.Y * z2;
264 Объявляет — const FReal wx2 = Rotation.W * x2;
266 Записывает в OutMatrix.M[2][1] значение (yz2 - wx2) * Scale3D.Z
267 Записывает в OutMatrix.M[1][2] значение (yz2 + wx2) * Scale3D.Y
270 Объявляет — const FReal xy2 = Rotation.X * y2;
271 Объявляет — const FReal wz2 = Rotation.W * z2;
273 Записывает в OutMatrix.M[1][0] значение (xy2 - wz2) * Scale3D.Y
274 Записывает в OutMatrix.M[0][1] значение (xy2 + wz2) * Scale3D.X
277 Объявляет — const FReal xz2 = Rotation.X * z2;
278 Объявляет — const FReal wy2 = Rotation.W * y2;
280 Записывает в OutMatrix.M[2][0] значение (xz2 + wy2) * Scale3D.Z
281 Записывает в OutMatrix.M[0][2] значение (xz2 - wy2) * Scale3D.X
284 Записывает в OutMatrix.M[0][3] значение 0.0f
285 Записывает в OutMatrix.M[1][3] значение 0.0f
286 Записывает в OutMatrix.M[2][3] значение 0.0f
287 Записывает в OutMatrix.M[3][3] значение 1.0f
289 Возвращает OutMatrix
```

<a id="sym-1220641"></a>

## UE::Math::TTransform::ToInverseMatrixWithScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 295 · function

```
UE_FORCEINLINE_HINT TMatrix<T> UE::Math::TTransform::ToInverseMatrixWithScale() const
```

AST · строки 295–299

```
298 Возвращает ToMatrixWithScale().Inverse()
```

<a id="sym-1220642"></a>

## UE::Math::TTransform::Inverse

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 304 · function

```
TTransform<T> UE::Math::TTransform::Inverse() const
```

AST · строки 304–312

```
306 Объявляет — TQuat<T> InvRotation = Rotation.Inverse();
308 Объявляет — TVector<T> InvScale3D = GetSafeScaleReciprocal(Scale3D);
309 Объявляет — TVector<T> InvTranslation = InvRotation * (InvScale3D * -Translation);
311 Возвращает TTransform(InvRotation, InvTranslation, InvScale3D)
```

<a id="sym-1220643"></a>

## UE::Math::TTransform::ToMatrixNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 317 · function

```
TMatrix<T> UE::Math::TTransform::ToMatrixNoScale() const
```

AST · строки 317–369

```
319 Объявляет — TMatrix<T> OutMatrix;
321 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
323   Вызывает check(IsRotationNormalized())
325 Записывает в OutMatrix.M[3][0] значение Translation.X
326 Записывает в OutMatrix.M[3][1] значение Translation.Y
327 Записывает в OutMatrix.M[3][2] значение Translation.Z
329 Объявляет — const FReal x2 = Rotation.X + Rotation.X;
330 Объявляет — const FReal y2 = Rotation.Y + Rotation.Y;
331 Объявляет — const FReal z2 = Rotation.Z + Rotation.Z;
333 Объявляет — const FReal xx2 = Rotation.X * x2;
334 Объявляет — const FReal yy2 = Rotation.Y * y2;
335 Объявляет — const FReal zz2 = Rotation.Z * z2;
337 Записывает в OutMatrix.M[0][0] значение (1.0f - (yy2 + zz2))
338 Записывает в OutMatrix.M[1][1] значение (1.0f - (xx2 + zz2))
339 Записывает в OutMatrix.M[2][2] значение (1.0f - (xx2 + yy2))
342 Объявляет — const FReal yz2 = Rotation.Y * z2;
343 Объявляет — const FReal wx2 = Rotation.W * x2;
345 Записывает в OutMatrix.M[2][1] значение (yz2 - wx2)
346 Записывает в OutMatrix.M[1][2] значение (yz2 + wx2)
349 Объявляет — const FReal xy2 = Rotation.X * y2;
350 Объявляет — const FReal wz2 = Rotation.W * z2;
352 Записывает в OutMatrix.M[1][0] значение (xy2 - wz2)
353 Записывает в OutMatrix.M[0][1] значение (xy2 + wz2)
356 Объявляет — const FReal xz2 = Rotation.X * z2;
357 Объявляет — const FReal wy2 = Rotation.W * y2;
359 Записывает в OutMatrix.M[2][0] значение (xz2 + wy2)
360 Записывает в OutMatrix.M[0][2] значение (xz2 - wy2)
363 Записывает в OutMatrix.M[0][3] значение 0.0f
364 Записывает в OutMatrix.M[1][3] значение 0.0f
365 Записывает в OutMatrix.M[2][3] значение 0.0f
366 Записывает в OutMatrix.M[3][3] значение 1.0f
368 Возвращает OutMatrix
```

<a id="sym-1220644"></a>

## UE::Math::TTransform::Blend

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 372 · function

```
void UE::Math::TTransform::Blend(const TTransform<T> & Atom1,const TTransform<T> & Atom2,float Alpha)
```

AST · строки 372–399

```
374 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
376   Вызывает check(Atom1.IsRotationNormalized())
377   Вызывает check(Atom2.IsRotationNormalized())
379 Если (Alpha <= ZERO_ANIMWEIGHT_THRESH)
382   Записывает в (*this) значение Atom1
384 Иначе
384   Если (Alpha >= 1.f - ZERO_ANIMWEIGHT_THRESH)
387     Записывает в (*this) значение Atom2
389   Иначе
392     Записывает в Translation значение FMath::Lerp(Atom1.Translation, Atom2.Translation, Alpha)
393     Записывает в Scale3D значение FMath::Lerp(Atom1.Scale3D, Atom2.Scale3D, Alpha)
394     Записывает в Rotation значение TQuat<T>::FastLerp(Atom1.Rotation, Atom2.Rotation, Alpha)
397     Вызывает Rotation.Normalize()
```

<a id="sym-1220645"></a>

## UE::Math::TTransform::BlendWith

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 402 · function

```
void UE::Math::TTransform::BlendWith(const TTransform<T> & OtherAtom,float Alpha)
```

AST · строки 402–427

```
404 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
406   Вызывает check(IsRotationNormalized())
407   Вызывает check(OtherAtom.IsRotationNormalized())
409 Если (Alpha > ZERO_ANIMWEIGHT_THRESH)
411   Если (Alpha >= 1.f - ZERO_ANIMWEIGHT_THRESH)
414     Записывает в (*this) значение OtherAtom
416   Иначе
419     Записывает в Translation значение FMath::Lerp(Translation, OtherAtom.Translation, Alpha)
420     Записывает в Scale3D значение FMath::Lerp(Scale3D, OtherAtom.Scale3D, Alpha)
421     Записывает в Rotation значение TQuat<T>::FastLerp(Rotation, OtherAtom.Rotation, Alpha)
424     Вызывает Rotation.Normalize()
```

<a id="sym-1220646"></a>

## UE::Math::TTransform::operator +

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 435 · function

```
UE_FORCEINLINE_HINT TTransform<T> UE::Math::TTransform::operator +(const TTransform<T> & Atom) const
```

Возвращает результат TTransform с аргументами Rotation + Atom.Rotation, Translation + Atom.Translation, Scale3D + Atom.Scale3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 435–438

```
437 Возвращает TTransform(Rotation + Atom.Rotation, Translation + Atom.Translation, Scale3D + Atom.Scale3D)
```

<a id="sym-1220647"></a>

## UE::Math::TTransform::operator +=

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 440 · function

```
TTransform<T> & UE::Math::TTransform::operator +=(const TTransform<T> & Atom)
```

Границы Ctags · строки 440–452

```
442 Обновляет Translation операцией += с Atom.Translation
444 Обновляет Rotation.X операцией += с Atom.Rotation.X
445 Обновляет Rotation.Y операцией += с Atom.Rotation.Y
446 Обновляет Rotation.Z операцией += с Atom.Rotation.Z
447 Обновляет Rotation.W операцией += с Atom.Rotation.W
449 Обновляет Scale3D операцией += с Atom.Scale3D
451 Возвращает *this
```

<a id="sym-1220648"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 454 · function

```
UE_FORCEINLINE_HINT TTransform<T> UE::Math::TTransform::operator *(T Mult) const
```

Возвращает результат TTransform с аргументами Rotation * Mult, Translation * Mult, Scale3D * Mult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 454–457

```
456 Возвращает TTransform(Rotation * Mult, Translation * Mult, Scale3D * Mult)
```

<a id="sym-1220649"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 459 · function

```
TTransform<T> & UE::Math::TTransform::operator *=(T Mult)
```

Границы Ctags · строки 459–469

```
461 Обновляет Translation операцией *= с Mult
462 Обновляет Rotation.X операцией *= с Mult
463 Обновляет Rotation.Y операцией *= с Mult
464 Обновляет Rotation.Z операцией *= с Mult
465 Обновляет Rotation.W операцией *= с Mult
466 Обновляет Scale3D операцией *= с Mult
468 Возвращает *this
```

<a id="sym-1220650"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 478 · prototype

```
TTransform<T> UE::Math::TTransform::operator *(const TTransform<T> & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220761) · [вариант 2](symbols-1221.md#sym-1220922)

Комментарий исходника

```
Return a transform that is the result of this multiplied by another transform.
Order matters when composing transforms : C = A * B will yield a transform C that logically first applies A then B to any subsequent transformation.

@param  Other other transform by which to multiply.
@return new transform: this * Other
```

<a id="sym-1220651"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 487 · prototype

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::operator *=(const TTransform<T> & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220762) · [вариант 2](symbols-1221.md#sym-1220923)

Комментарий исходника

```
Sets this transform to the result of this multiplied by another transform.
Order matters when composing transforms : C = A * B will yield a transform C that logically first applies A then B to any subsequent transformation.

@param  Other other transform by which to multiply.
```

<a id="sym-1220652"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 496 · prototype

```
TTransform<T> UE::Math::TTransform::operator *(const TQuat<T> & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220763) · [вариант 2](symbols-1221.md#sym-1220924)

Комментарий исходника

```
Return a transform that is the result of this multiplied by another transform (made only from a rotation).
Order matters when composing transforms : C = A * B will yield a transform C that logically first applies A then B to any subsequent transformation.

@param  Other other quaternion rotation by which to multiply.
@return new transform: this * TTransform(Other)
```

<a id="sym-1220653"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 504 · prototype

```
void UE::Math::TTransform::operator *=(const TQuat<T> & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220764) · [вариант 2](symbols-1221.md#sym-1220925)

Комментарий исходника

```
Sets this transform to the result of this multiplied by another transform (made only from a rotation).
Order matters when composing transforms : C = A * B will yield a transform C that logically first applies A then B to any subsequent transformation.

@param  Other other quaternion rotation by which to multiply.
```

<a id="sym-1220654"></a>

## UE::Math::TTransform::AnyHasNegativeScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 506 · prototype

```
bool UE::Math::TTransform::AnyHasNegativeScale(const TVector<T> & InScale3D,const TVector<T> & InOtherScale3D)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220740) · [вариант 2](symbols-1221.md#sym-1220902)

<a id="sym-1220655"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 507 · prototype

```
void UE::Math::TTransform::ScaleTranslation(const TVector<T> & InScale3D)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220741) · [вариант 2](symbols-1221.md#sym-1220903)

<a id="sym-1220656"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 508 · prototype

```
void UE::Math::TTransform::ScaleTranslation(const FReal & Scale)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220742)

<a id="sym-1220657"></a>

## UE::Math::TTransform::RemoveScaling

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 509 · prototype

```
void UE::Math::TTransform::RemoveScaling(FReal Tolerance=UE_SMALL_NUMBER)
```

Реализация для этой записи пока не установлена.

<a id="sym-1220658"></a>

## UE::Math::TTransform::GetMaximumAxisScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 510 · prototype

```
T UE::Math::TTransform::GetMaximumAxisScale() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220768)

<a id="sym-1220659"></a>

## UE::Math::TTransform::GetMinimumAxisScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 511 · prototype

```
T UE::Math::TTransform::GetMinimumAxisScale() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220769)

<a id="sym-1220660"></a>

## UE::Math::TTransform::GetRelativeTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 522 · prototype

```
TTransform<T> UE::Math::TTransform::GetRelativeTransform(const TTransform<T> & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197293) · [вариант 2](symbols-1198.md#sym-1197303)

Комментарий исходника

```
*****************************************************************************************
The below 2 functions are the ones to get delta transform and return TTransform<T> format that can be concatenated
Inverse itself can't concatenate with VQS format(since VQS always transform from S->Q->T, where inverse happens from T(-1)->Q(-1)->S(-1))
So these 2 provides ways to fix this
GetRelativeTransform returns this*Other(-1) and parameter is Other(not Other(-1))
GetRelativeTransformReverse returns this(-1)*Other, and parameter is Other.
*****************************************************************************************
```

<a id="sym-1220661"></a>

## UE::Math::TTransform::GetRelativeTransformReverse

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 523 · prototype

```
TTransform<T> UE::Math::TTransform::GetRelativeTransformReverse(const TTransform<T> & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197290) · [вариант 2](symbols-1198.md#sym-1197300)

Комментарий исходника

```
*****************************************************************************************
The below 2 functions are the ones to get delta transform and return TTransform<T> format that can be concatenated
Inverse itself can't concatenate with VQS format(since VQS always transform from S->Q->T, where inverse happens from T(-1)->Q(-1)->S(-1))
So these 2 provides ways to fix this
GetRelativeTransform returns this*Other(-1) and parameter is Other(not Other(-1))
GetRelativeTransformReverse returns this(-1)*Other, and parameter is Other.
*****************************************************************************************
```

<a id="sym-1220662"></a>

## UE::Math::TTransform::SetToRelativeTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 528 · prototype

```
void UE::Math::TTransform::SetToRelativeTransform(const TTransform<T> & ParentTransform)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197291) · [вариант 2](symbols-1198.md#sym-1197301)

Комментарий исходника

```
Set current transform and the relative to ParentTransform.
Equates to This = This->GetRelativeTransform(Parent), but saves the intermediate TTransform<T> storage and copy.
```

<a id="sym-1220663"></a>

## UE::Math::TTransform::TransformFVector4

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 530 · prototype

```
TVector4<T> UE::Math::TTransform::TransformFVector4(const TVector4<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220750) · [вариант 2](symbols-1221.md#sym-1220911)

<a id="sym-1220664"></a>

## UE::Math::TTransform::TransformFVector4NoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 531 · prototype

```
TVector4<T> UE::Math::TTransform::TransformFVector4NoScale(const TVector4<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220749) · [вариант 2](symbols-1221.md#sym-1220910)

<a id="sym-1220665"></a>

## UE::Math::TTransform::TransformPosition

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 532 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TTransform::TransformPosition(const TVector<T> & V) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1220666"></a>

## UE::Math::TTransform::TransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 533 · prototype

```
TVector<T> UE::Math::TTransform::TransformPositionNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220752) · [вариант 2](symbols-1221.md#sym-1220913)

<a id="sym-1220667"></a>

## UE::Math::TTransform::InverseTransformPosition

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 536 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformPosition(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220755) · [вариант 2](symbols-1221.md#sym-1220916)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220668"></a>

## UE::Math::TTransform::InverseTransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 537 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformPositionNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220756) · [вариант 2](symbols-1221.md#sym-1220917)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220669"></a>

## UE::Math::TTransform::TransformVector

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 538 · prototype

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TTransform::TransformVector(const TVector<T> & V) const
```

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220670"></a>

## UE::Math::TTransform::TransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 539 · prototype

```
TVector<T> UE::Math::TTransform::TransformVectorNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220754) · [вариант 2](symbols-1221.md#sym-1220915)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220671"></a>

## UE::Math::TTransform::InverseTransformVector

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 545 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformVector(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220757) · [вариант 2](symbols-1221.md#sym-1220918)

Комментарий исходника

```
Transform a direction vector by the inverse of this transform - will not take into account translation part.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT with adjoint of matrix inverse.
```

<a id="sym-1220672"></a>

## UE::Math::TTransform::InverseTransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 546 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformVectorNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220758) · [вариант 2](symbols-1221.md#sym-1220919)

Комментарий исходника

```
Transform a direction vector by the inverse of this transform - will not take into account translation part.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT with adjoint of matrix inverse.
```

<a id="sym-1220673"></a>

## UE::Math::TTransform::TransformRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 552 · prototype

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::TransformRotation(const TQuat<T> & Q) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220759) · [вариант 2](symbols-1221.md#sym-1220920)

Комментарий исходника

```
Transform a rotation.
For example if this is a LocalToWorld transform, TransformRotation(Q) would transform Q from local to world space.
```

<a id="sym-1220674"></a>

## UE::Math::TTransform::InverseTransformRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 558 · prototype

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::InverseTransformRotation(const TQuat<T> & Q) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220760) · [вариант 2](symbols-1221.md#sym-1220921)

Комментарий исходника

```
Inverse transform a rotation.
For example if this is a LocalToWorld transform, InverseTransformRotation(Q) would transform Q from world to local space.
```

<a id="sym-1220675"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 560 · prototype

```
TTransform<T> UE::Math::TTransform::GetScaled(T Scale) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220747) · [вариант 2](symbols-1221.md#sym-1220908)

<a id="sym-1220676"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 561 · prototype

```
TTransform<T> UE::Math::TTransform::GetScaled(TVector<T> Scale) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220748) · [вариант 2](symbols-1221.md#sym-1220909)

<a id="sym-1220677"></a>

## UE::Math::TTransform::GetScaledAxis

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 562 · prototype

```
TVector<T> UE::Math::TTransform::GetScaledAxis(EAxis::Type InAxis) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220765) · [вариант 2](symbols-1221.md#sym-1220926)

<a id="sym-1220678"></a>

## UE::Math::TTransform::GetUnitAxis

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 563 · prototype

```
TVector<T> UE::Math::TTransform::GetUnitAxis(EAxis::Type InAxis) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220766) · [вариант 2](symbols-1221.md#sym-1220927)

<a id="sym-1220679"></a>

## UE::Math::TTransform::Mirror

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 564 · prototype

```
void UE::Math::TTransform::Mirror(EAxis::Type MirrorAxis,EAxis::Type FlipAxis)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220767) · [вариант 2](symbols-1221.md#sym-1220928)

<a id="sym-1220680"></a>

## UE::Math::TTransform::GetSafeScaleReciprocal

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 565 · prototype

```
TVector<T> UE::Math::TTransform::GetSafeScaleReciprocal(const TVector<T> & InScale,FReal Tolerance=UE_SMALL_NUMBER)
```

Реализация для этой записи пока не установлена.

<a id="sym-1220681"></a>

## UE::Math::TTransform::GetLocation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 568 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TTransform::GetLocation() const
```

Возвращает результат GetTranslation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает GetTranslation()
```

<a id="sym-1220682"></a>

## UE::Math::TTransform::Rotator

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 573 · function

```
UE_FORCEINLINE_HINT TRotator<T> UE::Math::TTransform::Rotator() const
```

Возвращает результат Rotation.Rotator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает Rotation.Rotator()
```

<a id="sym-1220683"></a>

## UE::Math::TTransform::GetDeterminant

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 579 · function

```
UE_FORCEINLINE_HINT FReal UE::Math::TTransform::GetDeterminant() const
```

AST · строки 579–582

```
581 Возвращает (float)(Scale3D.X * Scale3D.Y * Scale3D.Z)
```

<a id="sym-1220684"></a>

## UE::Math::TTransform::SetLocation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 585 · function

```
void UE::Math::TTransform::SetLocation(const TVector<T> & Origin)
```

AST · строки 585–589

```
587 Записывает в Translation значение Origin
588 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220685"></a>

## UE::Math::TTransform::ContainsNaN

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 595 · function

```
bool UE::Math::TTransform::ContainsNaN() const
```

AST · строки 595–598

```
597 Возвращает (Translation.ContainsNaN() || Rotation.ContainsNaN() || Scale3D.ContainsNaN())
```

<a id="sym-1220686"></a>

## UE::Math::TTransform::IsValid

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 600 · function

```
bool UE::Math::TTransform::IsValid() const
```

AST · строки 600–613

```
602 Если (ContainsNaN())
604   Возвращает false
607 Если (!Rotation.IsNormalized())
609   Возвращает false
612 Возвращает true
```

<a id="sym-1220687"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 616 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TTransform<T> & M)
```

Границы Ctags · строки 616–622

```
618 Операция — Ar << M.Rotation
619 Операция — Ar << M.Translation
620 Операция — Ar << M.Scale3D
621 Возвращает Ar
```

<a id="sym-1220688"></a>

## UE::Math::TTransform::Serialize

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 624 · function

```
bool UE::Math::TTransform::Serialize(FArchive & Ar)
```

AST · строки 624–628

```
626 Операция — Ar << *this
627 Возвращает true
```

<a id="sym-1220689"></a>

## UE::Math::TTransform::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 630 · function

```
bool UE::Math::TTransform::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 630–646

```
633 Если (StructTag == NAME_Transform)
635   Возвращает false
638 Если (std::is_same_v<T, float>)
640   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Transform, Transform3f, Transform3d)
642 Иначе
644   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Transform, Transform3d, Transform3f)
```

<a id="sym-1220690"></a>

## UE::Math::TTransform::Private_RotationEquals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 662 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Private_RotationEquals(const TQuat<T> & InRotation,const FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат Rotation.Equals с аргументами InRotation, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–665

```
664 Возвращает Rotation.Equals(InRotation, Tolerance)
```

<a id="sym-1220691"></a>

## UE::Math::TTransform::Private_TranslationEquals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 667 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Private_TranslationEquals(const TVector<T> & InTranslation,const FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат Translation.Equals с аргументами InTranslation, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает Translation.Equals(InTranslation, Tolerance)
```

<a id="sym-1220692"></a>

## UE::Math::TTransform::Private_Scale3DEquals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 672 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Private_Scale3DEquals(const TVector<T> & InScale3D,const FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат Scale3D.Equals с аргументами InScale3D, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает Scale3D.Equals(InScale3D, Tolerance)
```

<a id="sym-1220693"></a>

## UE::Math::TTransform::AreRotationsEqual

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 680 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::AreRotationsEqual(const TTransform<T> & A,const TTransform<T> & B,FReal Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Private_RotationEquals с аргументами B.Rotation, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает A.Private_RotationEquals(B.Rotation, Tolerance)
```

<a id="sym-1220694"></a>

## UE::Math::TTransform::AreTranslationsEqual

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 686 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::AreTranslationsEqual(const TTransform<T> & A,const TTransform<T> & B,FReal Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Private_TranslationEquals с аргументами B.Translation, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 686–689

```
688 Возвращает A.Private_TranslationEquals(B.Translation, Tolerance)
```

<a id="sym-1220695"></a>

## UE::Math::TTransform::AreScale3DsEqual

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 692 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::AreScale3DsEqual(const TTransform<T> & A,const TTransform<T> & B,FReal Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Private_Scale3DEquals с аргументами B.Scale3D, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает A.Private_Scale3DEquals(B.Scale3D, Tolerance)
```

<a id="sym-1220696"></a>

## UE::Math::TTransform::RotationEquals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 700 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::RotationEquals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат AreRotationsEqual с аргументами *this, Other, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 700–703

```
702 Возвращает AreRotationsEqual(*this, Other, Tolerance)
```

<a id="sym-1220697"></a>

## UE::Math::TTransform::TranslationEquals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 706 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::TranslationEquals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат AreTranslationsEqual с аргументами *this, Other, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 706–709

```
708 Возвращает AreTranslationsEqual(*this, Other, Tolerance)
```

<a id="sym-1220698"></a>

## UE::Math::TTransform::Scale3DEquals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 712 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Scale3DEquals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат AreScale3DsEqual с аргументами *this, Other, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 712–715

```
714 Возвращает AreScale3DsEqual(*this, Other, Tolerance)
```

<a id="sym-1220699"></a>

## UE::Math::TTransform::Equals

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 718 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Equals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 718–721

```
720 Возвращает Private_TranslationEquals(Other.Translation, Tolerance) && Private_RotationEquals(Other.Rotation, Tolerance) && Private_Scale3DEquals(Other.Scale3D, Tolerance)
```

<a id="sym-1220700"></a>

## UE::Math::TTransform::Identical

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 724 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Identical(const TTransform<T> * Other,uint32 PortFlags) const
```

Возвращает результат Equals с аргументами *Other, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 724–727

```
726 Возвращает Equals(*Other, 0.f)
```

<a id="sym-1220701"></a>

## UE::Math::TTransform::EqualsNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 730 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::EqualsNoScale(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 730–733

```
732 Возвращает Private_TranslationEquals(Other.Translation, Tolerance) && Private_RotationEquals(Other.Rotation, Tolerance)
```

<a id="sym-1220702"></a>

## UE::Math::TTransform::Multiply

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 744 · prototype

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::Multiply(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

Комментарий исходника

```
Create a new transform: OutTransform = A * B.

Order matters when composing transforms : A * B will yield a transform that logically first applies A then B to any subsequent transformation.

@param  OutTransform pointer to transform that will store the result of A * B.
@param  A Transform A.
@param  B Transform B.
```

<a id="sym-1220703"></a>

## UE::Math::TTransform::SetComponents

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 752 · function

```
void UE::Math::TTransform::SetComponents(const TQuat<T> & InRotation,const TVector<T> & InTranslation,const TVector<T> & InScale3D)
```

AST · строки 752–759

```
754 Записывает в Rotation значение InRotation
755 Записывает в Translation значение InTranslation
756 Записывает в Scale3D значение InScale3D
758 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220704"></a>

## UE::Math::TTransform::SetIdentity

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 767 · function

```
void UE::Math::TTransform::SetIdentity()
```

AST · строки 767–772

```
769 Записывает в Rotation значение TQuat<T>::Identity
770 Записывает в Translation значение TVector<T>::ZeroVector
771 Записывает в Scale3D значение TVector<T>(1, 1, 1)
```

<a id="sym-1220705"></a>

## UE::Math::TTransform::SetIdentityZeroScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 780 · function

```
void UE::Math::TTransform::SetIdentityZeroScale()
```

AST · строки 780–785

```
782 Записывает в Rotation значение TQuat<T>::Identity
783 Записывает в Translation значение TVector<T>::ZeroVector
784 Записывает в Scale3D значение TVector<T>::ZeroVector
```

<a id="sym-1220706"></a>

## UE::Math::TTransform::MultiplyScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 791 · function

```
void UE::Math::TTransform::MultiplyScale3D(const TVector<T> & Scale3DMultiplier)
```

AST · строки 791–795

```
793 Обновляет Scale3D операцией *= с Scale3DMultiplier
794 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220707"></a>

## UE::Math::TTransform::SetTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 801 · function

```
void UE::Math::TTransform::SetTranslation(const TVector<T> & NewTranslation)
```

AST · строки 801–805

```
803 Записывает в Translation значение NewTranslation
804 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220708"></a>

## UE::Math::TTransform::CopyTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 808 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::CopyTranslation(const TTransform<T> & Other)
```

Выполняет присваивание Translation из Other.Translation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 808–811

```
810 Записывает в Translation значение Other.Translation
```

<a id="sym-1220709"></a>

## UE::Math::TTransform::ConcatenateRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 817 · function

```
void UE::Math::TTransform::ConcatenateRotation(const TQuat<T> & DeltaRotation)
```

AST · строки 817–821

```
819 Записывает в Rotation значение Rotation * DeltaRotation
820 Вызывает DiagnosticCheckNaN_Rotate()
```

<a id="sym-1220710"></a>

## UE::Math::TTransform::AddToTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 827 · function

```
void UE::Math::TTransform::AddToTranslation(const TVector<T> & DeltaTranslation)
```

AST · строки 827–831

```
829 Обновляет Translation операцией += с DeltaTranslation
830 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220711"></a>

## UE::Math::TTransform::AddTranslations

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 837 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TTransform::AddTranslations(const TTransform<T> & A,const TTransform<T> & B)
```

AST · строки 837–840

```
839 Возвращает A.Translation + B.Translation
```

<a id="sym-1220712"></a>

## UE::Math::TTransform::SubtractTranslations

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 846 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TTransform::SubtractTranslations(const TTransform<T> & A,const TTransform<T> & B)
```

AST · строки 846–849

```
848 Возвращает A.Translation - B.Translation
```

<a id="sym-1220713"></a>

## UE::Math::TTransform::SetRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 855 · function

```
void UE::Math::TTransform::SetRotation(const TQuat<T> & NewRotation)
```

AST · строки 855–859

```
857 Записывает в Rotation значение NewRotation
858 Вызывает DiagnosticCheckNaN_Rotate()
```

<a id="sym-1220714"></a>

## UE::Math::TTransform::CopyRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 862 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::CopyRotation(const TTransform<T> & Other)
```

Выполняет присваивание Rotation из Other.Rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 862–865

```
864 Записывает в Rotation значение Other.Rotation
```

<a id="sym-1220715"></a>

## UE::Math::TTransform::SetScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 871 · function

```
void UE::Math::TTransform::SetScale3D(const TVector<T> & NewScale3D)
```

AST · строки 871–875

```
873 Записывает в Scale3D значение NewScale3D
874 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220716"></a>

## UE::Math::TTransform::CopyScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 878 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::CopyScale3D(const TTransform<T> & Other)
```

Выполняет присваивание Scale3D из Other.Scale3D. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 878–881

```
880 Записывает в Scale3D значение Other.Scale3D
```

<a id="sym-1220717"></a>

## UE::Math::TTransform::SetTranslationAndScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 888 · function

```
void UE::Math::TTransform::SetTranslationAndScale3D(const TVector<T> & NewTranslation,const TVector<T> & NewScale3D)
```

AST · строки 888–895

```
890 Записывает в Translation значение NewTranslation
891 Записывает в Scale3D значение NewScale3D
893 Вызывает DiagnosticCheckNaN_Translate()
894 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220718"></a>

## UE::Math::TTransform::GetTranslationRegister

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 898 · function

```
TransformVectorRegister UE::Math::TTransform::GetTranslationRegister() const
```

Возвращает результат VectorLoadFloat3_W0 с аргументами &Translation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 898–901

```
900 Возвращает VectorLoadFloat3_W0(&Translation)
```

<a id="sym-1220719"></a>

## UE::Math::TTransform::GetRotationRegister

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 902 · function

```
TransformVectorRegister UE::Math::TTransform::GetRotationRegister() const
```

Возвращает результат VectorLoad с аргументами &Rotation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает VectorLoad(&Rotation)
```

<a id="sym-1220720"></a>

## UE::Math::TTransform::SetTranslationRegister

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 906 · function

```
void UE::Math::TTransform::SetTranslationRegister(TransformVectorRegister InTranslation)
```

Передаёт управление VectorStoreFloat3 с аргументами InTranslation, &Translation. Сам вызов записан как отдельная инструкция.

AST · строки 906–909

```
908 Вызывает VectorStoreFloat3(InTranslation, &Translation)
```

<a id="sym-1220721"></a>

## UE::Math::TTransform::SetRotationRegister

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 910 · function

```
void UE::Math::TTransform::SetRotationRegister(TransformVectorRegister InRotation)
```

Передаёт управление VectorStore с аргументами InRotation, &Rotation. Сам вызов записан как отдельная инструкция.

AST · строки 910–913

```
912 Вызывает VectorStore(InRotation, &Rotation)
```

<a id="sym-1220722"></a>

## UE::Math::TTransform::Accumulate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 932 · function

```
void UE::Math::TTransform::Accumulate(const TTransform<T> & SourceAtom)
```

AST · строки 932–941

```
934 Записывает в Rotation значение SourceAtom.Rotation * Rotation
935 Обновляет Translation операцией += с SourceAtom.Translation
936 Обновляет Scale3D операцией *= с SourceAtom.Scale3D
938 Вызывает DiagnosticCheckNaN_All()
940 Вызывает checkSlow(IsRotationNormalized())
```

<a id="sym-1220723"></a>

## UE::Math::TTransform::Accumulate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 955 · function

```
void UE::Math::TTransform::Accumulate(const TTransform<T> & Atom,FReal BlendWeight)
```

AST · строки 955–964

```
957 Объявляет — TTransform<T> SourceAtom(Atom * BlendWeight);
959 Записывает в Rotation значение SourceAtom.Rotation * Rotation
960 Обновляет Translation операцией += с SourceAtom.Translation
961 Обновляет Scale3D операцией *= с SourceAtom.Scale3D
963 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220724"></a>

## UE::Math::TTransform::AccumulateWithShortestRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 976 · function

```
void UE::Math::TTransform::AccumulateWithShortestRotation(const TTransform<T> & DeltaAtom,FReal BlendWeight)
```

AST · строки 976–1000

```
978 Объявляет — TTransform<T> Atom(DeltaAtom * BlendWeight);
981 Если ((Atom.Rotation | Rotation) < 0.f)
983   Обновляет Rotation.X операцией -= с Atom.Rotation.X
984   Обновляет Rotation.Y операцией -= с Atom.Rotation.Y
985   Обновляет Rotation.Z операцией -= с Atom.Rotation.Z
986   Обновляет Rotation.W операцией -= с Atom.Rotation.W
988 Иначе
990   Обновляет Rotation.X операцией += с Atom.Rotation.X
991   Обновляет Rotation.Y операцией += с Atom.Rotation.Y
992   Обновляет Rotation.Z операцией += с Atom.Rotation.Z
993   Обновляет Rotation.W операцией += с Atom.Rotation.W
996 Обновляет Translation операцией += с Atom.Translation
997 Обновляет Scale3D операцией += с Atom.Scale3D
999 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220725"></a>

## UE::Math::TTransform::AccumulateWithAdditiveScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1020 · function

```
void UE::Math::TTransform::AccumulateWithAdditiveScale(const TTransform<T> & Atom,T BlendWeight)
```

AST · строки 1020–1031

```
1022 Объявляет — const TVector<T> DefaultScale(TVector<T>::OneVector);
1024 Объявляет — TTransform<T> SourceAtom(Atom * BlendWeight);
1026 Записывает в Rotation значение SourceAtom.Rotation * Rotation
1027 Обновляет Translation операцией += с SourceAtom.Translation
1028 Обновляет Scale3D операцией *= с (DefaultScale + SourceAtom.Scale3D)
1030 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220726"></a>

## UE::Math::TTransform::LerpTranslationScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1042 · function

```
void UE::Math::TTransform::LerpTranslationScale3D(const TTransform<T> & SourceAtom1,const TTransform<T> & SourceAtom2,ScalarRegister Alpha)
```

AST · строки 1042–1049

```
1044 Записывает в Translation значение FMath::Lerp(SourceAtom1.Translation, SourceAtom2.Translation, Alpha)
1045 Записывает в Scale3D значение FMath::Lerp(SourceAtom1.Scale3D, SourceAtom2.Scale3D, Alpha)
1047 Вызывает DiagnosticCheckNaN_Translate()
1048 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220727"></a>

## UE::Math::TTransform::NormalizeRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1054 · function

```
void UE::Math::TTransform::NormalizeRotation()
```

AST · строки 1054–1058

```
1056 Вызывает Rotation.Normalize()
1057 Вызывает DiagnosticCheckNaN_Rotate()
```

<a id="sym-1220728"></a>

## UE::Math::TTransform::IsRotationNormalized

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1065 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::IsRotationNormalized() const
```

Возвращает результат Rotation.IsNormalized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1065–1068

```
1067 Возвращает Rotation.IsNormalized()
```

<a id="sym-1220729"></a>

## UE::Math::TTransform::BlendFromIdentityAndAccumulate

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1082 · function

```
void UE::Math::TTransform::BlendFromIdentityAndAccumulate(TTransform<T> & FinalAtom,const TTransform<T> & SourceAtom,float BlendWeight)
```

AST · строки 1082–1099

```
1084 Объявляет — const TTransform<T> AdditiveIdentity(TQuat<T>::Identity, TVector<T>::ZeroVector, TVector<T>::ZeroVector);
1085 Объявляет — const TVector<T> DefaultScale(TVector<T>::OneVector);
1086 Объявляет — TTransform<T> DeltaAtom = SourceAtom;
1089 Если (BlendWeight < (1.f - ZERO_ANIMWEIGHT_THRESH))
1091   Вызывает DeltaAtom.Blend(AdditiveIdentity, DeltaAtom, BlendWeight)
1094 Записывает в FinalAtom.Rotation значение DeltaAtom.Rotation * FinalAtom.Rotation
1095 Обновляет FinalAtom.Translation операцией += с DeltaAtom.Translation
1096 Обновляет FinalAtom.Scale3D операцией *= с (DefaultScale + DeltaAtom.Scale3D)
1098 Вызывает checkSlow(FinalAtom.IsRotationNormalized())
```

<a id="sym-1220730"></a>

## UE::Math::TTransform::GetRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1106 · function

```
TQuat<T> UE::Math::TTransform::GetRotation() const
```

AST · строки 1106–1110

```
1108 Вызывает DiagnosticCheckNaN_Rotate()
1109 Возвращает Rotation
```

<a id="sym-1220731"></a>

## UE::Math::TTransform::GetTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1117 · function

```
TVector<T> UE::Math::TTransform::GetTranslation() const
```

AST · строки 1117–1121

```
1119 Вызывает DiagnosticCheckNaN_Translate()
1120 Возвращает Translation
```

<a id="sym-1220732"></a>

## UE::Math::TTransform::GetScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1128 · function

```
TVector<T> UE::Math::TTransform::GetScale3D() const
```

AST · строки 1128–1132

```
1130 Вызывает DiagnosticCheckNaN_Scale3D()
1131 Возвращает Scale3D
```

<a id="sym-1220733"></a>

## UE::Math::TTransform::CopyRotationPart

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1139 · function

```
void UE::Math::TTransform::CopyRotationPart(const TTransform<T> & SrcBA)
```

AST · строки 1139–1146

```
1141 Записывает в Rotation значение SrcBA.Rotation
1142 Записывает в Scale3D значение SrcBA.Scale3D
1144 Вызывает DiagnosticCheckNaN_Rotate()
1145 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220734"></a>

## UE::Math::TTransform::CopyTranslationAndScale3D

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1153 · function

```
void UE::Math::TTransform::CopyTranslationAndScale3D(const TTransform<T> & SrcBA)
```

AST · строки 1153–1160

```
1155 Записывает в Translation значение SrcBA.Translation
1156 Записывает в Scale3D значение SrcBA.Scale3D
1158 Вызывает DiagnosticCheckNaN_Translate()
1159 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220735"></a>

## UE::Math::TTransform::SetFromMatrix

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1162 · function

```
void UE::Math::TTransform::SetFromMatrix(const TMatrix<T> & InMatrix)
```

AST · строки 1162–1183

```
1164 Объявляет — TMatrix<T> M = InMatrix;
1167 Записывает в Scale3D значение M.ExtractScaling(0)
1170 Если (InMatrix.Determinant() < 0.f)
1174   Обновляет Scale3D.X операцией *= с -1.f
1175   Вызывает M.SetAxis(0, -M.GetScaledAxis(EAxis::X))
1178 Записывает в Rotation значение TQuat<T>(M)
1179 Записывает в Translation значение InMatrix.GetOrigin()
1182 Вызывает Rotation.Normalize()
```

<a id="sym-1220736"></a>

## UE::Math::TTransform::MultiplyUsingMatrixWithScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1196 · prototype

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::MultiplyUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220744) · [вариант 2](symbols-1221.md#sym-1220906)

Комментарий исходника

```
Create a new transform: OutTransform = A * B using the matrix while keeping the scale that's given by A and B
Please note that this operation is a lot more expensive than normal Multiply

Order matters when composing transforms : A * B will yield a transform that logically first applies A then B to any subsequent transformation.

@param  OutTransform pointer to transform that will store the result of A * B.
@param  A Transform A.
@param  B Transform B.
```

<a id="sym-1220737"></a>

## UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1207 · prototype

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale(const TMatrix<T> & AMatrix,const TMatrix<T> & BMatrix,const TVector<T> & DesiredScale,TTransform<T> & OutTransform)
```

Комментарий исходника

```
Create a new transform from multiplications of given to matrices (AMatrix*BMatrix) using desired scale
This is used by MultiplyUsingMatrixWithScale and GetRelativeTransformUsingMatrixWithScale
This is only used to handle negative scale

@param	AMatrix first Matrix of operation
@param	BMatrix second Matrix of operation
@param	DesiredScale - there is no check on if the magnitude is correct here. It assumes that is correct.
@param	OutTransform the constructed transform
```

<a id="sym-1220738"></a>

## UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1216 · prototype

```
void UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * Base,const TTransform<T> * Relative)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1198.md#sym-1197292) · [вариант 2](symbols-1198.md#sym-1197302)

Комментарий исходника

```
Create a new transform: OutTransform = Base * Relative(-1) using the matrix while keeping the scale that's given by Base and Relative
Please note that this operation is a lot more expensive than normal GetRelativeTrnasform

@param  OutTransform pointer to transform that will store the result of Base * Relative(-1).
@param  BAse Transform Base.
@param  Relative Transform Relative.
```

<a id="sym-1220739"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1221 · function

```
UE::Math::TTransform::TTransform(const TTransform<FArg> & From)
```

AST · строки 1221–1224

```
1222 Инициализирует — : TTransform<T>((TQuat<T>)From.GetRotation(), (TVector<T>)From.GetTranslation(), (TVector<T>)From.GetScale3D())
1223 Пустое тело функции.
```

<a id="sym-1220740"></a>

## UE::Math::TTransform::AnyHasNegativeScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1232 · function

```
bool UE::Math::TTransform::AnyHasNegativeScale(const TVector<T> & InScale3D,const TVector<T> & InOtherScale3D)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1232–1236

```
1234 Возвращает (InScale3D.X < 0.f || InScale3D.Y < 0.f || InScale3D.Z < 0.f || InOtherScale3D.X < 0.f || InOtherScale3D.Y < 0.f || InOtherScale3D.Z < 0.f )
```

<a id="sym-1220741"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1240 · function

```
void UE::Math::TTransform::ScaleTranslation(const TVector<T> & InScale3D)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1240–1245

```
1242 Обновляет Translation операцией *= с InScale3D
1244 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220742"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1249 · function

```
void UE::Math::TTransform::ScaleTranslation(const FReal & Scale)
```

AST · строки 1249–1254

```
1251 Обновляет Translation операцией *= с Scale
1253 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220743"></a>

## UE::Math::TTransform::RemoveScaling

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1259 · function

```
void UE::Math::TTransform::RemoveScaling(T Tolerance)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1259–1266

```
1261 Записывает в Scale3D значение TVector<T>(1, 1, 1)
1262 Вызывает Rotation.Normalize()
1264 Вызывает DiagnosticCheckNaN_Rotate()
1265 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220744"></a>

## UE::Math::TTransform::MultiplyUsingMatrixWithScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1269 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::MultiplyUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1269–1274

```
1273 Вызывает ConstructTransformFromMatrixWithDesiredScale(A->ToMatrixWithScale(), B->ToMatrixWithScale(), A->Scale3D*B->Scale3D, *OutTransform)
```

<a id="sym-1220745"></a>

## UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1277 · function

```
void UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale(const TMatrix<T> & AMatrix,const TMatrix<T> & BMatrix,const TVector<T> & DesiredScale,TTransform<T> & OutTransform)
```

AST · строки 1277–1304

```
1281 Объявляет — TMatrix<T> M = AMatrix * BMatrix;
1282 Вызывает M.RemoveScaling()
1285 Объявляет — TVector<T> SignedScale = DesiredScale.GetSignVector();
1287 Вызывает M.SetAxis(0, SignedScale.X * M.GetScaledAxis(EAxis::X))
1288 Вызывает M.SetAxis(1, SignedScale.Y * M.GetScaledAxis(EAxis::Y))
1289 Вызывает M.SetAxis(2, SignedScale.Z * M.GetScaledAxis(EAxis::Z))
1293 Объявляет — TQuat<T> Rotation = TQuat<T>(M);
1294 Вызывает Rotation.Normalize()
1297 Записывает в OutTransform.Scale3D значение DesiredScale
1298 Записывает в OutTransform.Rotation значение Rotation
1303 Записывает в OutTransform.Translation значение M.GetOrigin()
```

<a id="sym-1220746"></a>

## UE::Math::TTransform::Multiply

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1308 · function

```
void UE::Math::TTransform::Multiply(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

AST · строки 1308–1345

```
1310 Вызывает A->DiagnosticCheckNaN_All()
1311 Вызывает B->DiagnosticCheckNaN_All()
1313 Вызывает checkSlow(A->IsRotationNormalized())
1314 Вызывает checkSlow(B->IsRotationNormalized())
1331 Если (AnyHasNegativeScale(A->Scale3D, B->Scale3D))
1334   Вызывает MultiplyUsingMatrixWithScale(OutTransform, A, B)
1336 Иначе
1338   Записывает в OutTransform->Rotation значение B->Rotation*A->Rotation
1339   Записывает в OutTransform->Scale3D значение A->Scale3D*B->Scale3D
1340   Записывает в OutTransform->Translation значение B->Rotation*(B->Scale3D*A->Translation) + B->Translation
```

<a id="sym-1220747"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1350 · function

```
TTransform<T> UE::Math::TTransform::GetScaled(T InScale) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1350–1358

```
1352 Объявляет — TTransform<T> A(*this);
1353 Обновляет A.Scale3D операцией *= с InScale
1355 Вызывает A.DiagnosticCheckNaN_Scale3D()
1357 Возвращает A
```

<a id="sym-1220748"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1365 · function

```
TTransform<T> UE::Math::TTransform::GetScaled(TVector<T> InScale) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1365–1373

```
1367 Объявляет — TTransform<T> A(*this);
1368 Обновляет A.Scale3D операцией *= с InScale
1370 Вызывает A.DiagnosticCheckNaN_Scale3D()
1372 Возвращает A
```

<a id="sym-1220749"></a>

## UE::Math::TTransform::TransformFVector4NoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1378 · function

```
TVector4<T> UE::Math::TTransform::TransformFVector4NoScale(const TVector4<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1378–1394

```
1380 Вызывает DiagnosticCheckNaN_All()
1383 Вызывает checkSlow(V.W == 0.f || V.W == 1.f)
1387 Объявляет — TVector4<T> Transform = TVector4<T>(Rotation.RotateVector(TVector<T>(V)), 0.f);
1388 Если (V.W == 1.f)
1390   Обновляет Transform операцией += с TVector4<T>(Translation, 1.f)
1393 Возвращает Transform
```

<a id="sym-1220750"></a>

## UE::Math::TTransform::TransformFVector4

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1399 · function

```
TVector4<T> UE::Math::TTransform::TransformFVector4(const TVector4<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1399–1416

```
1401 Вызывает DiagnosticCheckNaN_All()
1404 Вызывает checkSlow(V.W == 0.f || V.W == 1.f)
1409 Объявляет — TVector4<T> Transform = TVector4<T>(Rotation.RotateVector(Scale3D*TVector<T>(V)), 0.f);
1410 Если (V.W == 1.f)
1412   Обновляет Transform операцией += с TVector4<T>(Translation, 1.f)
1415 Возвращает Transform
```

<a id="sym-1220751"></a>

## UE::Math::TTransform::TransformPosition

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1420 · function

```
TVector<T> UE::Math::TTransform::TransformPosition(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1420–1424

```
1422 Вызывает DiagnosticCheckNaN_All()
1423 Возвращает Rotation.RotateVector(Scale3D*V) + Translation
```

<a id="sym-1220752"></a>

## UE::Math::TTransform::TransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1428 · function

```
TVector<T> UE::Math::TTransform::TransformPositionNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1428–1432

```
1430 Вызывает DiagnosticCheckNaN_All()
1431 Возвращает Rotation.RotateVector(V) + Translation
```

<a id="sym-1220753"></a>

## UE::Math::TTransform::TransformVector

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1436 · function

```
TVector<T> UE::Math::TTransform::TransformVector(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1436–1440

```
1438 Вызывает DiagnosticCheckNaN_All()
1439 Возвращает Rotation.RotateVector(Scale3D*V)
```

<a id="sym-1220754"></a>

## UE::Math::TTransform::TransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1444 · function

```
TVector<T> UE::Math::TTransform::TransformVectorNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1444–1448

```
1446 Вызывает DiagnosticCheckNaN_All()
1447 Возвращает Rotation.RotateVector(V)
```

<a id="sym-1220755"></a>

## UE::Math::TTransform::InverseTransformPosition

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1453 · function

```
TVector<T> UE::Math::TTransform::InverseTransformPosition(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1453–1457

```
1455 Вызывает DiagnosticCheckNaN_All()
1456 Возвращает (Rotation.UnrotateVector(V - Translation)) * GetSafeScaleReciprocal(Scale3D)
```

<a id="sym-1220756"></a>

## UE::Math::TTransform::InverseTransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1462 · function

```
TVector<T> UE::Math::TTransform::InverseTransformPositionNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1462–1466

```
1464 Вызывает DiagnosticCheckNaN_All()
1465 Возвращает (Rotation.UnrotateVector(V - Translation))
```

<a id="sym-1220757"></a>

## UE::Math::TTransform::InverseTransformVector

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1471 · function

```
TVector<T> UE::Math::TTransform::InverseTransformVector(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1471–1475

```
1473 Вызывает DiagnosticCheckNaN_All()
1474 Возвращает (Rotation.UnrotateVector(V)) * GetSafeScaleReciprocal(Scale3D)
```

<a id="sym-1220758"></a>

## UE::Math::TTransform::InverseTransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1480 · function

```
TVector<T> UE::Math::TTransform::InverseTransformVectorNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1480–1484

```
1482 Вызывает DiagnosticCheckNaN_All()
1483 Возвращает (Rotation.UnrotateVector(V))
```

<a id="sym-1220759"></a>

## UE::Math::TTransform::TransformRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1487 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::TransformRotation(const TQuat<T> & Q) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1487–1490

```
1489 Возвращает GetRotation() * Q
```

<a id="sym-1220760"></a>

## UE::Math::TTransform::InverseTransformRotation

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1493 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::InverseTransformRotation(const TQuat<T> & Q) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1493–1496

```
1495 Возвращает GetRotation().Inverse() * Q
```

<a id="sym-1220761"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1499 · function

```
TTransform<T> UE::Math::TTransform::operator *(const TTransform<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1499–1504

```
1501 Объявляет — TTransform<T> Output;
1502 Вызывает Multiply(&Output, this, &Other)
1503 Возвращает Output
```

<a id="sym-1220762"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1508 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::operator *=(const TTransform<T> & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

Передаёт управление Multiply с аргументами this, this, &Other. Сам вызов записан как отдельная инструкция.

AST · строки 1508–1511

```
1510 Вызывает Multiply(this, this, &Other)
```

<a id="sym-1220763"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1515 · function

```
TTransform<T> UE::Math::TTransform::operator *(const TQuat<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1515–1520

```
1517 Объявляет — TTransform<T> Output, OtherTransform(Other, TVector<T>::ZeroVector, TVector<T>::OneVector);
1518 Вызывает Multiply(&Output, this, &OtherTransform)
1519 Возвращает Output
```

<a id="sym-1220764"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1524 · function

```
void UE::Math::TTransform::operator *=(const TQuat<T> & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1524–1528

```
1526 Объявляет — TTransform<T> OtherTransform(Other, TVector<T>::ZeroVector, TVector<T>::OneVector);
1527 Вызывает Multiply(this, this, &OtherTransform)
```

<a id="sym-1220765"></a>

## UE::Math::TTransform::GetScaledAxis

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1533 · function

```
TVector<T> UE::Math::TTransform::GetScaledAxis(EAxis::Type InAxis) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1533–1545

```
1535 Если (InAxis == EAxis::X)
1537   Возвращает TransformVector(TVector<T>(1.f, 0.f, 0.f))
1539 Иначе
1539   Если (InAxis == EAxis::Y)
1541     Возвращает TransformVector(TVector<T>(0.f, 1.f, 0.f))
1544 Возвращает TransformVector(TVector<T>(0.f, 0.f, 1.f))
```

<a id="sym-1220766"></a>

## UE::Math::TTransform::GetUnitAxis

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1550 · function

```
TVector<T> UE::Math::TTransform::GetUnitAxis(EAxis::Type InAxis) const
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1550–1562

```
1552 Если (InAxis == EAxis::X)
1554   Возвращает TransformVectorNoScale(TVector<T>(1.f, 0.f, 0.f))
1556 Иначе
1556   Если (InAxis == EAxis::Y)
1558     Возвращает TransformVectorNoScale(TVector<T>(0.f, 1.f, 0.f))
1561 Возвращает TransformVectorNoScale(TVector<T>(0.f, 0.f, 1.f))
```

<a id="sym-1220767"></a>

## UE::Math::TTransform::Mirror

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1566 · function

```
void UE::Math::TTransform::Mirror(EAxis::Type MirrorAxis,EAxis::Type FlipAxis)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1566–1572

```
1569 Объявляет — TMatrix<T> M = ToMatrixWithScale();
1570 Вызывает M.Mirror(MirrorAxis, FlipAxis)
1571 Вызывает SetFromMatrix(M)
```

<a id="sym-1220768"></a>

## UE::Math::TTransform::GetMaximumAxisScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1578 · function

```
T UE::Math::TTransform::GetMaximumAxisScale() const
```

AST · строки 1578–1582

```
1580 Вызывает DiagnosticCheckNaN_Scale3D()
1581 Возвращает (float)Scale3D.GetAbsMax()
```

<a id="sym-1220769"></a>

## UE::Math::TTransform::GetMinimumAxisScale

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1587 · function

```
T UE::Math::TTransform::GetMinimumAxisScale() const
```

AST · строки 1587–1591

```
1589 Вызывает DiagnosticCheckNaN_Scale3D()
1590 Возвращает (float)Scale3D.GetAbsMin()
```

<a id="sym-1220770"></a>

## UE::Math::TTransform::GetSafeScaleReciprocal

Source/Runtime/Core/Public/Math/TransformNonVectorized.h, строка 1600 · function

```
TVector<T> UE::Math::TTransform::GetSafeScaleReciprocal(const TVector<T> & InScale,T Tolerance)
```

Внешние ветви препроцессора по исходному тексту

```
#if !ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1600–1631

```
1602 Объявляет — TVector<T> SafeReciprocalScale;
1603 Если (FMath::Abs(InScale.X) <= Tolerance)
1605   Записывает в SafeReciprocalScale.X значение 0.f
1607 Иначе
1609   Записывает в SafeReciprocalScale.X значение 1 / InScale.X
1612 Если (FMath::Abs(InScale.Y) <= Tolerance)
1614   Записывает в SafeReciprocalScale.Y значение 0.f
1616 Иначе
1618   Записывает в SafeReciprocalScale.Y значение 1 / InScale.Y
1621 Если (FMath::Abs(InScale.Z) <= Tolerance)
1623   Записывает в SafeReciprocalScale.Z значение 0.f
1625 Иначе
1627   Записывает в SafeReciprocalScale.Z значение 1 / InScale.Z
1630 Возвращает SafeReciprocalScale
```

<a id="sym-1220771"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Scale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 87 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_Scale3D() const
```

AST · строки 87–93

```
89 Если (VectorContainsNaNOrInfinite(Scale3D))
91   Вызывает logOrEnsureNanError(TEXT("TTransform<T> Vectorized Scale3D contains NaN"))
```

<a id="sym-1220772"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Translate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 95 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_Translate() const
```

AST · строки 95–101

```
97 Если (VectorContainsNaNOrInfinite(Translation))
99   Вызывает logOrEnsureNanError(TEXT("TTransform<T> Vectorized Translation contains NaN"))
```

<a id="sym-1220773"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Rotate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 103 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_Rotate() const
```

AST · строки 103–109

```
105 Если (VectorContainsNaNOrInfinite(Rotation))
107   Вызывает logOrEnsureNanError(TEXT("TTransform<T> Vectorized Rotation contains NaN"))
```

<a id="sym-1220774"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_All

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 111 · function

```
void UE::Math::TTransform::DiagnosticCheckNaN_All() const
```

AST · строки 111–116

```
113 Вызывает DiagnosticCheckNaN_Scale3D()
114 Вызывает DiagnosticCheckNaN_Rotate()
115 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220775"></a>

## UE::Math::TTransform::DiagnosticCheck_IsValid

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 118 · function

```
void UE::Math::TTransform::DiagnosticCheck_IsValid() const
```

AST · строки 118–126

```
120 Вызывает DiagnosticCheckNaN_All()
121 Если (!IsValid())
123   Вызывает logOrEnsureNanError(TEXT("TTransform Vectorized transform is not valid: %s"), *ToHumanReadableString())
```

<a id="sym-1220776"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Translate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 128 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_Translate() const
```

AST · строки 128–128

```
128 Пустое тело функции.
```

<a id="sym-1220777"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Rotate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 129 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_Rotate() const
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1220778"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_Scale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 130 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_Scale3D() const
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1220779"></a>

## UE::Math::TTransform::DiagnosticCheckNaN_All

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 131 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheckNaN_All() const
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1220780"></a>

## UE::Math::TTransform::DiagnosticCheck_IsValid

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 132 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::DiagnosticCheck_IsValid() const
```

AST · строки 132–132

```
132 Пустое тело функции.
```

<a id="sym-1220781"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 138 · function

```
UE::Math::TTransform::TTransform()
```

AST · строки 138–146

```
141 Записывает в Rotation значение GlobalVectorConstants::Float0001
143 Записывает в Translation значение GlobalVectorConstants::FloatZero
145 Записывает в Scale3D значение GlobalVectorConstants::Float1110
```

<a id="sym-1220782"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 153 · function

```
UE::Math::TTransform::TTransform(const TVector<T> & InTranslation)
```

AST · строки 153–163

```
156 Записывает в Rotation значение GlobalVectorConstants::Float0001
158 Записывает в Translation значение MakeVectorRegister(InTranslation.X, InTranslation.Y, InTranslation.Z, 0.0f )
160 Записывает в Scale3D значение GlobalVectorConstants::Float1110
162 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220783"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 170 · function

```
UE::Math::TTransform::TTransform(const TQuat<T> & InRotation)
```

AST · строки 170–180

```
173 Записывает в Rotation значение VectorLoadAligned( &InRotation )
175 Записывает в Translation значение GlobalVectorConstants::FloatZero
177 Записывает в Scale3D значение GlobalVectorConstants::Float1110
179 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220784"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 187 · function

```
UE::Math::TTransform::TTransform(const TRotator<T> & InRotation)
```

AST · строки 187–198

```
189 Объявляет — TQuat<T> InQuatRotation = TQuat<T>::MakeFromRotator(InRotation);
191 Записывает в Rotation значение VectorLoadAligned( &InQuatRotation )
193 Записывает в Translation значение GlobalVectorConstants::FloatZero
195 Записывает в Scale3D значение GlobalVectorConstants::Float1110
197 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220785"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 207 · function

```
UE::Math::TTransform::TTransform(const TQuat<T> & InRotation,const TVector<T> & InTranslation,const TVector<T> & InScale3D=TVector<T> (1.f,1.f,1.f))
```

AST · строки 207–217

```
210 Записывает в Rotation значение VectorLoadAligned( &InRotation )
212 Записывает в Translation значение MakeVectorRegister(InTranslation.X, InTranslation.Y, InTranslation.Z, 0.0f )
214 Записывает в Scale3D значение MakeVectorRegister(InScale3D.X, InScale3D.Y, InScale3D.Z, 0.0f )
216 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220786"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 226 · function

```
UE::Math::TTransform::TTransform(TransformVectorRegister InRotation,TransformVectorRegister InTranslation,TransformVectorRegister InScale3D)
```

AST · строки 226–232

```
227 Инициализирует — : Rotation(InRotation), Translation(InTranslation), Scale3D(InScale3D)
231 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220787"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 241 · function

```
UE::Math::TTransform::TTransform(const TRotator<T> & InRotation,const TVector<T> & InTranslation,const TVector<T> & InScale3D=TVector<T> (1.f,1.f,1.f))
```

AST · строки 241–252

```
243 Объявляет — TQuat<T> InQuatRotation = TQuat<T>::MakeFromRotator(InRotation);
245 Записывает в Rotation значение VectorLoadAligned( &InQuatRotation )
247 Записывает в Translation значение MakeVectorRegister(InTranslation.X, InTranslation.Y, InTranslation.Z, 0.0f )
249 Записывает в Scale3D значение MakeVectorRegister(InScale3D.X, InScale3D.Y, InScale3D.Z, 0.0f )
251 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220788"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 257 · function

```
UE::Math::TTransform::TTransform(ENoInit)
```

AST · строки 257–268

```
261 Ветка препроцессора — #if ENABLE_NAN_DIAGNOSTIC
262   Объявляет — FReal qnan = FMath::Log2(-5.3f);
263   Вызывает check(FMath::IsNaN(qnan))
264   Записывает в Translation значение MakeVectorRegister(qnan, qnan, qnan, qnan)
265   Записывает в Rotation значение MakeVectorRegister(qnan, qnan, qnan, qnan)
266   Записывает в Scale3D значение MakeVectorRegister(qnan, qnan, qnan, qnan)
```

<a id="sym-1220789"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 273 · function

```
UE::Math::TTransform::TTransform(const TMatrix<T> & InMatrix)
```

AST · строки 273–277

```
275 Вызывает SetFromMatrix(InMatrix)
276 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220790"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 280 · function

```
UE::Math::TTransform::TTransform(const TVector<T> & InX,const TVector<T> & InY,const TVector<T> & InZ,const TVector<T> & InTranslation)
```

AST · строки 280–284

```
282 Вызывает SetFromMatrix(TMatrix<T>(InX, InY, InZ, InTranslation))
283 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220791"></a>

## UE::Math::TTransform::DebugPrint

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 289 · prototype

```
void UE::Math::TTransform::DebugPrint() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197296)

Комментарий исходника

```
Does a debugf of the contents of this Transform.
```

<a id="sym-1220792"></a>

## UE::Math::TTransform::DebugEqualMatrix

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 292 · prototype

```
bool UE::Math::TTransform::DebugEqualMatrix(const TMatrix<T> & Matrix) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197304)

Комментарий исходника

```
Debug purpose only *
```

<a id="sym-1220793"></a>

## UE::Math::TTransform::ToHumanReadableString

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 295 · prototype

```
FString UE::Math::TTransform::ToHumanReadableString() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197297)

Комментарий исходника

```
Convert TTransform contents to a string
```

<a id="sym-1220794"></a>

## UE::Math::TTransform::ToString

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 297 · prototype

```
FString UE::Math::TTransform::ToString() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197298)

<a id="sym-1220795"></a>

## UE::Math::TTransform::InitFromString

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 300 · prototype

```
bool UE::Math::TTransform::InitFromString(const FString & InSourceString)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197299)

Комментарий исходника

```
Acceptable form: "%f,%f,%f|%f,%f,%f|%f,%f,%f"
```

<a id="sym-1220796"></a>

## UE::Math::TTransform::ToMatrixWithScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 303 · function

```
TMatrix<T> UE::Math::TTransform::ToMatrixWithScale() const
```

AST · строки 303–349

```
306 Объявляет — TMatrix<T> OutMatrix;
307 Объявляет — TransformVectorRegister DiagonalsXYZ;
308 Объявляет — TransformVectorRegister Adds;
309 Объявляет — TransformVectorRegister Subtracts;
311 Вызывает ToMatrixInternal( DiagonalsXYZ, Adds, Subtracts )
312 Объявляет — const TransformVectorRegister DiagonalsXYZ_W0 = VectorSet_W0(DiagonalsXYZ);
318 Объявляет — const TransformVectorRegister AddX_DC_DiagX_DC = VectorShuffle(Adds, DiagonalsXYZ_W0, 0, 0, 0, 0);
319 Объявляет — const TransformVectorRegister SubZ_DC_DiagW_DC = VectorShuffle(Subtracts, DiagonalsXYZ_W0, 2, 0, 3, 0);
320 Объявляет — const TransformVectorRegister Row0 = VectorShuffle(AddX_DC_DiagX_DC, SubZ_DC_DiagW_DC, 2, 0, 0, 2);
326 Объявляет — const TransformVectorRegister SubX_DC_DiagY_DC = VectorShuffle(Subtracts, DiagonalsXYZ_W0, 0, 0, 1, 0);
327 Объявляет — const TransformVectorRegister AddY_DC_DiagW_DC = VectorShuffle(Adds, DiagonalsXYZ_W0, 1, 0, 3, 0);
328 Объявляет — const TransformVectorRegister Row1 = VectorShuffle(SubX_DC_DiagY_DC, AddY_DC_DiagW_DC, 0, 2, 0, 2);
334 Объявляет — const TransformVectorRegister AddZ_DC_SubY_DC = VectorShuffle(Adds, Subtracts, 2, 0, 1, 0);
335 Объявляет — const TransformVectorRegister Row2 = VectorShuffle(AddZ_DC_SubY_DC, DiagonalsXYZ_W0, 0, 2, 2, 3);
337 Вызывает VectorStoreAligned(Row0, &(OutMatrix.M[0][0]))
338 Вызывает VectorStoreAligned(Row1, &(OutMatrix.M[1][0]))
339 Вызывает VectorStoreAligned(Row2, &(OutMatrix.M[2][0]))
345 Объявляет — const TransformVectorRegister Row3 = VectorSet_W1(Translation);
346 Вызывает VectorStoreAligned(Row3, &(OutMatrix.M[3][0]))
348 Возвращает OutMatrix
```

<a id="sym-1220797"></a>

## UE::Math::TTransform::ToInverseMatrixWithScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 354 · function

```
UE_FORCEINLINE_HINT TMatrix<T> UE::Math::TTransform::ToInverseMatrixWithScale() const
```

AST · строки 354–358

```
357 Возвращает ToMatrixWithScale().Inverse()
```

<a id="sym-1220798"></a>

## UE::Math::TTransform::Inverse

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 363 · function

```
TTransform UE::Math::TTransform::Inverse() const
```

AST · строки 363–374

```
366 Если (VectorAnyGreaterThan(VectorAbs(Scale3D), GlobalVectorConstants::SmallNumber))
368   Возвращает InverseFast()
370 Иначе
372   Возвращает TTransform<T>::Identity
```

<a id="sym-1220799"></a>

## UE::Math::TTransform::ToMatrixNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 379 · function

```
TMatrix<T> UE::Math::TTransform::ToMatrixNoScale() const
```

AST · строки 379–424

```
381 Объявляет — TMatrix<T> OutMatrix;
382 Объявляет — TransformVectorRegister DiagonalsXYZ;
383 Объявляет — TransformVectorRegister Adds;
384 Объявляет — TransformVectorRegister Subtracts;
386 Вызывает ToMatrixInternalNoScale( DiagonalsXYZ, Adds, Subtracts )
387 Объявляет — const TransformVectorRegister DiagonalsXYZ_W0 = VectorSet_W0(DiagonalsXYZ);
393 Объявляет — const TransformVectorRegister AddX_DC_DiagX_DC = VectorShuffle(Adds, DiagonalsXYZ_W0, 0, 0, 0, 0);
394 Объявляет — const TransformVectorRegister SubZ_DC_DiagW_DC = VectorShuffle(Subtracts, DiagonalsXYZ_W0, 2, 0, 3, 0);
395 Объявляет — const TransformVectorRegister Row0 = VectorShuffle(AddX_DC_DiagX_DC, SubZ_DC_DiagW_DC, 2, 0, 0, 2);
401 Объявляет — const TransformVectorRegister SubX_DC_DiagY_DC = VectorShuffle(Subtracts, DiagonalsXYZ_W0, 0, 0, 1, 0);
402 Объявляет — const TransformVectorRegister AddY_DC_DiagW_DC = VectorShuffle(Adds, DiagonalsXYZ_W0, 1, 0, 3, 0);
403 Объявляет — const TransformVectorRegister Row1 = VectorShuffle(SubX_DC_DiagY_DC, AddY_DC_DiagW_DC, 0, 2, 0, 2);
409 Объявляет — const TransformVectorRegister AddZ_DC_SubY_DC = VectorShuffle(Adds, Subtracts, 2, 0, 1, 0);
410 Объявляет — const TransformVectorRegister Row2 = VectorShuffle(AddZ_DC_SubY_DC, DiagonalsXYZ_W0, 0, 2, 2, 3);
412 Вызывает VectorStoreAligned(Row0, &(OutMatrix.M[0][0]))
413 Вызывает VectorStoreAligned(Row1, &(OutMatrix.M[1][0]))
414 Вызывает VectorStoreAligned(Row2, &(OutMatrix.M[2][0]))
420 Объявляет — const TransformVectorRegister Row3 = VectorSet_W1(Translation);
421 Вызывает VectorStoreAligned(Row3, &(OutMatrix.M[3][0]))
423 Возвращает OutMatrix
```

<a id="sym-1220800"></a>

## UE::Math::TTransform::Blend

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 427 · function

```
void UE::Math::TTransform::Blend(const TTransform<T> & Atom1,const TTransform<T> & Atom2,float Alpha)
```

AST · строки 427–460

```
429 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
431   Вызывает check( Atom1.IsRotationNormalized() )
432   Вызывает check( Atom2.IsRotationNormalized() )
435 Если ( FMath::Abs(Alpha) <= ZERO_ANIMWEIGHT_THRESH )
438   Записывает в (*this) значение Atom1
440 Иначе
440   Если ( FMath::Abs(Alpha - 1.0f) <= ZERO_ANIMWEIGHT_THRESH )
443     Записывает в (*this) значение Atom2
445   Иначе
448     Объявляет — TransformVectorRegister BlendWeight = VectorLoadFloat1(&Alpha);
450     Записывает в Translation значение FMath::Lerp<TransformVectorRegister>(Atom1.Translation, Atom2.Translation, BlendWeight)
451     Записывает в Scale3D значение FMath::Lerp<TransformVectorRegister>(Atom1.Scale3D, Atom2.Scale3D, BlendWeight)
453     Объявляет — TransformVectorRegister VRotation = VectorLerpQuat(Atom1.Rotation, Atom2.Rotation, BlendWeight);
456     Записывает в Rotation значение VectorNormalizeQuaternion(VRotation)
458     Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220801"></a>

## UE::Math::TTransform::BlendWith

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 463 · function

```
void UE::Math::TTransform::BlendWith(const TTransform<T> & OtherAtom,float Alpha)
```

AST · строки 463–494

```
465 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
467   Вызывает check( IsRotationNormalized() )
468   Вызывает check( OtherAtom.IsRotationNormalized() )
471 Если ( Alpha > ZERO_ANIMWEIGHT_THRESH )
473   Если ( Alpha >= 1.f - ZERO_ANIMWEIGHT_THRESH )
476     Записывает в (*this) значение OtherAtom
478   Иначе
481     Объявляет — TransformVectorRegister BlendWeight = VectorLoadFloat1(&Alpha);
482     Записывает в Translation значение FMath::Lerp<TransformVectorRegister>(Translation, OtherAtom.Translation, BlendWeight)
484     Записывает в Scale3D значение FMath::Lerp<TransformVectorRegister>(Scale3D, OtherAtom.Scale3D, BlendWeight)
486     Объявляет — TransformVectorRegister VRotation = VectorLerpQuat(Rotation, OtherAtom.Rotation, BlendWeight);
489     Записывает в Rotation значение VectorNormalizeQuaternion(VRotation)
491     Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220802"></a>

## UE::Math::TTransform::operator +

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 502 · function

```
UE_FORCEINLINE_HINT TTransform<T> UE::Math::TTransform::operator +(const TTransform<T> & Atom) const
```

AST · строки 502–505

```
504 Возвращает TTransform<T>( VectorAdd(Rotation, Atom.Rotation), VectorAdd(Translation, Atom.Translation ), VectorAdd( Scale3D, Atom.Scale3D ) )
```

<a id="sym-1220803"></a>

## UE::Math::TTransform::operator +=

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 507 · function

```
TTransform<T> & UE::Math::TTransform::operator +=(const TTransform<T> & Atom)
```

Границы Ctags · строки 507–514

```
509 Записывает в Translation значение VectorAdd(Translation, Atom.Translation)
510 Записывает в Rotation значение VectorAdd(Rotation, Atom.Rotation)
511 Записывает в Scale3D значение VectorAdd(Scale3D, Atom.Scale3D)
513 Возвращает *this
```

<a id="sym-1220804"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 516 · function

```
TTransform<T> UE::Math::TTransform::operator *(const ScalarRegister & MultScalar) const
```

AST · строки 516–520

```
518 Объявляет — const TransformVectorRegister Mult = MultScalar.Value;
519 Возвращает TTransform<T>( VectorMultiply(Rotation, Mult), VectorMultiply(Translation, Mult), VectorMultiply(Scale3D, Mult) )
```

<a id="sym-1220805"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 522 · function

```
TTransform<T> & UE::Math::TTransform::operator *=(const ScalarRegister & MultScalar)
```

Границы Ctags · строки 522–530

```
524 Объявляет — const TransformVectorRegister Mult = MultScalar.Value;
525 Записывает в Translation значение VectorMultiply(Translation, Mult)
526 Записывает в Rotation значение VectorMultiply(Rotation, Mult)
527 Записывает в Scale3D значение VectorMultiply(Scale3D, Mult)
529 Возвращает *this
```

<a id="sym-1220806"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 532 · prototype

```
TTransform<T> UE::Math::TTransform::operator *(const TTransform<T> & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220761) · [вариант 2](symbols-1221.md#sym-1220922)

<a id="sym-1220807"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 533 · prototype

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::operator *=(const TTransform<T> & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220762) · [вариант 2](symbols-1221.md#sym-1220923)

<a id="sym-1220808"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 534 · prototype

```
TTransform<T> UE::Math::TTransform::operator *(const TQuat<T> & Other) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220763) · [вариант 2](symbols-1221.md#sym-1220924)

<a id="sym-1220809"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 535 · prototype

```
void UE::Math::TTransform::operator *=(const TQuat<T> & Other)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220764) · [вариант 2](symbols-1221.md#sym-1220925)

<a id="sym-1220810"></a>

## UE::Math::TTransform::AnyHasNegativeScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 537 · prototype

```
bool UE::Math::TTransform::AnyHasNegativeScale(const TVector<T> & InScale3D,const TVector<T> & InOtherScale3D)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220740) · [вариант 2](symbols-1221.md#sym-1220902)

<a id="sym-1220811"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 538 · prototype

```
void UE::Math::TTransform::ScaleTranslation(const TVector<T> & InScale3D)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220741) · [вариант 2](symbols-1221.md#sym-1220903)

<a id="sym-1220812"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 539 · prototype

```
void UE::Math::TTransform::ScaleTranslation(const T & Scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1220813"></a>

## UE::Math::TTransform::RemoveScaling

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 540 · prototype

```
void UE::Math::TTransform::RemoveScaling(T Tolerance=UE_SMALL_NUMBER)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220743) · [вариант 2](symbols-1221.md#sym-1220905)

<a id="sym-1220814"></a>

## UE::Math::TTransform::GetMaximumAxisScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 541 · prototype

```
float UE::Math::TTransform::GetMaximumAxisScale() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220929)

<a id="sym-1220815"></a>

## UE::Math::TTransform::GetMinimumAxisScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 542 · prototype

```
float UE::Math::TTransform::GetMinimumAxisScale() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220930)

<a id="sym-1220816"></a>

## UE::Math::TTransform::GetRelativeTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 552 · prototype

```
TTransform<T> UE::Math::TTransform::GetRelativeTransform(const TTransform<T> & Other) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197303)

Комментарий исходника

```
*****************************************************************************************
The below 2 functions are the ones to get delta transform and return TTransform<T> format that can be concatenated
Inverse itself can't concatenate with VQS format(since VQS always transform from S->Q->T, where inverse happens from T(-1)->Q(-1)->S(-1))
So these 2 provides ways to fix this
GetRelativeTransform returns this*Other(-1) and parameter is Other(not Other(-1))
GetRelativeTransformReverse returns this(-1)*Other, and parameter is Other. 
*****************************************************************************************
```

<a id="sym-1220817"></a>

## UE::Math::TTransform::GetRelativeTransformReverse

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 553 · prototype

```
TTransform<T> UE::Math::TTransform::GetRelativeTransformReverse(const TTransform<T> & Other) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197300)

Комментарий исходника

```
*****************************************************************************************
The below 2 functions are the ones to get delta transform and return TTransform<T> format that can be concatenated
Inverse itself can't concatenate with VQS format(since VQS always transform from S->Q->T, where inverse happens from T(-1)->Q(-1)->S(-1))
So these 2 provides ways to fix this
GetRelativeTransform returns this*Other(-1) and parameter is Other(not Other(-1))
GetRelativeTransformReverse returns this(-1)*Other, and parameter is Other. 
*****************************************************************************************
```

<a id="sym-1220818"></a>

## UE::Math::TTransform::SetToRelativeTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 558 · prototype

```
void UE::Math::TTransform::SetToRelativeTransform(const TTransform<T> & ParentTransform)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197301)

Комментарий исходника

```
Set current transform and the relative to ParentTransform.
Equates to This = This->GetRelativeTransform(Parent), but saves the intermediate TTransform<T> storage and copy.
```

<a id="sym-1220819"></a>

## UE::Math::TTransform::TransformFVector4

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 560 · prototype

```
TVector4<T> UE::Math::TTransform::TransformFVector4(const TVector4<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220750) · [вариант 2](symbols-1221.md#sym-1220911)

<a id="sym-1220820"></a>

## UE::Math::TTransform::TransformFVector4NoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 561 · prototype

```
TVector4<T> UE::Math::TTransform::TransformFVector4NoScale(const TVector4<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220749) · [вариант 2](symbols-1221.md#sym-1220910)

<a id="sym-1220821"></a>

## UE::Math::TTransform::TransformPosition

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 562 · prototype

```
TVector<T> UE::Math::TTransform::TransformPosition(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220751) · [вариант 2](symbols-1221.md#sym-1220912)

<a id="sym-1220822"></a>

## UE::Math::TTransform::TransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 563 · prototype

```
TVector<T> UE::Math::TTransform::TransformPositionNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220752) · [вариант 2](symbols-1221.md#sym-1220913)

<a id="sym-1220823"></a>

## UE::Math::TTransform::InverseTransformPosition

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 567 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformPosition(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220755) · [вариант 2](symbols-1221.md#sym-1220916)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220824"></a>

## UE::Math::TTransform::InverseTransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 568 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformPositionNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220756) · [вариант 2](symbols-1221.md#sym-1220917)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220825"></a>

## UE::Math::TTransform::TransformVector

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 569 · prototype

```
TVector<T> UE::Math::TTransform::TransformVector(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220753) · [вариант 2](symbols-1221.md#sym-1220914)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220826"></a>

## UE::Math::TTransform::TransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 570 · prototype

```
TVector<T> UE::Math::TTransform::TransformVectorNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220754) · [вариант 2](symbols-1221.md#sym-1220915)

Комментарий исходника

```
Inverts the transform and then transforms V - correctly handles scaling in this transform.
```

<a id="sym-1220827"></a>

## UE::Math::TTransform::InverseTransformVector

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 576 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformVector(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220757) · [вариант 2](symbols-1221.md#sym-1220918)

Комментарий исходника

```
Transform a direction vector by the inverse of this matrix - will not take into account translation part.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT with adjoint of matrix inverse.
```

<a id="sym-1220828"></a>

## UE::Math::TTransform::InverseTransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 577 · prototype

```
TVector<T> UE::Math::TTransform::InverseTransformVectorNoScale(const TVector<T> & V) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220758) · [вариант 2](symbols-1221.md#sym-1220919)

Комментарий исходника

```
Transform a direction vector by the inverse of this matrix - will not take into account translation part.
If you want to transform a surface normal (or plane) and correctly account for non-uniform scaling you should use TransformByUsingAdjointT with adjoint of matrix inverse.
```

<a id="sym-1220829"></a>

## UE::Math::TTransform::TransformRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 583 · prototype

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::TransformRotation(const TQuat<T> & Q) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220759) · [вариант 2](symbols-1221.md#sym-1220920)

Комментарий исходника

```
Transform a rotation.
For example if this is a LocalToWorld transform, TransformRotation(Q) would transform Q from local to world space.
```

<a id="sym-1220830"></a>

## UE::Math::TTransform::InverseTransformRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 589 · prototype

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::InverseTransformRotation(const TQuat<T> & Q) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220760) · [вариант 2](symbols-1221.md#sym-1220921)

Комментарий исходника

```
Inverse transform a rotation.
For example if this is a LocalToWorld transform, InverseTransformRotation(Q) would transform Q from world to local space.
```

<a id="sym-1220831"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 591 · prototype

```
TTransform<T> UE::Math::TTransform::GetScaled(T Scale) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220747) · [вариант 2](symbols-1221.md#sym-1220908)

<a id="sym-1220832"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 592 · prototype

```
TTransform<T> UE::Math::TTransform::GetScaled(TVector<T> Scale) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220748) · [вариант 2](symbols-1221.md#sym-1220909)

<a id="sym-1220833"></a>

## UE::Math::TTransform::GetScaledAxis

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 593 · prototype

```
TVector<T> UE::Math::TTransform::GetScaledAxis(EAxis::Type InAxis) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220765) · [вариант 2](symbols-1221.md#sym-1220926)

<a id="sym-1220834"></a>

## UE::Math::TTransform::GetUnitAxis

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 594 · prototype

```
TVector<T> UE::Math::TTransform::GetUnitAxis(EAxis::Type InAxis) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220766) · [вариант 2](symbols-1221.md#sym-1220927)

<a id="sym-1220835"></a>

## UE::Math::TTransform::Mirror

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 595 · prototype

```
void UE::Math::TTransform::Mirror(EAxis::Type MirrorAxis,EAxis::Type FlipAxis)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220767) · [вариант 2](symbols-1221.md#sym-1220928)

<a id="sym-1220836"></a>

## UE::Math::TTransform::GetSafeScaleReciprocal

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 596 · prototype

```
TVector<T> UE::Math::TTransform::GetSafeScaleReciprocal(const TVector<T> & InScale,T Tolerance=UE_SMALL_NUMBER)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220770) · [вариант 2](symbols-1221.md#sym-1220931)

<a id="sym-1220837"></a>

## UE::Math::TTransform::GetLocation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 599 · function

```
UE_FORCEINLINE_HINT TVector<T> UE::Math::TTransform::GetLocation() const
```

Возвращает результат GetTranslation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–602

```
601 Возвращает GetTranslation()
```

<a id="sym-1220838"></a>

## UE::Math::TTransform::Rotator

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 604 · function

```
TRotator<T> UE::Math::TTransform::Rotator() const
```

AST · строки 604–609

```
606 Объявляет — TQuat<T> OutRotation;
607 Вызывает VectorStoreAligned(Rotation, &OutRotation)
608 Возвращает OutRotation.Rotator()
```

<a id="sym-1220839"></a>

## UE::Math::TTransform::GetDeterminant

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 612 · function

```
T UE::Math::TTransform::GetDeterminant() const
```

AST · строки 612–618

```
615 Объявляет — UE::Math::TVector4<T> OutScale3D;
616 Вызывает VectorStoreAligned(Scale3D, &OutScale3D)
617 Возвращает OutScale3D.X * OutScale3D.Y * OutScale3D.Z
```

<a id="sym-1220840"></a>

## UE::Math::TTransform::SetLocation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 621 · function

```
void UE::Math::TTransform::SetLocation(const TVector<T> & Origin)
```

AST · строки 621–625

```
623 Записывает в Translation значение VectorLoadFloat3_W0(&Origin)
624 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220841"></a>

## UE::Math::TTransform::ContainsNaN

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 631 · function

```
bool UE::Math::TTransform::ContainsNaN() const
```

AST · строки 631–647

```
633 Если (VectorContainsNaNOrInfinite(Rotation))
635   Возвращает true
637 Если (VectorContainsNaNOrInfinite(Translation))
639   Возвращает true
642 Если (VectorContainsNaNOrInfinite(Scale3D))
644   Возвращает true
646 Возвращает false
```

<a id="sym-1220842"></a>

## UE::Math::TTransform::IsValid

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 649 · function

```
bool UE::Math::TTransform::IsValid() const
```

AST · строки 649–662

```
651 Если ( ContainsNaN() )
653   Возвращает false
656 Если ( !IsRotationNormalized() )
658   Возвращает false
661 Возвращает true
```

<a id="sym-1220843"></a>

## UE::Math::operator <<

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 665 · function

```
FArchive & UE::Math::operator <<(FArchive & Ar,TTransform<T> & M)
```

Границы Ctags · строки 665–677

```
667 Операция — Ar << *reinterpret_cast<TQuat<T>*>(&(M.Rotation))
668 Операция — Ar << *reinterpret_cast<TVector<T>*>(&(M.Translation))
669 Операция — Ar << *reinterpret_cast<TVector<T>*>(&(M.Scale3D))
671 Если (Ar.IsLoading())
673   Записывает в M.Translation значение VectorSet_W0(M.Translation)
674   Записывает в M.Scale3D значение VectorSet_W0(M.Scale3D)
676 Возвращает Ar
```

<a id="sym-1220844"></a>

## UE::Math::TTransform::Serialize

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 679 · function

```
bool UE::Math::TTransform::Serialize(FArchive & Ar)
```

AST · строки 679–683

```
681 Операция — Ar << *this
682 Возвращает true
```

<a id="sym-1220845"></a>

## UE::Math::TTransform::SerializeFromMismatchedTag

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 685 · function

```
bool UE::Math::TTransform::SerializeFromMismatchedTag(FName StructTag,FArchive & Ar)
```

AST · строки 685–701

```
688 Если (StructTag == NAME_Transform)
690   Возвращает false
693 Если (std::is_same_v<T, float>)
695   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Transform, Transform3f, Transform3d)
697 Иначе
699   Возвращает UE_SERIALIZE_VARIANT_FROM_MISMATCHED_TAG(Ar, Transform, Transform3d, Transform3f)
```

<a id="sym-1220846"></a>

## UE::Math::TTransform::Private_AnyHasNegativeScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 717 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Private_AnyHasNegativeScale(TransformVectorRegister InScale3D,TransformVectorRegister InOtherScale3D)
```

AST · строки 717–720

```
719 Возвращает !!VectorAnyLesserThan(VectorMin(InScale3D, InOtherScale3D), (TransformVectorRegister)GlobalVectorConstants::FloatZero)
```

<a id="sym-1220847"></a>

## UE::Math::TTransform::Private_RotationEquals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 722 · function

```
bool UE::Math::TTransform::Private_RotationEquals(TransformVectorRegister InRotation,const FReal ToleranceScalar=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 722–731

```
724 Объявляет — const TransformVectorRegister MyRotation = Rotation;
725 Объявляет — const TransformVectorRegister Tolerance = VectorLoadFloat1(&ToleranceScalar);
727 Объявляет — const TransformVectorRegister RotationSub = VectorAbs(VectorSubtract(MyRotation, InRotation));
729 Объявляет — const TransformVectorRegister RotationAdd = VectorAbs(VectorAdd(MyRotation, InRotation));
730 Возвращает !VectorAnyGreaterThan(RotationSub, Tolerance) || !VectorAnyGreaterThan(RotationAdd, Tolerance)
```

<a id="sym-1220848"></a>

## UE::Math::TTransform::Private_TranslationEquals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 733 · function

```
bool UE::Math::TTransform::Private_TranslationEquals(TransformVectorRegister InTranslation,const FReal ToleranceScalar=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 733–739

```
735 Объявляет — const TransformVectorRegister Tolerance = VectorLoadFloat1(&ToleranceScalar);
737 Объявляет — const TransformVectorRegister TranslationDiff = VectorAbs(VectorSubtract(Translation, InTranslation));
738 Возвращает !VectorAnyGreaterThan(TranslationDiff, Tolerance)
```

<a id="sym-1220849"></a>

## UE::Math::TTransform::Private_Scale3DEquals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 741 · function

```
bool UE::Math::TTransform::Private_Scale3DEquals(TransformVectorRegister InScale3D,const FReal ToleranceScalar=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 741–747

```
743 Объявляет — const TransformVectorRegister Tolerance = VectorLoadFloat1(&ToleranceScalar);
745 Объявляет — const TransformVectorRegister ScaleDiff = VectorAbs(VectorSubtract(Scale3D, InScale3D));
746 Возвращает !VectorAnyGreaterThan(ScaleDiff, Tolerance)
```

<a id="sym-1220850"></a>

## UE::Math::TTransform::AreRotationsEqual

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 752 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::AreRotationsEqual(const TTransform<T> & A,const TTransform<T> & B,FReal Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Private_RotationEquals с аргументами B.Rotation, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает A.Private_RotationEquals(B.Rotation, Tolerance)
```

<a id="sym-1220851"></a>

## UE::Math::TTransform::AreTranslationsEqual

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 758 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::AreTranslationsEqual(const TTransform<T> & A,const TTransform<T> & B,FReal Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Private_TranslationEquals с аргументами B.Translation, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 758–761

```
760 Возвращает A.Private_TranslationEquals(B.Translation, Tolerance)
```

<a id="sym-1220852"></a>

## UE::Math::TTransform::AreScale3DsEqual

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 764 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::AreScale3DsEqual(const TTransform<T> & A,const TTransform<T> & B,FReal Tolerance=UE_KINDA_SMALL_NUMBER)
```

Возвращает результат A.Private_Scale3DEquals с аргументами B.Scale3D, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 764–767

```
766 Возвращает A.Private_Scale3DEquals(B.Scale3D, Tolerance)
```

<a id="sym-1220853"></a>

## UE::Math::TTransform::RotationEquals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 771 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::RotationEquals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат AreRotationsEqual с аргументами *this, Other, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 771–774

```
773 Возвращает AreRotationsEqual(*this, Other, Tolerance)
```

<a id="sym-1220854"></a>

## UE::Math::TTransform::TranslationEquals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 777 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::TranslationEquals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат AreTranslationsEqual с аргументами *this, Other, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 777–780

```
779 Возвращает AreTranslationsEqual(*this, Other, Tolerance)
```

<a id="sym-1220855"></a>

## UE::Math::TTransform::Scale3DEquals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 783 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Scale3DEquals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Возвращает результат AreScale3DsEqual с аргументами *this, Other, Tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает AreScale3DsEqual(*this, Other, Tolerance)
```

<a id="sym-1220856"></a>

## UE::Math::TTransform::Equals

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 789 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Equals(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 789–792

```
791 Возвращает Private_TranslationEquals(Other.Translation, Tolerance) && Private_RotationEquals(Other.Rotation, Tolerance) && Private_Scale3DEquals(Other.Scale3D, Tolerance)
```

<a id="sym-1220857"></a>

## UE::Math::TTransform::Identical

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 795 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::Identical(const TTransform<T> * Other,uint32 PortFlags) const
```

Возвращает результат Equals с аргументами *Other, 0.f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 795–798

```
797 Возвращает Equals(*Other, 0.f)
```

<a id="sym-1220858"></a>

## UE::Math::TTransform::EqualsNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 801 · function

```
UE_FORCEINLINE_HINT bool UE::Math::TTransform::EqualsNoScale(const TTransform<T> & Other,FReal Tolerance=UE_KINDA_SMALL_NUMBER) const
```

AST · строки 801–804

```
803 Возвращает Private_TranslationEquals(Other.Translation, Tolerance) && Private_RotationEquals(Other.Rotation, Tolerance)
```

<a id="sym-1220859"></a>

## UE::Math::TTransform::Multiply

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 807 · prototype

```
void UE::Math::TTransform::Multiply(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197305)

Комментарий исходника

```
Returns Multiplied Transform of 2 FTransforms *
```

<a id="sym-1220860"></a>

## UE::Math::TTransform::SetComponents

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 815 · function

```
void UE::Math::TTransform::SetComponents(const TQuat<T> & InRotation,const TVector<T> & InTranslation,const TVector<T> & InScale3D)
```

AST · строки 815–822

```
817 Записывает в Rotation значение VectorLoadAligned(&InRotation)
818 Записывает в Translation значение VectorLoadFloat3_W0(&InTranslation)
819 Записывает в Scale3D значение VectorLoadFloat3_W0(&InScale3D)
821 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220861"></a>

## UE::Math::TTransform::SetIdentity

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 830 · function

```
void UE::Math::TTransform::SetIdentity()
```

AST · строки 830–838

```
833 Записывает в Rotation значение GlobalVectorConstants::Float0001
835 Записывает в Translation значение GlobalVectorConstants::FloatZero
837 Записывает в Scale3D значение GlobalVectorConstants::Float1110
```

<a id="sym-1220862"></a>

## UE::Math::TTransform::SetIdentityZeroScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 846 · function

```
void UE::Math::TTransform::SetIdentityZeroScale()
```

AST · строки 846–854

```
849 Записывает в Rotation значение GlobalVectorConstants::Float0001
851 Записывает в Translation значение GlobalVectorConstants::FloatZero
853 Записывает в Scale3D значение GlobalVectorConstants::FloatZero
```

<a id="sym-1220863"></a>

## UE::Math::TTransform::MultiplyScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 860 · function

```
void UE::Math::TTransform::MultiplyScale3D(const TVector<T> & Scale3DMultiplier)
```

AST · строки 860–864

```
862 Записывает в Scale3D значение VectorMultiply(Scale3D, VectorLoadFloat3_W0(&Scale3DMultiplier))
863 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220864"></a>

## UE::Math::TTransform::SetTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 870 · function

```
void UE::Math::TTransform::SetTranslation(const TVector<T> & NewTranslation)
```

AST · строки 870–874

```
872 Записывает в Translation значение VectorLoadFloat3_W0(&NewTranslation)
873 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220865"></a>

## UE::Math::TTransform::CopyTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 877 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::CopyTranslation(const TTransform<T> & Other)
```

Выполняет присваивание Translation из Other.Translation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 877–880

```
879 Записывает в Translation значение Other.Translation
```

<a id="sym-1220866"></a>

## UE::Math::TTransform::ConcatenateRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 886 · function

```
void UE::Math::TTransform::ConcatenateRotation(const TQuat<T> & DeltaRotation)
```

AST · строки 886–890

```
888 Записывает в Rotation значение VectorQuaternionMultiply2(Rotation, VectorLoadAligned(&DeltaRotation))
889 Вызывает DiagnosticCheckNaN_Rotate()
```

<a id="sym-1220867"></a>

## UE::Math::TTransform::AddToTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 896 · function

```
void UE::Math::TTransform::AddToTranslation(const TVector<T> & DeltaTranslation)
```

AST · строки 896–900

```
898 Записывает в Translation значение VectorAdd(Translation, VectorLoadFloat3_W0(&DeltaTranslation))
899 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220868"></a>

## UE::Math::TTransform::AddTranslations

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 906 · function

```
TVector<T> UE::Math::TTransform::AddTranslations(const TTransform<T> & A,const TTransform<T> & B)
```

AST · строки 906–911

```
908 Объявляет — TVector<T> Result;
909 Вызывает VectorStoreFloat3(VectorAdd(A.Translation, B.Translation), &Result)
910 Возвращает Result
```

<a id="sym-1220869"></a>

## UE::Math::TTransform::SubtractTranslations

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 917 · function

```
TVector<T> UE::Math::TTransform::SubtractTranslations(const TTransform<T> & A,const TTransform<T> & B)
```

AST · строки 917–922

```
919 Объявляет — TVector<T> Result;
920 Вызывает VectorStoreFloat3(VectorSubtract(A.Translation, B.Translation), &Result)
921 Возвращает Result
```

<a id="sym-1220870"></a>

## UE::Math::TTransform::SetRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 928 · function

```
void UE::Math::TTransform::SetRotation(const TQuat<T> & NewRotation)
```

AST · строки 928–932

```
930 Записывает в Rotation значение VectorLoadAligned(&NewRotation)
931 Вызывает DiagnosticCheckNaN_Rotate()
```

<a id="sym-1220871"></a>

## UE::Math::TTransform::CopyRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 935 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::CopyRotation(const TTransform<T> & Other)
```

Выполняет присваивание Rotation из Other.Rotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 935–938

```
937 Записывает в Rotation значение Other.Rotation
```

<a id="sym-1220872"></a>

## UE::Math::TTransform::SetScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 944 · function

```
void UE::Math::TTransform::SetScale3D(const TVector<T> & NewScale3D)
```

AST · строки 944–948

```
946 Записывает в Scale3D значение VectorLoadFloat3_W0(&NewScale3D)
947 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220873"></a>

## UE::Math::TTransform::CopyScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 951 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::CopyScale3D(const TTransform<T> & Other)
```

Выполняет присваивание Scale3D из Other.Scale3D. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 951–954

```
953 Записывает в Scale3D значение Other.Scale3D
```

<a id="sym-1220874"></a>

## UE::Math::TTransform::SetTranslationAndScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 961 · function

```
void UE::Math::TTransform::SetTranslationAndScale3D(const TVector<T> & NewTranslation,const TVector<T> & NewScale3D)
```

AST · строки 961–968

```
963 Записывает в Translation значение VectorLoadFloat3_W0(&NewTranslation)
964 Записывает в Scale3D значение VectorLoadFloat3_W0(&NewScale3D)
966 Вызывает DiagnosticCheckNaN_Translate()
967 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220875"></a>

## UE::Math::TTransform::GetTranslationRegister

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 971 · function

```
TPersistentVectorRegisterType<T> UE::Math::TTransform::GetTranslationRegister() const
```

AST · строки 971–974

```
973 Возвращает Translation
```

<a id="sym-1220876"></a>

## UE::Math::TTransform::GetRotationRegister

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 975 · function

```
TPersistentVectorRegisterType<T> UE::Math::TTransform::GetRotationRegister() const
```

AST · строки 975–978

```
977 Возвращает Rotation
```

<a id="sym-1220877"></a>

## UE::Math::TTransform::SetTranslationRegister

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 979 · function

```
void UE::Math::TTransform::SetTranslationRegister(TransformVectorRegister InTranslation)
```

Выполняет присваивание Translation из InTranslation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 979–982

```
981 Записывает в Translation значение InTranslation
```

<a id="sym-1220878"></a>

## UE::Math::TTransform::SetRotationRegister

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 983 · function

```
void UE::Math::TTransform::SetRotationRegister(TransformVectorRegister InRotation)
```

Выполняет присваивание Rotation из InRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 983–986

```
985 Записывает в Rotation значение InRotation
```

<a id="sym-1220879"></a>

## UE::Math::TTransform::Accumulate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1005 · function

```
void UE::Math::TTransform::Accumulate(const TTransform<T> & SourceAtom)
```

AST · строки 1005–1018

```
1008 Записывает в Rotation значение VectorQuaternionMultiply2(SourceAtom.Rotation, Rotation)
1012 Записывает в Translation значение VectorAdd(Translation, SourceAtom.Translation)
1013 Записывает в Scale3D значение VectorMultiply(Scale3D, SourceAtom.Scale3D)
1015 Вызывает DiagnosticCheckNaN_All()
1017 Вызывает checkSlow(IsRotationNormalized())
```

<a id="sym-1220880"></a>

## UE::Math::TTransform::Accumulate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1033 · function

```
void UE::Math::TTransform::Accumulate(const TTransform<T> & Atom,const ScalarRegister & BlendWeightScalar)
```

AST · строки 1033–1049

```
1036 Объявляет — const TransformVectorRegister BlendWeight(BlendWeightScalar.Value);
1037 Объявляет — const TransformVectorRegister BlendedRotation = VectorMultiply(Atom.Rotation, BlendWeight);
1038 Объявляет — const TransformVectorRegister BlendedScale = VectorMultiply(Atom.Scale3D, BlendWeight);
1041 Записывает в Rotation значение VectorQuaternionMultiply2(BlendedRotation, Rotation)
1045 Записывает в Translation значение VectorMultiplyAdd(Atom.Translation, BlendWeight, Translation)
1046 Записывает в Scale3D значение VectorMultiply(Scale3D, BlendedScale)
1048 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220881"></a>

## UE::Math::TTransform::AccumulateWithShortestRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1060 · function

```
void UE::Math::TTransform::AccumulateWithShortestRotation(const TTransform<T> & DeltaAtom,const ScalarRegister & BlendWeightScalar)
```

AST · строки 1060–1071

```
1062 Объявляет — const TransformVectorRegister BlendWeight(BlendWeightScalar.Value);
1063 Объявляет — const TransformVectorRegister BlendedRotation = VectorMultiply(DeltaAtom.Rotation, BlendWeight);
1065 Записывает в Rotation значение VectorAccumulateQuaternionShortestPath(Rotation, BlendedRotation)
1067 Записывает в Translation значение VectorMultiplyAdd(DeltaAtom.Translation, BlendWeight, Translation)
1068 Записывает в Scale3D значение VectorMultiplyAdd(DeltaAtom.Scale3D, BlendWeight, Scale3D)
1070 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220882"></a>

## UE::Math::TTransform::AccumulateWithAdditiveScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1091 · function

```
void UE::Math::TTransform::AccumulateWithAdditiveScale(const TTransform<T> & Atom,const ScalarRegister & BlendWeightScalar)
```

AST · строки 1091–1109

```
1093 Объявляет — const TransformVectorRegister BlendWeight(BlendWeightScalar.Value);
1094 Объявляет — const TransformVectorRegister DefaultScale = GlobalVectorConstants::Float1110;
1097 Объявляет — const TransformVectorRegister BlendedRotation = VectorMultiply(Atom.Rotation, BlendWeight);
1100 Записывает в Rotation значение VectorQuaternionMultiply2(BlendedRotation, Rotation)
1104 Записывает в Translation значение VectorMultiplyAdd(Atom.Translation, BlendWeight, Translation)
1105 Записывает в Scale3D значение VectorMultiply(Scale3D, VectorMultiplyAdd(Atom.Scale3D, BlendWeight, DefaultScale))
1108 Вызывает DiagnosticCheckNaN_All()
```

<a id="sym-1220883"></a>

## UE::Math::TTransform::LerpTranslationScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1121 · function

```
void UE::Math::TTransform::LerpTranslationScale3D(const TTransform<T> & SourceAtom1,const TTransform<T> & SourceAtom2,const ScalarRegister & AlphaScalar)
```

AST · строки 1121–1129

```
1123 Объявляет — const TransformVectorRegister Alpha(AlphaScalar.Value);
1124 Записывает в Translation значение FMath::Lerp<TransformVectorRegister>(SourceAtom1.Translation, SourceAtom2.Translation, Alpha)
1125 Записывает в Scale3D значение FMath::Lerp<TransformVectorRegister>(SourceAtom1.Scale3D, SourceAtom2.Scale3D, Alpha)
1127 Вызывает DiagnosticCheckNaN_Translate()
1128 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220884"></a>

## UE::Math::TTransform::NormalizeRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1134 · function

```
void UE::Math::TTransform::NormalizeRotation()
```

AST · строки 1134–1138

```
1136 Записывает в Rotation значение VectorNormalizeQuaternion(Rotation)
1137 Вызывает DiagnosticCheckNaN_Rotate()
```

<a id="sym-1220885"></a>

## UE::Math::TTransform::IsRotationNormalized

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1145 · function

```
bool UE::Math::TTransform::IsRotationNormalized() const
```

AST · строки 1145–1149

```
1147 Объявляет — const TransformVectorRegister TestValue = VectorAbs(VectorSubtract(VectorOne(), VectorDot4(Rotation, Rotation)));
1148 Возвращает !VectorAnyGreaterThan(TestValue, GlobalVectorConstants::ThreshQuatNormalized)
```

<a id="sym-1220886"></a>

## UE::Math::TTransform::BlendFromIdentityAndAccumulate

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1163 · function

```
void UE::Math::TTransform::BlendFromIdentityAndAccumulate(TTransform<T> & FinalAtom,const TTransform<T> & SourceAtom,const ScalarRegister & BlendWeightScalar)
```

AST · строки 1163–1203

```
1165 Объявляет — const TransformVectorRegister BlendWeight(BlendWeightScalar.Value);
1166 Объявляет — const TransformVectorRegister Const0001 = GlobalVectorConstants::Float0001;
1167 Объявляет — const TransformVectorRegister ConstNegative0001 = VectorSubtract(VectorZero(), Const0001);
1168 Объявляет — const TransformVectorRegister VOneMinusAlpha = VectorSubtract(VectorOne(), BlendWeight);
1169 Объявляет — const TransformVectorRegister DefaultScale = GlobalVectorConstants::Float1110;
1177 Объявляет — const TransformVectorRegister RotationB = SourceAtom.Rotation;
1179 Объявляет — const TransformVectorRegister QuatRotationDirMask = VectorCompareGE(RotationB, VectorZero());
1180 Объявляет — const TransformVectorRegister BiasTimesA = VectorSelect(QuatRotationDirMask, Const0001, ConstNegative0001);
1181 Объявляет — const TransformVectorRegister RotateBTimesWeight = VectorMultiply(RotationB, BlendWeight);
1182 Объявляет — const TransformVectorRegister UnnormalizedRotation = VectorMultiplyAdd(BiasTimesA, VOneMinusAlpha, RotateBTimesWeight);
1185 Объявляет — const TransformVectorRegister BlendedRotation = VectorNormalizeSafe(UnnormalizedRotation, Const0001);
1188 Записывает в FinalAtom.Rotation значение VectorQuaternionMultiply2(BlendedRotation, FinalAtom.Rotation)
1193 Объявляет — const TransformVectorRegister Zero = VectorZero();
1194 Объявляет — const TransformVectorRegister BlendedTranslation = FMath::Lerp<TransformVectorRegister>(Zero, SourceAtom.Translation, BlendWeight);
1195 Объявляет — const TransformVectorRegister BlendedScale3D = FMath::Lerp<TransformVectorRegister>(Zero, SourceAtom.Scale3D, BlendWeight);
1200 Записывает в FinalAtom.Translation значение VectorAdd( FinalAtom.Translation, BlendedTranslation )
1201 Записывает в FinalAtom.Scale3D значение VectorMultiply( FinalAtom.Scale3D, VectorAdd(DefaultScale, BlendedScale3D))
1202 Вызывает checkSlow( FinalAtom.IsRotationNormalized() )
```

<a id="sym-1220887"></a>

## UE::Math::TTransform::GetRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1211 · function

```
TQuat<T> UE::Math::TTransform::GetRotation() const
```

AST · строки 1211–1217

```
1213 Вызывает DiagnosticCheckNaN_Rotate()
1214 Объявляет — TQuat<T> OutRotation;
1215 Вызывает VectorStoreAligned(Rotation, &OutRotation)
1216 Возвращает OutRotation
```

<a id="sym-1220888"></a>

## UE::Math::TTransform::GetTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1224 · function

```
TVector<T> UE::Math::TTransform::GetTranslation() const
```

AST · строки 1224–1230

```
1226 Вызывает DiagnosticCheckNaN_Translate()
1227 Объявляет — TVector<T> OutTranslation;
1228 Вызывает VectorStoreFloat3(Translation, &OutTranslation)
1229 Возвращает OutTranslation
```

<a id="sym-1220889"></a>

## UE::Math::TTransform::GetScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1237 · function

```
TVector<T> UE::Math::TTransform::GetScale3D() const
```

AST · строки 1237–1243

```
1239 Вызывает DiagnosticCheckNaN_Scale3D()
1240 Объявляет — TVector<T> OutScale3D;
1241 Вызывает VectorStoreFloat3(Scale3D, &OutScale3D)
1242 Возвращает OutScale3D
```

<a id="sym-1220890"></a>

## UE::Math::TTransform::CopyRotationPart

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1250 · function

```
void UE::Math::TTransform::CopyRotationPart(const TTransform<T> & SrcBA)
```

AST · строки 1250–1257

```
1252 Записывает в Rotation значение SrcBA.Rotation
1253 Записывает в Scale3D значение SrcBA.Scale3D
1255 Вызывает DiagnosticCheckNaN_Rotate()
1256 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220891"></a>

## UE::Math::TTransform::CopyTranslationAndScale3D

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1264 · function

```
void UE::Math::TTransform::CopyTranslationAndScale3D(const TTransform<T> & SrcBA)
```

AST · строки 1264–1271

```
1266 Записывает в Translation значение SrcBA.Translation
1267 Записывает в Scale3D значение SrcBA.Scale3D
1269 Вызывает DiagnosticCheckNaN_Translate()
1270 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220892"></a>

## UE::Math::TTransform::SetFromMatrix

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1273 · function

```
void UE::Math::TTransform::SetFromMatrix(const TMatrix<T> & InMatrix)
```

AST · строки 1273–1297

```
1275 Объявляет — TMatrix<T> M = InMatrix;
1278 Объявляет — TVector<T> InScale = M.ExtractScaling(0);
1279 Записывает в Scale3D значение VectorLoadFloat3_W0(&InScale)
1282 Если (InMatrix.Determinant() < 0.f)
1286   Записывает в Scale3D значение VectorMultiply(Scale3D, (TransformVectorRegister)GlobalVectorConstants::FloatMinus1_111 )
1287   Вызывает M.SetAxis(0, -M.GetScaledAxis( EAxis::X ))
1290 Объявляет — TQuat<T> InRotation = TQuat<T>(M);
1291 Записывает в Rotation значение VectorLoadAligned(&InRotation)
1292 Объявляет — TVector<T> InTranslation = InMatrix.GetOrigin();
1293 Записывает в Translation значение VectorLoadFloat3_W0(&InTranslation)
1296 Записывает в Rotation значение VectorNormalizeQuaternion(Rotation)
```

<a id="sym-1220893"></a>

## UE::Math::TTransform::ToMatrixInternal

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1300 · function

```
void UE::Math::TTransform::ToMatrixInternal(TransformVectorRegister & OutDiagonals,TransformVectorRegister & OutAdds,TransformVectorRegister & OutSubtracts) const
```

AST · строки 1300–1354

```
1302 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
1304   Вызывает check( IsRotationNormalized() )
1307 Объявляет — TransformVectorRegister One;
1308 Если (std::is_same_v<T, double>)
1310   Записывает в One значение VectorOneDouble()
1312 Иначе
1314   Записывает в One значение VectorOne()
1317 Объявляет — const TransformVectorRegister MyRotation = Rotation;
1318 Объявляет — const TransformVectorRegister RotationX2Y2Z2 = VectorAdd(MyRotation, MyRotation);
1319 Объявляет — const TransformVectorRegister RotationXX2YY2ZZ2 = VectorMultiply(RotationX2Y2Z2, MyRotation);
1325 Объявляет — const TransformVectorRegister yy2_xx2_xx2 = VectorSwizzle(RotationXX2YY2ZZ2, 1, 0, 0, 0);
1326 Объявляет — const TransformVectorRegister zz2_zz2_yy2 = VectorSwizzle(RotationXX2YY2ZZ2, 2, 2, 1, 0);
1327 Объявляет — const TransformVectorRegister DiagonalSum = VectorAdd(yy2_xx2_xx2, zz2_zz2_yy2);
1328 Объявляет — const TransformVectorRegister Diagonals = VectorSubtract(One, DiagonalSum);
1329 Записывает в OutDiagonals значение VectorMultiply(Diagonals, Scale3D)
1339 Объявляет — const TransformVectorRegister x_y_x = VectorSwizzle(MyRotation, 0, 1, 0, 0);
1340 Объявляет — const TransformVectorRegister y2_z2_z2 = VectorSwizzle(RotationX2Y2Z2, 1, 2, 2, 0);
1341 Объявляет — const TransformVectorRegister RotBase = VectorMultiply(x_y_x, y2_z2_z2);
1343 Объявляет — const TransformVectorRegister w_w_w = VectorReplicate(MyRotation, 3);
1344 Объявляет — const TransformVectorRegister z2_x2_y2 = VectorSwizzle(RotationX2Y2Z2, 2, 0, 1, 0);
1345 Объявляет — const TransformVectorRegister RotOffset = VectorMultiply(w_w_w, z2_x2_y2);
1349 Объявляет — const TransformVectorRegister Adds = VectorAdd(RotBase, RotOffset);
1350 Записывает в OutAdds значение VectorMultiply(Adds, Scale3D)
1351 Объявляет — const TransformVectorRegister Scale3DYZXW = VectorSwizzle( Scale3D, 1, 2, 0, 3);
1352 Объявляет — const TransformVectorRegister Subtracts = VectorSubtract(RotBase, RotOffset);
1353 Записывает в OutSubtracts значение VectorMultiply(Subtracts , Scale3DYZXW)
```

<a id="sym-1220894"></a>

## UE::Math::TTransform::ToMatrixInternalNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1356 · function

```
void UE::Math::TTransform::ToMatrixInternalNoScale(TransformVectorRegister & OutDiagonals,TransformVectorRegister & OutAdds,TransformVectorRegister & OutSubtracts) const
```

AST · строки 1356–1395

```
1358 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) && WITH_EDITORONLY_DATA
1360   Вызывает ensure( IsRotationNormalized() )
1362 Объявляет — const TransformVectorRegister MyRotation = Rotation;
1363 Объявляет — const TransformVectorRegister RotationX2Y2Z2 = VectorAdd(MyRotation, MyRotation);
1364 Объявляет — const TransformVectorRegister RotationXX2YY2ZZ2 = VectorMultiply(RotationX2Y2Z2, MyRotation);
1370 Объявляет — const TransformVectorRegister yy2_xx2_xx2 = VectorSwizzle(RotationXX2YY2ZZ2, 1, 0, 0, 0);
1371 Объявляет — const TransformVectorRegister zz2_zz2_yy2 = VectorSwizzle(RotationXX2YY2ZZ2, 2, 2, 1, 0);
1372 Объявляет — const TransformVectorRegister DiagonalSum = VectorAdd(yy2_xx2_xx2, zz2_zz2_yy2);
1373 Записывает в OutDiagonals значение VectorSubtract(VectorOne(), DiagonalSum)
1383 Объявляет — const TransformVectorRegister x_y_x = VectorSwizzle(MyRotation, 0, 1, 0, 0);
1384 Объявляет — const TransformVectorRegister y2_z2_z2 = VectorSwizzle(RotationX2Y2Z2, 1, 2, 2, 0);
1385 Объявляет — const TransformVectorRegister RotBase = VectorMultiply(x_y_x, y2_z2_z2);
1387 Объявляет — const TransformVectorRegister w_w_w = VectorReplicate(MyRotation, 3);
1388 Объявляет — const TransformVectorRegister z2_x2_y2 = VectorSwizzle(RotationX2Y2Z2, 2, 0, 1, 0);
1389 Объявляет — const TransformVectorRegister RotOffset = VectorMultiply(w_w_w, z2_x2_y2);
1393 Записывает в OutAdds значение VectorAdd(RotBase, RotOffset)
1394 Записывает в OutSubtracts значение VectorSubtract(RotBase, RotOffset)
```

<a id="sym-1220895"></a>

## UE::Math::TTransform::GetSafeScaleReciprocal

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1404 · function

```
TransformVectorRegister UE::Math::TTransform::GetSafeScaleReciprocal(TransformVectorRegister InScale,const ScalarRegister & Tolerance=ScalarRegister (GlobalVectorConstants::SmallNumber))
```

AST · строки 1404–1420

```
1409 Объявляет — const TransformVectorRegister ReciprocalScale = VectorReciprocalAccurate(InScale);
1412 Объявляет — const TransformVectorRegister ScaleZeroMask = VectorCompareGE(TransformVectorRegister(Tolerance.Value), VectorAbs(InScale));
1417 Объявляет — const TransformVectorRegister SafeReciprocalScale = VectorSelect(ScaleZeroMask, VectorZero(), ReciprocalScale);
1419 Возвращает SafeReciprocalScale
```

<a id="sym-1220896"></a>

## UE::Math::TTransform::InverseFast

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1423 · function

```
TTransform<T> UE::Math::TTransform::InverseFast() const
```

AST · строки 1423–1454

```
1439 Вызывает checkSlow(IsRotationNormalized())
1440 Вызывает checkSlow(VectorAnyGreaterThan(VectorAbs(Scale3D), GlobalVectorConstants::SmallNumber))
1443 Объявляет — const TransformVectorRegister InvScale = VectorSet_W0(GetSafeScaleReciprocal(VectorSet_W1(Scale3D), ScalarRegister(GlobalVectorConstants::SmallNumber)));
1446 Объявляет — const TransformVectorRegister InvRotation = VectorQuaternionInverse(Rotation);
1449 Объявляет — const TransformVectorRegister ScaledTranslation = VectorMultiply(InvScale, Translation);
1450 Объявляет — const TransformVectorRegister t2 = VectorQuaternionRotateVector(InvRotation, ScaledTranslation);
1451 Объявляет — const TransformVectorRegister InvTranslation = VectorSet_W0(VectorNegate(t2));
1453 Возвращает TTransform<T>(InvRotation, InvTranslation, InvScale)
```

<a id="sym-1220897"></a>

## UE::Math::TTransform::MultiplyUsingMatrixWithScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1466 · prototype

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::MultiplyUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1221.md#sym-1220744) · [вариант 2](symbols-1221.md#sym-1220906)

Комментарий исходника

```
Create a new transform: OutTransform = A * B using the matrix while keeping the scale that's given by A and B
Please note that this operation is a lot more expensive than normal Multiply

Order matters when composing transforms : A * B will yield a transform that logically first applies A then B to any subsequent transformation.

@param  OutTransform pointer to transform that will store the result of A * B.
@param  A Transform A.
@param  B Transform B.
```

<a id="sym-1220898"></a>

## UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1477 · prototype

```
void UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale(const TMatrix<T> & AMatrix,const TMatrix<T> & BMatrix,TransformVectorRegister DesiredScale,TTransform<T> & OutTransform)
```

Комментарий исходника

```
Create a new transform from multiplications of given to matrices (AMatrix*BMatrix) using desired scale
This is used by MultiplyUsingMatrixWithScale and GetRelativeTransformUsingMatrixWithScale
This is only used to handle negative scale

@param	AMatrix first Matrix of operation
@param	BMatrix second Matrix of operation
@param	DesiredScale - there is no check on if the magnitude is correct here. It assumes that is correct. 
@param	OutTransform the constructed transform
```

<a id="sym-1220899"></a>

## UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1486 · prototype

```
void UE::Math::TTransform::GetRelativeTransformUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * Base,const TTransform<T> * Relative)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197302)

Комментарий исходника

```
Create a new transform: OutTransform = Base * Relative(-1) using the matrix while keeping the scale that's given by Base and Relative
Please note that this operation is a lot more expensive than normal GetRelativeTrnasform

@param  OutTransform pointer to transform that will store the result of Base * Relative(-1).
@param  BAse Transform Base.
@param  Relative Transform Relative.
```

<a id="sym-1220900"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1493 · function

```
UE::Math::TTransform::TTransform(const TTransform<FArg> & From)
```

AST · строки 1493–1496

```
1494 Инициализирует — : TTransform(MakeVectorRegisterFloatFromDouble(From.Rotation), MakeVectorRegisterFloatFromDouble(From.Translation), MakeVectorRegisterFloatFromDouble(From.Scale3D))
1495 Пустое тело функции.
```

<a id="sym-1220901"></a>

## UE::Math::TTransform::TTransform

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1500 · function

```
UE::Math::TTransform::TTransform(const TTransform<FArg> & From)
```

AST · строки 1500–1503

```
1501 Инициализирует — : TTransform(MakeVectorRegisterDouble(From.Rotation), MakeVectorRegisterDouble(From.Translation), MakeVectorRegisterDouble(From.Scale3D))
1502 Пустое тело функции.
```

<a id="sym-1220902"></a>

## UE::Math::TTransform::AnyHasNegativeScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1513 · function

```
bool UE::Math::TTransform::AnyHasNegativeScale(const TVector<T> & InScale3D,const TVector<T> & InOtherScale3D)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1513–1519

```
1515 Объявляет — TransformVectorRegister VectorInScale3D = VectorLoadFloat3_W0(&InScale3D);
1516 Объявляет — TransformVectorRegister VectorInOtherScale3D = VectorLoadFloat3_W0(&InOtherScale3D);
1518 Возвращает Private_AnyHasNegativeScale(VectorInScale3D, VectorInOtherScale3D)
```

<a id="sym-1220903"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1523 · function

```
void UE::Math::TTransform::ScaleTranslation(const TVector<T> & InScale3D)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1523–1528

```
1525 Объявляет — TransformVectorRegister VectorInScale3D = VectorLoadFloat3_W0(&InScale3D);
1526 Записывает в Translation значение VectorMultiply( Translation, VectorInScale3D )
1527 Вызывает DiagnosticCheckNaN_Translate()
```

<a id="sym-1220904"></a>

## UE::Math::TTransform::ScaleTranslation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1532 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::ScaleTranslation(const T & InScale)
```

AST · строки 1532–1535

```
1534 Вызывает ScaleTranslation( TVector<T>(InScale) )
```

<a id="sym-1220905"></a>

## UE::Math::TTransform::RemoveScaling

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1539 · function

```
void UE::Math::TTransform::RemoveScaling(T Tolerance)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1539–1546

```
1541 Записывает в Scale3D значение GlobalVectorConstants::Float1110
1542 Вызывает NormalizeRotation()
1544 Вызывает DiagnosticCheckNaN_Rotate()
1545 Вызывает DiagnosticCheckNaN_Scale3D()
```

<a id="sym-1220906"></a>

## UE::Math::TTransform::MultiplyUsingMatrixWithScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1549 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::MultiplyUsingMatrixWithScale(TTransform<T> * OutTransform,const TTransform<T> * A,const TTransform<T> * B)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1549–1552

```
1551 Вызывает ConstructTransformFromMatrixWithDesiredScale(A->ToMatrixWithScale(), B->ToMatrixWithScale(), VectorMultiply(A->Scale3D, B->Scale3D), *OutTransform)
```

<a id="sym-1220907"></a>

## UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1555 · function

```
void UE::Math::TTransform::ConstructTransformFromMatrixWithDesiredScale(const UE::Math::TMatrix<T> & AMatrix,const UE::Math::TMatrix<T> & BMatrix,TransformVectorRegister DesiredScale,TTransform<T> & OutTransform)
```

AST · строки 1555–1584

```
1559 Объявляет — UE::Math::TMatrix<T> M = AMatrix * BMatrix;
1560 Вызывает M.RemoveScaling()
1563 Объявляет — TVector<T> SignedScale;
1564 Вызывает VectorStoreFloat3(VectorSign(DesiredScale), &SignedScale)
1566 Вызывает M.SetAxis(0, SignedScale.X * M.GetScaledAxis(EAxis::X))
1567 Вызывает M.SetAxis(1, SignedScale.Y * M.GetScaledAxis(EAxis::Y))
1568 Вызывает M.SetAxis(2, SignedScale.Z * M.GetScaledAxis(EAxis::Z))
1572 Объявляет — TQuat<T> Rotation = TQuat<T>(M);
1573 Вызывает Rotation.Normalize()
1576 Записывает в OutTransform.Scale3D значение DesiredScale
1577 Записывает в OutTransform.Rotation значение VectorLoadAligned(&Rotation)
1582 Объявляет — TVector<T> Translation = M.GetOrigin();
1583 Записывает в OutTransform.Translation значение VectorLoadFloat3_W0(&Translation)
```

<a id="sym-1220908"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1590 · function

```
TTransform<T> UE::Math::TTransform::GetScaled(T InScale) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1590–1600

```
1592 Объявляет — TTransform<T> A(*this);
1594 Объявляет — TransformVectorRegister VScale = VectorLoadFloat1(&InScale);
1595 Записывает в A.Scale3D значение VectorMultiply( A.Scale3D, VScale)
1597 Вызывает A.DiagnosticCheckNaN_Scale3D()
1599 Возвращает A
```

<a id="sym-1220909"></a>

## UE::Math::TTransform::GetScaled

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1606 · function

```
TTransform<T> UE::Math::TTransform::GetScaled(TVector<T> InScale) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1606–1616

```
1608 Объявляет — TTransform<T> A(*this);
1610 Объявляет — TransformVectorRegister VScale = VectorLoadFloat3_W0(&InScale);
1611 Записывает в A.Scale3D значение VectorMultiply( A.Scale3D, VScale)
1613 Вызывает A.DiagnosticCheckNaN_Scale3D()
1615 Возвращает A
```

<a id="sym-1220910"></a>

## UE::Math::TTransform::TransformFVector4NoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1619 · function

```
TVector4<T> UE::Math::TTransform::TransformFVector4NoScale(const TVector4<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1619–1643

```
1621 Вызывает DiagnosticCheckNaN_All()
1624 Вызывает checkSlow (V.W == 0.f || V.W == 1.f)
1626 Объявляет — const TransformVectorRegister InputVector = VectorLoadAligned(&V);
1632 Объявляет — const TransformVectorRegister InputVectorW0 = VectorSet_W0(InputVector);
1633 Объявляет — const TransformVectorRegister RotatedVec = VectorQuaternionRotateVector(Rotation, InputVectorW0);
1637 Объявляет — const TransformVectorRegister WWWW = VectorReplicate(InputVector, 3);
1638 Объявляет — const TransformVectorRegister TranslatedVec = VectorMultiplyAdd(VectorSet_W1(Translation), WWWW, RotatedVec);
1640 Объявляет — TVector4<T> NewVectOutput;
1641 Вызывает VectorStoreAligned(TranslatedVec, &NewVectOutput)
1642 Возвращает NewVectOutput
```

<a id="sym-1220911"></a>

## UE::Math::TTransform::TransformFVector4

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1646 · function

```
TVector4<T> UE::Math::TTransform::TransformFVector4(const TVector4<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1646–1671

```
1648 Вызывает DiagnosticCheckNaN_All()
1651 Вызывает checkSlow (V.W == 0.f || V.W == 1.f)
1653 Объявляет — const TransformVectorRegister InputVector = VectorLoadAligned(&V);
1659 Объявляет — const TransformVectorRegister InputVectorW0 = VectorSet_W0(InputVector);
1660 Объявляет — const TransformVectorRegister ScaledVec = VectorMultiply(Scale3D, InputVectorW0);
1661 Объявляет — const TransformVectorRegister RotatedVec = VectorQuaternionRotateVector(Rotation, ScaledVec);
1665 Объявляет — const TransformVectorRegister WWWW = VectorReplicate(InputVector, 3);
1666 Объявляет — const TransformVectorRegister TranslatedVec = VectorMultiplyAdd(VectorSet_W1(Translation), WWWW, RotatedVec);
1668 Объявляет — TVector4<T> NewVectOutput;
1669 Вызывает VectorStoreAligned(TranslatedVec, &NewVectOutput)
1670 Возвращает NewVectOutput
```

<a id="sym-1220912"></a>

## UE::Math::TTransform::TransformPosition

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1675 · function

```
TVector<T> UE::Math::TTransform::TransformPosition(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1675–1693

```
1677 Вызывает DiagnosticCheckNaN_All()
1679 Объявляет — const TransformVectorRegister InputVectorW0 = VectorLoadFloat3_W0(&V);
1685 Объявляет — const TransformVectorRegister ScaledVec = VectorMultiply(Scale3D, InputVectorW0);
1686 Объявляет — const TransformVectorRegister RotatedVec = VectorQuaternionRotateVector(Rotation, ScaledVec);
1688 Объявляет — const TransformVectorRegister TranslatedVec = VectorAdd(RotatedVec, Translation);
1690 Объявляет — TVector<T> Result;
1691 Вызывает VectorStoreFloat3(TranslatedVec, &Result)
1692 Возвращает Result
```

<a id="sym-1220913"></a>

## UE::Math::TTransform::TransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1696 · function

```
TVector<T> UE::Math::TTransform::TransformPositionNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1696–1713

```
1698 Вызывает DiagnosticCheckNaN_All()
1700 Объявляет — const TransformVectorRegister InputVectorW0 = VectorLoadFloat3_W0(&V);
1706 Объявляет — const TransformVectorRegister RotatedVec = VectorQuaternionRotateVector(Rotation, InputVectorW0);
1708 Объявляет — const TransformVectorRegister TranslatedVec = VectorAdd(RotatedVec, Translation);
1710 Объявляет — TVector<T> Result;
1711 Вызывает VectorStoreFloat3(TranslatedVec, &Result)
1712 Возвращает Result
```

<a id="sym-1220914"></a>

## UE::Math::TTransform::TransformVector

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1716 · function

```
TVector<T> UE::Math::TTransform::TransformVector(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1716–1729

```
1718 Вызывает DiagnosticCheckNaN_All()
1720 Объявляет — const TransformVectorRegister InputVectorW0 = VectorLoadFloat3_W0(&V);
1723 Объявляет — const TransformVectorRegister ScaledVec = VectorMultiply(Scale3D, InputVectorW0);
1724 Объявляет — const TransformVectorRegister RotatedVec = VectorQuaternionRotateVector(Rotation, ScaledVec);
1726 Объявляет — TVector<T> Result;
1727 Вызывает VectorStoreFloat3(RotatedVec, &Result)
1728 Возвращает Result
```

<a id="sym-1220915"></a>

## UE::Math::TTransform::TransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1732 · function

```
TVector<T> UE::Math::TTransform::TransformVectorNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1732–1744

```
1734 Вызывает DiagnosticCheckNaN_All()
1736 Объявляет — const TransformVectorRegister InputVectorW0 = VectorLoadFloat3_W0(&V);
1739 Объявляет — const TransformVectorRegister RotatedVec = VectorQuaternionRotateVector(Rotation, InputVectorW0);
1741 Объявляет — TVector<T> Result;
1742 Вызывает VectorStoreFloat3(RotatedVec, &Result)
1743 Возвращает Result
```

<a id="sym-1220916"></a>

## UE::Math::TTransform::InverseTransformPosition

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1748 · function

```
TVector<T> UE::Math::TTransform::InverseTransformPosition(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1748–1769

```
1750 Вызывает DiagnosticCheckNaN_All()
1752 Объявляет — const TransformVectorRegister InputVector = VectorLoadFloat3_W0(&V);
1755 Объявляет — const TransformVectorRegister TranslatedVec = VectorSet_W0(VectorSubtract(InputVector, Translation));
1758 Объявляет — const TransformVectorRegister VR = VectorQuaternionInverseRotateVector(Rotation, TranslatedVec);
1761 Объявляет — const TransformVectorRegister SafeReciprocal = GetSafeScaleReciprocal(VectorSet_W1(Scale3D));
1764 Объявляет — const TransformVectorRegister VResult = VectorMultiply(VR, SafeReciprocal);
1766 Объявляет — TVector<T> Result;
1767 Вызывает VectorStoreFloat3(VResult, &Result)
1768 Возвращает Result
```

<a id="sym-1220917"></a>

## UE::Math::TTransform::InverseTransformPositionNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1773 · function

```
TVector<T> UE::Math::TTransform::InverseTransformPositionNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1773–1788

```
1775 Вызывает DiagnosticCheckNaN_All()
1777 Объявляет — const TransformVectorRegister InputVector = VectorLoadFloat3_W0(&V);
1780 Объявляет — const TransformVectorRegister TranslatedVec = VectorSet_W0(VectorSubtract(InputVector, Translation));
1783 Объявляет — const TransformVectorRegister VResult = VectorQuaternionInverseRotateVector(Rotation, TranslatedVec);
1785 Объявляет — TVector<T> Result;
1786 Вызывает VectorStoreFloat3(VResult, &Result)
1787 Возвращает Result
```

<a id="sym-1220918"></a>

## UE::Math::TTransform::InverseTransformVector

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1793 · function

```
TVector<T> UE::Math::TTransform::InverseTransformVector(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1793–1811

```
1795 Вызывает DiagnosticCheckNaN_All()
1797 Объявляет — const TransformVectorRegister InputVector = VectorLoadFloat3_W0(&V);
1800 Объявляет — const TransformVectorRegister VR = VectorQuaternionInverseRotateVector(Rotation, InputVector);
1803 Объявляет — const TransformVectorRegister SafeReciprocal = GetSafeScaleReciprocal(VectorSet_W1(Scale3D));
1806 Объявляет — const TransformVectorRegister VResult = VectorMultiply(VR, SafeReciprocal);
1808 Объявляет — TVector<T> Result;
1809 Вызывает VectorStoreFloat3(VResult, &Result)
1810 Возвращает Result
```

<a id="sym-1220919"></a>

## UE::Math::TTransform::InverseTransformVectorNoScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1815 · function

```
TVector<T> UE::Math::TTransform::InverseTransformVectorNoScale(const TVector<T> & V) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1815–1827

```
1817 Вызывает DiagnosticCheckNaN_All()
1819 Объявляет — TransformVectorRegister InputVector = VectorLoadFloat3_W0(&V);
1822 Объявляет — TransformVectorRegister VResult = VectorQuaternionInverseRotateVector(Rotation, InputVector);
1824 Объявляет — TVector<T> Result;
1825 Вызывает VectorStoreFloat3(VResult, &Result)
1826 Возвращает Result
```

<a id="sym-1220920"></a>

## UE::Math::TTransform::TransformRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1830 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::TransformRotation(const TQuat<T> & Q) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1830–1833

```
1832 Возвращает GetRotation() * Q
```

<a id="sym-1220921"></a>

## UE::Math::TTransform::InverseTransformRotation

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1836 · function

```
UE_FORCEINLINE_HINT TQuat<T> UE::Math::TTransform::InverseTransformRotation(const TQuat<T> & Q) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1836–1839

```
1838 Возвращает GetRotation().Inverse() * Q
```

<a id="sym-1220922"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1842 · function

```
TTransform<T> UE::Math::TTransform::operator *(const TTransform<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1842–1847

```
1844 Объявляет — TTransform<T> Output;
1845 Вызывает Multiply(&Output, this, &Other)
1846 Возвращает Output
```

<a id="sym-1220923"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1850 · function

```
UE_FORCEINLINE_HINT void UE::Math::TTransform::operator *=(const TTransform<T> & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

Передаёт управление Multiply с аргументами this, this, &Other. Сам вызов записан как отдельная инструкция.

AST · строки 1850–1853

```
1852 Вызывает Multiply(this, this, &Other)
```

<a id="sym-1220924"></a>

## UE::Math::TTransform::operator *

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1856 · function

```
TTransform<T> UE::Math::TTransform::operator *(const TQuat<T> & Other) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1856–1861

```
1858 Объявляет — TTransform<T> Output, OtherTransform(Other, TVector<T>::ZeroVector, TVector<T>::OneVector);
1859 Вызывает Multiply(&Output, this, &OtherTransform)
1860 Возвращает Output
```

<a id="sym-1220925"></a>

## UE::Math::TTransform::operator *=

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1864 · function

```
void UE::Math::TTransform::operator *=(const TQuat<T> & Other)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1864–1868

```
1866 Объявляет — TTransform<T> OtherTransform(Other, TVector<T>::ZeroVector, TVector<T>::OneVector);
1867 Вызывает Multiply(this, this, &OtherTransform)
```

<a id="sym-1220926"></a>

## UE::Math::TTransform::GetScaledAxis

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1872 · function

```
TVector<T> UE::Math::TTransform::GetScaledAxis(EAxis::Type InAxis) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1872–1884

```
1874 Если ( InAxis == EAxis::X )
1876   Возвращает TransformVector(TVector<T>(1.f, 0.f, 0.f))
1878 Иначе
1878   Если ( InAxis == EAxis::Y )
1880     Возвращает TransformVector(TVector<T>(0.f, 1.f, 0.f))
1883 Возвращает TransformVector(TVector<T>(0.f, 0.f, 1.f))
```

<a id="sym-1220927"></a>

## UE::Math::TTransform::GetUnitAxis

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1888 · function

```
TVector<T> UE::Math::TTransform::GetUnitAxis(EAxis::Type InAxis) const
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1888–1900

```
1890 Если ( InAxis == EAxis::X )
1892   Возвращает TransformVectorNoScale(TVector<T>(1.f, 0.f, 0.f))
1894 Иначе
1894   Если ( InAxis == EAxis::Y )
1896     Возвращает TransformVectorNoScale(TVector<T>(0.f, 1.f, 0.f))
1899 Возвращает TransformVectorNoScale(TVector<T>(0.f, 0.f, 1.f))
```

<a id="sym-1220928"></a>

## UE::Math::TTransform::Mirror

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1903 · function

```
void UE::Math::TTransform::Mirror(EAxis::Type MirrorAxis,EAxis::Type FlipAxis)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1903–1909

```
1906 Объявляет — UE::Math::TMatrix<T> M = ToMatrixWithScale();
1907 Вызывает M.Mirror(MirrorAxis, FlipAxis)
1908 Вызывает SetFromMatrix(M)
```

<a id="sym-1220929"></a>

## UE::Math::TTransform::GetMaximumAxisScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1914 · function

```
float UE::Math::TTransform::GetMaximumAxisScale() const
```

AST · строки 1914–1933

```
1916 Вызывает DiagnosticCheckNaN_Scale3D()
1918 Объявляет — float Scale3DAbsMax;
1920 Объявляет — const TransformVectorRegister Scale3DAbsXYZ0 = VectorAbs(Scale3D);
1922 Объявляет — const TransformVectorRegister Scale3DAbsYZX0 = VectorSwizzle(Scale3DAbsXYZ0, 1,2,0,3);
1924 Объявляет — const TransformVectorRegister Scale3DAbsZXY0 = VectorSwizzle(Scale3DAbsXYZ0, 2,0,1,3);
1926 Объявляет — const TransformVectorRegister t0 = VectorMax(Scale3DAbsXYZ0, Scale3DAbsYZX0);
1928 Объявляет — const TransformVectorRegister t2 = VectorMax(t0, Scale3DAbsZXY0);
1930 Вызывает VectorStoreFloat1(t2, &Scale3DAbsMax)
1932 Возвращает Scale3DAbsMax
```

<a id="sym-1220930"></a>

## UE::Math::TTransform::GetMinimumAxisScale

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1937 · function

```
float UE::Math::TTransform::GetMinimumAxisScale() const
```

AST · строки 1937–1956

```
1939 Вызывает DiagnosticCheckNaN_Scale3D()
1941 Объявляет — float Scale3DAbsMin;
1943 Объявляет — const TransformVectorRegister Scale3DAbsXYZ0 = VectorAbs(Scale3D);
1945 Объявляет — const TransformVectorRegister Scale3DAbsYZX0 = VectorSwizzle(Scale3DAbsXYZ0, 1,2,0,3);
1947 Объявляет — const TransformVectorRegister Scale3DAbsZXY0 = VectorSwizzle(Scale3DAbsXYZ0, 2,0,1,3);
1949 Объявляет — const TransformVectorRegister t0 = VectorMin(Scale3DAbsXYZ0, Scale3DAbsYZX0);
1951 Объявляет — const TransformVectorRegister t2 = VectorMin(t0, Scale3DAbsZXY0);
1953 Вызывает VectorStoreFloat1(t2, &Scale3DAbsMin)
1955 Возвращает Scale3DAbsMin
```

<a id="sym-1220931"></a>

## UE::Math::TTransform::GetSafeScaleReciprocal

Source/Runtime/Core/Public/Math/TransformVectorized.h, строка 1966 · function

```
TVector<T> UE::Math::TTransform::GetSafeScaleReciprocal(const TVector<T> & InScale,T Tolerance)
```

Внешние ветви препроцессора по исходному тексту

```
#if ENABLE_VECTORIZED_TRANSFORM
```

AST · строки 1966–1997

```
1968 Объявляет — TVector<T> SafeReciprocalScale;
1969 Если (FMath::Abs(InScale.X) <= Tolerance)
1971   Записывает в SafeReciprocalScale.X значение 0.f
1973 Иначе
1975   Записывает в SafeReciprocalScale.X значение 1.f/InScale.X
1978 Если (FMath::Abs(InScale.Y) <= Tolerance)
1980   Записывает в SafeReciprocalScale.Y значение 0.f
1982 Иначе
1984   Записывает в SafeReciprocalScale.Y значение 1.f/InScale.Y
1987 Если (FMath::Abs(InScale.Z) <= Tolerance)
1989   Записывает в SafeReciprocalScale.Z значение 0.f
1991 Иначе
1993   Записывает в SafeReciprocalScale.Z значение 1.f/InScale.Z
1996 Возвращает SafeReciprocalScale
```

<a id="sym-1220932"></a>

## UE::Math::TTranslationMatrix::TTranslationMatrix

Source/Runtime/Core/Public/Math/TranslationMatrix.h, строка 20 · prototype

```
UE::Math::TTranslationMatrix::TTranslationMatrix(const TVector<T> & Delta)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220935)

Комментарий исходника

```
Constructor translation matrix based on given vector
```

<a id="sym-1220933"></a>

## UE::Math::TTranslationMatrix::TTranslationMatrix

Source/Runtime/Core/Public/Math/TranslationMatrix.h, строка 24 · function

```
UE::Math::TTranslationMatrix::TTranslationMatrix(const TTranslationMatrix<FArg> & From)
```

AST · строки 24–27

```
25 Инициализирует — : TMatrix<T>(From)
26 Пустое тело функции.
```

<a id="sym-1220934"></a>

## UE::Math::TTranslationMatrix::Make

Source/Runtime/Core/Public/Math/TranslationMatrix.h, строка 30 · function

```
TMatrix<T> UE::Math::TTranslationMatrix::Make(TVector<T> const & Delta)
```

AST · строки 30–33

```
32 Возвращает TTranslationMatrix<T>(Delta)
```

<a id="sym-1220935"></a>

## UE::Math::TTranslationMatrix::TTranslationMatrix

Source/Runtime/Core/Public/Math/TranslationMatrix.h, строка 37 · function

```
UE::Math::TTranslationMatrix::TTranslationMatrix(const TVector<T> & Delta)
```

AST · строки 37–44

```
38 Инициализирует — : TMatrix<T>( TPlane<T>(1.0f, 0.0f, 0.0f, 0.0f), TPlane<T>(0.0f, 1.0f, 0.0f, 0.0f), TPlane<T>(0.0f, 0.0f, 1.0f, 0.0f), TPlane<T>(Delta.X, Delta.Y,Delta.Z,1.0f) )
44 Пустое тело функции.
```

<a id="sym-1220936"></a>

## FTwoVectors::FTwoVectors

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 27 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors::FTwoVectors()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1220937"></a>

## FTwoVectors::FTwoVectors

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 35 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors::FTwoVectors(FVector In1,FVector In2)
```

Комментарий исходника

```
Creates and initializes a new instance with the specified vectors.

@param In1 The first Vector.
@param In2 The second Vector.
```

<a id="sym-1220938"></a>

## FTwoVectors::FTwoVectors

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 42 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors::FTwoVectors(EForceInit)
```

Комментарий исходника

```
Constructor.

@param EForceInit Force Init Enum
```

<a id="sym-1220939"></a>

## FTwoVectors::operator +

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 52 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator +(const FTwoVectors & V) const
```

Комментарий исходника

```
Gets result of addition of two pairs of vectors.

@param V The pair to add.
@return Result of addition.
```

<a id="sym-1220940"></a>

## FTwoVectors::operator -

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 60 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator -(const FTwoVectors & V) const
```

Комментарий исходника

```
Gets result of subtraction of two pairs of vectors.

@param V The pair to subtract.
@return Result of subtraction.
```

<a id="sym-1220941"></a>

## FTwoVectors::operator *

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 68 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator *(float Scale) const
```

Комментарий исходника

```
Gets result of scaling pair of vectors.

@param Scale The scaling factor.
@return Result of Scaling.
```

<a id="sym-1220942"></a>

## FTwoVectors::operator /

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 76 · prototype

```
FTwoVectors FTwoVectors::operator /(float Scale) const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220968)

Комментарий исходника

```
Gets result of dividing pair of vectors.

@param Scale What to divide by.
@return Result of division.
```

<a id="sym-1220943"></a>

## FTwoVectors::operator *

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 84 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator *(const FTwoVectors & V) const
```

Комментарий исходника

```
Gets result of multiplying two pairs of vectors.

@param V The pair to multiply with.
@return Result of multiplication.
```

<a id="sym-1220944"></a>

## FTwoVectors::operator /

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 92 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator /(const FTwoVectors & V) const
```

Комментарий исходника

```
Gets result of division of two pairs of vectors.

@param V The pair to divide by.
@return Result of division.
```

<a id="sym-1220945"></a>

## FTwoVectors::operator ==

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 102 · prototype

```
bool FTwoVectors::operator ==(const FTwoVectors & V) const
```

Комментарий исходника

```
Checks two pairs for equality.

@param V The other pair.
@return true if the two pairs are equal, false otherwise..
```

<a id="sym-1220946"></a>

## FTwoVectors::operator !=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 110 · prototype

```
bool FTwoVectors::operator !=(const FTwoVectors & V) const
```

Комментарий исходника

```
Checks two pairs for inequality.

@param V The other pair.
@return true if the two pairs are different, false otherwise..
```

<a id="sym-1220947"></a>

## FTwoVectors::Equals

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 119 · prototype

```
bool FTwoVectors::Equals(const FTwoVectors & V,float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

Комментарий исходника

```
Error-tolerant comparison.

@param V The other pair.
@param Tolerance Error Tolerance.
@return true if two pairs are equal within specified tolerance, false otherwise..
```

<a id="sym-1220948"></a>

## FTwoVectors::operator -

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 128 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator -() const
```

Комментарий исходника

```
Get a negated copy of the pair.

@return A negated copy of the pair.
```

<a id="sym-1220949"></a>

## FTwoVectors::operator +=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 138 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator +=(const FTwoVectors & V)
```

Комментарий исходника

```
Add a pair to this.

@param The pair to add.
@return Copy of the pair after addition.
```

<a id="sym-1220950"></a>

## FTwoVectors::operator -=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 146 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator -=(const FTwoVectors & V)
```

Комментарий исходника

```
Subtract a pair from this.

@param The pair to subtract.
@return Copy of the pair after subtraction.
```

<a id="sym-1220951"></a>

## FTwoVectors::operator *=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 154 · prototype

```
UE_FORCEINLINE_HINT FTwoVectors FTwoVectors::operator *=(float Scale)
```

Комментарий исходника

```
Scale the pair.

@param Scale What to scale by.
@return Copy of the pair after scaling.
```

<a id="sym-1220952"></a>

## FTwoVectors::operator /=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 162 · prototype

```
FTwoVectors FTwoVectors::operator /=(float V)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220978)

Комментарий исходника

```
Divide the pair.

@param What to divide by.
@return Copy of the pair after division.
```

<a id="sym-1220953"></a>

## FTwoVectors::operator *=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 170 · prototype

```
FTwoVectors FTwoVectors::operator *=(const FTwoVectors & V)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220979)

Комментарий исходника

```
Multiply the pair by another.

@param The other pair.
@return Copy of the pair after multiplication.
```

<a id="sym-1220954"></a>

## FTwoVectors::operator /=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 178 · prototype

```
FTwoVectors FTwoVectors::operator /=(const FTwoVectors & V)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220980)

Комментарий исходника

```
Divide the pair by another.

@param The other pair.
@return Copy of the pair after multiplication.
```

<a id="sym-1220955"></a>

## FTwoVectors::operator []

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 187 · prototype

```
FVector::FReal & FTwoVectors::operator [](int32 i)
```

[Разбор связанной реализации](symbols-1221.md#sym-1220983)

Комментарий исходника

```
Get a specific component from the pair.

@param i The index of the component, even indices are for the first vector,
		odd ones are for the second. Returns index 5 if out of range.
@return Reference to the specified component.
```

<a id="sym-1220956"></a>

## FTwoVectors::GetMax

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 196 · prototype

```
FVector::FReal FTwoVectors::GetMax() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220981)

Комментарий исходника

```
Get the maximum value of all the vector coordinates.

@return The maximum value of all the vector coordinates.
```

<a id="sym-1220957"></a>

## FTwoVectors::GetMin

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 203 · prototype

```
FVector::FReal FTwoVectors::GetMin() const
```

[Разбор связанной реализации](symbols-1221.md#sym-1220982)

Комментарий исходника

```
Get the minimum value of all the vector coordinates.

@return The minimum value of all the vector coordinates.
```

<a id="sym-1220958"></a>

## FTwoVectors::ToString

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 210 · prototype

```
FString FTwoVectors::ToString() const
```

Комментарий исходника

```
Get a textual representation of this two-vector.

@return A string describing the two-vector.
```

<a id="sym-1220959"></a>

## operator <<

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 221 · function

```
FArchive & operator <<(FArchive & Ar,FTwoVectors & TwoVectors)
```

Границы Ctags · строки 221–224

```
223 Возвращает Ar << TwoVectors.v1 << TwoVectors.v2
```

<a id="sym-1220960"></a>

## FTwoVectors::Serialize

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 226 · function

```
bool FTwoVectors::Serialize(FArchive & Ar)
```

AST · строки 226–230

```
228 Операция — Ar << *this
229 Возвращает true
```

<a id="sym-1220961"></a>

## operator *

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 237 · function

```
UE_FORCEINLINE_HINT FTwoVectors operator *(float Scale,const FTwoVectors & V)
```

AST с фрагментами · строки 237–240

```
239 Возвращает V.operator*( Scale )
```

<a id="sym-1220962"></a>

## FTwoVectors::FTwoVectors

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 243 · function

```
FTwoVectors::FTwoVectors()
```

AST · строки 243–246

```
243 Инициализирует — : v1(0.0f), v2(0.0f)
246 Пустое тело функции.
```

<a id="sym-1220963"></a>

## FTwoVectors::FTwoVectors

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 249 · function

```
FTwoVectors::FTwoVectors(FVector In1,FVector In2)
```

AST · строки 249–252

```
250 Инициализирует — : v1(In1) , v2(In2)
252 Пустое тело функции.
```

<a id="sym-1220964"></a>

## FTwoVectors::FTwoVectors

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 255 · function

```
FTwoVectors::FTwoVectors(EForceInit)
```

AST · строки 255–258

```
256 Инициализирует — : v1(ForceInit) , v2(ForceInit)
258 Пустое тело функции.
```

<a id="sym-1220965"></a>

## FTwoVectors::operator +

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 261 · function

```
FTwoVectors FTwoVectors::operator +(const FTwoVectors & V) const
```

AST · строки 261–267

```
263 Возвращает FTwoVectors( FVector(v1 + V.v1), FVector(v2 + V.v2) )
```

<a id="sym-1220966"></a>

## FTwoVectors::operator -

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 270 · function

```
FTwoVectors FTwoVectors::operator -(const FTwoVectors & V) const
```

AST · строки 270–276

```
272 Возвращает FTwoVectors( FVector(v1 - V.v1), FVector(v2 - V.v2) )
```

<a id="sym-1220967"></a>

## FTwoVectors::operator *

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 279 · function

```
FTwoVectors FTwoVectors::operator *(float Scale) const
```

AST · строки 279–285

```
281 Возвращает FTwoVectors( FVector(v1 * Scale), FVector(v2 * Scale) )
```

<a id="sym-1220968"></a>

## FTwoVectors::operator /

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 288 · function

```
FTwoVectors FTwoVectors::operator /(float Scale) const
```

AST · строки 288–296

```
290 Объявляет — const float RScale = 1.f / Scale;
292 Возвращает FTwoVectors( FVector(v1 * RScale), FVector(v2 * RScale) )
```

<a id="sym-1220969"></a>

## FTwoVectors::operator *

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 299 · function

```
FTwoVectors FTwoVectors::operator *(const FTwoVectors & V) const
```

AST · строки 299–305

```
301 Возвращает FTwoVectors( FVector(v1 * V.v1), FVector(v2 * V.v2) )
```

<a id="sym-1220970"></a>

## FTwoVectors::operator /

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 308 · function

```
FTwoVectors FTwoVectors::operator /(const FTwoVectors & V) const
```

AST · строки 308–314

```
310 Возвращает FTwoVectors( FVector(v1 / V.v1), FVector(v2 / V.v2) )
```

<a id="sym-1220971"></a>

## FTwoVectors::operator ==

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 317 · function

```
UE_FORCEINLINE_HINT bool FTwoVectors::operator ==(const FTwoVectors & V) const
```

AST · строки 317–320

```
319 Возвращает ((v1 == V.v1) && (v2 == V.v2))
```

<a id="sym-1220972"></a>

## FTwoVectors::operator !=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 323 · function

```
UE_FORCEINLINE_HINT bool FTwoVectors::operator !=(const FTwoVectors & V) const
```

AST · строки 323–326

```
325 Возвращает ((v1 != V.v1) || (v2 != V.v2))
```

<a id="sym-1220973"></a>

## FTwoVectors::Equals

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 329 · function

```
UE_FORCEINLINE_HINT bool FTwoVectors::Equals(const FTwoVectors & V,float Tolerance) const
```

AST · строки 329–332

```
331 Возвращает v1.Equals(V.v1, Tolerance) && v2.Equals(V.v2, Tolerance)
```

<a id="sym-1220974"></a>

## FTwoVectors::operator -

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 335 · function

```
FTwoVectors FTwoVectors::operator -() const
```

AST · строки 335–341

```
337 Возвращает FTwoVectors( FVector(-v1), FVector(-v2) )
```

<a id="sym-1220975"></a>

## FTwoVectors::operator +=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 344 · function

```
FTwoVectors FTwoVectors::operator +=(const FTwoVectors & V)
```

AST · строки 344–350

```
346 Обновляет v1 операцией += с V.v1
347 Обновляет v2 операцией += с V.v2
349 Возвращает *this
```

<a id="sym-1220976"></a>

## FTwoVectors::operator -=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 353 · function

```
FTwoVectors FTwoVectors::operator -=(const FTwoVectors & V)
```

AST · строки 353–359

```
355 Обновляет v1 операцией -= с V.v1
356 Обновляет v2 операцией -= с V.v2
358 Возвращает *this
```

<a id="sym-1220977"></a>

## FTwoVectors::operator *=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 362 · function

```
FTwoVectors FTwoVectors::operator *=(float Scale)
```

AST · строки 362–368

```
364 Обновляет v1 операцией *= с Scale
365 Обновляет v2 операцией *= с Scale
367 Возвращает *this
```

<a id="sym-1220978"></a>

## FTwoVectors::operator /=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 371 · function

```
FTwoVectors FTwoVectors::operator /=(float V)
```

AST · строки 371–379

```
373 Объявляет — const float RV = 1.f/V;
375 Обновляет v1 операцией *= с RV
376 Обновляет v2 операцией *= с RV
378 Возвращает *this
```

<a id="sym-1220979"></a>

## FTwoVectors::operator *=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 382 · function

```
FTwoVectors FTwoVectors::operator *=(const FTwoVectors & V)
```

AST · строки 382–387

```
384 Обновляет v1 операцией *= с V.v1
385 Обновляет v2 операцией *= с V.v2
386 Возвращает *this
```

<a id="sym-1220980"></a>

## FTwoVectors::operator /=

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 390 · function

```
FTwoVectors FTwoVectors::operator /=(const FTwoVectors & V)
```

AST · строки 390–396

```
392 Обновляет v1 операцией /= с V.v1
393 Обновляет v2 операцией /= с V.v2
395 Возвращает *this
```

<a id="sym-1220981"></a>

## FTwoVectors::GetMax

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 399 · function

```
FVector::FReal FTwoVectors::GetMax() const
```

AST · строки 399–405

```
401 Объявляет — const FVector::FReal MaxMax = FMath::Max(FMath::Max(v1.X, v1.Y), v1.Z);
402 Объявляет — const FVector::FReal MaxMin = FMath::Max(FMath::Max(v2.X, v2.Y), v2.Z);
404 Возвращает FMath::Max(MaxMax, MaxMin)
```

<a id="sym-1220982"></a>

## FTwoVectors::GetMin

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 408 · function

```
FVector::FReal FTwoVectors::GetMin() const
```

AST · строки 408–414

```
410 Объявляет — const FVector::FReal MinMax = FMath::Min(FMath::Min(v1.X, v1.Y), v1.Z);
411 Объявляет — const FVector::FReal MinMin = FMath::Min(FMath::Min(v2.X, v2.Y), v2.Z);
413 Возвращает FMath::Min(MinMax, MinMin)
```

<a id="sym-1220983"></a>

## FTwoVectors::operator []

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 417 · function

```
FVector::FReal & FTwoVectors::operator [](int32 i)
```

Границы Ctags · строки 417–431

```
419 Вызывает check(i > -1)
420 Вызывает check(i < 6)
422 Выбор ветви — switch(i)
424   Ветка 0
424     Возвращает v1.X
425   Ветка 1
425     Возвращает v2.X
426   Ветка 2
426     Возвращает v1.Y
427   Ветка 3
427     Возвращает v2.Y
428   Ветка 4
428     Возвращает v1.Z
429   Ветка default
429     Возвращает v2.Z
```

<a id="sym-1220984"></a>

## FTwoVectors::ToString

Source/Runtime/Core/Public/Math/TwoVectors.h, строка 434 · function

```
UE_FORCEINLINE_HINT FString FTwoVectors::ToString() const
```

AST · строки 434–437

```
436 Возвращает FString::Printf(TEXT("V1=(%s) V2=(%s)"), *v1.ToString(), *v2.ToString())
```

<a id="sym-1220985"></a>

## StaticEnum

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 101 · prototype

```
UEnum * StaticEnum()
```

Реализация для этой записи пока не установлена.

<a id="sym-1220986"></a>

## FUnitSettings::FUnitSettings

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 120 · prototype

```
FUnitSettings::FUnitSettings()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197318)

<a id="sym-1220987"></a>

## FUnitSettings::ShouldDisplayUnits

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 123 · prototype

```
bool FUnitSettings::ShouldDisplayUnits() const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197319)

Комментарий исходника

```
Check whether unit display is globally enabled or disabled
```

<a id="sym-1220988"></a>

## FUnitSettings::SetShouldDisplayUnits

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 124 · prototype

```
void FUnitSettings::SetShouldDisplayUnits(bool bInGlobalUnitDisplay)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197320)

<a id="sym-1220989"></a>

## FUnitSettings::GetDisplayUnits

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 127 · prototype

```
const TArray<EUnit> & FUnitSettings::GetDisplayUnits(EUnitType InType) const
```

[Разбор связанной реализации](symbols-1198.md#sym-1197321)

Комментарий исходника

```
Get/Set the specific valid units to display the specified type of unit in
```

<a id="sym-1220990"></a>

## FUnitSettings::SetDisplayUnits

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 128 · prototype

```
void FUnitSettings::SetDisplayUnits(EUnitType InType,const TArray<EUnit> & Units)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197323)

<a id="sym-1220991"></a>

## FUnitSettings::SetDisplayUnits

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 129 · prototype

```
void FUnitSettings::SetDisplayUnits(EUnitType InType,EUnit Units)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197322)

<a id="sym-1220992"></a>

## FUnitSettings::DECLARE_EVENT

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 132 · prototype

```
FUnitSettings::DECLARE_EVENT(FUnitSettings,FDisplaySettingChanged)
```

Явное объявление · строки 132–132

```
Объявляет событие. Аргументы объявления — (FUnitSettings,FDisplaySettingChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1220993"></a>

## FUnitSettings::OnDisplaySettingsChanged

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 133 · function

```
FDisplaySettingChanged & FUnitSettings::OnDisplaySettingsChanged()
```

Границы Ctags · строки 133–133

```
133 Возвращает SettingChangedEvent
```

<a id="sym-1220994"></a>

## FUnitConversion::Settings

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 150 · prototype

```
FUnitSettings & FUnitConversion::Settings()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197324)

Комментарий исходника

```
Get the global settings for unit conversion/display
```

<a id="sym-1220995"></a>

## FUnitConversion::AreUnitsCompatible

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 153 · prototype

```
bool FUnitConversion::AreUnitsCompatible(EUnit From,EUnit To)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197325)

Комментарий исходника

```
Check whether it is possible to convert a number between the two specified units
```

<a id="sym-1220996"></a>

## FUnitConversion::IsUnitOfType

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 156 · prototype

```
bool FUnitConversion::IsUnitOfType(EUnit Unit,EUnitType Type)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197326)

Комментарий исходника

```
Check whether a unit is of the specified type
```

<a id="sym-1220997"></a>

## FUnitConversion::GetUnitType

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 159 · prototype

```
EUnitType FUnitConversion::GetUnitType(EUnit)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197327)

Комментарий исходника

```
Get the type of the specified unit
```

<a id="sym-1220998"></a>

## FUnitConversion::GetUnitDisplayString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 162 · prototype

```
const TCHAR * FUnitConversion::GetUnitDisplayString(EUnit Unit)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197328)

Комментарий исходника

```
Get the display string for the the specified unit type
```

<a id="sym-1220999"></a>

## FUnitConversion::UnitFromString

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 165 · prototype

```
TOptional<EUnit> FUnitConversion::UnitFromString(const TCHAR * UnitString)
```

[Разбор связанной реализации](symbols-1198.md#sym-1197329)

Комментарий исходника

```
Helper function to find a unit from a string (name or display string)
```

<a id="sym-1221000"></a>

## FUnitConversion::GetSupportedUnits

Source/Runtime/Core/Public/Math/UnitConversion.h, строка 168 · prototype

```
TConstArrayView<const TCHAR * > FUnitConversion::GetSupportedUnits()
```

[Разбор связанной реализации](symbols-1198.md#sym-1197330)

Комментарий исходника

```
Helper function to get all supported units
```

