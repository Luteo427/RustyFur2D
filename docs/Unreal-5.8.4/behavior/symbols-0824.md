# Записи 823001–824000

[По модулям](README.md) · [Предыдущий том](symbols-0823.md) · [Следующий том](symbols-0825.md)

<a id="sym-823001"></a>

## DataUtil::GetOptimalHashingSize

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 50 · prototype

```
size_t DataUtil::GetOptimalHashingSize(size_t Size)
```

[Разбор связанной реализации](symbols-0823.md#sym-822979)

<a id="sym-823002"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 53 · function

```
HashType DataUtil::Hash_Simple(const T & Value,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 53–59

```
55 Объявляет — HashType H = 0;
56 Вызывает check(sizeof(Value) <= sizeof(HashType))
57 Вызывает memcpy(&H, &Value, sizeof(T))
58 Возвращает MX_HASH_VAL(InitialValue, Prime, H)
```

<a id="sym-823003"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 64 · function

```
HashType DataUtil::Hash_Simple(const FString & Value,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

Возвращает результат Hash_GenericString_Name с аргументами Value, InitialValue, Prime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Hash_GenericString_Name(Value, InitialValue, Prime)
```

<a id="sym-823004"></a>

## DataUtil::Hash_Float

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 69 · function

```
HashType DataUtil::Hash_Float(float Value,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 69–72

```
71 Возвращает Hash_Simple<float>(Value, InitialValue, Prime)
```

<a id="sym-823005"></a>

## DataUtil::Hash_Int32

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 74 · function

```
HashType DataUtil::Hash_Int32(int32 Value,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 74–77

```
76 Возвращает Hash_Simple<int32>(Value, InitialValue, Prime)
```

<a id="sym-823006"></a>

## DataUtil::Hash_Double

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 79 · function

```
HashType DataUtil::Hash_Double(double Value,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 79–82

```
81 Возвращает Hash_Simple<double>(Value, InitialValue, Prime)
```

<a id="sym-823007"></a>

## DataUtil::Hash_Bool

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 84 · function

```
HashType DataUtil::Hash_Bool(bool Value,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 84–87

```
86 Возвращает Hash_Simple<bool>(Value, InitialValue, Prime)
```

<a id="sym-823008"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 89 · function

```
HashType DataUtil::Hash_Simple(const FVector2D & Vec,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 89–97

```
91 Объявляет — HashType HashValue = InitialValue;
93 Записывает в HashValue значение Hash_Float(Vec.X, HashValue, Prime)
94 Записывает в HashValue значение Hash_Float(Vec.Y, HashValue, Prime)
96 Возвращает HashValue
```

<a id="sym-823009"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 99 · function

```
HashType DataUtil::Hash_Simple(const FVector & Vec,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 99–108

```
101 Объявляет — HashType HashValue = InitialValue;
103 Записывает в HashValue значение Hash_Float(Vec.X, HashValue, Prime)
104 Записывает в HashValue значение Hash_Float(Vec.Y, HashValue, Prime)
105 Записывает в HashValue значение Hash_Float(Vec.Z, HashValue, Prime)
107 Возвращает HashValue
```

<a id="sym-823010"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 110 · function

```
HashType DataUtil::Hash_Simple(const FColor & Color,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 110–113

```
112 Возвращает Hash_Int32((int32)Color.DWColor())
```

<a id="sym-823011"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 115 · function

```
HashType DataUtil::Hash_Simple(const FLinearColor & Color,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 115–125

```
117 Объявляет — HashType HashValue = InitialValue;
119 Записывает в HashValue значение Hash_Float(Color.R, HashValue, Prime)
120 Записывает в HashValue значение Hash_Float(Color.G, HashValue, Prime)
121 Записывает в HashValue значение Hash_Float(Color.B, HashValue, Prime)
122 Записывает в HashValue значение Hash_Float(Color.A, HashValue, Prime)
124 Возвращает HashValue
```

<a id="sym-823012"></a>

## DataUtil::Hash_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 128 · function

```
HashType DataUtil::Hash_Simple(const TMap<TKey,TValue> & Map,HashType InitialValue=GFNVInit,HashType Prime=GFNVPrime)
```

AST · строки 128–142

```
130 Объявляет — HashTypeVec HashValues(Map.Num() * 2);
131 Объявляет — size_t i = 0;
133 Перебор — for (auto& Iter : Map)
135   Объявляет — const TKey& key = Iter.Key;
136   Объявляет — const TValue& Value = Iter.Value;
137   Записывает в HashValues[i++] значение Hash_Simple<TKey>(key)
138   Записывает в HashValues[i++] значение Hash_Simple<TValue>(Value)
141 Возвращает DataUtil::Hash(HashValues, InitialValue, Prime)
```

<a id="sym-823013"></a>

## CHash::HasTempDependency_Internal

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 169 · function

```
bool CHash::HasTempDependency_Internal() const
```

AST · строки 169–169

```
169 Возвращает (IsTemp() && !HashSources.empty() && TempHashValue->IsTemp())
```

<a id="sym-823014"></a>

## CHash::AddLink

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 170 · prototype

```
void CHash::AddLink(CHashPtrW Link)
```

[Разбор связанной реализации](symbols-0823.md#sym-822988)

<a id="sym-823015"></a>

## CHash::CheckLinkCycles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 171 · prototype

```
void CHash::CheckLinkCycles(std::unordered_set<CHashPtr> & Chain)
```

[Разбор связанной реализации](symbols-0823.md#sym-822987)

<a id="sym-823016"></a>

## CHash::UpdateLinks

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 172 · prototype

```
void CHash::UpdateLinks()
```

[Разбор связанной реализации](symbols-0823.md#sym-822990)

<a id="sym-823017"></a>

## CHash::HandleLinkUpdated

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 173 · prototype

```
void CHash::HandleLinkUpdated(CHashPtr LinkUpdated)
```

[Разбор связанной реализации](symbols-0823.md#sym-822993)

<a id="sym-823018"></a>

## CHash::CHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 176 · prototype

```
CHash::CHash(const CHashPtrVec & Sources)
```

[Разбор связанной реализации](symbols-0823.md#sym-822983)

Комментарий исходника

```
DO NOT MAKE THIS C'TOR PUBLIC. Use ConstructFromSources instead
```

<a id="sym-823019"></a>

## CHash::CHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 179 · prototype

```
CHash::CHash(HashType Value,bool bInIsFinal)
```

[Разбор связанной реализации](symbols-0823.md#sym-822982)

<a id="sym-823020"></a>

## CHash::CHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 180 · prototype

```
CHash::CHash(CHashPtr Temp)
```

[Разбор связанной реализации](symbols-0823.md#sym-822985)

<a id="sym-823021"></a>

## CHash::TryFinalise

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 182 · prototype

```
bool CHash::TryFinalise(HashType FinalHash=DataUtil::GNullHash,bool UpdateBlobber=true)
```

[Разбор связанной реализации](symbols-0823.md#sym-822989)

<a id="sym-823022"></a>

## CHash::operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 183 · prototype

```
bool CHash::operator ==(const CHash & RHS) const
```

[Разбор связанной реализации](symbols-0823.md#sym-822986)

<a id="sym-823023"></a>

## CHash::GetIntermediateHashes

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 184 · prototype

```
HashTypeVec CHash::GetIntermediateHashes() const
```

[Разбор связанной реализации](symbols-0823.md#sym-822991)

<a id="sym-823024"></a>

## CHash::ConstructFromSources

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 186 · prototype

```
CHashPtr CHash::ConstructFromSources(const CHashPtrVec & Sources)
```

[Разбор связанной реализации](symbols-0823.md#sym-822984)

<a id="sym-823025"></a>

## CHash::UpdateHash

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 187 · prototype

```
CHashPtr CHash::UpdateHash(CHashPtr NewHash,CHashPtr PrevHash)
```

[Разбор связанной реализации](symbols-0823.md#sym-822992)

<a id="sym-823026"></a>

## CHash::IsNull

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 192 · function

```
bool CHash::IsNull() const
```

AST · строки 192–192

```
192 Объявляет — HashType CurrentHashValue = Value();
192 Возвращает CurrentHashValue == DataUtil::GNullHash || CurrentHashValue == 0
```

<a id="sym-823027"></a>

## CHash::IsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 193 · function

```
bool CHash::IsValid() const
```

AST · строки 193–193

```
193 Возвращает !IsNull()
```

<a id="sym-823028"></a>

## CHash::Value

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 194 · function

```
HashType CHash::Value() const
```

AST · строки 194–194

```
194 Возвращает !TempHashValue ? HashValue : TempHashValue->HashValue
```

<a id="sym-823029"></a>

## CHash::operator HashType

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 195 · function

```
CHash::operator HashType() const
```

Возвращает результат Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 195–195

```
195 Возвращает Value()
```

<a id="sym-823030"></a>

## CHash::IsFinal

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 196 · function

```
bool CHash::IsFinal() const
```

AST · строки 196–196

```
196 Возвращает bIsFinal
```

<a id="sym-823031"></a>

## CHash::GetTimestamp

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 197 · function

```
const FDateTime & CHash::GetTimestamp() const
```

Границы Ctags · строки 197–197

```
197 Возвращает Timestamp
```

<a id="sym-823032"></a>

## CHash::HasUpdatedSince

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 198 · function

```
bool CHash::HasUpdatedSince(FDateTime timestamp) const
```

Результат определяет оператор > для левого операнда timestamp и правого операнда Timestamp.

AST · строки 198–198

```
198 Возвращает timestamp > Timestamp
```

<a id="sym-823033"></a>

## CHash::IsTemp

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 199 · function

```
bool CHash::IsTemp() const
```

Результат определяет оператор != для левого операнда TempHashValue и правого операнда nullptr.

AST · строки 199–199

```
199 Возвращает TempHashValue != nullptr
```

<a id="sym-823034"></a>

## CHash::Temp

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 200 · function

```
CHashPtr CHash::Temp() const
```

AST · строки 200–200

```
200 Возвращает TempHashValue
```

<a id="sym-823035"></a>

## CHash::HasTempDependency

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 201 · function

```
bool CHash::HasTempDependency() const
```

AST · строки 201–201

```
201 Возвращает (IsTemp() && TempHashValue->HasTempDependency_Internal()) || (!IsTemp() && HasTempDependency_Internal())
```

<a id="sym-823036"></a>

## CHash::Sources

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 202 · function

```
const CHashPtrVec & CHash::Sources() const
```

Границы Ctags · строки 202–202

```
202 Возвращает !IsTemp() ? HashSources : TempHashValue->HashSources
```

<a id="sym-823037"></a>

## CHash::NumSources

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 203 · function

```
size_t CHash::NumSources() const
```

AST · строки 203–203

```
203 Возвращает !IsTemp() ? HashSources.size() : TempHashValue->HashSources.size()
```

<a id="sym-823038"></a>

## CHash::IsTempFinal

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 204 · function

```
bool CHash::IsTempFinal() const
```

AST · строки 204–204

```
204 Возвращает IsFinal() && IsTemp()
```

<a id="sym-823039"></a>

## T_Tiles::T_Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 225 · prototype

```
T_Tiles::T_Tiles()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823040"></a>

## T_Tiles::T_Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 226 · function

```
T_Tiles::T_Tiles(size_t InNumRows,size_t InNumCols)
```

AST · строки 226–230

```
226 Инициализирует — : NumRows(InNumRows), NumCols(InNumCols)
228 Если (NumRows > 0 && NumCols > 0)
229   Вызывает TilesVec.resize(NumRows * NumCols)
```

<a id="sym-823041"></a>

## T_Tiles::T_Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 232 · function

```
T_Tiles::T_Tiles(const TypeVec & RHS,size_t InNumRows,size_t InNumCols)
```

AST · строки 232–237

```
233 Инициализирует — : TilesVec(RHS) , NumRows(InNumRows) , NumCols(InNumCols)
236 Пустое тело функции.
```

<a id="sym-823042"></a>

## T_Tiles::Resize

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 239 · function

```
void T_Tiles::Resize(size_t InNumRows,size_t InNumCols)
```

AST · строки 239–245

```
241 Записывает в NumRows значение InNumRows
242 Записывает в NumCols значение InNumCols
243 Если (NumRows > 0 && NumCols > 0)
244   Вызывает TilesVec.resize(NumRows * NumCols)
```

<a id="sym-823043"></a>

## T_Tiles::Length

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 247 · function

```
size_t T_Tiles::Length() const
```

AST · строки 247–247

```
247 Возвращает NumRows * NumCols
```

<a id="sym-823044"></a>

## T_Tiles::ForEach

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 250 · function

```
void T_Tiles::ForEach(Functor Func) const
```

AST · строки 250–259

```
252 Цикл — for (size_t RowId = 0; RowId < NumRows; ++RowId)
254   Цикл — for (size_t ColId = 0; ColId < NumCols; ++ColId)
256     Вызывает Func(RowId, ColId)
```

<a id="sym-823045"></a>

## T_Tiles::operator []

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 263 · function

```
const Type * T_Tiles::operator [](size_t RowId) const
```

AST · строки 263–263

```
263 Вызывает check(RowId < NumRows)
263 Возвращает (TilesVec.data() + (RowId * NumCols))
```

<a id="sym-823046"></a>

## T_Tiles::operator []

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 264 · function

```
Type * T_Tiles::operator [](size_t RowId)
```

AST · строки 264–264

```
264 Вызывает check(RowId < NumRows)
264 Возвращает (TilesVec.data() + (RowId * NumCols))
```

<a id="sym-823047"></a>

## T_Tiles::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 265 · function

```
const Type & T_Tiles::operator ()(size_t RowId,size_t ColId) const
```

Границы Ctags · строки 265–265

```
265 Вызывает check(RowId < NumRows && ColId < NumCols)
265 Возвращает TilesVec[RowId * NumCols + ColId]
```

<a id="sym-823048"></a>

## T_Tiles::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 266 · function

```
Type & T_Tiles::operator ()(size_t RowId,size_t ColId)
```

Границы Ctags · строки 266–266

```
266 Вызывает check(RowId < NumRows && ColId < NumCols)
266 Возвращает TilesVec[RowId * NumCols + ColId]
```

<a id="sym-823049"></a>

## T_Tiles::Rows

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 267 · function

```
size_t T_Tiles::Rows() const
```

AST · строки 267–267

```
267 Возвращает NumRows
```

<a id="sym-823050"></a>

## T_Tiles::Cols

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 268 · function

```
size_t T_Tiles::Cols() const
```

AST · строки 268–268

```
268 Возвращает NumCols
```

<a id="sym-823051"></a>

## T_Tiles::Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 269 · function

```
const TypeVec & T_Tiles::Tiles() const
```

Границы Ctags · строки 269–269

```
269 Возвращает TilesVec
```

<a id="sym-823052"></a>

## T_Tiles::Tiles

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 270 · function

```
TypeVec & T_Tiles::Tiles()
```

Границы Ctags · строки 270–270

```
270 Возвращает TilesVec
```

<a id="sym-823053"></a>

## T_Tiles::Clear

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/DataUtil.h, строка 271 · function

```
void T_Tiles::Clear()
```

Передаёт управление TilesVec.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 271–271

```
271 Вызывает TilesVec.clear()
```

<a id="sym-823054"></a>

## GraphicsUtil::CalculateBarycentricCoordinates

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 12 · function

```
Vector2 GraphicsUtil::CalculateBarycentricCoordinates(const Vector2 * UV,const Vector2 & P)
```

AST · строки 12–22

```
14 Объявляет — Vector3 uv[3] = { Vector3(UV[0].X, UV[0].Y, 0), Vector3(UV[1].X, UV[1].Y, 0), Vector3(UV[2].X, UV[2].Y, 0) };
21 Возвращает CalculateBarycentricCoordinates(uv[0], uv[1], uv[2], Vector3(P.X, P.Y, 0))
```

<a id="sym-823055"></a>

## GraphicsUtil::CalculateBarycentricCoordinates

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 24 · function

```
Vector2 GraphicsUtil::CalculateBarycentricCoordinates(const Vector3 & A,const Vector3 & B,const Vector3 & C,const Vector3 & P)
```

AST · строки 24–44

```
27 Объявляет — auto v0 = B - A;
28 Объявляет — auto v1 = C - A;
29 Объявляет — auto v2 = P - A;
32 Объявляет — auto dot00 = Vector3::DotProduct(v0, v0);
33 Объявляет — auto dot01 = Vector3::DotProduct(v0, v1);
34 Объявляет — auto dot02 = Vector3::DotProduct(v0, v2);
35 Объявляет — auto dot11 = Vector3::DotProduct(v1, v1);
36 Объявляет — auto dot12 = Vector3::DotProduct(v1, v2);
39 Объявляет — auto invDenom = 1.0f / (dot00 * dot11 - dot01 * dot01);
40 Объявляет — auto u = (dot11 * dot02 - dot01 * dot12) * invDenom;
41 Объявляет — auto v = (dot00 * dot12 - dot01 * dot02) * invDenom;
43 Возвращает Vector2(u, v)
```

<a id="sym-823056"></a>

## GraphicsUtil::IsPointInTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 46 · function

```
bool GraphicsUtil::IsPointInTriangle(const Vector3 & A,const Vector3 & B,const Vector3 & C,const Vector3 & P)
```

AST · строки 46–50

```
48 Объявляет — Vector2 uv = CalculateBarycentricCoordinates(A, B, C, P);
49 Возвращает IsPointInTriangle(uv.X, uv.Y)
```

<a id="sym-823057"></a>

## GraphicsUtil::IsPointInTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 52 · function

```
bool GraphicsUtil::IsPointInTriangle(float u,float v,float tolerance)
```

AST · строки 52–55

```
54 Возвращает (u >= -tolerance) && (v >= -tolerance) && (u + v < (1.0f + tolerance))
```

<a id="sym-823058"></a>

## GraphicsUtil::IsPointInTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 57 · function

```
bool GraphicsUtil::IsPointInTriangle(const Vector2 & uv,float tolerance)
```

Возвращает результат IsPointInTriangle с аргументами uv.X, uv.Y, tolerance. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает IsPointInTriangle(uv.X, uv.Y, tolerance)
```

<a id="sym-823059"></a>

## GraphicsUtil::SquaredDistance

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 65 · function

```
float GraphicsUtil::SquaredDistance(const Vector3 & p0,const Vector3 & p1)
```

AST · строки 65–68

```
67 Возвращает (p0.X - p1.X) * (p0.X - p1.X) + (p0.Y - p1.Y) * (p0.Y - p1.Y) + (p0.Z - p1.Z) * (p0.Z - p1.Z)
```

<a id="sym-823060"></a>

## GraphicsUtil::SquaredLength

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 70 · function

```
float GraphicsUtil::SquaredLength(const Vector3 & pt)
```

AST · строки 70–73

```
72 Возвращает (pt.X * pt.X) + (pt.Y * pt.Y) + (pt.Z * pt.Z)
```

<a id="sym-823061"></a>

## GraphicsUtil::GetBoundsCorners

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 75 · function

```
std::array<Vector3,8> GraphicsUtil::GetBoundsCorners(const FBox & bounds)
```

AST · строки 75–83

```
77 Объявляет — std::array<Vector3, 8> corners;
79 Цикл — for (int i = 0; i < 8; i++)
80   Записывает в corners[i] значение GetBoundsPoint(bounds, (BoundsCorners)i)
82 Возвращает corners
```

<a id="sym-823062"></a>

## GraphicsUtil::GetBoundsPoint

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 85 · function

```
Vector3 GraphicsUtil::GetBoundsPoint(const FBox & bounds,BoundsCorners pti)
```

AST · строки 85–108

```
87 Выбор ветви — switch ((BoundsCorners)pti)
89   Ветка BoundsCorners::L0_BottomLeft
90     Возвращает bounds.Min
91   Ветка BoundsCorners::L0_TopLeft
92     Возвращает Vector3(bounds.Min.X, bounds.Min.Y, bounds.Max.Z)
93   Ветка BoundsCorners::L0_TopRight
94     Возвращает Vector3(bounds.Min.X, bounds.Max.Y, bounds.Max.Z)
95   Ветка BoundsCorners::L0_BottomRight
96     Возвращает Vector3(bounds.Max.X, bounds.Max.Y, bounds.Max.Z)
97   Ветка BoundsCorners::L1_BottomLeft
98     Возвращает Vector3(bounds.Min.X, bounds.Max.Y, bounds.Min.Z)
99   Ветка BoundsCorners::L1_TopLeft
100     Возвращает Vector3(bounds.Min.X, bounds.Max.Y, bounds.Max.Z)
101   Ветка BoundsCorners::L1_TopRight
102     Возвращает bounds.Max
103   Ветка BoundsCorners::L1_BottomRight
104     Возвращает Vector3(bounds.Max.X, bounds.Max.Y, bounds.Min.Z)
107 Возвращает Vector3()
```

<a id="sym-823063"></a>

## GraphicsUtil::GetChildBounds_QuadTree

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 110 · function

```
FBox GraphicsUtil::GetChildBounds_QuadTree(const FBox & bounds,BoundsCorners ci)
```

AST · строки 110–136

```
112 Объявляет — FBox b(ForceInit);
113 Объявляет — Vector3 c(bounds.GetCenter().X, bounds.GetCenter().Y, bounds.Max.Z);
115 Выбор ветви — switch (ci)
117   Ветка BoundsCorners::L0_BottomLeft
118     Записывает в b.Min значение bounds.Min
119     Записывает в b.Max значение c
120     Выходит из ближайшего цикла или switch — break;
121   Ветка BoundsCorners::L0_TopLeft
122     Записывает в b.Min значение Vector3(bounds.Min.X, c.Y, bounds.Min.Z)
123     Записывает в b.Max значение Vector3(c.X, bounds.Max.Y, bounds.Max.Z)
124     Выходит из ближайшего цикла или switch — break;
125   Ветка BoundsCorners::L0_TopRight
126     Записывает в b.Min значение Vector3(c.X, c.Y, bounds.Min.Z)
127     Записывает в b.Max значение bounds.Max
128     Выходит из ближайшего цикла или switch — break;
129   Ветка BoundsCorners::L0_BottomRight
130     Записывает в b.Min значение Vector3(c.X, bounds.Min.Y, bounds.Min.Z)
131     Записывает в b.Max значение Vector3(bounds.Max.X, c.Y, bounds.Max.Z)
132     Выходит из ближайшего цикла или switch — break;
135 Возвращает b
```

<a id="sym-823064"></a>

## GraphicsUtil::GetChildBounds_Octree

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 138 · function

```
FBox GraphicsUtil::GetChildBounds_Octree(const FBox & bounds,BoundsCorners ci)
```

AST · строки 138–180

```
140 Объявляет — FBox b(ForceInit);
141 Объявляет — auto c = bounds.GetCenter();
143 Выбор ветви — switch (ci)
145   Ветка BoundsCorners::L0_BottomLeft
146     Записывает в b.Min значение bounds.Min
147     Записывает в b.Max значение c
148     Выходит из ближайшего цикла или switch — break;
149   Ветка BoundsCorners::L0_TopLeft
150     Записывает в b.Min значение Vector3(bounds.Min.X, bounds.Min.Y, c.Z)
151     Записывает в b.Max значение Vector3(c.X, c.Y, bounds.Max.Z)
152     Выходит из ближайшего цикла или switch — break;
153   Ветка BoundsCorners::L0_TopRight
154     Записывает в b.Min значение Vector3(c.X, bounds.Min.Y, c.Z)
155     Записывает в b.Max значение Vector3(bounds.Max.X, c.Y, bounds.Max.Z)
156     Выходит из ближайшего цикла или switch — break;
157   Ветка BoundsCorners::L0_BottomRight
158     Записывает в b.Min значение Vector3(c.X, bounds.Min.Y, bounds.Min.Z)
159     Записывает в b.Max значение Vector3(bounds.Max.X, c.Y, c.Z)
160     Выходит из ближайшего цикла или switch — break;
161   Ветка BoundsCorners::L1_BottomLeft
162     Записывает в b.Min значение Vector3(bounds.Min.X, c.Y, bounds.Min.Z)
163     Записывает в b.Max значение Vector3(c.X, bounds.Max.Y, bounds.Max.Z)
164     Выходит из ближайшего цикла или switch — break;
165   Ветка BoundsCorners::L1_TopLeft
166     Записывает в b.Min значение Vector3(bounds.Min.X, c.Y, c.Z)
167     Записывает в b.Max значение Vector3(c.X, bounds.Max.Y, bounds.Max.Z)
168     Выходит из ближайшего цикла или switch — break;
169   Ветка BoundsCorners::L1_TopRight
170     Записывает в b.Min значение c
171     Записывает в b.Max значение bounds.Max
172     Выходит из ближайшего цикла или switch — break;
173   Ветка BoundsCorners::L1_BottomRight
174     Записывает в b.Min значение Vector3(c.X, c.Y, bounds.Min.Z)
175     Записывает в b.Max значение Vector3(bounds.Max.X, bounds.Max.Y, c.Z)
176     Выходит из ближайшего цикла или switch — break;
179 Возвращает b
```

<a id="sym-823065"></a>

## GraphicsUtil::CheckRayTriangleIntersection

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.cpp, строка 182 · function

```
bool GraphicsUtil::CheckRayTriangleIntersection(const FRay & ray,const Vector3 & p1,const Vector3 & p2,const Vector3 & p3,float & distance,Vector3 & ip)
```

AST · строки 182–239

```
186 Записывает в distance значение -1.0f
187 Записывает в ip значение Vector3::ZeroVector
190 Объявляет — Vector3 e1, e2;
191 Объявляет — Vector3 p, q, t;
192 Объявляет — float det, invDet, u, v;
195 Записывает в e1 значение p2 - p1
196 Записывает в e2 значение p3 - p1
199 Записывает в p значение Vector3::CrossProduct(ray.Direction, e2)
201 Записывает в det значение Vector3::DotProduct(e1, p)
204 Если (det > -std::numeric_limits<float>::epsilon() && det < std::numeric_limits<float>::epsilon())
205   Возвращает false
207 Записывает в invDet значение 1.0f / det
210 Записывает в t значение ray.Origin - p1
213 Записывает в u значение Vector3::DotProduct(t, p) * invDet
216 Если (u < 0 || u > 1)
217   Возвращает false
220 Записывает в q значение Vector3::CrossProduct(t, e1)
223 Записывает в v значение Vector3::DotProduct(ray.Direction, q) * invDet
226 Если (v < 0 || u + v > 1)
227   Возвращает false
229 Записывает в distance значение Vector3::DotProduct(e2, q) * invDet
230 Если (distance > std::numeric_limits<float>::epsilon())
233   Записывает в ip значение ray.Origin + ray.Direction * distance
234   Возвращает true
238 Возвращает false
```

<a id="sym-823066"></a>

## GraphicsUtil::CalculateBarycentricCoordinates

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 27 · prototype

```
UE_API Vector2 GraphicsUtil::CalculateBarycentricCoordinates(const Vector2 * UV,const Vector2 & P)
```

[Разбор связанной реализации](symbols-0824.md#sym-823054)

<a id="sym-823067"></a>

## GraphicsUtil::CalculateBarycentricCoordinates

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 28 · prototype

```
UE_API Vector2 GraphicsUtil::CalculateBarycentricCoordinates(const Vector3 & A,const Vector3 & B,const Vector3 & C,const Vector3 & P)
```

[Разбор связанной реализации](symbols-0824.md#sym-823055)

<a id="sym-823068"></a>

## GraphicsUtil::IsPointInTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 30 · prototype

```
UE_API bool GraphicsUtil::IsPointInTriangle(const Vector3 & A,const Vector3 & B,const Vector3 & C,const Vector3 & P)
```

[Разбор связанной реализации](symbols-0824.md#sym-823056)

<a id="sym-823069"></a>

## GraphicsUtil::IsPointInTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 31 · prototype

```
UE_API bool GraphicsUtil::IsPointInTriangle(float u,float v,float tolerance=0.001f)
```

[Разбор связанной реализации](symbols-0824.md#sym-823057)

<a id="sym-823070"></a>

## GraphicsUtil::IsPointInTriangle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 32 · prototype

```
UE_API bool GraphicsUtil::IsPointInTriangle(const Vector2 & uv,float tolerance=0.001f)
```

[Разбор связанной реализации](symbols-0824.md#sym-823058)

<a id="sym-823071"></a>

## GraphicsUtil::SquaredDistance

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 36 · prototype

```
UE_API float GraphicsUtil::SquaredDistance(const Vector3 & p0,const Vector3 & p1)
```

[Разбор связанной реализации](symbols-0824.md#sym-823059)

<a id="sym-823072"></a>

## GraphicsUtil::SquaredLength

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 37 · prototype

```
UE_API float GraphicsUtil::SquaredLength(const Vector3 & pt)
```

[Разбор связанной реализации](symbols-0824.md#sym-823060)

<a id="sym-823073"></a>

## GraphicsUtil::GetBoundsCorners

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 39 · prototype

```
UE_API std::array<Vector3,8> GraphicsUtil::GetBoundsCorners(const FBox & bounds)
```

[Разбор связанной реализации](symbols-0824.md#sym-823061)

<a id="sym-823074"></a>

## GraphicsUtil::GetBoundsPoint

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 41 · prototype

```
UE_API Vector3 GraphicsUtil::GetBoundsPoint(const FBox & bounds,BoundsCorners pti)
```

[Разбор связанной реализации](symbols-0824.md#sym-823062)

<a id="sym-823075"></a>

## GraphicsUtil::GetChildBounds_QuadTree

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 42 · prototype

```
UE_API FBox GraphicsUtil::GetChildBounds_QuadTree(const FBox & bounds,BoundsCorners ci)
```

[Разбор связанной реализации](symbols-0824.md#sym-823063)

<a id="sym-823076"></a>

## GraphicsUtil::GetChildBounds_Octree

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 43 · prototype

```
UE_API FBox GraphicsUtil::GetChildBounds_Octree(const FBox & bounds,BoundsCorners ci)
```

[Разбор связанной реализации](symbols-0824.md#sym-823064)

<a id="sym-823077"></a>

## GraphicsUtil::CheckRayTriangleIntersection

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 44 · prototype

```
UE_API bool GraphicsUtil::CheckRayTriangleIntersection(const FRay & ray,const Vector3 & p1,const Vector3 & p2,const Vector3 & p3,float & distance,Vector3 & ip)
```

[Разбор связанной реализации](symbols-0824.md#sym-823065)

<a id="sym-823078"></a>

## GraphicsUtil::ConvertTangent

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 46 · function

```
Vector4 GraphicsUtil::ConvertTangent(const Tangent & t)
```

Возвращает результат Vector4 с аргументами t.TangentX.X, t.TangentX.Y, t.TangentX.Z, t.bFlipTangentY ? -1.0f : 1.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает Vector4(t.TangentX.X, t.TangentX.Y, t.TangentX.Z, t.bFlipTangentY ? -1.0f : 1.0f)
```

<a id="sym-823079"></a>

## GraphicsUtil::TangentAsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 47 · function

```
FLinearColor GraphicsUtil::TangentAsLinearColor(const Tangent & t)
```

AST · строки 47–47

```
47 Возвращает FLinearColor(ConvertTangent(t))
```

<a id="sym-823080"></a>

## GraphicsUtil::Vec2AsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 48 · function

```
FLinearColor GraphicsUtil::Vec2AsLinearColor(const Vector2 & v)
```

Возвращает результат FLinearColor с аргументами v.X, v.Y, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FLinearColor(v.X, v.Y, 0.0f, 0.0f)
```

<a id="sym-823081"></a>

## GraphicsUtil::Vec2AsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 49 · function

```
FLinearColor GraphicsUtil::Vec2AsLinearColor(const FVector2f & v)
```

Возвращает результат FLinearColor с аргументами v.X, v.Y, 0.0f, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FLinearColor(v.X, v.Y, 0.0f, 0.0f)
```

<a id="sym-823082"></a>

## GraphicsUtil::Vec3AsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 50 · function

```
FLinearColor GraphicsUtil::Vec3AsLinearColor(const Vector3 & v)
```

Возвращает результат FLinearColor с аргументами v.X, v.Y, v.Z, 0.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FLinearColor(v.X, v.Y, v.Z, 0.0f)
```

<a id="sym-823083"></a>

## GraphicsUtil::Vec4AsLinearColor

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 51 · function

```
FLinearColor GraphicsUtil::Vec4AsLinearColor(const Vector4 & v)
```

Возвращает результат FLinearColor с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает FLinearColor(v)
```

<a id="sym-823084"></a>

## GraphicsUtil::Interpolate

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/GraphicsUtil.h, строка 55 · function

```
VecType GraphicsUtil::Interpolate(const VecType & v0,const VecType & v1,const VecType & v2,Vector2 barycentric)
```

AST · строки 55–61

```
57 Объявляет — float u = barycentric.X;
58 Объявляет — float v = barycentric.Y;
60 Возвращает v0 + u * (v1 - v0) + v * (v2 - v0)
```

<a id="sym-823085"></a>

## MathUtils::MinFloat

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 7 · function

```
float MathUtils::MinFloat()
```

AST · строки 7–10

```
9 Возвращает std::numeric_limits<float>::lowest()
```

<a id="sym-823086"></a>

## MathUtils::MaxFloat

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 12 · function

```
float MathUtils::MaxFloat()
```

AST · строки 12–15

```
14 Возвращает std::numeric_limits<float>::max()
```

<a id="sym-823087"></a>

## MathUtils::MaxFVector

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 17 · function

```
FVector MathUtils::MaxFVector()
```

AST · строки 17–20

```
19 Возвращает FVector(MaxFloat(),MaxFloat(),MaxFloat())
```

<a id="sym-823088"></a>

## MathUtils::MinFVector

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 22 · function

```
FVector MathUtils::MinFVector()
```

AST · строки 22–25

```
24 Возвращает FVector(MinFloat(), MinFloat(),MinFloat())
```

<a id="sym-823089"></a>

## MathUtils::MinFVector2

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 27 · function

```
FVector2f MathUtils::MinFVector2()
```

AST · строки 27–30

```
29 Возвращает FVector2f(MinFloat(),MinFloat())
```

<a id="sym-823090"></a>

## MathUtils::MaxFVector2

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 32 · function

```
FVector2f MathUtils::MaxFVector2()
```

AST · строки 32–35

```
34 Возвращает FVector2f(MaxFloat(),MaxFloat())
```

<a id="sym-823091"></a>

## MathUtils::UpdateBounds

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 37 · function

```
void MathUtils::UpdateBounds(FBox & Bounds,const FVector & Point)
```

AST · строки 37–46

```
39 Записывает в Bounds.Min.X значение FMath::Min(Bounds.Min.X, Point.X)
40 Записывает в Bounds.Min.Y значение FMath::Min(Bounds.Min.Y, Point.Y)
41 Записывает в Bounds.Min.Z значение FMath::Min(Bounds.Min.Z, Point.Z)
43 Записывает в Bounds.Max.X значение FMath::Max(Bounds.Max.X, Point.X)
44 Записывает в Bounds.Max.Y значение FMath::Max(Bounds.Max.Y, Point.Y)
45 Записывает в Bounds.Max.Z значение FMath::Max(Bounds.Max.Z, Point.Z)
```

<a id="sym-823092"></a>

## MathUtils::EncapsulateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 48 · function

```
void MathUtils::EncapsulateBound(FBox & Bounds,FBox & boundsToCompare)
```

AST · строки 48–52

```
50 Вызывает UpdateBounds(Bounds, boundsToCompare.Min)
51 Вызывает UpdateBounds(Bounds, boundsToCompare.Max)
```

<a id="sym-823093"></a>

## MathUtils::GetDirection

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 54 · function

```
FVector MathUtils::GetDirection(float YZAngle,float XAngle,int XSign)
```

AST · строки 54–71

```
56 Объявляет — FVector Direction = FVector::RightVector;
58 Вызывает UE_LOGF(LogTemp, Log, "MathUtils : Direction : xyAngle {%f}, zAngle {%f} and zSign {%d}", YZAngle, XAngle, XSign)
60 Записывает в YZAngle значение YZAngle > 0 ? YZAngle : 180 + (180 - FMath::Abs(YZAngle))
61 Записывает в Direction значение FQuat::MakeFromEuler(FVector(0, 0, XAngle)) * Direction
62 Записывает в Direction значение FQuat::MakeFromEuler(FVector(YZAngle, 0, 0)) * Direction
64 Записывает в Direction.X значение XSign * FMath::Abs(Direction.X)
66 Вызывает Direction.Normalize()
68 Вызывает UE_LOGF(LogTemp, Log, "MathUtils : Direction : {%f}, {%f}, {%f}", Direction.X, Direction.Y, Direction.Z)
70 Возвращает Direction
```

<a id="sym-823094"></a>

## MathUtils::GetCombinedBounds

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 73 · function

```
FBox MathUtils::GetCombinedBounds(TArray<FBox> InputBounds)
```

AST · строки 73–103

```
75 Вызывает check(InputBounds.Num() > 0)
77 Если (InputBounds.Num() == 0)
78   Возвращает FBox::BuildAABB(FVector::ZeroVector,FVector::ZeroVector)
80 Объявляет — FVector Min = InputBounds[0].Min;
81 Объявляет — FVector Max = InputBounds[0].Max;
83 Цикл — for (int bi = 1; bi < InputBounds.Num(); bi++)
85   Объявляет — FBox b = InputBounds[bi];
87   Записывает в Min.X значение FMath::Min(Min.X, b.Min.X)
88   Записывает в Min.Y значение FMath::Min(Min.Y, b.Min.Y)
89   Записывает в Min.Z значение FMath::Min(Min.Z, b.Min.Z)
91   Записывает в Max.X значение FMath::Max(Max.X, b.Max.X)
92   Записывает в Max.Y значение FMath::Max(Max.Y, b.Max.Y)
93   Записывает в Max.Z значение FMath::Max(Max.Z, b.Max.Z)
96 Объявляет — FVector size = Max - Min;
98 Объявляет — FBox CombinedBounds = FBox::BuildAABB(FVector::ZeroVector,FVector::ZeroVector);
99 Записывает в CombinedBounds.Min значение Min
100 Записывает в CombinedBounds.Max значение Max
102 Возвращает CombinedBounds
```

<a id="sym-823095"></a>

## MathUtils::Step

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.cpp, строка 105 · function

```
float MathUtils::Step(float Y,float X)
```

AST · строки 105–108

```
107 Возвращает X >= Y ? 1 : 0
```

<a id="sym-823096"></a>

## MathUtils::MathUtils

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 13 · prototype

```
MathUtils::MathUtils()
```

Явное объявление · строки 13–13

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-823097"></a>

## MathUtils::MinFloat

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 17 · prototype

```
UE_API float MathUtils::MinFloat()
```

[Разбор связанной реализации](symbols-0824.md#sym-823085)

<a id="sym-823098"></a>

## MathUtils::MaxFloat

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 18 · prototype

```
UE_API float MathUtils::MaxFloat()
```

[Разбор связанной реализации](symbols-0824.md#sym-823086)

<a id="sym-823099"></a>

## MathUtils::MinFVector

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 20 · prototype

```
UE_API FVector MathUtils::MinFVector()
```

[Разбор связанной реализации](symbols-0824.md#sym-823088)

<a id="sym-823100"></a>

## MathUtils::MaxFVector

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 21 · prototype

```
UE_API FVector MathUtils::MaxFVector()
```

[Разбор связанной реализации](symbols-0824.md#sym-823087)

<a id="sym-823101"></a>

## MathUtils::MinFVector2

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 22 · prototype

```
UE_API FVector2f MathUtils::MinFVector2()
```

[Разбор связанной реализации](symbols-0824.md#sym-823089)

<a id="sym-823102"></a>

## MathUtils::MaxFVector2

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 23 · prototype

```
UE_API FVector2f MathUtils::MaxFVector2()
```

[Разбор связанной реализации](symbols-0824.md#sym-823090)

<a id="sym-823103"></a>

## MathUtils::UpdateBounds

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 24 · prototype

```
UE_API void MathUtils::UpdateBounds(FBox & bounds,const FVector & point)
```

[Разбор связанной реализации](symbols-0824.md#sym-823091)

<a id="sym-823104"></a>

## MathUtils::EncapsulateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 25 · prototype

```
UE_API void MathUtils::EncapsulateBound(FBox & bounds,FBox & otherBounds)
```

[Разбор связанной реализации](symbols-0824.md#sym-823092)

<a id="sym-823105"></a>

## MathUtils::GetDirection

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 26 · prototype

```
UE_API FVector MathUtils::GetDirection(float yzAngle,float xAngle,int xSign=1)
```

[Разбор связанной реализации](symbols-0824.md#sym-823093)

<a id="sym-823106"></a>

## MathUtils::GetCombinedBounds

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 27 · prototype

```
UE_API FBox MathUtils::GetCombinedBounds(TArray<FBox> inputBounds)
```

[Разбор связанной реализации](symbols-0824.md#sym-823094)

<a id="sym-823107"></a>

## MathUtils::Step

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/MathUtils.h, строка 28 · prototype

```
UE_API float MathUtils::Step(float Y,float X)
```

[Разбор связанной реализации](symbols-0824.md#sym-823095)

<a id="sym-823108"></a>

## PromiseUtil::OnThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.cpp, строка 4 · function

```
auto PromiseUtil::OnThread(ENamedThreads::Type ThreadType)
```

AST · строки 4–13

```
6 Возвращает cti::make_continuable<void>([ThreadType](auto&& Promise) { AsyncTask(ThreadType, [&Promise]() { //promise.set_empty(); }); })
```

<a id="sym-823109"></a>

## PromiseUtil::OnThread::__anon496403ef0102

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.cpp, строка 7 · function

```
PromiseUtil::OnThread::__anon496403ef0102(auto&& Promise)
```

Лямбда AST · строки 7–12

```
6 Захват лямбды — [ThreadType]
8 Вызывает AsyncTask(ThreadType, [&Promise]() { //promise.set_empty(); })
```

<a id="sym-823110"></a>

## PromiseUtil::OnThread::__anon496403ef0102::__anon496403ef0202

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.cpp, строка 9 · function

```
PromiseUtil::OnThread::__anon496403ef0102::__anon496403ef0202()
```

Лямбда AST · строки 9–11

```
8 Захват лямбды — [&Promise]
9 Пустое тело функции.
```

<a id="sym-823111"></a>

## ActionResult::ActionResult

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 25 · function

```
ActionResult::ActionResult(std::exception_ptr Ex=nullptr,int32 ErrCode=0)
```

AST · строки 25–25

```
25 Инициализирует — : ExInner(Ex), ErrorCode(ErrCode)
25 Пустое тело функции.
```

<a id="sym-823112"></a>

## ActionResult::IsOK

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 27 · function

```
bool ActionResult::IsOK() const
```

AST · строки 27–27

```
27 Возвращает ErrorCode == 0 && !ExInner
```

<a id="sym-823113"></a>

## PromiseUtil::OnThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 39 · prototype

```
UE_API auto PromiseUtil::OnThread(ENamedThreads::Type ThreadType)
```

[Разбор связанной реализации](symbols-0824.md#sym-823108)

Комментарий исходника

```

Static functions
```

<a id="sym-823114"></a>

## PromiseUtil::OnThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 45 · function

```
cti::continuable<T> PromiseUtil::OnThread(ENamedThreads::Type ThreadType,T && Args)
```

Границы Ctags · строки 45–54

```
47 Возвращает cti::make_continuable<T>([ThreadType, args = std::forward<T>(Args)](auto&& Promise) mutable { AsyncTask(ThreadType, [args = std::forward<T>(args), promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(std::forward<T>(args)); }); })
```

<a id="sym-823115"></a>

## PromiseUtil::OnThread::__anond67565540102

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 48 · function

```
PromiseUtil::OnThread::__anond67565540102(auto&& Promise)
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — [ThreadType, args = std::forward<T>(Args)]
49 Вызывает AsyncTask(ThreadType, [args = std::forward<T>(args), promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(std::forward<T>(args)); })
```

<a id="sym-823116"></a>

## PromiseUtil::OnThread::__anond67565540102::__anond67565540202

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 50 · function

```
PromiseUtil::OnThread::__anond67565540102::__anond67565540202()
```

Лямбда AST · строки 50–52

```
49 Захват лямбды — [args = std::forward<T>(args), promise = std::forward<decltype(Promise)>(Promise)]
51 Вызывает promise.set_value(std::forward<T>(args))
```

<a id="sym-823117"></a>

## PromiseUtil::WrapResolvePromiseOnThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 57 · function

```
cti::continuable<T> PromiseUtil::WrapResolvePromiseOnThread(ENamedThreads::Type ThreadType,TUniqueFunction<cti::continuable<T> ()> callback)
```

AST с фрагментами · строки 57–69

```
59 Возвращает cti::make_continuable<int32>([=, callback = std::move(callback)](auto&& promise) mutable { return callback().then([=, FWD_PROMISE(promise)](T result) mutable { Util::OnThread(ThreadType, [=, FWD_PROMISE(promise)]() mutable { promise.set_value(result); }); }); })
```

<a id="sym-823118"></a>

## PromiseUtil::WrapResolvePromiseOnThread::__anond67565540302

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 60 · function

```
PromiseUtil::WrapResolvePromiseOnThread::__anond67565540302(auto&& promise)
```

Лямбда AST с фрагментами · строки 60–68

```
59 Захват лямбды — [=, callback = std::move(callback)]
61 Возвращает callback().then([=, FWD_PROMISE(promise)](T result) mutable { Util::OnThread(ThreadType, [=, FWD_PROMISE(promise)]() mutable { promise.set_value(result); }); })
```

<a id="sym-823119"></a>

## PromiseUtil::WrapResolvePromiseOnThread::__anond67565540302::__anond67565540402

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 62 · function

```
PromiseUtil::WrapResolvePromiseOnThread::__anond67565540302::__anond67565540402(T result)
```

Лямбда AST с фрагментами · строки 62–67

```
61 Захват лямбды — [=, FWD_PROMISE
63 Вызывает Util::OnThread(ThreadType, [=, FWD_PROMISE(promise)]() mutable { promise.set_value(result); })
```

<a id="sym-823120"></a>

## PromiseUtil::WrapResolvePromiseOnThread::__anond67565540302::__anond67565540402::__anond67565540502

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 64 · function

```
PromiseUtil::WrapResolvePromiseOnThread::__anond67565540302::__anond67565540402::__anond67565540502()
```

Лямбда AST · строки 64–66

```
63 Захват лямбды — [=, FWD_PROMISE
65 Вызывает promise.set_value(result)
```

<a id="sym-823121"></a>

## PromiseUtil::OnBackgroundThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 71 · function

```
AsyncInt PromiseUtil::OnBackgroundThread()
```

AST · строки 71–80

```
73 Возвращает cti::make_continuable<int32>([](auto&& Promise) { AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(0); }); })
```

<a id="sym-823122"></a>

## PromiseUtil::OnBackgroundThread::__anond67565540602

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 74 · function

```
PromiseUtil::OnBackgroundThread::__anond67565540602(auto&& Promise)
```

Лямбда AST · строки 74–79

```
73 Захват лямбды — []
75 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, [promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(0); })
```

<a id="sym-823123"></a>

## PromiseUtil::OnBackgroundThread::__anond67565540602::__anond67565540702

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 76 · function

```
PromiseUtil::OnBackgroundThread::__anond67565540602::__anond67565540702()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [promise = std::forward<decltype(Promise)>(Promise)]
77 Вызывает promise.set_value(0)
```

<a id="sym-823124"></a>

## PromiseUtil::OnGameThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 82 · function

```
AsyncInt PromiseUtil::OnGameThread()
```

AST · строки 82–94

```
84 Если (IsInGameThread())
85   Возвращает cti::make_ready_continuable(0)
87 Возвращает cti::make_continuable<int32>([](auto&& Promise) { AsyncTask(ENamedThreads::GameThread, [promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(0); }); })
```

<a id="sym-823125"></a>

## PromiseUtil::OnGameThread::__anond67565540802

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 88 · function

```
PromiseUtil::OnGameThread::__anond67565540802(auto&& Promise)
```

Лямбда AST · строки 88–93

```
87 Захват лямбды — []
89 Вызывает AsyncTask(ENamedThreads::GameThread, [promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(0); })
```

<a id="sym-823126"></a>

## PromiseUtil::OnGameThread::__anond67565540802::__anond67565540902

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 90 · function

```
PromiseUtil::OnGameThread::__anond67565540802::__anond67565540902()
```

Лямбда AST · строки 90–92

```
89 Захват лямбды — [promise = std::forward<decltype(Promise)>(Promise)]
91 Вызывает promise.set_value(0)
```

<a id="sym-823127"></a>

## PromiseUtil::OnGameThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 97 · function

```
cti::continuable<T> PromiseUtil::OnGameThread(T && Arg)
```

AST · строки 97–103

```
99 Если (IsInGameThread())
100   Возвращает cti::make_ready_continuable(std::forward<T>(Arg))
102 Возвращает OnThread(ENamedThreads::GameThread, std::forward<T>(Arg))
```

<a id="sym-823128"></a>

## PromiseUtil::OnRenderingThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 106 · function

```
AsyncInt PromiseUtil::OnRenderingThread()
```

AST · строки 106–118

```
108 Если (IsInRenderingThread())
109   Возвращает cti::make_ready_continuable(0)
111 Возвращает cti::make_continuable<int32>([](auto&& Promise) { AsyncTask(ENamedThreads::ActualRenderingThread, [promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(0); }); })
```

<a id="sym-823129"></a>

## PromiseUtil::OnRenderingThread::__anond67565540a02

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 112 · function

```
PromiseUtil::OnRenderingThread::__anond67565540a02(auto&& Promise)
```

Лямбда AST · строки 112–117

```
111 Захват лямбды — []
113 Вызывает AsyncTask(ENamedThreads::ActualRenderingThread, [promise = std::forward<decltype(Promise)>(Promise)]() mutable { promise.set_value(0); })
```

<a id="sym-823130"></a>

## PromiseUtil::OnRenderingThread::__anond67565540a02::__anond67565540b02

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Promise.h, строка 114 · function

```
PromiseUtil::OnRenderingThread::__anond67565540a02::__anond67565540b02()
```

Лямбда AST · строки 114–116

```
113 Захват лямбды — [promise = std::forward<decltype(Promise)>(Promise)]
115 Вызывает promise.set_value(0)
```

<a id="sym-823131"></a>

## Util::GetModelPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 31 · function

```
UObject * Util::GetModelPackage()
```

AST · строки 31–35

```
33 Объявляет — auto Package = (UObject*)TextureGraphEngine::GetMaterialManager();
34 Возвращает Package ? Package : GetTransientPackage()
```

<a id="sym-823132"></a>

## Util::GetTexturesPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 37 · function

```
UObject * Util::GetTexturesPackage()
```

Возвращает результат TextureGraphEngine::GetMaterialManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает TextureGraphEngine::GetMaterialManager()
```

<a id="sym-823133"></a>

## Util::GetRenderTargetPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 42 · function

```
UObject * Util::GetRenderTargetPackage()
```

Возвращает результат TextureGraphEngine::GetMaterialManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает TextureGraphEngine::GetMaterialManager()
```

<a id="sym-823134"></a>

## Util::GetMegascansTexturesPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 47 · function

```
UObject * Util::GetMegascansTexturesPackage()
```

Возвращает результат GetTransientPackage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetTransientPackage()
```

<a id="sym-823135"></a>

## Util::GetMaterialsPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 52 · function

```
UObject * Util::GetMaterialsPackage()
```

Возвращает результат TextureGraphEngine::GetMaterialManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TextureGraphEngine::GetMaterialManager()
```

<a id="sym-823136"></a>

## Util::IsFileValid

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 60 · function

```
bool Util::IsFileValid(const FString & FileName)
```

AST · строки 60–68

```
63 Объявляет — const int64 FileSize = FPlatformFileManager::Get().GetPlatformFile().FileSize(*FileName);
64 Если ((!FPlatformFileManager::Get().GetPlatformFile().FileExists(*FileName)) || (FileSize == 0))
65   Возвращает false
67 Возвращает true
```

<a id="sym-823137"></a>

## Util::IsDirectory

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 70 · function

```
bool Util::IsDirectory(const FString & Path)
```

AST · строки 70–73

```
72 Возвращает FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*Path)
```

<a id="sym-823138"></a>

## Util::IsDirectoryEmpty

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 75 · function

```
bool Util::IsDirectoryEmpty(const FString & Path)
```

AST · строки 75–83

```
77 Объявляет — DirectoryVisitor Visitor;
78 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
80 Вызывает FileManager.IterateDirectoryRecursively(*Path, Visitor)
82 Возвращает ((Visitor.FolderCount == 0) && (Visitor.FileCount == 0))
```

<a id="sym-823139"></a>

## Util::OnGameThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 88 · function

```
void Util::OnGameThread(TUniqueFunction<void ()> Callback)
```

AST · строки 88–100

```
90 Вызывает check(!TextureGraphEngine::IsDestroying())
93 Если (IsInGameThread())
95   Вызывает Callback()
96   Завершает вызов без значения
99 Вызывает AsyncTask(ENamedThreads::GameThread, std::move(Callback))
```

<a id="sym-823140"></a>

## Util::OnBackgroundThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 102 · function

```
void Util::OnBackgroundThread(TUniqueFunction<void ()> Callback)
```

AST · строки 102–106

```
104 Вызывает check(!TextureGraphEngine::IsDestroying())
105 Вызывает AsyncTask(ENamedThreads::AnyBackgroundThreadNormalTask, std::move(Callback))
```

<a id="sym-823141"></a>

## Util::OnAnyThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 108 · function

```
void Util::OnAnyThread(TUniqueFunction<void ()> Callback)
```

AST · строки 108–112

```
110 Вызывает check(!TextureGraphEngine::IsDestroying())
111 Вызывает AsyncTask(ENamedThreads::AnyThread, std::move(Callback))
```

<a id="sym-823142"></a>

## Util::OnThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 114 · function

```
void Util::OnThread(ENamedThreads::Type thread,TUniqueFunction<void ()> Callback)
```

AST · строки 114–127

```
116 Если (thread == ENamedThreads::ActualRenderingThread || thread == ENamedThreads::RHIThread)
118   Вызывает ENQUEUE_RENDER_COMMAND(SceneDrawCompletion)([Callback = std::move(Callback)](FRHICommandListImmediate&) mutable { Callback(); })
123 Иначе
125   Вызывает AsyncTask(thread, std::move(Callback))
```

<a id="sym-823143"></a>

## Util::OnThread::__anoncab2704e0102

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 119 · function

```
Util::OnThread::__anoncab2704e0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [Callback = std::move(Callback)]
120 Вызывает Callback()
```

<a id="sym-823144"></a>

## Util::OnRenderingThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 129 · function

```
void Util::OnRenderingThread(TUniqueFunction<void (FRHICommandListImmediate &)> Callback)
```

AST · строки 129–143

```
131 Вызывает check(!TextureGraphEngine::IsDestroying())
133 Если (IsInRenderingThread())
135   Вызывает Callback(Device_FX::Get()->RHI())
136   Завершает вызов без значения
139 Вызывает ENQUEUE_RENDER_COMMAND(SceneDrawCompletion)([Callback = std::forward<decltype(Callback)>(Callback)](FRHICommandListImmediate& RHI) mutable { Callback(RHI); })
```

<a id="sym-823145"></a>

## Util::OnRenderingThread::__anoncab2704e0202

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 140 · function

```
Util::OnRenderingThread::__anoncab2704e0202(FRHICommandListImmediate& RHI)
```

Лямбда AST · строки 140–142

```
139 Захват лямбды — [Callback = std::forward<decltype(Callback)>(Callback)]
141 Вызывает Callback(RHI)
```

<a id="sym-823146"></a>

## Util::GetCurrentThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 145 · function

```
size_t Util::GetCurrentThreadId()
```

AST · строки 145–148

```
147 Возвращает std::hash<std::thread::id>{}(std::this_thread::get_id())
```

<a id="sym-823147"></a>

## Util::RHIImmediate

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 150 · function

```
FRHICommandListImmediate & Util::RHIImmediate()
```

Возвращает результат FRHICommandListImmediate::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–153

```
152 Возвращает FRHICommandListImmediate::Get()
```

<a id="sym-823148"></a>

## Util::GetGameWorldContext

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 163 · function

```
const FWorldContext * Util::GetGameWorldContext()
```

AST · строки 163–184

```
165 Если (GEngine)
167   Перебор — for (const FWorldContext& context : GEngine->GetWorldContexts())
170     Если (context.WorldType == EWorldType::Game || context.WorldType == EWorldType::PIE)
172       Возвращает &context
177 Ветка препроцессора — #if WITH_EDITOR
180   Возвращает &GEditor->GetEditorWorldContext()
181   Ветка препроцессора — #else
182     Возвращает nullptr
```

<a id="sym-823149"></a>

## Util::GetGameWorld

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 186 · function

```
UWorld * Util::GetGameWorld()
```

AST · строки 186–202

```
188 Объявляет — bool hasEditorEngine = false;
190 Ветка препроцессора — #if WITH_EDITOR
191   Записывает в hasEditorEngine значение GEditor != nullptr
194 Если (!GEngine && !hasEditorEngine)
195   Возвращает nullptr
197 Объявляет — const FWorldContext* Context = GetGameWorldContext();
198 Если (Context)
199   Возвращает Context->World()
201 Возвращает nullptr
```

<a id="sym-823150"></a>

## Util::RandomID

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 204 · function

```
FString Util::RandomID()
```

AST · строки 204–207

```
206 Возвращает FGuid::NewGuid().ToString(EGuidFormats::Short)
```

<a id="sym-823151"></a>

## Util::ToPascalCase

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 209 · function

```
FString Util::ToPascalCase(const FString & strToConvert)
```

AST · строки 209–217

```
211 Объявляет — int32 UnderscoreIndex = strToConvert.Find("_");
212 Если (UnderscoreIndex == -1)
213   Возвращает strToConvert
215 Объявляет — FString ReturnString = strToConvert.Mid(UnderscoreIndex + 1, 1).ToUpper() + strToConvert.Mid(UnderscoreIndex + 2, strToConvert.Len());
216 Возвращает ReturnString
```

<a id="sym-823152"></a>

## Util::GetOSWindowHandle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.cpp, строка 219 · function

```
void * Util::GetOSWindowHandle()
```

AST · строки 219–222

```
221 Возвращает FSlateApplication::Get().GetActiveTopLevelWindow()->GetNativeWindow()->GetOSWindowHandle()
```

<a id="sym-823153"></a>

## DirectoryVisitor::Visit

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 32 · function

```
bool DirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 32–47

```
35 Если (bIsDirectory)
37   Операция — FolderCount++
39 Иначе
41   Операция — FileCount++
42   Обновляет TotalSize операцией += с IFileManager::Get().FileSize(FilenameOrDirectory)
43   Если (StoreFilenames)
44     Вызывает FilePaths.AddUnique(FilenameOrDirectory)
46 Возвращает true
```

<a id="sym-823154"></a>

## Util::GetModelPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 62 · prototype

```
UE_API UObject * Util::GetModelPackage()
```

[Разбор связанной реализации](symbols-0824.md#sym-823131)

Комментарий исходника

```

Package related utility functions
```

<a id="sym-823155"></a>

## Util::GetTexturesPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 63 · prototype

```
UE_API UObject * Util::GetTexturesPackage()
```

[Разбор связанной реализации](symbols-0824.md#sym-823132)

<a id="sym-823156"></a>

## Util::GetRenderTargetPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 64 · prototype

```
UE_API UObject * Util::GetRenderTargetPackage()
```

[Разбор связанной реализации](symbols-0824.md#sym-823133)

<a id="sym-823157"></a>

## Util::GetMegascansTexturesPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 65 · prototype

```
UE_API UObject * Util::GetMegascansTexturesPackage()
```

[Разбор связанной реализации](symbols-0824.md#sym-823134)

<a id="sym-823158"></a>

## Util::GetMaterialsPackage

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 66 · prototype

```
UE_API UObject * Util::GetMaterialsPackage()
```

[Разбор связанной реализации](symbols-0824.md#sym-823135)

<a id="sym-823159"></a>

## Util::GetRuntimeTexturesPackagePath

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 71 · function

```
FString Util::GetRuntimeTexturesPackagePath()
```

Возвращает результат FString с аргументами "/Game/Maps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает FString("/Game/Maps")
```

<a id="sym-823160"></a>

## Util::GetRenderTargetPackagePath

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 72 · function

```
FString Util::GetRenderTargetPackagePath()
```

Возвращает результат FString с аргументами "/Game/Maps". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает FString("/Game/Maps")
```

<a id="sym-823161"></a>

## Util::GetRuntimeTexturesPackagePath

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 73 · function

```
FString Util::GetRuntimeTexturesPackagePath(FString suffix)
```

AST · строки 73–73

```
73 Возвращает GetRuntimeTexturesPackagePath() + suffix
```

<a id="sym-823162"></a>

## Util::GetRuntimeTexturesPackagePath

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 74 · function

```
FString Util::GetRuntimeTexturesPackagePath(const char * suffix)
```

AST · строки 74–74

```
74 Возвращает GetRuntimeTexturesPackagePath() + FString(suffix)
```

<a id="sym-823163"></a>

## Util::IsFileValid

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 76 · prototype

```
UE_API bool Util::IsFileValid(const FString & FileName)
```

[Разбор связанной реализации](symbols-0824.md#sym-823136)

<a id="sym-823164"></a>

## Util::IsDirectory

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 77 · prototype

```
UE_API bool Util::IsDirectory(const FString & Path)
```

[Разбор связанной реализации](symbols-0824.md#sym-823137)

<a id="sym-823165"></a>

## Util::IsDirectoryEmpty

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 78 · prototype

```
UE_API bool Util::IsDirectoryEmpty(const FString & Path)
```

[Разбор связанной реализации](symbols-0824.md#sym-823138)

<a id="sym-823166"></a>

## Util::OnGameThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 83 · prototype

```
UE_API void Util::OnGameThread(TUniqueFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-0824.md#sym-823139)

Комментарий исходника

```

Threading related
```

<a id="sym-823167"></a>

## Util::OnRenderingThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 84 · prototype

```
UE_API void Util::OnRenderingThread(TUniqueFunction<void (FRHICommandListImmediate &)> Callback)
```

[Разбор связанной реализации](symbols-0824.md#sym-823144)

<a id="sym-823168"></a>

## Util::OnBackgroundThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 85 · prototype

```
UE_API void Util::OnBackgroundThread(TUniqueFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-0824.md#sym-823140)

<a id="sym-823169"></a>

## Util::OnAnyThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 86 · prototype

```
UE_API void Util::OnAnyThread(TUniqueFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-0824.md#sym-823141)

<a id="sym-823170"></a>

## Util::OnThread

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 87 · prototype

```
UE_API void Util::OnThread(ENamedThreads::Type thread,TUniqueFunction<void ()> Callback)
```

[Разбор связанной реализации](symbols-0824.md#sym-823142)

<a id="sym-823171"></a>

## Util::GetCurrentThreadId

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 88 · prototype

```
UE_API size_t Util::GetCurrentThreadId()
```

[Разбор связанной реализации](symbols-0824.md#sym-823146)

<a id="sym-823172"></a>

## Util::RHIImmediate

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 91 · prototype

```
UE_API FRHICommandListImmediate & Util::RHIImmediate()
```

[Разбор связанной реализации](symbols-0824.md#sym-823147)

<a id="sym-823173"></a>

## Util::GetGameWorldContext

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 96 · prototype

```
UE_API const FWorldContext * Util::GetGameWorldContext()
```

[Разбор связанной реализации](symbols-0824.md#sym-823148)

Комментарий исходника

```

Game objects and engine related
```

<a id="sym-823174"></a>

## Util::GetGameWorld

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 97 · prototype

```
UE_API UWorld * Util::GetGameWorld()
```

[Разбор связанной реализации](symbols-0824.md#sym-823149)

<a id="sym-823175"></a>

## Util::GetOSWindowHandle

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 98 · prototype

```
UE_API void * Util::GetOSWindowHandle()
```

[Разбор связанной реализации](symbols-0824.md#sym-823152)

<a id="sym-823176"></a>

## Util::RandomID

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 99 · prototype

```
UE_API FString Util::RandomID()
```

[Разбор связанной реализации](symbols-0824.md#sym-823150)

<a id="sym-823177"></a>

## Util::ToPascalCase

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 100 · prototype

```
UE_API FString Util::ToPascalCase(const FString & strToConvert)
```

[Разбор связанной реализации](symbols-0824.md#sym-823151)

<a id="sym-823178"></a>

## Util::Time

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 101 · function

```
double Util::Time()
```

AST · строки 101–101

```
101 Возвращает FPlatformTime::Seconds() * 1000.0
```

<a id="sym-823179"></a>

## Util::TimeDelta

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 102 · function

```
double Util::TimeDelta(double start)
```

AST · строки 102–102

```
102 Возвращает Time() - start
```

<a id="sym-823180"></a>

## Util::EnumToString

Plugins/TextureGraph/Source/TextureGraphEngine/Helper/Util.h, строка 118 · function

```
FString Util::EnumToString(const T EnumValue)
```

AST · строки 118–125

```
120 Объявляет — FString Name = StaticEnum<T>()->GetNameStringByValue(static_cast<__underlying_type(T)>(EnumValue));
122 Вызывает check(Name.Len() != 0)
124 Возвращает Name
```

<a id="sym-823181"></a>

## BlobHasherService::BlobHasherService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.cpp, строка 6 · function

```
BlobHasherService::BlobHasherService()
```

AST · строки 6–9

```
6 Инициализирует — : BlobHelperService(TEXT("Blob_Hashing"))
8 Вызывает Blobs.reserve(1024)
```

<a id="sym-823182"></a>

## BlobHasherService::~BlobHasherService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.cpp, строка 11 · function

```
BlobHasherService::~BlobHasherService()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-823183"></a>

## BlobHasherService::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.cpp, строка 15 · function

```
void BlobHasherService::Add(BlobRef BlobObj)
```

AST · строки 15–26

```
17 Если (TextureGraphEngine::IsTestMode())
18   Завершает вызов без значения
20 Вызывает check(BlobObj.IsKeepStrong())
23 Вызывает check(!BlobObj->IsTransient())
25 Вызывает BlobHelperService::Add(BlobObj)
```

<a id="sym-823184"></a>

## BlobHasherService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.cpp, строка 28 · function

```
AsyncJobResultPtr BlobHasherService::Tick()
```

AST · строки 28–94

```
30 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Svc_BlobHasher::Tick")
32 Объявляет — static constexpr size_t MaxBlobs = 8;
33 Объявляет — BlobPtr BlobObjs[MaxBlobs];
34 Объявляет — HashType PrevHashes[MaxBlobs] = {0};
35 Объявляет — size_t NumBlobs = 0;
36 Объявляет — size_t TotalCount = 0;
38 Объявляет — auto Iter = Blobs.begin();
39 Объявляет — auto StartIter = Iter;
41 Цикл с условием — while (!TextureGraphEngine::IsDestroying() && NumBlobs < MaxBlobs && Blobs.size() > 0 && Iter != Blobs.end())
43   Объявляет — BlobPtr BlobObj = *Iter;
45   Если (BlobObj && BlobObj->CanCalculateHash())
48     Вызывает check(!BlobObj->IsLateBound())
49     Вызывает check(BlobObj->IsFinalised())
51     Записывает в BlobObjs[NumBlobs] значение BlobObj
52     Записывает в PrevHashes[NumBlobs] значение BlobObj->Hash()->Value()
53     Операция — NumBlobs++
55     Записывает в Iter значение Blobs.erase(Iter)
57   Иначе
58     Операция — Iter++
61 Записывает в TotalCount значение Blobs.size()
63 Если (NumBlobs > 0)
65   Объявляет — std::vector<std::decay_t<AscynCHashPtr>, std::allocator<std::decay_t<AscynCHashPtr>>> promises;
66   Вызывает promises.reserve(NumBlobs)
68   Цикл — for (size_t BlobIndex = 0; !TextureGraphEngine::IsDestroying() && BlobIndex < NumBlobs; BlobIndex++)
69     Вызывает promises.push_back(BlobObjs[BlobIndex]->CalcHash())
71   Если (!TextureGraphEngine::IsDestroying())
73     Возвращает cti::when_all(promises.begin(), promises.end()).then([this, BlobObjs, PrevHashes, NumBlobs, TotalCount](std::vector<CHashPtr> hashes) mutable { for (size_t BlobIndex = 0; BlobIndex < NumBlobs; BlobIndex++) { BlobPtr BlobObj = BlobObjs[BlobIndex]; CHashPtr CurrentHash = BlobObj->Hash(); HashType PrevHash = PrevHashes[BlobIndex]; check(CurrentHash->IsFinal()); UE_LOGF(LogIdle_Svc, VeryVerbose, "Hashed BlobObj: %ls => %llu [Total Blobs: %llu]", *BlobObj->Name(), CurrentHash->Value(), TotalCount); if (!TextureGraphEngine::IsDestroying()) TextureGraphEngine::GetBlobber()->UpdateBlobHash(PrevHash, BlobObj); } return JobResult::NullResult; })
93 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-823185"></a>

## BlobHasherService::Tick::__anon7884ff160102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.cpp, строка 74 · function

```
BlobHasherService::Tick::__anon7884ff160102(std::vector<CHashPtr> hashes)
```

Лямбда AST · строки 74–89

```
73 Захват лямбды — [this, BlobObjs, PrevHashes, NumBlobs, TotalCount]
75 Цикл — for (size_t BlobIndex = 0; BlobIndex < NumBlobs; BlobIndex++)
77   Объявляет — BlobPtr BlobObj = BlobObjs[BlobIndex];
78   Объявляет — CHashPtr CurrentHash = BlobObj->Hash();
79   Объявляет — HashType PrevHash = PrevHashes[BlobIndex];
81   Вызывает check(CurrentHash->IsFinal())
82   Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Hashed BlobObj: %ls => %llu [Total Blobs: %llu]", *BlobObj->Name(), CurrentHash->Value(), TotalCount)
84   Если (!TextureGraphEngine::IsDestroying())
85     Вызывает TextureGraphEngine::GetBlobber()->UpdateBlobHash(PrevHash, BlobObj)
88 Возвращает JobResult::NullResult
```

<a id="sym-823186"></a>

## BlobHasherService::BlobHasherService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.h, строка 13 · prototype

```
UE_API BlobHasherService::BlobHasherService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823181)

<a id="sym-823187"></a>

## BlobHasherService::~BlobHasherService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.h, строка 14 · prototype

```
UE_API BlobHasherService::~BlobHasherService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823182)

<a id="sym-823188"></a>

## BlobHasherService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.h, строка 16 · prototype

```
UE_API AsyncJobResultPtr BlobHasherService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823184)

<a id="sym-823189"></a>

## BlobHasherService::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHasherService.h, строка 17 · prototype

```
UE_API void BlobHasherService::Add(BlobRef BlobObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823183)

<a id="sym-823190"></a>

## BlobHelperService::BlobHelperService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.cpp, строка 7 · function

```
BlobHelperService::BlobHelperService(const FString & InName)
```

AST · строки 7–10

```
7 Инициализирует — : IdleService(InName)
9 Вызывает Blobs.reserve(1024)
```

<a id="sym-823191"></a>

## BlobHelperService::~BlobHelperService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.cpp, строка 12 · function

```
BlobHelperService::~BlobHelperService()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-823192"></a>

## BlobHelperService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.cpp, строка 16 · function

```
void BlobHelperService::Stop()
```

AST · строки 16–20

```
18 Вызывает check(IsInGameThread())
19 Вызывает Blobs.clear()
```

<a id="sym-823193"></a>

## BlobHelperService::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.cpp, строка 22 · function

```
void BlobHelperService::Add(BlobRef InBlobObj)
```

AST · строки 22–48

```
24 Вызывает check(IsInGameThread())
25 Объявляет — BlobPtr BlobObj = InBlobObj.lock();
28 Если (BlobObj->IsTiled())
30   Вызывает Blobs.push_back(BlobObj)
31   Завершает вызов без значения
35 Вызывает check(BlobObj && BlobObj->GetBufferRef() && !BlobObj->IsNull())
37 Объявляет — CHashPtr BlobHash = BlobObj->Hash();
40 Вызывает check(BlobHash)
43 Если (BlobObj->GetBufferRef()->Descriptor().bIsTransient)
44   Завершает вызов без значения
47 Вызывает Blobs.push_back(BlobObj)
```

<a id="sym-823194"></a>

## BlobHelperService::BlobHelperService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.h, строка 16 · prototype

```
UE_API BlobHelperService::BlobHelperService(const FString & InName)
```

[Разбор связанной реализации](symbols-0824.md#sym-823190)

<a id="sym-823195"></a>

## BlobHelperService::~BlobHelperService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.h, строка 17 · prototype

```
UE_API BlobHelperService::~BlobHelperService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823191)

<a id="sym-823196"></a>

## BlobHelperService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.h, строка 19 · prototype

```
UE_API void BlobHelperService::Stop()
```

[Разбор связанной реализации](symbols-0824.md#sym-823192)

<a id="sym-823197"></a>

## BlobHelperService::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Job/BlobHelperService.h, строка 21 · prototype

```
UE_API void BlobHelperService::Add(BlobRef BlobObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823193)

<a id="sym-823198"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogTransfer_Svc)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823199"></a>

## DeviceTransferService::DeviceTransferService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 9 · function

```
DeviceTransferService::DeviceTransferService()
```

AST · строки 9–11

```
9 Инициализирует — : IdleService(TEXT("TempHashResolver"))
10 Пустое тело функции.
```

<a id="sym-823200"></a>

## DeviceTransferService::~DeviceTransferService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 13 · function

```
DeviceTransferService::~DeviceTransferService()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-823201"></a>

## DeviceTransferService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 17 · function

```
AsyncJobResultPtr DeviceTransferService::Tick()
```

AST · строки 17–114

```
19 Вызывает UE_LOGF(LogTransfer_Svc, Verbose, "Svc_DeviceTransfer::Tick")
22 Вызывает check(IsInGameThread())
28 Вызывает UE_LOGF(LogTransfer_Svc, Verbose, "Svc_DeviceTransfer::Tick")
31 Объявляет — int32 Count = std::min((int32)GMaxFlush, (int32)Transfers.size());
33 Если (Count)
35   Объявляет — std::vector<AsyncDeviceBufferRef> Promises;
36   Объявляет — std::vector<TransferInfo> CurrentTransfers;
37   Вызывает Promises.reserve(Count)
39   Объявляет — auto Iter = Transfers.begin();
41   Цикл с условием — while (!TextureGraphEngine::IsDestroying() && (int32)Promises.size() < Count && Iter != Transfers.end())
43     Объявляет — const TransferInfo& ThisTransferInfo = Iter->second;
44     Объявляет — FString BufferName = ThisTransferInfo.BlobObj->Name();
45     Объявляет — CHashPtr BufferHash = ThisTransferInfo.BlobObj->Hash();
46     Объявляет — FString OwnerDeviceNameOrg = ThisTransferInfo.OwnerDevice->Name();
47     Объявляет — FString TargetDeviceName = ThisTransferInfo.TargetDevice->Name();
48     Объявляет — const AccessInfo& ThisAccessInfo = ThisTransferInfo.BlobObj->GetBufferRef()->GetAccessInfo();
49     Объявляет — bool AbortThisTransfer = false;
52     Если (ThisTransferInfo.BlobObj->GetBufferRef()->GetOwnerDevice() != ThisTransferInfo.OwnerDevice)
54       Объявляет — FString ownerDeviceNameCurr = ThisTransferInfo.BlobObj->GetBufferRef()->GetOwnerDevice()->Name();
56       Вызывает UE_LOGF(LogTransfer_Svc, Warning, "Buffer [Name: %ls, Hash: %llu] owner device changed between transfer initiation and execution. Original = %ls, Current = %ls [Target: %ls]. Aborting transfer for this buffer ...", *BufferName, BufferHash->Value(), *OwnerDeviceNameOrg, *ownerDeviceNameCurr, *TargetDeviceName)
59       Записывает в AbortThisTransfer значение true
62     Иначе
62       Если (ThisTransferInfo.Access.Timestamp != ThisAccessInfo.Timestamp)
64         Вызывает UE_LOGF(LogTransfer_Svc, Warning, "Buffer [Name: %ls, Hash: %llu] timestamp changed between transfer initiation and execution. Original = %lf, Current = %lf [Device: %ls => %ls]. Aborting transfer for this buffer ...", *BufferName, BufferHash->Value(), ThisTransferInfo.Access.Timestamp.load(), ThisAccessInfo.Timestamp.load(), *OwnerDeviceNameOrg, *TargetDeviceName)
67         Записывает в AbortThisTransfer значение true
70       Иначе
72         Вызывает UE_LOGF(LogTransfer_Svc, Verbose, "Buffer [Name: %ls, Hash: %llu] starting transfer from %ls => %ls", *BufferName, BufferHash->Value(), *OwnerDeviceNameOrg, *TargetDeviceName)
73         Вызывает Promises.push_back(ThisTransferInfo.BlobObj->TransferTo(ThisTransferInfo.TargetDevice))
75         Вызывает CurrentTransfers.push_back(ThisTransferInfo)
79     Если (AbortThisTransfer)
81       Вызывает ThisTransferInfo.OwnerDevice->TransferAborted(ThisTransferInfo.BlobObj->GetBufferRef())
84     Операция — Iter++
88   Вызывает Transfers.erase(Transfers.begin(), Iter)
90   Если (!TextureGraphEngine::IsDestroying() && !Promises.empty())
92     Возвращает cti::when_all(Promises.begin(), Promises.end()) .then([this, CurrentTransfers](std::vector<DeviceBufferRef> results) mutable { /// We wanna keep the reference for blobs so that they don't get collected in 
					/// the meantime
					CurrentTransfers.clear();

					/// Return empty result 
					return std::make_shared<JobResult>();
				})
				.fail([this, CurrentTransfers](std::exception_ptr) mutable
				{
					/// We wanna keep the reference for blobs so that they don't get collected in /// the meantime CurrentTransfers.clear(); /// TODO: Handle the error here })
113 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-823202"></a>

## DeviceTransferService::Tick::__anon07fec2910102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 94 · function

```
DeviceTransferService::Tick::__anon07fec2910102(std::vector<DeviceBufferRef> results)
```

Лямбда AST · строки 94–101

```
93 Захват лямбды — [this, CurrentTransfers]
97 Вызывает CurrentTransfers.clear()
100 Возвращает std::make_shared<JobResult>()
```

<a id="sym-823203"></a>

## DeviceTransferService::Tick::__anon07fec2910202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 103 · function

```
DeviceTransferService::Tick::__anon07fec2910202(std::exception_ptr)
```

Лямбда AST · строки 103–109

```
102 Захват лямбды — [this, CurrentTransfers]
106 Вызывает CurrentTransfers.clear()
```

<a id="sym-823204"></a>

## DeviceTransferService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 116 · function

```
void DeviceTransferService::Stop()
```

Передаёт управление Transfers.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Transfers.clear()
```

<a id="sym-823205"></a>

## DeviceTransferService::AbortTransfer

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 121 · function

```
void DeviceTransferService::AbortTransfer(HashType hash)
```

AST · строки 121–128

```
123 Вызывает check(IsInGameThread())
124 Объявляет — auto iter = Transfers.find(hash);
126 Если (iter != Transfers.end())
127   Вызывает Transfers.erase(iter)
```

<a id="sym-823206"></a>

## DeviceTransferService::QueueTransfer

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.cpp, строка 130 · function

```
void DeviceTransferService::QueueTransfer(BlobPtr blob,Device * target)
```

AST · строки 130–166

```
132 Вызывает check(IsInGameThread())
134 Объявляет — DeviceBufferRef buffer = blob->GetBufferRef();
135 Объявляет — CHashPtr hash = buffer->Hash();
138 Вызывает check(hash && hash->IsFinal())
139 Вызывает check(buffer->GetOwnerDevice() != target)
141 Объявляет — auto iter = Transfers.find(hash->Value());
144 Если (iter != Transfers.end())
148   Объявляет — TransferInfo& existingTransfer = iter->second;
149   Вызывает check(existingTransfer.TargetDevice == target)
151   Вызывает UE_LOGF(LogTransfer_Svc, Warning, "Buffer [Hash: %llu] has already been marked for transfer to device: %ls", hash->Value(), *target->Name())
153   Завершает вызов без значения
157 Объявляет — DeviceBufferRef existingBufferOnTarget = target->Find(hash->Value(), false);
158 Если (existingBufferOnTarget && existingBufferOnTarget->IsValid())
160   Вызывает UE_LOGF(LogTransfer_Svc, Warning, "Buffer [Hash: %llu] is already cached on the target device: %ls", hash->Value(), *target->Name())
161   Завершает вызов без значения
165 Записывает в Transfers[hash->Value()] значение TransferInfo { buffer->GetOwnerDevice(), blob, target, buffer->GetAccessInfo() }
```

<a id="sym-823207"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTransfer_Svc,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823208"></a>

## DeviceTransferService::DeviceTransferService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 33 · prototype

```
UE_API DeviceTransferService::DeviceTransferService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823199)

<a id="sym-823209"></a>

## DeviceTransferService::~DeviceTransferService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 34 · prototype

```
UE_API DeviceTransferService::~DeviceTransferService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823200)

<a id="sym-823210"></a>

## DeviceTransferService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 36 · prototype

```
UE_API AsyncJobResultPtr DeviceTransferService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823201)

<a id="sym-823211"></a>

## DeviceTransferService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 37 · prototype

```
UE_API void DeviceTransferService::Stop()
```

[Разбор связанной реализации](symbols-0824.md#sym-823204)

<a id="sym-823212"></a>

## DeviceTransferService::ShouldRunDuringBusyUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 38 · function

```
bool DeviceTransferService::ShouldRunDuringBusyUpdate() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-823213"></a>

## DeviceTransferService::QueueTransfer

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 40 · prototype

```
UE_API void DeviceTransferService::QueueTransfer(BlobPtr BlobObj,Device * TargetDevice)
```

[Разбор связанной реализации](symbols-0824.md#sym-823206)

<a id="sym-823214"></a>

## DeviceTransferService::AbortTransfer

Plugins/TextureGraph/Source/TextureGraphEngine/Job/DeviceTransferService.h, строка 41 · prototype

```
UE_API void DeviceTransferService::AbortTransfer(HashType HashValue)
```

[Разбор связанной реализации](symbols-0824.md#sym-823205)

<a id="sym-823215"></a>

## HistogramService::HistogramService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 9 · function

```
HistogramService::HistogramService()
```

AST · строки 9–11

```
9 Инициализирует — : IdleService(TEXT("Histogram"))
10 Пустое тело функции.
```

<a id="sym-823216"></a>

## HistogramService::~HistogramService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 13 · function

```
HistogramService::~HistogramService()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-823217"></a>

## HistogramService::AddHistogramJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 17 · function

```
void HistogramService::AddHistogramJob(MixUpdateCyclePtr Cycle,JobUPtr JobToAdd,int32 TargetID,UMixInterface * Mix)
```

AST · строки 17–21

```
19 Вызывает check(Cycle)
20 Вызывает Cycle->AddJob(TargetID, std::move(JobToAdd))
```

<a id="sym-823218"></a>

## HistogramService::GetOrCreateNewBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 23 · function

```
JobBatchPtr HistogramService::GetOrCreateNewBatch(UMixInterface * Mix)
```

AST · строки 23–39

```
25 Вызывает check(IsInGameThread())
26 Вызывает check(Mix)
28 Если (!Batch)
30   Объявляет — FInvalidationDetails Details(Mix);
31   Вызывает Details.All()
32   Записывает в Batch значение JobBatch::Create(Details)
33   Записывает в Batch->IsIdle() значение true
34   Объявляет — SceneTargetUpdatePtr Target = std::make_shared<MixTargetUpdate>(Mix, 0);
35   Вызывает Batch->GetCycle()->AddTarget(Target)
38 Возвращает Batch
```

<a id="sym-823219"></a>

## HistogramService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 41 · function

```
AsyncJobResultPtr HistogramService::Tick()
```

AST · строки 41–69

```
43 Вызывает check(IsInGameThread())
45 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Svc_Histogram::Tick")
47 Если (Batch)
49   Объявляет — auto LastBatch = Batch;
50   Записывает в Batch значение nullptr
53   Вызывает LastBatch->SetCaptureRenderDoc(bCaptureNextBatch)
54   Записывает в bCaptureNextBatch значение false
56   Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchAdded(LastBatch)
58   Возвращает LastBatch->Exec([=](JobBatch*) /// Instead of passing it as an argument, JobBatch should be a return type; this is to keep it from cyclic dependancy { TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchJobsDone(LastBatch); }) .then([this, LastBatch]() { TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchDone(LastBatch); // notify observer return std::make_shared<JobResult>(); })
68 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-823220"></a>

## HistogramService::Tick::__anon74aa0c6a0102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 59 · function

```
HistogramService::Tick::__anon74aa0c6a0102(JobBatch*)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [=]
60 Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchJobsDone(LastBatch)
```

<a id="sym-823221"></a>

## HistogramService::Tick::__anon74aa0c6a0202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 63 · function

```
HistogramService::Tick::__anon74aa0c6a0202()
```

Лямбда AST · строки 63–66

```
62 Захват лямбды — [this, LastBatch]
64 Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchDone(LastBatch)
65 Возвращает std::make_shared<JobResult>()
```

<a id="sym-823222"></a>

## HistogramService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 71 · function

```
void HistogramService::Stop()
```

AST · строки 71–75

```
73 Вызывает check(IsInGameThread())
74 Записывает в Batch значение nullptr
```

<a id="sym-823223"></a>

## HistogramService::CaptureNextBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.cpp, строка 78 · function

```
void HistogramService::CaptureNextBatch()
```

Выполняет присваивание bCaptureNextBatch из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в bCaptureNextBatch значение true
```

<a id="sym-823224"></a>

## HistogramService::HistogramService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 24 · prototype

```
UE_API HistogramService::HistogramService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823215)

<a id="sym-823225"></a>

## HistogramService::~HistogramService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 25 · prototype

```
UE_API HistogramService::~HistogramService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823216)

<a id="sym-823226"></a>

## HistogramService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 27 · prototype

```
UE_API AsyncJobResultPtr HistogramService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823219)

<a id="sym-823227"></a>

## HistogramService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 28 · prototype

```
UE_API void HistogramService::Stop()
```

[Разбор связанной реализации](symbols-0824.md#sym-823222)

<a id="sym-823228"></a>

## HistogramService::AddHistogramJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 30 · prototype

```
UE_API void HistogramService::AddHistogramJob(MixUpdateCyclePtr Cycle,JobUPtr JobToAdd,int32 TargetID,UMixInterface * Mix)
```

[Разбор связанной реализации](symbols-0824.md#sym-823217)

<a id="sym-823229"></a>

## HistogramService::GetOrCreateNewBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 31 · prototype

```
UE_API JobBatchPtr HistogramService::GetOrCreateNewBatch(UMixInterface * mix)
```

[Разбор связанной реализации](symbols-0824.md#sym-823218)

<a id="sym-823230"></a>

## HistogramService::CaptureNextBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/HistogramService.h, строка 33 · prototype

```
UE_API void HistogramService::CaptureNextBatch()
```

[Разбор связанной реализации](symbols-0824.md#sym-823223)

<a id="sym-823231"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.cpp, строка 4 · prototype

```
DEFINE_LOG_CATEGORY(LogIdle_Svc)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823232"></a>

## IdleService::UpdateStats

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.cpp, строка 6 · function

```
void IdleService::UpdateStats(double StartTime,double EndTime,bool DidOffendTimeLimit)
```

AST · строки 6–18

```
8 Объявляет — FScopeLock Lock(&StatsMutex);
10 Записывает в StatsData.LastTick значение EndTime
11 Записывает в StatsData.LastTickDuration значение EndTime - StartTime
12 Обновляет StatsData.TotalTickDuration операцией += с StatsData.LastTickDuration
13 Операция — StatsData.NumTicks++
14 Записывает в StatsData.AverageTickDuration значение StatsData.TotalTickDuration / (double)StatsData.NumTicks
16 Если (DidOffendTimeLimit)
17   Операция — StatsData.NumTimeLimitOffenses++
```

<a id="sym-823233"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIdle_Svc,Log,Verbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823234"></a>

## IdleService::IdleService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 31 · function

```
IdleService::IdleService(const FString & InName)
```

AST · строки 31–31

```
31 Инициализирует — : Name(InName)
31 Пустое тело функции.
```

<a id="sym-823235"></a>

## IdleService::~IdleService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 32 · prototype

```
IdleService::~IdleService()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823236"></a>

## IdleService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 33 · prototype

```
AsyncJobResultPtr IdleService::Tick()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-823237"></a>

## IdleService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 34 · prototype

```
void IdleService::Stop()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-823238"></a>

## IdleService::ShouldRunDuringBusyUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 35 · function

```
bool IdleService::ShouldRunDuringBusyUpdate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-823239"></a>

## IdleService::UpdateStats

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 37 · prototype

```
UE_API void IdleService::UpdateStats(double StartTime,double EndTime,bool DidOffendTimeLimit)
```

[Разбор связанной реализации](symbols-0824.md#sym-823232)

<a id="sym-823240"></a>

## IdleService::GetStats

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 42 · function

```
const Stats & IdleService::GetStats() const
```

Границы Ctags · строки 42–42

```
42 Возвращает StatsData
```

<a id="sym-823241"></a>

## IdleService::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Job/IdleService.h, строка 43 · function

```
const FString & IdleService::GetName() const
```

Границы Ctags · строки 43–43

```
43 Возвращает Name
```

<a id="sym-823242"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogJob)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823243"></a>

## JobResult::~JobResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 29 · function

```
JobResult::~JobResult()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-823244"></a>

## Job::Job

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 34 · function

```
Job::Job(int32 InTargetId,BlobTransformPtr InTransform,UObject * InErrorOwner,uint16 InPriority,uint64 InId)
```

AST · строки 34–44

```
35 Инициализирует — : DeviceNativeTask(InPriority, InTransform ? InTransform->GetName() : TEXT("")) , MixObj(nullptr) , Id(InId) , Transform(InTransform) , ErrorOwner(InErrorOwner) , TileResults(0, 0) , TargetId(InTargetId) , TileInvalidationMatrix(0, 0)
43 Пустое тело функции.
```

<a id="sym-823245"></a>

## Job::Job

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 46 · function

```
Job::Job(UMixInterface * InMix,int32 InTargetId,BlobTransformPtr Transform,UObject * InErrorOwner,uint16 priority,uint64 id)
```

AST · строки 46–51

```
47 Инициализирует — : Job(InTargetId, Transform, InErrorOwner, priority, id)
49 Вызывает check(InMix)
50 Записывает в MixObj значение InMix
```

<a id="sym-823246"></a>

## Job::~Job

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 53 · function

```
Job::~Job()
```

AST · строки 53–57

```
55 Вызывает check(IsInGameThread())
56 Вызывает Args.Empty()
```

<a id="sym-823247"></a>

## Job::BindArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 59 · function

```
AsyncJobArgResultPtr Job::BindArgs(JobRunInfo InRunInfo,BlobTransformPtr TransformObj,int32 RowId,int32 ColId)
```

AST · строки 59–81

```
61 Если (!Args.Num())
62   Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
64 Объявляет — std::vector<std::decay_t<AsyncJobArgResultPtr>, std::allocator<std::decay_t<AsyncJobArgResultPtr>>> Promises;
65 Вызывает Promises.reserve(Args.Num())
67 Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.Num(); ArgIndex++)
69   Объявляет — JobArgBindInfo ArgBindInfo = { this, InRunInfo.Batch, ArgIndex, RowId, ColId, InRunInfo.Dev, TransformObj, InRunInfo.Batch->GetCycle()->LODLevel() };
71   Если (!Args[ArgIndex]->Unbounded())
72     Вызывает Promises.emplace_back(std::forward<AsyncJobArgResultPtr>(Args[ArgIndex]->Bind(ArgBindInfo)))
73   Иначе
74     Вызывает Promises.emplace_back(std::forward<AsyncJobArgResultPtr>(cti::make_ready_continuable(std::make_shared<JobArgResult>())))
77 Возвращает cti::when_all(Promises.begin(), Promises.end()).then([this](std::vector<JobArgResultPtr> results) mutable { return std::make_shared<JobArgResult>(); })
```

<a id="sym-823248"></a>

## Job::BindArgs::__anon29c790460102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 78 · function

```
Job::BindArgs::__anon29c790460102(std::vector<JobArgResultPtr> results)
```

Лямбда AST · строки 78–80

```
77 Захват лямбды — [this]
79 Возвращает std::make_shared<JobArgResult>()
```

<a id="sym-823249"></a>

## Job::UnbindArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 83 · function

```
AsyncJobArgResultPtr Job::UnbindArgs(JobRunInfo InRunInfo,BlobTransformPtr TransformObj,int32 RowId,int32 ColId)
```

AST · строки 83–105

```
85 Если (!Args.Num())
86   Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
88 Объявляет — std::vector<std::decay_t<AsyncJobArgResultPtr>, std::allocator<std::decay_t<AsyncJobArgResultPtr>>> Promises;
89 Вызывает Promises.reserve(Args.Num())
91 Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.Num(); ArgIndex++)
93   Объявляет — JobArgBindInfo ArgBindInfo = { this, InRunInfo.Batch, ArgIndex, RowId, ColId, InRunInfo.Dev, TransformObj, InRunInfo.Batch->GetCycle()->LODLevel() };
95   Если (!Args[ArgIndex]->Unbounded())
96     Вызывает Promises.emplace_back(std::forward<AsyncJobArgResultPtr>(Args[ArgIndex]->Unbind(ArgBindInfo)))
97   Иначе
98     Вызывает Promises.emplace_back(std::forward<AsyncJobArgResultPtr>(cti::make_ready_continuable(std::make_shared<JobArgResult>())))
101 Возвращает cti::when_all(Promises.begin(), Promises.end()).then([this](std::vector<JobArgResultPtr> results) mutable { return std::make_shared<JobArgResult>(); })
```

<a id="sym-823250"></a>

## Job::UnbindArgs::__anon29c790460202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 102 · function

```
Job::UnbindArgs::__anon29c790460202(std::vector<JobArgResultPtr> results)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Возвращает std::make_shared<JobArgResult>()
```

<a id="sym-823251"></a>

## Job::Bind_Or_Unbind_All_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 107 · function

```
AsyncInt Job::Bind_Or_Unbind_All_Generic(JobRunInfo InRunInfo,Bind_Unbind_Func BFunc)
```

AST с фрагментами · строки 107–157

```
109 Если (CanHandleTiles() && Transform->GeneratesData())
111   Вызывает check(InRunInfo.Cycle->GetTarget(TargetId))
113   Объявляет — std::vector<AsyncJobArgResultPtr> Promises;
115   Цикл — for (size_t RowId = 0; RowId < TileInvalidationMatrix.Rows(); RowId++)
117     Цикл — for (size_t ColId = 0; ColId < TileInvalidationMatrix.Rows(); ColId++)
119       Если (TileInvalidationMatrix[RowId][ColId])
121         Вызывает Promises.push_back(BFunc(InRunInfo, TileResults[RowId][ColId]->Transform, RowId, ColId))
126   Если (!Promises.empty())
128     Объявляет — auto FinalPromise(cti::when_all(Promises.begin(), Promises.end()));
129     Объявляет — size_t Count = Promises.size();
131     Возвращает cti::make_continuable<int32>([this, Count, FWD_PROMISE(FinalPromise), This = this](auto&& promise) mutable { /// Treat as a universal reference and change to l-value so that we can call .then(...) function (std::forward<decltype(FinalPromise)>(FinalPromise)).then([this, Count, FWD_PROMISE(promise), This](std::vector<JobArgResultPtr> results) mutable { UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (multiple): %llu.%ls", This->RunInfo.Batch->BatchId, *This->Transform->GetName()); promise.set_value((int32)Count); }); })
142 Иначе
144   Возвращает cti::make_continuable<int32>([this, BFunc, This = this](auto&& promise) { BFunc(RunInfo, Transform, -1, -1).then([this, FWD_PROMISE(promise), This](JobArgResultPtr) mutable { UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (single): %llu.%ls", This->RunInfo.Batch->BatchId, *This->Transform->GetName()); promise.set_value(1); }); })
154 Вызывает UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (none): %llu.%ls", InRunInfo.Batch->BatchId, *Transform->GetName())
156 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-823252"></a>

## Job::Bind_Or_Unbind_All_Generic::__anon29c790460302

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 132 · function

```
Job::Bind_Or_Unbind_All_Generic::__anon29c790460302(auto&& promise)
```

Тело лямбды с фрагментами · строки 132–139

```
134 Фрагмент с неоднозначным синтаксисом — (std::forward<decltype(FinalPromise)>(FinalPromise)).then([this, Count, FWD_PROMISE(promise), This](std::vector<JobArgResultPtr> results) mutable
136 Вызывает UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (multiple): %llu.%ls", This->RunInfo.Batch->BatchId, *This->Transform->GetName())
137 Вызывает promise.set_value((int32)Count)
138 Фрагмент с неоднозначным синтаксисом — )
138 Операция — ;
```

<a id="sym-823253"></a>

## Job::Bind_Or_Unbind_All_Generic::__anon29c790460302::__anon29c790460402

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 135 · function

```
Job::Bind_Or_Unbind_All_Generic::__anon29c790460302::__anon29c790460402(std::vector<JobArgResultPtr> results)
```

Тело лямбды · строки 135–138

```
136 Вызывает UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (multiple): %llu.%ls", This->RunInfo.Batch->BatchId, *This->Transform->GetName())
137 Вызывает promise.set_value((int32)Count)
```

<a id="sym-823254"></a>

## Job::Bind_Or_Unbind_All_Generic::__anon29c790460502

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 145 · function

```
Job::Bind_Or_Unbind_All_Generic::__anon29c790460502(auto&& promise)
```

Лямбда AST с фрагментами · строки 145–151

```
144 Захват лямбды — [this, BFunc, This = this]
146 Вызывает BFunc(RunInfo, Transform, -1, -1).then([this, FWD_PROMISE(promise), This](JobArgResultPtr) mutable { UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (single): %llu.%ls", This->RunInfo.Batch->BatchId, *This->Transform->GetName()); promise.set_value(1); })
```

<a id="sym-823255"></a>

## Job::Bind_Or_Unbind_All_Generic::__anon29c790460502::__anon29c790460602

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 147 · function

```
Job::Bind_Or_Unbind_All_Generic::__anon29c790460502::__anon29c790460602(JobArgResultPtr)
```

Лямбда AST · строки 147–150

```
146 Захват лямбды — [this, FWD_PROMISE
148 Вызывает UE_LOGF(LogJob, VeryVerbose, "Returning bind/unbind promise (single): %llu.%ls", This->RunInfo.Batch->BatchId, *This->Transform->GetName())
149 Вызывает promise.set_value(1)
```

<a id="sym-823256"></a>

## Job::BindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 159 · function

```
AsyncInt Job::BindArgs_All(JobRunInfo InRunInfo)
```

AST · строки 159–164

```
161 Объявляет — using namespace std::placeholders;
162 Объявляет — Bind_Unbind_Func BFunc = std::bind(&Job::BindArgs, this, _1, _2, _3, _4);
163 Возвращает Bind_Or_Unbind_All_Generic(InRunInfo, BFunc)
```

<a id="sym-823257"></a>

## Job::UnbindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 166 · function

```
AsyncInt Job::UnbindArgs_All(JobRunInfo InRunInfo)
```

AST · строки 166–171

```
168 Объявляет — using namespace std::placeholders;
169 Объявляет — Bind_Unbind_Func BFunc = std::bind(&Job::UnbindArgs, this, _1, _2, _3, _4);
170 Возвращает Bind_Or_Unbind_All_Generic(InRunInfo, BFunc)
```

<a id="sym-823258"></a>

## Job::SetArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 175 · function

```
Job * Job::SetArgs(const TArray<JobArgPtr> & NewArgs)
```

AST · строки 175–179

```
177 Записывает в Args значение NewArgs
178 Возвращает this
```

<a id="sym-823259"></a>

## Job::AddArg

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 181 · function

```
Job * Job::AddArg(JobArgPtr Arg)
```

AST · строки 181–185

```
183 Вызывает Args.Add(Arg)
184 Возвращает this
```

<a id="sym-823260"></a>

## Job::NumArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 187 · function

```
uint32_t Job::NumArgs() const
```

Возвращает результат Args.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Args.Num()
```

<a id="sym-823261"></a>

## Job::GetArg

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 192 · function

```
JobArgPtr Job::GetArg(uint32_t Index) const
```

Возвращает результат индексирования Args значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Args.

AST · строки 192–195

```
194 Возвращает Args[Index]
```

<a id="sym-823262"></a>

## Job::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 197 · function

```
CHashPtr Job::Hash() const
```

AST · строки 197–205

```
199 Если (HashValue || !Transform)
200   Возвращает HashValue
202 Записывает в HashValue значение TileHash(-1, -1)
204 Возвращает HashValue
```

<a id="sym-823263"></a>

## Job::CalcTileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 207 · function

```
CHashPtr Job::CalcTileHash(int32 RowId,int32 ColId) const
```

AST · строки 207–270

```
209 Объявляет — CHashPtrVec ArgHashes;
210 Вызывает ArgHashes.reserve(Args.Num() + 1)
212 Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.Num(); ArgIndex++)
214   Объявляет — JobArgPtr Arg = Args[ArgIndex];
216   Если (!Arg->IgnoreHash())
218     Объявляет — CHashPtr ArgHash;
220     Если (RowId >= 0 && ColId >= 0)
221       Записывает в ArgHash значение Arg->TileHash(RowId, ColId)
222     Иначе
223       Записывает в ArgHash значение Arg->Hash()
225     Если (!ArgHash)
226       Возвращает nullptr
228     Вызывает ArgHashes.push_back(ArgHash)
232 Вызывает ArgHashes.push_back(Transform->Hash())
239 Если (RowId < 0 && ColId < 0)
241   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(-1), true))
242   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(-1), true))
246 Объявляет — int32 LODLevel = 0;
248 Если (RunInfo.Cycle)
249   Записывает в LODLevel значение RunInfo.Cycle->LODLevel()
251 Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(LODLevel), true))
254 Если (Result || DesiredResultDesc)
256   Объявляет — BufferDescriptor ResultDesc = Result ? GetResultDesc() : *DesiredResultDesc;
257   Объявляет — int32 NumRows = MixObj->GetNumXTiles();
258   Объявляет — int32 NumCols = MixObj->GetNumYTiles();
260   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(ResultDesc.Width), true))
261   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(ResultDesc.Height), true))
262   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(ResultDesc.ItemsPerPoint), true))
263   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32((int32)ResultDesc.Format), true))
264   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32((int32)ResultDesc.bIsSRGB), true))
265   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(NumRows), true))
266   Вызывает ArgHashes.push_back(std::make_shared<CHash>(DataUtil::Hash_Int32(NumCols), true))
269 Возвращает CHash::ConstructFromSources(ArgHashes)
```

<a id="sym-823264"></a>

## Job::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 272 · function

```
CHashPtr Job::TileHash(int32 RowId,int32 ColId) const
```

AST · строки 272–277

```
274 Объявляет — CHashPtr Hash = CalcTileHash(RowId, ColId);
275 Вызывает check(Hash)
276 Возвращает TextureGraphEngine::GetBlobber()->AddGloballyUniqueHash(Hash)
```

<a id="sym-823265"></a>

## Job::GetCombinedDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 279 · function

```
BufferDescriptor Job::GetCombinedDesc(BufferDescriptor & ArgsDescCombined,size_t & Count) const
```

AST · строки 279–339

```
281 Объявляет — std::vector<BufferDescriptor> Descs;
282 Вызывает Descs.reserve(Args.Num() + 1)
284 Записывает в Count значение 0
286 Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.Num(); ArgIndex++)
288   Объявляет — JobArgPtr Arg = Args[ArgIndex];
289   Объявляет — const BufferDescriptor* ArgDesc = Arg->GetDescriptor();
291   Если (ArgDesc && !Arg->IgnoreDesc())
293     Вызывает Descs.push_back(*ArgDesc)
297 Объявляет — BufferDescriptor Desc;
299 Если (!Descs.empty())
301   Записывает в Count значение Descs.size()
302   Если (Descs.size() >= 2)
304     Записывает в Desc значение BufferDescriptor::Combine(Descs[0], Descs[1])
306     Цикл — for (size_t Index = 2; Index < Descs.size(); Index++)
308       Записывает в Desc значение BufferDescriptor::Combine(Desc, Descs[Index])
311   Иначе
312     Записывает в Desc значение Descs[0]
314 Иначе
316   Вызывает check(DesiredResultDesc)
317   Возвращает *DesiredResultDesc.get()
320 Записывает в ArgsDescCombined значение Desc
322 Если (DesiredResultDesc)
325   Записывает в Desc значение BufferDescriptor::CombineWithPreference(&Desc, DesiredResultDesc.get(), nullptr)
326   Записывает в Desc.Metadata значение DesiredResultDesc->Metadata
327   Записывает в Desc.Name значение DesiredResultDesc->Name
328   Операция — Count++
331 Если (Result)
333   Объявляет — const BufferDescriptor& ExistingDesc = Result->GetDescriptor();
334   Записывает в Desc.Name значение ExistingDesc.Name
335   Записывает в Desc.Metadata значение ExistingDesc.Metadata
338 Возвращает Desc
```

<a id="sym-823266"></a>

## Job::GetResultDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 341 · function

```
BufferDescriptor Job::GetResultDesc() const
```

AST · строки 341–349

```
343 Если (!Result)
344   Возвращает BufferDescriptor()
346 Объявляет — BufferDescriptor ResultDesc = Result->GetDescriptor();
347 Вызывает check(ResultDesc.Width > 0 && ResultDesc.Height > 0)
348 Возвращает ResultDesc
```

<a id="sym-823267"></a>

## Job::CheckDefaultArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 351 · function

```
bool Job::CheckDefaultArgs() const
```

AST · строки 351–362

```
353 Цикл — for (size_t ArgIndex = 0; ArgIndex < Args.Num(); ArgIndex++)
355   Объявляет — JobArgPtr Arg = Args[ArgIndex];
357   Если (!Arg->IgnoreHash() && !Arg->IsDefault())
358     Возвращает false
361 Возвращает true
```

<a id="sym-823268"></a>

## Job::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 364 · function

```
bool Job::CanHandleTiles() const
```

AST · строки 364–379

```
366 Если (!bIsTiled)
367   Возвращает false
369 Если (!Transform->CanHandleTiles() || !Transform->GeneratesData())
370   Возвращает false
372 Перебор — for (JobArgPtr Arg : Args)
374   Если (Arg->ForceNonTiledTransform())
375     Возвращает false
378 Возвращает true
```

<a id="sym-823269"></a>

## Job::SetTileResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 381 · function

```
void Job::SetTileResult(int32 RowId,int32 ColId,JobResultPtr TileResult)
```

AST · строки 381–389

```
383 Вызывает check(TileResult->HashValue)
385 Если (RowId >= 0 && ColId >= 0)
386   Записывает в TileResults[RowId][ColId] значение TileResult
387 Иначе
388   Записывает в FinalJobResult значение TileResult
```

<a id="sym-823270"></a>

## Job::CheckCached

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 391 · function

```
bool Job::CheckCached()
```

AST · строки 391–423

```
393 Объявляет — CHashPtr TempHash = Hash();
395 Если (!TempHash)
396   Возвращает false
398 Объявляет — TiledBlobRef ExistingResult = TextureGraphEngine::GetBlobber()->FindTiled(Hash()->Value());
399 Если (ExistingResult)
401   Вызывает check(ExistingResult->IsTiled())
402   Объявляет — BufferDescriptor Desc = ExistingResult->GetDescriptor();
403   Записывает в Desc.bIsTransient значение IsDiscard()
405   Если (!ResultOrg)
406     Записывает в ResultOrg значение std::make_shared<TiledBlob_Promise>(Desc, ExistingResult->Rows(), ExistingResult->Cols(), ExistingResult->Hash())
408   Вызывает ExistingResult->OnFinalise().then([ResultOrg = this->ResultOrg, ExistingResult]() mutable { //check(ExistingResult->IsFinalised()); ResultOrg->FinaliseFrom(ExistingResult.get()); })
414   Записывает в Result значение TiledBlobRef(std::static_pointer_cast<TiledBlob>(ResultOrg), true, false)
415   Записывает в FinalJobResult значение std::make_shared<JobResult>(GetResultRef(), nullptr)
417   Записывает в bIsCulled значение true
419   Возвращает true
422 Возвращает false
```

<a id="sym-823271"></a>

## Job::CheckCached::__anon29c790460702

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 409 · function

```
Job::CheckCached::__anon29c790460702()
```

Лямбда AST · строки 409–412

```
408 Захват лямбды — [ResultOrg = this->ResultOrg, ExistingResult]
411 Вызывает ResultOrg->FinaliseFrom(ExistingResult.get())
```

<a id="sym-823272"></a>

## Job::IsDiscard

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 425 · function

```
bool Job::IsDiscard() const
```

AST · строки 425–432

```
427 Объявляет — bool IsDiscardBatch = false;
428 Если (RunInfo.Batch)
429   Записывает в IsDiscardBatch значение RunInfo.Batch->GetCycle()->GetDetails().IsDiscard()
431 Возвращает IsDiscardBatch || (GetReplayCount() > 0)
```

<a id="sym-823273"></a>

## Job::InitResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 434 · function

```
TiledBlobPtr Job::InitResult(FString InNewName,const BufferDescriptor * InDesiredDesc,int32 NumTilesX,int32 NumTilesY)
```

AST · строки 434–539

```
436 Объявляет — size_t NumInputBlobs = 0;
437 Объявляет — BufferDescriptor ArgsDescCombined;
438 Объявляет — BufferDescriptor CombinedDesc;
439 Объявляет — BufferDescriptor ResultDesc;
441 Если (InDesiredDesc)
443   Записывает в DesiredResultDesc значение std::make_shared<BufferDescriptor>(*InDesiredDesc)
444   Записывает в CombinedDesc значение GetCombinedDesc(ArgsDescCombined, NumInputBlobs)
447 Если (!DesiredResultDesc || !DesiredResultDesc->IsFinal())
449   Записывает в ResultDesc значение CombinedDesc
451   Если (DesiredResultDesc && NumInputBlobs && DesiredResultDesc->IsLateBound())
452     Записывает в DesiredResultDesc->Format значение BufferFormat::Auto
454 Иначе
454   Если (DesiredResultDesc && DesiredResultDesc->IsFinal())
455     Записывает в ResultDesc значение *DesiredResultDesc
459 Записывает в DebugJobName значение InNewName
460 Объявляет — FString NewName = Transform->GetName();
462 Если (!InNewName.IsEmpty())
463   Записывает в NewName значение InNewName
465 Записывает в ResultDesc.bIsTransient значение IsDiscard()
466 Записывает в ResultDesc.Name значение NewName
468 Если (ResultDesc.Width < static_cast<uint32>(EResolution::Auto) || ResultDesc.Width > static_cast<uint32>(EResolution::Resolution8192))
469   Записывает в ResultDesc.Width значение static_cast<uint32>(EResolution::Auto)
471 Если (ResultDesc.Height < static_cast<uint32>(EResolution::Auto) || ResultDesc.Height > static_cast<uint32>(EResolution::Resolution8192))
472   Записывает в ResultDesc.Height значение static_cast<uint32>(EResolution::Auto)
475 Записывает в Name значение NewName
477 Вызывает check(!ResultDesc.Name.IsEmpty())
479 Если (ResultDesc.IsLateBound())
481   Возвращает InitLateBoundResult(NewName, ResultDesc, NumInputBlobs)
483 Иначе
483   Если (DesiredResultDesc && ArgsDescCombined.IsLateBound() && DesiredResultDesc->IsAutoSize() && ArgsDescCombined.IsAutoSize())
485     Записывает в ResultDesc.Format значение BufferFormat::LateBound
486     Возвращает InitLateBoundResult(NewName, ResultDesc, NumInputBlobs)
489 Объявляет — TargetTextureSetPtr& Target = MixObj->GetSettings()->Target(TargetId);
490 Если (ResultDesc.Width <= 0)
492   Если (ArgsDescCombined.Width <= 0)
494     Записывает в ResultDesc.Width значение Target->GetWidth()
496   Иначе
498     Записывает в ResultDesc.Width значение ArgsDescCombined.Width
502 Если (ResultDesc.Height <= 0)
504   Если (ArgsDescCombined.Height <= 0)
506     Записывает в ResultDesc.Height значение Target->GetHeight()
508   Иначе
510     Записывает в ResultDesc.Height значение ArgsDescCombined.Height
514 Если (!NumTilesX)
515   Записывает в NumTilesX значение MixObj->GetNumXTiles()
517 Если (!NumTilesY)
518   Записывает в NumTilesY значение MixObj->GetNumYTiles()
520 Вызывает check(NumTilesX > 0 && NumTilesY > 0)
522 Если (DesiredResultDesc)
523   Записывает в *DesiredResultDesc значение ResultDesc
526 Если (CheckCached())
527   Возвращает Result
529 Объявляет — CHashPtr BlobHash = Hash();
531 Вызывает check(!ResultOrg)
532 Записывает в ResultOrg значение std::make_shared<TiledBlob_Promise>(ResultDesc, NumTilesX, NumTilesY, BlobHash)
533 Записывает в Result значение TiledBlobRef(std::static_pointer_cast<TiledBlob>(ResultOrg), true, false)
535 Вызывает check(Result->GetDescriptor().Width >= Result->Rows())
536 Вызывает check(Result->GetDescriptor().Height >= Result->Cols())
538 Возвращает Result
```

<a id="sym-823274"></a>

## Job::InitLateBoundResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 541 · function

```
TiledBlobPtr Job::InitLateBoundResult(FString NewName,BufferDescriptor DesiredDesc,size_t NumInputBlobs)
```

AST · строки 541–564

```
544 Если (!NumInputBlobs && CheckCached())
546   Возвращает Result
549 Объявляет — BufferDescriptor Desc = DesiredDesc;
550 Записывает в Desc.Name значение NewName
551 Записывает в Desc.Format значение BufferFormat::LateBound
552 Записывает в Desc.bIsTransient значение IsDiscard()
554 Объявляет — CHashPtr TempHash = Hash();
555 Вызывает check(MixObj)
557 Объявляет — int32 NumTilesX = MixObj->GetNumXTiles();
558 Объявляет — int32 NumTilesY = MixObj->GetNumYTiles();
560 Записывает в ResultOrg значение std::make_shared<TiledBlob_Promise>(Desc, NumTilesX, NumTilesY, TempHash)
561 Записывает в Result значение TiledBlobRef(std::static_pointer_cast<TiledBlob>(ResultOrg), true, false)
563 Возвращает Result
```

<a id="sym-823275"></a>

## Job::FinaliseTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 566 · function

```
AsyncJobResultPtr Job::FinaliseTiles(JobRunInfo InRunInfo)
```

AST · строки 566–609

```
569 Объявляет — ResourceBindInfo ResBindInfo;
571 Объявляет — std::vector<std::decay_t<AsyncBufferResultPtr>, std::allocator<std::decay_t<AsyncBufferResultPtr>>> Promises;
573 Объявляет — bool bIsDiscard = RunInfo.Cycle->GetDetails().IsDiscard();
576 Объявляет — AsyncJobResultPtr FinalPromise = cti::make_ready_continuable(FinalJobResult);
577 Объявляет — double flushStartTime = Util::Time();
579 Вызывает check(Result->IsPromise())
580 Объявляет — TiledBlob_PromisePtr result = GetResultPromise();
582 Если (!bIsDiscard)
584   Если (CanHandleTiles())
586     Цикл — for (size_t RowId = 0; RowId < TileResults.Rows(); RowId++)
588       Цикл — for (size_t ColId = 0; ColId < TileResults.Rows(); ColId++)
590         Объявляет — JobResultPtr JobResult = TileResults[RowId][ColId];
591         Объявляет — auto BlobObj = JobResult->BlobObj.lock();
593         Если (BlobObj)
595           Вызывает UE_LOGF(LogJob, VeryVerbose, "FINISHED: %llu => %ls", JobResult->HashValue->Value(), *BlobObj->Name())
596           Вызывает result->SetTile(RowId, ColId, BlobObj)
603 Возвращает result->Finalise(false, 0) .then([this]() mutable { FinalJobResult = std::make_shared<JobResult>(GetResultRef(), nullptr); return FinalJobResult; })
```

<a id="sym-823276"></a>

## Job::FinaliseTiles::__anon29c790460802

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 605 · function

```
Job::FinaliseTiles::__anon29c790460802()
```

Лямбда AST · строки 605–608

```
604 Захват лямбды — [this]
606 Записывает в FinalJobResult значение std::make_shared<JobResult>(GetResultRef(), nullptr)
607 Возвращает FinalJobResult
```

<a id="sym-823277"></a>

## Job::CheckCulled

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 611 · function

```
bool Job::CheckCulled(JobRunInfo InRunInfo)
```

AST · строки 611–705

```
613 Вызывает check(IsInGameThread())
616 Если (FinalJobResult)
619   Вызывает check(bIsCulled)
620   Вызывает check(Result)
621   Возвращает true
626 Если (bIsCulled)
627   Возвращает true
629 Если (!CanHandleTiles())
630   Возвращает false
633 Если (!Result || Result->IsLateBound())
634   Возвращает false
639 Вызывает check(Result->IsPromise())
640 Объявляет — TiledBlob_PromisePtr ResultPromise = GetResultPromise();
641 Объявляет — size_t NumRows = ResultPromise->Rows();
642 Объявляет — size_t NumCols = ResultPromise->Cols();
643 Объявляет — BlobPtrTiles Tiles(NumRows, NumCols);
644 Объявляет — std::vector<AsyncBlobResultPtr> Promises;
646 Цикл — for (size_t RowId = 0; RowId < ResultPromise->Rows(); RowId++)
648   Цикл — for (size_t ColId = 0; ColId < ResultPromise->Cols(); ColId++)
651     Перебор — for (const JobArgPtr& Arg : Args)
653       Если (Arg->IsLateBound(RowId, ColId))
654         Возвращает false
657     Объявляет — CHashPtr ResultTileHash = TileHash(RowId, ColId);
658     Объявляет — BlobRef TileBlob = TextureGraphEngine::GetBlobber()->FindSingle(ResultTileHash->Value());
661     Если (!TileBlob)
662       Возвращает false
664     Если (!TileBlob->IsFinalised())
665       Вызывает Promises.emplace_back(TileBlob->OnFinalise())
667     Вызывает UE_LOGF(LogJob, VeryVerbose, "[Job - %ls] matched tile: %d, %d", *GetName(), (int32)RowId, (int32)ColId)
669     Записывает в Tiles[RowId][ColId] значение TileBlob
674 Вызывает ResultPromise->SetTiles(Tiles)
676 Если (!Promises.empty())
678   Вызывает cti::when_all(Promises.begin(), Promises.end()).then([Result = this->Result]() mutable { /// Finalise the result if it hasn't been finalised yet if (Result && !Result->IsFinalised()) Result->Finalise(true, 0); })
685 Иначе
688   Если (Result && !Result->IsFinalised())
689     Вызывает Result->Finalise(true, 0)
692 Вызывает UE_LOGF(LogJob, Verbose, "[Job - %ls] All tiles found. Marking as culled!", *GetName())
694 Записывает в bIsCulled значение true
698 Вызывает BeginNative(InRunInfo)
699 Вызывает EndNative()
702 Вызывает SetPromise(0)
704 Возвращает bIsCulled
```

<a id="sym-823278"></a>

## Job::CheckCulled::__anon29c790460902

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 679 · function

```
Job::CheckCulled::__anon29c790460902()
```

Лямбда AST · строки 679–683

```
678 Захват лямбды — [Result = this->Result]
681 Если (Result && !Result->IsFinalised())
682   Вызывает Result->Finalise(true, 0)
```

<a id="sym-823279"></a>

## Job::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 707 · function

```
AsyncPrepareResult Job::PrepareTargets(JobBatch * Batch)
```

AST с фрагментами · строки 707–885

```
709 Вызывает check(IsInGameThread())
711 Записывает в Stats.TargetPrepStartTime значение Stats.TargetPrepEndTime = Util::Time()
712 Записывает в Stats.TargetPrepWaitStartTime значение Stats.TargetPrepWaitEndTime = Util::Time()
714 Вызывает SCOPE_CYCLE_COUNTER(STAT_Job_PrepareTargets)
716 Если (Transform->NumTargetDevices() > 1)
717   Возвращает cti::make_ready_continuable(0)
721 Если (FinalJobResult || bIsCulled)
722   Возвращает cti::make_ready_continuable(0)
724 Записывает в FinalJobResult значение std::make_shared<JobResult>(GetResultRef(), Hash())
725 Записывает в FinalJobResult->Transform значение Transform
727 Если (!Transform->GeneratesData())
728   Возвращает cti::make_ready_continuable(0)
730 Объявляет — Device* TargetDevice = Transform->TargetDevice(0);
731 Объявляет — ResourceBindInfo BindInfo;
732 Записывает в BindInfo.bWriteTarget значение true
733 Записывает в BindInfo.Dev значение TargetDevice
736 Если (Result && (!Result->GetDescriptor().IsValid() || Result->GetDescriptor().IsLateBound()))
738   Объявляет — size_t Count = 0;
739   Объявляет — BufferDescriptor ArgDescCombined;
740   Объявляет — BufferDescriptor CombinedDesc = GetCombinedDesc(ArgDescCombined, Count);
741   Вызывает check(Count > 0)
742   Вызывает check(!ArgDescCombined.IsLateBound())
743   Вызывает check(!CombinedDesc.IsAutoSize() && !ArgDescCombined.IsAutoSize())
744   Вызывает Result->ResolveLateBound(CombinedDesc)
747 Вызывает check(!Result || Result->GetDescriptor().IsValid())
748 Вызывает check(Result->IsPromise())
750 Объявляет — TiledBlob_PromisePtr ResultPromise = GetResultPromise();
754 Объявляет — const BufferDescriptor& ResultDesc = ResultPromise->GetDescriptor();
755 Объявляет — BufferDescriptor ResultTileDesc = ResultDesc;
756 Объявляет — bool bIsPersistent = false;
757 Объявляет — DeviceTransferChain TransferChain;
759 Если (ResultPromise->GetBufferRef())
761   Записывает в TransferChain значение ResultPromise->GetBufferRef()->GetDeviceTransferChain(&bIsPersistent)
764 Записывает в ResultTileDesc.Width значение ResultPromise->GetWidth() / ResultPromise->Rows()
765 Записывает в ResultTileDesc.Height значение ResultPromise->GetHeight() / ResultPromise->Cols()
767 Вызывает check(ResultTileDesc.Width > 0 && ResultTileDesc.Height > 0)
773 Объявляет — bool bCanHandleTiles = CanHandleTiles();
775 Объявляет — std::vector<std::decay_t<AsyncPrepareResult>, std::allocator<std::decay_t<AsyncPrepareResult>>> Promises;
777 Если (bCanHandleTiles)
779   Записывает в ResultPromise->TiledTarget() значение true
781 Иначе
783   Записывает в ResultPromise->TiledTarget() значение false
784   Если (!ResultPromise->IsSingleBlob())
785     Вызывает Promises.push_back(ResultPromise->PrepareForWrite(BindInfo))
790 Вызывает TileResults.Resize(ResultPromise->Rows(), ResultPromise->Cols())
791 Вызывает TileInvalidationMatrix.Resize(ResultPromise->Rows(), ResultPromise->Cols())
793 Объявляет — bool bIsDiscard = IsDiscard();
794 Объявляет — std::unordered_map<HashType, BlobRef> DuplicatesThisJob;
796 Цикл — for (size_t RowId = 0; RowId < ResultPromise->Rows(); RowId++)
798   Цикл — for (size_t ColId = 0; ColId < ResultPromise->Cols(); ColId++)
800     Объявляет — CHashPtr ResultTileHash = bCanHandleTiles ? TileHash(RowId, ColId) : TileHash(-1, -1);
801     Объявляет — BlobRef TileBlob = !(Batch->IsNoCache() || bIsNoCache) ? TextureGraphEngine::GetBlobber()->FindSingle(ResultTileHash->Value()) : BlobRef();
803     Если (!TileBlob && DuplicatesThisJob.size())
805       Объявляет — auto iter = DuplicatesThisJob.find(ResultTileHash->Value());
807       Если (iter != DuplicatesThisJob.end())
808         Записывает в TileBlob значение iter->second
811     Если (!TileBlob || !bCanHandleTiles)
813       Объявляет — CHashPtr TileHashCopy;
814       Записывает в ResultTileDesc.Name значение TextureHelper::CreateTileName(ResultDesc.Name, RowId, ColId)
815       Записывает в ResultTileDesc.bIsTransient значение bIsDiscard
817       Записывает в TileHashCopy значение std::make_shared<CHash>(ResultTileHash)
819       Объявляет — DeviceBufferRef TileBuffer = TargetDevice->Create(ResultTileDesc, TileHashCopy);
821       Объявляет — BlobPtr TileBlobNew = std::make_shared<Blob>(TileBuffer);
822       Вызывает TileBlobNew->GetBufferRef()->SetDeviceTransferChain(TransferChain, bIsPersistent)
823       Вызывает Promises.push_back(TileBlobNew->PrepareForWrite(BindInfo))
825       Вызывает check(TileBlobNew->GetWidth() > 0 && TileBlobNew->GetHeight() > 0)
827       Записывает в TileInvalidationMatrix[RowId][ColId] значение true
829       Объявляет — BlobCacheOptions CacheOpt;
830       Записывает в CacheOpt.Discard значение bIsDiscard
831       Записывает в CacheOpt.NoCacheBatch значение Batch->IsNoCache()
833       Записывает в TileBlob значение TextureGraphEngine::GetBlobber()->AddResult(TileHashCopy, TileBlobNew, CacheOpt)
835     Иначе
837       Вызывает UE_LOGF(LogJob, VeryVerbose, "Transform: %ls (Tile: %d, %d) => %ls", *Transform->GetName(), (int32)RowId, (int32)ColId, *TileBlob->Name())
838       Записывает в TileInvalidationMatrix[RowId][ColId] значение false
841     Если (bCanHandleTiles)
843       Объявляет — JobResultPtr TileResult = std::make_shared<JobResult>(TileBlob, ResultTileHash);
845       Если (TileInvalidationMatrix[RowId][ColId])
847         Объявляет — FString TransformCloneName = FString::Printf(TEXT("%s-%llu,%llu"), *Transform->GetName(), RowId, ColId);
848         Объявляет — BlobTransformPtr TransformClone = Transform->DuplicateInstance(TransformCloneName);
850         Если (TransformClone)
851           Записывает в TileResult->Transform значение TransformClone
853         Если (bIsDiscard)
854           Записывает в DuplicatesThisJob[ResultTileHash->Value()] значение TileBlob
857       Записывает в TileResults[RowId][ColId] значение TileResult
860     Вызывает ResultPromise->SetTile(RowId, ColId, TileBlob)
865 Если (bIsDiscard)
866   Вызывает Result->SetTransient()
868 Вызывает AddResultToBlobber()
870 Записывает в bIsNoCache значение false
871 Записывает в Stats.TargetPrepWaitEndTime значение Util::Time()
873 Если (!Promises.empty())
875   Записывает в Stats.TargetPrepWaitStartTime значение Util::Time()
877   Возвращает cti::when_all(Promises.begin(), Promises.end()) .then([=]() mutable { return 0; })
884 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-823280"></a>

## Job::PrepareTargets::__anon29c790460a02

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 879 · function

```
Job::PrepareTargets::__anon29c790460a02()
```

Лямбда AST · строки 879–881

```
878 Захват лямбды — [=]
880 Возвращает 0
```

<a id="sym-823281"></a>

## Job::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 887 · function

```
AsyncPrepareResult Job::PrepareResources(JobBatch * Batch)
```

AST с фрагментами · строки 887–908

```
889 Вызывает check(IsInGameThread())
891 Вызывает SCOPE_CYCLE_COUNTER(STAT_Job_PrepareResources)
892 Вызывает UE_LOGF(LogJob, VeryVerbose, "Preparing resources for job: %ls", *Transform->GetName())
895 Объявляет — TransformArgs TransArgs;
896 Записывает в TransArgs.Dev значение nullptr
897 Записывает в TransArgs.JobObj значение this
898 Записывает в TransArgs.TargetId значение TargetId
899 Записывает в TransArgs.Cycle значение Batch->GetCycle()
902 Вызывает UE_LOGF(LogJob, VeryVerbose, "Preparing resources for Transform: %ls", *Transform->GetName())
903 Возвращает Transform->PrepareResources(TransArgs) .then([this, Batch](int32) { return PrepareTargets(Batch); })
```

<a id="sym-823282"></a>

## Job::PrepareResources::__anon29c790460b02

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 905 · function

```
Job::PrepareResources::__anon29c790460b02(int32)
```

Лямбда AST · строки 905–907

```
904 Захват лямбды — [this, Batch]
906 Возвращает PrepareTargets(Batch)
```

<a id="sym-823283"></a>

## Job::RunTile

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 910 · function

```
AsyncJobResultPtr Job::RunTile(JobRunInfo InRunInfo,int32 RowId,int32 ColId)
```

AST · строки 910–946

```
912 Если (RowId >= 0 && ColId >= 0)
914   Если (!TileInvalidationMatrix[RowId][ColId])
915     Возвращает cti::make_ready_continuable(TileResults[RowId][ColId])
918 Объявляет — CHashPtr JobHash = FinalJobResult->HashValue;
919 Объявляет — BlobTransformPtr ResultTransform = FinalJobResult->Transform;
921 Если (RowId >= 0 && ColId >= 0)
923   Записывает в ResultTransform значение TileResults[RowId][ColId]->Transform
924   Записывает в JobHash значение TileResults[RowId][ColId]->HashValue
927 Вызывает check(ResultTransform)
929 Вызывает UE_LOGF(LogJob, VeryVerbose, "No cached results for hash: %llu [Recalculating ...]", JobHash->Value())
932 Вызывает ExecTransform(InRunInfo, ResultTransform, RowId, ColId, JobHash).apply(cti::transforms::wait())
934 Если (ResultTransform->GeneratesData() && CanHandleTiles())
936   Записывает в TileResults[RowId][ColId]->HashValue значение JobHash
937   Возвращает cti::make_ready_continuable(TileResults[RowId][ColId])
939 Иначе
941   Записывает в FinalJobResult значение std::make_shared<JobResult>(GetResultRef(), JobHash)
942   Записывает в FinalJobResult->Transform значение ResultTransform
945 Возвращает cti::make_ready_continuable(FinalJobResult)
```

<a id="sym-823284"></a>

## Job::ExecTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 948 · function

```
AsyncTransformResultPtr Job::ExecTransform(JobRunInfo InRunInfo,BlobTransformPtr TransformObj,int32 RowId,int32 ColId,CHashPtr JobHash)
```

AST · строки 948–984

```
950 Объявляет — TransformArgs TransArgs;
951 Записывает в TransArgs.Dev значение RunInfo.Dev
952 Записывает в TransArgs.JobObj значение this
953 Записывает в TransArgs.TargetId значение TargetId
954 Записывает в TransArgs.Cycle значение RunInfo.Cycle
955 Записывает в TransArgs.Mesh значение Mesh
957 Если (TransformObj->GeneratesData())
959   Записывает в TransArgs.Target значение GetResultRef()
961   Если (RowId >= 0 && ColId >= 0 && Result->TiledTarget())
963     Объявляет — BlobRef TileResult = Result->GetTile(RowId, ColId);
966     Вызывает check(TileResult)
969     Если (TileResult->IsFinalised())
970       Возвращает cti::make_ready_continuable(std::make_shared<TransformResult>())
972     Записывает в TransArgs.Target значение TileResult.get()
975     Объявляет — JobResultPtr TileJobResult = std::make_shared<JobResult>(TransArgs.Target, JobHash);
976     Записывает в TileJobResult->Transform значение TransformObj
977     Записывает в TileJobResult->BlobObj значение TileResult
979     Вызывает SetTileResult(RowId, ColId, TileJobResult)
983 Возвращает TransformObj->Exec(TransArgs)
```

<a id="sym-823285"></a>

## Job::RunSingle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 986 · function

```
AsyncJobResultPtr Job::RunSingle(JobRunInfo InRunInfo)
```

AST · строки 986–995

```
988 Вызывает check(!Result || (Result->GetBufferRef().IsValid() && !Result->GetBufferRef()->IsNull()))
990 Вызывает RunTile(InRunInfo, -1, -1).apply(cti::transforms::wait())
992 Записывает в Stats.EndRunTime значение Util::Time()
994 Возвращает cti::make_ready_continuable(FinalJobResult)
```

<a id="sym-823286"></a>

## Job::Run

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 997 · function

```
AsyncJobResultPtr Job::Run(JobRunInfo InRunInfo)
```

AST · строки 997–1074

```
1000 Вызывает check(Transform)
1001 Вызывает check(RunInfo.Dev)
1003 Объявляет — auto ResultBlob = Result;
1006 Вызывает check(ResultBlob || !Transform->GeneratesData())
1008 Вызывает UE_LOGF(LogJob, VeryVerbose, "Starting job: %llu.%d.%llu [Transform: %ls]", RunInfo.Batch->GetBatchId(), QueueId, Id, *Transform->GetName())
1010 Записывает в Stats.BeginRunTime значение Util::Time()
1013 Если (CanHandleTiles() && Transform->GeneratesData())
1016   Вызывает check(ResultBlob && ResultBlob->Rows() && ResultBlob->Cols())
1018   Вызывает check(RunInfo.Cycle)
1019   Вызывает check(RunInfo.Cycle->GetTarget(TargetId))
1021   Объявляет — const TileInvalidateMatrix& InvalidationMatrix = RunInfo.Cycle->GetTarget(TargetId)->GetInvalidationMatrix();
1023   Если (!InvalidationMatrix.Rows() || !InvalidationMatrix.Cols())
1024     Возвращает cti::make_ready_continuable(std::make_shared<JobResult>(GetResultRef(), nullptr))
1026   Объявляет — TileInvalidateMatrix LocalMatrix(Result->Rows(), Result->Cols());
1027   Если (LocalMatrix.Rows() == InvalidationMatrix.Rows() && LocalMatrix.Cols() == InvalidationMatrix.Cols())
1029     Записывает в LocalMatrix значение InvalidationMatrix
1031   Иначе
1033     Цикл — for (int32 RowId = 0; RowId < (int32)LocalMatrix.Rows(); RowId++)
1035       Цикл — for (int32 ColId = 0; ColId < (int32)LocalMatrix.Cols(); ColId++)
1037         Записывает в LocalMatrix(RowId, ColId) значение true
1042   Объявляет — std::vector<std::decay_t<AsyncJobResultPtr>, std::allocator<std::decay_t<AsyncJobResultPtr>>> Promises;
1043   Цикл — for (int32 RowId = 0; RowId < (int32)LocalMatrix.Rows(); RowId++)
1045     Цикл — for (int32 ColId = 0; ColId < (int32)LocalMatrix.Cols(); ColId++)
1047       Объявляет — int32 InvalidateThisTile = LocalMatrix[RowId][ColId];
1048       Если (InvalidateThisTile != 0)
1050         Вызывает Promises.reserve(1 + Promises.size())
1051         Вызывает Promises.emplace_back(std::forward<AsyncJobResultPtr>(RunTile(InRunInfo, RowId, ColId)))
1053       Иначе
1060   Если (!Promises.size())
1062     Записывает в Stats.EndRunTime значение Util::Time()
1063     Возвращает cti::make_ready_continuable(FinalJobResult)
1067   Вызывает cti::when_all(Promises.begin(), Promises.end()).apply(cti::transforms::wait())
1069   Записывает в Stats.EndRunTime значение Util::Time()
1070   Возвращает cti::make_ready_continuable(FinalJobResult)
1072 Иначе
1073   Возвращает RunSingle(RunInfo)
```

<a id="sym-823287"></a>

## Job::BeginNative

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1077 · function

```
AsyncInt Job::BeginNative(JobRunInfo InRunInfo)
```

AST · строки 1077–1093

```
1079 Записывает в RunInfo значение InRunInfo
1081 Вызывает UE_LOGF(LogJob, VeryVerbose, "Job::BeginNative: %llu.%llu.%ls", RunInfo.Batch->GetBatchId(), Id, *Transform->GetName())
1083 Записывает в Stats.BeginNativeTime значение Util::Time()
1085 Если (bIsCulled)
1086   Возвращает cti::make_ready_continuable(0)
1088 Возвращает PrepareResources(RunInfo.Batch) .then([this](int32 result) { return BindArgs_All(RunInfo); })
```

<a id="sym-823288"></a>

## Job::BeginNative::__anon29c790460c02

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1090 · function

```
Job::BeginNative::__anon29c790460c02(int32 result)
```

Лямбда AST · строки 1090–1092

```
1089 Захват лямбды — [this]
1091 Возвращает BindArgs_All(RunInfo)
```

<a id="sym-823289"></a>

## Job::MarkJobDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1095 · function

```
void Job::MarkJobDone()
```

AST · строки 1095–1110

```
1097 Записывает в Stats.EndNativeTime значение Util::Time()
1099 Вызывает check((!Result || Result->IsFinalised()) && (!ResultOrg || ResultOrg->IsFinalised()))
1100 Если (RunInfo.Batch)
1102   Вызывает RunInfo.Batch->OnJobDone(this, GetJobId())
1104   Вызывает UE_LOGF(LogJob, VeryVerbose, "Job::Done: %llu.%lld.%ls", RunInfo.Batch->GetBatchId(), GetJobId(), *Transform->GetName())
1107 Записывает в DeviceNativeTask::bIsDone значение true
1109 Вызывает Prev.clear()
```

<a id="sym-823290"></a>

## Job::AddResultToBlobber

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1112 · function

```
void Job::AddResultToBlobber()
```

AST · строки 1112–1141

```
1114 Если (ResultOrg && !IsCulled())
1117   Объявляет — auto TempHash = Hash();
1118   Вызывает check(TempHash->IsValid())
1121   Вызывает check(ResultOrg->Hash())
1123   Объявляет — auto ResultHash = ResultOrg->Hash();
1126   Объявляет — BlobCacheOptions CacheOpt;
1128   Записывает в CacheOpt.Discard значение IsDiscard()
1129   Записывает в CacheOpt.NoCacheBatch значение RunInfo.Batch->IsNoCache()
1132   Вызывает check(ResultOrg.get())
1134   Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
1135     Вызывает check(!TextureGraphEngine::Blobber()->IsBlobReferenced(ResultOrg.get()))
1138   Записывает в Result значение TextureGraphEngine::GetBlobber()->AddTiledResult(TempHash, ResultOrg, CacheOpt)
1139   Вызывает check(Result && Result->IsTiled())
```

<a id="sym-823291"></a>

## Job::EndNative

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1143 · function

```
AsyncJobResultPtr Job::EndNative()
```

AST · строки 1143–1165

```
1145 Записывает в Stats.EndNativeTime значение Util::Time()
1147 Вызывает AddResultToBlobber()
1150 Если (bIsCulled)
1151   Возвращает cti::make_ready_continuable(FinalJobResult)
1153 Возвращает UnbindArgs_All(RunInfo) .then([this](int32) { if (Result && !Result->IsFinalised()) return Result->Finalise(true, nullptr); return static_cast<AsyncBufferResultPtr>(cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>())); }) .then([this](BufferResultPtr) { MarkJobDone(); return FinalJobResult; })
```

<a id="sym-823292"></a>

## Job::EndNative::__anon29c790460d02

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1155 · function

```
Job::EndNative::__anon29c790460d02(int32)
```

Лямбда AST · строки 1155–1159

```
1154 Захват лямбды — [this]
1156 Если (Result && !Result->IsFinalised())
1157   Возвращает Result->Finalise(true, nullptr)
1158 Возвращает static_cast<AsyncBufferResultPtr>(cti::make_ready_continuable<BufferResultPtr>(std::make_shared<BufferResult>()))
```

<a id="sym-823293"></a>

## Job::EndNative::__anon29c790460e02

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1161 · function

```
Job::EndNative::__anon29c790460e02(BufferResultPtr)
```

Лямбда AST · строки 1161–1164

```
1160 Захват лямбды — [this]
1162 Вызывает MarkJobDone()
1163 Возвращает FinalJobResult
```

<a id="sym-823294"></a>

## Job::GetTargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1168 · function

```
Device * Job::GetTargetDevice() const
```

AST · строки 1168–1171

```
1170 Возвращает RunInfo.Dev ? RunInfo.Dev : Transform->TargetDevice(0)
```

<a id="sym-823295"></a>

## Job::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1173 · function

```
AsyncInt Job::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type ReturnThread)
```

AST · строки 1173–1178

```
1175 Вызывает UE_LOGF(LogJob, VeryVerbose, "PreExec::%ls", *Transform->GetName())
1177 Возвращает cti::make_ready_continuable(0)
```

<a id="sym-823296"></a>

## Job::GetDebugName

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1180 · function

```
FString Job::GetDebugName() const
```

AST с фрагментами · строки 1180–1183

```
1182 Возвращает FString::Printf(TEXT("%s [%" INT64_FMT ", %d, ID: %" INT64_FMT "]"), *GetName(), GetTaskId(), GetPriority(), Id)
```

<a id="sym-823297"></a>

## Job::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1185 · function

```
FString Job::GetName() const
```

AST · строки 1185–1190

```
1187 Если (!Name.IsEmpty())
1188   Возвращает Name
1189 Возвращает Transform->GetName()
```

<a id="sym-823298"></a>

## Job::DebugCompleteCheck

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1192 · function

```
bool Job::DebugCompleteCheck()
```

AST · строки 1192–1197

```
1194 Вызывает DeviceNativeTask::DebugCompleteCheck()
1195 Вызывает check(Stats.EndNativeTime >= Stats.BeginNativeTime)
1196 Возвращает true
```

<a id="sym-823299"></a>

## Job::GetRunTimings

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1199 · function

```
FString Job::GetRunTimings(double BatchStartTime) const
```

AST · строки 1199–1228

```
1201 Объявляет — float beginNativeTime = Stats.BeginNativeTime > 0 ? (float)Stats.BeginNativeTime - BatchStartTime : 0.0f;
1202 Объявляет — float endNativeTime = Stats.EndNativeTime > 0 ? (float)Stats.EndNativeTime - BatchStartTime : 0.0f;
1203 Объявляет — float nativeDelta = Stats.EndNativeTime > Stats.BeginNativeTime ? endNativeTime - beginNativeTime : 0.0f;
1204 Объявляет — float beginRunTime = Stats.BeginRunTime > 0 ? (float)Stats.BeginRunTime - BatchStartTime : 0.0f;
1205 Объявляет — float endRunTime = Stats.EndRunTime > 0 ? (float)Stats.EndRunTime - BatchStartTime : 0.0f;
1206 Объявляет — float runDelta = Stats.EndRunTime > Stats.BeginRunTime ? endRunTime - beginRunTime : 0.0f;
1208 Объявляет — FString main = FString::Printf(TEXT("Native: %0.2f - %0.2f [Diff: %0.2f], RunTime: %0.2f - %0.2f [Diff: %0.2f]"), beginNativeTime, endNativeTime, nativeDelta, beginRunTime, endRunTime, runDelta);
1211 Если (Stats.TargetPrepStartTime > 0)
1213   Объявляет — float targetPrepStartTime = Stats.TargetPrepStartTime > 0 ? (float)Stats.TargetPrepStartTime - BatchStartTime : 0.0f;
1214   Объявляет — float targetPrepEndTime = Stats.TargetPrepEndTime > 0 ? (float)Stats.TargetPrepEndTime - BatchStartTime : 0.0f;
1215   Объявляет — float targetPrepWaitStartTime = Stats.TargetPrepWaitStartTime > 0 ? (float)Stats.TargetPrepWaitStartTime - BatchStartTime : 0.0f;
1216   Объявляет — float targetPrepWaitEndTime = Stats.TargetPrepWaitEndTime > 0 ? (float)Stats.TargetPrepWaitEndTime - BatchStartTime : 0.0f;
1218   Объявляет — float prepTimeDelta = Stats.TargetPrepEndTime > Stats.TargetPrepStartTime ? targetPrepEndTime - targetPrepStartTime : 0.0f;
1219   Объявляет — float prepWaitTimeDelta = Stats.TargetPrepWaitEndTime > Stats.TargetPrepWaitStartTime ? targetPrepWaitEndTime - targetPrepWaitStartTime : 0.0f;
1221   Объявляет — FString suffix = FString::Printf(TEXT(", Prepare: %0.2f - %0.2f [Diff: %0.2f], Prepare-Wait: %0.2f - %0.2f [Diff: %0.2f]"), targetPrepStartTime, targetPrepEndTime, prepTimeDelta, targetPrepWaitStartTime, targetPrepWaitEndTime, prepWaitTimeDelta);
1224   Возвращает main + suffix
1227 Возвращает main
```

<a id="sym-823300"></a>

## Job::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1230 · function

```
int32 Job::Exec()
```

AST · строки 1230–1241

```
1232 Вызывает UE_LOGF(LogJob, VeryVerbose, "Exec::%ls", *Transform->GetName())
1234 Записывает в Stats.BeginNativeTime значение Util::Time()
1235 Вызывает Run(RunInfo).apply(cti::transforms::wait())
1236 Записывает в Stats.EndNativeTime значение Util::Time()
1238 Вызывает SetPromise(0)
1240 Возвращает 0
```

<a id="sym-823301"></a>

## Job::GetArgDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1243 · function

```
JobPtrVec Job::GetArgDependencies()
```

AST · строки 1243–1263

```
1245 Объявляет — JobPtrVec ArgDeps;
1248 Цикл — for (int32 ArgIndex = 0; ArgIndex < Args.Num(); ArgIndex++)
1250   Объявляет — JobArgPtr Arg = Args[ArgIndex];
1251   Объявляет — JobPtrW GeneratingJobW = Arg->GeneratingJob();
1253   Если (!GeneratingJobW.expired())
1255     Объявляет — JobPtr GeneratingJob = GeneratingJobW.lock();
1256     Объявляет — TiledBlobPtr generatingJobResult = GeneratingJob->GetResult();
1258     Вызывает ArgDeps.push_back(GeneratingJob)
1262 Возвращает ArgDeps
```

<a id="sym-823302"></a>

## Job::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1265 · function

```
void Job::GetDependencies(JobPtrVec & Prior,JobPtrVec & After,JobRunInfo InRunInfo)
```

AST · строки 1265–1326

```
1267 Записывает в RunInfo значение InRunInfo
1269 Если (bIsCulled)
1270   Завершает вызов без значения
1272 Объявляет — JobPtrVec ArgDeps = GetArgDependencies();
1274 Объявляет — JobRunInfo RunInfoCopy = RunInfo;
1277 Объявляет — JobPtr ThisJob = RunInfo.ThisJob.lock();
1278 Вызывает check(ThisJob)
1280 Объявляет — JobPtr PrepareJob = T_PrepareResources::Create(RunInfo.Cycle, ThisJob);
1281 Записывает в RunInfoCopy.ThisJob значение PrepareJob
1282 Записывает в PrepareJob->RunInfo значение RunInfoCopy
1283 Записывает в PrepareJob->Generator значение ThisJob
1285 Объявляет — JobPtr FinaliseJob = T_FinaliseBlob::Create(RunInfo.Cycle, ThisJob);
1286 Записывает в RunInfoCopy.ThisJob значение FinaliseJob
1287 Записывает в FinaliseJob->RunInfo значение RunInfoCopy
1288 Записывает в FinaliseJob->Generator значение ThisJob
1290 Объявляет — JobRunInfo PrepareRunInfo = RunInfo;
1291 Записывает в PrepareRunInfo.Dev значение PrepareJob->GetTransform()->TargetDevice(0)
1292 Вызывает PrepareJob->GetDependencies(Prior, After, PrepareRunInfo)
1294 Объявляет — JobRunInfo AfterRunInfo = RunInfo;
1295 Записывает в AfterRunInfo.Dev значение FinaliseJob->GetTransform()->TargetDevice(0)
1296 Вызывает FinaliseJob->GetDependencies(Prior, After, AfterRunInfo)
1298 Вызывает JobsGeneratedPrior.push_back(PrepareJob)
1299 Вызывает JobsGeneratedAfter.push_back(FinaliseJob)
1303 Перебор — for (auto PrevJob : Prev)
1305   Если (!PrevJob->IsDone())
1306     Вызывает PrepareJob->AddPrev(Prev)
1309 Вызывает Prev.clear()
1311 Перебор — for (JobPtr ArgDep : ArgDeps)
1313   Если (!ArgDep->IsDone())
1315     Вызывает PrepareJob->AddPrev(std::static_pointer_cast<DeviceNativeTask>(ArgDep))
1319 Вызывает ThisJob->AddPrev(PrepareJob)
1322 Вызывает FinaliseJob->AddPrev(ThisJob)
1324 Записывает в Prior значение JobsGeneratedPrior
1325 Записывает в After значение JobsGeneratedAfter
```

<a id="sym-823303"></a>

## Job::PostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1328 · function

```
void Job::PostExec()
```

AST · строки 1328–1332

```
1330 Вызывает UE_LOGF(LogJob, VeryVerbose, "PostExec::%ls", *Transform->GetName())
1331 Вызывает DeviceNativeTask::PostExec()
```

<a id="sym-823304"></a>

## Job::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1334 · function

```
AsyncInt Job::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type ReturnThread)
```

AST · строки 1334–1340

```
1336 Записывает в ThreadId значение Util::GetCurrentThreadId()
1338 Объявляет — int32 RetVal = Exec();
1339 Возвращает cti::make_ready_continuable(RetVal)
```

<a id="sym-823305"></a>

## Job::GetExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1342 · function

```
ENamedThreads::Type Job::GetExecutionThread() const
```

Возвращает результат Transform->ExecutionThread без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1342–1345

```
1344 Возвращает Transform->ExecutionThread()
```

<a id="sym-823306"></a>

## Job::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1347 · function

```
bool Job::IsAsync() const
```

AST · строки 1347–1350

```
1349 Возвращает Transform->IsAsync() && DeviceNativeTask::IsAsync()
```

<a id="sym-823307"></a>

## Job::ResetForReplay

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1352 · function

```
void Job::ResetForReplay(bool noCache)
```

AST · строки 1352–1365

```
1354 Операция — ReplayCount++
1356 Записывает в bIsNoCache значение noCache
1357 Вызывает DeviceNativeTask::Reset()
1359 Если (Result)
1361   Вызывает check(Result->IsPromise())
1362   Объявляет — TiledBlob_PromisePtr ResultPromise = GetResultPromise();
1363   Вызывает ResultPromise->ResetForReplay()
```

<a id="sym-823308"></a>

## Job::GetTileInvalidation

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.cpp, строка 1367 · function

```
bool Job::GetTileInvalidation(int32 RowId,int32 ColId) const
```

AST · строки 1367–1378

```
1369 Если (RowId >= 0 && ColId >= 0)
1371   Вызывает check(RowId < (int32)TileInvalidationMatrix.Rows())
1372   Вызывает check(ColId < (int32)TileInvalidationMatrix.Cols())
1374   Возвращает TileInvalidationMatrix[RowId][ColId] != 0
1377 Возвращает TileInvalidationMatrix(0, 0) != 0
```

<a id="sym-823309"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 18 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogJob,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823310"></a>

## Job::BindArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 87 · prototype

```
UE_API AsyncJobArgResultPtr Job::BindArgs(JobRunInfo NewRunInfo,BlobTransformPtr TransformObj,int32 RowId,int32 ColId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823247)

Комментарий исходника

```
Binds/Unbinds args for individual tiles or the entire blob if its a non-tiled job
```

<a id="sym-823311"></a>

## Job::UnbindArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 88 · prototype

```
UE_API AsyncJobArgResultPtr Job::UnbindArgs(JobRunInfo NewRunInfo,BlobTransformPtr TransformObj,int32 RowId,int32 ColId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823249)

<a id="sym-823312"></a>

## Job::BindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 91 · prototype

```
UE_API AsyncInt Job::BindArgs_All(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823256)

Комментарий исходника

```
Binds/Unbinds args for all the tiles at once and returns a promise
```

<a id="sym-823313"></a>

## Job::UnbindArgs_All

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 92 · prototype

```
UE_API AsyncInt Job::UnbindArgs_All(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823257)

<a id="sym-823314"></a>

## Job::Bind_Or_Unbind_All_Generic

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 95 · prototype

```
UE_API AsyncInt Job::Bind_Or_Unbind_All_Generic(JobRunInfo NewRunInfo,Bind_Unbind_Func BFunc)
```

[Разбор связанной реализации](symbols-0824.md#sym-823251)

<a id="sym-823315"></a>

## Job::RunTile

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 97 · prototype

```
UE_API AsyncJobResultPtr Job::RunTile(JobRunInfo RunInfo,int32 RowId,int32 ColId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823283)

<a id="sym-823316"></a>

## Job::RunSingle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 98 · prototype

```
UE_API AsyncJobResultPtr Job::RunSingle(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823285)

<a id="sym-823317"></a>

## Job::FinaliseTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 99 · prototype

```
UE_API AsyncJobResultPtr Job::FinaliseTiles(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823275)

<a id="sym-823318"></a>

## Job::SetTileResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 100 · prototype

```
UE_API void Job::SetTileResult(int32 RowId,int32 ColId,JobResultPtr TileResult)
```

[Разбор связанной реализации](symbols-0824.md#sym-823269)

<a id="sym-823319"></a>

## Job::PrepareTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 101 · prototype

```
UE_API AsyncPrepareResult Job::PrepareTargets(JobBatch * batch)
```

[Разбор связанной реализации](symbols-0824.md#sym-823279)

<a id="sym-823320"></a>

## Job::ExecTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 103 · prototype

```
UE_API AsyncTransformResultPtr Job::ExecTransform(JobRunInfo RunInfo,BlobTransformPtr TransformObj,int32 RowId,int32 ColId,CHashPtr jobHash)
```

[Разбор связанной реализации](symbols-0824.md#sym-823284)

<a id="sym-823321"></a>

## Job::MarkJobDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 104 · prototype

```
UE_API void Job::MarkJobDone()
```

[Разбор связанной реализации](symbols-0824.md#sym-823289)

<a id="sym-823322"></a>

## Job::IsDiscard

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 105 · prototype

```
UE_API bool Job::IsDiscard() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823272)

<a id="sym-823323"></a>

## Job::Run

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 110 · prototype

```
UE_API AsyncJobResultPtr Job::Run(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823286)

Комментарий исходника

```

These methods can be used to execute a Job then and there
```

<a id="sym-823324"></a>

## Job::PrepareResources

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 111 · prototype

```
UE_API AsyncPrepareResult Job::PrepareResources(JobBatch * batch)
```

[Разбор связанной реализации](symbols-0824.md#sym-823281)

<a id="sym-823325"></a>

## Job::CheckCached

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 113 · prototype

```
UE_API bool Job::CheckCached()
```

[Разбор связанной реализации](symbols-0824.md#sym-823270)

<a id="sym-823326"></a>

## Job::GetResultDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 114 · prototype

```
UE_API BufferDescriptor Job::GetResultDesc() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823266)

<a id="sym-823327"></a>

## Job::GetCombinedDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 115 · prototype

```
UE_API BufferDescriptor Job::GetCombinedDesc(BufferDescriptor & ArgsDescCombined,size_t & Count) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823265)

<a id="sym-823328"></a>

## Job::Job

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 118 · prototype

```
UE_API Job::Job(int32 TargetId,BlobTransformPtr InTransform,UObject * ErrorOwner=nullptr,uint16 InPriority=(uint16)E_Priority::kNormal,uint64 InId=-1)
```

[Разбор связанной реализации](symbols-0824.md#sym-823244)

<a id="sym-823329"></a>

## Job::Job

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 119 · prototype

```
UE_API Job::Job(UMixInterface * InMix,int32 TargetId,BlobTransformPtr Transform,UObject * ErrorOwner=nullptr,uint16 priority=(uint16)E_Priority::kNormal,uint64 id=-1)
```

[Разбор связанной реализации](symbols-0824.md#sym-823245)

<a id="sym-823330"></a>

## Job::~Job

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 120 · prototype

```
UE_API Job::~Job()
```

[Разбор связанной реализации](symbols-0824.md#sym-823246)

<a id="sym-823331"></a>

## Job::SetArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 123 · prototype

```
UE_API Job * Job::SetArgs(const TArray<JobArgPtr> & NewArgs)
```

[Разбор связанной реализации](symbols-0824.md#sym-823258)

<a id="sym-823332"></a>

## Job::AddArg

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 124 · prototype

```
UE_API Job * Job::AddArg(JobArgPtr Arg)
```

[Разбор связанной реализации](symbols-0824.md#sym-823259)

<a id="sym-823333"></a>

## Job::NumArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 125 · prototype

```
UE_API uint32_t Job::NumArgs() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823260)

<a id="sym-823334"></a>

## Job::GetArg

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 126 · prototype

```
UE_API JobArgPtr Job::GetArg(uint32_t Index) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823261)

<a id="sym-823335"></a>

## Job::AddResultToBlobber

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 127 · prototype

```
UE_API void Job::AddResultToBlobber()
```

[Разбор связанной реализации](symbols-0824.md#sym-823290)

<a id="sym-823336"></a>

## Job::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 129 · prototype

```
UE_API CHashPtr Job::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823262)

<a id="sym-823337"></a>

## Job::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 130 · prototype

```
UE_API CHashPtr Job::TileHash(int32 RowId,int32 ColId) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823264)

<a id="sym-823338"></a>

## Job::CalcTileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 131 · prototype

```
UE_API CHashPtr Job::CalcTileHash(int32 RowId,int32 ColId) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823263)

<a id="sym-823339"></a>

## Job::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 132 · prototype

```
UE_API bool Job::CanHandleTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823268)

<a id="sym-823340"></a>

## Job::CheckDefaultArgs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 133 · prototype

```
UE_API bool Job::CheckDefaultArgs() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823267)

<a id="sym-823341"></a>

## Job::InitResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 135 · prototype

```
UE_API TiledBlobPtr Job::InitResult(FString NewName,const BufferDescriptor * InDesiredDesc,int32 NumTilesX=0,int32 NumTilesY=0)
```

[Разбор связанной реализации](symbols-0824.md#sym-823273)

<a id="sym-823342"></a>

## Job::ResetForReplay

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 137 · prototype

```
UE_API void Job::ResetForReplay(bool noCache)
```

[Разбор связанной реализации](symbols-0824.md#sym-823307)

<a id="sym-823343"></a>

## Job::BeginNative

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 144 · prototype

```
UE_API AsyncInt Job::BeginNative(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823287)

Комментарий исходника

```

These methods are used to queue up the job as a DeviceNativeTask.
You cannot call the DeviceNativeTask implementation directly. That is
done by the Device itself.
```

<a id="sym-823344"></a>

## Job::EndNative

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 145 · prototype

```
UE_API AsyncJobResultPtr Job::EndNative()
```

[Разбор связанной реализации](symbols-0824.md#sym-823291)

<a id="sym-823345"></a>

## Job::InitLateBoundResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 151 · prototype

```
UE_API TiledBlobPtr Job::InitLateBoundResult(FString NewName,BufferDescriptor DesiredDesc,size_t NumInputBlobs)
```

[Разбор связанной реализации](symbols-0824.md#sym-823274)

<a id="sym-823346"></a>

## Job::PreExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 153 · prototype

```
UE_API AsyncInt Job::PreExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type ReturnThread)
```

[Разбор связанной реализации](symbols-0824.md#sym-823295)

<a id="sym-823347"></a>

## Job::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 154 · prototype

```
UE_API int32 Job::Exec()
```

[Разбор связанной реализации](symbols-0824.md#sym-823300)

<a id="sym-823348"></a>

## Job::PostExec

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 155 · prototype

```
UE_API void Job::PostExec()
```

[Разбор связанной реализации](symbols-0824.md#sym-823303)

<a id="sym-823349"></a>

## Job::ExecAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 156 · prototype

```
UE_API AsyncInt Job::ExecAsync(ENamedThreads::Type execThread,ENamedThreads::Type ReturnThread)
```

[Разбор связанной реализации](symbols-0824.md#sym-823304)

<a id="sym-823350"></a>

## Job::GetArgDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 157 · prototype

```
UE_API JobPtrVec Job::GetArgDependencies()
```

[Разбор связанной реализации](symbols-0824.md#sym-823301)

<a id="sym-823351"></a>

## Job::GetTargetDevice

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 160 · prototype

```
UE_API Device * Job::GetTargetDevice() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823294)

<a id="sym-823352"></a>

## Job::GetExecutionThread

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 161 · prototype

```
UE_API ENamedThreads::Type Job::GetExecutionThread() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823305)

<a id="sym-823353"></a>

## Job::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 162 · prototype

```
UE_API bool Job::IsAsync() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823306)

<a id="sym-823354"></a>

## Job::GetTileInvalidation

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 163 · prototype

```
UE_API bool Job::GetTileInvalidation(int32 RowId,int32 ColId) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823308)

<a id="sym-823355"></a>

## Job::GetDependencies

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 165 · prototype

```
UE_API void Job::GetDependencies(JobPtrVec & Prior,JobPtrVec & After,JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823302)

<a id="sym-823356"></a>

## Job::GetName

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 167 · prototype

```
UE_API FString Job::GetName() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823297)

<a id="sym-823357"></a>

## Job::DebugCompleteCheck

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 169 · prototype

```
UE_API bool Job::DebugCompleteCheck()
```

[Разбор связанной реализации](symbols-0824.md#sym-823298)

<a id="sym-823358"></a>

## Job::CheckCulled

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 174 · prototype

```
UE_API bool Job::CheckCulled(JobRunInfo RunInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823277)

Комментарий исходника

```

END: DeviceNativeTask implementation
```

<a id="sym-823359"></a>

## Job::GetRunTimings

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 175 · prototype

```
UE_API FString Job::GetRunTimings(double BatchStartTime) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823299)

<a id="sym-823360"></a>

## Job::GetDebugName

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 176 · prototype

```
UE_API FString Job::GetDebugName() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823296)

<a id="sym-823361"></a>

## Job::GetJobId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 181 · function

```
int64 Job::GetJobId() const
```

AST · строки 181–181

```
181 Возвращает Id
```

<a id="sym-823362"></a>

## Job::SetJobId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 182 · function

```
void Job::SetJobId(int64 NewJobId)
```

Выполняет присваивание Id из NewJobId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 182–182

```
182 Записывает в Id значение NewJobId
```

<a id="sym-823363"></a>

## Job::GetQueueId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 183 · function

```
int32 Job::GetQueueId() const
```

AST · строки 183–183

```
183 Возвращает QueueId
```

<a id="sym-823364"></a>

## Job::SetQueueId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 184 · function

```
void Job::SetQueueId(int32 NewQueueId)
```

Выполняет присваивание QueueId из NewQueueId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 184–184

```
184 Записывает в QueueId значение NewQueueId
```

<a id="sym-823365"></a>

## Job::GetTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 185 · function

```
BlobTransformPtr Job::GetTransform() const
```

AST · строки 185–185

```
185 Возвращает Transform
```

<a id="sym-823366"></a>

## Job::GetResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 186 · function

```
TiledBlobRef Job::GetResult() const
```

AST · строки 186–186

```
186 Возвращает Result
```

<a id="sym-823367"></a>

## Job::GetTiled

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 188 · function

```
bool Job::GetTiled() const
```

AST · строки 188–188

```
188 Возвращает bIsTiled
```

<a id="sym-823368"></a>

## Job::SetTiled

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 189 · function

```
Job * Job::SetTiled(bool bTiled)
```

AST · строки 189–189

```
189 Записывает в bIsTiled значение bTiled
189 Возвращает this
```

<a id="sym-823369"></a>

## Job::GetStats

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 191 · function

```
JobStats Job::GetStats() const
```

AST · строки 191–191

```
191 Возвращает Stats
```

<a id="sym-823370"></a>

## Job::GetRunInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 193 · function

```
const JobRunInfo & Job::GetRunInfo() const
```

Границы Ctags · строки 193–193

```
193 Возвращает RunInfo
```

<a id="sym-823371"></a>

## Job::GetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 194 · function

```
const RenderMesh * Job::GetMesh() const
```

AST · строки 194–194

```
194 Возвращает Mesh
```

<a id="sym-823372"></a>

## Job::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 195 · function

```
void Job::SetMesh(RenderMesh * NewMesh)
```

Выполняет присваивание Mesh из NewMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–195

```
195 Записывает в Mesh значение NewMesh
```

<a id="sym-823373"></a>

## Job::GetTileResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 196 · function

```
JobResultPtr Job::GetTileResult(int32 RowId,int32 ColId) const
```

AST · строки 196–201

```
198 Если (RowId >= 0 && ColId >= 0)
199   Возвращает TileResults[RowId][ColId]
200 Возвращает FinalJobResult
```

<a id="sym-823374"></a>

## Job::GetReplayCount

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 203 · function

```
int32 Job::GetReplayCount() const
```

AST · строки 203–203

```
203 Возвращает ReplayCount
```

<a id="sym-823375"></a>

## Job::GetTargetId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 204 · function

```
int32 Job::GetTargetId() const
```

AST · строки 204–204

```
204 Возвращает TargetId
```

<a id="sym-823376"></a>

## Job::GeneratedPriorJobs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 206 · function

```
JobPtrVec & Job::GeneratedPriorJobs()
```

Границы Ctags · строки 206–206

```
206 Возвращает JobsGeneratedPrior
```

<a id="sym-823377"></a>

## Job::GeneratedAfterJobs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 207 · function

```
JobPtrVec & Job::GeneratedAfterJobs()
```

Границы Ctags · строки 207–207

```
207 Возвращает JobsGeneratedAfter
```

<a id="sym-823378"></a>

## Job::GeneratorJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 208 · function

```
const JobPtrW & Job::GeneratorJob() const
```

Границы Ctags · строки 208–208

```
208 Возвращает Generator
```

<a id="sym-823379"></a>

## Job::GetMix

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 210 · function

```
UMixInterface * Job::GetMix() const
```

AST · строки 210–210

```
210 Возвращает MixObj
```

<a id="sym-823380"></a>

## Job::SetMix

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 211 · function

```
void Job::SetMix(UMixInterface * mix)
```

Выполняет присваивание MixObj из mix. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 211–211

```
211 Записывает в MixObj значение mix
```

<a id="sym-823381"></a>

## Job::GetResultRef

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 213 · function

```
BlobRef Job::GetResultRef() const
```

AST · строки 213–213

```
213 Возвращает BlobRef(std::static_pointer_cast<Blob>(Result.get()), false)
```

<a id="sym-823382"></a>

## Job::GetResultPromise

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 214 · function

```
TiledBlob_PromisePtr Job::GetResultPromise() const
```

AST · строки 214–214

```
214 Возвращает std::static_pointer_cast<TiledBlob_Promise>(Result.get())
```

<a id="sym-823383"></a>

## Job::GetErrorOwner

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Job.h, строка 216 · function

```
UObject * Job::GetErrorOwner() const
```

Возвращает результат ErrorOwner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает ErrorOwner.Get()
```

<a id="sym-823384"></a>

## JobArg_Blob::JobArg_Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 26 · function

```
JobArg_Blob::JobArg_Blob(TiledBlobPtr BlobObj,const ResourceBindInfo & BindInfo)
```

AST · строки 26–49

```
27 Инициализирует — : JobArg_Resource(BindInfo) , BlobObjRef(BlobObj)
30 Вызывает check(BlobObjRef.get())
36 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
47   Вызывает TextureGraphEngine::Blobber()->AddReferencedBlob((Blob*)BlobObjRef.get().get(), this)
```

<a id="sym-823385"></a>

## JobArg_Blob::JobArg_Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 51 · function

```
JobArg_Blob::JobArg_Blob(TiledBlobPtr BlobObj,const char * TargetName)
```

AST · строки 51–53

```
51 Инициализирует — : JobArg_Blob(BlobObj, ResourceBindInfo({ FString(TargetName) }))
52 Пустое тело функции.
```

<a id="sym-823386"></a>

## JobArg_Blob::~JobArg_Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 55 · function

```
JobArg_Blob::~JobArg_Blob()
```

AST · строки 55–60

```
57 Ветка препроцессора — #if DEBUG_BLOB_REF_KEEPING == 1
58   Вызывает TextureGraphEngine::Blobber()->RemoveReferencedBlob((Blob*)BlobObjRef.get().get(), this)
```

<a id="sym-823387"></a>

## JobArg::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 62 · function

```
bool JobArg::CanHandleTiles() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-823388"></a>

## JobArg::ForceNonTiledTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 67 · function

```
bool JobArg::ForceNonTiledTransform() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–70

```
69 Возвращает false
```

<a id="sym-823389"></a>

## JobArg_Blob::SetHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 72 · function

```
void JobArg_Blob::SetHandleTiles(bool bInCanHandleTiles)
```

Выполняет присваивание bCanHandleTiles из bInCanHandleTiles. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в bCanHandleTiles значение bInCanHandleTiles
```

<a id="sym-823390"></a>

## JobArg_Blob::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 77 · function

```
bool JobArg_Blob::CanHandleTiles() const
```

AST · строки 77–80

```
79 Возвращает bCanHandleTiles
```

<a id="sym-823391"></a>

## JobArg_Blob::WithNotHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 82 · function

```
JobArg_Blob & JobArg_Blob::WithNotHandleTiles()
```

Границы Ctags · строки 82–86

```
84 Записывает в bCanHandleTiles значение false
85 Возвращает (*this)
```

<a id="sym-823392"></a>

## JobArg_Blob::SetForceNonTiledTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 88 · function

```
void JobArg_Blob::SetForceNonTiledTransform(bool bInForceNonTiledTransform)
```

Выполняет присваивание bForceNonTiledTransform из bInForceNonTiledTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в bForceNonTiledTransform значение bInForceNonTiledTransform
```

<a id="sym-823393"></a>

## JobArg_Blob::ForceNonTiledTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 93 · function

```
bool JobArg_Blob::ForceNonTiledTransform() const
```

AST · строки 93–96

```
95 Возвращает bForceNonTiledTransform
```

<a id="sym-823394"></a>

## JobArg_Blob::WithDownsampled4To1

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 98 · function

```
JobArg_Blob & JobArg_Blob::WithDownsampled4To1()
```

Границы Ctags · строки 98–102

```
100 Записывает в bBindDownsampled4To1 значение true
101 Возвращает (*this)
```

<a id="sym-823395"></a>

## JobArg_Blob::IsDownsampled4To1

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 104 · function

```
bool JobArg_Blob::IsDownsampled4To1() const
```

AST · строки 104–107

```
106 Возвращает bBindDownsampled4To1
```

<a id="sym-823396"></a>

## JobArg_Blob::WithNeighborTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 109 · function

```
JobArg_Blob & JobArg_Blob::WithNeighborTiles()
```

Границы Ctags · строки 109–113

```
111 Записывает в bBindNeighborTiles значение true
112 Возвращает (*this)
```

<a id="sym-823397"></a>

## JobArg_Blob::IsNeighborTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 115 · function

```
bool JobArg_Blob::IsNeighborTiles() const
```

AST · строки 115–118

```
117 Возвращает bBindNeighborTiles
```

<a id="sym-823398"></a>

## JobArg_Blob::WithArrayOfTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 120 · function

```
JobArg_Blob & JobArg_Blob::WithArrayOfTiles()
```

Границы Ctags · строки 120–124

```
122 Записывает в bBindArrayOfTiles значение true
123 Возвращает (*this)
```

<a id="sym-823399"></a>

## JobArg_Blob::IsArrayOfTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 126 · function

```
bool JobArg_Blob::IsArrayOfTiles() const
```

AST · строки 126–129

```
128 Возвращает bBindArrayOfTiles
```

<a id="sym-823400"></a>

## JobArg_Blob::GetRootBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 132 · function

```
TiledBlobPtr JobArg_Blob::GetRootBlob(JobArgBindInfo JobBindInfo) const
```

AST · строки 132–146

```
134 Объявляет — TiledBlobPtr RootBlob = BlobObjRef.get();
136 Если (JobBindInfo.LODLevel != 0 && /// LOD is enabled in this cycle !RootBlob->IsLODLevel() && /// Don't wanna LOD an existing LOD BlobObj RootBlob->HasLODLevels() && /// Check whether it has LOD levels RootBlob->HasLODLevel(JobBindInfo.LODLevel))
141   Записывает в RootBlob значение std::static_pointer_cast<TiledBlob>(RootBlob->GetLODLevel(JobBindInfo.LODLevel).lock())
142   Вызывает check(RootBlob)
145 Возвращает RootBlob
```

<a id="sym-823401"></a>

## JobArg_Blob::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 148 · function

```
AsyncJobArgResultPtr JobArg_Blob::Bind(JobArgBindInfo JobBindInfo)
```

AST с фрагментами · строки 148–306

```
150 Вызывает check(!bUnbound)
152 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_JobArg_Blob_Bind) const
153 Объявляет — Job* CurrentJob = JobBindInfo.JobObj;
154 Вызывает check(CurrentJob)
156 Объявляет — BlobTransformPtr transform = JobBindInfo.Transform;
158 Объявляет — ResourceBindInfo BindInfo = ArgBindInfo;
159 Записывает в BindInfo.Dev значение JobBindInfo.Dev
160 Вызывает check(BindInfo.Dev)
162 Объявляет — TiledBlobPtr RootBlob = GetRootBlob(JobBindInfo);
164 Если (IsDownsampled4To1())
166   Возвращает RootBlob->TransferTo(BindInfo.Dev) .then([RootBlob, BindInfo, JobBindInfo](auto) { // Collect the individual tile textures from the root tiled BlobObj in an array std::vector<TexPtr> TileTexObjs; for (int RowId = 0; RowId < 2; RowId++) { for (int ColId = 0; ColId < 2; ColId++) { if (RootBlob->IsValidTileIndex(RowId + 2 * JobBindInfo.RowId, ColId + 2 * JobBindInfo.ColId)) { auto Tile = RootBlob->GetTile(RowId + 2 * JobBindInfo.RowId, ColId + 2 * JobBindInfo.ColId); auto TileBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Tile->GetBufferRef().GetPtr()); TileTexObjs.push_back(TileBuffer->GetTexture()); } else { auto Black = TextureHelper::GetBlack()->GetTile(0, 0); auto BlackBuffer = std::static_pointer_cast<DeviceBuffer_FX> (Black->GetBufferRef().GetPtr()); TileTexObjs.push_back(BlackBuffer->GetTexture()); } } } // True binding of the array of textures to the Material const RenderMaterial* Material = static_cast<const RenderMaterial*>(JobBindInfo.Transform.get()); check(Material); Material->SetArrayTexture(*BindInfo.Target, TileTexObjs); return cti::make_ready_continuable(std::make_shared<JobArgResult>()); })
198 Иначе
198   Если (IsNeighborTiles())
200     Возвращает RootBlob->TransferTo(BindInfo.Dev) .then([RootBlob, BindInfo, JobBindInfo](auto) { // Collect the individual tile textures from the root tiled BlobObj in an array std::vector<TexPtr> Textures; auto MainRow = JobBindInfo.RowId; auto MainCol = JobBindInfo.ColId; auto GridRow = RootBlob->Rows(); auto GridCol = RootBlob->Cols(); for (int RowId = 0; RowId < 3; RowId++) { for (int ColId = 0; ColId < 3; ColId++) { // Compute the true tile index auto InnerRowId = (MainRow - 1 + RowId); auto InnerColId = (MainCol - 1 + ColId); if (InnerRowId < 0) InnerRowId = GridRow - 1; if (InnerRowId >= GridRow) InnerRowId = 0; if (InnerColId < 0) InnerColId = GridCol - 1; if (InnerColId >= GridCol) InnerColId = 0; if (RootBlob->IsValidTileIndex(InnerRowId, InnerColId)) { auto Tile = RootBlob->GetTile(InnerRowId, InnerColId); auto TileBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Tile->GetBufferRef().GetPtr()); Textures.push_back(TileBuffer->GetTexture()); } else { auto Black = TextureHelper::GetBlack()->GetTile(0, 0); auto BlackBuffer = std::static_pointer_cast<DeviceBuffer_FX> (Black->GetBufferRef().GetPtr()); Textures.push_back(BlackBuffer->GetTexture()); } } } // True binding of the array of textures to the Material const RenderMaterial* Material = static_cast<const RenderMaterial*>(JobBindInfo.Transform.get()); check(Material); Material->SetArrayTexture(*BindInfo.Target, Textures); return cti::make_ready_continuable(std::make_shared<JobArgResult>()); })
249   Иначе
249     Если (IsArrayOfTiles())
251       Возвращает RootBlob->TransferTo(BindInfo.Dev) .then([RootBlob, BindInfo, JobBindInfo](auto) { // Collect the individual tile textures from the root tiled BlobObj in an array std::vector<TexPtr> Textures; int NumX = RootBlob->Cols(); int NumY = RootBlob->Rows(); for (int Y = 0; Y < NumY; ++Y) { for (int X = 0; X < NumX; ++X) { if (RootBlob->IsValidTileIndex(X, Y)) { auto Tile = RootBlob->GetTile(X, Y); auto TileBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Tile->GetBufferRef().GetPtr()); Textures.push_back(TileBuffer->GetTexture()); } else { auto Black = TextureHelper::GetBlack()->GetTile(0, 0); auto BlackBuffer = std::static_pointer_cast<DeviceBuffer_FX> (Black->GetBufferRef().GetPtr()); Textures.push_back(BlackBuffer->GetTexture()); } } } // True binding of the array of textures to the Material const RenderMaterial* Material = static_cast<const RenderMaterial*>(JobBindInfo.Transform.get()); check(Material); Material->SetArrayTexture(*BindInfo.Target, Textures); return cti::make_ready_continuable(std::make_shared<JobArgResult>()); })
286     Иначе
288       Объявляет — BlobPtr BlobToBind = RootBlob;
289       Вызывает check(BlobToBind)
291       Объявляет — bool bArgCanHandleTiles = CanHandleTiles();
292       Если (bArgCanHandleTiles && transform->CanHandleTiles() && JobBindInfo.RowId >= 0 && JobBindInfo.ColId >= 0)
293         Записывает в BlobToBind значение BlobObjRef.get()->GetTile(JobBindInfo.RowId, JobBindInfo.ColId).lock()
295       Объявляет — FString TransformName = CurrentJob->GetTransform()->GetName();
299       Записывает в BindInfo.bIsCombined значение !bArgCanHandleTiles
300       Возвращает BlobToBind->Bind(transform.get(), BindInfo) .then([this]() mutable { return std::make_shared<JobArgResult>(); })
```

<a id="sym-823402"></a>

## JobArg_Blob::Bind::__anondee168930102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 168 · function

```
JobArg_Blob::Bind::__anondee168930102(auto)
```

Лямбда AST · строки 168–196

```
167 Захват лямбды — [RootBlob, BindInfo, JobBindInfo]
170 Объявляет — std::vector<TexPtr> TileTexObjs;
171 Цикл — for (int RowId = 0; RowId < 2; RowId++)
173   Цикл — for (int ColId = 0; ColId < 2; ColId++)
175     Если (RootBlob->IsValidTileIndex(RowId + 2 * JobBindInfo.RowId, ColId + 2 * JobBindInfo.ColId))
177       Объявляет — auto Tile = RootBlob->GetTile(RowId + 2 * JobBindInfo.RowId, ColId + 2 * JobBindInfo.ColId);
178       Объявляет — auto TileBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Tile->GetBufferRef().GetPtr());
179       Вызывает TileTexObjs.push_back(TileBuffer->GetTexture())
181     Иначе
183       Объявляет — auto Black = TextureHelper::GetBlack()->GetTile(0, 0);
184       Объявляет — auto BlackBuffer = std::static_pointer_cast<DeviceBuffer_FX> (Black->GetBufferRef().GetPtr());
185       Вызывает TileTexObjs.push_back(BlackBuffer->GetTexture())
191 Объявляет — const RenderMaterial* Material = static_cast<const RenderMaterial*>(JobBindInfo.Transform.get());
192 Вызывает check(Material)
193 Вызывает Material->SetArrayTexture(*BindInfo.Target, TileTexObjs)
195 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823403"></a>

## JobArg_Blob::Bind::__anondee168930202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 202 · function

```
JobArg_Blob::Bind::__anondee168930202(auto)
```

Лямбда AST · строки 202–247

```
201 Захват лямбды — [RootBlob, BindInfo, JobBindInfo]
204 Объявляет — std::vector<TexPtr> Textures;
205 Объявляет — auto MainRow = JobBindInfo.RowId;
206 Объявляет — auto MainCol = JobBindInfo.ColId;
207 Объявляет — auto GridRow = RootBlob->Rows();
208 Объявляет — auto GridCol = RootBlob->Cols();
210 Цикл — for (int RowId = 0; RowId < 3; RowId++)
212   Цикл — for (int ColId = 0; ColId < 3; ColId++)
215     Объявляет — auto InnerRowId = (MainRow - 1 + RowId);
216     Объявляет — auto InnerColId = (MainCol - 1 + ColId);
217     Если (InnerRowId < 0)
218       Записывает в InnerRowId значение GridRow - 1
219     Если (InnerRowId >= GridRow)
220       Записывает в InnerRowId значение 0
221     Если (InnerColId < 0)
222       Записывает в InnerColId значение GridCol - 1
223     Если (InnerColId >= GridCol)
224       Записывает в InnerColId значение 0
226     Если (RootBlob->IsValidTileIndex(InnerRowId, InnerColId))
228       Объявляет — auto Tile = RootBlob->GetTile(InnerRowId, InnerColId);
229       Объявляет — auto TileBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Tile->GetBufferRef().GetPtr());
230       Вызывает Textures.push_back(TileBuffer->GetTexture())
232     Иначе
234       Объявляет — auto Black = TextureHelper::GetBlack()->GetTile(0, 0);
235       Объявляет — auto BlackBuffer = std::static_pointer_cast<DeviceBuffer_FX> (Black->GetBufferRef().GetPtr());
236       Вызывает Textures.push_back(BlackBuffer->GetTexture())
242 Объявляет — const RenderMaterial* Material = static_cast<const RenderMaterial*>(JobBindInfo.Transform.get());
243 Вызывает check(Material)
244 Вызывает Material->SetArrayTexture(*BindInfo.Target, Textures)
246 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823404"></a>

## JobArg_Blob::Bind::__anondee168930302

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 253 · function

```
JobArg_Blob::Bind::__anondee168930302(auto)
```

Лямбда AST · строки 253–284

```
252 Захват лямбды — [RootBlob, BindInfo, JobBindInfo]
255 Объявляет — std::vector<TexPtr> Textures;
256 Объявляет — int NumX = RootBlob->Cols();
257 Объявляет — int NumY = RootBlob->Rows();
259 Цикл — for (int Y = 0; Y < NumY; ++Y)
261   Цикл — for (int X = 0; X < NumX; ++X)
263     Если (RootBlob->IsValidTileIndex(X, Y))
265       Объявляет — auto Tile = RootBlob->GetTile(X, Y);
266       Объявляет — auto TileBuffer = std::static_pointer_cast<DeviceBuffer_FX>(Tile->GetBufferRef().GetPtr());
267       Вызывает Textures.push_back(TileBuffer->GetTexture())
269     Иначе
271       Объявляет — auto Black = TextureHelper::GetBlack()->GetTile(0, 0);
272       Объявляет — auto BlackBuffer = std::static_pointer_cast<DeviceBuffer_FX> (Black->GetBufferRef().GetPtr());
273       Вызывает Textures.push_back(BlackBuffer->GetTexture())
279 Объявляет — const RenderMaterial* Material = static_cast<const RenderMaterial*>(JobBindInfo.Transform.get());
280 Вызывает check(Material)
281 Вызывает Material->SetArrayTexture(*BindInfo.Target, Textures)
283 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823405"></a>

## JobArg_Blob::Bind::__anondee168930402

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 302 · function

```
JobArg_Blob::Bind::__anondee168930402()
```

Лямбда AST · строки 302–304

```
301 Захват лямбды — [this]
303 Возвращает std::make_shared<JobArgResult>()
```

<a id="sym-823406"></a>

## JobArg_Blob::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 308 · function

```
AsyncJobArgResultPtr JobArg_Blob::Unbind(JobArgBindInfo JobBindInfo)
```

AST с фрагментами · строки 308–349

```
310 Вызывает check(!bUnbound)
312 Вызывает SCOPE_CYCLE_COUNTER(STAT_JobArg_Blob_UnBind)
313 Если (BlobObjRef.expired())
314   Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
316 Если (IsDownsampled4To1())
319   Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
321 Иначе
321   Если (IsNeighborTiles())
324     Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
326   Иначе
328     Вызывает check(JobBindInfo.JobObj)
330     Объявляет — BlobTransformPtr transform = JobBindInfo.Transform;
332     Объявляет — BlobPtr blobToBind = GetRootBlob(JobBindInfo);
334     Объявляет — bool bCanArgHandleTiles = CanHandleTiles();
335     Если (bCanArgHandleTiles && transform->CanHandleTiles() && JobBindInfo.RowId >= 0 && JobBindInfo.ColId >= 0)
337       Записывает в blobToBind значение BlobObjRef.get()->GetTile(JobBindInfo.RowId, JobBindInfo.ColId).lock()
340     Записывает в ArgBindInfo.BatchId значение JobBindInfo.Batch->GetBatchId()
342     Записывает в ArgBindInfo.bIsCombined значение !bCanArgHandleTiles
343     Возвращает blobToBind->Unbind(transform.get(), ArgBindInfo) .then([=]() mutable { return std::make_shared<JobArgResult>(); })
```

<a id="sym-823407"></a>

## JobArg_Blob::Unbind::__anondee168930502

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 345 · function

```
JobArg_Blob::Unbind::__anondee168930502()
```

Лямбда AST · строки 345–347

```
344 Захват лямбды — [=]
346 Возвращает std::make_shared<JobArgResult>()
```

<a id="sym-823408"></a>

## JobArg_Blob::IsLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 351 · function

```
bool JobArg_Blob::IsLateBound(uint32 RowId,uint32 ColId) const
```

AST · строки 351–362

```
353 Объявляет — TiledBlobPtr BlobObj = BlobObjRef.get();
354 Объявляет — BlobRef TileXY = BlobObj->GetTile(RowId, ColId);
357 Если (TileXY.IsNull())
358   Возвращает true
360 Объявляет — BlobPtr TileXYPtr = TileXY.lock();
361 Возвращает BlobObj->IsLateBound() || !TileXYPtr || TileXYPtr->IsNull() || TileXYPtr->IsLateBound()
```

<a id="sym-823409"></a>

## JobArg_Blob::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 364 · function

```
const BufferDescriptor * JobArg_Blob::GetDescriptor() const
```

AST · строки 364–367

```
366 Возвращает BlobObjRef ? &BlobObjRef->GetDescriptor() : nullptr
```

<a id="sym-823410"></a>

## JobArg_Blob::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 369 · function

```
CHashPtr JobArg_Blob::TileHash(uint32 RowId,uint32 ColId) const
```

AST · строки 369–373

```
371 Объявляет — TiledBlobPtr BlobObj = BlobObjRef.get();
372 Возвращает BlobObj->GetTile(RowId, ColId)->Hash()
```

<a id="sym-823411"></a>

## JobArg_Blob::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 375 · function

```
CHashPtr JobArg_Blob::Hash() const
```

AST · строки 375–380

```
377 Вызывает SCOPE_CYCLE_COUNTER(STAT_JobArg_Blob_Hash)
378 Вызывает check(BlobObjRef.get())
379 Возвращает BlobObjRef.GetHash()
```

<a id="sym-823412"></a>

## JobArg_Blob::GeneratingJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 382 · function

```
JobPtrW JobArg_Blob::GeneratingJob() const
```

AST · строки 382–385

```
384 Возвращает BlobObjRef.get() ? BlobObjRef.get()->Job() : JobPtrW()
```

<a id="sym-823413"></a>

## JobArg_Mesh::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 389 · function

```
AsyncJobArgResultPtr JobArg_Mesh::Bind(JobArgBindInfo JobBindInfo)
```

AST · строки 389–393

```
391 Вызывает JobBindInfo.JobObj->SetMesh(Mesh.get())
392 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823414"></a>

## JobArg_Mesh::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 395 · function

```
AsyncJobArgResultPtr JobArg_Mesh::Unbind(JobArgBindInfo JobBindInfo)
```

AST · строки 395–398

```
397 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823415"></a>

## JobArg_Mesh::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 400 · function

```
CHashPtr JobArg_Mesh::Hash() const
```

Возвращает результат Mesh->Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–403

```
402 Возвращает Mesh->Hash()
```

<a id="sym-823416"></a>

## JobArg_Mesh::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 405 · function

```
CHashPtr JobArg_Mesh::TileHash(uint32 RowId,uint32 ColId) const
```

Возвращает результат Mesh->Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает Mesh->Hash()
```

<a id="sym-823417"></a>

## JobArg_TileInfo::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 411 · function

```
AsyncJobArgResultPtr JobArg_TileInfo::Bind(JobArgBindInfo JobBindInfo)
```

AST · строки 411–432

```
413 Объявляет — const Job* JobObj = JobBindInfo.JobObj;
414 Вызывает check(JobObj)
415 Объявляет — BlobTransformPtr Transform = JobBindInfo.Transform;
417 Объявляет — TiledBlobPtr Result = JobObj->GetResult();
418 Объявляет — float TileWidth = Result->GetWidth() / Result->Cols();
419 Объявляет — float TileHeight = Result->GetHeight() / Result->Rows();
421 Записывает в Value.TileX значение JobBindInfo.ColId
422 Записывает в Value.TileCountX значение Result->Cols()
423 Записывает в Value.TileWidth значение TileWidth
425 Записывает в Value.TileY значение JobBindInfo.RowId
426 Записывает в Value.TileCountY значение Result->Rows()
427 Записывает в Value.TileHeight значение TileHeight
429 Вызывает Transform->BindStruct<FTileInfo>(Value, ArgBindInfo)
431 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823418"></a>

## JobArg_TileInfo::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 434 · function

```
AsyncJobArgResultPtr JobArg_TileInfo::Unbind(JobArgBindInfo JobBindInfo)
```

AST · строки 434–437

```
436 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823419"></a>

## JobArg_TileInfo::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 439 · function

```
CHashPtr JobArg_TileInfo::Hash() const
```

AST · строки 439–444

```
441 Если (!HashValue)
442   Записывает в HashValue значение TileHash(-1, -1)
443 Возвращает HashValue
```

<a id="sym-823420"></a>

## JobArg_TileInfo::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 446 · function

```
CHashPtr JobArg_TileInfo::TileHash(uint32 RowId,uint32 ColId) const
```

AST · строки 446–461

```
448 Объявляет — HashTypeVec StructHash = { MX_HASH_VAL_DEF(RowId), MX_HASH_VAL_DEF(Value.TileCountX), MX_HASH_VAL_DEF(Value.TileWidth), MX_HASH_VAL_DEF(ColId), MX_HASH_VAL_DEF(Value.TileCountY), MX_HASH_VAL_DEF(Value.TileHeight), MX_HASH_VAL_DEF(sizeof(Value)), };
460 Возвращает std::make_shared<CHash>(DataUtil::Hash(StructHash), true)
```

<a id="sym-823421"></a>

## JobArg_ForceTiling::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 465 · function

```
CHashPtr JobArg_ForceTiling::Hash() const
```

Возвращает результат TileHash с аргументами -1, -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает TileHash(-1, -1)
```

<a id="sym-823422"></a>

## JobArg_ForceTiling::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.cpp, строка 470 · function

```
CHashPtr JobArg_ForceTiling::TileHash(uint32 RowId,uint32 ColId) const
```

AST · строки 470–479

```
472 Объявляет — HashTypeVec StructHash = { MX_HASH_VAL_DEF(RowId), MX_HASH_VAL_DEF(ColId), };
478 Возвращает std::make_shared<CHash>(DataUtil::Hash(StructHash), true)
```

<a id="sym-823423"></a>

## JobArg::~JobArg

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 54 · prototype

```
JobArg::~JobArg()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823424"></a>

## JobArg::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 55 · prototype

```
AsyncJobArgResultPtr JobArg::Bind(JobArgBindInfo JobBindInfo)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-823425"></a>

## JobArg::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 56 · prototype

```
AsyncJobArgResultPtr JobArg::Unbind(JobArgBindInfo JobBindInfo)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-823426"></a>

## JobArg::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 57 · prototype

```
UE_API bool JobArg::CanHandleTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823387)

<a id="sym-823427"></a>

## JobArg::ForceNonTiledTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 58 · prototype

```
UE_API bool JobArg::ForceNonTiledTransform() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823388)

<a id="sym-823428"></a>

## JobArg::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 60 · prototype

```
CHashPtr JobArg::Hash() const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-823429"></a>

## JobArg::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 61 · prototype

```
CHashPtr JobArg::TileHash(uint32 TileX,uint32 TileY) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-823430"></a>

## JobArg::Hash_Default

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 63 · function

```
CHashPtr JobArg::Hash_Default() const
```

Возвращает результат Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает Hash()
```

<a id="sym-823431"></a>

## JobArg::TileHash_Default

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 64 · function

```
CHashPtr JobArg::TileHash_Default(uint32 TileX,uint32 TileY) const
```

Возвращает результат TileHash с аргументами TileX, TileY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает TileHash(TileX, TileY)
```

<a id="sym-823432"></a>

## JobArg::IsDefault

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 65 · function

```
bool JobArg::IsDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-823433"></a>

## JobArg::GeneratingJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 67 · function

```
JobPtrW JobArg::GeneratingJob() const
```

Возвращает результат JobPtrW без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает JobPtrW()
```

<a id="sym-823434"></a>

## JobArg::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 68 · function

```
const BufferDescriptor * JobArg::GetDescriptor() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 68–68

```
68 Возвращает nullptr
```

<a id="sym-823435"></a>

## JobArg::IsLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 69 · function

```
bool JobArg::IsLateBound(uint32 TileX,uint32 TileY) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-823436"></a>

## JobArg::IsBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 70 · function

```
bool JobArg::IsBlob() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 70–70

```
70 Возвращает false
```

<a id="sym-823437"></a>

## JobArg::IgnoreHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 75 · function

```
bool JobArg::IgnoreHash() const
```

AST · строки 75–75

```
75 Возвращает bIgnoreHash
```

<a id="sym-823438"></a>

## JobArg::WithIgnoreHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 76 · function

```
void JobArg::WithIgnoreHash(bool ignoreHash)
```

Выполняет присваивание bIgnoreHash из ignoreHash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–76

```
76 Записывает в bIgnoreHash значение ignoreHash
```

<a id="sym-823439"></a>

## JobArg::Unbounded

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 78 · function

```
bool JobArg::Unbounded() const
```

AST · строки 78–78

```
78 Возвращает bUnbound
```

<a id="sym-823440"></a>

## JobArg::WithUnbounded

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 79 · function

```
void JobArg::WithUnbounded(bool unbounded)
```

Выполняет присваивание bUnbound из unbounded. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bUnbound значение unbounded
```

<a id="sym-823441"></a>

## JobArg::IgnoreDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 81 · function

```
bool JobArg::IgnoreDesc() const
```

AST · строки 81–81

```
81 Возвращает bIgnoreDesc
```

<a id="sym-823442"></a>

## JobArg::WithIgnoreDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 82 · function

```
void JobArg::WithIgnoreDesc(bool ignoreDesc)
```

Выполняет присваивание bIgnoreDesc из ignoreDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–82

```
82 Записывает в bIgnoreDesc значение ignoreDesc
```

<a id="sym-823443"></a>

## JobArg_Resource::JobArg_Resource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 96 · function

```
JobArg_Resource::JobArg_Resource(const ResourceBindInfo & BindInfo)
```

AST · строки 96–96

```
96 Инициализирует — : ArgBindInfo(BindInfo)
96 Пустое тело функции.
```

<a id="sym-823444"></a>

## JobArg_Resource::JobArg_Resource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 97 · function

```
JobArg_Resource::JobArg_Resource(const char * TargetName)
```

AST · строки 97–97

```
97 Инициализирует — : ArgBindInfo({ FString(TargetName) })
97 Пустое тело функции.
```

<a id="sym-823445"></a>

## JobArg_Blob::GetRootBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 116 · prototype

```
UE_API TiledBlobPtr JobArg_Blob::GetRootBlob(JobArgBindInfo JobBindInfo) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823400)

<a id="sym-823446"></a>

## JobArg_Blob::JobArg_Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 119 · prototype

```
UE_API JobArg_Blob::JobArg_Blob(TiledBlobPtr blob,const ResourceBindInfo & BindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823384)

<a id="sym-823447"></a>

## JobArg_Blob::JobArg_Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 120 · prototype

```
UE_API JobArg_Blob::JobArg_Blob(TiledBlobPtr BlobObj,const char * TargetName)
```

[Разбор связанной реализации](symbols-0824.md#sym-823385)

<a id="sym-823448"></a>

## JobArg_Blob::~JobArg_Blob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 122 · prototype

```
UE_API JobArg_Blob::~JobArg_Blob()
```

[Разбор связанной реализации](symbols-0824.md#sym-823386)

<a id="sym-823449"></a>

## JobArg_Blob::SetHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 123 · prototype

```
UE_API void JobArg_Blob::SetHandleTiles(bool bInCanHandleTiles)
```

[Разбор связанной реализации](symbols-0824.md#sym-823389)

<a id="sym-823450"></a>

## JobArg_Blob::CanHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 124 · prototype

```
UE_API bool JobArg_Blob::CanHandleTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823390)

<a id="sym-823451"></a>

## JobArg_Blob::WithNotHandleTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 125 · prototype

```
UE_API JobArg_Blob & JobArg_Blob::WithNotHandleTiles()
```

[Разбор связанной реализации](symbols-0824.md#sym-823391)

<a id="sym-823452"></a>

## JobArg_Blob::SetForceNonTiledTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 128 · prototype

```
UE_API void JobArg_Blob::SetForceNonTiledTransform(bool bInForceNonTiledTransform)
```

[Разбор связанной реализации](symbols-0824.md#sym-823392)

<a id="sym-823453"></a>

## JobArg_Blob::ForceNonTiledTransform

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 129 · prototype

```
UE_API bool JobArg_Blob::ForceNonTiledTransform() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823393)

<a id="sym-823454"></a>

## JobArg_Blob::WithDownsampled4To1

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 131 · prototype

```
UE_API JobArg_Blob & JobArg_Blob::WithDownsampled4To1()
```

[Разбор связанной реализации](symbols-0824.md#sym-823394)

<a id="sym-823455"></a>

## JobArg_Blob::IsDownsampled4To1

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 132 · prototype

```
UE_API bool JobArg_Blob::IsDownsampled4To1() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823395)

<a id="sym-823456"></a>

## JobArg_Blob::WithNeighborTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 134 · prototype

```
UE_API JobArg_Blob & JobArg_Blob::WithNeighborTiles()
```

[Разбор связанной реализации](symbols-0824.md#sym-823396)

<a id="sym-823457"></a>

## JobArg_Blob::IsNeighborTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 135 · prototype

```
UE_API bool JobArg_Blob::IsNeighborTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823397)

<a id="sym-823458"></a>

## JobArg_Blob::WithArrayOfTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 137 · prototype

```
UE_API JobArg_Blob & JobArg_Blob::WithArrayOfTiles()
```

[Разбор связанной реализации](symbols-0824.md#sym-823398)

<a id="sym-823459"></a>

## JobArg_Blob::IsArrayOfTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 138 · prototype

```
UE_API bool JobArg_Blob::IsArrayOfTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823399)

<a id="sym-823460"></a>

## JobArg_Blob::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 140 · prototype

```
UE_API AsyncJobArgResultPtr JobArg_Blob::Bind(JobArgBindInfo JobBindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823401)

<a id="sym-823461"></a>

## JobArg_Blob::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 141 · prototype

```
UE_API AsyncJobArgResultPtr JobArg_Blob::Unbind(JobArgBindInfo JobBindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823406)

<a id="sym-823462"></a>

## JobArg_Blob::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 143 · prototype

```
UE_API CHashPtr JobArg_Blob::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823411)

<a id="sym-823463"></a>

## JobArg_Blob::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 144 · prototype

```
UE_API CHashPtr JobArg_Blob::TileHash(uint32 TileX,uint32 TileY) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823410)

<a id="sym-823464"></a>

## JobArg_Blob::IsLateBound

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 146 · prototype

```
UE_API bool JobArg_Blob::IsLateBound(uint32 TileX,uint32 TileY) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823408)

<a id="sym-823465"></a>

## JobArg_Blob::IsBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 147 · function

```
bool JobArg_Blob::IsBlob() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 147–147

```
147 Возвращает true
```

<a id="sym-823466"></a>

## JobArg_Blob::GeneratingJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 149 · prototype

```
UE_API JobPtrW JobArg_Blob::GeneratingJob() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823412)

<a id="sym-823467"></a>

## JobArg_Blob::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 150 · prototype

```
UE_API const BufferDescriptor * JobArg_Blob::GetDescriptor() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823409)

<a id="sym-823468"></a>

## JobArg_Blob::Target

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 152 · function

```
FString JobArg_Blob::Target() const
```

AST · строки 152–152

```
152 Возвращает ArgBindInfo.Target
```

<a id="sym-823469"></a>

## JobArg_Blob::GetBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 153 · function

```
TiledBlobRef JobArg_Blob::GetBlob() const
```

AST · строки 153–153

```
153 Возвращает BlobObjRef
```

<a id="sym-823470"></a>

## JobArg_SimpleType::JobArg_SimpleType

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 168 · function

```
JobArg_SimpleType::JobArg_SimpleType(SimpleType InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 168–168

```
168 Инициализирует — : JobArg_Resource(BindInfo), Value(InValue)
168 Пустое тело функции.
```

<a id="sym-823471"></a>

## JobArg_SimpleType::JobArg_SimpleType

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 169 · function

```
JobArg_SimpleType::JobArg_SimpleType(SimpleType InValue,const char * TargetName,CHashPtr defaultHash=nullptr)
```

AST · строки 169–170

```
169 Инициализирует — : JobArg_Resource(TargetName) , Value(InValue), DefaultHash(defaultHash)
170 Пустое тело функции.
```

<a id="sym-823472"></a>

## JobArg_SimpleType::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 172 · function

```
AsyncJobArgResultPtr JobArg_SimpleType::Bind(JobArgBindInfo JobBindInfo)
```

AST с фрагментами · строки 172–182

```
174 Вызывает check(!bUnbound)
176 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_JobArg_SimpleType_Bind) const
177 Объявляет — Job* job = JobBindInfo.JobObj;
178 Вызывает check(job)
179 Объявляет — BlobTransformPtr transform = JobBindInfo.Transform;
180 Вызывает transform->Bind(Value, ArgBindInfo)
181 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823473"></a>

## JobArg_SimpleType::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 184 · function

```
AsyncJobArgResultPtr JobArg_SimpleType::Unbind(JobArgBindInfo JobBindInfo)
```

AST с фрагментами · строки 184–194

```
186 Вызывает check(!bUnbound)
188 Фрагмент с неоднозначным синтаксисом — SCOPE_CYCLE_COUNTER(STAT_JobArg_SimpleType_UnBind) const
189 Объявляет — Job* job = JobBindInfo.JobObj;
190 Вызывает check(job)
191 Объявляет — BlobTransformPtr transform = JobBindInfo.Transform;
192 Вызывает transform->Unbind(Value, ArgBindInfo)
193 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823474"></a>

## JobArg_SimpleType::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 196 · function

```
CHashPtr JobArg_SimpleType::Hash() const
```

AST · строки 196–202

```
198 Если (!HashValue)
199   Записывает в HashValue значение std::make_shared<CHash>(DataUtil::Hash((const uint8*)&Value, sizeof(Value)), true)
201 Возвращает HashValue
```

<a id="sym-823475"></a>

## JobArg_SimpleType::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 204 · function

```
CHashPtr JobArg_SimpleType::TileHash(uint32 TileX,uint32 TileY) const
```

Возвращает результат Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Hash()
```

<a id="sym-823476"></a>

## JobArg_SimpleType::IsDefault

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 209 · function

```
bool JobArg_SimpleType::IsDefault() const
```

AST · строки 209–209

```
209 Возвращает DefaultHash ? Hash()->Value() == DefaultHash->Value() : false
```

<a id="sym-823477"></a>

## JobArg_SimpleType::Hash_Default

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 210 · function

```
CHashPtr JobArg_SimpleType::Hash_Default() const
```

AST · строки 210–210

```
210 Возвращает DefaultHash
```

<a id="sym-823478"></a>

## JobArg_SimpleType::TileHash_Default

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 211 · function

```
CHashPtr JobArg_SimpleType::TileHash_Default(uint32 TileX,uint32 TileY) const
```

Возвращает результат Hash_Default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает Hash_Default()
```

<a id="sym-823479"></a>

## JobArg_String::JobArg_String

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 219 · function

```
JobArg_String::JobArg_String(FString InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 219–219

```
219 Инициализирует — : JobArg_SimpleType<FString>(InValue, BindInfo)
219 Пустое тело функции.
```

<a id="sym-823480"></a>

## JobArg_String::JobArg_String

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 220 · function

```
JobArg_String::JobArg_String(FString InValue,const char * TargetName,CHashPtr defaultHash=nullptr)
```

AST · строки 220–221

```
221 Инициализирует — : JobArg_SimpleType<FString>(InValue, TargetName, defaultHash)
221 Пустое тело функции.
```

<a id="sym-823481"></a>

## JobArg_String::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 223 · function

```
CHashPtr JobArg_String::Hash() const
```

AST · строки 223–228

```
225 Если (!HashValue)
226   Записывает в HashValue значение std::make_shared<CHash>(DataUtil::Hash_Simple(Value), true)
227 Возвращает HashValue
```

<a id="sym-823482"></a>

## JobArg_Mesh::JobArg_Mesh

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 240 · function

```
JobArg_Mesh::JobArg_Mesh(std::shared_ptr<RenderMesh> mesh,int32 targetId)
```

AST · строки 240–240

```
240 Инициализирует — : Mesh(mesh), _targetId(targetId)
240 Вызывает check(Mesh)
```

<a id="sym-823483"></a>

## JobArg_Mesh::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 242 · prototype

```
UE_API AsyncJobArgResultPtr JobArg_Mesh::Bind(JobArgBindInfo JobBindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823413)

<a id="sym-823484"></a>

## JobArg_Mesh::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 243 · prototype

```
UE_API AsyncJobArgResultPtr JobArg_Mesh::Unbind(JobArgBindInfo JobBindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823414)

<a id="sym-823485"></a>

## JobArg_Mesh::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 244 · prototype

```
UE_API CHashPtr JobArg_Mesh::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823415)

<a id="sym-823486"></a>

## JobArg_Mesh::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 245 · prototype

```
UE_API CHashPtr JobArg_Mesh::TileHash(uint32 TileX,uint32 TileY) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823416)

<a id="sym-823487"></a>

## JobArg_Array::JobArg_Array

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 256 · function

```
JobArg_Array::JobArg_Array()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-823488"></a>

## JobArg_Array::JobArg_Array

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 257 · function

```
JobArg_Array::JobArg_Array(TArray<Type> InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 257–257

```
257 Инициализирует — : JobArg_Resource(BindInfo), Value(InValue)
257 Пустое тело функции.
```

<a id="sym-823489"></a>

## JobArg_Array::JobArg_Array

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 258 · function

```
JobArg_Array::JobArg_Array(TArray<Type> InValue,const char * TargetName)
```

AST · строки 258–258

```
258 Инициализирует — : JobArg_Resource(TargetName), Value(InValue)
258 Пустое тело функции.
```

<a id="sym-823490"></a>

## JobArg_Array::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 260 · function

```
AsyncJobArgResultPtr JobArg_Array::Bind(JobArgBindInfo JobBindInfo)
```

AST · строки 260–267

```
262 Объявляет — const Job* job = JobBindInfo.JobObj;
263 Вызывает check(job)
264 Объявляет — auto transform = JobBindInfo.Transform;
265 Вызывает transform->BindScalarArray(Value, ArgBindInfo)
266 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823491"></a>

## JobArg_Array::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 269 · function

```
AsyncJobArgResultPtr JobArg_Array::Unbind(JobArgBindInfo JobBindInfo)
```

AST · строки 269–277

```
271 Объявляет — const Job* job = JobBindInfo.JobObj;
272 Вызывает check(job)
274 Объявляет — RenderMaterial_FXPtr transform = std::static_pointer_cast<RenderMaterial_FX>(JobBindInfo.Transform);
276 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823492"></a>

## JobArg_Array::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 279 · function

```
CHashPtr JobArg_Array::Hash() const
```

AST · строки 279–282

```
281 Возвращает std::make_shared<CHash>(DataUtil::Hash((const uint8*)&Value, sizeof(Value)), true)
```

<a id="sym-823493"></a>

## JobArg_Array::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 284 · function

```
CHashPtr JobArg_Array::TileHash(uint32 TileX,uint32 TileY) const
```

AST · строки 284–287

```
286 Возвращает Value.Num() ? Hash() : std::make_shared<CHash>(DataUtil::Hash_Simple(FVector2D(TileX, TileY)), false)
```

<a id="sym-823494"></a>

## JobArg_Struct::JobArg_Struct

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 302 · function

```
JobArg_Struct::JobArg_Struct(StructType InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 302–302

```
302 Инициализирует — : JobArg_Resource(BindInfo), Value(InValue)
302 Пустое тело функции.
```

<a id="sym-823495"></a>

## JobArg_Struct::JobArg_Struct

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 303 · function

```
JobArg_Struct::JobArg_Struct(StructType InValue,const char * TargetName)
```

AST · строки 303–303

```
303 Инициализирует — : JobArg_Resource(TargetName), Value(InValue)
303 Пустое тело функции.
```

<a id="sym-823496"></a>

## JobArg_Struct::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 305 · function

```
AsyncJobArgResultPtr JobArg_Struct::Bind(JobArgBindInfo JobBindInfo)
```

AST · строки 305–313

```
308 Объявляет — const Job* job = JobBindInfo.JobObj;
309 Вызывает check(job)
310 Объявляет — BlobTransformPtr transform = JobBindInfo.Transform;
311 Вызывает transform->BindStruct<StructType>(Value, ArgBindInfo)
312 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823497"></a>

## JobArg_Struct::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 315 · function

```
AsyncJobArgResultPtr JobArg_Struct::Unbind(JobArgBindInfo JobBindInfo)
```

AST · строки 315–322

```
317 Объявляет — const Job* job = JobBindInfo.JobObj;
318 Вызывает check(job)
319 Объявляет — BlobTransformPtr transform = JobBindInfo.Transform;
321 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823498"></a>

## JobArg_Struct::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 324 · function

```
CHashPtr JobArg_Struct::Hash() const
```

AST · строки 324–329

```
326 Если (!HashValue)
327   Записывает в HashValue значение std::make_shared<CHash>(DataUtil::Hash((const uint8*)&Value, sizeof(Value)), true)
328 Возвращает HashValue
```

<a id="sym-823499"></a>

## JobArg_Struct::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 331 · function

```
CHashPtr JobArg_Struct::TileHash(uint32 TileX,uint32 TileY) const
```

Возвращает результат Hash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–334

```
333 Возвращает Hash()
```

<a id="sym-823500"></a>

## JobArg_TileInfo::JobArg_TileInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 341 · function

```
JobArg_TileInfo::JobArg_TileInfo(FTileInfo InValue,const ResourceBindInfo & BindInfo)
```

AST · строки 341–341

```
341 Инициализирует — : JobArg_Struct<FTileInfo>(InValue, BindInfo)
341 Пустое тело функции.
```

<a id="sym-823501"></a>

## JobArg_TileInfo::JobArg_TileInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 342 · function

```
JobArg_TileInfo::JobArg_TileInfo(FTileInfo InValue,const char * TargetName)
```

AST · строки 342–342

```
342 Инициализирует — : JobArg_Struct<FTileInfo>(InValue, TargetName)
342 Пустое тело функции.
```

<a id="sym-823502"></a>

## JobArg_TileInfo::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 344 · prototype

```
UE_API AsyncJobArgResultPtr JobArg_TileInfo::Bind(JobArgBindInfo JobBindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823417)

<a id="sym-823503"></a>

## JobArg_TileInfo::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 346 · prototype

```
UE_API AsyncJobArgResultPtr JobArg_TileInfo::Unbind(JobArgBindInfo JobBindInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823418)

<a id="sym-823504"></a>

## JobArg_TileInfo::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 348 · prototype

```
UE_API CHashPtr JobArg_TileInfo::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823419)

<a id="sym-823505"></a>

## JobArg_TileInfo::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 350 · prototype

```
UE_API CHashPtr JobArg_TileInfo::TileHash(uint32 TileX,uint32 TileY) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823420)

<a id="sym-823506"></a>

## JobArg_ForceTiling::~JobArg_ForceTiling

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 366 · prototype

```
JobArg_ForceTiling::~JobArg_ForceTiling()
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823507"></a>

## JobArg_ForceTiling::Bind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 368 · function

```
AsyncJobArgResultPtr JobArg_ForceTiling::Bind(JobArgBindInfo JobBindInfo)
```

AST · строки 368–370

```
369 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823508"></a>

## JobArg_ForceTiling::Unbind

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 372 · function

```
AsyncJobArgResultPtr JobArg_ForceTiling::Unbind(JobArgBindInfo JobBindInfo)
```

AST · строки 372–374

```
373 Возвращает cti::make_ready_continuable(std::make_shared<JobArgResult>())
```

<a id="sym-823509"></a>

## JobArg_ForceTiling::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 376 · prototype

```
UE_API CHashPtr JobArg_ForceTiling::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823421)

<a id="sym-823510"></a>

## JobArg_ForceTiling::TileHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 377 · prototype

```
UE_API CHashPtr JobArg_ForceTiling::TileHash(uint32 TileX,uint32 TileY) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823422)

<a id="sym-823511"></a>

## WithIgnoreDesc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 407 · function

```
JobArgPtr WithIgnoreDesc(JobArgPtr Arg,bool bIgnoreDesc=true)
```

AST · строки 407–411

```
409 Вызывает Arg->WithIgnoreDesc(bIgnoreDesc)
410 Возвращает Arg
```

<a id="sym-823512"></a>

## WithIgnoreHash

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 413 · function

```
JobArgPtr WithIgnoreHash(JobArgPtr Arg,bool bIgnoreHash=true)
```

AST · строки 413–417

```
415 Вызывает Arg->WithIgnoreHash(bIgnoreHash)
416 Возвращает Arg
```

<a id="sym-823513"></a>

## WithUnbounded

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobArgs.h, строка 419 · function

```
JobArgPtr WithUnbounded(JobArgPtr Arg,bool bUnbounded=true)
```

AST · строки 419–423

```
421 Вызывает Arg->WithUnbounded(bUnbounded)
422 Возвращает Arg
```

<a id="sym-823514"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogBatch)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823515"></a>

## JobBatch::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 14 · function

```
std::shared_ptr<JobBatch> JobBatch::Create(const FInvalidationDetails & details)
```

AST · строки 14–19

```
16 Объявляет — auto Batch = std::make_shared<JobBatch>(details);
17 Вызывает Batch->GetCycle()->SetBatch(Batch)
18 Возвращает Batch
```

<a id="sym-823516"></a>

## JobBatch::JobBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 23 · function

```
JobBatch::JobBatch(const FInvalidationDetails & Details)
```

AST · строки 23–28

```
24 Инициализирует — : FrameId(TextureGraphEngine::GetFrameId()) , BatchId(++JobBatch::GBatchId) , Cycle(std::make_shared<MixUpdateCycle>(Details))
27 Пустое тело функции.
```

<a id="sym-823517"></a>

## JobBatch::~JobBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 30 · function

```
JobBatch::~JobBatch()
```

AST · строки 30–38

```
32 Вызывает AllJobs.clear()
35 Записывает в Cycle значение nullptr
37 Вызывает UE_LOGF(LogBatch, VeryVerbose, "DELETING Batch: %llu", BatchId)
```

<a id="sym-823518"></a>

## JobBatch::BeginQueue_Native

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 40 · function

```
AsyncJobResultPtr JobBatch::BeginQueue_Native(JobPriorityQueue & InQueue)
```

AST · строки 40–155

```
43 Объявляет — FScopeLock Lock(&Mutex);
45 Если (!InQueue.size())
47   Вызывает EndBatch()
49   Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
53 Объявляет — JobRunInfo RunInfoDefault;
54 Записывает в RunInfoDefault.JobScheduler значение TextureGraphEngine::GetScheduler()
55 Записывает в RunInfoDefault.Dev значение Device_FX::Get()
56 Записывает в RunInfoDefault.Batch значение this
57 Записывает в RunInfoDefault.Cycle значение Cycle
59 Объявляет — std::vector<JobPtr> Jobs = InQueue.to_vector();
62 Объявляет — FScopeLock lock(&Mutex);
64 Вызывает UE_LOGF(LogBatch, VeryVerbose, "Preparing phase for Batch: %llu, Num Jobs: %llu", BatchId, Jobs.size())
66 Объявляет — size_t Index = 0;
67 Цикл с условием — while (InQueue.size())
69   Объявляет — JobPtr JobObj = InQueue.top();
70   Вызывает InQueue.pop()
71   Записывает в Jobs[Index++] значение JobObj
75 Возвращает cti::make_continuable<JobResultPtr>([this, Jobs, RunInfoDefault](auto&& promise) mutable { UE_LOGF(LogBatch, VeryVerbose, "Beginning Batch: %llu, Num Jobs: %llu", BatchId, Jobs.size()); auto StartIter = Jobs.begin(); auto EndIter = Jobs.end(); int64 NumItems = 0; /// First of all we create all the additional dependencies that might be need for each JobObj. /// These need to be done completely first, because they may have complicated chains that /// may require an elevation of the priority. If those Jobs have already been added to the priority /// queue on the Device, then fixing the priority is not going to work, because of the way the /// std::priority_queue works. /// Therefore, we must know beforehand, ALL the Jobs and their respective priorities against /// each other. Only then, will be be able to ensure that things run smoothly for (auto Iter = StartIter; Iter < EndIter; Iter++) { JobPtr JobObj = *Iter; if (!JobObj->IsDone()) { UE_LOGF(LogJob, VeryVerbose, "Batch processing: %ls", *JobObj->GetTransform()->GetName()); /// Copy the default JobRunInfo RunInfo = RunInfoDefault; RunInfo.Dev = JobObj->GetTransform()->TargetDevice(0); RunInfo.ThisJob = JobObj; JobPtrVec Prior, After; JobObj->GetDependencies(Prior, After, RunInfo); NumItems += (Prior.size() + After.size()) + 1; /// +1 for the main JobObj } } AllJobs.reserve(NumItems); JobsFinished.reserve(NumItems); NumJobsRunning = NumItems; AllJobs.clear(); int64 JobId = 0; /// Queue all the Jobs for (auto iter = StartIter; iter < EndIter; iter++) { JobPtr JobObj = *iter; check(!JobObj->IsDone()); UE_LOGF(LogJob, VeryVerbose, "Batch processing: %ls", *JobObj->GetTransform()->GetName()); JobPtrVec& Prior = JobObj->GeneratedPriorJobs(); JobPtrVec& After = JobObj->GeneratedAfterJobs(); for (JobPtr PriorJob : Prior) { PriorJob->SetJobId(JobId++); AddNativeJob_Now(PriorJob, true); } JobObj->SetJobId(JobId++); AddNativeJob_Now(JobObj, true); for (JobPtr AfterJob : After) { AfterJob->SetJobId(JobId++); AddNativeJob_Now(AfterJob, true); } Prior.clear(); After.clear(); } check(JobId == NumItems); promise.set_value(std::make_shared<JobResult>()); })
```

<a id="sym-823519"></a>

## JobBatch::BeginQueue_Native::__anon468a9b080102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 76 · function

```
JobBatch::BeginQueue_Native::__anon468a9b080102(auto&& promise)
```

Лямбда AST · строки 76–154

```
75 Захват лямбды — [this, Jobs, RunInfoDefault]
77 Вызывает UE_LOGF(LogBatch, VeryVerbose, "Beginning Batch: %llu, Num Jobs: %llu", BatchId, Jobs.size())
79 Объявляет — auto StartIter = Jobs.begin();
80 Объявляет — auto EndIter = Jobs.end();
82 Объявляет — int64 NumItems = 0;
91 Цикл — for (auto Iter = StartIter; Iter < EndIter; Iter++)
93   Объявляет — JobPtr JobObj = *Iter;
95   Если (!JobObj->IsDone())
97     Вызывает UE_LOGF(LogJob, VeryVerbose, "Batch processing: %ls", *JobObj->GetTransform()->GetName())
100     Объявляет — JobRunInfo RunInfo = RunInfoDefault;
101     Записывает в RunInfo.Dev значение JobObj->GetTransform()->TargetDevice(0)
102     Записывает в RunInfo.ThisJob значение JobObj
104     Объявляет — JobPtrVec Prior, After;
106     Вызывает JobObj->GetDependencies(Prior, After, RunInfo)
108     Обновляет NumItems операцией += с (Prior.size() + After.size()) + 1
112 Вызывает AllJobs.reserve(NumItems)
113 Вызывает JobsFinished.reserve(NumItems)
115 Записывает в NumJobsRunning значение NumItems
116 Вызывает AllJobs.clear()
118 Объявляет — int64 JobId = 0;
121 Цикл — for (auto iter = StartIter; iter < EndIter; iter++)
123   Объявляет — JobPtr JobObj = *iter;
125   Вызывает check(!JobObj->IsDone())
127   Вызывает UE_LOGF(LogJob, VeryVerbose, "Batch processing: %ls", *JobObj->GetTransform()->GetName())
129   Объявляет — JobPtrVec& Prior = JobObj->GeneratedPriorJobs();
130   Объявляет — JobPtrVec& After = JobObj->GeneratedAfterJobs();
132   Перебор — for (JobPtr PriorJob : Prior)
134     Вызывает PriorJob->SetJobId(JobId++)
135     Вызывает AddNativeJob_Now(PriorJob, true)
138   Вызывает JobObj->SetJobId(JobId++)
139   Вызывает AddNativeJob_Now(JobObj, true)
141   Перебор — for (JobPtr AfterJob : After)
143     Вызывает AfterJob->SetJobId(JobId++)
144     Вызывает AddNativeJob_Now(AfterJob, true)
147   Вызывает Prior.clear()
148   Вызывает After.clear()
151 Вызывает check(JobId == NumItems)
153 Вызывает promise.set_value(std::make_shared<JobResult>())
```

<a id="sym-823520"></a>

## JobBatch::EndBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 157 · function

```
void JobBatch::EndBatch()
```

AST · строки 157–190

```
159 Записывает в EndTime значение Util::Time()
160 Записывает в bIsFinished значение true
162 Вызывает PrintJobTimings()
164 Если (!OnAllJobsDoneCallbacks.empty())
168   Вызывает Util::OnThread(ENamedThreads::GameThread, [this]() mutable { for (size_t CallbackIndex = 0; CallbackIndex < OnAllJobsDoneCallbacks.size(); CallbackIndex++) { OnAllJobsDoneCallback Callback = std::move(OnAllJobsDoneCallbacks[CallbackIndex]); if (Callback) Callback(this); } OnAllJobsDoneCallbacks.clear(); Cycle->End(); })
184 Иначе
187   Вызывает Cycle->End()
```

<a id="sym-823521"></a>

## JobBatch::EndBatch::__anon468a9b080202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 170 · function

```
JobBatch::EndBatch::__anon468a9b080202()
```

Лямбда AST · строки 170–182

```
169 Захват лямбды — [this]
171 Цикл — for (size_t CallbackIndex = 0; CallbackIndex < OnAllJobsDoneCallbacks.size(); CallbackIndex++)
173   Объявляет — OnAllJobsDoneCallback Callback = std::move(OnAllJobsDoneCallbacks[CallbackIndex]);
175   Если (Callback)
176     Вызывает Callback(this)
179 Вызывает OnAllJobsDoneCallbacks.clear()
181 Вызывает Cycle->End()
```

<a id="sym-823522"></a>

## JobBatch::AddNativeJob_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 192 · function

```
void JobBatch::AddNativeJob_Now(JobPtr JobObj,bool AddToAllJobs)
```

AST · строки 192–214

```
194 Вызывает check(IsInGameThread())
196 Вызывает JobObj->SetBatchId(BatchId)
198 Если (!JobObj->IsDone())
200   Вызывает JobObj->FixPriorities()
202   Вызывает JobObj->SetIsAsync(bIsAsync)
203   Вызывает JobObj->GetRunInfo().Dev->AddNativeTask(JobObj)
204   Вызывает JobsFinished.push_back(false)
206   Если (JobObj->GetRunInfo().Batch == this)
208     Если (AddToAllJobs)
209       Вызывает AllJobs.push_back(JobObj)
212 Иначе
213   Вызывает JobsFinished.push_back(true)
```

<a id="sym-823523"></a>

## JobBatch::SetCaptureRenderDoc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 216 · function

```
void JobBatch::SetCaptureRenderDoc(bool CaptureRenderDoc)
```

Выполняет присваивание bCaptureRenderDoc из CaptureRenderDoc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в bCaptureRenderDoc значение CaptureRenderDoc
```

<a id="sym-823524"></a>

## JobBatch::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 221 · function

```
AsyncJobResultPtr JobBatch::Exec(OnAllJobsDoneCallback callback)
```

AST · строки 221–273

```
223 Вызывает check(IsInGameThread())
226 Записывает в bIsLocked значение true
228 Вызывает SCOPE_CYCLE_COUNTER(STAT_JobBatch_Exec)
230 Записывает в StartTime значение -1
232 Вызывает Cycle->Begin()
235 Записывает в NumJobsRunning значение 0
236 Вызывает check(!bIsFinished)
238 Если (callback)
239   Вызывает OnAllJobsDoneCallbacks.push_back(std::move(callback))
242 Если (IsCaptureRenderDoc())
244   Объявляет — JobUPtr BeginJob = T_BeginRenderCapture::CreateJob(Cycle, 0);
245   Вызывает BeginJob->SetPriority((int32)E_Priority::kHighest, false)
246   Объявляет — JobUPtr EndJob = T_EndRenderCapture::CreateJob(Cycle, 0);
248   Вызывает Queue.addBeginAndEnd(std::move(BeginJob), std::move(EndJob))
251 Записывает в AllJobs значение Queue.to_vector()
254 Вызывает UE_LOGF(LogBatch, VeryVerbose, "Running Batch: %llu [Count: %llu]", BatchId, Queue.size())
262 Возвращает BeginQueue_Native(Queue) .then([this](JobResultPtr Result) { UE_LOGF(LogBatch, VeryVerbose, "All Jobs queued and prepared for Batch: %llu", BatchId); return Result; }) .fail([this](std::exception_ptr e) { UE_LOGF(LogBatch, Error, "Exception while running Batch: %llu", BatchId); })
```

<a id="sym-823525"></a>

## JobBatch::Exec::__anon468a9b080302

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 264 · function

```
JobBatch::Exec::__anon468a9b080302(JobResultPtr Result)
```

Лямбда AST · строки 264–267

```
263 Захват лямбды — [this]
265 Вызывает UE_LOGF(LogBatch, VeryVerbose, "All Jobs queued and prepared for Batch: %llu", BatchId)
266 Возвращает Result
```

<a id="sym-823526"></a>

## JobBatch::Exec::__anon468a9b080402

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 269 · function

```
JobBatch::Exec::__anon468a9b080402(std::exception_ptr e)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — [this]
270 Вызывает UE_LOGF(LogBatch, Error, "Exception while running Batch: %llu", BatchId)
```

<a id="sym-823527"></a>

## JobBatch::IsLocked

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 275 · function

```
bool JobBatch::IsLocked() const
```

Возвращает результат bIsLocked.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает bIsLocked.load()
```

<a id="sym-823528"></a>

## JobBatch::Terminate

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 280 · function

```
void JobBatch::Terminate()
```

AST · строки 280–290

```
282 Цикл — for (size_t ji = 0; ji < JobsFinished.size(); ji++)
284   Если (!JobsFinished[ji])
286     Объявляет — JobPtr JobObj = AllJobs[ji];
287     Вызывает JobObj->Terminate()
```

<a id="sym-823529"></a>

## JobBatch::AddJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 292 · function

```
JobPtrW JobBatch::AddJob(JobUPtr job_)
```

AST · строки 292–310

```
294 Вызывает check(IsInGameThread())
296 Вызывает check(!bIsLocked)
298 Объявляет — JobPtr JobObj = std::move(job_);
299 Вызывает JobObj->SetQueueId(0)
300 Вызывает JobObj->SetJobId(Queue.size())
302 Если (!JobObj->GetMix())
303   Вызывает JobObj->SetMix(Cycle->GetMix())
305 Вызывает UE_LOGF(LogBatch, Verbose, "Job added: [Job ID: %lld, Batch Id: %llu, Name: %ls]", JobObj->GetJobId(), BatchId, * JobObj->GetName())
307 Вызывает Queue.add(JobObj)
309 Возвращает JobPtrW(JobObj)
```

<a id="sym-823530"></a>

## JobBatch::RemoveJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 312 · function

```
void JobBatch::RemoveJob(JobPtrW JobObjW)
```

AST · строки 312–321

```
315 Если (JobObjW.expired())
316   Завершает вызов без значения
318 Объявляет — JobPtr JobObj = JobObjW.lock();
319 Вызывает UE_LOGF(LogBatch, Verbose, "Job removed: [Job ID: %lld, Batch Id: %llu, Name: %ls]", JobObj->GetJobId(), BatchId, * JobObj->GetName())
320 Вызывает Queue.remove(JobObj)
```

<a id="sym-823531"></a>

## JobBatch::DebugDumpUnfinishedJobs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 323 · function

```
void JobBatch::DebugDumpUnfinishedJobs()
```

AST · строки 323–343

```
325 Если (NumJobsRunning <= 0)
326   Завершает вызов без значения
328 Вызывает UE_LOGF(LogBatch, Verbose, "=== Offending Jobs Batch: %llu ===", BatchId)
330 Цикл — for (size_t ji = 0; ji < JobsFinished.size(); ji++)
332   Если (!JobsFinished[ji])
334     Объявляет — JobPtr JobObj = AllJobs[ji];
335     Вызывает UE_LOGF(LogBatch, Verbose, "    - Job [IsDone: %ls, IsCulled: %ls, HasStarted: %ls] : %ls", (JobObj->IsDone() ? TEXT("Yes") : TEXT(" No")), (JobObj->IsCulled() ? TEXT("Yes") : TEXT(" No")), (JobObj->GetStats().BeginNativeTime > 0 ? TEXT("Yes") : TEXT(" No")), *JobObj->GetName() )
```

<a id="sym-823532"></a>

## JobBatch::PrintJobTimings

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 345 · function

```
void JobBatch::PrintJobTimings() const
```

AST · строки 345–362

```
347 Вызывает UE_LOGF(LogBatch, VeryVerbose, "----------- BEGIN TIMINGS Batch: %llu -----------", BatchId)
349 Цикл — for (size_t JobIndex = 0; JobIndex < AllJobs.size(); JobIndex++)
351   Объявляет — JobPtr JobObj = AllJobs[JobIndex];
354   Если (!JobObj->IsCulled())
356     Объявляет — FString timingStr = JobObj->GetRunTimings(StartTime);
357     Вызывает UE_LOGF(LogBatch, VeryVerbose, "    - Job Timings: %ls [%ls]", *timingStr, *JobObj->GetName())
361 Вызывает UE_LOGF(LogBatch, VeryVerbose, "------------ END TIMINGS Batch: %llu ------------", BatchId)
```

<a id="sym-823533"></a>

## JobBatch::OnJobDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 364 · function

```
void JobBatch::OnJobDone(Job * JobObj,int64 JobId)
```

AST · строки 364–393

```
366 Если (StartTime < 0)
367   Записывает в StartTime значение Util::Time()
369 Если (JobId < 0 || JobId > (int64)JobsFinished.size())
370   Завершает вызов без значения
372 Вызывает check(!JobObj || JobObj->GetRunInfo().Batch == this)
374 Вызывает UE_LOGF(LogBatch, VeryVerbose, "Finished JobObj id: %lld [Total: %d]", JobId, (int32)JobsFinished.size())
376 Если (JobsFinished[JobId] == false)
378   Объявляет — auto NumJobsAlive = --NumJobsRunning;
379   Вызывает check(JobId < (int64)NumJobs())
380   Вызывает check(NumJobsAlive >= 0)
382   Вызывает UE_LOGF(LogBatch, VeryVerbose, "Job done: %lld [Num left: %d, Batch Id: %llu]", JobId, (uint32)NumJobsAlive, BatchId)
384   Записывает в JobsFinished[JobId] значение true
387   Если (NumJobsAlive <= 0)
389     Вызывает UE_LOGF(LogBatch, VeryVerbose, "All Jobs done for Batch: %llu", BatchId)
390     Вызывает EndBatch()
```

<a id="sym-823534"></a>

## JobBatch::OnDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 395 · function

```
void JobBatch::OnDone(OnAllJobsDoneCallback Callback)
```

AST · строки 395–400

```
397 Вызывает check(IsInGameThread())
398 Вызывает checkf(Callback, TEXT("Attempting to call an unbound TFuncti----------on!"))
399 Вызывает OnAllJobsDoneCallbacks.push_back(std::move(Callback))
```

<a id="sym-823535"></a>

## JobBatch::ResetForReplay

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.cpp, строка 402 · function

```
void JobBatch::ResetForReplay(int32 JobId)
```

AST · строки 402–425

```
404 Объявляет — FScopeLock lock(&Mutex);
407 Записывает в bIsLocked значение false
408 Записывает в bIsFinished значение false
409 Операция — ReplayCount++
411 Если (JobId < 0)
413   Записывает в bNoCache значение true
415 Иначе
417   Записывает в bNoCache значение false
421 Перебор — for (auto JobObj : AllJobs)
423   Вызывает JobObj->ResetForReplay(JobId == JobObj->GetJobId())
```

<a id="sym-823536"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogBatch,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823537"></a>

## JobBatch::BeginQueue_Native

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 61 · prototype

```
UE_API AsyncJobResultPtr JobBatch::BeginQueue_Native(JobPriorityQueue & InQueue)
```

[Разбор связанной реализации](symbols-0824.md#sym-823518)

<a id="sym-823538"></a>

## JobBatch::EndBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 63 · prototype

```
UE_API void JobBatch::EndBatch()
```

[Разбор связанной реализации](symbols-0824.md#sym-823520)

<a id="sym-823539"></a>

## JobBatch::OnJobDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 66 · prototype

```
UE_API void JobBatch::OnJobDone(Job * JobObj,int64 JobId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823533)

<a id="sym-823540"></a>

## JobBatch::AddNativeJob_Now

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 67 · prototype

```
UE_API void JobBatch::AddNativeJob_Now(JobPtr JobObj,bool AddToAllJobs)
```

[Разбор связанной реализации](symbols-0824.md#sym-823522)

<a id="sym-823541"></a>

## JobBatch::PrintJobTimings

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 74 · prototype

```
UE_API void JobBatch::PrintJobTimings() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823532)

<a id="sym-823542"></a>

## JobBatch::JobBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 77 · prototype

```
UE_API JobBatch::JobBatch(const FInvalidationDetails & Details)
```

[Разбор связанной реализации](symbols-0824.md#sym-823516)

<a id="sym-823543"></a>

## JobBatch::~JobBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 78 · prototype

```
UE_API JobBatch::~JobBatch()
```

[Разбор связанной реализации](symbols-0824.md#sym-823517)

<a id="sym-823544"></a>

## JobBatch::Exec

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 80 · prototype

```
UE_API AsyncJobResultPtr JobBatch::Exec(OnAllJobsDoneCallback Callback=nullptr)
```

[Разбор связанной реализации](symbols-0824.md#sym-823524)

<a id="sym-823545"></a>

## JobBatch::AddJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 82 · prototype

```
UE_API JobPtrW JobBatch::AddJob(JobUPtr JobObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823529)

<a id="sym-823546"></a>

## JobBatch::RemoveJob

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 83 · prototype

```
UE_API void JobBatch::RemoveJob(JobPtrW JobObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823530)

<a id="sym-823547"></a>

## JobBatch::IsLocked

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 85 · prototype

```
UE_API bool JobBatch::IsLocked() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823527)

<a id="sym-823548"></a>

## JobBatch::ResetForReplay

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 87 · prototype

```
UE_API void JobBatch::ResetForReplay(int32 JobId=-1)
```

[Разбор связанной реализации](symbols-0824.md#sym-823535)

<a id="sym-823549"></a>

## JobBatch::SetCaptureRenderDoc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 90 · prototype

```
UE_API void JobBatch::SetCaptureRenderDoc(bool CaptureRenderDoc=true)
```

[Разбор связанной реализации](symbols-0824.md#sym-823523)

<a id="sym-823550"></a>

## JobBatch::DebugDumpUnfinishedJobs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 91 · prototype

```
UE_API void JobBatch::DebugDumpUnfinishedJobs()
```

[Разбор связанной реализации](symbols-0824.md#sym-823531)

<a id="sym-823551"></a>

## JobBatch::Terminate

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 93 · prototype

```
UE_API void JobBatch::Terminate()
```

[Разбор связанной реализации](symbols-0824.md#sym-823528)

<a id="sym-823552"></a>

## JobBatch::OnDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 94 · prototype

```
UE_API void JobBatch::OnDone(OnAllJobsDoneCallback Callback)
```

[Разбор связанной реализации](symbols-0824.md#sym-823534)

<a id="sym-823553"></a>

## JobBatch::IsCaptureRenderDoc

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 99 · function

```
bool JobBatch::IsCaptureRenderDoc() const
```

AST · строки 99–99

```
99 Возвращает bCaptureRenderDoc
```

<a id="sym-823554"></a>

## JobBatch::SetNoCache

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 100 · function

```
void JobBatch::SetNoCache(bool bInNoCache)
```

Выполняет присваивание bNoCache из bInNoCache. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–100

```
100 Записывает в bNoCache значение bInNoCache
```

<a id="sym-823555"></a>

## JobBatch::IsNoCache

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 101 · function

```
bool JobBatch::IsNoCache() const
```

AST · строки 101–101

```
101 Возвращает bNoCache
```

<a id="sym-823556"></a>

## JobBatch::GetCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 102 · function

```
std::shared_ptr<MixUpdateCycle> JobBatch::GetCycle() const
```

Границы Ctags · строки 102–102

```
102 Возвращает Cycle
```

<a id="sym-823557"></a>

## JobBatch::NumJobs

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 103 · function

```
size_t JobBatch::NumJobs() const
```

Возвращает результат AllJobs.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает AllJobs.size()
```

<a id="sym-823558"></a>

## JobBatch::GetFrameId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 104 · function

```
uint64 JobBatch::GetFrameId() const
```

AST · строки 104–104

```
104 Возвращает FrameId
```

<a id="sym-823559"></a>

## JobBatch::GetBatchId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 105 · function

```
uint64 JobBatch::GetBatchId() const
```

AST · строки 105–105

```
105 Возвращает BatchId
```

<a id="sym-823560"></a>

## JobBatch::GetJobAt

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 107 · function

```
JobPtrW JobBatch::GetJobAt(uint64_t jobNum) const
```

AST · строки 107–107

```
107 Возвращает (AllJobs.size() > jobNum ? AllJobs[jobNum] : JobPtrW())
```

<a id="sym-823561"></a>

## JobBatch::GetStartTime

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 108 · function

```
double JobBatch::GetStartTime() const
```

AST · строки 108–108

```
108 Возвращает StartTime
```

<a id="sym-823562"></a>

## JobBatch::GetEndTime

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 109 · function

```
double JobBatch::GetEndTime() const
```

AST · строки 109–109

```
109 Возвращает EndTime
```

<a id="sym-823563"></a>

## JobBatch::GetReplayCount

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 110 · function

```
int32 JobBatch::GetReplayCount() const
```

AST · строки 110–110

```
110 Возвращает ReplayCount
```

<a id="sym-823564"></a>

## JobBatch::GetNumJobsRunning

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 111 · function

```
uint32 JobBatch::GetNumJobsRunning() const
```

AST · строки 111–111

```
111 Возвращает NumJobsRunning
```

<a id="sym-823565"></a>

## JobBatch::WasGeneratedFromIdleService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 113 · function

```
bool JobBatch::WasGeneratedFromIdleService() const
```

AST · строки 113–113

```
113 Возвращает bIsIdle
```

<a id="sym-823566"></a>

## JobBatch::IsIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 114 · function

```
bool & JobBatch::IsIdle()
```

Границы Ctags · строки 114–114

```
114 Возвращает bIsIdle
```

<a id="sym-823567"></a>

## JobBatch::IsFinished

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 115 · function

```
bool JobBatch::IsFinished() const
```

AST · строки 115–115

```
115 Возвращает bIsFinished
```

<a id="sym-823568"></a>

## JobBatch::SetAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 116 · function

```
void JobBatch::SetAsync(bool bIsAsyncIn)
```

Выполняет присваивание bIsAsync из bIsAsyncIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 116–116

```
116 Записывает в bIsAsync значение bIsAsyncIn
```

<a id="sym-823569"></a>

## JobBatch::IsAsync

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 117 · function

```
bool JobBatch::IsAsync() const
```

AST · строки 117–117

```
117 Возвращает bIsAsync
```

<a id="sym-823570"></a>

## JobBatch::CurrentBatchId

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 122 · function

```
uint64 JobBatch::CurrentBatchId()
```

AST · строки 122–122

```
122 Возвращает GBatchId
```

<a id="sym-823571"></a>

## JobBatch::Create

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobBatch.h, строка 123 · prototype

```
UE_API std::shared_ptr<JobBatch> JobBatch::Create(const FInvalidationDetails & details)
```

[Разбор связанной реализации](symbols-0824.md#sym-823515)

<a id="sym-823572"></a>

## JobResult::JobResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobCommon.h, строка 48 · function

```
JobResult::JobResult()
```

AST · строки 48–48

```
48 Инициализирует — : BlobObj(BlobRef())
48 Пустое тело функции.
```

<a id="sym-823573"></a>

## JobResult::JobResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobCommon.h, строка 49 · function

```
JobResult::JobResult(BlobRef NewBlobObj,CHashPtr NewHashValue)
```

AST · строки 49–49

```
49 Инициализирует — : BlobObj(NewBlobObj), HashValue(NewHashValue)
49 Пустое тело функции.
```

<a id="sym-823574"></a>

## JobResult::~JobResult

Plugins/TextureGraph/Source/TextureGraphEngine/Job/JobCommon.h, строка 50 · prototype

```
UE_API JobResult::~JobResult()
```

[Разбор связанной реализации](symbols-0824.md#sym-823243)

<a id="sym-823575"></a>

## MinMaxService::MinMaxService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MinMaxService.cpp, строка 9 · function

```
MinMaxService::MinMaxService()
```

AST · строки 9–11

```
9 Инициализирует — : BlobHelperService(TEXT("MinMax"))
10 Пустое тело функции.
```

<a id="sym-823576"></a>

## MinMaxService::~MinMaxService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MinMaxService.cpp, строка 13 · function

```
MinMaxService::~MinMaxService()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-823577"></a>

## MinMaxService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MinMaxService.cpp, строка 17 · function

```
AsyncJobResultPtr MinMaxService::Tick()
```

AST · строки 17–74

```
19 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Svc_MinMax::Tick")
21 Объявляет — static constexpr size_t MaxBlobs = 8;
22 Объявляет — BlobPtr BlobObjs[MaxBlobs] = { 0 };
23 Объявляет — size_t NumBlobs = 0;
25 Объявляет — auto Iter = Blobs.begin();
26 Объявляет — auto StartIter = Iter;
28 Цикл с условием — while (!TextureGraphEngine::IsDestroying() && NumBlobs < MaxBlobs && Blobs.size() > 0 && Iter != Blobs.end())
30   Объявляет — BlobPtr BlobObj = *Iter;
32   Если (BlobObj)
35     Вызывает check(!BlobObj->IsLateBound())
37     Записывает в BlobObjs[NumBlobs] значение BlobObj
38     Операция — NumBlobs++
41   Операция — Iter++
44 Объявляет — auto EndIter = Iter;
47 Если (EndIter != StartIter)
48   Вызывает Blobs.erase(StartIter, EndIter)
50 Если (NumBlobs > 0)
53   Объявляет — FInvalidationDetails Details(UMix::NullMix());
54   Вызывает Details.All()
56   Объявляет — JobBatchPtr Batch = JobBatch::Create(Details);
57   Записывает в Batch->IsIdle() значение true
59   Объявляет — SceneTargetUpdatePtr Target = std::make_shared<MixTargetUpdate>(Details.Mix, 0);
60   Вызывает Batch->GetCycle()->AddTarget(Target)
63   Цикл — for (size_t BlobIndex = 0; BlobIndex < NumBlobs; BlobIndex++)
65     Объявляет — TiledBlobPtr BlobObj = TiledBlob::AsTiledBlob(BlobObjs[BlobIndex]);
66     Вызывает T_MinMax::Create(Batch->GetCycle(), BlobObj, 0, false)
70   Вызывает TextureGraphEngine::GetScheduler()->AddBatch(Batch)
73 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-823578"></a>

## MinMaxService::MinMaxService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MinMaxService.h, строка 21 · prototype

```
UE_API MinMaxService::MinMaxService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823575)

<a id="sym-823579"></a>

## MinMaxService::~MinMaxService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MinMaxService.h, строка 22 · prototype

```
UE_API MinMaxService::~MinMaxService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823576)

<a id="sym-823580"></a>

## MinMaxService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MinMaxService.h, строка 24 · prototype

```
UE_API AsyncJobResultPtr MinMaxService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823577)

<a id="sym-823581"></a>

## MipMapService::MipMapService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MipMapService.cpp, строка 9 · function

```
MipMapService::MipMapService()
```

AST · строки 9–11

```
9 Инициализирует — : BlobHelperService(TEXT("MipMap_Gen"))
10 Пустое тело функции.
```

<a id="sym-823582"></a>

## MipMapService::~MipMapService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MipMapService.cpp, строка 13 · function

```
MipMapService::~MipMapService()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-823583"></a>

## MipMapService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MipMapService.cpp, строка 17 · function

```
AsyncJobResultPtr MipMapService::Tick()
```

AST · строки 17–74

```
19 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Svc_MipMap::Tick")
21 Объявляет — static constexpr size_t MaxBlobs = 8;
22 Объявляет — BlobPtr BlobObjs[MaxBlobs] = { 0 };
23 Объявляет — size_t NumBlobs = 0;
25 Объявляет — auto Iter = Blobs.begin();
26 Объявляет — auto StartIter = Iter;
28 Цикл с условием — while (!TextureGraphEngine::IsDestroying() && NumBlobs < MaxBlobs && Blobs.size() > 0 && Iter != Blobs.end())
30   Объявляет — BlobPtr BlobObj = *Iter;
32   Если (BlobObj)
35     Вызывает check(!BlobObj->IsLateBound())
37     Записывает в BlobObjs[NumBlobs] значение BlobObj
38     Операция — NumBlobs++
41   Операция — Iter++
44 Объявляет — auto EndIter = Iter;
47 Если (EndIter != StartIter)
48   Вызывает Blobs.erase(StartIter, EndIter)
50 Если (NumBlobs > 0)
53   Объявляет — FInvalidationDetails Details(UMix::NullMix());
54   Вызывает Details.All()
56   Объявляет — JobBatchPtr Batch = JobBatch::Create(Details);
57   Записывает в Batch->IsIdle() значение true
59   Объявляет — SceneTargetUpdatePtr target = std::make_shared<MixTargetUpdate>(Details.Mix, 0);
60   Вызывает Batch->GetCycle()->AddTarget(target)
63   Цикл — for (size_t BlobIndex = 0; BlobIndex < NumBlobs; BlobIndex++)
65     Объявляет — TiledBlobPtr BlobObj = TiledBlob::AsTiledBlob(BlobObjs[BlobIndex]);
66     Вызывает T_MipMap::Create(Batch->GetCycle(), BlobObj, 0)
70   Вызывает TextureGraphEngine::GetScheduler()->AddBatch(Batch)
73 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-823584"></a>

## MipMapService::MipMapService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MipMapService.h, строка 21 · prototype

```
UE_API MipMapService::MipMapService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823581)

<a id="sym-823585"></a>

## MipMapService::~MipMapService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MipMapService.h, строка 22 · prototype

```
UE_API MipMapService::~MipMapService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823582)

<a id="sym-823586"></a>

## MipMapService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/MipMapService.h, строка 24 · prototype

```
UE_API AsyncJobResultPtr MipMapService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823583)

<a id="sym-823587"></a>

## Scheduler::Scheduler

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 16 · function

```
Scheduler::Scheduler()
```

AST · строки 16–41

```
18 Записывает в ObserverSource значение std::make_shared<SchedulerObserverSource>()
20 Объявляет — TempHashServicePtr TempHashSPtr = std::make_shared<TempHashService>();
21 Объявляет — BlobHasherServicePtr BlobHasherSPtr = std::make_shared<BlobHasherService>();
22 Объявляет — DeviceTransferServicePtr DeviceTransferSPtr = std::make_shared<DeviceTransferService>();
23 Объявляет — ThumbnailsServicePtr ThumbnailsSPtr = std::make_shared<ThumbnailsService>();
24 Объявляет — MipMapServicePtr MipmapSPtr = std::make_shared<MipMapService>();
25 Объявляет — MinMaxServicePtr MinmaxSPtr = std::make_shared<MinMaxService>();
26 Объявляет — HistogramServicePtr HistogramSPtr = std::make_shared<HistogramService>();
28 Записывает в BlobHasherServiceObj значение BlobHasherSPtr
29 Записывает в DeviceTransferServiceObj значение DeviceTransferSPtr
30 Записывает в ThumbnailsServiceObj значение ThumbnailsSPtr
31 Записывает в MipMapServiceObj значение MipmapSPtr
32 Записывает в MinMaxServiceObj значение MinmaxSPtr
33 Записывает в HistogramServiceObj значение HistogramSPtr
35 Вызывает AddIdleService(BlobHasherSPtr)
37 Вызывает AddIdleService(ThumbnailsSPtr)
38 Вызывает AddIdleService(MipmapSPtr)
39 Вызывает AddIdleService(MinmaxSPtr)
40 Вызывает AddIdleService(HistogramSPtr)
```

<a id="sym-823588"></a>

## Scheduler::~Scheduler

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 43 · function

```
Scheduler::~Scheduler()
```

AST · строки 43–52

```
45 Записывает в bIsRunning значение false
46 Вызывает StopServices()
49 Вызывает std::this_thread::sleep_for(std::chrono::milliseconds((int)IdleBatchTimeLimit * 2))
51 Вызывает Stop()
```

<a id="sym-823589"></a>

## Scheduler::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 54 · function

```
void Scheduler::Update(float dt)
```

AST · строки 54–215

```
56 Вызывает SCOPE_CYCLE_COUNTER(STAT_Scheduler_Update)
57 Вызывает check(IsInGameThread())
60 Если (TimeSinceIdle < 0.001)
61   Записывает в TimeSinceIdle значение Util::Time()
63 Если (TimeSinceIdleBatchRan < 0.001)
64   Записывает в TimeSinceIdleBatchRan значение Util::Time()
66 Если (!bIsRunning)
67   Вызывает Start()
69 Объявляет — double Delta = Util::TimeDelta(TimeSinceIdleBatchRan);
70 Если (Delta > IdleBusyTimeInterval)
72   Вызывает UpdateIdle(true, true)
73   Вызывает ObserverSource->UpdateIdle()
77 Объявляет — FScopeLock Lock(&CurrentBatchMutex);
78 Если (CurrentBatch)
80   Объявляет — double currentTime = Util::Time();
81   Объявляет — double delta = currentTime - CurrentBatchStartTime;
82   Объявляет — double timeoutLimit = !TextureGraphEngine::IsTestMode() ? CurrentBatchWarningLimit : CurrentBatchWarningLimit * 4.0;
84   Если (delta > timeoutLimit)
86     Вызывает UE_LOGF(LogBatch, Verbose, "Current Batch: %llu been running for %f ms [Max threshold: %f, Jobs: %u/%u]!", CurrentBatch->GetBatchId(), (float)delta, (float)CurrentBatchWarningLimit, CurrentBatch->GetNumJobsRunning(), (uint32)CurrentBatch->NumJobs())
89     Вызывает CurrentBatch->DebugDumpUnfinishedJobs()
93   Завершает вызов без значения
97 Объявляет — JobBatchPtr BatchToRun = nullptr;
99 Объявляет — FScopeLock Lock(&BatchMutex);
100 Если (Batches.size())
102   Записывает в BatchToRun значение Batches.front()
103   Вызывает Batches.pop_front()
106   Если (!TextureGraphEngine::IsTestMode() && Batches.size() >= 8)
111     Записывает в BatchToRun значение Batches.front()
112     Вызывает Batches.pop_front()
113     Объявляет — UMixInterface* CurrentBatchMix = BatchToRun->GetCycle()->GetMix();
116     Объявляет — auto Iter = Batches.begin();
117     Объявляет — JobBatchPtr LastMixBatch = BatchToRun;
119     Цикл с условием — while (Iter != Batches.end())
121       Объявляет — JobBatchPtr FutureBatch = *Iter;
123       Если (FutureBatch->GetCycle()->GetMix() == CurrentBatchMix)
125         Записывает в LastMixBatch значение *Iter
128       Операция — Iter++
132     Записывает в BatchToRun значение LastMixBatch
136     Записывает в Iter значение Batches.begin()
137     Цикл с условием — while (Iter != Batches.end())
139       Объявляет — JobBatchPtr FutureBatch = *Iter;
141       Если (FutureBatch->GetCycle()->GetMix() == CurrentBatchMix)
143         Вызывает BatchToRun->GetCycle()->MergeDetails(FutureBatch->GetCycle()->GetDetails())
144         Записывает в Iter значение Batches.erase(Iter)
146       Иначе
147         Операция — Iter++
153 Если (BatchToRun)
155   Объявляет — FScopeLock Lock(&CurrentBatchMutex);
156   Записывает в CurrentBatch значение BatchToRun
157   Записывает в CurrentBatchStartTime значение Util::Time()
161   Если (!CurrentBatch->WasGeneratedFromIdleService())
162     Записывает в TimeSinceIdle значение Util::Time()
164   Если (bCaptureNextBatch)
166     Вызывает CurrentBatch->SetCaptureRenderDoc(true)
167     Записывает в bCaptureNextBatch значение false
170   Вызывает CurrentBatch->Exec([this] (JobBatch*) /// Instead of passing it as an argument, JobBatch should be a return type; this is to keep it from cyclic dependancy { /// This closure will be called when all the jobs execution is really over /// tell the world through the observer /// Clear out the current Batch FScopeLock Lock(&CurrentBatchMutex); PreviousBatch = CurrentBatch; CurrentBatch = nullptr; if (PreviousBatch && !PreviousBatch->WasGeneratedFromIdleService()) TimeSinceIdle = Util::Time(); UE_LOGF(LogBatch, Verbose, "Scheduler, Batch fully queued: %llu. Triggering Observer::BatchJobsDone ...", PreviousBatch ? PreviousBatch->GetBatchId() : -1); ObserverSource->BatchJobsDone(PreviousBatch); /// Mark the current batch as done PreviousBatch->GetCycle()->GetDetails().BroadcastOnDone(); UE_LOGF(LogBatch, Verbose, "Scheduler Observer::BatchJobsDone finished for Batch: %llu", PreviousBatch ? PreviousBatch->GetBatchId() : -1); PreviousBatch = nullptr; }) .then([this]() { if (PreviousBatch && !PreviousBatch->WasGeneratedFromIdleService()) TimeSinceIdle = Util::Time(); UE_LOGF(LogBatch, Verbose, "Scheduler triggering Observer::BatchDone for Batch: %llu ...", PreviousBatch ? PreviousBatch->GetBatchId() : -1); ObserverSource->BatchDone(CurrentBatch); UE_LOGF(LogBatch, Verbose, "Scheduler Observer::BatchDone finished for Batch: %llu", PreviousBatch ? PreviousBatch->GetBatchId() : -1); })
204 Иначе
206   Записывает в Delta значение Util::TimeDelta(TimeSinceIdle)
207   Если (Delta > IdleTimeInterval)
209     Вызывает UpdateIdle(false)
212     Вызывает ObserverSource->UpdateIdle()
```

<a id="sym-823590"></a>

## Scheduler::Update::__anon40a0142a0102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 171 · function

```
Scheduler::Update::__anon40a0142a0102(JobBatch*)
```

Лямбда AST · строки 171–191

```
170 Захват лямбды — [this]
175 Объявляет — FScopeLock Lock(&CurrentBatchMutex);
176 Записывает в PreviousBatch значение CurrentBatch
177 Записывает в CurrentBatch значение nullptr
179 Если (PreviousBatch && !PreviousBatch->WasGeneratedFromIdleService())
180   Записывает в TimeSinceIdle значение Util::Time()
182 Вызывает UE_LOGF(LogBatch, Verbose, "Scheduler, Batch fully queued: %llu. Triggering Observer::BatchJobsDone ...", PreviousBatch ? PreviousBatch->GetBatchId() : -1)
184 Вызывает ObserverSource->BatchJobsDone(PreviousBatch)
187 Вызывает PreviousBatch->GetCycle()->GetDetails().BroadcastOnDone()
189 Вызывает UE_LOGF(LogBatch, Verbose, "Scheduler Observer::BatchJobsDone finished for Batch: %llu", PreviousBatch ? PreviousBatch->GetBatchId() : -1)
190 Записывает в PreviousBatch значение nullptr
```

<a id="sym-823591"></a>

## Scheduler::Update::__anon40a0142a0202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 193 · function

```
Scheduler::Update::__anon40a0142a0202()
```

Лямбда AST · строки 193–202

```
192 Захват лямбды — [this]
194 Если (PreviousBatch && !PreviousBatch->WasGeneratedFromIdleService())
195   Записывает в TimeSinceIdle значение Util::Time()
197 Вызывает UE_LOGF(LogBatch, Verbose, "Scheduler triggering Observer::BatchDone for Batch: %llu ...", PreviousBatch ? PreviousBatch->GetBatchId() : -1)
199 Вызывает ObserverSource->BatchDone(CurrentBatch)
201 Вызывает UE_LOGF(LogBatch, Verbose, "Scheduler Observer::BatchDone finished for Batch: %llu", PreviousBatch ? PreviousBatch->GetBatchId() : -1)
```

<a id="sym-823592"></a>

## Scheduler::SetCaptureRenderDocNextBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 217 · function

```
void Scheduler::SetCaptureRenderDocNextBatch(bool bCapture)
```

Выполняет присваивание bCaptureNextBatch из bCapture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в bCaptureNextBatch значение bCapture
```

<a id="sym-823593"></a>

## Scheduler::UpdateIdleBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 222 · function

```
AsyncJobResultPtr Scheduler::UpdateIdleBatch(size_t Index,bool bIsBusyUpdate)
```

AST · строки 222–246

```
224 Вызывает check(Index < IdleServices.size())
225 Объявляет — IdleServicePtr Batch = IdleServices[Index];
226 Объявляет — double StartTime = Util::Time();
227 Если (bIsBusyUpdate && !Batch->ShouldRunDuringBusyUpdate())
228   Возвращает cti::make_ready_continuable(std::make_shared<JobResult>())
230 Возвращает Batch->Tick().then([this, Batch, StartTime](JobResultPtr result) { double EndTime = Util::Time(); double Duration = EndTime - StartTime; bool bDidOffendTimeLimit = false; if (Duration > IdleBatchTimeLimit) { bDidOffendTimeLimit = true; UE_LOGF(LogBatch, Verbose, "Idle Batch [%ls] time limit offense @ %0.2f ms [Max: %0.2f ms]", *Batch->GetName(), (float)Duration, IdleBatchTimeLimit); } Batch->UpdateStats(EndTime, StartTime, bDidOffendTimeLimit); return result; })
```

<a id="sym-823594"></a>

## Scheduler::UpdateIdleBatch::__anon40a0142a0302

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 231 · function

```
Scheduler::UpdateIdleBatch::__anon40a0142a0302(JobResultPtr result)
```

Лямбда AST · строки 231–245

```
230 Захват лямбды — [this, Batch, StartTime]
232 Объявляет — double EndTime = Util::Time();
233 Объявляет — double Duration = EndTime - StartTime;
234 Объявляет — bool bDidOffendTimeLimit = false;
236 Если (Duration > IdleBatchTimeLimit)
238   Записывает в bDidOffendTimeLimit значение true
239   Вызывает UE_LOGF(LogBatch, Verbose, "Idle Batch [%ls] time limit offense @ %0.2f ms [Max: %0.2f ms]", *Batch->GetName(), (float)Duration, IdleBatchTimeLimit)
242 Вызывает Batch->UpdateStats(EndTime, StartTime, bDidOffendTimeLimit)
244 Возвращает result
```

<a id="sym-823595"></a>

## Scheduler::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 248 · function

```
void Scheduler::UpdateIdle(bool bForce,bool bIsBusyUpdate)
```

AST · строки 248–322

```
250 Если (bIsDisableIdle)
251   Завершает вызов без значения
253 Если (!bForce)
255   Объявляет — FScopeLock Lock(&CurrentBatchMutex);
258   Если (CurrentBatch)
259     Завершает вызов без значения
263 Если (TextureGraphEngine::IsTestMode())
264   Завершает вызов без значения
267 Если (!bForce)
270   Объявляет — FScopeLock Lock(&CurrentBatchMutex);
271   Если (CurrentBatch)
272     Завершает вызов без значения
275 Если (!bForce)
278   Объявляет — FScopeLock Lock(&BatchMutex);
279   Если (Batches.size())
280     Завершает вызов без значения
283 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Scheduler::UpdateIdle")
285 Если (TextureGraphEngine::IsDestroying())
286   Завершает вызов без значения
288 Объявляет — size_t NumIdleBatches = 0;
289 Записывает в TimeSinceIdleBatchRan значение Util::Time()
292 Объявляет — FScopeLock Lock(&IdlServiceMutex);
293 Записывает в NumIdleBatches значение IdleServices.size()
296 Объявляет — std::vector<AsyncJobResultPtr> Promises;
298 Если (!bIsBusyUpdate)
299   Вызывает Promises.emplace_back(TextureGraphEngine::GetBlobber()->UpdateIdle())
302 Цикл — for (size_t DeviceIndex = 0; DeviceIndex < TextureGraphEngine::GetDeviceManager()->GetNumDevices(); DeviceIndex++)
304   Объявляет — Device* Dev = TextureGraphEngine::GetDeviceManager()->GetDevice(DeviceIndex);
305   Если (Dev)
306     Вызывает Promises.emplace_back(Dev->UpdateIdle())
309 Цикл — for (size_t IdleBatchIndex = 0; IdleBatchIndex < NumIdleBatches; IdleBatchIndex++)
311   Объявляет — auto Promise = UpdateIdleBatch(IdleBatchIndex, bIsBusyUpdate);
312   Вызывает Promises.push_back(std::move(Promise))
315 Если (Promises.size())
317   Вызывает cti::when_all(Promises.begin(), Promises.end()).then([this]() { /// TODO: })
```

<a id="sym-823596"></a>

## Scheduler::UpdateIdle::__anon40a0142a0402

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 318 · function

```
Scheduler::UpdateIdle::__anon40a0142a0402()
```

Лямбда AST · строки 318–320

```
317 Захват лямбды — [this]
318 Пустое тело функции.
```

<a id="sym-823597"></a>

## Scheduler::AddIdleService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 324 · function

```
void Scheduler::AddIdleService(IdleServicePtr Service)
```

AST · строки 324–328

```
326 Объявляет — FScopeLock Lock(&IdlServiceMutex);
327 Вызывает IdleServices.push_back(Service)
```

<a id="sym-823598"></a>

## Scheduler::CaptureRenderDocLastRunBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 330 · function

```
void Scheduler::CaptureRenderDocLastRunBatch()
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-823599"></a>

## Scheduler::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 334 · function

```
void Scheduler::ClearCache()
```

AST · строки 334–343

```
336 Вызывает check(IsInGameThread() && TextureGraphEngine::IsTestMode())
338 Вызывает check(!CurrentBatch)
339 Вызывает check(!PreviousBatch || PreviousBatch->IsFinished())
340 Вызывает check(Batches.empty())
342 Записывает в PreviousBatch значение nullptr
```

<a id="sym-823600"></a>

## Scheduler::AddBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 345 · function

```
void Scheduler::AddBatch(JobBatchPtr Batch)
```

AST с фрагментами · строки 345–365

```
347 Вызывает check(IsInGameThread())
349 Объявляет — FScopeLock Lock(&BatchMutex);
351 Ветка препроцессора — #if 0
352   Если (Batches.size())
354     Вызывает check(Batches.back()->GetFrameId() <= Batch->GetFrameId())
357   Вызывает check(Batch->GetFrameId())
358   Вызывает UE_LOGF(LogBatch, Verbose, "Adding Batch: %llu [FrameId: %llu, Num batches: %llu]", Batch->GetBatchId(), Batch->GetFrameId(), Batches.size())
361 Вызывает Batches.push_back(Batch)
362 Вызывает ObserverSource->BatchAdded(Batch)
363 Записывает в TimeSinceIdle значение Util::Time()
364 Вызывает Batch->GetCycle()->GetDetails().BroadcastOnQueued()
```

<a id="sym-823601"></a>

## Scheduler::Start

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 367 · function

```
void Scheduler::Start()
```

AST · строки 367–374

```
369 Вызывает check(IsInGameThread())
370 Записывает в bIsRunning значение true
372 Если (ObserverSource)
373   Вызывает ObserverSource->Start()
```

<a id="sym-823602"></a>

## Scheduler::StopServices

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 376 · function

```
void Scheduler::StopServices()
```

AST · строки 376–383

```
378 Вызывает check(IsInGameThread())
379 Перебор — for (auto Service : IdleServices)
380   Вызывает Service->Stop()
382 Вызывает IdleServices.clear()
```

<a id="sym-823603"></a>

## Scheduler::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 385 · function

```
void Scheduler::Stop()
```

AST · строки 385–392

```
387 Вызывает check(IsInGameThread())
388 Записывает в bIsRunning значение false
390 Если (ObserverSource)
391   Вызывает ObserverSource->Stop()
```

<a id="sym-823604"></a>

## Scheduler::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.cpp, строка 394 · function

```
void Scheduler::RegisterObserverSource(const SchedulerObserverSourcePtr & InObserverSource)
```

AST · строки 394–404

```
396 Если (InObserverSource)
398   Записывает в ObserverSource значение InObserverSource
400 Иначе
402   Записывает в ObserverSource значение std::make_shared<SchedulerObserverSource>()
```

<a id="sym-823605"></a>

## SchedulerObserverSource::Start

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 31 · function

```
void SchedulerObserverSource::Start()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-823606"></a>

## SchedulerObserverSource::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 32 · function

```
void SchedulerObserverSource::UpdateIdle()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-823607"></a>

## SchedulerObserverSource::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 33 · function

```
void SchedulerObserverSource::Stop()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-823608"></a>

## SchedulerObserverSource::BatchAdded

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 34 · function

```
void SchedulerObserverSource::BatchAdded(JobBatchPtr Batch)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-823609"></a>

## SchedulerObserverSource::BatchDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 35 · function

```
void SchedulerObserverSource::BatchDone(JobBatchPtr Batch)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-823610"></a>

## SchedulerObserverSource::BatchJobsDone

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 36 · function

```
void SchedulerObserverSource::BatchJobsDone(JobBatchPtr Batch)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-823611"></a>

## SchedulerObserverSource::SchedulerObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 39 · prototype

```
SchedulerObserverSource::SchedulerObserverSource()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823612"></a>

## SchedulerObserverSource::~SchedulerObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 40 · prototype

```
SchedulerObserverSource::~SchedulerObserverSource()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823613"></a>

## Scheduler::Start

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 95 · prototype

```
UE_API void Scheduler::Start()
```

[Разбор связанной реализации](symbols-0824.md#sym-823601)

<a id="sym-823614"></a>

## Scheduler::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 96 · prototype

```
UE_API void Scheduler::Stop()
```

[Разбор связанной реализации](symbols-0824.md#sym-823603)

<a id="sym-823615"></a>

## Scheduler::StopServices

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 97 · prototype

```
UE_API void Scheduler::StopServices()
```

[Разбор связанной реализации](symbols-0824.md#sym-823602)

<a id="sym-823616"></a>

## Scheduler::UpdateIdleBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 99 · prototype

```
UE_API AsyncJobResultPtr Scheduler::UpdateIdleBatch(size_t index,bool bIsBusyUpdate)
```

[Разбор связанной реализации](symbols-0824.md#sym-823593)

<a id="sym-823617"></a>

## Scheduler::UpdateIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 100 · prototype

```
UE_API void Scheduler::UpdateIdle(bool bForce,bool bIsBusyUpdate=false)
```

[Разбор связанной реализации](symbols-0824.md#sym-823595)

<a id="sym-823618"></a>

## Scheduler::Scheduler

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 103 · prototype

```
UE_API Scheduler::Scheduler()
```

[Разбор связанной реализации](symbols-0824.md#sym-823587)

<a id="sym-823619"></a>

## Scheduler::~Scheduler

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 104 · prototype

```
UE_API Scheduler::~Scheduler()
```

[Разбор связанной реализации](symbols-0824.md#sym-823588)

<a id="sym-823620"></a>

## Scheduler::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 106 · prototype

```
UE_API void Scheduler::Update(float Delta)
```

[Разбор связанной реализации](symbols-0824.md#sym-823589)

<a id="sym-823621"></a>

## Scheduler::AddBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 107 · prototype

```
UE_API void Scheduler::AddBatch(JobBatchPtr Batch)
```

[Разбор связанной реализации](symbols-0824.md#sym-823600)

<a id="sym-823622"></a>

## Scheduler::AddIdleService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 108 · prototype

```
UE_API void Scheduler::AddIdleService(IdleServicePtr batch)
```

[Разбор связанной реализации](symbols-0824.md#sym-823597)

<a id="sym-823623"></a>

## Scheduler::CaptureRenderDocLastRunBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 110 · prototype

```
UE_API void Scheduler::CaptureRenderDocLastRunBatch()
```

[Разбор связанной реализации](symbols-0824.md#sym-823598)

<a id="sym-823624"></a>

## Scheduler::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 112 · prototype

```
UE_API void Scheduler::RegisterObserverSource(const SchedulerObserverSourcePtr & observerSource)
```

[Разбор связанной реализации](symbols-0824.md#sym-823604)

<a id="sym-823625"></a>

## Scheduler::SetCaptureRenderDocNextBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 113 · prototype

```
UE_API void Scheduler::SetCaptureRenderDocNextBatch(bool capture=true)
```

[Разбор связанной реализации](symbols-0824.md#sym-823592)

<a id="sym-823626"></a>

## Scheduler::ClearCache

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 114 · prototype

```
UE_API void Scheduler::ClearCache()
```

[Разбор связанной реализации](symbols-0824.md#sym-823599)

<a id="sym-823627"></a>

## Scheduler::GetBlobHasherService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 119 · function

```
BlobHasherServicePtrW Scheduler::GetBlobHasherService() const
```

AST · строки 119–119

```
119 Возвращает BlobHasherServiceObj
```

<a id="sym-823628"></a>

## Scheduler::GetDeviceTransferService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 120 · function

```
DeviceTransferServicePtrW Scheduler::GetDeviceTransferService() const
```

AST · строки 120–120

```
120 Возвращает DeviceTransferServiceObj
```

<a id="sym-823629"></a>

## Scheduler::GetThumbnailsService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 121 · function

```
ThumbnailsServicePtrW Scheduler::GetThumbnailsService() const
```

AST · строки 121–121

```
121 Возвращает ThumbnailsServiceObj
```

<a id="sym-823630"></a>

## Scheduler::GetMipMapService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 122 · function

```
MipMapServicePtrW Scheduler::GetMipMapService() const
```

AST · строки 122–122

```
122 Возвращает MipMapServiceObj
```

<a id="sym-823631"></a>

## Scheduler::GetMinMaxService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 123 · function

```
MinMaxServicePtrW Scheduler::GetMinMaxService() const
```

AST · строки 123–123

```
123 Возвращает MinMaxServiceObj
```

<a id="sym-823632"></a>

## Scheduler::GetHistogramService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 124 · function

```
HistogramServicePtrW Scheduler::GetHistogramService() const
```

AST · строки 124–124

```
124 Возвращает HistogramServiceObj
```

<a id="sym-823633"></a>

## Scheduler::SetDisableIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 125 · function

```
void Scheduler::SetDisableIdle(bool bIsDisableIdleIn)
```

Выполняет присваивание bIsDisableIdle из bIsDisableIdleIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в bIsDisableIdle значение bIsDisableIdleIn
```

<a id="sym-823634"></a>

## Scheduler::IsDisableIdle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 126 · function

```
bool Scheduler::IsDisableIdle() const
```

AST · строки 126–126

```
126 Возвращает bIsDisableIdle
```

<a id="sym-823635"></a>

## Scheduler::NumBatches

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 128 · function

```
size_t Scheduler::NumBatches() const
```

AST · строки 128–133

```
130 Объявляет — FScopeLock lock(&BatchMutex);
131 Объявляет — size_t numBatches = Batches.size();
132 Возвращает numBatches
```

<a id="sym-823636"></a>

## Scheduler::GetBatchIndex

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 135 · function

```
size_t Scheduler::GetBatchIndex() const
```

AST · строки 135–139

```
137 Объявляет — FScopeLock lock(&BatchMutex);
138 Возвращает BatchIndex
```

<a id="sym-823637"></a>

## Scheduler::GetObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/Job/Scheduler.h, строка 141 · function

```
SchedulerObserverSourcePtr Scheduler::GetObserverSource() const
```

AST · строки 141–141

```
141 Возвращает ObserverSource
```

<a id="sym-823638"></a>

## TempHashService::TempHashService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.cpp, строка 6 · function

```
TempHashService::TempHashService()
```

AST · строки 6–9

```
6 Инициализирует — : IdleService(TEXT("TempHashResolver"))
8 Вызывает Hashes.reserve(1024)
```

<a id="sym-823639"></a>

## TempHashService::~TempHashService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.cpp, строка 11 · function

```
TempHashService::~TempHashService()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-823640"></a>

## TempHashService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.cpp, строка 15 · function

```
AsyncJobResultPtr TempHashService::Tick()
```

AST · строки 15–49

```
17 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "Svc_BlobHasher::Tick")
19 Вызывает check(IsInGameThread())
21 Объявляет — CHashPtr NextHash = nullptr;
22 Объявляет — bool DidResolve = false;
25 Объявляет — FScopeLock Lock(&HashesMutex);
26 Если (!Hashes.empty())
27   Записывает в NextHash значение Hashes.front()
30 Если (NextHash)
32   Объявляет — HashType OldHash = NextHash->Value();
33   Объявляет — bool DidUpdate = NextHash->TryFinalise();
35   Если (DidUpdate)
38     Вызывает TextureGraphEngine::GetBlobber()->UpdateHash(OldHash, NextHash)
41   Если (NextHash->IsFinal())
43     Объявляет — FScopeLock Lock(&HashesMutex);
44     Вызывает Hashes.erase(Hashes.begin())
48 Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
```

<a id="sym-823641"></a>

## TempHashService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.cpp, строка 51 · function

```
void TempHashService::Stop()
```

AST · строки 51–55

```
53 Объявляет — FScopeLock Lock(&HashesMutex);
54 Вызывает Hashes.clear()
```

<a id="sym-823642"></a>

## TempHashService::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.cpp, строка 57 · function

```
void TempHashService::Add(CHashPtr HashValue)
```

AST · строки 57–63

```
59 Вызывает check(HashValue->IsTemp())
61 Объявляет — FScopeLock Lock(&HashesMutex);
62 Вызывает Hashes.push_back(HashValue)
```

<a id="sym-823643"></a>

## TempHashService::TempHashService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.h, строка 17 · prototype

```
UE_API TempHashService::TempHashService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823638)

<a id="sym-823644"></a>

## TempHashService::~TempHashService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.h, строка 18 · prototype

```
UE_API TempHashService::~TempHashService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823639)

<a id="sym-823645"></a>

## TempHashService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.h, строка 20 · prototype

```
UE_API AsyncJobResultPtr TempHashService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823640)

<a id="sym-823646"></a>

## TempHashService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.h, строка 21 · prototype

```
UE_API void TempHashService::Stop()
```

[Разбор связанной реализации](symbols-0824.md#sym-823641)

<a id="sym-823647"></a>

## TempHashService::Add

Plugins/TextureGraph/Source/TextureGraphEngine/Job/TempHashService.h, строка 23 · prototype

```
UE_API void TempHashService::Add(CHashPtr HashValue)
```

[Разбор связанной реализации](symbols-0824.md#sym-823642)

<a id="sym-823648"></a>

## ThumbnailsService::ThumbnailsService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 8 · function

```
ThumbnailsService::ThumbnailsService()
```

AST · строки 8–10

```
8 Инициализирует — : IdleService(TEXT("Thumbnail_Renderer"))
9 Пустое тело функции.
```

<a id="sym-823649"></a>

## ThumbnailsService::~ThumbnailsService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 12 · function

```
ThumbnailsService::~ThumbnailsService()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-823650"></a>

## ThumbnailsService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 16 · function

```
AsyncJobResultPtr ThumbnailsService::Tick()
```

AST · строки 16–54

```
18 Вызывает check(IsInGameThread())
21 Если (!Batch)
22   Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
24 Вызывает UE_LOGF(LogIdle_Svc, VeryVerbose, "ThumbnailsService::Tick")
27 Объявляет — JobBatchPtr CurrentBatch = GetNextUpdateCycle();
29 Если (!CurrentBatch)
30   Возвращает cti::make_ready_continuable<JobResultPtr>(std::make_shared<JobResult>())
32 Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchAdded(CurrentBatch)
34 Возвращает CurrentBatch->Exec([=, this](JobBatch*) /// Instead of passing it as an argument, JobBatch should be a return type; this is to keep it from cyclic dependancy { OnUpdateThumbnailDelegate.Broadcast(CurrentBatch); UE_LOGF(LogIdle_Svc, Verbose, "ThumbnailsService, Batch fully queued: %llu. Triggering Observer::BatchJobsDone ...", CurrentBatch ? CurrentBatch->GetBatchId() : -1); TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchJobsDone(CurrentBatch); UE_LOGF(LogIdle_Svc, Verbose, "ThumbnailsService Observer::BatchJobsDone finished for Batch: %llu", CurrentBatch ? CurrentBatch->GetBatchId() : -1); }) .then([this, CurrentBatch]() { UE_LOGF(LogBatch, Verbose, "ThumbnailsService triggering Observer::BatchDone for Batch: %llu ...", CurrentBatch ? CurrentBatch->GetBatchId() : -1); TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchDone(CurrentBatch); // notify observer UE_LOGF(LogBatch, Verbose, "ThumbnailsService Observer::BatchDone finished for Batch: %llu", CurrentBatch ? CurrentBatch->GetBatchId() : -1); return std::make_shared<JobResult>(); })
```

<a id="sym-823651"></a>

## ThumbnailsService::Tick::__anon007ec2130102

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 35 · function

```
ThumbnailsService::Tick::__anon007ec2130102(JobBatch*)
```

Лямбда AST · строки 35–43

```
34 Захват лямбды — [=, this]
36 Вызывает OnUpdateThumbnailDelegate.Broadcast(CurrentBatch)
37 Вызывает UE_LOGF(LogIdle_Svc, Verbose, "ThumbnailsService, Batch fully queued: %llu. Triggering Observer::BatchJobsDone ...", CurrentBatch ? CurrentBatch->GetBatchId() : -1)
39 Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchJobsDone(CurrentBatch)
41 Вызывает UE_LOGF(LogIdle_Svc, Verbose, "ThumbnailsService Observer::BatchJobsDone finished for Batch: %llu", CurrentBatch ? CurrentBatch->GetBatchId() : -1)
```

<a id="sym-823652"></a>

## ThumbnailsService::Tick::__anon007ec2130202

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 45 · function

```
ThumbnailsService::Tick::__anon007ec2130202()
```

Лямбда AST · строки 45–53

```
44 Захват лямбды — [this, CurrentBatch]
46 Вызывает UE_LOGF(LogBatch, Verbose, "ThumbnailsService triggering Observer::BatchDone for Batch: %llu ...", CurrentBatch ? CurrentBatch->GetBatchId() : -1)
48 Вызывает TextureGraphEngine::GetInstance()->GetScheduler()->GetObserverSource()->BatchDone(CurrentBatch)
50 Вызывает UE_LOGF(LogBatch, Verbose, "ThumbnailsService Observer::BatchDone finished for Batch: %llu", CurrentBatch ? CurrentBatch->GetBatchId() : -1)
52 Возвращает std::make_shared<JobResult>()
```

<a id="sym-823653"></a>

## ThumbnailsService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 56 · function

```
void ThumbnailsService::Stop()
```

AST · строки 56–61

```
58 Вызывает check(IsInGameThread())
59 Записывает в Batch значение nullptr
60 Вызывает Handled.clear()
```

<a id="sym-823654"></a>

## ThumbnailsService::GetNextUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 64 · function

```
JobBatchPtr ThumbnailsService::GetNextUpdateCycle()
```

AST · строки 64–78

```
66 Если (!Batch)
68   Вызывает Handled.clear()
69   Возвращает nullptr
72 Записывает в PrevBatch значение Batch
73 Записывает в Batch значение nullptr
75 Вызывает Handled.clear()
77 Возвращает PrevBatch
```

<a id="sym-823655"></a>

## ThumbnailsService::CreateNewUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 80 · function

```
JobBatchPtr ThumbnailsService::CreateNewUpdateCycle(UMixInterface * Mix)
```

AST · строки 80–95

```
82 Вызывает check(IsInGameThread())
83 Вызывает check(Mix)
85 Объявляет — FInvalidationDetails Details(Mix);
86 Вызывает Details.All()
88 Объявляет — JobBatchPtr NewBatch = JobBatch::Create(Details);
90 Объявляет — SceneTargetUpdatePtr Target = std::make_shared<MixTargetUpdate>(Mix, 0);
91 Вызывает Target->InvalidateAllTiles()
92 Вызывает NewBatch->GetCycle()->AddTarget(Target)
94 Возвращает NewBatch
```

<a id="sym-823656"></a>

## ThumbnailsService::AddUniqueJobToCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.cpp, строка 97 · function

```
void ThumbnailsService::AddUniqueJobToCycle(UObject * CreatorComponent,UMixInterface * Mix,JobUPtr ThumbnailJob,int32 TargetId,bool bForceExec)
```

AST · строки 97–127

```
99 Если (!Batch)
101   Записывает в Batch значение CreateNewUpdateCycle(Mix)
104 Объявляет — auto LastBatch = Batch;
105 Объявляет — auto Iter = Handled.end();
107 Если (!bForceExec)
109   Записывает в Iter значение Handled.find(CreatorComponent)
110   Если (Iter != Handled.end())
112     Записывает в LastBatch значение Iter->second.AssociatedBatch
113     Вызывает LastBatch->RemoveJob(Iter->second.ThumbnailJob)
117 Объявляет — JobPtrW AddedThumbnailJob = LastBatch->GetCycle()->AddJob(TargetId, std::move(ThumbnailJob));
119 Если (!bForceExec)
121   Если (Iter != Handled.end())
122     Записывает в Iter->second.ThumbnailJob значение AddedThumbnailJob
123   Иначе
124     Записывает в Handled[CreatorComponent] значение AddedJobs{ LastBatch, AddedThumbnailJob }
```

<a id="sym-823657"></a>

## ThumbnailsService::CreateNewUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 34 · prototype

```
UE_API JobBatchPtr ThumbnailsService::CreateNewUpdateCycle(UMixInterface * Mix)
```

[Разбор связанной реализации](symbols-0824.md#sym-823655)

<a id="sym-823658"></a>

## ThumbnailsService::GetNextUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 35 · prototype

```
UE_API JobBatchPtr ThumbnailsService::GetNextUpdateCycle()
```

[Разбор связанной реализации](symbols-0824.md#sym-823654)

<a id="sym-823659"></a>

## ThumbnailsService::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 38 · prototype

```
ThumbnailsService::DECLARE_MULTICAST_DELEGATE_OneParam(FOnThumbnailBatchDoneDelegate,JobBatchPtr Batch)
```

Явное объявление · строки 38–38

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnThumbnailBatchDoneDelegate,JobBatchPtr Batch). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-823660"></a>

## ThumbnailsService::ThumbnailsService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 40 · prototype

```
UE_API ThumbnailsService::ThumbnailsService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823648)

<a id="sym-823661"></a>

## ThumbnailsService::~ThumbnailsService

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 41 · prototype

```
UE_API ThumbnailsService::~ThumbnailsService()
```

[Разбор связанной реализации](symbols-0824.md#sym-823649)

<a id="sym-823662"></a>

## ThumbnailsService::Tick

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 43 · prototype

```
UE_API AsyncJobResultPtr ThumbnailsService::Tick()
```

[Разбор связанной реализации](symbols-0824.md#sym-823650)

<a id="sym-823663"></a>

## ThumbnailsService::Stop

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 44 · prototype

```
UE_API void ThumbnailsService::Stop()
```

[Разбор связанной реализации](symbols-0824.md#sym-823653)

<a id="sym-823664"></a>

## ThumbnailsService::AddUniqueJobToCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 45 · prototype

```
UE_API void ThumbnailsService::AddUniqueJobToCycle(UObject * CreatorComponent,UMixInterface * Mix,JobUPtr ThumbnailJob,int32 TargetId,bool bForceExec=false)
```

[Разбор связанной реализации](symbols-0824.md#sym-823656)

<a id="sym-823665"></a>

## ThumbnailsService::GetCurrentBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Job/ThumbnailsService.h, строка 50 · function

```
JobBatchPtr ThumbnailsService::GetCurrentBatch() const
```

AST · строки 50–50

```
50 Возвращает Batch
```

<a id="sym-823666"></a>

## UMix::NullMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.cpp, строка 13 · function

```
UMix * UMix::NullMix()
```

AST · строки 13–37

```
15 Вызывает check(IsInGameThread())
17 Если (GNullMix)
18   Возвращает GNullMix
21 Записывает в GNullMix значение NewObject<UMix>(Util::GetModelPackage(), NAME_None, RF_NoFlags)
22 Вызывает GNullMix->GetSettings()->InitTargets(1)
24 Объявляет — TargetTextureSetPtr Target = std::make_unique<TargetTextureSet>( 0, TEXT("Null_T0"), nullptr, TextureSet::GDefaultTexSize, TextureSet::GDefaultTexSize );
32 Вызывает Target->Init()
34 Вызывает GNullMix->GetSettings()->SetTarget(0, Target)
36 Возвращает GNullMix
```

<a id="sym-823667"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY(LogMix)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823668"></a>

## UMix::~UMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.cpp, строка 44 · function

```
UMix::~UMix()
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-823669"></a>

## UMix::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.cpp, строка 48 · function

```
void UMix::Update(MixUpdateCyclePtr Cycle)
```

Передаёт управление Super::Update с аргументами Cycle. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает Super::Update(Cycle)
```

<a id="sym-823670"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMix,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823671"></a>

## UMix::NullMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.h, строка 36 · prototype

```
UE_API UMix * UMix::NullMix()
```

[Разбор связанной реализации](symbols-0824.md#sym-823666)

<a id="sym-823672"></a>

## UMix::~UMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.h, строка 39 · prototype

```
UE_API UMix::~UMix()
```

[Разбор связанной реализации](symbols-0824.md#sym-823668)

<a id="sym-823673"></a>

## UMix::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/Mix.h, строка 40 · prototype

```
UE_API void UMix::Update(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0824.md#sym-823669)

<a id="sym-823674"></a>

## UMixInterface::InitURIAlias

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 13 · function

```
TMap<FString,FString> UMixInterface::InitURIAlias()
```

AST · строки 13–25

```
15 Объявляет — TMap<FString, FString> alias;
17 Вызывает alias.Add(TEXT("_layerStack"), TEXT("0"))
18 Вызывает alias.Add(TEXT("LayerSet"), TEXT("sets"))
21 Вызывает alias.Add(TEXT("Layer_Solid"), TEXT("L"))
22 Вызывает alias.Add(TEXT("Layer_Surface"), TEXT("L"))
24 Возвращает alias
```

<a id="sym-823675"></a>

## UMixInterface::InitURIAliasDecryptor

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 27 · function

```
TMap<FString,FString> UMixInterface::InitURIAliasDecryptor()
```

AST · строки 27–35

```
29 Объявляет — TMap<FString, FString> aliasDecryptor;
31 Вызывает aliasDecryptor.Add(TEXT("0"), TEXT("_layerStack"))
32 Вызывает aliasDecryptor.Add(TEXT("sets"), TEXT("LayerSet"))
34 Возвращает aliasDecryptor
```

<a id="sym-823676"></a>

## UMixInterface::GetObjectAlias

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 37 · function

```
FString UMixInterface::GetObjectAlias(FString name)
```

AST · строки 37–45

```
39 Если (s_uriAlias.Contains(name))
41   Возвращает s_uriAlias[name]
44 Возвращает name
```

<a id="sym-823677"></a>

## UMixInterface::Invalidate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 47 · function

```
void UMixInterface::Invalidate(FModelInvalidateInfo InvalidateInfo)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-823678"></a>

## UMixInterface::PostMeshLoad

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 51 · function

```
void UMixInterface::PostMeshLoad()
```

AST · строки 51–55

```
53 Объявляет — FModelInvalidateInfo finfo;
54 Вызывает Invalidate(finfo)
```

<a id="sym-823679"></a>

## UMixInterface::GetAliasToObject

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 57 · function

```
FString UMixInterface::GetAliasToObject(FString Alias)
```

AST · строки 57–65

```
59 Если (s_uriAliasDecryptor.Contains(Alias))
61   Возвращает s_uriAliasDecryptor[Alias]
64 Возвращает Alias
```

<a id="sym-823680"></a>

## UMixInterface::~UMixInterface

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 67 · function

```
UMixInterface::~UMixInterface()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-823681"></a>

## UMixInterface::GetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 71 · function

```
RenderMeshPtr UMixInterface::GetMesh() const
```

Возвращает результат Settings->GetMesh без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает Settings->GetMesh()
```

<a id="sym-823682"></a>

## UMixInterface::IsHigherPriorityThan

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 76 · function

```
bool UMixInterface::IsHigherPriorityThan(const UMixInterface * RHS) const
```

Результат определяет оператор > для левого операнда Priority и правого операнда RHS->Priority.

AST · строки 76–79

```
78 Возвращает Priority > RHS->Priority
```

<a id="sym-823683"></a>

## UMixInterface::Width

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 81 · function

```
int32 UMixInterface::Width() const
```

AST · строки 81–84

```
83 Возвращает GetSettings()->GetWidth()
```

<a id="sym-823684"></a>

## UMixInterface::Height

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 86 · function

```
int32 UMixInterface::Height() const
```

AST · строки 86–89

```
88 Возвращает GetSettings()->GetHeight()
```

<a id="sym-823685"></a>

## UMixInterface::GetNumXTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 91 · function

```
int32 UMixInterface::GetNumXTiles() const
```

AST · строки 91–94

```
93 Возвращает GetSettings()->GetXTiles()
```

<a id="sym-823686"></a>

## UMixInterface::GetNumYTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 96 · function

```
int32 UMixInterface::GetNumYTiles() const
```

AST · строки 96–99

```
98 Возвращает GetSettings()->GetYTiles()
```

<a id="sym-823687"></a>

## UMixInterface::BroadcastOnRenderingDone

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 101 · function

```
void UMixInterface::BroadcastOnRenderingDone(const FInvalidationDetails * Details)
```

Передаёт управление OnRenderDone.ExecuteIfBound с аргументами this, Details. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает OnRenderDone.ExecuteIfBound(this, Details)
```

<a id="sym-823688"></a>

## UMixInterface::BroadcastOnBatchQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 106 · function

```
void UMixInterface::BroadcastOnBatchQueued(const FInvalidationDetails * Details)
```

Передаёт управление OnBatchQueued.ExecuteIfBound с аргументами this, Details. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает OnBatchQueued.ExecuteIfBound(this, Details)
```

<a id="sym-823689"></a>

## UMixInterface::GetSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 111 · function

```
UMixSettings * UMixInterface::GetSettings() const
```

AST · строки 111–115

```
113 Вызывает check(Settings)
114 Возвращает Settings
```

<a id="sym-823690"></a>

## UMixInterface::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 117 · function

```
void UMixInterface::SetMesh(RenderMeshPtr MeshObj,int MeshType,FVector Scale,FVector2D Dimension)
```

AST · строки 117–121

```
119 Вызывает GetSettings()->SetMesh(MeshObj)
120 Вызывает InvalidateAll()
```

<a id="sym-823691"></a>

## UMixInterface::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 124 · function

```
AsyncActionResultPtr UMixInterface::SetEditorMesh(AActor * Actor)
```

AST · строки 124–132

```
126 Возвращает GetSettings()->SetEditorMesh(Actor) .then([this](ActionResultPtr Result) mutable { InvalidateAll(); return Result; })
```

<a id="sym-823692"></a>

## UMixInterface::SetEditorMesh::__anon3528709d0102

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 128 · function

```
UMixInterface::SetEditorMesh::__anon3528709d0102(ActionResultPtr Result)
```

Лямбда AST · строки 128–131

```
127 Захват лямбды — [this]
129 Вызывает InvalidateAll()
130 Возвращает Result
```

<a id="sym-823693"></a>

## UMixInterface::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 134 · function

```
AsyncActionResultPtr UMixInterface::SetEditorMesh(UStaticMeshComponent * MeshComponent,UWorld * World)
```

AST · строки 134–142

```
136 Возвращает GetSettings()->SetEditorMesh(MeshComponent, World) .then([this](ActionResultPtr Result) mutable { InvalidateAll(); return Result; })
```

<a id="sym-823694"></a>

## UMixInterface::SetEditorMesh::__anon3528709d0202

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 138 · function

```
UMixInterface::SetEditorMesh::__anon3528709d0202(ActionResultPtr Result)
```

Лямбда AST · строки 138–141

```
137 Захват лямбды — [this]
139 Вызывает InvalidateAll()
140 Возвращает Result
```

<a id="sym-823695"></a>

## UMixInterface::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 145 · function

```
void UMixInterface::Update(MixUpdateCyclePtr cycle)
```

AST · строки 145–148

```
147 Записывает в UpdatedFrameId значение TextureGraphEngine::GetFrameId()
```

<a id="sym-823696"></a>

## UMixInterface::InvalidateWithDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 150 · function

```
void UMixInterface::InvalidateWithDetails(const FInvalidationDetails & InDetails)
```

AST · строки 150–158

```
152 Объявляет — FInvalidationDetails Details = InDetails;
153 Записывает в Details.Mix значение this
155 Записывает в InvalidationFrameId значение TextureGraphEngine::GetFrameId()
157 Вызывает TextureGraphEngine::GetMixManager()->InvalidateMix(this, Details)
```

<a id="sym-823697"></a>

## UMixInterface::InvalidateAll

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.cpp, строка 160 · function

```
void UMixInterface::InvalidateAll()
```

AST · строки 160–168

```
162 Объявляет — FInvalidationDetails Details = FInvalidationDetails().All();
163 Записывает в Details.Mix значение this
165 Записывает в InvalidationFrameId значение TextureGraphEngine::GetFrameId()
167 Вызывает TextureGraphEngine::GetMixManager()->InvalidateMix(this, Details)
```

<a id="sym-823698"></a>

## UMixInterface::InitURIAlias

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 37 · prototype

```
UE_API TMap<FString,FString> UMixInterface::InitURIAlias()
```

[Разбор связанной реализации](symbols-0824.md#sym-823674)

<a id="sym-823699"></a>

## UMixInterface::InitURIAliasDecryptor

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 38 · prototype

```
UE_API TMap<FString,FString> UMixInterface::InitURIAliasDecryptor()
```

[Разбор связанной реализации](symbols-0824.md#sym-823675)

<a id="sym-823700"></a>

## UMixInterface::GetObjectAlias

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 40 · prototype

```
UE_API FString UMixInterface::GetObjectAlias(FString object)
```

[Разбор связанной реализации](symbols-0824.md#sym-823676)

<a id="sym-823701"></a>

## UMixInterface::GetAliasToObject

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 41 · prototype

```
UE_API FString UMixInterface::GetAliasToObject(FString Alias)
```

[Разбор связанной реализации](symbols-0824.md#sym-823679)

<a id="sym-823702"></a>

## UMixInterface::RootURI

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 58 · function

```
UModelObject * UMixInterface::RootURI()
```

AST с фрагментами · строки 58–58

```
58 Вызывает checkNoEntry()
58 Возвращает nullptr
```

<a id="sym-823703"></a>

## UMixInterface::Invalidate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 59 · prototype

```
UE_API void UMixInterface::Invalidate(FModelInvalidateInfo InvalidateInfo)
```

[Разбор связанной реализации](symbols-0824.md#sym-823677)

<a id="sym-823704"></a>

## UMixInterface::~UMixInterface

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 62 · prototype

```
UE_API UMixInterface::~UMixInterface()
```

[Разбор связанной реализации](symbols-0824.md#sym-823680)

<a id="sym-823705"></a>

## UMixInterface::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 66 · prototype

```
UMixInterface::DECLARE_DELEGATE_TwoParams(FOnBatchQueued,UMixInterface *,const FInvalidationDetails *)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBatchQueued,UMixInterface *,const FInvalidationDetails *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-823706"></a>

## UMixInterface::DECLARE_DELEGATE_TwoParams

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 69 · prototype

```
UMixInterface::DECLARE_DELEGATE_TwoParams(FOnRenderDone,UMixInterface *,const FInvalidationDetails *)
```

Явное объявление · строки 69–69

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenderDone,UMixInterface *,const FInvalidationDetails *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-823707"></a>

## UMixInterface::PostMeshLoad

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 71 · prototype

```
UE_API void UMixInterface::PostMeshLoad()
```

[Разбор связанной реализации](symbols-0824.md#sym-823678)

<a id="sym-823708"></a>

## UMixInterface::CanEdit

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 73 · function

```
bool UMixInterface::CanEdit()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 73–73

```
73 Возвращает false
```

<a id="sym-823709"></a>

## UMixInterface::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 75 · prototype

```
UE_API void UMixInterface::SetMesh(RenderMeshPtr MeshObj,int MeshType,FVector Scale,FVector2D Dimension)
```

[Разбор связанной реализации](symbols-0824.md#sym-823690)

<a id="sym-823710"></a>

## UMixInterface::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 78 · prototype

```
UE_API AsyncActionResultPtr UMixInterface::SetEditorMesh(AActor * Actor)
```

[Разбор связанной реализации](symbols-0824.md#sym-823691)

<a id="sym-823711"></a>

## UMixInterface::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 79 · prototype

```
UE_API AsyncActionResultPtr UMixInterface::SetEditorMesh(UStaticMeshComponent * MeshComponent,UWorld * World)
```

[Разбор связанной реализации](symbols-0824.md#sym-823693)

<a id="sym-823712"></a>

## UMixInterface::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 82 · prototype

```
UE_API void UMixInterface::Update(MixUpdateCyclePtr cycle)
```

[Разбор связанной реализации](symbols-0824.md#sym-823695)

<a id="sym-823713"></a>

## UMixInterface::GetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 84 · prototype

```
UE_API RenderMeshPtr UMixInterface::GetMesh() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823681)

<a id="sym-823714"></a>

## UMixInterface::Width

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 86 · prototype

```
UE_API int32 UMixInterface::Width() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823683)

<a id="sym-823715"></a>

## UMixInterface::Height

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 87 · prototype

```
UE_API int32 UMixInterface::Height() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823684)

<a id="sym-823716"></a>

## UMixInterface::GetNumXTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 89 · prototype

```
UE_API int32 UMixInterface::GetNumXTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823685)

<a id="sym-823717"></a>

## UMixInterface::GetNumYTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 90 · prototype

```
UE_API int32 UMixInterface::GetNumYTiles() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823686)

<a id="sym-823718"></a>

## UMixInterface::GetSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 92 · prototype

```
UE_API UMixSettings * UMixInterface::GetSettings() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823689)

<a id="sym-823719"></a>

## UMixInterface::IsHigherPriorityThan

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 94 · prototype

```
UE_API bool UMixInterface::IsHigherPriorityThan(const UMixInterface * RHS) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823682)

<a id="sym-823720"></a>

## UMixInterface::InvalidateWithDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 96 · prototype

```
UE_API void UMixInterface::InvalidateWithDetails(const FInvalidationDetails & Details)
```

[Разбор связанной реализации](symbols-0824.md#sym-823696)

<a id="sym-823721"></a>

## UMixInterface::InvalidateAll

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 97 · prototype

```
UE_API void UMixInterface::InvalidateAll()
```

[Разбор связанной реализации](symbols-0824.md#sym-823697)

<a id="sym-823722"></a>

## UMixInterface::BroadcastOnRenderingDone

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 99 · prototype

```
UE_API void UMixInterface::BroadcastOnRenderingDone(const FInvalidationDetails * Details)
```

[Разбор связанной реализации](symbols-0824.md#sym-823687)

<a id="sym-823723"></a>

## UMixInterface::BroadcastOnBatchQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 100 · prototype

```
UE_API void UMixInterface::BroadcastOnBatchQueued(const FInvalidationDetails * Details)
```

[Разбор связанной реализации](symbols-0824.md#sym-823688)

<a id="sym-823724"></a>

## UMixInterface::GetPriority

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 105 · function

```
int32 UMixInterface::GetPriority() const
```

AST · строки 105–105

```
105 Возвращает Priority
```

<a id="sym-823725"></a>

## UMixInterface::GetInvalidationFrameId

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 107 · function

```
int64 UMixInterface::GetInvalidationFrameId() const
```

AST · строки 107–107

```
107 Возвращает InvalidationFrameId
```

<a id="sym-823726"></a>

## UMixInterface::GetUpdateFrameId

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixInterface.h, строка 108 · function

```
int64 UMixInterface::GetUpdateFrameId() const
```

AST · строки 108–108

```
108 Возвращает UpdatedFrameId
```

<a id="sym-823727"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogMixManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823728"></a>

## MixInterface_ComparePriority::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 13 · function

```
bool MixInterface_ComparePriority::operator ()(const MixInvalidateInfo & LHS,const MixInvalidateInfo & RHS)
```

AST · строки 13–24

```
15 Если (!LHS.MixObj || !RHS.MixObj)
16   Возвращает false
19 Если (LHS.Priority != RHS.Priority)
20   Возвращает LHS.Priority > RHS.Priority
23 Возвращает !LHS.MixObj->IsHigherPriorityThan(RHS.MixObj)
```

<a id="sym-823729"></a>

## MixManager::MixManager

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 26 · function

```
MixManager::MixManager()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-823730"></a>

## MixManager::~MixManager

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 30 · function

```
MixManager::~MixManager()
```

AST · строки 30–33

```
31 Пустое тело функции.
```

<a id="sym-823731"></a>

## MixManager::FlushMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 35 · function

```
void MixManager::FlushMix(UMixInterface * MixObj)
```

AST · строки 35–39

```
37 Вызывает check(IsInGameThread())
38 Вызывает MixesToFlush.push_back(MixObj)
```

<a id="sym-823732"></a>

## MixManager::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 41 · function

```
void MixManager::Update(float Delta)
```

AST · строки 41–134

```
45 Если (bIsSuspended)
46   Завершает вызов без значения
48 Объявляет — std::vector<MixInvalidateInfo> MixInfos = Queue.to_vector_and_clear();
50 Если (!MixInfos.size())
54   Вызывает MixesToFlush.clear()
55   Завершает вызов без значения
58 Если (!MixesToFlush.empty())
60   Перебор — for (UMixInterface* MixToFlush : MixesToFlush)
62     Цикл — for (auto Iter = MixInfos.begin(); Iter != MixInfos.end();)
64       Объявляет — MixInvalidateInfo& MixInfo = *Iter;
65       Объявляет — UMixInterface* MixObj = MixInfo.MixObj;
67       Если (MixObj == MixToFlush)
68         Записывает в Iter значение MixInfos.erase(Iter)
69       Иначе
70         Операция — Iter++
74   Вызывает MixesToFlush.clear()
77 Объявляет — std::vector<MixInvalidateInfo> BucketedMixInfos;
82 Цикл — for (auto Iter = MixInfos.rbegin(); Iter != MixInfos.rend(); ++Iter)
84   Объявляет — MixInvalidateInfo& MixInfo = *Iter;
86   Если (!MixInfo.MixObj->IsValidLowLevel())
87     Переходит к следующей итерации — continue;
89   Объявляет — UMixInterface* MixObj = MixInfo.MixObj;
90   Объявляет — auto RIter = std::find_if(BucketedMixInfos.begin(), BucketedMixInfos.end(), [MixObj](const MixInvalidateInfo& Info) { return MixObj == Info.MixObj; });
95   Если (RIter == BucketedMixInfos.end())
97     Вызывает BucketedMixInfos.emplace_back(MixInfo)
99   Иначе
101     Объявляет — int32 Index = RIter - BucketedMixInfos.begin();
104     Вызывает BucketedMixInfos[Index].InvalidationDetails.Merge(MixInfo.InvalidationDetails)
111 Перебор — for (auto& MixInfo : BucketedMixInfos)
113   Вызывает UE_LOGF(LogMixManager, Log, "Rendering mix: %ls [Invalidation FrameId: %llu, Update FrameId: %llu, Discard: %ls", *MixInfo.MixObj->GetName(), MixInfo.MixObj->GetInvalidationFrameId(), MixInfo.MixObj->GetUpdateFrameId(), (MixInfo.InvalidationDetails.IsDiscard() ? TEXT("Yes") : TEXT("No")))
117   Объявляет — UMixSettings* MixSettings = MixInfo.MixObj->GetSettings();
118   Объявляет — FInvalidationDetails& Details = MixInfo.InvalidationDetails;
120   Если (!Details.Mix.IsValid())
121     Записывает в Details.Mix значение MixInfo.MixObj
123   Объявляет — JobBatchPtr Batch = JobBatch::Create(Details);
124   Объявляет — MixUpdateCyclePtr Cycle = Batch->GetCycle();
128   Вызывает TextureGraphEngine::GetErrorReporter(MixInfo.MixObj)->Clear()
129   Вызывает MixInfo.MixObj->Update(Cycle)
131   Вызывает TextureGraphEngine::GetScheduler()->AddBatch(Batch)
```

<a id="sym-823733"></a>

## MixManager::Update::__anona03316e70102

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 92 · function

```
MixManager::Update::__anona03316e70102(const MixInvalidateInfo& Info)
```

Лямбда AST · строки 92–94

```
91 Захват лямбды — [MixObj]
93 Возвращает MixObj == Info.MixObj
```

<a id="sym-823734"></a>

## MixManager::Suspend

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 136 · function

```
void MixManager::Suspend()
```

Выполняет присваивание bIsSuspended из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 136–139

```
138 Записывает в bIsSuspended значение true
```

<a id="sym-823735"></a>

## MixManager::Resume

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 141 · function

```
void MixManager::Resume()
```

Выполняет присваивание bIsSuspended из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в bIsSuspended значение false
```

<a id="sym-823736"></a>

## MixManager::Exit

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 146 · function

```
void MixManager::Exit()
```

AST · строки 146–165

```
148 Вызывает UE_LOGF(LogMixManager, Log, "Begin MixManager::Suspend")
150 Объявляет — FRenderCommandFence SuspendFence;
152 Вызывает SuspendFence.BeginFence()
153 Вызывает SuspendFence.Wait()
155 Вызывает Suspend()
161 Вызывает Queue.clear()
162 Вызывает MixesToFlush.clear()
164 Вызывает UE_LOGF(LogMixManager, Log, "End MixManager::Suspend")
```

<a id="sym-823737"></a>

## MixManager::InvalidateMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.cpp, строка 167 · function

```
void MixManager::InvalidateMix(UMixInterface * MixObj,const FInvalidationDetails & Details,int32 Priority)
```

AST · строки 167–182

```
169 Вызывает check(IsInGameThread())
173 Если (bIsSuspended)
174   Завершает вызов без значения
176 Вызывает Queue.add(MixInvalidateInfo { MixObj, Details, Priority })
```

<a id="sym-823738"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMixManager,All,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823739"></a>

## operator ==

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 23 · function

```
bool operator ==(MixInvalidateInfo const & LHS,const UMixInterface * RHS)
```

Результат определяет оператор == для левого операнда LHS.MixObj и правого операнда RHS.

AST · строки 23–23

```
23 Возвращает LHS.MixObj == RHS
```

<a id="sym-823740"></a>

## MixInterface_ComparePriority::operator ()

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 29 · prototype

```
bool MixInterface_ComparePriority::operator ()(const MixInvalidateInfo & LHS,const MixInvalidateInfo & RHS)
```

[Разбор связанной реализации](symbols-0824.md#sym-823728)

<a id="sym-823741"></a>

## MixManager::MixManager

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 49 · prototype

```
UE_API MixManager::MixManager()
```

[Разбор связанной реализации](symbols-0824.md#sym-823729)

<a id="sym-823742"></a>

## MixManager::~MixManager

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 50 · prototype

```
UE_API MixManager::~MixManager()
```

[Разбор связанной реализации](symbols-0824.md#sym-823730)

<a id="sym-823743"></a>

## MixManager::Update

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 52 · prototype

```
UE_API void MixManager::Update(float Delta)
```

[Разбор связанной реализации](symbols-0824.md#sym-823732)

<a id="sym-823744"></a>

## MixManager::Suspend

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 53 · prototype

```
UE_API void MixManager::Suspend()
```

[Разбор связанной реализации](symbols-0824.md#sym-823734)

<a id="sym-823745"></a>

## MixManager::Resume

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 54 · prototype

```
UE_API void MixManager::Resume()
```

[Разбор связанной реализации](symbols-0824.md#sym-823735)

<a id="sym-823746"></a>

## MixManager::Exit

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 55 · prototype

```
UE_API void MixManager::Exit()
```

[Разбор связанной реализации](symbols-0824.md#sym-823736)

<a id="sym-823747"></a>

## MixManager::InvalidateMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 57 · prototype

```
UE_API void MixManager::InvalidateMix(UMixInterface * MixObj,const FInvalidationDetails & Details,int32 Priority=(int32)E_Priority::kNormal)
```

[Разбор связанной реализации](symbols-0824.md#sym-823737)

<a id="sym-823748"></a>

## MixManager::FlushMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixManager.h, строка 58 · prototype

```
UE_API void MixManager::FlushMix(UMixInterface * MixObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823731)

<a id="sym-823749"></a>

## UMixSettings::~UMixSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 16 · function

```
UMixSettings::~UMixSettings()
```

Передаёт управление FreeTargets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает FreeTargets()
```

<a id="sym-823750"></a>

## UMixSettings::FreeTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 21 · function

```
void UMixSettings::FreeTargets()
```

AST · строки 21–29

```
23 Если (_targets)
25   Вызывает _targets->clear()
26   Операция — delete _targets
27   Записывает в _targets значение nullptr
```

<a id="sym-823751"></a>

## UMixSettings::Free

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 31 · function

```
void UMixSettings::Free()
```

Передаёт управление FreeTargets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает FreeTargets()
```

<a id="sym-823752"></a>

## UMixSettings::InitTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 36 · function

```
void UMixSettings::InitTargets(size_t count)
```

AST · строки 36–41

```
38 Вызывает verify(_targets == nullptr)
40 Записывает в _targets значение new TargetTextureSetPtrVec(count)
```

<a id="sym-823753"></a>

## UMixSettings::SetTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 43 · function

```
void UMixSettings::SetTarget(size_t index,TargetTextureSetPtr & target)
```

AST · строки 43–47

```
45 Вызывает verify(index < (*_targets).size())
46 Записывает в (*_targets)[index] значение std::move(target)
```

<a id="sym-823754"></a>

## UMixSettings::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 50 · function

```
AsyncActionResultPtr UMixSettings::SetEditorMesh(AActor * actor)
```

AST с фрагментами · строки 50–67

```
52 Возвращает cti::make_continuable<ActionResultPtr>([this, actor](auto&& promise) mutable { RenderMesh_EditorScenePtr editorMesh(new RenderMesh_EditorScene(actor)); editorMesh->Load() .then([this, FWD_PROMISE(promise), editorMesh](ActionResultPtr fbxResult) mutable { Util::OnGameThread([this, FWD_PROMISE(promise), editorMesh]() mutable { SetMeshInternal<RenderMesh_EditorScene>(editorMesh, (int)MeshType::Editor, FVector::OneVector, FVector2D::UnitVector); promise.set_value(std::make_shared<ActionResult>(nullptr)); }); }); })
```

<a id="sym-823755"></a>

## UMixSettings::SetEditorMesh::__anon17a3245d0102

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 53 · function

```
UMixSettings::SetEditorMesh::__anon17a3245d0102(auto&& promise)
```

Лямбда AST с фрагментами · строки 53–65

```
52 Захват лямбды — [this, actor]
54 Объявляет — RenderMesh_EditorScenePtr editorMesh(new RenderMesh_EditorScene(actor));
56 Вызывает editorMesh->Load() .then([this, FWD_PROMISE(promise), editorMesh](ActionResultPtr fbxResult) mutable { Util::OnGameThread([this, FWD_PROMISE(promise), editorMesh]() mutable { SetMeshInternal<RenderMesh_EditorScene>(editorMesh, (int)MeshType::Editor, FVector::OneVector, FVector2D::UnitVector); promise.set_value(std::make_shared<ActionResult>(nullptr)); }); })
```

<a id="sym-823756"></a>

## UMixSettings::SetEditorMesh::__anon17a3245d0102::__anon17a3245d0202

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 58 · function

```
UMixSettings::SetEditorMesh::__anon17a3245d0102::__anon17a3245d0202(ActionResultPtr fbxResult)
```

Лямбда AST с фрагментами · строки 58–64

```
57 Захват лямбды — [this, FWD_PROMISE
59 Вложенное определение — Util::OnGameThread([this, FWD_PROMISE(promise), editorMesh]() mutable
63 Фрагмент с неоднозначным синтаксисом — )
63 Операция — ;
```

<a id="sym-823757"></a>

## UMixSettings::SetEditorMesh::__anon17a3245d0102::__anon17a3245d0202::__anon17a3245d0302

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 60 · function

```
UMixSettings::SetEditorMesh::__anon17a3245d0102::__anon17a3245d0202::__anon17a3245d0302()
```

Тело лямбды · строки 60–63

```
61 Вызывает SetMeshInternal<RenderMesh_EditorScene>(editorMesh, (int)MeshType::Editor, FVector::OneVector, FVector2D::UnitVector)
62 Вызывает promise.set_value(std::make_shared<ActionResult>(nullptr))
```

<a id="sym-823758"></a>

## UMixSettings::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 69 · function

```
AsyncActionResultPtr UMixSettings::SetEditorMesh(UStaticMeshComponent * meshComponent,UWorld * world)
```

AST с фрагментами · строки 69–86

```
71 Возвращает cti::make_continuable<ActionResultPtr>([this, meshComponent, world](auto&& promise) mutable { RenderMesh_EditorPtr editorMesh(new RenderMesh_Editor(meshComponent, world)); editorMesh->Load() .then([this, FWD_PROMISE(promise), editorMesh](ActionResultPtr fbxResult) mutable { Util::OnGameThread([this, FWD_PROMISE(promise), editorMesh]() mutable { SetMeshInternal<RenderMesh_Editor>(editorMesh, (int)MeshType::Editor, FVector::OneVector, FVector2D::UnitVector); promise.set_value(std::make_shared<ActionResult>(nullptr)); }); }); })
```

<a id="sym-823759"></a>

## UMixSettings::SetEditorMesh::__anon17a3245d0402

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 72 · function

```
UMixSettings::SetEditorMesh::__anon17a3245d0402(auto&& promise)
```

Лямбда AST с фрагментами · строки 72–84

```
71 Захват лямбды — [this, meshComponent, world]
73 Объявляет — RenderMesh_EditorPtr editorMesh(new RenderMesh_Editor(meshComponent, world));
75 Вызывает editorMesh->Load() .then([this, FWD_PROMISE(promise), editorMesh](ActionResultPtr fbxResult) mutable { Util::OnGameThread([this, FWD_PROMISE(promise), editorMesh]() mutable { SetMeshInternal<RenderMesh_Editor>(editorMesh, (int)MeshType::Editor, FVector::OneVector, FVector2D::UnitVector); promise.set_value(std::make_shared<ActionResult>(nullptr)); }); })
```

<a id="sym-823760"></a>

## UMixSettings::SetEditorMesh::__anon17a3245d0402::__anon17a3245d0502

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 77 · function

```
UMixSettings::SetEditorMesh::__anon17a3245d0402::__anon17a3245d0502(ActionResultPtr fbxResult)
```

Лямбда AST с фрагментами · строки 77–83

```
76 Захват лямбды — [this, FWD_PROMISE
78 Вложенное определение — Util::OnGameThread([this, FWD_PROMISE(promise), editorMesh]() mutable
82 Фрагмент с неоднозначным синтаксисом — )
82 Операция — ;
```

<a id="sym-823761"></a>

## UMixSettings::SetEditorMesh::__anon17a3245d0402::__anon17a3245d0502::__anon17a3245d0602

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 79 · function

```
UMixSettings::SetEditorMesh::__anon17a3245d0402::__anon17a3245d0502::__anon17a3245d0602()
```

Тело лямбды · строки 79–82

```
80 Вызывает SetMeshInternal<RenderMesh_Editor>(editorMesh, (int)MeshType::Editor, FVector::OneVector, FVector2D::UnitVector)
81 Вызывает promise.set_value(std::make_shared<ActionResult>(nullptr))
```

<a id="sym-823762"></a>

## UMixSettings::GetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 89 · function

```
RenderMeshPtr UMixSettings::GetMesh()
```

AST · строки 89–93

```
92 Возвращает _mesh
```

<a id="sym-823763"></a>

## UMixSettings::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 95 · function

```
void UMixSettings::SetMesh(RenderMeshPtr mesh)
```

Выполняет присваивание _mesh из mesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в _mesh значение mesh
```

<a id="sym-823764"></a>

## UMixSettings::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 101 · function

```
void UMixSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 101–140

```
103 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
105 Объявляет — const FName Name = (PropertyChangedEvent.Property != nullptr) ? PropertyChangedEvent.Property->GetFName() : NAME_None;
106 Объявляет — const FName MemberPropertyName = (PropertyChangedEvent.MemberProperty != NULL) ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
108 Если (!MemberPropertyName.IsNone())
110   Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMixSettings, XTiles) && !bAllowRectangularResolution && XTiles != YTiles)
112     Записывает в YTiles значение XTiles
114   Иначе
114     Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMixSettings, YTiles) && !bAllowRectangularResolution && XTiles != YTiles)
116       Записывает в XTiles значение YTiles
118     Иначе
118       Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMixSettings, Width) && !bAllowRectangularResolution && Width != Height)
120         Записывает в Height значение Width
122       Иначе
122         Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMixSettings, Height) && !bAllowRectangularResolution && Width != Height)
124           Записывает в Width значение Height
128 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMixSettings, ViewportSettings))
130   Если (Name == GET_MEMBER_NAME_CHECKED(FViewportSettings, Material))
132     Вызывает ViewportSettings.OnMaterialUpdate()
135 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(UMixSettings, PreviewMesh))
137   Вызывает OnPreviewMeshChangedEvent.Broadcast()
```

<a id="sym-823765"></a>

## UMixSettings::PostEditChangeChainProperty

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 142 · function

```
void UMixSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 142–166

```
144 Вызывает UObject::PostEditChangeChainProperty(PropertyChangedEvent)
146 Объявляет — FProperty* Property = PropertyChangedEvent.Property;
147 Объявляет — FProperty* MemberProperty = nullptr;
149 Если (PropertyChangedEvent.PropertyChain.GetActiveMemberNode())
151   Записывает в MemberProperty значение PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()
154 Если (MemberProperty && Property)
156   Если (MemberProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UMixSettings, ViewportSettings))
158     Объявляет — FName Name = Property->GetFName();
160     Если (Name == "Target")
162       Вызывает ViewportSettings.OnMaterialMappingChangedEvent.Broadcast()
```

<a id="sym-823766"></a>

## UMixSettings::Mix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 170 · function

```
UMixInterface * UMixSettings::Mix() const
```

AST · строки 170–173

```
172 Возвращает GetOuter() ? dynamic_cast<UMixInterface*>(GetOuter()) : nullptr
```

<a id="sym-823767"></a>

## UMixSettings::GetViewportSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 175 · function

```
FViewportSettings & UMixSettings::GetViewportSettings()
```

Границы Ctags · строки 175–178

```
177 Возвращает ViewportSettings
```

<a id="sym-823768"></a>

## UMixSettings::SetMeshInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.cpp, строка 181 · function

```
void UMixSettings::SetMeshInternal(RenderMeshPtr mesh,int meshType,FVector scale,FVector2D dimension)
```

AST · строки 181–283

```
183 Записывает в _mesh значение mesh
185 Объявляет — UWorld* world = Util::GetGameWorld();
187 Записывает в bIsPlane значение meshType == (int)MeshType::Plane
189 Если (IsPlane())
191   Записывает в PlaneDimensions значение dimension
194 Цикл — for (int i = 0; i < _sceneMeshes.Num(); i++)
196   Вызывает _sceneMeshes[i]->Clear()
200 Вызывает _sceneMeshes.Empty()
203 Вызывает FreeTargets()
205 Объявляет — TArray<MeshInfoPtr>& subMeshes = _mesh->Meshes();
207 Если (_mesh->GetMeshSplitType() == MeshSplitType::Single)
209   Вызывает _sceneMeshes.Add(_mesh)
211 Иначе
213   Объявляет — TMap<int, TArray<int>> materialsForTextureSets;
215   Цикл — for (int meshIndex = 0; meshIndex < _mesh->Meshes().Num(); meshIndex++)
217     Объявляет — MeshInfoPtr meshInfo = _mesh->Meshes()[meshIndex];
219     Если (!materialsForTextureSets.Contains(meshInfo->GetMaterialIndex()))
221       Вызывает materialsForTextureSets.Add(meshInfo->GetMaterialIndex(), TArray<int>())
224     Вызывает materialsForTextureSets[meshInfo->GetMaterialIndex()].Add(meshIndex)
227   Перебор — for (auto pair : materialsForTextureSets)
229     Вызывает UE_LOGF(LogMesh, Log, "Mesh Key : %d : Count : %d", pair.Key, pair.Value.Num())
232   Объявляет — TArray<int> textureSets;
233   Вызывает materialsForTextureSets.GetKeys(textureSets)
235   Вызывает _sceneMeshes.SetNum(textureSets.Num())
237   Объявляет — int textureSetIndex = 0;
239   Перебор — for (int materialIndex : textureSets)
241     Объявляет — TArray<int> meshesForTextureSet = materialsForTextureSets[materialIndex];
244     Объявляет — TArray<MeshInfoPtr> meshInfos;
246     Объявляет — MaterialInfoPtr matInfo = _mesh->CurrentMaterials()[materialIndex];
248     Цикл — for (int meshIndex = 0; meshIndex < _mesh->Meshes().Num(); meshIndex++)
250       Объявляет — auto subMesh = _mesh->Meshes()[meshIndex];
252       Если (subMesh->GetMaterialIndex() == materialIndex)
254         Вызывает meshInfos.Add(subMesh)
258     Объявляет — std::shared_ptr<RenderMeshClass> sceneMesh = std::make_shared<RenderMeshClass>(_mesh.get(), meshInfos, matInfo);
259     Записывает в _sceneMeshes[materialIndex] значение sceneMesh
263 Вызывает InitTargets(_sceneMeshes.Num())
266 Цикл — for (size_t smi = 0; smi < _sceneMeshes.Num(); smi++)
268   Вызывает _sceneMeshes[smi]->PrepareForRendering(world, scale)
270   Объявляет — TargetTextureSetPtr target = std::make_unique<TargetTextureSet> ( (int32)smi, _sceneMeshes[smi]->GetMaterialName(), _sceneMeshes[smi], Util::GDefaultWidth, Util::GDefaultHeight );
279   Вызывает target->Init()
281   Вызывает SetTarget(smi, target)
```

<a id="sym-823769"></a>

## UMixSettings::SetMeshInternal

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 178 · prototype

```
void UMixSettings::SetMeshInternal(RenderMeshPtr mesh,int meshType,FVector scale,FVector2D dimension)
```

[Разбор связанной реализации](symbols-0824.md#sym-823768)

<a id="sym-823770"></a>

## UMixSettings::SetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 179 · prototype

```
UE_API void UMixSettings::SetMesh(RenderMeshPtr mesh)
```

[Разбор связанной реализации](symbols-0824.md#sym-823763)

<a id="sym-823771"></a>

## UMixSettings::PostEditChangeProperty

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 184 · prototype

```
UE_API void UMixSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0824.md#sym-823764)

<a id="sym-823772"></a>

## UMixSettings::PostEditChangeChainProperty

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 185 · prototype

```
UE_API void UMixSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0824.md#sym-823765)

<a id="sym-823773"></a>

## UMixSettings::~UMixSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 189 · prototype

```
UE_API UMixSettings::~UMixSettings()
```

[Разбор связанной реализации](symbols-0824.md#sym-823749)

<a id="sym-823774"></a>

## UMixSettings::FreeTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 191 · prototype

```
UE_API void UMixSettings::FreeTargets()
```

[Разбор связанной реализации](symbols-0824.md#sym-823750)

<a id="sym-823775"></a>

## UMixSettings::InitTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 192 · prototype

```
UE_API void UMixSettings::InitTargets(size_t count)
```

[Разбор связанной реализации](symbols-0824.md#sym-823752)

<a id="sym-823776"></a>

## UMixSettings::SetTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 193 · prototype

```
UE_API void UMixSettings::SetTarget(size_t index,TargetTextureSetPtr & target)
```

[Разбор связанной реализации](symbols-0824.md#sym-823753)

<a id="sym-823777"></a>

## UMixSettings::Free

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 194 · prototype

```
UE_API void UMixSettings::Free()
```

[Разбор связанной реализации](symbols-0824.md#sym-823751)

<a id="sym-823778"></a>

## UMixSettings::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 197 · prototype

```
UE_API AsyncActionResultPtr UMixSettings::SetEditorMesh(AActor * actor)
```

[Разбор связанной реализации](symbols-0824.md#sym-823754)

<a id="sym-823779"></a>

## UMixSettings::SetEditorMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 198 · prototype

```
UE_API AsyncActionResultPtr UMixSettings::SetEditorMesh(UStaticMeshComponent * meshComponent,UWorld * world)
```

[Разбор связанной реализации](symbols-0824.md#sym-823758)

<a id="sym-823780"></a>

## UMixSettings::GetMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 201 · prototype

```
UE_API RenderMeshPtr UMixSettings::GetMesh()
```

[Разбор связанной реализации](symbols-0824.md#sym-823762)

<a id="sym-823781"></a>

## UMixSettings::Mix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 202 · prototype

```
UE_API UMixInterface * UMixSettings::Mix() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823766)

<a id="sym-823782"></a>

## UMixSettings::GetViewportSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 204 · prototype

```
UE_API FViewportSettings & UMixSettings::GetViewportSettings()
```

[Разбор связанной реализации](symbols-0824.md#sym-823767)

<a id="sym-823783"></a>

## UMixSettings::DECLARE_MULTICAST_DELEGATE

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 206 · prototype

```
UMixSettings::DECLARE_MULTICAST_DELEGATE(FPreviewMeshUpdateEvent)
```

Явное объявление · строки 206–206

```
Объявляет многоадресный делегат. Аргументы объявления — (FPreviewMeshUpdateEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-823784"></a>

## UMixSettings::GetPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 212 · function

```
TObjectPtr<UStaticMesh> UMixSettings::GetPreviewMesh() const
```

AST · строки 212–212

```
212 Возвращает PreviewMesh
```

<a id="sym-823785"></a>

## UMixSettings::SetPreviewMesh

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 213 · function

```
void UMixSettings::SetPreviewMesh(const TObjectPtr<UStaticMesh> & InPreviewMesh)
```

Выполняет присваивание this->PreviewMesh из InPreviewMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 213–213

```
213 Записывает в this->PreviewMesh значение InPreviewMesh
```

<a id="sym-823786"></a>

## UMixSettings::IsPlane

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 214 · function

```
bool UMixSettings::IsPlane() const
```

AST · строки 214–214

```
214 Возвращает bIsPlane
```

<a id="sym-823787"></a>

## UMixSettings::GetPlaneDimensions

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 215 · function

```
FVector2D UMixSettings::GetPlaneDimensions() const
```

AST · строки 215–215

```
215 Возвращает PlaneDimensions
```

<a id="sym-823788"></a>

## UMixSettings::Target

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 216 · function

```
const TargetTextureSetPtr & UMixSettings::Target(size_t index) const
```

Границы Ctags · строки 216–216

```
216 Вызывает verify(index < _targets->size())
216 Возвращает (*_targets)[index]
```

<a id="sym-823789"></a>

## UMixSettings::Target

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 217 · function

```
TargetTextureSetPtr & UMixSettings::Target(size_t index)
```

Границы Ctags · строки 217–217

```
217 Вызывает verify(index < _targets->size())
217 Возвращает (*_targets)[index]
```

<a id="sym-823790"></a>

## UMixSettings::NumTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 218 · function

```
size_t UMixSettings::NumTargets() const
```

AST · строки 218–218

```
218 Возвращает _targets ? static_cast<int32>(_targets->size()) : 0
```

<a id="sym-823791"></a>

## UMixSettings::Workflow

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 220 · function

```
PBRWorkflowMode UMixSettings::Workflow() const
```

AST · строки 220–220

```
220 Возвращает _workflow
```

<a id="sym-823792"></a>

## UMixSettings::Workflow

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 221 · function

```
PBRWorkflowMode & UMixSettings::Workflow()
```

Границы Ctags · строки 221–221

```
221 Возвращает _workflow
```

<a id="sym-823793"></a>

## UMixSettings::SetWidth

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 222 · function

```
void UMixSettings::SetWidth(EResolution InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–222

```
222 Записывает в Width значение InWidth
```

<a id="sym-823794"></a>

## UMixSettings::SetHeight

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 223 · function

```
void UMixSettings::SetHeight(EResolution InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в Height значение InHeight
```

<a id="sym-823795"></a>

## UMixSettings::SetTextureFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 224 · function

```
void UMixSettings::SetTextureFormat(ETG_TextureFormat InFormat)
```

Выполняет присваивание TextureFormat из InFormat. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–224

```
224 Записывает в TextureFormat значение InFormat
```

<a id="sym-823796"></a>

## UMixSettings::GetMidPoint

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 225 · function

```
float UMixSettings::GetMidPoint() const
```

AST · строки 225–225

```
225 Возвращает MidPoint
```

<a id="sym-823797"></a>

## UMixSettings::GetStandardHeight

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 226 · function

```
float UMixSettings::GetStandardHeight() const
```

AST · строки 226–226

```
226 Возвращает StandardHeight
```

<a id="sym-823798"></a>

## UMixSettings::GetWidth

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 227 · function

```
int32 UMixSettings::GetWidth() const
```

AST · строки 227–227

```
227 Возвращает static_cast<int32>(Width)
```

<a id="sym-823799"></a>

## UMixSettings::GetHeight

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 228 · function

```
int32 UMixSettings::GetHeight() const
```

AST · строки 228–228

```
228 Возвращает static_cast<int32>(Height)
```

<a id="sym-823800"></a>

## UMixSettings::GetXTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 229 · function

```
int32 UMixSettings::GetXTiles() const
```

AST · строки 229–229

```
229 Возвращает static_cast<int32>(XTiles)
```

<a id="sym-823801"></a>

## UMixSettings::GetYTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 230 · function

```
int32 UMixSettings::GetYTiles() const
```

AST · строки 230–230

```
230 Возвращает static_cast<int32>(YTiles)
```

<a id="sym-823802"></a>

## UMixSettings::GetXTileSize

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 231 · function

```
int32 UMixSettings::GetXTileSize() const
```

AST · строки 231–231

```
231 Возвращает GetWidth() / GetXTiles()
```

<a id="sym-823803"></a>

## UMixSettings::GetYTileSize

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 232 · function

```
int32 UMixSettings::GetYTileSize() const
```

AST · строки 232–232

```
232 Возвращает GetHeight() / GetYTiles()
```

<a id="sym-823804"></a>

## UMixSettings::GetTextureFormat

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 233 · function

```
ETG_TextureFormat UMixSettings::GetTextureFormat() const
```

AST · строки 233–233

```
233 Возвращает TextureFormat
```

<a id="sym-823805"></a>

## UMixSettings::GetDescriptor

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixSettings.h, строка 235 · function

```
BufferDescriptor UMixSettings::GetDescriptor() const
```

AST · строки 235–247

```
237 Объявляет — uint32 NumChannels = 0;
238 Объявляет — BufferFormat Format = BufferFormat::Auto;
239 Вызывает TextureHelper::GetBufferFormatAndChannelsFromTGTextureFormat(TextureFormat, Format, NumChannels)
240 Возвращает BufferDescriptor( GetWidth(), GetHeight(), NumChannels, Format, FLinearColor::Black )
```

<a id="sym-823806"></a>

## MixTargetUpdate::MixTargetUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 10 · function

```
MixTargetUpdate::MixTargetUpdate(TWeakObjectPtr<UMixInterface> InMixObj,int32 InTargetId)
```

AST · строки 10–16

```
11 Инициализирует — : MixObj(InMixObj) , InvalidationMatrix(InMixObj->GetNumXTiles(), InMixObj->GetNumYTiles()) , TargetId(InTargetId)
15 Вызывает check(TargetId >= 0)
```

<a id="sym-823807"></a>

## MixTargetUpdate::MixTargetUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 18 · function

```
MixTargetUpdate::MixTargetUpdate(TWeakObjectPtr<UMixInterface> InMixObj,const TileInvalidateMatrix & InInvalidationMatrix,int32 InTargetId)
```

AST · строки 18–22

```
19 Инициализирует — : MixTargetUpdate(InMixObj, InTargetId)
21 Записывает в InvalidationMatrix значение InInvalidationMatrix
```

<a id="sym-823808"></a>

## MixTargetUpdate::~MixTargetUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 24 · function

```
MixTargetUpdate::~MixTargetUpdate()
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-823809"></a>

## MixTargetUpdate::InvalidateTile

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 28 · function

```
void MixTargetUpdate::InvalidateTile(int32 Row,int32 Col)
```

AST · строки 28–32

```
30 Вызывает check(CheckIsValid(Row, Col))
31 Записывает в InvalidationMatrix[Row][Col] значение true
```

<a id="sym-823810"></a>

## MixTargetUpdate::InvalidateAllTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 34 · function

```
void MixTargetUpdate::InvalidateAllTiles()
```

AST · строки 34–38

```
36 Цикл — for (size_t Index = 0; Index < InvalidationMatrix.Length(); Index++)
37   Записывает в InvalidationMatrix.Tiles()[Index] значение 1
```

<a id="sym-823811"></a>

## MixTargetUpdate::InvalidateNoTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 40 · function

```
void MixTargetUpdate::InvalidateNoTiles()
```

AST · строки 40–44

```
42 Цикл — for (size_t Index = 0; Index < InvalidationMatrix.Length(); Index++)
43   Записывает в InvalidationMatrix.Tiles()[Index] значение 0
```

<a id="sym-823812"></a>

## MixUpdateCycle::MixUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 47 · function

```
MixUpdateCycle::MixUpdateCycle(const FInvalidationDetails & InDetails)
```

AST · строки 47–55

```
48 Инициализирует — : MixObj(InDetails.Mix) , Details(InDetails)
51 Вызывает check(MixObj.Get())
53 Объявляет — size_t NumTargets = MixObj->GetSettings()->NumTargets();
54 Вызывает Targets.resize(NumTargets)
```

<a id="sym-823813"></a>

## MixUpdateCycle::~MixUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 57 · function

```
MixUpdateCycle::~MixUpdateCycle()
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-823814"></a>

## MixUpdateCycle::MergeDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 61 · function

```
void MixUpdateCycle::MergeDetails(const FInvalidationDetails & InDetails)
```

Передаёт управление Details.Merge с аргументами InDetails. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Details.Merge(InDetails)
```

<a id="sym-823815"></a>

## MixUpdateCycle::SetBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 66 · function

```
void MixUpdateCycle::SetBatch(std::shared_ptr<JobBatch> InBatch)
```

AST · строки 66–70

```
68 Вызывает check(!Batch && InBatch)
69 Записывает в Batch значение InBatch
```

<a id="sym-823816"></a>

## MixUpdateCycle::NoCache

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 72 · function

```
bool MixUpdateCycle::NoCache() const
```

AST · строки 72–75

```
74 Возвращает Details.IsDiscard() || Batch->IsNoCache()
```

<a id="sym-823817"></a>

## MixUpdateCycle::Begin

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 77 · function

```
void MixUpdateCycle::Begin()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-823818"></a>

## MixUpdateCycle::End

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 81 · function

```
void MixUpdateCycle::End()
```

AST · строки 81–90

```
83 Вызывает check(IsInGameThread())
85 Если (Batch)
87   Вызывает UE_LOGF(LogBatch, Log, "ENDING scene cycle for batch: %llu", Batch->GetBatchId())
88   Записывает в Batch значение nullptr
```

<a id="sym-823819"></a>

## MixUpdateCycle::PushMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 92 · function

```
void MixUpdateCycle::PushMix(UMixInterface * mix)
```

Передаёт управление ActiveMixStack.Push с аргументами mix. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает ActiveMixStack.Push(mix)
```

<a id="sym-823820"></a>

## MixUpdateCycle::PopMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 97 · function

```
void MixUpdateCycle::PopMix()
```

Передаёт управление ActiveMixStack.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает ActiveMixStack.Pop()
```

<a id="sym-823821"></a>

## MixUpdateCycle::TopMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 102 · function

```
UMixInterface * MixUpdateCycle::TopMix()
```

Возвращает результат ActiveMixStack.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает ActiveMixStack.Top()
```

<a id="sym-823822"></a>

## MixUpdateCycle::ContainsMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 107 · function

```
bool MixUpdateCycle::ContainsMix(UMixInterface * InMixObj) const
```

Возвращает результат ActiveMixStack.Contains с аргументами InMixObj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает ActiveMixStack.Contains(InMixObj)
```

<a id="sym-823823"></a>

## MixUpdateCycle::LastAddedJob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 112 · function

```
JobPtrW MixUpdateCycle::LastAddedJob(int32 InTargetId) const
```

AST · строки 112–116

```
114 Вызывает check(InTargetId >= 0 && InTargetId < (int32)Targets.size())
115 Возвращает Targets[InTargetId]->GetLastAddedJob()
```

<a id="sym-823824"></a>

## MixUpdateCycle::AddJob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 118 · function

```
JobPtrW MixUpdateCycle::AddJob(int32 InTargetId,JobUPtr JobObj)
```

AST · строки 118–152

```
120 Вызывает check(InTargetId >= 0 && InTargetId < (int32)Targets.size())
122 Объявляет — JobPtrW JobW = Batch->AddJob(std::move(JobObj));
124 Объявляет — JobRunInfo RunInfo;
125 Записывает в RunInfo.JobScheduler значение TextureGraphEngine::GetScheduler()
126 Записывает в RunInfo.Batch значение Batch.get()
127 Записывает в RunInfo.Cycle значение Batch->GetCycle()
128 Записывает в RunInfo.ThisJob значение JobW
130 Объявляет — JobPtr JobS = JobW.lock();
133 Если (JobS->CheckCulled(RunInfo))
135   Вызывает UE_LOGF(LogBatch, VeryVerbose, "MixUpdateCycle::AddJob  Job [%llu]: IsCulled", Batch->GetBatchId())
138 Объявляет — SceneTargetUpdatePtr Target = Targets[InTargetId];
140 Если (JobS->GetResult())
142   Записывает в JobS->GetResult()->Job() значение JobW
143   Если (Details.IsDiscard())
144     Вызывает JobS->GetResult()->SetTransient()
148 Если (JobS->IsCulled())
149   Вызывает Batch->RemoveJob(JobW)
151 Возвращает JobW
```

<a id="sym-823825"></a>

## MixUpdateCycle::AddTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 154 · function

```
void MixUpdateCycle::AddTarget(SceneTargetUpdatePtr Target)
```

AST · строки 154–163

```
156 Вызывает check(Target)
158 Объявляет — int32 TargetId = Target->GetTargetId();
159 Вызывает check((size_t)TargetId < Targets.size())
161 Вызывает check(!Targets[TargetId])
162 Записывает в Targets[TargetId] значение Target
```

<a id="sym-823826"></a>

## MixUpdateCycle::LODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 165 · function

```
uint32 MixUpdateCycle::LODLevel() const
```

AST с фрагментами · строки 165–185

```
167 Возвращает 0
174 Ветка препроцессора — #if 0 /// TODO: Make this better, but hardcoded for the time being
175   Объявляет — static const uint32 maxLODSize = 1024;
177   Объявляет — uint32 mixSize = (uint32)std::max(_mix->Width(), _mix->Height());
178   Объявляет — uint32 lod = 0;
180   Если (mixSize > maxLODSize)
181     Записывает в lod значение mixSize / maxLODSize
```

<a id="sym-823827"></a>

## MixUpdateCycle::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 187 · function

```
void MixUpdateCycle::AddReferencedObjects(FReferenceCollector & collector)
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-823828"></a>

## MixUpdateCycle::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.cpp, строка 191 · function

```
FString MixUpdateCycle::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "MixUpdateCycle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает TEXT("MixUpdateCycle")
```

<a id="sym-823829"></a>

## MixTextureSet::MixTextureSet

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 29 · function

```
MixTextureSet::MixTextureSet()
```

AST · строки 29–29

```
29 Инициализирует — : TextureSet(1, 1)
29 Пустое тело функции.
```

<a id="sym-823830"></a>

## MixTargetUpdate::MixTargetUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 46 · prototype

```
UE_API MixTargetUpdate::MixTargetUpdate(TWeakObjectPtr<UMixInterface> InMixObj,int32 InTargetId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823806)

<a id="sym-823831"></a>

## MixTargetUpdate::MixTargetUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 47 · prototype

```
UE_API MixTargetUpdate::MixTargetUpdate(TWeakObjectPtr<UMixInterface> InMixObj,const TileInvalidateMatrix & InInvalidationMatrix,int32 InTargetId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823807)

<a id="sym-823832"></a>

## MixTargetUpdate::~MixTargetUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 48 · prototype

```
UE_API MixTargetUpdate::~MixTargetUpdate()
```

[Разбор связанной реализации](symbols-0824.md#sym-823808)

<a id="sym-823833"></a>

## MixTargetUpdate::InvalidateTile

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 50 · prototype

```
UE_API void MixTargetUpdate::InvalidateTile(int32 Row,int32 Col)
```

[Разбор связанной реализации](symbols-0824.md#sym-823809)

<a id="sym-823834"></a>

## MixTargetUpdate::InvalidateAllTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 51 · prototype

```
UE_API void MixTargetUpdate::InvalidateAllTiles()
```

[Разбор связанной реализации](symbols-0824.md#sym-823810)

<a id="sym-823835"></a>

## MixTargetUpdate::InvalidateNoTiles

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 52 · prototype

```
UE_API void MixTargetUpdate::InvalidateNoTiles()
```

[Разбор связанной реализации](symbols-0824.md#sym-823811)

<a id="sym-823836"></a>

## MixTargetUpdate::GetInvalidationMatrix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 58 · function

```
const TileInvalidateMatrix & MixTargetUpdate::GetInvalidationMatrix() const
```

Границы Ctags · строки 58–58

```
58 Возвращает InvalidationMatrix
```

<a id="sym-823837"></a>

## MixTargetUpdate::CheckIsValid

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 59 · function

```
bool MixTargetUpdate::CheckIsValid(int32 Row,int32 Col) const
```

AST · строки 59–59

```
59 Возвращает (size_t)Row < InvalidationMatrix.Rows() && (size_t)Col < InvalidationMatrix.Cols()
```

<a id="sym-823838"></a>

## MixTargetUpdate::IsInvalidated

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 60 · function

```
bool MixTargetUpdate::IsInvalidated(int32 Row,int32 Col) const
```

AST · строки 60–60

```
60 Вызывает check(CheckIsValid(Row, Col))
60 Возвращает InvalidationMatrix(Row, Col) != 0
```

<a id="sym-823839"></a>

## MixTargetUpdate::GetLastRender

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 61 · function

```
MixTextureSet & MixTargetUpdate::GetLastRender()
```

Границы Ctags · строки 61–61

```
61 Возвращает LastRender
```

<a id="sym-823840"></a>

## MixTargetUpdate::GetTargetId

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 62 · function

```
int32 MixTargetUpdate::GetTargetId() const
```

AST · строки 62–62

```
62 Возвращает TargetId
```

<a id="sym-823841"></a>

## MixTargetUpdate::GetLastAddedJob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 63 · function

```
JobPtrW MixTargetUpdate::GetLastAddedJob() const
```

AST · строки 63–63

```
63 Возвращает LastAddedJob
```

<a id="sym-823842"></a>

## MixUpdateCycle::AddReferencedObjects

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 94 · prototype

```
UE_API void MixUpdateCycle::AddReferencedObjects(FReferenceCollector & collector)
```

[Разбор связанной реализации](symbols-0824.md#sym-823827)

Комментарий исходника

```
into the actual LayerComponent [_dynamic] textures.


FGCObject overrides
```

<a id="sym-823843"></a>

## MixUpdateCycle::GetReferencerName

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 95 · prototype

```
UE_API FString MixUpdateCycle::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823828)

<a id="sym-823844"></a>

## MixUpdateCycle::MixUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 98 · prototype

```
UE_API MixUpdateCycle::MixUpdateCycle(const FInvalidationDetails & InDetails)
```

[Разбор связанной реализации](symbols-0824.md#sym-823812)

<a id="sym-823845"></a>

## MixUpdateCycle::~MixUpdateCycle

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 99 · prototype

```
UE_API MixUpdateCycle::~MixUpdateCycle()
```

[Разбор связанной реализации](symbols-0824.md#sym-823813)

<a id="sym-823846"></a>

## MixUpdateCycle::AddJob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 101 · prototype

```
UE_API JobPtrW MixUpdateCycle::AddJob(int32 InTargetId,JobUPtr JobObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823824)

<a id="sym-823847"></a>

## MixUpdateCycle::AddTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 102 · prototype

```
UE_API void MixUpdateCycle::AddTarget(SceneTargetUpdatePtr Target)
```

[Разбор связанной реализации](symbols-0824.md#sym-823825)

<a id="sym-823848"></a>

## MixUpdateCycle::Begin

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 104 · prototype

```
UE_API void MixUpdateCycle::Begin()
```

[Разбор связанной реализации](symbols-0824.md#sym-823817)

<a id="sym-823849"></a>

## MixUpdateCycle::End

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 105 · prototype

```
UE_API void MixUpdateCycle::End()
```

[Разбор связанной реализации](symbols-0824.md#sym-823818)

<a id="sym-823850"></a>

## MixUpdateCycle::PushMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 107 · prototype

```
UE_API void MixUpdateCycle::PushMix(UMixInterface * mix)
```

[Разбор связанной реализации](symbols-0824.md#sym-823819)

<a id="sym-823851"></a>

## MixUpdateCycle::PopMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 108 · prototype

```
UE_API void MixUpdateCycle::PopMix()
```

[Разбор связанной реализации](symbols-0824.md#sym-823820)

<a id="sym-823852"></a>

## MixUpdateCycle::TopMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 109 · prototype

```
UE_API UMixInterface * MixUpdateCycle::TopMix()
```

[Разбор связанной реализации](symbols-0824.md#sym-823821)

<a id="sym-823853"></a>

## MixUpdateCycle::ContainsMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 110 · prototype

```
UE_API bool MixUpdateCycle::ContainsMix(UMixInterface * InMixObj) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823822)

<a id="sym-823854"></a>

## MixUpdateCycle::LastAddedJob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 112 · prototype

```
UE_API JobPtrW MixUpdateCycle::LastAddedJob(int32 InTargetId) const
```

[Разбор связанной реализации](symbols-0824.md#sym-823823)

<a id="sym-823855"></a>

## MixUpdateCycle::SetBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 113 · prototype

```
UE_API void MixUpdateCycle::SetBatch(std::shared_ptr<JobBatch> InBatch)
```

[Разбор связанной реализации](symbols-0824.md#sym-823815)

<a id="sym-823856"></a>

## MixUpdateCycle::LODLevel

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 114 · prototype

```
UE_API uint32 MixUpdateCycle::LODLevel() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823826)

<a id="sym-823857"></a>

## MixUpdateCycle::NoCache

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 115 · prototype

```
UE_API bool MixUpdateCycle::NoCache() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823816)

<a id="sym-823858"></a>

## MixUpdateCycle::MergeDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 116 · prototype

```
UE_API void MixUpdateCycle::MergeDetails(const FInvalidationDetails & InDetails)
```

[Разбор связанной реализации](symbols-0824.md#sym-823814)

<a id="sym-823859"></a>

## MixUpdateCycle::GetTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 117 · function

```
SceneTargetUpdatePtr MixUpdateCycle::GetTarget(size_t targetId)
```

AST · строки 117–117

```
117 Вызывает check(targetId < Targets.size())
117 Возвращает Targets[targetId]
```

<a id="sym-823860"></a>

## MixUpdateCycle::GetDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 123 · function

```
const FInvalidationDetails & MixUpdateCycle::GetDetails() const
```

Границы Ctags · строки 123–123

```
123 Возвращает Details
```

<a id="sym-823861"></a>

## MixUpdateCycle::GetBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 124 · function

```
const JobBatch * MixUpdateCycle::GetBatch() const
```

Возвращает результат Batch.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает Batch.get()
```

<a id="sym-823862"></a>

## MixUpdateCycle::GetNumTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 125 · function

```
size_t MixUpdateCycle::GetNumTargets() const
```

Возвращает результат Targets.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает Targets.size()
```

<a id="sym-823863"></a>

## MixUpdateCycle::GetMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 126 · function

```
UMixInterface * MixUpdateCycle::GetMix()
```

Границы Ctags · строки 126–126

```
126 Возвращает MixObj.IsValid() ? MixObj.Get() : nullptr
```

<a id="sym-823864"></a>

## MixUpdateCycle::IsTweaking

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/MixUpdateCycle.h, строка 127 · function

```
bool MixUpdateCycle::IsTweaking() const
```

AST · строки 127–127

```
127 Возвращает Details.bTweaking
```

<a id="sym-823865"></a>

## FViewportSettings::GetMaterialMappingInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 10 · function

```
FName FViewportSettings::GetMaterialMappingInfo(const FName MaterialInput)
```

AST · строки 10–21

```
12 Перебор — for(const FMaterialMappingInfo& MappingInfo : MaterialMappingInfos)
14   Если (MappingInfo.MaterialInput == MaterialInput)
16     Возвращает MappingInfo.Target
20 Возвращает FName()
```

<a id="sym-823866"></a>

## FViewportSettings::ContainsMaterialMappingInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 23 · function

```
bool FViewportSettings::ContainsMaterialMappingInfo(const FName InMaterialInput)
```

AST · строки 23–32

```
25 Если (MaterialMappingInfos.Num() > 0)
27   Объявляет — const FMaterialMappingInfo& MappingInfo = MaterialMappingInfos[0];
28   Возвращает MappingInfo.MaterialInput == InMaterialInput
31 Возвращает false
```

<a id="sym-823867"></a>

## FViewportSettings::SetDefaultTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 34 · function

```
void FViewportSettings::SetDefaultTarget(FName DefaultTargetName)
```

AST · строки 34–40

```
36 Если (MaterialMappingInfos.Num() > 0)
38   Записывает в MaterialMappingInfos[0].Target значение DefaultTargetName
```

<a id="sym-823868"></a>

## FViewportSettings::GetDefaultMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 42 · function

```
UMaterial * FViewportSettings::GetDefaultMaterial()
```

AST с фрагментами · строки 42–49

```
44 Объявляет — UMaterial* LoadedMaterial = TextureGraphEngine::GetMaterialManager()->LoadMaterial(TEXT("Scene/M_BasicMaterial"));
46 Вызывает check(LoadedMaterial)
48 Возвращает LoadedMaterial
```

<a id="sym-823869"></a>

## FViewportSettings::GetMaterialName

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 51 · function

```
FName FViewportSettings::GetMaterialName() const
```

AST · строки 51–59

```
53 Если (Material)
55   Возвращает Material->GetFName()
58 Возвращает NAME_None
```

<a id="sym-823870"></a>

## FViewportSettings::InitDefaultSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 61 · function

```
void FViewportSettings::InitDefaultSettings(FName InitialTargetName)
```

AST · строки 61–73

```
63 Объявляет — UMaterial* LoadedMaterial = GetDefaultMaterial();
65 Если (LoadedMaterial)
67   Записывает в Material значение LoadedMaterial
69   Вызывает OnMaterialUpdate()
70   Вызывает SetDefaultTarget(InitialTargetName)
```

<a id="sym-823871"></a>

## FViewportSettings::RemoveMaterialMappingForTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 75 · function

```
bool FViewportSettings::RemoveMaterialMappingForTarget(const FName OutputNode)
```

AST · строки 75–89

```
77 Перебор — for(FMaterialMappingInfo& MappingInfo : MaterialMappingInfos)
79   Если (MappingInfo.Target == OutputNode)
81     Записывает в MappingInfo.Target значение FName()
83     Вызывает OnMaterialMappingChangedEvent.Broadcast()
84     Возвращает true
88 Возвращает false
```

<a id="sym-823872"></a>

## FViewportSettings::OnMaterialUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 91 · function

```
void FViewportSettings::OnMaterialUpdate()
```

AST · строки 91–129

```
93 Если (!Material)
95   Записывает в Material значение GetDefaultMaterial()
98 Если (Material)
100   Объявляет — TArray<FMaterialParameterInfo> OutParameterInfo;
101   Объявляет — TArray<FGuid> OutParameterIds;
103   Вызывает Material->GetAllTextureParameterInfo(OutParameterInfo, OutParameterIds)
105   Вызывает MaterialMappingInfos.Empty()
107   Перебор — for (FMaterialParameterInfo Param : OutParameterInfo)
109     Объявляет — FMaterialMappingInfo MappingInfo;
110     Записывает в MappingInfo.MaterialInput значение Param.Name
112     Если (!ContainsMaterialMappingInfo(Param.Name))
114       Вызывает MaterialMappingInfos.Add(MappingInfo)
119   Если (MaterialMappingInfos.Num() > 1)
121     Вызывает MaterialMappingInfos.Sort([](const FMaterialMappingInfo& A, const FMaterialMappingInfo& B) { return A.MaterialInput.LexicalLess(B.MaterialInput); })
127   Вызывает OnViewportMaterialChangedEvent.Broadcast()
```

<a id="sym-823873"></a>

## FViewportSettings::OnMaterialUpdate::__anon2582f1ef0102

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 122 · function

```
FViewportSettings::OnMaterialUpdate::__anon2582f1ef0102(const FMaterialMappingInfo& A, const FMaterialMappingInfo& B)
```

Лямбда AST · строки 122–124

```
121 Захват лямбды — []
123 Возвращает A.MaterialInput.LexicalLess(B.MaterialInput)
```

<a id="sym-823874"></a>

## FViewportSettings::OnTargetRename

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 131 · function

```
void FViewportSettings::OnTargetRename(const FName OldName,const FName NewName)
```

AST · строки 131–148

```
133 Объявляет — bool bTargetUpdated = false;
135 Перебор — for(FMaterialMappingInfo& MappingInfo : MaterialMappingInfos)
137   Если (MappingInfo.HasTarget() && MappingInfo.Target == OldName)
139     Записывает в MappingInfo.Target значение NewName
140     Записывает в bTargetUpdated значение true
144 Если (bTargetUpdated)
146   Вызывает OnMaterialMappingChangedEvent.Broadcast()
```

<a id="sym-823875"></a>

## FViewportSettings::NumAssignedTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.cpp, строка 150 · function

```
int FViewportSettings::NumAssignedTargets()
```

AST · строки 150–162

```
152 Объявляет — int ValidTargets = 0;
153 Перебор — for(const FMaterialMappingInfo& MappingInfo : MaterialMappingInfos)
155   Если (MappingInfo.HasTarget())
157     Операция — ValidTargets++
161 Возвращает ValidTargets
```

<a id="sym-823876"></a>

## FMaterialMappingInfo::GENERATED_USTRUCT_BODY

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 14 · prototype

```
FMaterialMappingInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-823877"></a>

## FMaterialMappingInfo::HasTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 22 · function

```
bool FMaterialMappingInfo::HasTarget() const
```

AST · строки 22–22

```
22 Возвращает !Target.IsNone()
```

<a id="sym-823878"></a>

## FViewportSettings::InitDefaultSettings

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 36 · prototype

```
UE_API void FViewportSettings::InitDefaultSettings(FName InitialTargetName)
```

[Разбор связанной реализации](symbols-0824.md#sym-823870)

<a id="sym-823879"></a>

## FViewportSettings::SetDefaultTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 37 · prototype

```
UE_API void FViewportSettings::SetDefaultTarget(FName DefaultTargetName)
```

[Разбор связанной реализации](symbols-0824.md#sym-823867)

<a id="sym-823880"></a>

## FViewportSettings::GetDefaultMaterial

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 39 · prototype

```
UE_API UMaterial * FViewportSettings::GetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0824.md#sym-823868)

<a id="sym-823881"></a>

## FViewportSettings::GetMaterialName

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 41 · prototype

```
UE_API FName FViewportSettings::GetMaterialName() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823869)

<a id="sym-823882"></a>

## FViewportSettings::GetMaterialMappingInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 42 · prototype

```
UE_API FName FViewportSettings::GetMaterialMappingInfo(const FName MaterialInput)
```

[Разбор связанной реализации](symbols-0824.md#sym-823865)

<a id="sym-823883"></a>

## FViewportSettings::ContainsMaterialMappingInfo

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 43 · prototype

```
UE_API bool FViewportSettings::ContainsMaterialMappingInfo(const FName InMaterialInput)
```

[Разбор связанной реализации](symbols-0824.md#sym-823866)

<a id="sym-823884"></a>

## FViewportSettings::RemoveMaterialMappingForTarget

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 45 · prototype

```
UE_API bool FViewportSettings::RemoveMaterialMappingForTarget(FName OutputNode)
```

[Разбор связанной реализации](symbols-0824.md#sym-823871)

<a id="sym-823885"></a>

## FViewportSettings::OnMaterialUpdate

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 46 · prototype

```
UE_API void FViewportSettings::OnMaterialUpdate()
```

[Разбор связанной реализации](symbols-0824.md#sym-823872)

<a id="sym-823886"></a>

## FViewportSettings::OnTargetRename

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 47 · prototype

```
UE_API void FViewportSettings::OnTargetRename(const FName OldName,const FName NewName)
```

[Разбор связанной реализации](symbols-0824.md#sym-823874)

<a id="sym-823887"></a>

## FViewportSettings::NumAssignedTargets

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 49 · prototype

```
UE_API int FViewportSettings::NumAssignedTargets()
```

[Разбор связанной реализации](symbols-0824.md#sym-823875)

<a id="sym-823888"></a>

## FViewportSettings::DECLARE_MULTICAST_DELEGATE

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 51 · prototype

```
FViewportSettings::DECLARE_MULTICAST_DELEGATE(FViewportSettingsUpdateEvent)
```

Явное объявление · строки 51–51

```
Объявляет многоадресный делегат. Аргументы объявления — (FViewportSettingsUpdateEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-823889"></a>

## FViewportSettings::DECLARE_MULTICAST_DELEGATE

Plugins/TextureGraph/Source/TextureGraphEngine/Model/Mix/ViewportSettings.h, строка 54 · prototype

```
FViewportSettings::DECLARE_MULTICAST_DELEGATE(FMaterialMappingChangedEvent)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FMaterialMappingChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-823890"></a>

## FInvalidationDetails::FInvalidationDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 11 · function

```
FInvalidationDetails::FInvalidationDetails(const TWeakObjectPtr<UMixInterface> mix_)
```

AST · строки 11–13

```
11 Инициализирует — : Mix(mix_)
12 Пустое тело функции.
```

<a id="sym-823891"></a>

## FInvalidationDetails::All

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 15 · function

```
FInvalidationDetails & FInvalidationDetails::All()
```

Границы Ctags · строки 15–30

```
17 Объявляет — auto OnDoneCurrent = OnDone;
18 Записывает в *this значение FInvalidationDetails(Mix)
19 Если (OnDone.IsBound())
22   Записывает в OnDone значение OnDoneCurrent
25 Записывает в bRender значение true
27 Записывает в bSelective значение false
29 Возвращает *this
```

<a id="sym-823892"></a>

## FInvalidationDetails::None

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 32 · function

```
FInvalidationDetails & FInvalidationDetails::None()
```

Границы Ctags · строки 32–36

```
34 Записывает в *this значение FInvalidationDetails(Mix)
35 Возвращает *this
```

<a id="sym-823893"></a>

## FInvalidationDetails::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 38 · function

```
CHashPtr FInvalidationDetails::Hash() const
```

AST · строки 38–55

```
40 Если (HashValue)
41   Возвращает HashValue
43 Объявляет — HashTypeVec Hashes = { MX_HASH_VAL_DEF(bReload), MX_HASH_VAL_DEF(bSelective), MX_HASH_VAL_DEF(bForceInvalidateParent), MX_HASH_VAL_DEF(bRender), };
51 Объявляет — HashType FinalHashValue = DataUtil::Hash(Hashes);
52 Записывает в HashValue значение std::make_shared<CHash>(FinalHashValue, true)
54 Возвращает HashValue
```

<a id="sym-823894"></a>

## FInvalidationDetails::Merge

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 57 · function

```
FInvalidationDetails & FInvalidationDetails::Merge(const FInvalidationDetails & Details)
```

Границы Ctags · строки 57–81

```
59 Объявляет — FInvalidationDetails CurrentDetails = *this;
60 Записывает в *this значение Details
64 Вызывает check(!OnDoneMergedInternal.IsBound())
65 Записывает в OnDoneMergedInternal значение CurrentDetails.OnDoneMergedInternal
67 Если (CurrentDetails.OnDone.IsBound())
68   Вызывает OnDoneMergedInternal.Add(CurrentDetails.OnDone)
72 Записывает в bTweaking значение CurrentDetails.bTweaking && Details.bTweaking
73 Записывает в bRender значение CurrentDetails.bRender || Details.bRender
75 Обновляет bSelective операцией &= с CurrentDetails.bSelective
78 Записывает в HashValue значение nullptr
80 Возвращает *this
```

<a id="sym-823895"></a>

## FInvalidationDetails::BroadcastOnDone

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 83 · function

```
void FInvalidationDetails::BroadcastOnDone() const
```

AST · строки 83–89

```
85 Вызывает OnDone.ExecuteIfBound(this)
86 Вызывает OnDoneMergedInternal.Broadcast(this)
87 Вызывает check(Mix.Get())
88 Вызывает Mix->BroadcastOnRenderingDone(this)
```

<a id="sym-823896"></a>

## FInvalidationDetails::BroadcastOnQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 91 · function

```
void FInvalidationDetails::BroadcastOnQueued() const
```

AST · строки 91–95

```
93 Вызывает OnQueued.ExecuteIfBound(this)
94 Вызывает Mix->BroadcastOnBatchQueued(this)
```

<a id="sym-823897"></a>

## FInvalidationDetails::IsDiscard

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 97 · function

```
bool FInvalidationDetails::IsDiscard() const
```

AST · строки 97–100

```
99 Возвращает bTweaking
```

<a id="sym-823898"></a>

## FModelInvalidateInfo::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 105 · function

```
CHashPtr FModelInvalidateInfo::Hash() const
```

AST · строки 105–120

```
107 Если (HashValue)
108   Возвращает HashValue
110 Объявляет — HashTypeVec Hashes = { Details.Hash()->Value(), (Trigger ? Trigger->HashValue_Simple() : 0), };
116 Объявляет — HashType FinalHashValue = DataUtil::Hash(Hashes);
117 Записывает в HashValue значение std::make_shared<CHash>(FinalHashValue, true)
119 Возвращает HashValue
```

<a id="sym-823899"></a>

## UModelObject::~UModelObject

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 124 · function

```
UModelObject::~UModelObject()
```

AST · строки 124–126

```
125 Пустое тело функции.
```

<a id="sym-823900"></a>

## UModelObject::HashValue_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 128 · function

```
HashType UModelObject::HashValue_Simple() const
```

AST · строки 128–131

```
130 Возвращает DataUtil::Hash_GenericString_Name(ToString())
```

<a id="sym-823901"></a>

## UModelObject::ToString

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 133 · function

```
FString UModelObject::ToString() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает GetName()
```

<a id="sym-823902"></a>

## UModelObject::LoadObjectFromPath

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.cpp, строка 138 · function

```
UObject * UModelObject::LoadObjectFromPath(const FString & distilledPath)
```

AST · строки 138–145

```
140 Объявляет — static FString ContentRoot = FModuleManager::Get().GetModuleChecked<FTextureGraphEngineModule>("TextureGraphEngine").GetParentPluginName();
141 Объявляет — FString FullPath = "/" + FPaths::Combine(ContentRoot, distilledPath);
142 Объявляет — FSoftObjectPath ObjRef(FullPath);
143 Объявляет — UObject* Obj = Cast<UObject>(ObjRef.TryLoad());
144 Возвращает Obj
```

<a id="sym-823903"></a>

## FInvalidationDetails::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 26 · prototype

```
FInvalidationDetails::DECLARE_DELEGATE_OneParam(FOnDone,const FInvalidationDetails *)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDone,const FInvalidationDetails *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-823904"></a>

## FInvalidationDetails::DECLARE_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 29 · prototype

```
FInvalidationDetails::DECLARE_DELEGATE_OneParam(FOnQueued,const FInvalidationDetails *)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnQueued,const FInvalidationDetails *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-823905"></a>

## FInvalidationDetails::All

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 43 · prototype

```
UE_API FInvalidationDetails & FInvalidationDetails::All()
```

[Разбор связанной реализации](symbols-0824.md#sym-823891)

<a id="sym-823906"></a>

## FInvalidationDetails::None

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 44 · prototype

```
UE_API FInvalidationDetails & FInvalidationDetails::None()
```

[Разбор связанной реализации](symbols-0824.md#sym-823892)

<a id="sym-823907"></a>

## FInvalidationDetails::Merge

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 45 · prototype

```
UE_API FInvalidationDetails & FInvalidationDetails::Merge(const FInvalidationDetails & other)
```

[Разбор связанной реализации](symbols-0824.md#sym-823894)

<a id="sym-823908"></a>

## FInvalidationDetails::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 49 · prototype

```
UE_API CHashPtr FInvalidationDetails::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823893)

<a id="sym-823909"></a>

## FInvalidationDetails::IsDiscard

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 50 · prototype

```
UE_API bool FInvalidationDetails::IsDiscard() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823897)

<a id="sym-823910"></a>

## FInvalidationDetails::BroadcastOnDone

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 52 · prototype

```
UE_API void FInvalidationDetails::BroadcastOnDone() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823895)

<a id="sym-823911"></a>

## FInvalidationDetails::BroadcastOnQueued

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 55 · prototype

```
UE_API void FInvalidationDetails::BroadcastOnQueued() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823896)

<a id="sym-823912"></a>

## FInvalidationDetails::FInvalidationDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 57 · function

```
FInvalidationDetails::FInvalidationDetails()
```

AST · строки 57–57

```
57 Инициализирует — : Mix(nullptr)
57 Пустое тело функции.
```

<a id="sym-823913"></a>

## FInvalidationDetails::FInvalidationDetails

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 58 · prototype

```
UE_API FInvalidationDetails::FInvalidationDetails(const TWeakObjectPtr<UMixInterface> InMixObj)
```

[Разбор связанной реализации](symbols-0824.md#sym-823890)

<a id="sym-823914"></a>

## FInvalidationDetails::MergeList

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 62 · function

```
TArray<ListType * > FInvalidationDetails::MergeList(const TArray<ListType * > & List1,const TArray<ListType * > & List2)
```

AST · строки 62–84

```
64 Объявляет — TArray<ListType*> MergedList;
66 Если (!List1.IsEmpty() && !List2.IsEmpty())
68   Вызывает MergedList.Append(List1)
70   Перебор — for (ListType* Item : List2)
72     Если (Item == nullptr)
76       Вызывает MergedList.Empty()
77       Выходит из ближайшего цикла или switch — break;
79     Вызывает MergedList.AddUnique(Item)
83 Возвращает MergedList
```

<a id="sym-823915"></a>

## FInvalidationDetails::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 87 · prototype

```
FInvalidationDetails::DECLARE_MULTICAST_DELEGATE_OneParam(FOnDoneMulti,const FInvalidationDetails *)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnDoneMulti,const FInvalidationDetails *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-823916"></a>

## FModelInvalidateInfo::Hash

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 103 · prototype

```
UE_API CHashPtr FModelInvalidateInfo::Hash() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823898)

<a id="sym-823917"></a>

## FModelInvalidateInfo::GetMix

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 105 · function

```
UMixInterface * FModelInvalidateInfo::GetMix() const
```

AST · строки 105–113

```
107 Если (Details.Mix.IsValid())
109   Возвращает Details.Mix.Get()
112 Возвращает nullptr
```

<a id="sym-823918"></a>

## UModelObject::~UModelObject

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 126 · prototype

```
UE_API UModelObject::~UModelObject()
```

[Разбор связанной реализации](symbols-0824.md#sym-823899)

<a id="sym-823919"></a>

## UModelObject::HashValue_Simple

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 127 · prototype

```
UE_API HashType UModelObject::HashValue_Simple() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823900)

<a id="sym-823920"></a>

## UModelObject::ToString

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 128 · prototype

```
UE_API FString UModelObject::ToString() const
```

[Разбор связанной реализации](symbols-0824.md#sym-823901)

<a id="sym-823921"></a>

## UModelObject::LoadObjectFromPath

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 133 · prototype

```
UE_API UObject * UModelObject::LoadObjectFromPath(const FString & distilledPath)
```

[Разбор связанной реализации](symbols-0824.md#sym-823902)

Комментарий исходника

```

Static methods
```

<a id="sym-823922"></a>

## UModelObject::CreateNew

Plugins/TextureGraph/Source/TextureGraphEngine/Model/ModelObject.h, строка 136 · function

```
ModelClass * UModelObject::CreateNew(EObjectFlags Flags=RF_NoFlags)
```

AST · строки 136–139

```
138 Возвращает NewObject<ModelClass>(Util::GetModelPackage(), NAME_None, Flags)
```

<a id="sym-823923"></a>

## UStaticImageResource::~UStaticImageResource

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 12 · function

```
UStaticImageResource::~UStaticImageResource()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-823924"></a>

## UStaticImageResource::Load

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 16 · function

```
AsyncTiledBlobRef UStaticImageResource::Load(MixUpdateCyclePtr Cycle)
```

AST · строки 16–65

```
18 Объявляет — const FString& FileName = AssetUUID;
21 Если (FileName.IsEmpty() || FileName == TEXT("None"))
22   Возвращает cti::make_ready_continuable(TiledBlobRef(TextureHelper::GBlack))
25 Вызывает check(bIsFilesystem || FPackageName::IsValidPath(FileName))
28 Возвращает PromiseUtil::OnGameThread().then([=, this](int32) mutable { Tex* TexObj = nullptr; // we load the asset -> UTexture2d -> Tex -> Blob and create a SourceAsset from that TexObj = new Tex(); bool bDidLoad = false; try { if (!bIsFilesystem) { FSoftObjectPath SoftPath(FileName); bDidLoad = TexObj->LoadAsset(SoftPath); } else bDidLoad = TexObj->LoadFile(FileName); } catch (std::exception e) { } if (bDidLoad) { int32 NumXTiles = Cycle->GetMix()->GetNumXTiles(); int32 NumYTiles = Cycle->GetMix()->GetNumYTiles(); return TexObj->ToBlob(NumXTiles, NumYTiles, 0, 0, false); } BlobObj = TextureHelper::GetMagenta(); return (AsyncTiledBlobRef)cti::make_ready_continuable<TiledBlobRef>(TiledBlobRef(BlobObj)); }) .then([=](TiledBlobRef LoadedBlob) mutable { return (AsyncTiledBlobRef)PromiseUtil::OnGameThread().then([=]() { return LoadedBlob; }); })
```

<a id="sym-823925"></a>

## UStaticImageResource::Load::__anon276131140102

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 29 · function

```
UStaticImageResource::Load::__anon276131140102(int32)
```

Лямбда AST · строки 29–60

```
28 Захват лямбды — [=, this]
30 Объявляет — Tex* TexObj = nullptr;
33 Записывает в TexObj значение new Tex()
34 Объявляет — bool bDidLoad = false;
36 Защищённый блок — try
38   Если (!bIsFilesystem)
40     Объявляет — FSoftObjectPath SoftPath(FileName);
41     Записывает в bDidLoad значение TexObj->LoadAsset(SoftPath)
43   Иначе
44     Записывает в bDidLoad значение TexObj->LoadFile(FileName)
46   Обработчик исключения — catch (std::exception e)
50 Если (bDidLoad)
52   Объявляет — int32 NumXTiles = Cycle->GetMix()->GetNumXTiles();
53   Объявляет — int32 NumYTiles = Cycle->GetMix()->GetNumYTiles();
55   Возвращает TexObj->ToBlob(NumXTiles, NumYTiles, 0, 0, false)
58 Записывает в BlobObj значение TextureHelper::GetMagenta()
59 Возвращает (AsyncTiledBlobRef)cti::make_ready_continuable<TiledBlobRef>(TiledBlobRef(BlobObj))
```

<a id="sym-823926"></a>

## UStaticImageResource::Load::__anon276131140202

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 62 · function

```
UStaticImageResource::Load::__anon276131140202(TiledBlobRef LoadedBlob)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [=]
63 Возвращает (AsyncTiledBlobRef)PromiseUtil::OnGameThread().then([=]() { return LoadedBlob; })
```

<a id="sym-823927"></a>

## UStaticImageResource::Load::__anon276131140202::__anon276131140302

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 63 · function

```
UStaticImageResource::Load::__anon276131140202::__anon276131140302()
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — [=]
63 Возвращает LoadedBlob
```

<a id="sym-823928"></a>

## UStaticImageResource::GetBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 68 · function

```
TiledBlobPtr UStaticImageResource::GetBlob(MixUpdateCyclePtr Cycle,BufferDescriptor * DesiredDesc,int32 TargetId)
```

AST · строки 68–92

```
70 Если (BlobObj)
71   Возвращает BlobObj
73 Объявляет — FDateTime LastModified = GetAssetTimeStamp();
75 Объявляет — auto JobObj = std::make_unique<Job_LoadStaticImageResource>(Cycle->GetMix(), this, TargetId);
77 Вызывает JobObj->AddArg(ARG_STRING(AssetUUID, "AssetUUID"))
78 Вызывает JobObj->AddArg(ARG_STRING(LastModified.ToString(), "TimeStamp"))
80 Объявляет — FString Name = "[StaticImageResource]-" + AssetUUID;
81 Объявляет — BufferDescriptor Desc;
83 Если (DesiredDesc)
84   Записывает в Desc значение *DesiredDesc
86 Записывает в Desc.Format значение BufferFormat::LateBound
87 Записывает в BlobObj значение JobObj->InitResult(Name, &Desc)
89 Вызывает Cycle->AddJob(TargetId, std::move(JobObj))
91 Возвращает BlobObj
```

<a id="sym-823929"></a>

## UStaticImageResource::GetAssetTimeStamp

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.cpp, строка 94 · function

```
FDateTime UStaticImageResource::GetAssetTimeStamp()
```

AST · строки 94–114

```
96 Объявляет — FString FullPath = AssetUUID;
98 Если (!IsFileSystem())
100   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(AssetUUID);
101   Объявляет — const FString FileName = FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension());
102   Записывает в FullPath значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*FileName)
105 Объявляет — FDateTime LastModified;
106 Объявляет — IFileManager& FileManager = IFileManager::Get();
108 Если (FileManager.FileExists(*FullPath))
110   Записывает в LastModified значение FileManager.GetTimeStamp(*FullPath)
113 Возвращает LastModified
```

<a id="sym-823930"></a>

## UStaticImageResource::Load

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 34 · prototype

```
UE_API AsyncTiledBlobRef UStaticImageResource::Load(MixUpdateCyclePtr Cycle)
```

[Разбор связанной реализации](symbols-0824.md#sym-823924)

<a id="sym-823931"></a>

## UStaticImageResource::GetAssetTimeStamp

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 36 · prototype

```
UE_API FDateTime UStaticImageResource::GetAssetTimeStamp()
```

[Разбор связанной реализации](symbols-0824.md#sym-823929)

<a id="sym-823932"></a>

## UStaticImageResource::~UStaticImageResource

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 39 · prototype

```
UE_API UStaticImageResource::~UStaticImageResource()
```

[Разбор связанной реализации](symbols-0824.md#sym-823923)

<a id="sym-823933"></a>

## UStaticImageResource::GetBlob

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 41 · prototype

```
UE_API TiledBlobPtr UStaticImageResource::GetBlob(MixUpdateCyclePtr Cycle,BufferDescriptor * DesiredDesc,int32 TargetId)
```

[Разбор связанной реализации](symbols-0824.md#sym-823928)

<a id="sym-823934"></a>

## UStaticImageResource::GetAssetUUID

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 46 · function

```
const FString & UStaticImageResource::GetAssetUUID() const
```

Границы Ctags · строки 46–46

```
46 Возвращает AssetUUID
```

<a id="sym-823935"></a>

## UStaticImageResource::SetAssetUUID

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 47 · function

```
void UStaticImageResource::SetAssetUUID(const FString & UUID)
```

Выполняет присваивание AssetUUID из UUID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в AssetUUID значение UUID
```

<a id="sym-823936"></a>

## UStaticImageResource::SetIsFileSystem

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 48 · function

```
void UStaticImageResource::SetIsFileSystem(bool bInIsFileSystem)
```

Выполняет присваивание bIsFilesystem из bInIsFileSystem. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в bIsFilesystem значение bInIsFileSystem
```

<a id="sym-823937"></a>

## UStaticImageResource::IsFileSystem

Plugins/TextureGraph/Source/TextureGraphEngine/Model/StaticImageResource.h, строка 49 · function

```
bool UStaticImageResource::IsFileSystem() const
```

AST · строки 49–49

```
49 Возвращает bIsFilesystem
```

<a id="sym-823938"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogRenderDocTextureGraph)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823939"></a>

## TextureGraphEditor::RenderDocManager::RenderDocManager

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 32 · function

```
TextureGraphEditor::RenderDocManager::RenderDocManager()
```

AST · строки 32–53

```
34 Ветка препроцессора — #if TEXTUREGRAPH_RENDERDOC_ENABLED
35   Объявляет — static FAutoConsoleCommand CCmdRenderDocCaptureFrame = FAutoConsoleCommand( TEXT("renderdoc.TextureGraph_CaptureNextBatch"), TEXT("Captures the next Job Batch and launches RenderDoc"), FConsoleCommandDelegate::CreateRaw(this, &RenderDocManager::CaptureNextBatch) );
41   Объявляет — static FAutoConsoleCommand CCmdRenderDocCapturePIE = FAutoConsoleCommand( TEXT("renderdoc.TextureGraph_CapturePrevBatch"), TEXT("Captures the previous Job Batch and launches RenderDoc"), FConsoleCommandDelegate::CreateRaw(this, &RenderDocManager::CapturePreviousBatch) );
47   Объявляет — static FAutoConsoleCommand CCmdRenderDocCaptureHistogram = FAutoConsoleCommand( TEXT("renderdoc.TextureGraph_CaptureNextBatchHistogram"), TEXT("Captures the next Job Batch producing histogram and launches RenderDoc"), FConsoleCommandDelegate::CreateRaw(this, &RenderDocManager::CaptureNextBatchHistogram) );
```

<a id="sym-823940"></a>

## TextureGraphEditor::RenderDocManager::~RenderDocManager

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 55 · function

```
TextureGraphEditor::RenderDocManager::~RenderDocManager()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-823941"></a>

## TextureGraphEditor::RenderDocManager::CaptureNextBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 60 · function

```
void TextureGraphEditor::RenderDocManager::CaptureNextBatch()
```

AST · строки 60–65

```
62 Ветка препроцессора — #if TEXTUREGRAPH_RENDERDOC_ENABLED
63   Вызывает TextureGraphEngine::GetScheduler()->SetCaptureRenderDocNextBatch(true)
```

<a id="sym-823942"></a>

## TextureGraphEditor::RenderDocManager::CapturePreviousBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 67 · function

```
void TextureGraphEditor::RenderDocManager::CapturePreviousBatch()
```

AST · строки 67–72

```
69 Ветка препроцессора — #if TEXTUREGRAPH_RENDERDOC_ENABLED
70   Вызывает TextureGraphEngine::GetScheduler()->CaptureRenderDocLastRunBatch()
```

<a id="sym-823943"></a>

## TextureGraphEditor::RenderDocManager::CaptureNextBatchHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 74 · function

```
void TextureGraphEditor::RenderDocManager::CaptureNextBatchHistogram()
```

AST · строки 74–83

```
76 Ветка препроцессора — #if TEXTUREGRAPH_RENDERDOC_ENABLED
77   Объявляет — HistogramServicePtr HistoService = TextureGraphEngine::GetScheduler()->GetHistogramService().lock();
78   Если (HistoService)
80     Вызывает HistoService->CaptureNextBatch()
```

<a id="sym-823944"></a>

## TextureGraphEditor::RenderDocManager::BeginCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 85 · function

```
void TextureGraphEditor::RenderDocManager::BeginCapture()
```

AST · строки 85–94

```
87 Ветка препроцессора — #if TEXTUREGRAPH_RENDERDOC_ENABLED
88   Вызывает ENQUEUE_RENDER_COMMAND(BeginCaptureCommand)([this](FRHICommandListImmediate& RHICommandList) { IRenderDocPlugin& PluginModule = FModuleManager::GetModuleChecked<IRenderDocPlugin>("RenderDocPlugin"); PluginModule.BeginCapture(&RHICommandList, IRenderCaptureProvider::ECaptureFlags_Launch, FString("TextureGraph")); })
```

<a id="sym-823945"></a>

## TextureGraphEditor::RenderDocManager::BeginCapture::__anond0d7a8100102

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 89 · function

```
TextureGraphEditor::RenderDocManager::BeginCapture::__anond0d7a8100102(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 89–92

```
88 Захват лямбды — [this]
90 Объявляет — IRenderDocPlugin& PluginModule = FModuleManager::GetModuleChecked<IRenderDocPlugin>("RenderDocPlugin");
91 Вызывает PluginModule.BeginCapture(&RHICommandList, IRenderCaptureProvider::ECaptureFlags_Launch, FString("TextureGraph"))
```

<a id="sym-823946"></a>

## TextureGraphEditor::RenderDocManager::EndCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 96 · function

```
void TextureGraphEditor::RenderDocManager::EndCapture()
```

AST · строки 96–105

```
98 Ветка препроцессора — #if TEXTUREGRAPH_RENDERDOC_ENABLED
99   Вызывает ENQUEUE_RENDER_COMMAND(EndnCaptureCommand)([this](FRHICommandListImmediate& RHICommandList) { IRenderDocPlugin& PluginModule = FModuleManager::GetModuleChecked<IRenderDocPlugin>("RenderDocPlugin"); PluginModule.EndCapture(&RHICommandList); })
```

<a id="sym-823947"></a>

## TextureGraphEditor::RenderDocManager::EndCapture::__anond0d7a8100202

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.cpp, строка 100 · function

```
TextureGraphEditor::RenderDocManager::EndCapture::__anond0d7a8100202(FRHICommandListImmediate& RHICommandList)
```

Лямбда AST · строки 100–103

```
99 Захват лямбды — [this]
101 Объявляет — IRenderDocPlugin& PluginModule = FModuleManager::GetModuleChecked<IRenderDocPlugin>("RenderDocPlugin");
102 Вызывает PluginModule.EndCapture(&RHICommandList)
```

<a id="sym-823948"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRenderDocTextureGraph,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823949"></a>

## TextureGraphEditor::RenderDocManager::RenderDocManager

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 17 · prototype

```
UE_API TextureGraphEditor::RenderDocManager::RenderDocManager()
```

[Разбор связанной реализации](symbols-0824.md#sym-823939)

<a id="sym-823950"></a>

## TextureGraphEditor::RenderDocManager::~RenderDocManager

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 18 · prototype

```
UE_API TextureGraphEditor::RenderDocManager::~RenderDocManager()
```

[Разбор связанной реализации](symbols-0824.md#sym-823940)

<a id="sym-823951"></a>

## TextureGraphEditor::RenderDocManager::Initialize

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 19 · prototype

```
UE_API void TextureGraphEditor::RenderDocManager::Initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-823952"></a>

## TextureGraphEditor::RenderDocManager::CaptureNextBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 21 · prototype

```
UE_API void TextureGraphEditor::RenderDocManager::CaptureNextBatch()
```

[Разбор связанной реализации](symbols-0824.md#sym-823941)

<a id="sym-823953"></a>

## TextureGraphEditor::RenderDocManager::CapturePreviousBatch

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 22 · prototype

```
UE_API void TextureGraphEditor::RenderDocManager::CapturePreviousBatch()
```

[Разбор связанной реализации](symbols-0824.md#sym-823942)

<a id="sym-823954"></a>

## TextureGraphEditor::RenderDocManager::BeginCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 23 · prototype

```
UE_API void TextureGraphEditor::RenderDocManager::BeginCapture()
```

[Разбор связанной реализации](symbols-0824.md#sym-823944)

<a id="sym-823955"></a>

## TextureGraphEditor::RenderDocManager::EndCapture

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 24 · prototype

```
UE_API void TextureGraphEditor::RenderDocManager::EndCapture()
```

[Разбор связанной реализации](symbols-0824.md#sym-823946)

<a id="sym-823956"></a>

## TextureGraphEditor::RenderDocManager::CaptureNextBatchHistogram

Plugins/TextureGraph/Source/TextureGraphEngine/Profiling/RenderDoc/RenderDocManager.h, строка 25 · prototype

```
UE_API void TextureGraphEditor::RenderDocManager::CaptureNextBatchHistogram()
```

[Разбор связанной реализации](symbols-0824.md#sym-823943)

<a id="sym-823957"></a>

## DEFINE_LOG_CATEGORY

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogTextureGraphEngine)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-823958"></a>

## FTextureGraphEngineModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 35 · function

```
void FTextureGraphEngineModule::StartupModule()
```

AST · строки 35–40

```
37 Вызывает FDefaultGameModuleImpl::StartupModule()
39 Вызывает MapShaders()
```

<a id="sym-823959"></a>

## FTextureGraphEngineModule::MapShaders

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 42 · function

```
bool FTextureGraphEngineModule::MapShaders()
```

AST · строки 42–95

```
45 Объявляет — FString fullModuleDir = FPaths::Combine(FPaths::EngineDir(), MODULE_DIR);
46 Объявляет — bool added = false;
48 Объявляет — FString rightSanitized;
49 Объявляет — FString shaderDirectory;
50 Объявляет — FString realPluginName;
52 Вызывает fullModuleDir.Split(TEXT("Plugins/"), nullptr, &rightSanitized)
53 Записывает в realPluginName значение rightSanitized.Replace(TEXT("/Source/TextureGraphEngine"), TEXT(""))
54 Записывает в _pluginName значение realPluginName.Replace(TEXT("Experimental/"), TEXT(""))
57 Объявляет — const FString virtualShaderDir = "/Plugin/" + _pluginName;
58 Если (!AllShaderSourceDirectoryMappings().Contains(virtualShaderDir))
60   Записывает в shaderDirectory значение FPaths::Combine(FPaths::ProjectPluginsDir(), realPluginName, TEXT("Shaders"))
62   Если (!FPaths::DirectoryExists(shaderDirectory))
63     Записывает в shaderDirectory значение FPaths::Combine(FPaths::EnginePluginsDir(), realPluginName, TEXT("Shaders"))
65   Если (FPaths::DirectoryExists(shaderDirectory))
67     Вызывает AddShaderSourceDirectoryMapping(virtualShaderDir, shaderDirectory)
68     Записывает в added значение true
71 Иначе
73   Записывает в added значение true
77 Если (!added)
79   Объявляет — IPluginManager& pluginManager = IPluginManager::Get();
80   Объявляет — TArray<TSharedRef<IPlugin>> plugins = pluginManager.GetDiscoveredPlugins();
82   Перебор — for(auto plugin: plugins)
83     Если (plugin->GetName().Contains(_pluginName))
84       Записывает в shaderDirectory значение FPaths::Combine(plugin->GetBaseDir(), TEXT("Shaders"))
85       Записывает в _pluginName значение plugin->GetName()
86       Объявляет — FString versionedShaderPath = "/Plugin/" + _pluginName;
87       Вызывает AddShaderSourceDirectoryMapping(virtualShaderDir, shaderDirectory)
88       Записывает в added значение true
89       Выходит из ближайшего цикла или switch — break;
94 Возвращает added
```

<a id="sym-823960"></a>

## FTextureGraphEngineModule::GetParentPluginName

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 97 · function

```
FString FTextureGraphEngineModule::GetParentPluginName()
```

AST · строки 97–100

```
99 Возвращает _pluginName
```

<a id="sym-823961"></a>

## IMPLEMENT_MODULE

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 102 · prototype

```
IMPLEMENT_MODULE(FTextureGraphEngineModule,TextureGraphEngine)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-823962"></a>

## TextureGraphEngine::bGIsEngineDestroying

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 107 · prototype

```
std::atomic<bool> TextureGraphEngine::bGIsEngineDestroying(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-823963"></a>

## TextureGraphEngine::TextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 112 · function

```
TextureGraphEngine::TextureGraphEngine(bool bInIsTestMode)
```

AST · строки 112–129

```
112 Инициализирует — : SchedulerObj(nullptr), DeviceManagerObj(nullptr), BlobberObj(nullptr), RenderDocMgrObj(nullptr), bIsTestMode(bInIsTestMode)
119 Вызывает UE_LOGF(LogTextureGraphEngine, Log, "Initialising the TextureGraphEngine!")
121 Если (bIsTestMode)
123   Записывает в LockWaitMutex значение new std::mutex()
124   Записывает в LockWaitCVar значение new std::condition_variable()
127   Записывает в bRunEngine значение true
```

<a id="sym-823964"></a>

## TextureGraphEngine::InitEngineInternal

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 131 · function

```
void TextureGraphEngine::InitEngineInternal()
```

AST · строки 131–166

```
133 Вызывает check(IsInGameThread())
134 Вызывает check(!bIsEngineInitDone)
135 Вызывает check(!bGIsEngineDestroying)
138 Ветка препроцессора — #if WITH_EDITOR
140   Если (TextureGraphEngine::BlockCommandlets())
141     Завершает вызов без значения
143   Записывает в DeviceManagerObj значение std::make_unique<DeviceManager>()
144   Записывает в BlobberObj значение std::make_unique<::Blobber>()
150   Записывает в RenderDocMgrObj значение std::make_unique<TextureGraphEditor::RenderDocManager>()
152   Записывает в MixMgrObj значение std::make_unique<::MixManager>()
154   Записывает в SchedulerObj значение std::make_unique<::Scheduler>()
156   Если (bIsTestMode)
157     Вызывает FirstRunInit()
159   Вызывает ErrorReporters.Add(nullptr, std::make_shared<FTextureGraphErrorReporter>())
161   Записывает в bIsEngineInitDone значение true
164   Вызывает GObserverSource->Created()
```

<a id="sym-823965"></a>

## TextureGraphEngine::~TextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 168 · function

```
TextureGraphEngine::~TextureGraphEngine()
```

AST · строки 168–215

```
170 Вызывает check(IsInGameThread())
173 Ветка препроцессора — #if WITH_EDITOR
176   Записывает в bGIsEngineDestroying значение true
179   Если (bIsTestMode && bIsLocked)
181     Объявляет — std::unique_lock<std::mutex> lock(*LockWaitMutex);
182     Вызывает LockWaitCVar->wait(lock)
185   Вызывает check(!bIsTestMode || !bIsLocked)
187   Операция — delete LockWaitMutex
188   Записывает в LockWaitMutex значение nullptr
190   Операция — delete LockWaitCVar
191   Записывает в LockWaitCVar значение nullptr
194   Вызывает TextureHelper::FreeStockTextures()
197   Записывает в RenderDocMgrObj значение nullptr
199   Записывает в MaterialMgrObj значение nullptr
200   Записывает в MixMgrObj значение nullptr
201   Записывает в SchedulerObj значение nullptr
203   Записывает в BlobberObj значение nullptr
207   Записывает в DeviceManagerObj значение nullptr
209   Вызывает UE_LOGF(LogTextureGraphEngine, Log, "Destroying the TextureGraphEngine!")
212   Если (GObserverSource)
213     Вызывает GObserverSource->Destroyed()
```

<a id="sym-823966"></a>

## TextureGraphEngine::InitTests

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 217 · function

```
void TextureGraphEngine::InitTests()
```

AST · строки 217–239

```
219 Вызывает check(IsInGameThread())
222 Ветка препроцессора — #if WITH_EDITOR
223   Если (!GEditor)
224     Завершает вызов без значения
226   Если (!GInstance)
227     Вызывает Create()
230   Если (GInstance)
232     Записывает в GInstance->bIsTestMode значение true
233     Записывает в GInstance->LockWaitMutex значение new std::mutex()
234     Записывает в GInstance->LockWaitCVar значение new std::condition_variable()
236     Вызывает GetMixManager()->Suspend()
```

<a id="sym-823967"></a>

## TextureGraphEngine::DoneTests

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 241 · function

```
void TextureGraphEngine::DoneTests()
```

AST · строки 241–267

```
243 Вызывает check(IsInGameThread())
246 Ветка препроцессора — #if WITH_EDITOR
247   Если (!GEditor || !GInstance || !GInstance->bIsEngineInitDone)
248     Завершает вызов без значения
250   Записывает в bGIsEngineDestroying значение true
252   Вызывает GInstance->SchedulerObj->ClearCache()
253   Вызывает GInstance->BlobberObj->ClearCache()
255   Операция — delete GInstance->LockWaitMutex
256   Записывает в GInstance->LockWaitMutex значение nullptr
258   Операция — delete GInstance->LockWaitCVar
259   Записывает в GInstance->LockWaitCVar значение nullptr
261   Записывает в GInstance->bIsTestMode значение false
263   Записывает в bGIsEngineDestroying значение false
265   Вызывает GInstance->GetMixManager()->Resume()
```

<a id="sym-823968"></a>

## TextureGraphEngine::Lock

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 269 · function

```
void TextureGraphEngine::Lock()
```

AST · строки 269–274

```
272 Вызывает check(GInstance->bIsTestMode)
273 Записывает в GInstance->bIsLocked значение true
```

<a id="sym-823969"></a>

## TextureGraphEngine::Unlock

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 276 · function

```
void TextureGraphEngine::Unlock()
```

AST · строки 276–282

```
279 Вызывает check(GInstance->bIsTestMode)
280 Записывает в GInstance->bIsLocked значение false
281 Вызывает GInstance->LockWaitCVar->notify_one()
```

<a id="sym-823970"></a>

## TextureGraphEngine::SetRunEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 284 · function

```
void TextureGraphEngine::SetRunEngine()
```

AST · строки 284–293

```
286 Если (bGIsEngineDestroying)
287   Завершает вызов без значения
289 Если (GInstance && !GInstance->bRunEngine)
291   Вызывает GInstance->FirstRunInit()
```

<a id="sym-823971"></a>

## TextureGraphEngine::BlockCommandlets

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 295 · function

```
bool TextureGraphEngine::BlockCommandlets()
```

AST с фрагментами · строки 295–302

```
297 Возвращает (IsRunningCookCommandlet() || IsRunningDLCCookCommandlet() || !CVarAllowTextureGraphInCommandlets.GetValueOnAnyThread()) #if WITH_EDITOR && !(GEditor && FSlateApplication::IsInitialized() && FApp::CanEverRender()) #endif
```

<a id="sym-823972"></a>

## TextureGraphEngine::FirstRunInit

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 304 · function

```
void TextureGraphEngine::FirstRunInit()
```

AST · строки 304–324

```
306 Вызывает check(IsInGameThread())
307 Вызывает UE_LOGF(LogTextureGraphEngine, Log, "Setting TextureGraphEngine to run mode = true!")
309 Записывает в bRunEngine значение true
311 Записывает в MaterialMgrObj значение TStrongObjectPtr<UMaterialManager>(UMaterialManager::CreateNew<UMaterialManager>())
313 Ветка препроцессора — #if WITH_EDITOR
315   Если (TextureGraphEngine::BlockCommandlets())
317     Завершает вызов без значения
322   Вызывает TextureHelper::InitStockTextures()
```

<a id="sym-823973"></a>

## TextureGraphEngine::Create

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 327 · function

```
void TextureGraphEngine::Create(bool bIsTestMode)
```

AST · строки 327–337

```
329 Вызывает check(IsInGameThread())
332 Вызывает check(!GInstance)
334 Записывает в GInstance значение new TextureGraphEngine(bIsTestMode)
335 Записывает в bGIsEngineDestroying значение false
336 Вызывает GInstance->InitEngineInternal()
```

<a id="sym-823974"></a>

## TextureGraphEngine::Destroy

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 339 · function

```
void TextureGraphEngine::Destroy()
```

AST · строки 339–350

```
341 Вызывает check(IsInGameThread())
343 Если (GInstance && GInstance->bIsEngineInitDone && GetMixManager())
345   Вызывает GetMixManager()->Exit()
348 Операция — delete GInstance
349 Записывает в GInstance значение nullptr
```

<a id="sym-823975"></a>

## TextureGraphEngine::Update

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 352 · function

```
void TextureGraphEngine::Update(float dt)
```

AST · строки 352–388

```
354 Вызывает check(IsInGameThread())
357 Ветка препроцессора — #if WITH_EDITOR
359   Если (TextureGraphEngine::BlockCommandlets())
360     Завершает вызов без значения
363   Если (bGIsEngineDestroying)
364     Завершает вызов без значения
366   Вызывает verify(GInstance)
369   Если (!GInstance->bIsEngineInitDone)
372     Вызывает GInstance->InitEngineInternal()
373     Завершает вызов без значения
377   Если (!GInstance->bRunEngine)
378     Завершает вызов без значения
380   Вызывает SCOPE_CYCLE_COUNTER(STAT_TextureGraphEngine_Update)
381   Операция — GInstance->FrameId++
383   Вызывает GInstance->DeviceManagerObj->Update(dt)
384   Вызывает GInstance->BlobberObj->Update(dt)
385   Вызывает GInstance->MixMgrObj->Update(dt)
386   Вызывает GInstance->SchedulerObj->Update(dt)
```

<a id="sym-823976"></a>

## TextureGraphEngine::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 390 · function

```
void TextureGraphEngine::RegisterObserverSource(const EngineObserverSourcePtr & observerSource)
```

AST · строки 390–407

```
392 Если (GObserverSource)
393   Вызывает GObserverSource->Destroyed()
395 Если (observerSource)
397   Записывает в GObserverSource значение observerSource
398   Если (GInstance)
400     Вызывает GObserverSource->Created()
403 Иначе
405   Записывает в GObserverSource значение std::make_shared<EngineObserverSource>()
```

<a id="sym-823977"></a>

## TextureGraphEngine::RegisterErrorReporter

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.cpp, строка 409 · function

```
void TextureGraphEngine::RegisterErrorReporter(const UMixInterface * MixKey,const ErrorReporterPtr & InErrorReporterPtr)
```

AST · строки 409–422

```
411 Если (GInstance)
413   Если (GInstance->ErrorReporters.Contains(MixKey))
415     Записывает в GInstance->ErrorReporters[MixKey] значение InErrorReporterPtr
417   Иначе
419     Вызывает GInstance->ErrorReporters.Add(MixKey, InErrorReporterPtr)
```

<a id="sym-823978"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTextureGraphEngine,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-823979"></a>

## FTextureGraphEngineModule::MapShaders

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 51 · prototype

```
bool FTextureGraphEngineModule::MapShaders()
```

[Разбор связанной реализации](symbols-0824.md#sym-823959)

<a id="sym-823980"></a>

## FTextureGraphEngineModule::StartupModule

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 53 · prototype

```
void FTextureGraphEngineModule::StartupModule()
```

[Разбор связанной реализации](symbols-0824.md#sym-823958)

<a id="sym-823981"></a>

## FTextureGraphEngineModule::GetParentPluginName

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 54 · prototype

```
FString FTextureGraphEngineModule::GetParentPluginName()
```

[Разбор связанной реализации](symbols-0824.md#sym-823960)

<a id="sym-823982"></a>

## EngineObserverSource::Created

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 64 · function

```
void EngineObserverSource::Created()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-823983"></a>

## EngineObserverSource::Destroyed

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 65 · function

```
void EngineObserverSource::Destroyed()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-823984"></a>

## EngineObserverSource::EngineObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 68 · prototype

```
EngineObserverSource::EngineObserverSource()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823985"></a>

## EngineObserverSource::~EngineObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 69 · prototype

```
EngineObserverSource::~EngineObserverSource()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-823986"></a>

## TextureGraphEngine::TextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 88 · prototype

```
UE_API TextureGraphEngine::TextureGraphEngine(bool bInIsTestMode)
```

[Разбор связанной реализации](symbols-0824.md#sym-823963)

<a id="sym-823987"></a>

## TextureGraphEngine::InitEngineInternal

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 90 · prototype

```
UE_API void TextureGraphEngine::InitEngineInternal()
```

[Разбор связанной реализации](symbols-0824.md#sym-823964)

<a id="sym-823988"></a>

## TextureGraphEngine::~TextureGraphEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 92 · prototype

```
UE_API TextureGraphEngine::~TextureGraphEngine()
```

[Разбор связанной реализации](symbols-0824.md#sym-823965)

<a id="sym-823989"></a>

## TextureGraphEngine::FirstRunInit

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 120 · prototype

```
UE_API void TextureGraphEngine::FirstRunInit()
```

[Разбор связанной реализации](symbols-0824.md#sym-823972)

<a id="sym-823990"></a>

## TextureGraphEngine::Create

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 128 · prototype

```
UE_API void TextureGraphEngine::Create(bool bIsTestMode=false)
```

[Разбор связанной реализации](symbols-0824.md#sym-823973)

Комментарий исходника

```

Static functions

Init can be called again and again to reset the engine
and recreate the data structures
```

<a id="sym-823991"></a>

## TextureGraphEngine::Destroy

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 131 · prototype

```
UE_API void TextureGraphEngine::Destroy()
```

[Разбор связанной реализации](symbols-0824.md#sym-823974)

Комментарий исходника

```
Destroy the current instance
```

<a id="sym-823992"></a>

## TextureGraphEngine::InitTests

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 133 · prototype

```
UE_API void TextureGraphEngine::InitTests()
```

[Разбор связанной реализации](symbols-0824.md#sym-823966)

<a id="sym-823993"></a>

## TextureGraphEngine::DoneTests

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 134 · prototype

```
UE_API void TextureGraphEngine::DoneTests()
```

[Разбор связанной реализации](symbols-0824.md#sym-823967)

<a id="sym-823994"></a>

## TextureGraphEngine::Update

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 137 · prototype

```
UE_API void TextureGraphEngine::Update(float dt)
```

[Разбор связанной реализации](symbols-0824.md#sym-823975)

Комментарий исходника

```
Update the components in the engine
```

<a id="sym-823995"></a>

## TextureGraphEngine::RegisterObserverSource

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 140 · prototype

```
UE_API void TextureGraphEngine::RegisterObserverSource(const EngineObserverSourcePtr & observerSource)
```

[Разбор связанной реализации](symbols-0824.md#sym-823976)

Комментарий исходника

```
Register the observer source (only one active)
```

<a id="sym-823996"></a>

## TextureGraphEngine::RegisterErrorReporter

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 143 · prototype

```
UE_API void TextureGraphEngine::RegisterErrorReporter(const UMixInterface * MixKey,const ErrorReporterPtr & ErrorReporter)
```

[Разбор связанной реализации](symbols-0824.md#sym-823977)

Комментарий исходника

```
Register the Error Reporter
```

<a id="sym-823997"></a>

## TextureGraphEngine::Lock

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 145 · prototype

```
UE_API void TextureGraphEngine::Lock()
```

[Разбор связанной реализации](symbols-0824.md#sym-823968)

<a id="sym-823998"></a>

## TextureGraphEngine::Unlock

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 146 · prototype

```
UE_API void TextureGraphEngine::Unlock()
```

[Разбор связанной реализации](symbols-0824.md#sym-823969)

<a id="sym-823999"></a>

## TextureGraphEngine::SetRunEngine

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 147 · prototype

```
UE_API void TextureGraphEngine::SetRunEngine()
```

[Разбор связанной реализации](symbols-0824.md#sym-823970)

<a id="sym-824000"></a>

## TextureGraphEngine::GetInstance

Plugins/TextureGraph/Source/TextureGraphEngine/TextureGraphEngine.h, строка 153 · function

```
TextureGraphEngine * TextureGraphEngine::GetInstance()
```

Границы Ctags · строки 153–153

```
153 Возвращает GInstance
```

