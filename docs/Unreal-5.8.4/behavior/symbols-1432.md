# Записи 1431001–1432000

[По модулям](README.md) · [Предыдущий том](symbols-1431.md) · [Следующий том](symbols-1433.md)

<a id="sym-1431001"></a>

## FGameplayDebuggerCanvasContext::PrintAt

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 61 · prototype

```
void FGameplayDebuggerCanvasContext::PrintAt(float PosX,float PosY,const FColor & Color,const FString & String)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430682)

<a id="sym-1431002"></a>

## FGameplayDebuggerCanvasContext::PrintAt

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 62 · prototype

```
void FGameplayDebuggerCanvasContext::PrintAt(float PosX,float PosY,const FColor & Color,const float Alpha,const FString & String)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430683)

<a id="sym-1431003"></a>

## FGameplayDebuggerCanvasContext::Printf

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 66 · function

```
void FGameplayDebuggerCanvasContext::Printf(const FmtType & Fmt,Types...Args)
```

AST · строки 66–72

```
68 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
69 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FGameplayDebuggerCanvasContext::Printf");
71 Вызывает PrintfImpl(FColor::White, 1.0f, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1431004"></a>

## FGameplayDebuggerCanvasContext::Printf

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 75 · function

```
void FGameplayDebuggerCanvasContext::Printf(const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 75–81

```
77 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
78 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FGameplayDebuggerCanvasContext::Printf");
80 Вызывает PrintfImpl(Color, 1.0f, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1431005"></a>

## FGameplayDebuggerCanvasContext::Printf

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 84 · function

```
void FGameplayDebuggerCanvasContext::Printf(const FColor & Color,const float Alpha,const FmtType & Fmt,Types...Args)
```

AST · строки 84–90

```
86 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
87 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FGameplayDebuggerCanvasContext::Printf");
89 Вызывает PrintfImpl(Color, Alpha, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1431006"></a>

## FGameplayDebuggerCanvasContext::PrintfAt

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 93 · function

```
void FGameplayDebuggerCanvasContext::PrintfAt(float PosX,float PosY,const FmtType & Fmt,Types...Args)
```

AST · строки 93–99

```
95 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
96 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FGameplayDebuggerCanvasContext::PrintfAt");
98 Вызывает PrintfAtImpl(PosX, PosY, FColor::White, 1.0f, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1431007"></a>

## FGameplayDebuggerCanvasContext::PrintfAt

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 102 · function

```
void FGameplayDebuggerCanvasContext::PrintfAt(float PosX,float PosY,const FColor & Color,const FmtType & Fmt,Types...Args)
```

AST · строки 102–108

```
104 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
105 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FGameplayDebuggerCanvasContext::PrintfAt");
107 Вызывает PrintfAtImpl(PosX, PosY, Color, 1.0f, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1431008"></a>

## FGameplayDebuggerCanvasContext::PrintfAt

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 111 · function

```
void FGameplayDebuggerCanvasContext::PrintfAt(float PosX,float PosY,const FColor & Color,const float Alpha,const FmtType & Fmt,Types...Args)
```

AST · строки 111–117

```
113 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
114 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FGameplayDebuggerCanvasContext::PrintfAt");
116 Вызывает PrintfAtImpl(PosX, PosY, Color, Alpha, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1431009"></a>

## FGameplayDebuggerCanvasContext::PrintfImpl

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 120 · prototype

```
void VARARGS FGameplayDebuggerCanvasContext::PrintfImpl(const FColor & Color,const float Alpha,const TCHAR * Args,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 71](symbols-1432.md#sym-1431003) · [строка 80](symbols-1432.md#sym-1431004) · [строка 89](symbols-1432.md#sym-1431005)

<a id="sym-1431010"></a>

## FGameplayDebuggerCanvasContext::PrintfAtImpl

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 121 · prototype

```
void VARARGS FGameplayDebuggerCanvasContext::PrintfAtImpl(float PosX,float PosY,const FColor & Color,const float Alpha,const TCHAR * Args,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1432.md#sym-1431006) · [строка 107](symbols-1432.md#sym-1431007) · [строка 116](symbols-1432.md#sym-1431008)

<a id="sym-1431011"></a>

## FGameplayDebuggerCanvasContext::MoveToNewLine

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 125 · prototype

```
void FGameplayDebuggerCanvasContext::MoveToNewLine()
```

[Разбор связанной реализации](symbols-1431.md#sym-1430686)

Комментарий исходника

```
moves cursor to new line
```

<a id="sym-1431012"></a>

## FGameplayDebuggerCanvasContext::MeasureString

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 128 · prototype

```
void FGameplayDebuggerCanvasContext::MeasureString(const FString & String,float & OutSizeX,float & OutSizeY) const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430687)

Комментарий исходника

```
calculate size of string
```

<a id="sym-1431013"></a>

## FGameplayDebuggerCanvasContext::GetLineHeight

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 131 · prototype

```
float FGameplayDebuggerCanvasContext::GetLineHeight() const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430688)

Комментарий исходника

```
get height of single line text
```

<a id="sym-1431014"></a>

## FGameplayDebuggerCanvasContext::ProjectLocation

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 134 · prototype

```
FVector2D FGameplayDebuggerCanvasContext::ProjectLocation(const FVector & Location) const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430689)

Комментарий исходника

```
project world location on canvas
```

<a id="sym-1431015"></a>

## FGameplayDebuggerCanvasContext::IsLocationVisible

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 137 · prototype

```
bool FGameplayDebuggerCanvasContext::IsLocationVisible(const FVector & Location) const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430690)

Комментарий исходника

```
check if world location is visible in current view
```

<a id="sym-1431016"></a>

## FGameplayDebuggerCanvasContext::DrawItem

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 140 · prototype

```
void FGameplayDebuggerCanvasContext::DrawItem(FCanvasItem & Item,float PosX,float PosY)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430691)

Комментарий исходника

```
draw item on canvas
```

<a id="sym-1431017"></a>

## FGameplayDebuggerCanvasContext::DrawIcon

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 143 · prototype

```
void FGameplayDebuggerCanvasContext::DrawIcon(const FColor & Color,const FCanvasIcon & Icon,float PosX,float PosY,float Scale=1.f)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430692)

Комментарий исходника

```
draw icon on canvas
```

<a id="sym-1431018"></a>

## FGameplayDebuggerCanvasContext::GetWorld

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 147 · prototype

```
UWorld * FGameplayDebuggerCanvasContext::GetWorld() const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430693)

Комментарий исходника

```
fetches the World associated with this context. Will use the World member variable, if set, and
PlayerController's world otherwise. Note that it can still be null and needs to be tested.
```

<a id="sym-1431019"></a>

## FGameplayDebuggerShape::FGameplayDebuggerShape

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 200 · function

```
FGameplayDebuggerShape::FGameplayDebuggerShape()
```

AST · строки 200–200

```
200 Инициализирует — : Color(EForceInit::ForceInit), Type(EGameplayDebuggerShape::Invalid)
200 Пустое тело функции.
```

<a id="sym-1431020"></a>

## FGameplayDebuggerShape::operator ==

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 202 · function

```
bool FGameplayDebuggerShape::operator ==(const FGameplayDebuggerShape & Other) const
```

AST · строки 202–205

```
204 Возвращает (Type == Other.Type) && (Color == Other.Color) && (Description == Other.Description) && (ShapeData == Other.ShapeData)
```

<a id="sym-1431021"></a>

## FGameplayDebuggerShape::MakePoint

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 207 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakePoint(const FVector & Location,const float Radius,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430646)

<a id="sym-1431022"></a>

## FGameplayDebuggerShape::MakeSegment

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 208 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeSegment(const FVector & StartLocation,const FVector & EndLocation,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430647)

<a id="sym-1431023"></a>

## FGameplayDebuggerShape::MakeSegment

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 209 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeSegment(const FVector & StartLocation,const FVector & EndLocation,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430648)

<a id="sym-1431024"></a>

## FGameplayDebuggerShape::MakeArrow

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 210 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeArrow(const FVector & StartLocation,const FVector & EndLocation,const float HeadSize,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430649)

<a id="sym-1431025"></a>

## FGameplayDebuggerShape::MakeBox

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 211 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeBox(const FVector & Center,const FVector & Extent,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430650)

<a id="sym-1431026"></a>

## FGameplayDebuggerShape::MakeBox

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 212 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeBox(const FVector & Center,const FVector & Extent,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430651)

<a id="sym-1431027"></a>

## FGameplayDebuggerShape::MakeBox

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 213 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeBox(const FVector & Center,const FRotator & Rotation,const FVector & Extent,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430652)

<a id="sym-1431028"></a>

## FGameplayDebuggerShape::MakeBox

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 214 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeBox(const FVector & Center,const FRotator & Rotation,const FVector & Extent,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430653)

<a id="sym-1431029"></a>

## FGameplayDebuggerShape::MakeCone

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 215 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCone(const FVector & Location,const FVector & Direction,const float Length,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430654)

<a id="sym-1431030"></a>

## FGameplayDebuggerShape::MakeCylinder

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 216 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCylinder(const FVector & Center,const float Radius,const float HalfHeight,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430655)

<a id="sym-1431031"></a>

## FGameplayDebuggerShape::MakeCircle

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 217 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCircle(const FVector & Center,const FVector & Up,const float Radius,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430656)

<a id="sym-1431032"></a>

## FGameplayDebuggerShape::MakeCircle

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 218 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCircle(const FVector & Center,const FVector & Up,const float Radius,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430657)

<a id="sym-1431033"></a>

## FGameplayDebuggerShape::MakeCircle

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 219 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCircle(const FVector & Center,const FVector & WidthAxis,const FVector & HeightAxis,const float Radius,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430658)

<a id="sym-1431034"></a>

## FGameplayDebuggerShape::MakeCircle

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 220 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCircle(const FVector & Center,const FVector & WidthAxis,const FVector & HeightAxis,const float Radius,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430659)

<a id="sym-1431035"></a>

## FGameplayDebuggerShape::MakeRectangle

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 221 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeRectangle(const FVector & Center,const FVector & WidthAxis,const FVector & HeightAxis,const float Width,const float Height,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430660)

<a id="sym-1431036"></a>

## FGameplayDebuggerShape::MakeRectangle

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 222 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeRectangle(const FVector & Center,const FVector & WidthAxis,const FVector & HeightAxis,const float Width,const float Height,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430661)

<a id="sym-1431037"></a>

## FGameplayDebuggerShape::MakeCapsule

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 223 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCapsule(const FVector & Center,const float Radius,const float HalfHeight,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430662)

<a id="sym-1431038"></a>

## FGameplayDebuggerShape::MakeCapsule

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 224 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeCapsule(const FVector & Center,const FRotator & Rotation,const float Radius,const float HalfHeight,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430663)

<a id="sym-1431039"></a>

## FGameplayDebuggerShape::MakePolygon

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 225 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakePolygon(TConstArrayView<FVector> Verts,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430664)

<a id="sym-1431040"></a>

## FGameplayDebuggerShape::MakePolyline

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 226 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakePolyline(const TConstArrayView<FVector> Verts,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430666)

<a id="sym-1431041"></a>

## FGameplayDebuggerShape::MakePolyline

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 227 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakePolyline(const TConstArrayView<FVector> Verts,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430665)

<a id="sym-1431042"></a>

## FGameplayDebuggerShape::MakeSegmentList

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 228 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeSegmentList(const TConstArrayView<FVector> Verts,const float Thickness,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430667)

<a id="sym-1431043"></a>

## FGameplayDebuggerShape::MakeSegmentList

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 229 · prototype

```
FGameplayDebuggerShape FGameplayDebuggerShape::MakeSegmentList(const TConstArrayView<FVector> Verts,const FColor & Color,const FString & Description=FString ())
```

[Разбор связанной реализации](symbols-1431.md#sym-1430668)

<a id="sym-1431044"></a>

## FGameplayDebuggerShape::Draw

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 231 · prototype

```
void FGameplayDebuggerShape::Draw(UWorld * World,FGameplayDebuggerCanvasContext & Context)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430669)

<a id="sym-1431045"></a>

## operator <<

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 234 · prototype

```
FArchive & operator <<(FArchive & Ar,FGameplayDebuggerShape & Shape)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430670)

<a id="sym-1431046"></a>

## FGameplayDebuggerDataPackHeader::FGameplayDebuggerDataPackHeader

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 268 · function

```
FGameplayDebuggerDataPackHeader::FGameplayDebuggerDataPackHeader()
```

AST · строки 268–268

```
268 Инициализирует — : DataVersion(0), SyncCounter(0), DataSize(0), DataOffset(0), bIsCompressed(false)
268 Пустое тело функции.
```

<a id="sym-1431047"></a>

## FGameplayDebuggerDataPackHeader::Equals

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 270 · function

```
bool FGameplayDebuggerDataPackHeader::Equals(const FGameplayDebuggerDataPackHeader & Other) const
```

AST · строки 270–273

```
272 Возвращает (DataVersion == Other.DataVersion) && (DataSize == Other.DataSize) && (DataOffset == Other.DataOffset)
```

<a id="sym-1431048"></a>

## FGameplayDebuggerDataPackHeader::operator ==

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 275 · function

```
bool FGameplayDebuggerDataPackHeader::operator ==(const FGameplayDebuggerDataPackHeader & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает Equals(Other)
```

<a id="sym-1431049"></a>

## FGameplayDebuggerDataPackHeader::operator !=

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 280 · function

```
bool FGameplayDebuggerDataPackHeader::operator !=(const FGameplayDebuggerDataPackHeader & Other) const
```

AST · строки 280–283

```
282 Возвращает !Equals(Other)
```

<a id="sym-1431050"></a>

## FGameplayDebuggerDataPack::DECLARE_DELEGATE

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 290 · prototype

```
FGameplayDebuggerDataPack::DECLARE_DELEGATE(FOnReset)
```

Явное объявление · строки 290–290

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnReset). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1431051"></a>

## FGameplayDebuggerDataPack::DECLARE_DELEGATE_OneParam

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 291 · prototype

```
FGameplayDebuggerDataPack::DECLARE_DELEGATE_OneParam(FOnSerialize,FArchive &)
```

Явное объявление · строки 291–291

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSerialize,FArchive &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1431052"></a>

## FGameplayDebuggerDataPack::FGameplayDebuggerDataPack

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 293 · function

```
FGameplayDebuggerDataPack::FGameplayDebuggerDataPack()
```

AST · строки 293–296

```
293 Инициализирует — : PackId(0), DataCRC(0), bIsDirty(false), bNeedsConfirmation(false), bReceived(false), Flags(EGameplayDebuggerDataPack::ResetOnTick)
296 Пустое тело функции.
```

<a id="sym-1431053"></a>

## FGameplayDebuggerDataPack::CheckDirtyAndUpdate

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 327 · prototype

```
bool FGameplayDebuggerDataPack::CheckDirtyAndUpdate()
```

[Разбор связанной реализации](symbols-1431.md#sym-1430694)

<a id="sym-1431054"></a>

## FGameplayDebuggerDataPack::RequestReplication

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 328 · prototype

```
bool FGameplayDebuggerDataPack::RequestReplication(int16 SyncCounter)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430695)

<a id="sym-1431055"></a>

## FGameplayDebuggerDataPack::OnReplicated

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 330 · prototype

```
void FGameplayDebuggerDataPack::OnReplicated()
```

[Разбор связанной реализации](symbols-1431.md#sym-1430696)

<a id="sym-1431056"></a>

## FGameplayDebuggerDataPack::OnPacketRequest

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 331 · prototype

```
void FGameplayDebuggerDataPack::OnPacketRequest(int16 DataVersion,int32 DataOffset)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430697)

<a id="sym-1431057"></a>

## FGameplayDebuggerDataPack::GetProgress

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 334 · function

```
float FGameplayDebuggerDataPack::GetProgress() const
```

AST · строки 334–337

```
336 Возвращает (Header.DataOffset != Header.DataSize) ? (static_cast<float>(Header.DataOffset) / static_cast<float>(Header.DataSize)) : 1.0f
```

<a id="sym-1431058"></a>

## FGameplayDebuggerDataPack::IsInProgress

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 340 · function

```
bool FGameplayDebuggerDataPack::IsInProgress() const
```

AST · строки 340–343

```
342 Возвращает (Header.DataSize > 0) && (Header.DataOffset < Header.DataSize)
```

<a id="sym-1431059"></a>

## FGameplayDebuggerDataPack::IsMultiPacket

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 345 · function

```
bool FGameplayDebuggerDataPack::IsMultiPacket(int32 TestSize)
```

Результат определяет оператор > для левого операнда TestSize и правого операнда PacketSize.

AST · строки 345–348

```
347 Возвращает TestSize > PacketSize
```

<a id="sym-1431060"></a>

## FGameplayDebuggerInputModifier::FGameplayDebuggerInputModifier

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 369 · function

```
FGameplayDebuggerInputModifier::FGameplayDebuggerInputModifier()
```

AST · строки 369–369

```
369 Инициализирует — : bShift(false), bCtrl(false), bAlt(false), bCmd(false), bPressed(true), bReleased(false)
369 Пустое тело функции.
```

<a id="sym-1431061"></a>

## FGameplayDebuggerInputModifier::FGameplayDebuggerInputModifier

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 370 · function

```
FGameplayDebuggerInputModifier::FGameplayDebuggerInputModifier(bool bInShift,bool bInCtrl,bool bInAlt,bool bInCmd)
```

AST · строки 370–370

```
370 Инициализирует — : bShift(bInShift), bCtrl(bInCtrl), bAlt(bInAlt), bCmd(bInCmd), bPressed(true), bReleased(false)
370 Пустое тело функции.
```

<a id="sym-1431062"></a>

## FGameplayDebuggerInputModifier::operator +

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 372 · function

```
FGameplayDebuggerInputModifier FGameplayDebuggerInputModifier::operator +(const FGameplayDebuggerInputModifier & Other) const
```

Возвращает результат FGameplayDebuggerInputModifier с аргументами bShift || Other.bShift, bCtrl || Other.bCtrl, bAlt || Other.bAlt, bCmd || Other.bCmd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает FGameplayDebuggerInputModifier(bShift || Other.bShift, bCtrl || Other.bCtrl, bAlt || Other.bAlt, bCmd || Other.bCmd)
```

<a id="sym-1431063"></a>

## FGameplayDebuggerInputHandler::DECLARE_DELEGATE

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 386 · prototype

```
FGameplayDebuggerInputHandler::DECLARE_DELEGATE(FHandler)
```

Явное объявление · строки 386–386

```
Объявляет одноадресный делегат. Аргументы объявления — (FHandler). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1431064"></a>

## FGameplayDebuggerInputHandler::FGameplayDebuggerInputHandler

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 393 · function

```
FGameplayDebuggerInputHandler::FGameplayDebuggerInputHandler()
```

AST · строки 393–393

```
393 Инициализирует — : KeyName(NAME_None), Mode(EGameplayDebuggerInputMode::Local)
393 Пустое тело функции.
```

<a id="sym-1431065"></a>

## FGameplayDebuggerInputHandler::IsValid

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 395 · prototype

```
bool FGameplayDebuggerInputHandler::IsValid() const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430702)

<a id="sym-1431066"></a>

## FGameplayDebuggerInputHandler::ToString

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 396 · prototype

```
FString FGameplayDebuggerInputHandler::ToString() const
```

[Разбор связанной реализации](symbols-1431.md#sym-1430703)

<a id="sym-1431067"></a>

## FGameplayDebuggerInputHandlerConfig::FGameplayDebuggerInputHandlerConfig

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 409 · function

```
FGameplayDebuggerInputHandlerConfig::FGameplayDebuggerInputHandlerConfig()
```

AST · строки 409–409

```
409 Инициализирует — : KeyName(NAME_None)
409 Пустое тело функции.
```

<a id="sym-1431068"></a>

## FGameplayDebuggerInputHandlerConfig::FGameplayDebuggerInputHandlerConfig

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 410 · prototype

```
FGameplayDebuggerInputHandlerConfig::FGameplayDebuggerInputHandlerConfig(const FName ConfigName,const FName DefaultKeyName)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430704)

<a id="sym-1431069"></a>

## FGameplayDebuggerInputHandlerConfig::FGameplayDebuggerInputHandlerConfig

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 411 · prototype

```
FGameplayDebuggerInputHandlerConfig::FGameplayDebuggerInputHandlerConfig(const FName ConfigName,const FName DefaultKeyName,const FGameplayDebuggerInputModifier & DefaultModifier)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430705)

<a id="sym-1431070"></a>

## FGameplayDebuggerInputHandlerConfig::UpdateConfig

Source/Runtime/GameplayDebugger/Public/GameplayDebuggerTypes.h, строка 417 · prototype

```
void FGameplayDebuggerInputHandlerConfig::UpdateConfig(const FName ConfigName)
```

[Разбор связанной реализации](symbols-1431.md#sym-1430706)

<a id="sym-1431071"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 30 · prototype

```
DEFINE_LOG_CATEGORY(GameplayMediaEncoder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1431072"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 31 · prototype

```
CSV_DEFINE_CATEGORY(GameplayMediaEncoder,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1431073"></a>

## FGameplayMediaEncoder::Get

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 80 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayMediaEncoder * FGameplayMediaEncoder::Get()
```

Границы Ctags с фрагментами · строки 80–92

```
84 Если (!Singleton.IsValid())
86   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Singleton = MakeShared<FGameplayMediaEncoder>();
88   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
91 Возвращает Singleton.Get()
```

<a id="sym-1431074"></a>

## FGameplayMediaEncoder::FGameplayMediaEncoder

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 95 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayMediaEncoder::FGameplayMediaEncoder()
```

AST · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1431075"></a>

## FGameplayMediaEncoder::~FGameplayMediaEncoder

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 99 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayMediaEncoder::~FGameplayMediaEncoder()
```

AST · строки 99–103

```
101 Записывает в bIsInDestructor значение true
102 Вызывает Shutdown()
```

<a id="sym-1431076"></a>

## FGameplayMediaEncoder::RegisterListener

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 106 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FGameplayMediaEncoder::RegisterListener(IGameplayMediaEncoderListener * Listener)
```

AST · строки 106–126

```
108 Вызывает check(IsInGameThread())
110 Вызывает ListenersCS.Lock()
111 Объявляет — bool bFirstListener = Listeners.Num() == 0;
112 Вызывает ListenersCS.Unlock()
114 Если (bFirstListener)
116   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Registering the first listener")
117   Если (!Start())
119     Возвращает false
123 Объявляет — FScopeLock Lock(&ListenersCS);
124 Вызывает Listeners.AddUnique(Listener)
125 Возвращает true
```

<a id="sym-1431077"></a>

## FGameplayMediaEncoder::UnregisterListener

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 128 · function

```
void FGameplayMediaEncoder::UnregisterListener(IGameplayMediaEncoderListener * Listener)
```

AST · строки 128–142

```
130 Вызывает check(IsInGameThread())
132 Вызывает ListenersCS.Lock()
133 Вызывает Listeners.Remove(Listener)
134 Объявляет — bool bAnyListenersLeft = Listeners.Num() > 0;
135 Вызывает ListenersCS.Unlock()
137 Если (bAnyListenersLeft == false)
139   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Unregistered the last listener")
140   Вызывает Stop()
```

<a id="sym-1431078"></a>

## FGameplayMediaEncoder::Initialize

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 144 · function

```
bool FGameplayMediaEncoder::Initialize()
```

AST с фрагментами · строки 144–334

```
146 Вызывает MemoryCheckpoint("Initial")
148 Если (VideoEncoder)
150   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Already initialized")
151   Возвращает true
155 Объявляет — bool bIsOk = false;
156 Операция — ON_SCOPE_EXIT { if(!bIsOk) { Shutdown(); } }
167 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FAudioEncoderFactory* AudioEncoderFactory = AVEncoder::FAudioEncoderFactory::FindFactory("aac");
169 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if(!AudioEncoderFactory)
172 Вызывает UE_LOGF(GameplayMediaEncoder, Error, "No audio encoder for aac found")
173 Возвращает false
176 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AudioEncoder = AudioEncoderFactory->CreateEncoder("aac");
178 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if(!AudioEncoder)
181 Вызывает UE_LOGF(GameplayMediaEncoder, Error, "Could not create audio encoder")
182 Возвращает false
185 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FAudioConfig AudioConfig;
187 Записывает в AudioConfig.Samplerate значение HardcodedAudioSamplerate
188 Записывает в AudioConfig.NumChannels значение HardcodedAudioNumChannels
189 Записывает в AudioConfig.Bitrate значение HardcodedAudioBitrate
190 Если (!AudioEncoder->Initialize(AudioConfig))
192   Вызывает UE_LOGF(GameplayMediaEncoder, Error, "Could not initialize audio encoder")
193   Возвращает false
196 Вызывает AudioEncoder->RegisterListener(*this)
197 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS MemoryCheckpoint("Audio encoder initialized");
204 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VideoConfig.Codec = "h264";
206 Записывает в VideoConfig.Height значение VideoConfig.Width = VideoConfig.Framerate = VideoConfig.Bitrate = 0
207 Вызывает FParse::Value(FCommandLine::Get(), TEXT("GameplayMediaEncoder.ResY="), VideoConfig.Height)
208 Вызывает UE_LOGF(GameplayMediaEncoder, Log, "GameplayMediaEncoder.ResY = %d", VideoConfig.Height)
209 Если (VideoConfig.Height == 0 || VideoConfig.Height == 720)
211   Записывает в VideoConfig.Width значение 1280
212   Записывает в VideoConfig.Height значение 720
214 Иначе
214   Если (VideoConfig.Height == 1080)
216     Записывает в VideoConfig.Width значение 1920
217     Записывает в VideoConfig.Height значение 1080
219 Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
227 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FParse::Value(FCommandLine::Get(), TEXT("GameplayMediaEncoder.FPS="), VideoConfig.Framerate);
229 Если (VideoConfig.Framerate == 0)
230   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS { // Note : When disabling frame skipping, we lie to the encoder when initializing. // We still specify a framerate, but then feed frames without skipping PRAGMA_DISABLE_DEPRECATION_WARNINGS VideoConfig.Framerate = HardcodedVideoFPS
236 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bDoFrameSkipping = false;
238 Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Uncapping FPS")
```

<a id="sym-1431079"></a>

## FGameplayMediaEncoder::Initialize::__anon635bb6020102

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 321 · function

```
FGameplayMediaEncoder::Initialize::__anon635bb6020102(uint32 LayerIndex, const TSharedPtr<AVEncoder::FVideoEncoderInputFrame> Frame, const AVEncoder::FCodecPacket& Packet)
```

Лямбда AST · строки 321–321

```
320 Захват лямбды — [this]
321 Вызывает OnEncodedVideoFrame(LayerIndex, Frame, Packet)
```

<a id="sym-1431080"></a>

## FGameplayMediaEncoder::Start

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 336 · function

```
bool FGameplayMediaEncoder::Start()
```

AST с фрагментами · строки 336–373

```
338 Если (StartTime != 0)
340   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Already running")
341   Возвращает true
344 Если (!VideoEncoder)
346   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Not initialized yet , so also performing a Intialize()")
347   Если (!Initialize())
349     Возвращает false
353 Записывает в StartTime значение FTimespan::FromSeconds(FPlatformTime::Seconds())
354 Записывает в AudioClock значение 0
355 Записывает в NumCapturedFrames значение 0
361 Объявляет — FAudioDeviceHandle AudioDevice = GEngine->GetMainAudioDevice();
362 Если (AudioDevice)
364   Записывает в bAudioFormatChecked значение false
365   Вызывает AudioDevice->RegisterSubmixBufferListener(AsShared(), AudioDevice->GetMainSubmixObject())
368 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().AddRaw(this, &FGameplayMediaEncoder::OnFrameBufferReady);
370 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return true;
```

<a id="sym-1431081"></a>

## FGameplayMediaEncoder::Stop

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 375 · function

```
void FGameplayMediaEncoder::Stop()
```

AST · строки 375–404

```
377 Вызывает check(IsInGameThread())
379 Если (StartTime == 0)
381   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Not running")
382   Завершает вызов без значения
385 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
387   Если (FAudioDevice* AudioDevice = GameEngine->GetMainAudioDeviceRaw())
390     Если (!bIsInDestructor)
392       Вызывает AudioDevice->UnregisterSubmixBufferListener(AsShared(), AudioDevice->GetMainSubmixObject())
396   Если (FSlateApplication::IsInitialized())
398     Вызывает FSlateApplication::Get().GetRenderer()->OnBackBufferReadyToPresent().RemoveAll(this)
402 Записывает в StartTime значение 0
403 Записывает в AudioClock значение 0
```

<a id="sym-1431082"></a>

## FGameplayMediaEncoder::GetAudioConfig

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 407 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FAudioConfig FGameplayMediaEncoder::GetAudioConfig() const
```

AST с фрагментами · строки 407–422

```
410 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
417 Операция — else { return {}
```

<a id="sym-1431083"></a>

## FGameplayMediaEncoder::Shutdown

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 424 · function

```
void FGameplayMediaEncoder::Shutdown()
```

AST с фрагментами · строки 424–455

```
426 Если (StartTime != 0)
428   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Currently running, so also performing a Stop()")
429   Вызывает Stop()
433 Объявляет — FScopeLock Lock(&AudioProcessingCS);
434 Если (AudioEncoder)
437   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AudioEncoder->Shutdown();
439   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AudioEncoder.Reset();
444 Объявляет — FScopeLock Lock(&VideoProcessingCS);
445 Если (VideoEncoder)
447   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VideoEncoder->Shutdown();
449   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS VideoEncoder.Reset();
452   Вызывает BackBuffers.Empty()
```

<a id="sym-1431084"></a>

## FGameplayMediaEncoder::GetMediaTimestamp

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 457 · function

```
FTimespan FGameplayMediaEncoder::GetMediaTimestamp() const
```

AST · строки 457–457

```
457 Возвращает FTimespan::FromSeconds(FPlatformTime::Seconds()) - StartTime
```

<a id="sym-1431085"></a>

## FGameplayMediaEncoder::GetListenerName

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 460 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FString & FGameplayMediaEncoder::GetListenerName() const
```

Границы Ctags · строки 460–465

```
463 Объявляет — static const FString& ListenerName = TEXT("GameplayMediaEncoderListener");
464 Возвращает ListenerName
```

<a id="sym-1431086"></a>

## FGameplayMediaEncoder::OnNewSubmixBuffer

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 466 · function

```
void FGameplayMediaEncoder::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double)
```

AST · строки 466–481

```
468 Вызывает CSV_SCOPED_TIMING_STAT(GameplayMediaEncoder, OnNewSubmixBuffer)
469 Если (SampleRate != HardcodedAudioSamplerate)
472   Если (!bAudioFormatChecked)
474     Записывает в bAudioFormatChecked значение true
475     Вызывает UE_LOGF(GameplayMediaEncoder, Error, "Audio SampleRate needs to be %d HZ, current value is %d. VideoRecordingSystem won't record audio", HardcodedAudioSamplerate, SampleRate)
477   Завершает вызов без значения
480 Вызывает ProcessAudioFrame(AudioData, NumSamples, NumChannels, SampleRate)
```

<a id="sym-1431087"></a>

## FGameplayMediaEncoder::OnFrameBufferReady

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 483 · function

```
void FGameplayMediaEncoder::OnFrameBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

AST · строки 483–488

```
485 Вызывает CSV_SCOPED_TIMING_STAT(GameplayMediaEncoder, OnBackBufferReady)
486 Вызывает check(IsInRenderingThread())
487 Вызывает ProcessVideoFrame(ViewportProvider.GetBackBufferResource())
```

<a id="sym-1431088"></a>

## FGameplayMediaEncoder::FloatToPCM16

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 490 · function

```
void FGameplayMediaEncoder::FloatToPCM16(float const * floatSamples,int32 numSamples,TArray<int16> & out) const
```

AST · строки 490–502

```
492 Вызывает out.Reset(numSamples)
493 Вызывает out.AddZeroed(numSamples)
495 Объявляет — float const* ptr = floatSamples;
496 Перебор — for(auto&& sample : out)
498   Объявляет — int32 N = *ptr >= 0 ? FMath::TruncToInt32(*ptr * int32(MAX_int16)) : FMath::TruncToInt32(*ptr * (int32(MAX_int16) + 1));
499   Записывает в sample значение static_cast<int16>(FMath::Clamp(N, int32(MIN_int16), int32(MAX_int16)))
500   Операция — ptr++
```

<a id="sym-1431089"></a>

## FGameplayMediaEncoder::ProcessAudioFrame

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 504 · function

```
void FGameplayMediaEncoder::ProcessAudioFrame(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

AST с фрагментами · строки 504–614

```
508 Если (!AudioEncoder.IsValid())
510   Завершает вызов без значения
545 Объявляет — Audio::AlignedFloatBuffer InData;
546 Вызывает InData.Append(AudioData, NumSamples)
547 Объявляет — Audio::TSampleBuffer<float> FloatBuffer(InData, NumChannels, SampleRate);
550 Если (FloatBuffer.GetNumChannels() != HardcodedAudioNumChannels)
552   Вызывает FloatBuffer.MixBufferToChannels(HardcodedAudioNumChannels)
556 Объявляет — FTimespan Now = GetMediaTimestamp();
557 Если (AudioClock < Now.GetTotalSeconds())
559   Вызывает UE_LOGF(GameplayMediaEncoder, Warning, "Audio clock falling behind real time clock by %.3f seconds. Ajusting audio clock", Now.GetTotalSeconds() - AudioClock)
561   Записывает в AudioClock значение Now.GetTotalSeconds() + (FloatBuffer.GetSampleDuration() / 2)
604 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FAudioFrame Frame;
606 Записывает в Frame.Timestamp значение FTimespan::FromSeconds(AudioClock)
607 Записывает в Frame.Duration значение FTimespan::FromSeconds(FloatBuffer.GetSampleDuration())
608 Вызывает FloatBuffer.Clamp()
609 Записывает в Frame.Data значение FloatBuffer
610 Вызывает AudioEncoder->Encode(Frame)
611 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS AudioClock += FloatBuffer.GetSampleDuration();
```

<a id="sym-1431090"></a>

## FGameplayMediaEncoder::ProcessVideoFrame

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 616 · function

```
void FGameplayMediaEncoder::ProcessVideoFrame(const FTextureRHIRef & FrameBuffer)
```

AST с фрагментами · строки 616–658

```
619 Если (!VideoEncoder.IsValid())
621   Завершает вызов без значения
624 Объявляет — FScopeLock Lock(&VideoProcessingCS);
626 Объявляет — FTimespan Now = GetMediaTimestamp();
628 Если (bDoFrameSkipping)
630   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS uint64 NumExpectedFrames = static_cast<uint64>(Now.GetTotalSeconds() * VideoConfig.Framerate);
632   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_LOG(GameplayMediaEncoder, VeryVerbose, TEXT("time %.3f: captured %" UINT64_FMT ", expected %" UINT64_FMT), Now.GetTotalSeconds(), NumCapturedFrames + 1, NumExpectedFrames);
634   Если (NumCapturedFrames + 1 > NumExpectedFrames)
636     Вызывает UE_LOGF(GameplayMediaEncoder, Verbose, "Framerate control dropped captured frame")
637     Завершает вызов без значения
641 Вызывает UpdateVideoConfig()
643 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<AVEncoder::FVideoEncoderInputFrame> InputFrame = ObtainInputFrame();
645 Объявляет — const int32 FrameId = InputFrame->GetFrameID();
646 Вызывает InputFrame->SetTimestampUs(Now.GetTicks())
647 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS CopyTexture(FrameBuffer, BackBuffers[InputFrame]);
651 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FVideoEncoder::FEncodeOptions EncodeOptions;
653 Вызывает VideoEncoder->Encode(InputFrame, EncodeOptions)
654 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS LastVideoInputTimestamp = Now;
657 Операция — NumCapturedFrames++
```

<a id="sym-1431091"></a>

## FGameplayMediaEncoder::ObtainInputFrame

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 661 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<AVEncoder::FVideoEncoderInputFrame> FGameplayMediaEncoder::ObtainInputFrame()
```

AST с фрагментами · строки 661–708

```
664 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TSharedPtr<AVEncoder::FVideoEncoderInputFrame> InputFrame = VideoEncoderInput->ObtainInputFrame();
666 Вызывает InputFrame->SetWidth(VideoConfig.Width)
667 Вызывает InputFrame->SetHeight(VideoConfig.Height)
668 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if(!BackBuffers.Contains(InputFrame))
672 Ветка препроцессора — #if PLATFORM_WINDOWS && PLATFORM_DESKTOP
673   Объявляет — const ERHIInterfaceType RHIType = RHIGetInterfaceType();
675   Объявляет — const FRHITextureCreateDesc Desc = PRAGMA_DISABLE_DEPRECATION_WARNINGS FRHITextureCreateDesc::Create2D(TEXT("VideoCapturerBackBuffer"), VideoConfig.Width, VideoConfig.Height, PF_B8G8R8A8)
678   Вызывает PRAGMA_ENABLE_DEPRECATION_WARNINGS .SetFlags(ETextureCreateFlags::Shared | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::UAV) .SetInitialState(ERHIAccess::CopyDest)
682   Если (RHIType == ERHIInterfaceType::D3D11)
684     Объявляет — FTextureRHIRef Texture = FRHICommandListImmediate::Get().CreateTexture(Desc);
686     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InputFrame->SetTexture((ID3D11Texture2D*)Texture->GetNativeResource(), [&, InputFrame](ID3D11Texture2D* NativeTexture) { BackBuffers.Remove(InputFrame); });
688     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS BackBuffers.Add(InputFrame, Texture);
691   Иначе
691     Если (RHIType == ERHIInterfaceType::D3D12)
693       Объявляет — FTextureRHIRef Texture = FRHICommandListImmediate::Get().CreateTexture(Desc);
695       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InputFrame->SetTexture((ID3D12Resource*)Texture->GetNativeResource(), [&, InputFrame](ID3D12Resource* NativeTexture) { BackBuffers.Remove(InputFrame); });
697       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS BackBuffers.Add(InputFrame, Texture);
701   Вызывает UE_LOGF(LogTemp, Log, "%d backbuffers currently allocated", BackBuffers.Num())
702   Ветка препроцессора — #else
703     Вызывает unimplemented()
707 Возвращает InputFrame
```

<a id="sym-1431092"></a>

## FGameplayMediaEncoder::ObtainInputFrame::__anon635bb6020202

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 687 · function

```
FGameplayMediaEncoder::ObtainInputFrame::__anon635bb6020202(ID3D11Texture2D* NativeTexture)
```

Лямбда AST · строки 687–687

```
687 Захват лямбды — [&, InputFrame]
687 Вызывает BackBuffers.Remove(InputFrame)
```

<a id="sym-1431093"></a>

## FGameplayMediaEncoder::ObtainInputFrame::__anon635bb6020302

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 696 · function

```
FGameplayMediaEncoder::ObtainInputFrame::__anon635bb6020302(ID3D12Resource* NativeTexture)
```

Лямбда AST · строки 696–696

```
696 Захват лямбды — [&, InputFrame]
696 Вызывает BackBuffers.Remove(InputFrame)
```

<a id="sym-1431094"></a>

## FGameplayMediaEncoder::SetVideoBitrate

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 710 · function

```
void FGameplayMediaEncoder::SetVideoBitrate(uint32 Bitrate)
```

AST · строки 710–714

```
712 Записывает в NewVideoBitrate значение Bitrate
713 Записывает в bChangeBitrate значение true
```

<a id="sym-1431095"></a>

## FGameplayMediaEncoder::SetVideoFramerate

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 716 · function

```
void FGameplayMediaEncoder::SetVideoFramerate(uint32 Framerate)
```

AST · строки 716–720

```
718 Записывает в NewVideoFramerate значение FMath::Clamp(Framerate, MinVideoFPS, MaxVideoFPS)
719 Записывает в bChangeFramerate значение true
```

<a id="sym-1431096"></a>

## FGameplayMediaEncoder::UpdateVideoConfig

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 722 · function

```
void FGameplayMediaEncoder::UpdateVideoConfig()
```

AST с фрагментами · строки 722–752

```
724 Если (bChangeBitrate || bChangeFramerate)
726   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS auto config = VideoEncoder->GetLayerConfig(0);
728   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
738   Если (bChangeFramerate)
740     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS config.MaxFramerate = NewVideoFramerate;
742     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS NumCapturedFrames = 0;
746   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS VideoEncoder->UpdateLayerConfig(0, config);
748   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bChangeFramerate = false;
750   Записывает в bChangeBitrate значение false
```

<a id="sym-1431097"></a>

## FGameplayMediaEncoder::OnEncodedAudioFrame

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 755 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGameplayMediaEncoder::OnEncodedAudioFrame(const AVEncoder::FMediaPacket & Packet)
```

AST · строки 755–764

```
759 Объявляет — FScopeLock Lock(&ListenersCS);
760 Перебор — for(auto&& Listener : Listeners)
762   Вызывает Listener->OnMediaSample(Packet)
```

<a id="sym-1431098"></a>

## FGameplayMediaEncoder::OnEncodedVideoFrame

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 767 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGameplayMediaEncoder::OnEncodedVideoFrame(uint32 LayerIndex,const TSharedPtr<AVEncoder::FVideoEncoderInputFrame> InputFrame,const AVEncoder::FCodecPacket & Packet)
```

AST с фрагментами · строки 767–792

```
770 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FMediaPacket packet(AVEncoder::EPacketType::Video);
773 Записывает в packet.Timestamp значение InputFrame->GetTimestampUs()
774 Записывает в packet.Duration значение 0
775 Записывает в packet.Data значение TArray<uint8>(Packet.Data.Get(), Packet.DataSize)
776 Записывает в packet.Video.bKeyFrame значение Packet.IsKeyFrame
777 Записывает в packet.Video.Width значение InputFrame->GetWidth()
778 Записывает в packet.Video.Height значение InputFrame->GetHeight()
779 Записывает в packet.Video.FrameAvgQP значение Packet.VideoQP
780 Записывает в packet.Video.Framerate значение VideoConfig.Framerate
781 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FScopeLock Lock(&ListenersCS);
784 Перебор — for(auto&& Listener : Listeners)
786   Вызывает Listener->OnMediaSample(packet)
789 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InputFrame->Release();
791 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1431099"></a>

## FGameplayMediaEncoder::CopyTexture

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoder.cpp, строка 795 · function

```
void FGameplayMediaEncoder::CopyTexture(const FTextureRHIRef & SourceTexture,FTextureRHIRef & DestinationTexture) const
```

AST · строки 795–853

```
797 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
799 Если (SourceTexture->GetFormat() == DestinationTexture->GetFormat() && SourceTexture->GetSizeXY() == DestinationTexture->GetSizeXY())
801   Вызывает TransitionAndCopyTexture(RHICmdList, SourceTexture, DestinationTexture, {})
803 Иначе
805   Объявляет — IRendererModule* RendererModule = &FModuleManager::GetModuleChecked<IRendererModule>("Renderer");
808   Объявляет — FRHIRenderPassInfo RPInfo(DestinationTexture, ERenderTargetActions::Load_Store);
810   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestinationTexture, ERHIAccess::Unknown, ERHIAccess::RTV))
811   Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("CopyBackbuffer"))
814   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, (float)DestinationTexture->GetSizeX(), (float)DestinationTexture->GetSizeY(), 1.0f)
816   Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
817   Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
818   Записывает в GraphicsPSOInit.BlendState значение TStaticBlendState<>::GetRHI()
819   Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
820   Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
823   Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
824   Объявляет — TShaderMapRef<FScreenVS> VertexShader(ShaderMap);
825   Объявляет — TShaderMapRef<FScreenPS> PixelShader(ShaderMap);
827   Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GFilterVertexDeclaration.VertexDeclarationRHI
828   Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
829   Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
831   Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleList
833   Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
835   Объявляет — const bool bSameSize = (DestinationTexture->GetDesc().Extent == SourceTexture->GetDesc().Extent);
836   Объявляет — FRHISamplerState* PixelSampler = bSameSize ? TStaticSamplerState<SF_Point>::GetRHI() : TStaticSamplerState<SF_Bilinear>::GetRHI();
838   Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, PixelSampler, SourceTexture)
840   Вызывает RendererModule->DrawRectangle(RHICmdList, 0, 0, // Dest X, Y (float)DestinationTexture->GetSizeX(), // Dest Width (float)DestinationTexture->GetSizeY(), // Dest Height 0, 0, // Source U, V 1, 1, // Source USize, VSize DestinationTexture->GetSizeXY(), // Target buffer size FIntPoint(1, 1), // Source texture size VertexShader, EDRF_Default)
850   Вызывает RHICmdList.EndRenderPass()
851   Вызывает RHICmdList.Transition(FRHITransitionInfo(DestinationTexture, ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-1431100"></a>

## MemoryCheckpoint

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderCommon.cpp, строка 7 · function

```
uint64 MemoryCheckpoint(const FString & Name)
```

AST · строки 7–30

```
9 Ветка препроцессора — #if PLATFORM_WINDOWS
10   Возвращает 0
11   Ветка препроцессора — #else
12     Объявляет — uint64_t UsedPhysical = FPlatformMemory::GetMemoryUsedFast();
14     Объявляет — static uint64 PeakMemory = 0;
16     Объявляет — FMemoryCheckpoint Check;
17     Записывает в Check.Name значение Name
18     Объявляет — static uint64_t FirstUsedPhysical = UsedPhysical;
20     Записывает в Check.UsedPhysicalMB значение UsedPhysical / double(1024 * 1024)
21     Записывает в Check.DeltaMB значение 0
22     Записывает в Check.AccumulatedMB значение (UsedPhysical - FirstUsedPhysical) / double(1024 * 1024)
23     Если (gMemoryCheckpoints.Num())
25       Записывает в Check.DeltaMB значение Check.UsedPhysicalMB - gMemoryCheckpoints.Last().UsedPhysicalMB
27     Вызывает gMemoryCheckpoints.Add(Check)
28     Возвращает UsedPhysical
```

<a id="sym-1431101"></a>

## LogMemoryCheckpoints

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderCommon.cpp, строка 32 · function

```
void LogMemoryCheckpoints(const FString & Name)
```

AST · строки 32–40

```
34 Вызывает UE_LOGF(GameplayMediaEncoder, Log, "Memory breakdown: %ls...", *Name)
35 Перебор — for (const FMemoryCheckpoint& a : gMemoryCheckpoints)
37   Вызывает UE_LOGF(GameplayMediaEncoder, Log, "%ls: UsedPhysicalMB=%4.3f, DeltaMB=%4.3f, AccumulatedMB=%4.3f", *a.Name, a.UsedPhysicalMB, a.DeltaMB, a.AccumulatedMB)
```

<a id="sym-1431102"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderCommon.h, строка 35 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(GameplayMediaEncoder,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1431103"></a>

## MemoryCheckpoint

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderCommon.h, строка 45 · prototype

```
uint64 MemoryCheckpoint(const FString & Name)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431100)

<a id="sym-1431104"></a>

## LogMemoryCheckpoints

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderCommon.h, строка 46 · prototype

```
void LogMemoryCheckpoints(const FString & Name)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431101)

<a id="sym-1431105"></a>

## FGameplayMediaEncoderModule::FGameplayMediaEncoderModule

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderModule.cpp, строка 12 · function

```
FGameplayMediaEncoderModule::FGameplayMediaEncoderModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1431106"></a>

## FGameplayMediaEncoderModule::~FGameplayMediaEncoderModule

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderModule.cpp, строка 16 · function

```
FGameplayMediaEncoderModule::~FGameplayMediaEncoderModule()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1431107"></a>

## FGameplayMediaEncoderModule::StartupModule

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderModule.cpp, строка 20 · function

```
void FGameplayMediaEncoderModule::StartupModule()
```

AST · строки 20–23

```
22 Вызывает FModuleManager::Get().LoadModule(TEXT("AVEncoder"))
```

<a id="sym-1431108"></a>

## FGameplayMediaEncoderModule::ShutdownModule

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderModule.cpp, строка 25 · function

```
void FGameplayMediaEncoderModule::ShutdownModule()
```

AST с фрагментами · строки 25–33

```
30 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FGameplayMediaEncoder::Singleton.Reset();
32 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1431109"></a>

## IMPLEMENT_MODULE

Source/Runtime/GameplayMediaEncoder/Private/GameplayMediaEncoderModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FGameplayMediaEncoderModule,GameplayMediaEncoder)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1431110"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 16 · prototype

```
DEFINE_LOG_CATEGORY(IbmLiveStreaming)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1431111"></a>

## FIbmLiveStreaming::FFormData::FFormData

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 91 · function

```
FIbmLiveStreaming::FFormData::FFormData()
```

Границы Ctags · строки 91–97

```
94 Записывает в BoundaryLabel значение FString("e543322540af456f9a3773049ca02529-") + FString::FromInt(FMath::Rand())
95 Записывает в BoundaryBegin значение FString("--") + BoundaryLabel + FString("\r\n")
96 Записывает в BoundaryEnd значение FString("\r\n--") + BoundaryLabel + FString("--\r\n")
```

<a id="sym-1431112"></a>

## FIbmLiveStreaming::FFormData::AddField

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 99 · function

```
void FIbmLiveStreaming::FFormData::AddField(const FString & Name,const FString & Value)
```

Границы Ctags · строки 99–107

```
101 Обновляет Data операцией += с FString("\r\n") + BoundaryBegin + FString("Content-Disposition: form-data; name=\"") + Name + FString("\"\r\n\r\n") + Value
```

<a id="sym-1431113"></a>

## FIbmLiveStreaming::FFormData::FStringToUint8

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 110 · function

```
TArray<uint8> FIbmLiveStreaming::FFormData::FStringToUint8(const FString & InString)
```

Границы Ctags · строки 110–122

```
112 Объявляет — TArray<uint8> OutBytes;
115 Если (InString.Len() > 0)
117   Объявляет — FTCHARToUTF8 Converted(*InString);
118   Вызывает OutBytes.Append(reinterpret_cast<const uint8*>(Converted.Get()), Converted.Length())
121 Возвращает OutBytes
```

<a id="sym-1431114"></a>

## FIbmLiveStreaming::FFormData::CreateHttpPostRequestImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 124 · function

```
TSharedRef<IHttpRequest> FIbmLiveStreaming::FFormData::CreateHttpPostRequestImpl(const FString & URL)
```

Границы Ctags · строки 124–139

```
126 Объявляет — TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
128 Объявляет — TArray<uint8> CombinedContent;
129 Вызывает CombinedContent.Append(FStringToUint8(Data))
131 Вызывает CombinedContent.Append(FStringToUint8(BoundaryEnd))
133 Вызывает HttpRequest->SetHeader(TEXT("Content-Type"), FString("multipart/form-data; boundary=") + BoundaryLabel)
134 Вызывает HttpRequest->SetURL(URL)
135 Вызывает HttpRequest->SetVerb(TEXT("POST"))
136 Вызывает HttpRequest->SetContent(CombinedContent)
138 Возвращает HttpRequest
```

<a id="sym-1431115"></a>

## FIbmLiveStreaming::FIbmLiveStreaming

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 147 · function

```
FIbmLiveStreaming::FIbmLiveStreaming()
```

AST · строки 147–160

```
155 Вызывает UE_LOGF(IbmLiveStreaming, Log, "Creating rtmpc object")
156 Объявляет — RTMPCData* rtmp_c = rtmp_c_alloc(502, 1, 1, "Windows", "Windows device", TCHAR_TO_ANSI(*FGuid::NewGuid().ToString()), "en");
157 Вызывает check(rtmp_c)
158 Записывает в rtmp_c->appFlavor значение AppFlavorUstream
159 Вызывает rtmp_c_start(rtmp_c)
```

<a id="sym-1431116"></a>

## FIbmLiveStreaming::~FIbmLiveStreaming

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 162 · function

```
FIbmLiveStreaming::~FIbmLiveStreaming()
```

AST · строки 162–172

```
164 Вызывает Stop()
166 Объявляет — RTMPCData* rtmp_c = rtmp_c_getinstance();
167 Вызывает check(rtmp_c)
168 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "Stopping rtmp_c instance")
169 Вызывает rtmp_c_stop(rtmp_c)
170 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "Freeing rtmp_c instance")
171 Вызывает rtmp_c_free(rtmp_c)
```

<a id="sym-1431117"></a>

## FIbmLiveStreaming::Get

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 174 · function

```
FIbmLiveStreaming * FIbmLiveStreaming::Get()
```

AST · строки 174–182

```
176 Если (!Singleton)
178   Записывает в Singleton значение new FIbmLiveStreaming()
181 Возвращает Singleton
```

<a id="sym-1431118"></a>

## FIbmLiveStreaming::CustomLogMsg

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 184 · function

```
void FIbmLiveStreaming::CustomLogMsg(const char * Msg)
```

AST · строки 184–190

```
186 Объявляет — FString FinalMsg(Msg);
188 Вызывает FinalMsg.TrimEndInline()
189 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "IBMRTMPIngest: %ls", *FinalMsg)
```

<a id="sym-1431119"></a>

## FIbmLiveStreaming::CheckState

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 192 · function

```
bool FIbmLiveStreaming::CheckState(const wchar_t * FuncName,EState ExpectedState)
```

AST · строки 192–203

```
194 Если (State == ExpectedState)
196   Возвращает true
198 Иначе
200   Вызывает UE_LOGF(IbmLiveStreaming, Error, "%ls: Wrong state (%d instead of %d)", FuncName, static_cast<int>(State.Load()), static_cast<int>(ExpectedState))
201   Возвращает false
```

<a id="sym-1431120"></a>

## FIbmLiveStreaming::CheckState

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 205 · function

```
bool FIbmLiveStreaming::CheckState(const wchar_t * FuncName,EState ExpectedStateMin,EState ExpectedStateMax)
```

AST · строки 205–216

```
207 Если (State >= ExpectedStateMin && State<=ExpectedStateMax)
209   Возвращает true
211 Иначе
213   Вызывает UE_LOGF(IbmLiveStreaming, Error, "%ls: Wrong state (%d instead of [%d..%d])", FuncName, static_cast<int>(State.Load()), static_cast<int>(ExpectedStateMin), static_cast<int>(ExpectedStateMax))
214   Возвращает false
```

<a id="sym-1431121"></a>

## FIbmLiveStreaming::Start

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 218 · function

```
bool FIbmLiveStreaming::Start()
```

AST · строки 218–250

```
220 Если (!CheckState(__FUNCTIONW__, EState::None))
222   Возвращает false
225 Объявляет — FGameplayMediaEncoder* MediaEncoder = FGameplayMediaEncoder::Get();
227 Вызывает MediaEncoder->RegisterListener(this)
230 Объявляет — uint32 AudioSampleRate, AudioNumChannels, AudioBitrate;
231 Объявляет — TRefCountPtr<IMFMediaType> AudioOutputType;
232 Вызывает verify(MediaEncoder->GetAudioOutputType(AudioOutputType))
233 Вызывает CHECK_HR(AudioOutputType->GetUINT32(MF_MT_AUDIO_SAMPLES_PER_SECOND, &AudioSampleRate))
234 Вызывает CHECK_HR(AudioOutputType->GetUINT32(MF_MT_AUDIO_NUM_CHANNELS, &AudioNumChannels))
235 Вызывает CHECK_HR(AudioOutputType->GetUINT32(MF_MT_AUDIO_AVG_BYTES_PER_SECOND, &AudioBitrate))
237 Если (CVarLiveStreamingClientId.GetValueOnAnyThread().IsEmpty() || CVarLiveStreamingClientSecret.GetValueOnAnyThread().IsEmpty() || CVarLiveStreamingChannel.GetValueOnAnyThread().IsEmpty())
241   Вызывает UE_LOGF(IbmLiveStreaming, Error, "ClientId/ClientSecret/Channel not specified.")
242   Возвращает false
245 Возвращает Start( CVarLiveStreamingClientId.GetValueOnAnyThread(), CVarLiveStreamingClientSecret.GetValueOnAnyThread(), CVarLiveStreamingChannel.GetValueOnAnyThread(), AudioSampleRate, AudioNumChannels, AudioBitrate)
```

<a id="sym-1431122"></a>

## FIbmLiveStreaming::Start

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 252 · function

```
bool FIbmLiveStreaming::Start(const FString & ClientId,const FString & ClientSecret,const FString & Channel,uint32 AudioSampleRate,uint32 AudioNumChannels,uint32 AudioBitrate)
```

AST · строки 252–307

```
255 Вызывает MemoryCheckpoint("IbmLiveStreaming: Before start")
257 Вызывает check(IsInGameThread())
259 Если (!CheckState(__FUNCTIONW__, EState::None))
261   Возвращает false
265 Вызывает FGameplayMediaEncoder::Get()->RegisterListener(this)
267 Если (!((AudioSampleRate == 44100 || AudioSampleRate == 48000) && (AudioNumChannels == 2)))
269   Вызывает UE_LOGF(IbmLiveStreaming, Error, "Unsupported audio settings")
270   Возвращает false
273 Записывает в custom_c_log_msg значение &FIbmLiveStreaming::CustomLogMsg
275 Записывает в AudioPacketsSent значение 0
276 Записывает в VideoPacketsSent значение 0
278 Записывает в Config.ClientId значение ClientId
279 Записывает в Config.ClientSecret значение ClientSecret
280 Записывает в Config.Channel значение Channel
281 Записывает в Config.AudioSampleRate значение AudioSampleRate
282 Записывает в Config.AudioNumChannels значение AudioNumChannels
283 Записывает в Config.AudioBitrate значение AudioBitrate
285 Вызывает UE_LOGF(IbmLiveStreaming, Log, "Initializing with ClientId=%ls, ClientSecret=%ls, Channel=%ls, AudioSampleRate=%d, AudioNumChannels=%d", *ClientId, *ClientSecret, *Channel, AudioSampleRate, AudioNumChannels)
289 Объявляет — FFormData FormData;
290 Вызывает FormData.AddField(TEXT("grant_type"), TEXT("client_credentials"))
291 Вызывает FormData.AddField(TEXT("client_id"), Config.ClientId)
292 Вызывает FormData.AddField(TEXT("client_secret"), Config.ClientSecret)
293 Вызывает FormData.AddField(TEXT("scope"), TEXT("broadcaster"))
294 Объявляет — TSharedRef<IHttpRequest> HttpRequest = FormData.CreateHttpPostRequest("https://www.ustream.tv/oauth2/token", this, &FIbmLiveStreaming::OnProcessRequestComplete);
296 Если (!HttpRequest->ProcessRequest())
298   Вызывает UE_LOGF(IbmLiveStreaming, Error, "Failed to initialize request to get access token")
299   Возвращает false
302 Записывает в State значение EState::GettingAccessToken
304 Вызывает MemoryCheckpoint("IbmLiveStreaming: After start")
306 Возвращает true
```

<a id="sym-1431123"></a>

## FIbmLiveStreaming::GetJsonField

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 309 · function

```
bool FIbmLiveStreaming::GetJsonField(const TSharedPtr<FJsonObject> & JsonObject,const FString & FieldName,FString & DestStr)
```

AST · строки 309–320

```
311 Если (JsonObject->TryGetStringField(FieldName, DestStr))
313   Возвращает true
315 Иначе
317   Вызывает UE_LOGF(IbmLiveStreaming, Error, "Json field '%ls' not found or not a string", *FieldName)
318   Возвращает false
```

<a id="sym-1431124"></a>

## FIbmLiveStreaming::GetJsonField

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 322 · function

```
bool FIbmLiveStreaming::GetJsonField(const TSharedPtr<FJsonObject> & JsonObject,const FString & FieldName,const TSharedPtr<FJsonObject> * & DestObj)
```

AST · строки 322–333

```
324 Если (JsonObject->TryGetObjectField(FieldName, DestObj))
326   Возвращает true
328 Иначе
330   Вызывает UE_LOGF(IbmLiveStreaming, Error, "Json field '%ls' not found or not an object", *FieldName)
331   Возвращает false
```

<a id="sym-1431125"></a>

## FIbmLiveStreaming::OnProcessRequestComplete

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 335 · function

```
void FIbmLiveStreaming::OnProcessRequestComplete(FHttpRequestPtr SourceHttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

AST · строки 335–414

```
337 Объявляет — FString Content = HttpResponse->GetContentAsString();
338 Объявляет — EHttpResponseCodes::Type ResponseCode = (EHttpResponseCodes::Type) HttpResponse->GetResponseCode();
339 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "Ingest reply: Code %d, Content= %ls", (int)ResponseCode, *Content)
340 Если (!EHttpResponseCodes::IsOk(ResponseCode))
342   Вызывает UE_LOGF(IbmLiveStreaming, Error, "Http Request failed.")
343   Записывает в State значение EState::None
344   Завершает вызов без значения
347 Объявляет — TSharedRef<TJsonReader<TCHAR>> JsonReader = TJsonReaderFactory<TCHAR>::Create(Content);
348 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
349 Если (!(FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid()))
351   Вызывает UE_LOGF(IbmLiveStreaming, Error, "Failed to deserialize http request reply as json.")
352   Записывает в State значение EState::None
353   Завершает вызов без значения
356 Если (State == EState::GettingAccessToken)
358   Объявляет — FString AccessToken, TokenType;
359   Если (!GetJsonField(JsonObject, TEXT("access_token"), AccessToken) || !GetJsonField(JsonObject, TEXT("token_type"), TokenType))
362     Записывает в State значение EState::None
363     Завершает вызов без значения
365   Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "Token: %ls, Type:%ls", *AccessToken, *TokenType)
370   Объявляет — TSharedRef<IHttpRequest> HttpRequest = FHttpModule::Get().CreateRequest();
371   Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(this, &FIbmLiveStreaming::OnProcessRequestComplete)
372   Вызывает HttpRequest->SetURL(FString::Printf(TEXT("https://api.ustream.tv/channels/%s/ingest.json"), *Config.Channel))
373   Вызывает HttpRequest->SetVerb(TEXT("GET"))
374   Вызывает HttpRequest->SetHeader(TEXT("Authorization"), TokenType + " " + AccessToken)
375   Если (!HttpRequest->ProcessRequest())
377     Вызывает UE_LOGF(IbmLiveStreaming, Error, "Failed to initialize IBMRTMP Ingest")
378     Записывает в State значение EState::None
379     Завершает вызов без значения
382   Записывает в State значение EState::GettingIngestSettings
384 Иначе
384   Если (State == EState::GettingIngestSettings)
386     Объявляет — const TSharedPtr<FJsonObject>* IngestObject;
387     Объявляет — FString RtmpUrl;
388     Если (!GetJsonField(JsonObject, TEXT("ingest"), IngestObject) || !GetJsonField(*IngestObject, TEXT("rtmp_url"), RtmpUrl) || !GetJsonField(*IngestObject, TEXT("streaming_key"), Ingest.StreamingKey))
392       Записывает в State значение EState::None
393       Завершает вызов без значения
395     Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "rtmp_url: %ls, streaming_key: %ls", *RtmpUrl, *Ingest.StreamingKey)
397     Объявляет — TArray<FString> Tokens;
398     Вызывает RtmpUrl.ParseIntoArray(Tokens, TEXT("/"))
399     Если (Tokens.Num() != 4)
401       Вызывает UE_LOGF(IbmLiveStreaming, Error, "Failed to initialize IBMRTMP Ingest. 'rtmp_url' field doesn't have the expected format.")
402       Записывает в State значение EState::None
403       Завершает вызов без значения
406     Записывает в Ingest.RtmpUrl.Host значение Tokens[1]
407     Записывает в Ingest.RtmpUrl.Application значение Tokens[2]
408     Записывает в Ingest.RtmpUrl.Channel значение Tokens[3]
409     Записывает в Ingest.RtmpUrl.ApplicationName значение Ingest.RtmpUrl.Application + TEXT("/") + Ingest.RtmpUrl.Channel
410     Записывает в Ingest.RtmpUrl.StreamNamePrefix значение FString::FromInt(FMath::Rand() % 9000 + 1000)
411     Записывает в Ingest.RtmpUrl.StreamName значение TEXT("broadcaster/live") + Ingest.RtmpUrl.StreamNamePrefix
412     Вызывает Connect()
```

<a id="sym-1431126"></a>

## FIbmLiveStreaming::Connect

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 426 · function

```
void FIbmLiveStreaming::Connect()
```

AST · строки 426–472

```
428 Если (!CheckState(__FUNCTIONW__, EState::GettingIngestSettings))
430   Завершает вызов без значения
433 Записывает в State значение EState::Connecting
435 Записывает в Ctx.Client значение rtmpclient_alloc()
436 Вызывает check(Ctx.Client)
437 Записывает в Ctx.Client->server значение strcpy_alloc(TCHAR_TO_ANSI(*Ingest.RtmpUrl.Host))
442 Записывает в Ctx.ConnectModule значение rtmpmodule_connect_create(Ctx.Client, TCHAR_TO_ANSI(*Ingest.RtmpUrl.ApplicationName))
443 Вызывает check(Ctx.ConnectModule)
444 Записывает в Ctx.ConnectModule->rpin значение strcpy_alloc(rtmp_c_getinstance()->rpin)
445 Записывает в Ctx.ConnectModule->streamingKey значение strcpy_alloc(TCHAR_TO_ANSI(*Ingest.StreamingKey))
446 Записывает в Ctx.ConnectModule->clientType значение strcpy_alloc("broadcaster")
447 Записывает в Ctx.ConnectModule->hlsCompatible значение 1
448 Записывает в Ctx.ConnectModule->streamNamePrefix значение strcpy_alloc(TCHAR_TO_ANSI(*Ingest.RtmpUrl.StreamNamePrefix))
449 Записывает в Ctx.ConnectModule->onConnectionSuccess значение FIbmLiveStreaming::OnConnectionSuccess
450 Записывает в Ctx.ConnectModule->onConnectionError значение FIbmLiveStreaming::OnConnectionError
451 Записывает в Ctx.ConnectModule->deviceType значение RTMPDeviceTypeMobile
452 Записывает в Ctx.ConnectModule->customData значение this
458 Записывает в Ctx.BroadcasterModule значение rtmpmodule_broadcaster_create(Ctx.Client, TCHAR_TO_ANSI(*Ingest.RtmpUrl.StreamName))
459 Вызывает check(Ctx.BroadcasterModule)
460 Записывает в Ctx.BroadcasterModule->onStreamPublished значение FIbmLiveStreaming::OnStreamPublished
461 Записывает в Ctx.BroadcasterModule->onStreamError значение FIbmLiveStreaming::OnStreamError
462 Записывает в Ctx.BroadcasterModule->onStreamDeleted значение FIbmLiveStreaming::OnStreamDeleted
463 Записывает в Ctx.BroadcasterModule->onStopPublish значение FIbmLiveStreaming::OnStopPublish
464 Записывает в Ctx.BroadcasterModule->autoPublish значение 0
465 Записывает в Ctx.BroadcasterModule->customData значение this
467 Записывает в Ctx.BroadcasterModule->bwMeasureMinInterval значение CVarLiveStreamingBwMeasureWithEmptyQueue.GetValueOnAnyThread()
468 Записывает в Ctx.BroadcasterModule->bwMeasureMaxInterval значение CVarLiveStreamingBwMeasureWithNotEmptyQueue.GetValueOnAnyThread()
469 Записывает в Ctx.BroadcasterModule->onStreamBandwidthChanged значение FIbmLiveStreaming::OnStreamBandwidthChanged
471 Вызывает rtmpclient_start(Ctx.Client)
```

<a id="sym-1431127"></a>

## FIbmLiveStreaming::Stop

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 474 · function

```
void FIbmLiveStreaming::Stop()
```

AST · строки 474–501

```
477 Если (State == EState::Stopping)
479   Завершает вызов без значения
482 Вызывает check(IsInGameThread())
483 Вызывает UE_LOGF(IbmLiveStreaming, Log, "Stopping")
485 Если (!CheckState(__FUNCTIONW__, EState::GettingAccessToken, EState::Connected))
487   Завершает вызов без значения
490 Записывает в State значение EState::Stopping
491 Вызывает FGameplayMediaEncoder::Get()->UnregisterListener(this)
494 Объявляет — FScopeLock Lock(&CtxMutex);
495 Если (Ctx.BroadcasterModule)
497   Вызывает rtmpmodule_broadcaster_stop_publish(Ctx.BroadcasterModule)
```

<a id="sym-1431128"></a>

## FIbmLiveStreaming::FinishStopOnGameThread

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 503 · function

```
void FIbmLiveStreaming::FinishStopOnGameThread()
```

AST · строки 503–521

```
505 Вызывает check(IsInGameThread())
507 Вызывает UE_LOGF(IbmLiveStreaming, Log, "Finalizing stop on game thread")
509 Вызывает FGameplayMediaEncoder::Get()->UnregisterListener(this)
511 Объявляет — FScopeLock Lock(&CtxMutex);
512 Если (Ctx.Client)
514   Вызывает rtmpclient_free(Ctx.Client)
515   Записывает в Ctx.Client значение nullptr
517 Записывает в Ctx.BroadcasterModule значение nullptr
518 Записывает в Ctx.ConnectModule значение nullptr
520 Записывает в State значение EState::None
```

<a id="sym-1431129"></a>

## __anonfd314e240111::MakeArrayViewFromRange

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 530 · function

```
const TArrayView<uint8> __anonfd314e240111::MakeArrayViewFromRange(const uint8 * Begin,const uint8 * End)
```

AST · строки 530–533

```
532 Возвращает TArrayView<uint8>(const_cast<uint8*>(Begin), static_cast<int32>(End - Begin))
```

<a id="sym-1431130"></a>

## __anonfd314e240111::RawDataPush

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 538 · function

```
void __anonfd314e240111::RawDataPush(RawData * Pkt,uint8 Val)
```

AST · строки 538–542

```
540 Вызывает check(Pkt->offset < Pkt->length)
541 Записывает в Pkt->data[Pkt->offset++] значение Val
```

<a id="sym-1431131"></a>

## __anonfd314e240111::RawDataPush

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 544 · function

```
void __anonfd314e240111::RawDataPush(RawData * Pkt,const uint8 * Begin,const uint8 * End)
```

AST · строки 544–550

```
546 Объявляет — int Len = static_cast<int>(End - Begin);
547 Вызывает check((Pkt->offset + Len) <= Pkt->length)
548 Вызывает FMemory::Memcpy(Pkt->data + Pkt->offset, Begin, Len)
549 Обновляет Pkt->offset операцией += с Len
```

<a id="sym-1431132"></a>

## FIbmLiveStreaming::GetAvccHeader

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 554 · function

```
RawData * FIbmLiveStreaming::GetAvccHeader(const TArrayView<uint8> & DataView,const uint8 ** OutPpsEnd)
```

AST · строки 554–620

```
557 Объявляет — const uint8* DataBegin = DataView.GetData();
558 Объявляет — const uint8* DataEnd = DataView.GetData() + DataView.Num();
561 Вызывает check(FMemory::Memcmp(DataBegin, NAL, sizeof(NAL)) == 0)
563 Объявляет — const uint8* SpsEnd = Algo::FindSequence(MakeArrayViewFromRange(DataBegin + sizeof(NAL), DataEnd), NAL);
564 Вызывает check(SpsEnd)
565 Объявляет — TArrayView<uint8> SPS = MakeArrayViewFromRange(DataBegin + sizeof(NAL), SpsEnd);
567 Если (SPS[0] == 0x09)
570   Объявляет — const uint8* SpsBegin = SpsEnd + sizeof(NAL);
571   Записывает в SpsEnd значение Algo::FindSequence(MakeArrayViewFromRange(SpsBegin, DataEnd), NAL)
572   Вызывает check(SpsEnd)
573   Записывает в SPS значение MakeArrayViewFromRange(SpsBegin, SpsEnd)
574   Вызывает check(SPS[0] == 0x67)
577 Объявляет — const uint8* PpsBegin = SpsEnd + sizeof(NAL);
578 Объявляет — const uint8* PpsEnd = Algo::FindSequence(MakeArrayViewFromRange(PpsBegin, DataEnd), NAL);
580 Если (PpsEnd == nullptr)
582   Записывает в PpsEnd значение DataEnd
584 Объявляет — const TArrayView<uint8> PPS = MakeArrayViewFromRange(PpsBegin, PpsEnd);
587 Объявляет — int32 FinalSize = 16 + SPS.Num() + PPS.Num();
588 Объявляет — RawData* Pkt = rawdata_alloc(FinalSize);
590 Объявляет — static constexpr uint8 Hdr[5] = { 0x17, 0, 0, 0, 0 };
591 Вызывает RawDataPush(Pkt, Hdr, Hdr + sizeof(Hdr))
595 Вызывает RawDataPush(Pkt, 0x01)
596 Вызывает RawDataPush(Pkt, SPS[1])
597 Вызывает RawDataPush(Pkt, SPS[2])
598 Вызывает RawDataPush(Pkt, SPS[3])
599 Вызывает RawDataPush(Pkt, 0xFC | 3)
600 Вызывает RawDataPush(Pkt, 0xE0 | 1)
602 Объявляет — const uint8* SPS_size = Bytes(static_cast<const uint16&>(SPS.Num()));
603 Вызывает RawDataPush(Pkt, SPS_size[1])
604 Вызывает RawDataPush(Pkt, SPS_size[0])
606 Вызывает RawDataPush(Pkt, SPS.GetData(), SPS.GetData() + SPS.Num())
608 Вызывает RawDataPush(Pkt, 1)
609 Объявляет — const uint8* PPS_size = Bytes(static_cast<const uint16&>(PPS.Num()));
610 Вызывает RawDataPush(Pkt, PPS_size[1])
611 Вызывает RawDataPush(Pkt, PPS_size[0])
612 Вызывает RawDataPush(Pkt, PPS.GetData(), PPS.GetData() + PPS.Num())
615 Вызывает check(Pkt->offset == Pkt->length)
617 Записывает в *OutPpsEnd значение PpsEnd
618 Записывает в Pkt->offset значение 0
619 Возвращает Pkt
```

<a id="sym-1431133"></a>

## FIbmLiveStreaming::GetVideoPacket

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 622 · function

```
RawData * FIbmLiveStreaming::GetVideoPacket(const TArrayView<uint8> & DataView,bool bVideoKeyframe,const uint8 * DataBegin)
```

AST · строки 622–653

```
624 Вызывает check(FMemory::Memcmp(DataBegin, NAL, sizeof(NAL)) == 0)
627 Объявляет — const uint8* DataEnd = DataView.GetData() + DataView.Num();
630 Объявляет — int FinalSize = 5 + 4 + (DataEnd - (DataBegin + sizeof(NAL)));
631 Объявляет — RawData * Pkt = rawdata_alloc(FinalSize);
633 Вызывает RawDataPush(Pkt, bVideoKeyframe ? 0x17 : 0x27)
634 Вызывает RawDataPush(Pkt, 0x1)
635 Вызывает RawDataPush(Pkt, 0x0)
636 Вызывает RawDataPush(Pkt, 0x0)
637 Вызывает RawDataPush(Pkt, 0x0)
639 Объявляет — int32 DataSizeValue = static_cast<int32>(DataEnd - DataBegin - sizeof(NAL));
639 Операция — ;
640 Вызывает verify(DataSizeValue > 0)
641 Объявляет — const uint8* DataSize = Bytes(DataSizeValue);
642 Вызывает RawDataPush(Pkt, DataSize[3])
643 Вызывает RawDataPush(Pkt, DataSize[2])
644 Вызывает RawDataPush(Pkt, DataSize[1])
645 Вызывает RawDataPush(Pkt, DataSize[0])
646 Вызывает RawDataPush(Pkt, DataBegin + sizeof(NAL), DataEnd)
649 Вызывает check(Pkt->offset == Pkt->length)
651 Записывает в Pkt->offset значение 0
652 Возвращает Pkt
```

<a id="sym-1431134"></a>

## FIbmLiveStreaming::QueueFrame

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 655 · function

```
void FIbmLiveStreaming::QueueFrame(RTMPContentType FrameType,RawData * Pkt,uint32 TimestampMs)
```

AST · строки 655–659

```
657 Объявляет — FScopeLock Lock(&CtxMutex);
658 Вызывает rtmpmodule_broadcaster_queue_frame(Ctx.BroadcasterModule, FrameType, Pkt, TimestampMs)
```

<a id="sym-1431135"></a>

## FIbmLiveStreaming::InjectVideo

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 664 · function

```
void FIbmLiveStreaming::InjectVideo(uint32 TimestampMs,const TArrayView<uint8> & DataView,bool bIsKeyFrame)
```

AST · строки 664–712

```
666 Вызывает SCOPE_CYCLE_COUNTER(STAT_FIbmLiveStreaming_InjectVideo)
668 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "Injecting Video. TimestampMs=%u, Size=%u, bIsKeyFrame=%ls", TimestampMs, DataView.Num(), bIsKeyFrame ? TEXT("true"):TEXT("false"))
677 Если (VideoPacketsSent == 0)
679   Вызывает check(bIsKeyFrame)
681   Объявляет — const uint8* PpsEnd;
682   Объявляет — RawData* Pkt = GetAvccHeader(DataView, &PpsEnd);
683   Вызывает QueueFrame(RTMPVideoDataPacketType, Pkt, 0)
685   Если (PpsEnd != DataView.GetData() + DataView.Num())
687     Записывает в Pkt значение GetVideoPacket(DataView, bIsKeyFrame, PpsEnd)
688     Вызывает QueueFrame(RTMPVideoDataPacketType, Pkt, TimestampMs)
691 Иначе
693   Объявляет — RawData* Pkt = GetVideoPacket(DataView, bIsKeyFrame, DataView.GetData());
694   Вызывает QueueFrame(RTMPVideoDataPacketType, Pkt, TimestampMs)
697 Операция — ++VideoPacketsSent
701 Объявляет — double Now = FPlatformTime::Seconds();
702 Объявляет — double Elapsed = Now - FpsCalculationStartTime;
703 Если (Elapsed >= 4.0f)
705   Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "LiveStreaming Framerate = %3.2f", (VideoPacketsSent - FpsCalculationStartVideoPackets) / Elapsed)
707   Записывает в FpsCalculationStartVideoPackets значение VideoPacketsSent
708   Записывает в FpsCalculationStartTime значение Now
```

<a id="sym-1431136"></a>

## FIbmLiveStreaming::InjectAudio

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 714 · function

```
void FIbmLiveStreaming::InjectAudio(uint32 TimestampMs,const TArrayView<uint8> & DataView)
```

AST · строки 714–749

```
716 Вызывает SCOPE_CYCLE_COUNTER(STAT_FIbmLiveStreaming_InjectAudio)
718 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "Injecting Audio. TimestampMs=%u, Size=%u", TimestampMs, DataView.Num())
730 Объявляет — constexpr unsigned char ConfigByte = FLVCodecAAC | FLVAudioSampleRate44kHz | FLVAudio16bit | FLVAudioStereo;
731 Если (!AudioPacketsSent == 0)
733   Объявляет — RawData* Pkt= rawdata_alloc(2);
734   Записывает в Pkt->data[0] значение ConfigByte
735   Записывает в Pkt->data[1] значение AACSequenceHeader
736   Записывает в Pkt->offset значение 2
737   Вызывает aac_lc_write_extradata(Pkt, Config.AudioSampleRate, Config.AudioNumChannels)
738   Записывает в Pkt->offset значение 0
739   Вызывает QueueFrame(RTMPAudioDataPacketType, Pkt, 0)
742 Объявляет — RawData* Pkt= rawdata_alloc(2 + DataView.Num());
743 Записывает в Pkt->data[0] значение ConfigByte
744 Записывает в Pkt->data[1] значение AACRaw
745 Вызывает FMemory::Memcpy(Pkt->data + 2, DataView.GetData(), DataView.Num())
746 Вызывает QueueFrame(RTMPAudioDataPacketType, Pkt, TimestampMs)
748 Операция — ++AudioPacketsSent
```

<a id="sym-1431137"></a>

## FIbmLiveStreaming::OnMediaSample

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 751 · function

```
void FIbmLiveStreaming::OnMediaSample(const FGameplayMediaEncoderSample & Sample)
```

AST · строки 751–803

```
753 Вызывает SCOPE_CYCLE_COUNTER(STAT_FIbmLiveStreaming_Inject)
754 Объявляет — FScopeLock Lock(&CtxMutex);
756 Если (State != EState::Connected)
758   Завершает вызов без значения
761 Если (VideoPacketsSent == 0 && AudioPacketsSent == 0)
764   Если (!Sample.IsVideoKeyFrame())
766     Завершает вызов без значения
769   Записывает в LiveStreamStartTimespan значение Sample.GetTime()
770   Записывает в FpsCalculationStartTime значение LiveStreamStartTimespan.GetTotalSeconds()
773 Объявляет — uint32 TimestampMs = static_cast<uint32>((Sample.GetTime() - LiveStreamStartTimespan).GetTotalMilliseconds());
775 Объявляет — TRefCountPtr<IMFMediaBuffer> MediaBuffer = nullptr;
776 Вызывает verify(SUCCEEDED(const_cast<IMFSample*>(Sample.GetSample())->GetBufferByIndex(0, MediaBuffer.GetInitReference())))
777 Объявляет — BYTE* SrcData = nullptr;
778 Объявляет — DWORD MaxLength = 0;
779 Объявляет — DWORD CurrentLength = 0;
780 Вызывает verify(SUCCEEDED(MediaBuffer->Lock(&SrcData, &MaxLength, &CurrentLength)))
782 Объявляет — TArrayView<uint8> DataView(SrcData, CurrentLength);
784 Если (Sample.GetType() == EMediaType::Video)
786   Вызывает InjectVideo(TimestampMs, DataView, Sample.IsVideoKeyFrame())
788 Иначе
788   Если (Sample.GetType() == EMediaType::Audio)
790     Вызывает InjectAudio(TimestampMs, DataView)
793 Вызывает verify(SUCCEEDED(MediaBuffer->Unlock()))
796 Объявляет — static bool FirstPacket = true;
797 Если (FirstPacket)
799   Записывает в FirstPacket значение false
800   Вызывает MemoryCheckpoint("IbmLiveStreaming: After sending first packet")
801   Вызывает LogMemoryCheckpoints("After live streaming the first packet")
```

<a id="sym-1431138"></a>

## FIbmLiveStreaming::StopFromSocketThread

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 805 · function

```
void FIbmLiveStreaming::StopFromSocketThread()
```

AST · строки 805–816

```
808 Объявляет — FScopeLock Lock(&CtxMutex);
809 Вызывает rtmpclient_stop(Ctx.Client)
813 Объявляет — FGraphEventRef FinalizeEvent = FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateRaw(this, &FIbmLiveStreaming::FinishStopOnGameThread), TStatId(), nullptr, ENamedThreads::GameThread);
```

<a id="sym-1431139"></a>

## FIbmLiveStreaming::OnConnectionErrorImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 818 · function

```
void FIbmLiveStreaming::OnConnectionErrorImpl(RTMPModuleConnect * Module,RTMPEvent Evt,void * RejectInfoObj)
```

AST · строки 818–822

```
820 Вызывает UE_LOGF(IbmLiveStreaming, Error, "%ls: Connect failed. Reason: %d", __FUNCTIONW__, Module->rejectReason)
821 Вызывает StopFromSocketThread()
```

<a id="sym-1431140"></a>

## FIbmLiveStreaming::OnConnectionSuccessImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 824 · function

```
void FIbmLiveStreaming::OnConnectionSuccessImpl(RTMPModuleConnect * Module)
```

AST · строки 824–836

```
826 Вызывает UE_LOGF(IbmLiveStreaming, Log, "%ls", __FUNCTIONW__)
827 Вызывает check(State == EState::Connecting)
830 Объявляет — FScopeLock Lock(&CtxMutex);
831 Вызывает rtmpmodule_broadcaster_start(Ctx.BroadcasterModule)
835 Записывает в State значение EState::Connected
```

<a id="sym-1431141"></a>

## FIbmLiveStreaming::OnStreamPublishedImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 838 · function

```
void FIbmLiveStreaming::OnStreamPublishedImpl(RTMPModuleBroadcaster * Module)
```

AST · строки 838–848

```
840 Вызывает UE_LOGF(IbmLiveStreaming, Log, "%ls", __FUNCTIONW__)
841 Вызывает check(State == EState::Connected)
844 Объявляет — FScopeLock Lock(&CtxMutex);
845 Вызывает rtmpmodule_broadcaster_start_publish(Ctx.BroadcasterModule)
```

<a id="sym-1431142"></a>

## FIbmLiveStreaming::OnStreamDeletedImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 850 · function

```
void FIbmLiveStreaming::OnStreamDeletedImpl(RTMPModuleBroadcaster * Module)
```

AST · строки 850–854

```
852 Вызывает UE_LOGF(IbmLiveStreaming, Log, "%ls", __FUNCTIONW__)
853 Вызывает StopFromSocketThread()
```

<a id="sym-1431143"></a>

## FIbmLiveStreaming::OnStreamErrorImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 856 · function

```
void FIbmLiveStreaming::OnStreamErrorImpl(RTMPModuleBroadcaster * Module)
```

AST · строки 856–860

```
858 Вызывает UE_LOGF(IbmLiveStreaming, Log, "%ls", __FUNCTIONW__)
859 Вызывает StopFromSocketThread()
```

<a id="sym-1431144"></a>

## FIbmLiveStreaming::OnStopPublishImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 862 · function

```
void FIbmLiveStreaming::OnStopPublishImpl(RTMPModuleBroadcaster * Module)
```

AST · строки 862–870

```
864 Вызывает UE_LOGF(IbmLiveStreaming, Log, "%ls", __FUNCTIONW__)
867 Объявляет — FScopeLock Lock(&CtxMutex);
868 Вызывает rtmpmodule_broadcaster_stop(Ctx.BroadcasterModule)
```

<a id="sym-1431145"></a>

## FIbmLiveStreaming::OnStreamBandwidthChangedImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 872 · function

```
void FIbmLiveStreaming::OnStreamBandwidthChangedImpl(RTMPModuleBroadcaster * Module,uint32 Bandwidth,bool bQueueWasEmpty)
```

AST · строки 872–983

```
874 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "%ls", __FUNCTIONW__)
875 Вызывает check(State == EState::Connected)
878 Если (Bandwidth <= Config.AudioBitrate)
880   Вызывает UE_LOGF(IbmLiveStreaming, Warning, "low traffic detected (%.3f Mbps), have debugger been stopped on breakpoint?", Bandwidth / 10000000.0)
881   Завершает вызов без значения
884 Объявляет — uint32 VideoBandwidth = Bandwidth - Config.AudioBitrate;
889 Объявляет — TRefCountPtr<IMFMediaType> VideoOutputType;
890 Объявляет — uint32 CurrentBitrate, CurrentFramerate, CurrentFramerateDenominator;
891 Вызывает verify(FGameplayMediaEncoder::Get()->GetVideoOutputType(VideoOutputType))
892 Вызывает verify(SUCCEEDED(MFGetAttributeRatio(VideoOutputType, MF_MT_FRAME_RATE, &CurrentFramerate, &CurrentFramerateDenominator)))
893 Вызывает verify(SUCCEEDED(VideoOutputType->GetUINT32(MF_MT_AVG_BITRATE, &CurrentBitrate)))
907 Объявляет — const double BitrateProximityTolerance = CVarLiveStreamingBitrateProximityTolerance.GetValueOnAnyThread();
909 Объявляет — uint32 NewVideoBitrate = 0;
910 Объявляет — uint32 NewVideoFramerate = 0;
916 Если (!bQueueWasEmpty)
918   Записывает в NewVideoBitrate значение static_cast<uint32>(VideoBandwidth * CVarLiveStreamingSpaceToEmptyQueue.GetValueOnAnyThread())
920 Иначе
920   Если (CurrentBitrate < VideoBandwidth * BitrateProximityTolerance)
925     Записывает в NewVideoBitrate значение FMath::Max(static_cast<uint32>(CurrentBitrate * CVarLiveStreamingNonCongestedBitrateIncrease.GetValueOnAnyThread()), VideoBandwidth)
933 Объявляет — const uint32 BitrateThresholdToSwitchFPS = static_cast<uint32>(CVarLiveStreamingBitrateThresholdToSwitchFPS.GetValueOnAnyThread() * 1000 * 1000);
935 Объявляет — const uint32 BitrateThresholdDown = static_cast<uint32>(BitrateThresholdToSwitchFPS * BitrateProximityTolerance);
936 Объявляет — const uint32 BitrateThresholdUp = static_cast<uint32>(BitrateThresholdToSwitchFPS / BitrateProximityTolerance);
938 Объявляет — const uint32 DownscaledFPS = static_cast<uint32>(CVarLiveStreamingDownscaledFPS.GetValueOnAnyThread());
940 Если (NewVideoBitrate != 0)
942   Если (CurrentFramerate > DownscaledFPS && NewVideoBitrate < BitrateThresholdDown && NewVideoBitrate < CurrentBitrate)
945     Записывает в NewVideoFramerate значение DownscaledFPS
947   Иначе
947     Если (CurrentFramerate < HardcodedVideoFPS && NewVideoBitrate > BitrateThresholdUp)
949       Записывает в NewVideoFramerate значение HardcodedVideoFPS
960 Если (NewVideoBitrate == 0 && NewVideoFramerate == 0 && bQueueWasEmpty && CurrentFramerate < HardcodedVideoFPS && CurrentBitrate > VideoBandwidth * BitrateProximityTolerance)
964   Записывает в NewVideoFramerate значение HardcodedVideoFPS
965   Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "framerate control special case: switching to %dFPS", NewVideoFramerate)
968 Если (NewVideoBitrate)
970   Вызывает FGameplayMediaEncoder::Get()->SetVideoBitrate(NewVideoBitrate)
973 Если (NewVideoFramerate)
975   Вызывает FGameplayMediaEncoder::Get()->SetVideoFramerate(NewVideoFramerate)
978 Вызывает UE_LOGF(IbmLiveStreaming, Verbose, "reported b/w %.3f Mbps, video b/w %.3f, queue empty %d, configured bitrate %.3f, new bitrate %.3f, configured %dFPS, new %dFPS", Bandwidth / 1000000.0, VideoBandwidth / 1000000.0, bQueueWasEmpty, CurrentBitrate / 1000000.0, NewVideoBitrate ? NewVideoBitrate / 1000000.0 : -1.0, CurrentFramerate, NewVideoFramerate ? NewVideoFramerate : -1)
```

<a id="sym-1431146"></a>

## FIbmLiveStreaming::OnConnectionError

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 985 · function

```
void FIbmLiveStreaming::OnConnectionError(RTMPModuleConnect * Module,RTMPEvent Evt,void * RejectInfoObj)
```

AST · строки 985–988

```
987 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnConnectionErrorImpl(Module, Evt, RejectInfoObj)
```

<a id="sym-1431147"></a>

## FIbmLiveStreaming::OnConnectionSuccess

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 989 · function

```
void FIbmLiveStreaming::OnConnectionSuccess(RTMPModuleConnect * Module)
```

AST · строки 989–992

```
991 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnConnectionSuccessImpl(Module)
```

<a id="sym-1431148"></a>

## FIbmLiveStreaming::OnStreamPublished

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 994 · function

```
void FIbmLiveStreaming::OnStreamPublished(RTMPModuleBroadcaster * Module)
```

AST · строки 994–997

```
996 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnStreamPublishedImpl(Module)
```

<a id="sym-1431149"></a>

## FIbmLiveStreaming::OnStreamDeleted

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 999 · function

```
void FIbmLiveStreaming::OnStreamDeleted(RTMPModuleBroadcaster * Module)
```

AST · строки 999–1002

```
1001 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnStreamDeletedImpl(Module)
```

<a id="sym-1431150"></a>

## FIbmLiveStreaming::OnStreamError

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 1004 · function

```
void FIbmLiveStreaming::OnStreamError(RTMPModuleBroadcaster * Module)
```

AST · строки 1004–1007

```
1006 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnStreamErrorImpl(Module)
```

<a id="sym-1431151"></a>

## FIbmLiveStreaming::OnStopPublish

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 1009 · function

```
void FIbmLiveStreaming::OnStopPublish(RTMPModuleBroadcaster * Module)
```

AST · строки 1009–1012

```
1011 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnStopPublishImpl(Module)
```

<a id="sym-1431152"></a>

## FIbmLiveStreaming::OnStreamBandwidthChanged

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.cpp, строка 1014 · function

```
void FIbmLiveStreaming::OnStreamBandwidthChanged(RTMPModuleBroadcaster * Module,unsigned long Bandwidth,int32 QueueWasEmpty)
```

AST · строки 1014–1017

```
1016 Вызывает reinterpret_cast<FIbmLiveStreaming*>(Module->customData)->OnStreamBandwidthChangedImpl(Module, Bandwidth, QueueWasEmpty != 0 )
```

<a id="sym-1431153"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 27 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(IbmLiveStreaming,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1431154"></a>

## FIbmLiveStreaming::FIbmLiveStreaming

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 34 · prototype

```
FIbmLiveStreaming::FIbmLiveStreaming()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431115)

<a id="sym-1431155"></a>

## FIbmLiveStreaming::~FIbmLiveStreaming

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 35 · prototype

```
FIbmLiveStreaming::~FIbmLiveStreaming()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431116)

<a id="sym-1431156"></a>

## FIbmLiveStreaming::Get

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 37 · prototype

```
FIbmLiveStreaming * FIbmLiveStreaming::Get()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431117)

<a id="sym-1431157"></a>

## FIbmLiveStreaming::Start

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 42 · prototype

```
bool FIbmLiveStreaming::Start()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431121)

Комментарий исходника

```
Starts streaming, using best guess settings
```

<a id="sym-1431158"></a>

## FIbmLiveStreaming::Start

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 46 · prototype

```
bool FIbmLiveStreaming::Start(const FString & ClientId,const FString & ClientSecret,const FString & Channel,uint32 AudioSampleRate,uint32 AudioNumChannels,uint32 AudioBitrate)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431122)

Комментарий исходника

```
Starts streaming, using explicit settings
```

<a id="sym-1431159"></a>

## FIbmLiveStreaming::Stop

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 50 · prototype

```
void FIbmLiveStreaming::Stop()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431127)

Комментарий исходника

```
Stops streaming
```

<a id="sym-1431160"></a>

## FIbmLiveStreaming::StartCmd

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 52 · function

```
void FIbmLiveStreaming::StartCmd()
```

AST · строки 52–56

```
55 Вызывает Get()->Start()
```

<a id="sym-1431161"></a>

## FIbmLiveStreaming::StopCmd

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 58 · function

```
void FIbmLiveStreaming::StopCmd()
```

AST · строки 58–64

```
60 Если (Singleton)
62   Вызывает Singleton->Stop()
```

<a id="sym-1431162"></a>

## FIbmLiveStreaming::FFormData::FFormData

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 96 · prototype

```
FIbmLiveStreaming::FFormData::FFormData()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431111)

<a id="sym-1431163"></a>

## FIbmLiveStreaming::FFormData::AddField

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 97 · prototype

```
void FIbmLiveStreaming::FFormData::AddField(const FString & Name,const FString & Value)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431112)

<a id="sym-1431164"></a>

## FIbmLiveStreaming::FFormData::CreateHttpPostRequest

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 101 · function

```
TSharedRef<IHttpRequest> FIbmLiveStreaming::FFormData::CreateHttpPostRequest(const FString & URL,T1 && TargetObj,T2 && TargetObjHandler)
```

AST · строки 101–106

```
103 Объявляет — auto HttpRequest = CreateHttpPostRequestImpl(URL);
104 Вызывает HttpRequest->OnProcessRequestComplete().BindRaw(std::forward<T1>(TargetObj), std::forward<T2>(TargetObjHandler))
105 Возвращает HttpRequest
```

<a id="sym-1431165"></a>

## FIbmLiveStreaming::FFormData::FStringToUint8

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 109 · prototype

```
TArray<uint8> FIbmLiveStreaming::FFormData::FStringToUint8(const FString & InString)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431113)

<a id="sym-1431166"></a>

## FIbmLiveStreaming::FFormData::CreateHttpPostRequestImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 116 · prototype

```
TSharedRef<IHttpRequest> FIbmLiveStreaming::FFormData::CreateHttpPostRequestImpl(const FString & URL)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431114)

<a id="sym-1431167"></a>

## FIbmLiveStreaming::OnMediaSample

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 120 · prototype

```
void FIbmLiveStreaming::OnMediaSample(const FGameplayMediaEncoderSample & Sample)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431137)

Комментарий исходника

```
IGameplayMediaEncoderListener interface
```

<a id="sym-1431168"></a>

## FIbmLiveStreaming::OnProcessRequestComplete

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 128 · prototype

```
void FIbmLiveStreaming::OnProcessRequestComplete(FHttpRequestPtr SourceHttpRequest,FHttpResponsePtr HttpResponse,bool bSucceeded)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431125)

Комментарий исходника

```
Callback from HTTP library when a request has completed
@param HttpRequest The request object
@param HttpResponse The response from the server
@param bSucceeded Whether a response was successfully received
```

<a id="sym-1431169"></a>

## FIbmLiveStreaming::GetJsonField

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 130 · prototype

```
bool FIbmLiveStreaming::GetJsonField(const TSharedPtr<FJsonObject> & JsonObject,const FString & FieldName,FString & DestStr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431123)

<a id="sym-1431170"></a>

## FIbmLiveStreaming::GetJsonField

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 131 · prototype

```
bool FIbmLiveStreaming::GetJsonField(const TSharedPtr<FJsonObject> & JsonObject,const FString & FieldName,const TSharedPtr<FJsonObject> * & DestObj)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431124)

<a id="sym-1431171"></a>

## FIbmLiveStreaming::Connect

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 133 · prototype

```
void FIbmLiveStreaming::Connect()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431126)

<a id="sym-1431172"></a>

## FIbmLiveStreaming::FinishStopOnGameThread

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 137 · prototype

```
void FIbmLiveStreaming::FinishStopOnGameThread()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431128)

Комментарий исходника

```
Called to finalize a previous call to `Stop()`.  This is called once
the IBM library tells us the stream stopped and was deleted
```

<a id="sym-1431173"></a>

## FIbmLiveStreaming::StopFromSocketThread

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 138 · prototype

```
void FIbmLiveStreaming::StopFromSocketThread()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431138)

<a id="sym-1431174"></a>

## FIbmLiveStreaming::OnConnectionError

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 143 · prototype

```
void FIbmLiveStreaming::OnConnectionError(RTMPModuleConnect * Module,RTMPEvent Evt,void * RejectInfoObj)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431146)

Комментарий исходника

```

Callbacks for IBM RTMP C Ingest
```

<a id="sym-1431175"></a>

## FIbmLiveStreaming::OnConnectionSuccess

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 144 · prototype

```
void FIbmLiveStreaming::OnConnectionSuccess(RTMPModuleConnect * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431147)

<a id="sym-1431176"></a>

## FIbmLiveStreaming::OnStreamPublished

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 145 · prototype

```
void FIbmLiveStreaming::OnStreamPublished(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431148)

<a id="sym-1431177"></a>

## FIbmLiveStreaming::OnStreamDeleted

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 146 · prototype

```
void FIbmLiveStreaming::OnStreamDeleted(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431149)

<a id="sym-1431178"></a>

## FIbmLiveStreaming::OnStreamError

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 147 · prototype

```
void FIbmLiveStreaming::OnStreamError(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431150)

<a id="sym-1431179"></a>

## FIbmLiveStreaming::OnStopPublish

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 148 · prototype

```
void FIbmLiveStreaming::OnStopPublish(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431151)

<a id="sym-1431180"></a>

## FIbmLiveStreaming::OnStreamBandwidthChanged

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 149 · prototype

```
void FIbmLiveStreaming::OnStreamBandwidthChanged(RTMPModuleBroadcaster * Module,unsigned long Bandwidth,int32 QueueWasEmpty)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431152)

<a id="sym-1431181"></a>

## FIbmLiveStreaming::OnConnectionErrorImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 150 · prototype

```
void FIbmLiveStreaming::OnConnectionErrorImpl(RTMPModuleConnect * Module,RTMPEvent Evt,void * RejectInfoObj)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431139)

<a id="sym-1431182"></a>

## FIbmLiveStreaming::OnConnectionSuccessImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 151 · prototype

```
void FIbmLiveStreaming::OnConnectionSuccessImpl(RTMPModuleConnect * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431140)

<a id="sym-1431183"></a>

## FIbmLiveStreaming::OnStreamPublishedImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 152 · prototype

```
void FIbmLiveStreaming::OnStreamPublishedImpl(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431141)

<a id="sym-1431184"></a>

## FIbmLiveStreaming::OnStreamDeletedImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 153 · prototype

```
void FIbmLiveStreaming::OnStreamDeletedImpl(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431142)

<a id="sym-1431185"></a>

## FIbmLiveStreaming::OnStreamErrorImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 154 · prototype

```
void FIbmLiveStreaming::OnStreamErrorImpl(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431143)

<a id="sym-1431186"></a>

## FIbmLiveStreaming::OnStopPublishImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 155 · prototype

```
void FIbmLiveStreaming::OnStopPublishImpl(RTMPModuleBroadcaster * Module)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431144)

<a id="sym-1431187"></a>

## FIbmLiveStreaming::OnStreamBandwidthChangedImpl

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 156 · prototype

```
void FIbmLiveStreaming::OnStreamBandwidthChangedImpl(RTMPModuleBroadcaster * Module,uint32 Bandwidth,bool bQueueWasEmpty)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431145)

<a id="sym-1431188"></a>

## FIbmLiveStreaming::GetAvccHeader

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 158 · prototype

```
RawData * FIbmLiveStreaming::GetAvccHeader(const TArrayView<uint8> & DataView,const uint8 ** OutPpsEnd)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431132)

<a id="sym-1431189"></a>

## FIbmLiveStreaming::GetVideoPacket

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 159 · prototype

```
RawData * FIbmLiveStreaming::GetVideoPacket(const TArrayView<uint8> & Data,bool bVideoKeyframe,const uint8 * DataBegin)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431133)

<a id="sym-1431190"></a>

## FIbmLiveStreaming::InjectVideo

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 161 · prototype

```
void FIbmLiveStreaming::InjectVideo(uint32 TimestampMs,const TArrayView<uint8> & DataView,bool bIsKeyFrame)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431135)

<a id="sym-1431191"></a>

## FIbmLiveStreaming::InjectAudio

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 162 · prototype

```
void FIbmLiveStreaming::InjectAudio(uint32 TimestampMs,const TArrayView<uint8> & DataView)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431136)

<a id="sym-1431192"></a>

## FIbmLiveStreaming::Bytes

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 165 · function

```
const uint8 * FIbmLiveStreaming::Bytes(T & t)
```

AST · строки 165–168

```
167 Возвращает reinterpret_cast<const uint8*>(&t)
```

<a id="sym-1431193"></a>

## FIbmLiveStreaming::CustomLogMsg

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 171 · prototype

```
void FIbmLiveStreaming::CustomLogMsg(const char * Msg)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431118)

Комментарий исходника

```
Custom log function for the IBM librayr
```

<a id="sym-1431194"></a>

## FIbmLiveStreaming::CheckState

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 174 · prototype

```
bool FIbmLiveStreaming::CheckState(const wchar_t * FuncName,EState ExpectedState)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431119)

Комментарий исходника

```
Utility functions to log an error if we are in the wrong state
```

<a id="sym-1431195"></a>

## FIbmLiveStreaming::CheckState

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 175 · prototype

```
bool FIbmLiveStreaming::CheckState(const wchar_t * FuncName,EState ExpectedStateMin,EState ExpectedStateMax)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431120)

<a id="sym-1431196"></a>

## FIbmLiveStreaming::QueueFrame

Source/Runtime/GameplayMediaEncoder/Private/IbmLiveStreaming.h, строка 208 · prototype

```
void FIbmLiveStreaming::QueueFrame(RTMPContentType FrameType,RawData * Pkt,uint32 TimestampMs)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431134)

Комментарий исходника

```
Helper function that locks Ctx and make the IBM call
```

<a id="sym-1431197"></a>

## IGameplayMediaEncoderListener::OnMediaSample

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void IGameplayMediaEncoderListener::OnMediaSample(const AVEncoder::FMediaPacket & Sample)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1431198"></a>

## FGameplayMediaEncoder::Get

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 50 · prototype

```
FGameplayMediaEncoder * FGameplayMediaEncoder::Get()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431073)

Комментарий исходника

```
Get the singleton
```

<a id="sym-1431199"></a>

## FGameplayMediaEncoder::~FGameplayMediaEncoder

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 52 · prototype

```
FGameplayMediaEncoder::~FGameplayMediaEncoder()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431075)

<a id="sym-1431200"></a>

## FGameplayMediaEncoder::RegisterListener

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 54 · prototype

```
bool FGameplayMediaEncoder::RegisterListener(IGameplayMediaEncoderListener * Listener)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431076)

<a id="sym-1431201"></a>

## FGameplayMediaEncoder::UnregisterListener

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 55 · prototype

```
void FGameplayMediaEncoder::UnregisterListener(IGameplayMediaEncoderListener * Listener)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431077)

<a id="sym-1431202"></a>

## FGameplayMediaEncoder::SetVideoBitrate

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 57 · prototype

```
void FGameplayMediaEncoder::SetVideoBitrate(uint32 Bitrate)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431094)

<a id="sym-1431203"></a>

## FGameplayMediaEncoder::SetVideoFramerate

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 58 · prototype

```
void FGameplayMediaEncoder::SetVideoFramerate(uint32 Framerate)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431095)

<a id="sym-1431204"></a>

## FGameplayMediaEncoder::Initialize

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 66 · prototype

```
bool FGameplayMediaEncoder::Initialize()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431078)

<a id="sym-1431205"></a>

## FGameplayMediaEncoder::Shutdown

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 67 · prototype

```
void FGameplayMediaEncoder::Shutdown()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431083)

<a id="sym-1431206"></a>

## FGameplayMediaEncoder::Start

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 68 · prototype

```
bool FGameplayMediaEncoder::Start()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431080)

<a id="sym-1431207"></a>

## FGameplayMediaEncoder::Stop

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 69 · prototype

```
void FGameplayMediaEncoder::Stop()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431081)

<a id="sym-1431208"></a>

## FGameplayMediaEncoder::InitializeCmd

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 71 · function

```
void FGameplayMediaEncoder::InitializeCmd()
```

AST · строки 71–75

```
74 Вызывает Get()->Initialize()
```

<a id="sym-1431209"></a>

## FGameplayMediaEncoder::ShutdownCmd

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 77 · function

```
void FGameplayMediaEncoder::ShutdownCmd()
```

AST · строки 77–81

```
80 Вызывает Get()->Shutdown()
```

<a id="sym-1431210"></a>

## FGameplayMediaEncoder::StartCmd

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 83 · function

```
void FGameplayMediaEncoder::StartCmd()
```

AST · строки 83–87

```
86 Вызывает Get()->Start()
```

<a id="sym-1431211"></a>

## FGameplayMediaEncoder::StopCmd

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 89 · function

```
void FGameplayMediaEncoder::StopCmd()
```

AST · строки 89–93

```
92 Вызывает Get()->Stop()
```

<a id="sym-1431212"></a>

## FGameplayMediaEncoder::GetAudioConfig

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 96 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS AVEncoder::FAudioConfig FGameplayMediaEncoder::GetAudioConfig() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431082)

<a id="sym-1431213"></a>

## FGameplayMediaEncoder::GetVideoConfig

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 97 · function

```
AVEncoder::FVideoConfig FGameplayMediaEncoder::GetVideoConfig() const
```

AST · строки 97–97

```
97 Возвращает VideoConfig
```

<a id="sym-1431214"></a>

## FGameplayMediaEncoder::FGameplayMediaEncoder

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 105 · prototype

```
FGameplayMediaEncoder::FGameplayMediaEncoder()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431074)

Комментарий исходника

```
Private to control how our single instance is created
```

<a id="sym-1431215"></a>

## FGameplayMediaEncoder::GetMediaTimestamp

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 108 · prototype

```
FTimespan FGameplayMediaEncoder::GetMediaTimestamp() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431084)

Комментарий исходника

```
Returns how long it has been recording for.
```

<a id="sym-1431216"></a>

## FGameplayMediaEncoder::OnFrameBufferReady

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 111 · prototype

```
void FGameplayMediaEncoder::OnFrameBufferReady(SWindow & SlateWindow,ISlateViewportProvider & ViewportProvider)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431087)

Комментарий исходника

```
Back buffer capture
```

<a id="sym-1431217"></a>

## FGameplayMediaEncoder::GetListenerName

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 114 · prototype

```
const FString & FGameplayMediaEncoder::GetListenerName() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431085)

Комментарий исходника

```
ISubmixBufferListener interface
```

<a id="sym-1431218"></a>

## FGameplayMediaEncoder::OnNewSubmixBuffer

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 115 · prototype

```
void FGameplayMediaEncoder::OnNewSubmixBuffer(const USoundSubmix * OwningSubmix,float * AudioData,int32 NumSamples,int32 NumChannels,const int32 SampleRate,double AudioClock)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431086)

<a id="sym-1431219"></a>

## FGameplayMediaEncoder::ProcessAudioFrame

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 117 · prototype

```
void FGameplayMediaEncoder::ProcessAudioFrame(const float * AudioData,int32 NumSamples,int32 NumChannels,int32 SampleRate)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431089)

<a id="sym-1431220"></a>

## FGameplayMediaEncoder::ProcessVideoFrame

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 118 · prototype

```
void FGameplayMediaEncoder::ProcessVideoFrame(const FTextureRHIRef & FrameBuffer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431090)

<a id="sym-1431221"></a>

## FGameplayMediaEncoder::UpdateVideoConfig

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 120 · prototype

```
void FGameplayMediaEncoder::UpdateVideoConfig()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431096)

<a id="sym-1431222"></a>

## FGameplayMediaEncoder::OnEncodedAudioFrame

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 123 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FGameplayMediaEncoder::OnEncodedAudioFrame(const AVEncoder::FMediaPacket & Packet)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431097)

<a id="sym-1431223"></a>

## FGameplayMediaEncoder::OnEncodedVideoFrame

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 124 · prototype

```
void FGameplayMediaEncoder::OnEncodedVideoFrame(uint32 LayerIndex,const TSharedPtr<AVEncoder::FVideoEncoderInputFrame> Frame,const AVEncoder::FCodecPacket & Packet)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431098)

<a id="sym-1431224"></a>

## FGameplayMediaEncoder::ObtainInputFrame

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 126 · prototype

```
TSharedPtr<AVEncoder::FVideoEncoderInputFrame> FGameplayMediaEncoder::ObtainInputFrame()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431091)

<a id="sym-1431225"></a>

## FGameplayMediaEncoder::CopyTexture

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 128 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FGameplayMediaEncoder::CopyTexture(const FTextureRHIRef & SourceTexture,FTextureRHIRef & DestinationTexture) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431099)

<a id="sym-1431226"></a>

## FGameplayMediaEncoder::FloatToPCM16

Source/Runtime/GameplayMediaEncoder/Public/GameplayMediaEncoder.h, строка 130 · prototype

```
void FGameplayMediaEncoder::FloatToPCM16(float const * floatSamples,int32 numSamples,TArray<int16> & out) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431088)

<a id="sym-1431227"></a>

## UBlueprintGameplayTagLibrary::MatchesTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 29 · prototype

```
bool UBlueprintGameplayTagLibrary::MatchesTag(FGameplayTag TagOne,FGameplayTag TagTwo,bool bExactMatch)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431591)

Комментарий исходника

```
Determine if TagOne matches against TagTwo

@param TagOne			Tag to check for match
@param TagTwo			Tag to check match against
@param bExactMatch		If true, the tag has to be exactly present, if false then TagOne will include it's parent tags while matching			

@return True if TagOne matches TagTwo
```

<a id="sym-1431228"></a>

## UBlueprintGameplayTagLibrary::MatchesAnyTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 41 · prototype

```
bool UBlueprintGameplayTagLibrary::MatchesAnyTags(FGameplayTag TagOne,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431592)

Комментарий исходника

```
Determine if TagOne matches against any tag in OtherContainer

@param TagOne			Tag to check for match
@param OtherContainer	Container to check against.
@param bExactMatch		If true, the tag has to be exactly present, if false then TagOne will include it's parent tags while matching

@return True if TagOne matches any tags explicitly present in OtherContainer
```

<a id="sym-1431229"></a>

## UBlueprintGameplayTagLibrary::EqualEqual_GameplayTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 45 · prototype

```
bool UBlueprintGameplayTagLibrary::EqualEqual_GameplayTag(FGameplayTag A,FGameplayTag B)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431593)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1431230"></a>

## UBlueprintGameplayTagLibrary::NotEqual_GameplayTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 49 · prototype

```
bool UBlueprintGameplayTagLibrary::NotEqual_GameplayTag(FGameplayTag A,FGameplayTag B)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431594)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1431231"></a>

## UBlueprintGameplayTagLibrary::IsGameplayTagValid

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 53 · prototype

```
bool UBlueprintGameplayTagLibrary::IsGameplayTagValid(FGameplayTag GameplayTag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431595)

Комментарий исходника

```
Returns true if the passed in gameplay tag is non-null
```

<a id="sym-1431232"></a>

## UBlueprintGameplayTagLibrary::GetTagName

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 57 · prototype

```
FName UBlueprintGameplayTagLibrary::GetTagName(const FGameplayTag & GameplayTag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431596)

Комментарий исходника

```
Returns FName of this tag
```

<a id="sym-1431233"></a>

## UBlueprintGameplayTagLibrary::MakeLiteralGameplayTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 61 · prototype

```
FGameplayTag UBlueprintGameplayTagLibrary::MakeLiteralGameplayTag(FGameplayTag Value)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431597)

Комментарий исходника

```
Creates a literal FGameplayTag
```

<a id="sym-1431234"></a>

## UBlueprintGameplayTagLibrary::GetNumGameplayTagsInContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 71 · prototype

```
int32 UBlueprintGameplayTagLibrary::GetNumGameplayTagsInContainer(const FGameplayTagContainer & TagContainer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431598)

Комментарий исходника

```
Get the number of gameplay tags in the specified container

@param TagContainer	Tag container to get the number of tags from

@return The number of tags in the specified container
```

<a id="sym-1431235"></a>

## UBlueprintGameplayTagLibrary::HasTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 83 · prototype

```
bool UBlueprintGameplayTagLibrary::HasTag(const FGameplayTagContainer & TagContainer,FGameplayTag Tag,bool bExactMatch)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431599)

Комментарий исходника

```
Check if the tag container has the specified tag

@param TagContainer			Container to check for the tag
@param Tag					Tag to check for in the container
@param bExactMatch			If true, the tag has to be exactly present, if false then TagContainer will include it's parent tags while matching			

@return True if the container has the specified tag, false if it does not
```

<a id="sym-1431236"></a>

## UBlueprintGameplayTagLibrary::HasAnyTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 95 · prototype

```
bool UBlueprintGameplayTagLibrary::HasAnyTags(const FGameplayTagContainer & TagContainer,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431600)

Комментарий исходника

```
Check if the specified tag container has ANY of the tags in the other container

@param TagContainer			Container to check if it matches any of the tags in the other container
@param OtherContainer		Container to check against.
@param bExactMatch			If true, the tag has to be exactly present, if false then TagContainer will include it's parent tags while matching			

@return True if the container has ANY of the tags in the other container
```

<a id="sym-1431237"></a>

## UBlueprintGameplayTagLibrary::HasAllTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 107 · prototype

```
bool UBlueprintGameplayTagLibrary::HasAllTags(const FGameplayTagContainer & TagContainer,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431601)

Комментарий исходника

```
Check if the specified tag container has ALL of the tags in the other container

@param TagContainer			Container to check if it matches all of the tags in the other container
@param OtherContainer		Container to check against. If this is empty, the check will succeed
@param bExactMatch			If true, the tag has to be exactly present, if false then TagContainer will include it's parent tags while matching			

@return True if the container has ALL of the tags in the other container
```

<a id="sym-1431238"></a>

## UBlueprintGameplayTagLibrary::Filter

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 118 · prototype

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::Filter(const FGameplayTagContainer & TagContainer,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431602)

Комментарий исходника

```
Returns a filtered version of this container, returns all tags that match against any of the tags in OtherContainer

@param OtherContainer		The Container to filter against
@param bExactMatch			If true, the tag has to be exactly present, if false then TagContainer will include it's parent tags while matching

@return A FGameplayTagContainer containing the filtered tags
```

<a id="sym-1431239"></a>

## UBlueprintGameplayTagLibrary::IsTagQueryEmpty

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 128 · prototype

```
bool UBlueprintGameplayTagLibrary::IsTagQueryEmpty(const FGameplayTagQuery & TagQuery)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431603)

Комментарий исходника

```
Check if the specified tag query is empty

@param TagQuery				Query to check

@return True if the query is empty, false otherwise.
```

<a id="sym-1431240"></a>

## UBlueprintGameplayTagLibrary::DoesContainerMatchTagQuery

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 139 · prototype

```
bool UBlueprintGameplayTagLibrary::DoesContainerMatchTagQuery(const FGameplayTagContainer & TagContainer,const FGameplayTagQuery & TagQuery)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431604)

Комментарий исходника

```
Check if the specified tag container matches the given Tag Query

@param TagContainer			Container to check if it matches all of the tags in the other container
@param TagQuery				Query to match against

@return True if the container matches the query, false otherwise.
```

<a id="sym-1431241"></a>

## UBlueprintGameplayTagLibrary::GetAllActorsOfClassMatchingTagQuery

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 149 · prototype

```
void UBlueprintGameplayTagLibrary::GetAllActorsOfClassMatchingTagQuery(UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,const FGameplayTagQuery & GameplayTagQuery,TArray<AActor * > & OutActors)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431605)

Комментарий исходника

```
Get an array of all actors of a specific class (or subclass of that class) which match the specified gameplay tag query.

@param ActorClass			Class of actors to fetch
@param GameplayTagQuery		Query to match against
```

<a id="sym-1431242"></a>

## UBlueprintGameplayTagLibrary::AddGameplayTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 158 · prototype

```
void UBlueprintGameplayTagLibrary::AddGameplayTag(FGameplayTagContainer & TagContainer,FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431620)

Комментарий исходника

```
Adds a single tag to the passed in tag container

@param InOutTagContainer		The container that will be appended too.
@param Tag					The tag to add to the container
```

<a id="sym-1431243"></a>

## UBlueprintGameplayTagLibrary::RemoveGameplayTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 167 · prototype

```
bool UBlueprintGameplayTagLibrary::RemoveGameplayTag(FGameplayTagContainer & TagContainer,FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431621)

Комментарий исходника

```
Remove a single tag from the passed in tag container, returns true if found

@param InOutTagContainer		The container that will be appended too.
@param Tag					The tag to add to the container
```

<a id="sym-1431244"></a>

## UBlueprintGameplayTagLibrary::AppendGameplayTagContainers

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 176 · prototype

```
void UBlueprintGameplayTagLibrary::AppendGameplayTagContainers(FGameplayTagContainer & InOutTagContainer,const FGameplayTagContainer & InTagContainer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431619)

Комментарий исходника

```
Appends all tags in the InTagContainer to InOutTagContainer

@param InOutTagContainer		The container that will be appended too.
@param InTagContainer		The container to append.
```

<a id="sym-1431245"></a>

## UBlueprintGameplayTagLibrary::EqualEqual_GameplayTagContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 180 · prototype

```
bool UBlueprintGameplayTagLibrary::EqualEqual_GameplayTagContainer(const FGameplayTagContainer & A,const FGameplayTagContainer & B)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431606)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-1431246"></a>

## UBlueprintGameplayTagLibrary::NotEqual_GameplayTagContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 184 · prototype

```
bool UBlueprintGameplayTagLibrary::NotEqual_GameplayTagContainer(const FGameplayTagContainer & A,const FGameplayTagContainer & B)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431607)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-1431247"></a>

## UBlueprintGameplayTagLibrary::MakeLiteralGameplayTagContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 188 · prototype

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::MakeLiteralGameplayTagContainer(FGameplayTagContainer Value)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431608)

Комментарий исходника

```
Creates a literal FGameplayTagContainer
```

<a id="sym-1431248"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromArray

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 192 · prototype

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromArray(const TArray<FGameplayTag> & GameplayTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431609)

Комментарий исходника

```
Creates a FGameplayTagContainer from the array of passed in tags
```

<a id="sym-1431249"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 196 · prototype

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromTag(FGameplayTag SingleTag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431610)

Комментарий исходника

```
Creates a FGameplayTagContainer containing a single tag
```

<a id="sym-1431250"></a>

## UBlueprintGameplayTagLibrary::BreakGameplayTagContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 200 · prototype

```
void UBlueprintGameplayTagLibrary::BreakGameplayTagContainer(const FGameplayTagContainer & GameplayTagContainer,TArray<FGameplayTag> & GameplayTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431611)

Комментарий исходника

```
Breaks tag container into explicit array of tags
```

<a id="sym-1431251"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 210 · prototype

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery(FGameplayTagQuery TagQuery)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431612)

Комментарий исходника

```
Creates a literal FGameplayTagQuery

@param	TagQuery	value to set the FGameplayTagQuery to

@return	The literal FGameplayTagQuery
```

<a id="sym-1431252"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAnyTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 220 · prototype

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAnyTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431613)

Комментарий исходника

```
Creates a literal FGameplayTagQuery with a prepopulated AnyTagsMatch expression

@param	InTags	value to set the FGameplayTagQuery expression

@return	The literal FGameplayTagQuery
```

<a id="sym-1431253"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAllTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 230 · prototype

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAllTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431614)

Комментарий исходника

```
Creates a literal FGameplayTagQuery with a prepopulated AllTagsMatch expression

@param	InTags	value to set the FGameplayTagQuery expression

@return	The literal FGameplayTagQuery
```

<a id="sym-1431254"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchNoTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 240 · prototype

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchNoTags(const FGameplayTagContainer & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431615)

Комментарий исходника

```
Creates a literal FGameplayTagQuery with a prepopulated NoTagsMatch expression

@param	InTags	value to set the FGameplayTagQuery expression

@return	The literal FGameplayTagQuery
```

<a id="sym-1431255"></a>

## UBlueprintGameplayTagLibrary::HasAllMatchingGameplayTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 251 · prototype

```
bool UBlueprintGameplayTagLibrary::HasAllMatchingGameplayTags(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface,const FGameplayTagContainer & OtherContainer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431616)

Комментарий исходника

```
Check Gameplay tags in the interface has all of the specified tags in the tag container (expands to include parents of asset tags)

@param TagContainerInterface		An Interface to a tag container
@param OtherContainer			A Tag Container

@return True if the tagcontainer in the interface has all the tags inside the container.
```

<a id="sym-1431256"></a>

## UBlueprintGameplayTagLibrary::HasAnyMatchingGameplayTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 262 · prototype

```
bool UBlueprintGameplayTagLibrary::HasAnyMatchingGameplayTags(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface,const FGameplayTagContainer & OtherContainer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431618)

Комментарий исходника

```
Check Gameplay tags in the interface has ANY of the specified tags in the tag container (expands to include parents of asset tags)

@param TagContainerInterface		An Interface to a tag container
@param OtherContainer			A Tag Container

@return True if the tagcontainer in the interface has ANY of the tags inside the container.
```

<a id="sym-1431257"></a>

## UBlueprintGameplayTagLibrary::DoesTagAssetInterfaceHaveTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 273 · prototype

```
bool UBlueprintGameplayTagLibrary::DoesTagAssetInterfaceHaveTag(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface,FGameplayTag Tag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431617)

Комментарий исходника

```
Check if the specified tag container has the specified tag, using the specified tag matching types

@param TagContainerInterface		An Interface to a tag container
@param Tag						Tag to check for in the container

@return True if the container has the specified tag, false if it does not
```

<a id="sym-1431258"></a>

## UBlueprintGameplayTagLibrary::NotEqual_TagTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 277 · prototype

```
bool UBlueprintGameplayTagLibrary::NotEqual_TagTag(FGameplayTag A,FString B)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431622)

Комментарий исходника

```
Checks if a gameplay tag's name and a string are not equal to one another
```

<a id="sym-1431259"></a>

## UBlueprintGameplayTagLibrary::NotEqual_TagContainerTagContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 281 · prototype

```
bool UBlueprintGameplayTagLibrary::NotEqual_TagContainerTagContainer(FGameplayTagContainer A,FString B)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431623)

Комментарий исходника

```
Checks if a gameplay tag containers's name and a string are not equal to one another
```

<a id="sym-1431260"></a>

## UBlueprintGameplayTagLibrary::GetOwnedGameplayTags

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 285 · prototype

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::GetOwnedGameplayTags(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431624)

Комментарий исходника

```
@return the tags currently owned by the TagContainerInterface object
```

<a id="sym-1431261"></a>

## UBlueprintGameplayTagLibrary::Conv_ObjectToGameplayTagAssetInterface

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 289 · prototype

```
TScriptInterface<IGameplayTagAssetInterface> UBlueprintGameplayTagLibrary::Conv_ObjectToGameplayTagAssetInterface(UObject * InObject)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431625)

Комментарий исходника

```
Converts a UObject to a GameplayTagAssetInterface. This specialty Autocast function exists so we can auto-convert the GameplayTagAssetInterface member functions to static Blueprint functions using redirects.
```

<a id="sym-1431262"></a>

## UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTagContainer

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 297 · prototype

```
FString UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTagContainer(const FGameplayTagContainer & TagContainer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431626)

Комментарий исходника

```
Returns an FString listing all of the gameplay tags in the tag container for debugging purposes.

@param TagContainer	The tag container to get the debug string from.
```

<a id="sym-1431263"></a>

## UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTag

Source/Runtime/GameplayTags/Classes/BlueprintGameplayTagLibrary.h, строка 305 · prototype

```
FString UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTag(FGameplayTag GameplayTag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431627)

Комментарий исходника

```
Returns an FString representation of a gameplay tag for debugging purposes.

@param GameplayTag	The tag to get the debug string from.
```

<a id="sym-1431264"></a>

## IGameplayTagAssetInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/GameplayTags/Classes/GameplayTagAssetInterface.h, строка 21 · prototype

```
IGameplayTagAssetInterface::GENERATED_IINTERFACE_BODY()
```

[Одноимённые определения макроса](macros.md#macro-575)

<a id="sym-1431265"></a>

## IGameplayTagAssetInterface::HasMatchingGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagAssetInterface.h, строка 38 · prototype

```
bool IGameplayTagAssetInterface::HasMatchingGameplayTag(FGameplayTag TagToCheck) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431629)

Комментарий исходника

```
Check if the asset has a gameplay tag that matches against the specified tag (expands to include parents of asset tags)

@param TagToCheck	Tag to check for a match

@return True if the asset has a gameplay tag that matches, false if not
```

<a id="sym-1431266"></a>

## IGameplayTagAssetInterface::HasAllMatchingGameplayTags

Source/Runtime/GameplayTags/Classes/GameplayTagAssetInterface.h, строка 48 · prototype

```
bool IGameplayTagAssetInterface::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431630)

Комментарий исходника

```
Check if the asset has gameplay tags that matches against all of the specified tags (expands to include parents of asset tags)

@param TagContainer			Tag container to check for a match

@return True if the asset has matches all of the gameplay tags, will be true if container is empty
```

<a id="sym-1431267"></a>

## IGameplayTagAssetInterface::HasAnyMatchingGameplayTags

Source/Runtime/GameplayTags/Classes/GameplayTagAssetInterface.h, строка 58 · prototype

```
bool IGameplayTagAssetInterface::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431631)

Комментарий исходника

```
Check if the asset has gameplay tags that matches against any of the specified tags (expands to include parents of asset tags)

@param TagContainer			Tag container to check for a match

@return True if the asset has matches any of the gameplay tags, will be false if container is empty
```

<a id="sym-1431268"></a>

## IGameplayTagAssetInterface::BP_GetOwnedGameplayTags

Source/Runtime/GameplayTags/Classes/GameplayTagAssetInterface.h, строка 66 · prototype

```
FGameplayTagContainer IGameplayTagAssetInterface::BP_GetOwnedGameplayTags() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431632)

Комментарий исходника

```
Gets the owned gameplay tags for the asset.  Exposed to allow redirects of existing GetOwnedGameplayTags calls.  In Blueprints, new nodes will use BlueprintGameplayTagLibrary's version.
```

<a id="sym-1431269"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogGameplayTags,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1431270"></a>

## FGameplayTag::FGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 46 · function

```
GENERATED_USTRUCT_BODY () FGameplayTag::FGameplayTag()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-1431271"></a>

## FGameplayTag::RequestGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 57 · prototype

```
FGameplayTag FGameplayTag::RequestGameplayTag(const FName & TagName,bool ErrorIfNotFound=true)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431695)

Комментарий исходника

```
Gets the FGameplayTag that corresponds to the TagName

@param TagName The Name of the tag to search for
@param ErrorIfNotfound: ensure() that tag exists.
@return Will return the corresponding FGameplayTag or an empty one if not found.
```

<a id="sym-1431272"></a>

## FGameplayTag::IsValidGameplayTagString

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 66 · prototype

```
bool FGameplayTag::IsValidGameplayTagString(const FString & TagString,FText * OutError=nullptr,FString * OutFixedString=nullptr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431696)

Комментарий исходника

```
Returns true if this is a valid gameplay tag string (foo.bar.baz). If false, it will fill 
@param TagString String to check for validity
@param OutError If non-null and string invalid, will fill in with an error message
@param OutFixedString If non-null and string invalid, will attempt to fix. Will be empty if no fix is possible
@return True if this can be added to the tag dictionary, false if there's a syntax error
```

<a id="sym-1431273"></a>

## FGameplayTag::operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 69 · function

```
bool FGameplayTag::operator ==(FGameplayTag const & Other) const
```

Результат определяет оператор == для левого операнда TagName и правого операнда Other.TagName.

AST · строки 69–72

```
71 Возвращает TagName == Other.TagName
```

<a id="sym-1431274"></a>

## FGameplayTag::operator !=

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 74 · function

```
bool FGameplayTag::operator !=(FGameplayTag const & Other) const
```

Результат определяет оператор != для левого операнда TagName и правого операнда Other.TagName.

AST · строки 74–77

```
76 Возвращает TagName != Other.TagName
```

<a id="sym-1431275"></a>

## FGameplayTag::operator <

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 79 · function

```
bool FGameplayTag::operator <(FGameplayTag const & Other) const
```

AST · строки 79–82

```
81 Возвращает UE::ComparisonUtility::CompareWithNumericSuffix(TagName, Other.TagName) < 0
```

<a id="sym-1431276"></a>

## FGameplayTag::MatchesTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 91 · prototype

```
bool FGameplayTag::MatchesTag(const FGameplayTag & TagToCheck) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431700)

Комментарий исходника

```
Determine if this tag matches TagToCheck, expanding out parent tags
"A.1".MatchesTag("A") will return True, "A".MatchesTag("A.1") will return False
If TagToCheck is not Valid it will always return False

@return True if this tag matches TagToCheck
```

<a id="sym-1431277"></a>

## FGameplayTag::MatchesTagExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 100 · function

```
bool FGameplayTag::MatchesTagExact(const FGameplayTag & TagToCheck) const
```

AST · строки 100–108

```
102 Если (!TagToCheck.IsValid())
104   Возвращает false
107 Возвращает TagName == TagToCheck.TagName
```

<a id="sym-1431278"></a>

## FGameplayTag::MatchesTagDepth

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 117 · prototype

```
int32 FGameplayTag::MatchesTagDepth(const FGameplayTag & TagToCheck) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431702)

Комментарий исходника

```
Check to see how closely two FGameplayTags match. Higher values indicate more matching terms in the tags.

@param TagToCheck	Tag to match against

@return The depth of the match, higher means they are closer to an exact match
```

<a id="sym-1431279"></a>

## FGameplayTag::MatchesAny

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 126 · prototype

```
bool FGameplayTag::MatchesAny(const FGameplayTagContainer & ContainerToCheck) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431701)

Комментарий исходника

```
Checks if this tag matches ANY of the tags in the specified container, also checks against our parent tags
"A.1".MatchesAny({"A","B"}) will return True, "A".MatchesAny({"A.1","B"}) will return False
If ContainerToCheck is empty/invalid it will always return False

@return True if this tag matches ANY of the tags of in ContainerToCheck
```

<a id="sym-1431280"></a>

## FGameplayTag::MatchesAnyExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 135 · prototype

```
bool FGameplayTag::MatchesAnyExact(const FGameplayTagContainer & ContainerToCheck) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431352)

Комментарий исходника

```
Checks if this tag matches ANY of the tags in the specified container, only allowing exact matches
"A.1".MatchesAny({"A","B"}) will return False
If ContainerToCheck is empty/invalid it will always return False

@return True if this tag matches ANY of the tags of in ContainerToCheck exactly
```

<a id="sym-1431281"></a>

## FGameplayTag::IsValid

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 138 · function

```
bool FGameplayTag::IsValid() const
```

AST · строки 138–141

```
140 Возвращает (TagName != NAME_None)
```

<a id="sym-1431282"></a>

## FGameplayTag::GetSingleTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 144 · prototype

```
FGameplayTagContainer FGameplayTag::GetSingleTagContainer() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431694)

Комментарий исходника

```
Returns a GameplayTagContainer containing only this tag
```

<a id="sym-1431283"></a>

## FGameplayTag::RequestDirectParent

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 147 · prototype

```
FGameplayTag FGameplayTag::RequestDirectParent() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431705)

Комментарий исходника

```
Returns direct parent GameplayTag of this GameplayTag, calling on x.y will return x
```

<a id="sym-1431284"></a>

## FGameplayTag::GetGameplayTagParents

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 153 · prototype

```
FGameplayTagContainer FGameplayTag::GetGameplayTagParents() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431697)

Комментарий исходника

```
Returns a new tag container that includes this tag and all parent tags as explicitly added tags. 
For example, calling this on x.y.z would return a tag container with x.y.z, x.y, and x
```

<a id="sym-1431285"></a>

## FGameplayTag::ParseParentTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 159 · prototype

```
void FGameplayTag::ParseParentTags(TArray<FGameplayTag> & UniqueParentTags) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431698)

Комментарий исходника

```
Parses the tag name and fills in UniqueParentTags with raw parent tags, without validating with the tag manager.
For example, calling this on x.y.z would add x.y and x to UniqueParentTags if they were not already in the array
```

<a id="sym-1431286"></a>

## FGameplayTag::GetTagLeafName

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 165 · prototype

```
FName FGameplayTag::GetTagLeafName() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431699)

Комментарий исходника

```
Parses the tag name and returns the name of the leaf.
For example, calling this on x.y.z would return the z component.
```

<a id="sym-1431287"></a>

## GetTypeHash

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 168 · function

```
uint32 GetTypeHash(const FGameplayTag & Tag)
```

Возвращает результат GetTypeHash с аргументами Tag.TagName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает GetTypeHash(Tag.TagName)
```

<a id="sym-1431288"></a>

## FGameplayTag::ToString

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 174 · function

```
FString FGameplayTag::ToString() const
```

Возвращает результат TagName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает TagName.ToString()
```

<a id="sym-1431289"></a>

## FGameplayTag::GetTagName

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 180 · function

```
FName FGameplayTag::GetTagName() const
```

AST · строки 180–183

```
182 Возвращает TagName
```

<a id="sym-1431290"></a>

## operator <<

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 185 · function

```
FArchive & operator <<(FArchive & Ar,FGameplayTag & GameplayTag)
```

Границы Ctags · строки 185–188

```
187 Возвращает Ar << GameplayTag.TagName
```

<a id="sym-1431291"></a>

## operator <<

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 190 · function

```
void operator <<(FStructuredArchive::FSlot Slot,FGameplayTag & GameplayTag)
```

AST · строки 190–193

```
192 Операция — Slot << GameplayTag.TagName
```

<a id="sym-1431292"></a>

## FGameplayTag::NetSerialize

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 196 · prototype

```
bool FGameplayTag::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431706)

Комментарий исходника

```
Overridden for fast serialize
```

<a id="sym-1431293"></a>

## FGameplayTag::PostSerialize

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 199 · prototype

```
void FGameplayTag::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431712)

Комментарий исходника

```
Handles fixup and errors. This is only called when not serializing a full FGameplayTagContainer
```

<a id="sym-1431294"></a>

## FGameplayTag::NetSerialize_Packed

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 200 · prototype

```
bool FGameplayTag::NetSerialize_Packed(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431711)

<a id="sym-1431295"></a>

## FGameplayTag::SerializeFromMismatchedTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 203 · prototype

```
bool FGameplayTag::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431704)

Комментарий исходника

```
Used to upgrade a Name property to a GameplayTag struct property
```

<a id="sym-1431296"></a>

## FGameplayTag::FromExportString

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 206 · prototype

```
void FGameplayTag::FromExportString(const FString & ExportString,int32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431714)

Комментарий исходника

```
Sets from a ImportText string, used in asset registry
```

<a id="sym-1431297"></a>

## FGameplayTag::ImportTextItem

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 209 · prototype

```
bool FGameplayTag::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431713)

Комментарий исходника

```
Handles importing tag strings without (TagName=) in it
```

<a id="sym-1431298"></a>

## FGameplayTag::NetSerialize_ForReplayUsingFastReplication

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 216 · prototype

```
bool FGameplayTag::NetSerialize_ForReplayUsingFastReplication(FArchive & Ar,class UPackageMapClient & PackageMapClient)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431708)

<a id="sym-1431299"></a>

## FGameplayTag::FGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 219 · prototype

```
FGameplayTag::FGameplayTag(const FName & InTagName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431703)

Комментарий исходника

```
Intentionally private so only the tag manager can use
```

<a id="sym-1431300"></a>

## FGameplayTagContainer::FGameplayTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 252 · function

```
GENERATED_USTRUCT_BODY () FGameplayTagContainer::FGameplayTagContainer()
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-1431301"></a>

## FGameplayTagContainer::FGameplayTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 256 · function

```
FGameplayTagContainer::FGameplayTagContainer(FGameplayTagContainer const & Other)
```

AST · строки 256–259

```
258 Записывает в *this значение Other
```

<a id="sym-1431302"></a>

## FGameplayTagContainer::FGameplayTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 262 · function

```
FGameplayTagContainer::FGameplayTagContainer(const FGameplayTag & Tag)
```

Передаёт управление AddTag с аргументами Tag. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает AddTag(Tag)
```

<a id="sym-1431303"></a>

## FGameplayTagContainer::FGameplayTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 267 · function

```
FGameplayTagContainer::FGameplayTagContainer(FGameplayTagContainer && Other)
```

AST · строки 267–272

```
268 Инициализирует — : GameplayTags(MoveTemp(Other.GameplayTags)) , ParentTags(MoveTemp(Other.ParentTags))
270 Пустое тело функции.
```

<a id="sym-1431304"></a>

## FGameplayTagContainer::~FGameplayTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 274 · prototype

```
FGameplayTagContainer::~FGameplayTagContainer()
```

Явное объявление · строки 274–274

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1431305"></a>

## FGameplayTagContainer::CreateFromArray

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 278 · function

```
FGameplayTagContainer FGameplayTagContainer::CreateFromArray(const TArray<FGameplayTag,AllocatorType> & SourceTags)
```

AST · строки 278–284

```
280 Объявляет — FGameplayTagContainer Container;
281 Вызывает Container.GameplayTags.Append(SourceTags)
282 Вызывает Container.FillParentTags()
283 Возвращает Container
```

<a id="sym-1431306"></a>

## FGameplayTagContainer::operator =

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 287 · prototype

```
FGameplayTagContainer & FGameplayTagContainer::operator =(FGameplayTagContainer const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431666)

Комментарий исходника

```
Assignment/Equality operators
```

<a id="sym-1431307"></a>

## FGameplayTagContainer::operator =

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 288 · prototype

```
FGameplayTagContainer & FGameplayTagContainer::operator =(FGameplayTagContainer && Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431667)

<a id="sym-1431308"></a>

## FGameplayTagContainer::operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 289 · prototype

```
bool FGameplayTagContainer::operator ==(FGameplayTagContainer const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431668)

<a id="sym-1431309"></a>

## FGameplayTagContainer::operator !=

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 290 · prototype

```
bool FGameplayTagContainer::operator !=(FGameplayTagContainer const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431669)

<a id="sym-1431310"></a>

## FGameplayTagContainer::HasTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 299 · function

```
bool FGameplayTagContainer::HasTag(const FGameplayTag & TagToCheck) const
```

AST · строки 299–307

```
301 Если (!TagToCheck.IsValid())
303   Возвращает false
306 Возвращает GameplayTags.Contains(TagToCheck) || ParentTags.Contains(TagToCheck)
```

<a id="sym-1431311"></a>

## FGameplayTagContainer::HasTagExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 316 · function

```
bool FGameplayTagContainer::HasTagExact(const FGameplayTag & TagToCheck) const
```

AST · строки 316–324

```
318 Если (!TagToCheck.IsValid())
320   Возвращает false
323 Возвращает GameplayTags.Contains(TagToCheck)
```

<a id="sym-1431312"></a>

## FGameplayTagContainer::HasAny

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 333 · function

```
bool FGameplayTagContainer::HasAny(const FGameplayTagContainer & ContainerToCheck) const
```

AST · строки 333–347

```
335 Если (ContainerToCheck.IsEmpty())
337   Возвращает false
339 Перебор — for (const FGameplayTag& OtherTag : ContainerToCheck.GameplayTags)
341   Если (GameplayTags.Contains(OtherTag) || ParentTags.Contains(OtherTag))
343     Возвращает true
346 Возвращает false
```

<a id="sym-1431313"></a>

## FGameplayTagContainer::HasAnyExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 356 · function

```
bool FGameplayTagContainer::HasAnyExact(const FGameplayTagContainer & ContainerToCheck) const
```

AST · строки 356–370

```
358 Если (ContainerToCheck.IsEmpty())
360   Возвращает false
362 Перебор — for (const FGameplayTag& OtherTag : ContainerToCheck.GameplayTags)
364   Если (GameplayTags.Contains(OtherTag))
366     Возвращает true
369 Возвращает false
```

<a id="sym-1431314"></a>

## FGameplayTagContainer::HasAll

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 379 · function

```
bool FGameplayTagContainer::HasAll(const FGameplayTagContainer & ContainerToCheck) const
```

AST · строки 379–393

```
381 Если (ContainerToCheck.IsEmpty())
383   Возвращает true
385 Перебор — for (const FGameplayTag& OtherTag : ContainerToCheck.GameplayTags)
387   Если (!GameplayTags.Contains(OtherTag) && !ParentTags.Contains(OtherTag))
389     Возвращает false
392 Возвращает true
```

<a id="sym-1431315"></a>

## FGameplayTagContainer::HasAllExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 402 · function

```
bool FGameplayTagContainer::HasAllExact(const FGameplayTagContainer & ContainerToCheck) const
```

AST · строки 402–416

```
404 Если (ContainerToCheck.IsEmpty())
406   Возвращает true
408 Перебор — for (const FGameplayTag& OtherTag : ContainerToCheck.GameplayTags)
410   Если (!GameplayTags.Contains(OtherTag))
412     Возвращает false
415 Возвращает true
```

<a id="sym-1431316"></a>

## FGameplayTagContainer::Num

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 419 · function

```
int32 FGameplayTagContainer::Num() const
```

Возвращает результат GameplayTags.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 419–422

```
421 Возвращает GameplayTags.Num()
```

<a id="sym-1431317"></a>

## FGameplayTagContainer::IsValid

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 425 · function

```
bool FGameplayTagContainer::IsValid() const
```

AST · строки 425–428

```
427 Возвращает GameplayTags.Num() > 0
```

<a id="sym-1431318"></a>

## FGameplayTagContainer::IsEmpty

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 431 · function

```
bool FGameplayTagContainer::IsEmpty() const
```

AST · строки 431–434

```
433 Возвращает GameplayTags.Num() == 0
```

<a id="sym-1431319"></a>

## FGameplayTagContainer::GetGameplayTagParents

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 437 · prototype

```
FGameplayTagContainer FGameplayTagContainer::GetGameplayTagParents() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431673)

Комментарий исходника

```
Returns a new container explicitly containing the tags of this container and all of their parent tags
```

<a id="sym-1431320"></a>

## FGameplayTagContainer::Filter

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 446 · prototype

```
FGameplayTagContainer FGameplayTagContainer::Filter(const FGameplayTagContainer & OtherContainer) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431674)

Комментарий исходника

```
Returns a filtered version of this container, returns all tags that match against any of the tags in OtherContainer, expanding parents

@param OtherContainer		The Container to filter against

@return A FGameplayTagContainer containing the filtered tags
```

<a id="sym-1431321"></a>

## FGameplayTagContainer::FilterExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 455 · prototype

```
FGameplayTagContainer FGameplayTagContainer::FilterExact(const FGameplayTagContainer & OtherContainer) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431675)

Комментарий исходника

```
Returns a filtered version of this container, returns all tags that match exactly one in OtherContainer

@param OtherContainer		The Container to filter against

@return A FGameplayTagContainer containing the filtered tags
```

<a id="sym-1431322"></a>

## FGameplayTagContainer::MatchesQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 464 · prototype

```
bool FGameplayTagContainer::MatchesQuery(const struct FGameplayTagQuery & Query) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431676)

Комментарий исходника

```
Checks if this container matches the given query.

@param Query		Query we are checking against

@return True if this container matches the query, false otherwise.
```

<a id="sym-1431323"></a>

## FGameplayTagContainer::AppendTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 472 · prototype

```
void FGameplayTagContainer::AppendTags(FGameplayTagContainer const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431677)

Комментарий исходника

```
Adds all the tags from one container to this container 
NOTE: From set theory, this effectively is the union of the container this is called on with Other.

@param Other TagContainer that has the tags you want to add to this container
```

<a id="sym-1431324"></a>

## FGameplayTagContainer::AppendMatchingTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 487 · prototype

```
void FGameplayTagContainer::AppendMatchingTags(FGameplayTagContainer const & OtherA,FGameplayTagContainer const & OtherB)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431678)

Комментарий исходника

```
Adds all the tags that match between the two specified containers to this container.  WARNING: This matches any
parent tag in A, not just exact matches!  So while this should be the union of the container this is called on with
the intersection of OtherA and OtherB, it's not exactly that.  Since OtherB matches against its parents, any tag
in OtherA which has a parent match with a parent of OtherB will count.  For example, if OtherA has Color.Green
and OtherB has Color.Red, that will count as a match due to the Color parent match!
If you want an exact match, you need to call A.FilterExact(B) (above) to get the intersection of A with B.
If you need the disjunctive union (the union of two sets minus their intersection), use AppendTags to create
Union, FilterExact to create Intersection, and then call Union.RemoveTags(Intersection).

@param OtherA TagContainer that has the matching tags you want to add to this container, these tags have their parents expanded
@param OtherB TagContainer used to check for matching tags.  If the tag matches on any parent, it counts as a match.
```

<a id="sym-1431325"></a>

## FGameplayTagContainer::AddTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 494 · prototype

```
void FGameplayTagContainer::AddTag(const FGameplayTag & TagToAdd)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431679)

Комментарий исходника

```
Add the specified tag to the container

@param TagToAdd Tag to add to the container
```

<a id="sym-1431326"></a>

## FGameplayTagContainer::AddTagFast

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 503 · prototype

```
void FGameplayTagContainer::AddTagFast(const FGameplayTag & TagToAdd)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431680)

Комментарий исходника

```
Add the specified tag to the container without checking for uniqueness

@param TagToAdd Tag to add to the container

Useful when building container from another data struct (TMap for example)
```

<a id="sym-1431327"></a>

## FGameplayTagContainer::AddLeafTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 512 · prototype

```
bool FGameplayTagContainer::AddLeafTag(const FGameplayTag & TagToAdd)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431681)

Комментарий исходника

```
Adds a tag to the container and removes any direct parents, wont add if child already exists

@param Tag			The tag to try and add to this container

@return True if tag was added
```

<a id="sym-1431328"></a>

## FGameplayTagContainer::RemoveTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 520 · prototype

```
bool FGameplayTagContainer::RemoveTag(const FGameplayTag & TagToRemove,bool bDeferParentTags=false)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431682)

Комментарий исходника

```
Tag to remove from the container

@param TagToRemove		Tag to remove from the container
@param bDeferParentTags	Skip calling FillParentTags for performance (must be handled by calling code)
```

<a id="sym-1431329"></a>

## FGameplayTagContainer::RemoveTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 527 · prototype

```
void FGameplayTagContainer::RemoveTags(const FGameplayTagContainer & TagsToRemove)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431683)

Комментарий исходника

```
Removes all tags in TagsToRemove from this container

@param TagsToRemove	Tags to remove from the container
```

<a id="sym-1431330"></a>

## FGameplayTagContainer::Reset

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 530 · prototype

```
void FGameplayTagContainer::Reset(int32 Slack=0)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431684)

Комментарий исходника

```
Remove all tags from the container. Will maintain slack by default
```

<a id="sym-1431331"></a>

## FGameplayTagContainer::Serialize

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 533 · prototype

```
bool FGameplayTagContainer::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431685)

Комментарий исходника

```
Serialize the tag container
```

<a id="sym-1431332"></a>

## FGameplayTagContainer::NetSerialize

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 536 · prototype

```
bool FGameplayTagContainer::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431692)

Комментарий исходника

```
Efficient network serialize, takes advantage of the dictionary
```

<a id="sym-1431333"></a>

## FGameplayTagContainer::ImportTextItem

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 539 · prototype

```
bool FGameplayTagContainer::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431688)

Комментарий исходника

```
Handles fixup after importing from text
```

<a id="sym-1431334"></a>

## FGameplayTagContainer::PostScriptConstruct

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 542 · prototype

```
void FGameplayTagContainer::PostScriptConstruct()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431689)

Комментарий исходника

```
Fill in the ParentTags array and any other transient parameters
```

<a id="sym-1431335"></a>

## FGameplayTagContainer::ToString

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 545 · prototype

```
FString FGameplayTagContainer::ToString() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431686)

Комментарий исходника

```
Returns string version of container in ImportText format
```

<a id="sym-1431336"></a>

## FGameplayTagContainer::FromExportString

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 548 · prototype

```
void FGameplayTagContainer::FromExportString(const FString & ExportString,int32 PortFlags=0)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431687)

Комментарий исходника

```
Sets from a ImportText string, used in asset registry
```

<a id="sym-1431337"></a>

## FGameplayTagContainer::ToStringSimple

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 551 · prototype

```
FString FGameplayTagContainer::ToStringSimple(bool bQuoted=false) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431690)

Комментарий исходника

```
Returns abbreviated human readable Tag list without parens or property names. If bQuoted is true it will quote each tag
```

<a id="sym-1431338"></a>

## FGameplayTagContainer::ToStringsMaxLen

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 554 · prototype

```
TArray<FString> FGameplayTagContainer::ToStringsMaxLen(int32 MaxLen) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431691)

Комментарий исходника

```
Returns abbreviated human readable Tag list without parens or property names, but will limit each string to specified len.  This is to get around output restrictions
```

<a id="sym-1431339"></a>

## FGameplayTagContainer::ToMatchingText

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 557 · prototype

```
FText FGameplayTagContainer::ToMatchingText(EGameplayContainerMatchType MatchType,bool bInvertCondition) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431693)

Комментарий исходника

```
Returns human readable description of what match is being looked for on the readable tag list.
```

<a id="sym-1431340"></a>

## FGameplayTagContainer::GetGameplayTagArray

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 560 · function

```
void FGameplayTagContainer::GetGameplayTagArray(TArray<FGameplayTag> & InOutGameplayTags) const
```

Выполняет присваивание InOutGameplayTags из GameplayTags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в InOutGameplayTags значение GameplayTags
```

<a id="sym-1431341"></a>

## FGameplayTagContainer::GetGameplayTagArray

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 566 · prototype

```
const TArray<FGameplayTag> & FGameplayTagContainer::GetGameplayTagArray() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431665)

Комментарий исходника

```
Gets the explicit list of gameplay tags
```

<a id="sym-1431342"></a>

## FGameplayTagContainer::CreateConstIterator

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 569 · function

```
TArray<FGameplayTag>::TConstIterator FGameplayTagContainer::CreateConstIterator() const
```

Возвращает результат GameplayTags.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–572

```
571 Возвращает GameplayTags.CreateConstIterator()
```

<a id="sym-1431343"></a>

## FGameplayTagContainer::IsValidIndex

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 574 · function

```
bool FGameplayTagContainer::IsValidIndex(int32 Index) const
```

Возвращает результат GameplayTags.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает GameplayTags.IsValidIndex(Index)
```

<a id="sym-1431344"></a>

## FGameplayTagContainer::GetByIndex

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 579 · function

```
FGameplayTag FGameplayTagContainer::GetByIndex(int32 Index) const
```

AST · строки 579–586

```
581 Если (IsValidIndex(Index))
583   Возвращает GameplayTags[Index]
585 Возвращает FGameplayTag()
```

<a id="sym-1431345"></a>

## FGameplayTagContainer::First

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 588 · function

```
FGameplayTag FGameplayTagContainer::First() const
```

AST · строки 588–591

```
590 Возвращает GameplayTags.Num() > 0 ? GameplayTags[0] : FGameplayTag()
```

<a id="sym-1431346"></a>

## FGameplayTagContainer::Last

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 593 · function

```
FGameplayTag FGameplayTagContainer::Last() const
```

AST · строки 593–596

```
595 Возвращает GameplayTags.Num() > 0 ? GameplayTags.Last() : FGameplayTag()
```

<a id="sym-1431347"></a>

## FGameplayTagContainer::FillParentTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 599 · prototype

```
void FGameplayTagContainer::FillParentTags()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431672)

Комментарий исходника

```
Fills in ParentTags from GameplayTags
```

<a id="sym-1431348"></a>

## FGameplayTagContainer::RemoveTagByExplicitName

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 613 · prototype

```
bool FGameplayTagContainer::RemoveTagByExplicitName(const FName & TagName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431670)

Комментарий исходника

```
If a Tag with the specified tag name explicitly exists, it will remove that tag and return true.  Otherwise, it 
returns false.  It does NOT check the TagName for validity (i.e. the tag could be obsolete and so not exist in
the table). It also does NOT check parents (because it cannot do so for a tag that isn't in the table).
NOTE: This function should ONLY ever be used by GameplayTagsManager when redirecting tags.  Do NOT make this
function public!
```

<a id="sym-1431349"></a>

## FGameplayTagContainer::AddParentsForTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 616 · prototype

```
void FGameplayTagContainer::AddParentsForTag(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431671)

<a id="sym-1431350"></a>

## begin

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 640 · function

```
TArray<FGameplayTag>::TConstIterator begin(const FGameplayTagContainer & Array)
```

Возвращает результат Array.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 640–640

```
640 Возвращает Array.CreateConstIterator()
```

<a id="sym-1431351"></a>

## end

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 641 · function

```
TArray<FGameplayTag>::TConstIterator end(const FGameplayTagContainer & Array)
```

Границы Ctags · строки 641–641

```
641 Возвращает TArray<FGameplayTag>::TConstIterator(Array.GameplayTags, Array.GameplayTags.Num())
```

<a id="sym-1431352"></a>

## FGameplayTag::MatchesAnyExact

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 644 · function

```
bool FGameplayTag::MatchesAnyExact(const FGameplayTagContainer & ContainerToCheck) const
```

AST · строки 644–651

```
646 Если (ContainerToCheck.IsEmpty())
648   Возвращает false
650 Возвращает ContainerToCheck.GameplayTags.Contains(*this)
```

<a id="sym-1431353"></a>

## FGameplayTagNativeAdder::FGameplayTagNativeAdder

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 672 · prototype

```
FGameplayTagNativeAdder::FGameplayTagNativeAdder()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431715)

<a id="sym-1431354"></a>

## FGameplayTagNativeAdder::~FGameplayTagNativeAdder

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 674 · prototype

```
FGameplayTagNativeAdder::~FGameplayTagNativeAdder()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431716)

<a id="sym-1431355"></a>

## FGameplayTagNativeAdder::AddTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 676 · prototype

```
void FGameplayTagNativeAdder::AddTags()
```

Явное объявление · строки 676–676

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1431356"></a>

## FGameplayTagQuery::FGameplayTagQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 742 · prototype

```
FGameplayTagQuery::FGameplayTagQuery()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431717)

<a id="sym-1431357"></a>

## FGameplayTagQuery::FGameplayTagQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 744 · prototype

```
FGameplayTagQuery::FGameplayTagQuery(FGameplayTagQuery const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431718)

<a id="sym-1431358"></a>

## FGameplayTagQuery::FGameplayTagQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 745 · prototype

```
FGameplayTagQuery::FGameplayTagQuery(FGameplayTagQuery && Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431719)

<a id="sym-1431359"></a>

## FGameplayTagQuery::operator =

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 748 · prototype

```
FGameplayTagQuery & FGameplayTagQuery::operator =(FGameplayTagQuery const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431720)

Комментарий исходника

```
Assignment/Equality operators
```

<a id="sym-1431360"></a>

## FGameplayTagQuery::operator =

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 749 · prototype

```
FGameplayTagQuery & FGameplayTagQuery::operator =(FGameplayTagQuery && Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431721)

<a id="sym-1431361"></a>

## FGameplayTagQuery::operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 751 · prototype

```
bool FGameplayTagQuery::operator ==(const FGameplayTagQuery & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431722)

<a id="sym-1431362"></a>

## FGameplayTagQuery::operator !=

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 752 · prototype

```
bool FGameplayTagQuery::operator !=(const FGameplayTagQuery & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431723)

<a id="sym-1431363"></a>

## FGameplayTagQuery::GetTagFromIndex

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 778 · function

```
FGameplayTag FGameplayTagQuery::GetTagFromIndex(int32 TagIdx) const
```

AST · строки 778–782

```
780 Вызывает ensure(TagDictionary.IsValidIndex(TagIdx))
781 Возвращает TagDictionary[TagIdx]
```

<a id="sym-1431364"></a>

## FGameplayTagQuery::ReplaceTagsFast

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 787 · function

```
void FGameplayTagQuery::ReplaceTagsFast(FGameplayTagContainer const & Tags)
```

AST · строки 787–792

```
789 Вызывает ensure(Tags.Num() == TagDictionary.Num())
790 Вызывает TagDictionary.Reset()
791 Вызывает TagDictionary.Append(Tags.GameplayTags)
```

<a id="sym-1431365"></a>

## FGameplayTagQuery::ReplaceTagFast

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 795 · function

```
void FGameplayTagQuery::ReplaceTagFast(FGameplayTag const & Tag)
```

AST · строки 795–800

```
797 Вызывает ensure(1 == TagDictionary.Num())
798 Вызывает TagDictionary.Reset()
799 Вызывает TagDictionary.Add(Tag)
```

<a id="sym-1431366"></a>

## FGameplayTagQuery::Matches

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 803 · prototype

```
bool FGameplayTagQuery::Matches(FGameplayTagContainer const & Tags) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431724)

Комментарий исходника

```
Returns true if the given tags match this query, or false otherwise.
```

<a id="sym-1431367"></a>

## FGameplayTagQuery::IsEmpty

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 806 · prototype

```
bool FGameplayTagQuery::IsEmpty() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431725)

Комментарий исходника

```
Returns true if this query is empty, false otherwise.
```

<a id="sym-1431368"></a>

## FGameplayTagQuery::Clear

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 809 · prototype

```
void FGameplayTagQuery::Clear()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431726)

Комментарий исходника

```
Resets this query to its default empty state.
```

<a id="sym-1431369"></a>

## FGameplayTagQuery::Build

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 812 · prototype

```
void FGameplayTagQuery::Build(struct FGameplayTagQueryExpression & RootQueryExpr,FString InUserDescription=FString ())
```

[Разбор связанной реализации](symbols-1432.md#sym-1431730)

Комментарий исходника

```
Creates this query with the given root expression.
```

<a id="sym-1431370"></a>

## FGameplayTagQuery::BuildQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 815 · prototype

```
FGameplayTagQuery FGameplayTagQuery::BuildQuery(struct FGameplayTagQueryExpression & RootQueryExpr,FString InDescription=FString ())
```

[Разбор связанной реализации](symbols-1432.md#sym-1431731)

Комментарий исходника

```
Static function to assemble and return a query.
```

<a id="sym-1431371"></a>

## FGameplayTagQuery::GetQueryExpr

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 818 · prototype

```
void FGameplayTagQuery::GetQueryExpr(struct FGameplayTagQueryExpression & OutExpr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431727)

Комментарий исходника

```
Builds a FGameplayTagQueryExpression from this query.
```

<a id="sym-1431372"></a>

## FGameplayTagQuery::Serialize

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 821 · prototype

```
void FGameplayTagQuery::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431729)

Комментарий исходника

```
Serialize the tag query
```

<a id="sym-1431373"></a>

## FGameplayTagQuery::SetUserDescription

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 824 · function

```
void FGameplayTagQuery::SetUserDescription(const FString & InUserDescription)
```

Выполняет присваивание UserDescription из InUserDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 824–824

```
824 Записывает в UserDescription значение InUserDescription
```

<a id="sym-1431374"></a>

## FGameplayTagQuery::GetDescription

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 827 · function

```
const FString & FGameplayTagQuery::GetDescription() const
```

Границы Ctags · строки 827–827

```
827 Возвращает UserDescription.IsEmpty() ? AutoDescription : UserDescription
```

<a id="sym-1431375"></a>

## FGameplayTagQuery::GetGameplayTagArray

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 830 · function

```
void FGameplayTagQuery::GetGameplayTagArray(TArray<FGameplayTag> & OutGameplayTags) const
```

Выполняет присваивание OutGameplayTags из TagDictionary. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 830–833

```
832 Записывает в OutGameplayTags значение TagDictionary
```

<a id="sym-1431376"></a>

## FGameplayTagQuery::GetGameplayTagArray

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 836 · prototype

```
const TArray<FGameplayTag> & FGameplayTagQuery::GetGameplayTagArray() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431728)

Комментарий исходника

```
Gets the explicit list of all unique gameplay tags referenced by the query.
```

<a id="sym-1431377"></a>

## FGameplayTagQuery::BuildFromEditableQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 840 · prototype

```
void FGameplayTagQuery::BuildFromEditableQuery(class UEditableGameplayTagQuery & EditableQuery)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431743)

Комментарий исходника

```
Creates this query based on the given EditableQuery object
```

<a id="sym-1431378"></a>

## FGameplayTagQuery::CreateEditableQuery

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 843 · prototype

```
UEditableGameplayTagQuery * FGameplayTagQuery::CreateEditableQuery() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431742)

Комментарий исходника

```
Creates editable query object tree based on this query
```

<a id="sym-1431379"></a>

## FGameplayTagQuery::MakeQuery_MatchAnyTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 854 · prototype

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchAnyTags(FGameplayTagContainer const & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431732)

Комментарий исходника

```
Creates a tag query that will match if there are any common tags between the given tags and the tags being queries against.
```

<a id="sym-1431380"></a>

## FGameplayTagQuery::MakeQuery_MatchAllTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 855 · prototype

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchAllTags(FGameplayTagContainer const & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431733)

<a id="sym-1431381"></a>

## FGameplayTagQuery::MakeQuery_MatchNoTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 856 · prototype

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchNoTags(FGameplayTagContainer const & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431734)

<a id="sym-1431382"></a>

## FGameplayTagQuery::MakeQuery_ExactMatchAnyTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 857 · prototype

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_ExactMatchAnyTags(FGameplayTagContainer const & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431735)

<a id="sym-1431383"></a>

## FGameplayTagQuery::MakeQuery_ExactMatchAllTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 858 · prototype

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_ExactMatchAllTags(FGameplayTagContainer const & InTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431736)

<a id="sym-1431384"></a>

## FGameplayTagQuery::MakeQuery_MatchTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 860 · prototype

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchTag(FGameplayTag const & InTag)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431737)

<a id="sym-1431385"></a>

## FGameplayTagQueryExpression::AnyTagsMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 871 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AnyTagsMatch()
```

Границы Ctags · строки 871–875

```
873 Записывает в ExprType значение EGameplayTagQueryExprType::AnyTagsMatch
874 Возвращает *this
```

<a id="sym-1431386"></a>

## FGameplayTagQueryExpression::AllTagsMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 877 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AllTagsMatch()
```

Границы Ctags · строки 877–881

```
879 Записывает в ExprType значение EGameplayTagQueryExprType::AllTagsMatch
880 Возвращает *this
```

<a id="sym-1431387"></a>

## FGameplayTagQueryExpression::NoTagsMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 883 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::NoTagsMatch()
```

Границы Ctags · строки 883–887

```
885 Записывает в ExprType значение EGameplayTagQueryExprType::NoTagsMatch
886 Возвращает *this
```

<a id="sym-1431388"></a>

## FGameplayTagQueryExpression::AnyTagsExactMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 889 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AnyTagsExactMatch()
```

Границы Ctags · строки 889–893

```
891 Записывает в ExprType значение EGameplayTagQueryExprType::AnyTagsExactMatch
892 Возвращает *this
```

<a id="sym-1431389"></a>

## FGameplayTagQueryExpression::AllTagsExactMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 895 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AllTagsExactMatch()
```

Границы Ctags · строки 895–899

```
897 Записывает в ExprType значение EGameplayTagQueryExprType::AllTagsExactMatch
898 Возвращает *this
```

<a id="sym-1431390"></a>

## FGameplayTagQueryExpression::AnyExprMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 901 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AnyExprMatch()
```

Границы Ctags · строки 901–905

```
903 Записывает в ExprType значение EGameplayTagQueryExprType::AnyExprMatch
904 Возвращает *this
```

<a id="sym-1431391"></a>

## FGameplayTagQueryExpression::AllExprMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 907 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AllExprMatch()
```

Границы Ctags · строки 907–911

```
909 Записывает в ExprType значение EGameplayTagQueryExprType::AllExprMatch
910 Возвращает *this
```

<a id="sym-1431392"></a>

## FGameplayTagQueryExpression::NoExprMatch

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 913 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::NoExprMatch()
```

Границы Ctags · строки 913–917

```
915 Записывает в ExprType значение EGameplayTagQueryExprType::NoExprMatch
916 Возвращает *this
```

<a id="sym-1431393"></a>

## FGameplayTagQueryExpression::AddTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 919 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AddTag(TCHAR const * TagString)
```

Границы Ctags · строки 919–922

```
921 Возвращает AddTag(FName(TagString))
```

<a id="sym-1431394"></a>

## FGameplayTagQueryExpression::AddTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 923 · prototype

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AddTag(FName TagName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431756)

<a id="sym-1431395"></a>

## FGameplayTagQueryExpression::AddTag

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 924 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AddTag(FGameplayTag Tag)
```

Границы Ctags · строки 924–929

```
926 Вызывает ensure(UsesTagSet())
927 Вызывает TagSet.Add(Tag)
928 Возвращает *this
```

<a id="sym-1431396"></a>

## FGameplayTagQueryExpression::AddTags

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 931 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AddTags(FGameplayTagContainer const & Tags)
```

Границы Ctags · строки 931–936

```
933 Вызывает ensure(UsesTagSet())
934 Вызывает TagSet.Append(Tags.GameplayTags)
935 Возвращает *this
```

<a id="sym-1431397"></a>

## FGameplayTagQueryExpression::AddExpr

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 938 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AddExpr(FGameplayTagQueryExpression & Expr)
```

Границы Ctags · строки 938–943

```
940 Вызывает ensure(UsesExprSet())
941 Вызывает ExprSet.Add(Expr)
942 Возвращает *this
```

<a id="sym-1431398"></a>

## FGameplayTagQueryExpression::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 946 · prototype

```
void FGameplayTagQueryExpression::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431757)

Комментарий исходника

```
Writes this expression to the given token stream.
```

<a id="sym-1431399"></a>

## FGameplayTagQueryExpression::UsesTagSet

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 958 · function

```
bool FGameplayTagQueryExpression::UsesTagSet() const
```

AST · строки 958–961

```
960 Возвращает (ExprType == EGameplayTagQueryExprType::AllTagsMatch) || (ExprType == EGameplayTagQueryExprType::AnyTagsMatch) || (ExprType == EGameplayTagQueryExprType::NoTagsMatch) || (ExprType == EGameplayTagQueryExprType::AnyTagsExactMatch) || (ExprType == EGameplayTagQueryExprType::AllTagsExactMatch)
```

<a id="sym-1431400"></a>

## FGameplayTagQueryExpression::UsesExprSet

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 963 · function

```
bool FGameplayTagQueryExpression::UsesExprSet() const
```

AST · строки 963–966

```
965 Возвращает (ExprType == EGameplayTagQueryExprType::AllExprMatch) || (ExprType == EGameplayTagQueryExprType::AnyExprMatch) || (ExprType == EGameplayTagQueryExprType::NoExprMatch)
```

<a id="sym-1431401"></a>

## FGameplayTagQueryExpression::ConvertToJsonObject

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 969 · prototype

```
bool FGameplayTagQueryExpression::ConvertToJsonObject(TSharedRef<FJsonObject> & OutObject) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431758)

Комментарий исходника

```
Converts the existing TagQueryExpression into a json object. Returns true on success
```

<a id="sym-1431402"></a>

## FGameplayTagQueryExpression::MakeFromJsonObject

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 972 · prototype

```
bool FGameplayTagQueryExpression::MakeFromJsonObject(const TSharedRef<FJsonObject> & InObject,FGameplayTagQueryExpression & OutQueryExpression)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431759)

Комментарий исходника

```
Uses the input json object and fills out the OutQueryExpression with the data.
```

<a id="sym-1431403"></a>

## UEditableGameplayTagQuery::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1011 · prototype

```
void UEditableGameplayTagQuery::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431745)

Комментарий исходника

```
Converts this editor query construct into the runtime-usable token stream.
```

<a id="sym-1431404"></a>

## UEditableGameplayTagQuery::GetTagQueryExportText

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1014 · prototype

```
FString UEditableGameplayTagQuery::GetTagQueryExportText(FGameplayTagQuery const & TagQuery)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431744)

Комментарий исходника

```
Generates and returns the export text for this query.
```

<a id="sym-1431405"></a>

## UEditableGameplayTagQueryExpression::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1031 · function

```
void UEditableGameplayTagQueryExpression::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

Границы Ctags · строки 1031–1031

```
1031 Пустое тело функции.
```

<a id="sym-1431406"></a>

## UEditableGameplayTagQueryExpression::EmitTagTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1034 · prototype

```
void UEditableGameplayTagQueryExpression::EmitTagTokens(FGameplayTagContainer const & TagsToEmit,TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431746)

<a id="sym-1431407"></a>

## UEditableGameplayTagQueryExpression::EmitExprListTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1035 · prototype

```
void UEditableGameplayTagQueryExpression::EmitExprListTokens(TArray<UEditableGameplayTagQueryExpression * > const & ExprList,TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431747)

<a id="sym-1431408"></a>

## UEditableGameplayTagQueryExpression_AnyTagsMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1048 · prototype

```
void UEditableGameplayTagQueryExpression_AnyTagsMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431748)

<a id="sym-1431409"></a>

## UEditableGameplayTagQueryExpression_AllTagsMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1061 · prototype

```
void UEditableGameplayTagQueryExpression_AllTagsMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431749)

<a id="sym-1431410"></a>

## UEditableGameplayTagQueryExpression_NoTagsMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1074 · prototype

```
void UEditableGameplayTagQueryExpression_NoTagsMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431750)

<a id="sym-1431411"></a>

## UEditableGameplayTagQueryExpression_AnyTagsExactMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1087 · prototype

```
void UEditableGameplayTagQueryExpression_AnyTagsExactMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431751)

<a id="sym-1431412"></a>

## UEditableGameplayTagQueryExpression_AllTagsExactMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1100 · prototype

```
void UEditableGameplayTagQueryExpression_AllTagsExactMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431752)

<a id="sym-1431413"></a>

## UEditableGameplayTagQueryExpression_AnyExprMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1113 · prototype

```
void UEditableGameplayTagQueryExpression_AnyExprMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431753)

<a id="sym-1431414"></a>

## UEditableGameplayTagQueryExpression_AllExprMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1126 · prototype

```
void UEditableGameplayTagQueryExpression_AllExprMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431754)

<a id="sym-1431415"></a>

## UEditableGameplayTagQueryExpression_NoExprMatch::EmitTokens

Source/Runtime/GameplayTags/Classes/GameplayTagContainer.h, строка 1139 · prototype

```
void UEditableGameplayTagQueryExpression_NoExprMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString=nullptr) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431755)

<a id="sym-1431416"></a>

## FGameplayTagTableRow::GENERATED_USTRUCT_BODY

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 40 · prototype

```
FGameplayTagTableRow::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1431417"></a>

## FGameplayTagTableRow::FGameplayTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 51 · function

```
FGameplayTagTableRow::FGameplayTagTableRow()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1431418"></a>

## FGameplayTagTableRow::FGameplayTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 52 · function

```
FGameplayTagTableRow::FGameplayTagTableRow(FName InTag,const FString & InDevComment=TEXT (""))
```

AST · строки 52–52

```
52 Инициализирует — : Tag(InTag), DevComment(InDevComment)
52 Пустое тело функции.
```

<a id="sym-1431419"></a>

## FGameplayTagTableRow::FGameplayTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 53 · prototype

```
FGameplayTagTableRow::FGameplayTagTableRow(FGameplayTagTableRow const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431948)

<a id="sym-1431420"></a>

## FGameplayTagTableRow::operator =

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 56 · prototype

```
FGameplayTagTableRow & FGameplayTagTableRow::operator =(FGameplayTagTableRow const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431949)

Комментарий исходника

```
Assignment/Equality operators
```

<a id="sym-1431421"></a>

## FGameplayTagTableRow::operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 57 · prototype

```
bool FGameplayTagTableRow::operator ==(FGameplayTagTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431950)

<a id="sym-1431422"></a>

## FGameplayTagTableRow::operator !=

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 58 · prototype

```
bool FGameplayTagTableRow::operator !=(FGameplayTagTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431951)

<a id="sym-1431423"></a>

## FGameplayTagTableRow::operator <

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 59 · prototype

```
bool FGameplayTagTableRow::operator <(FGameplayTagTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431952)

<a id="sym-1431424"></a>

## FRestrictedGameplayTagTableRow::GENERATED_USTRUCT_BODY

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 66 · prototype

```
FRestrictedGameplayTagTableRow::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1431425"></a>

## FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 73 · function

```
FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow()
```

AST · строки 73–73

```
73 Инициализирует — : bAllowNonRestrictedChildren(false)
73 Пустое тело функции.
```

<a id="sym-1431426"></a>

## FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 74 · function

```
FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow(FName InTag,const FString & InDevComment=TEXT (""),bool InAllowNonRestrictedChildren=false)
```

AST · строки 74–74

```
74 Инициализирует — : FGameplayTagTableRow(InTag, InDevComment), bAllowNonRestrictedChildren(InAllowNonRestrictedChildren)
74 Пустое тело функции.
```

<a id="sym-1431427"></a>

## FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 75 · prototype

```
FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow(FRestrictedGameplayTagTableRow const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431953)

<a id="sym-1431428"></a>

## FRestrictedGameplayTagTableRow::operator =

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 78 · prototype

```
FRestrictedGameplayTagTableRow & FRestrictedGameplayTagTableRow::operator =(FRestrictedGameplayTagTableRow const & Other)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431954)

Комментарий исходника

```
Assignment/Equality operators
```

<a id="sym-1431429"></a>

## FRestrictedGameplayTagTableRow::operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 79 · prototype

```
bool FRestrictedGameplayTagTableRow::operator ==(FRestrictedGameplayTagTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431955)

<a id="sym-1431430"></a>

## FRestrictedGameplayTagTableRow::operator !=

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 80 · prototype

```
bool FRestrictedGameplayTagTableRow::operator !=(FRestrictedGameplayTagTableRow const & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431956)

<a id="sym-1431431"></a>

## ENUM_RANGE_BY_COUNT

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 94 · prototype

```
ENUM_RANGE_BY_COUNT(EGameplayTagSourceType,EGameplayTagSourceType::Invalid)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-1431432"></a>

## FGameplayTagSource::GENERATED_USTRUCT_BODY

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 109 · prototype

```
FGameplayTagSource::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1431433"></a>

## FGameplayTagSource::FGameplayTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 127 · function

```
FGameplayTagSource::FGameplayTagSource()
```

AST · строки 127–130

```
128 Инициализирует — : SourceName(NAME_None), SourceType(EGameplayTagSourceType::Invalid), SourceTagList(nullptr), SourceRestrictedTagList(nullptr)
129 Пустое тело функции.
```

<a id="sym-1431434"></a>

## FGameplayTagSource::FGameplayTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 132 · function

```
FGameplayTagSource::FGameplayTagSource(FName InSourceName,EGameplayTagSourceType InSourceType,UGameplayTagsList * InSourceTagList=nullptr,URestrictedGameplayTagsList * InSourceRestrictedTagList=nullptr)
```

AST · строки 132–135

```
133 Инициализирует — : SourceName(InSourceName), SourceType(InSourceType), SourceTagList(InSourceTagList), SourceRestrictedTagList(InSourceRestrictedTagList)
134 Пустое тело функции.
```

<a id="sym-1431435"></a>

## FGameplayTagSource::GetConfigFileName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 138 · prototype

```
FString FGameplayTagSource::GetConfigFileName() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431839)

Комментарий исходника

```
Returns the config file that created this source, if valid
```

<a id="sym-1431436"></a>

## FGameplayTagSource::GetNativeName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 140 · prototype

```
FName FGameplayTagSource::GetNativeName()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431840)

<a id="sym-1431437"></a>

## FGameplayTagSource::GetDefaultName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 142 · prototype

```
FName FGameplayTagSource::GetDefaultName()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431841)

<a id="sym-1431438"></a>

## FGameplayTagSource::GetFavoriteName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 145 · prototype

```
FName FGameplayTagSource::GetFavoriteName()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431842)

<a id="sym-1431439"></a>

## FGameplayTagSource::SetFavoriteName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 147 · prototype

```
void FGameplayTagSource::SetFavoriteName(FName TagSourceToFavorite)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431843)

<a id="sym-1431440"></a>

## FGameplayTagSource::GetTransientEditorName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 149 · prototype

```
FName FGameplayTagSource::GetTransientEditorName()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431844)

<a id="sym-1431441"></a>

## FGameplayTagSearchPathInfo::Reset

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 168 · function

```
void FGameplayTagSearchPathInfo::Reset()
```

AST · строки 168–174

```
170 Вызывает SourcesInPath.Reset()
171 Вызывает TagIniList.Reset()
172 Записывает в bWasSearched значение false
173 Записывает в bWasAddedToTree значение false
```

<a id="sym-1431442"></a>

## FGameplayTagSearchPathInfo::IsValid

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 176 · function

```
bool FGameplayTagSearchPathInfo::IsValid()
```

AST · строки 176–179

```
178 Возвращает bWasSearched && bWasAddedToTree
```

<a id="sym-1431443"></a>

## FGameplayTagNode::FGameplayTagNode

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 187 · function

```
GENERATED_USTRUCT_BODY () FGameplayTagNode::FGameplayTagNode()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1431444"></a>

## FGameplayTagNode::FGameplayTagNode

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 190 · prototype

```
FGameplayTagNode::FGameplayTagNode(FName InTag,FName InFullTag,TSharedPtr<FGameplayTagNode> InParentNode,bool InIsExplicitTag,bool InIsRestrictedTag,bool InAllowNonRestrictedChildren)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431957)

Комментарий исходника

```
Simple constructor, passing redundant data for performance
```

<a id="sym-1431445"></a>

## FGameplayTagNode::GetSingleTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 193 · function

```
const FGameplayTagContainer & FGameplayTagNode::GetSingleTagContainer() const
```

Границы Ctags · строки 193–193

```
193 Возвращает CompleteTagWithParents
```

<a id="sym-1431446"></a>

## FGameplayTagNode::GetCompleteTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 200 · function

```
const FGameplayTag & FGameplayTagNode::GetCompleteTag() const
```

Границы Ctags · строки 200–200

```
200 Возвращает CompleteTagWithParents.Num() > 0 ? CompleteTagWithParents.GameplayTags[0] : FGameplayTag::EmptyTag
```

<a id="sym-1431447"></a>

## FGameplayTagNode::GetCompleteTagName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 201 · function

```
FName FGameplayTagNode::GetCompleteTagName() const
```

AST · строки 201–201

```
201 Возвращает GetCompleteTag().GetTagName()
```

<a id="sym-1431448"></a>

## FGameplayTagNode::GetCompleteTagString

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 202 · function

```
FString FGameplayTagNode::GetCompleteTagString() const
```

AST · строки 202–202

```
202 Возвращает GetCompleteTag().ToString()
```

<a id="sym-1431449"></a>

## FGameplayTagNode::GetSimpleTagName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 209 · function

```
FName FGameplayTagNode::GetSimpleTagName() const
```

AST · строки 209–209

```
209 Возвращает Tag
```

<a id="sym-1431450"></a>

## FGameplayTagNode::GetChildTagNodes

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 216 · function

```
TArray<TSharedPtr<FGameplayTagNode>> & FGameplayTagNode::GetChildTagNodes()
```

Границы Ctags · строки 216–216

```
216 Возвращает ChildTags
```

<a id="sym-1431451"></a>

## FGameplayTagNode::GetChildTagNodes

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 223 · function

```
const TArray<TSharedPtr<FGameplayTagNode>> & FGameplayTagNode::GetChildTagNodes() const
```

Границы Ctags · строки 223–223

```
223 Возвращает ChildTags
```

<a id="sym-1431452"></a>

## FGameplayTagNode::GetParentTagNode

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 230 · function

```
TSharedPtr<FGameplayTagNode> FGameplayTagNode::GetParentTagNode() const
```

AST · строки 230–230

```
230 Возвращает ParentNode
```

<a id="sym-1431453"></a>

## FGameplayTagNode::GetNetIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 237 · function

```
FGameplayTagNetIndex FGameplayTagNode::GetNetIndex() const
```

AST · строки 237–237

```
237 Вызывает check(NetIndex != INVALID_TAGNETINDEX)
237 Возвращает NetIndex
```

<a id="sym-1431454"></a>

## FGameplayTagNode::ResetNode

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 240 · prototype

```
void FGameplayTagNode::ResetNode()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431958)

Комментарий исходника

```
Reset the node of all of its values
```

<a id="sym-1431455"></a>

## FGameplayTagNode::IsExplicitTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 243 · function

```
bool FGameplayTagNode::IsExplicitTag() const
```

AST · строки 243–249

```
244 Ветка препроцессора — #if WITH_EDITORONLY_DATA
245   Возвращает bIsExplicitTag
246   Ветка препроцессора — #else
247     Возвращает true
```

<a id="sym-1431456"></a>

## FGameplayTagNode::GetAllowNonRestrictedChildren

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 252 · function

```
bool FGameplayTagNode::GetAllowNonRestrictedChildren() const
```

AST · строки 252–258

```
253 Ветка препроцессора — #if WITH_EDITORONLY_DATA
254   Возвращает bAllowNonRestrictedChildren
255   Ветка препроцессора — #else
256     Возвращает true
```

<a id="sym-1431457"></a>

## FGameplayTagNode::IsRestrictedGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 261 · function

```
bool FGameplayTagNode::IsRestrictedGameplayTag() const
```

AST · строки 261–267

```
262 Ветка препроцессора — #if WITH_EDITORONLY_DATA
263   Возвращает bIsRestrictedTag
264   Ветка препроцессора — #else
265     Возвращает true
```

<a id="sym-1431458"></a>

## FGameplayTagNode::GetFirstSourceName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 270 · function

```
FName FGameplayTagNode::GetFirstSourceName() const
```

AST · строки 270–270

```
270 Возвращает SourceNames.Num() == 0 ? NAME_None : SourceNames[0]
```

<a id="sym-1431459"></a>

## FGameplayTagNode::GetAllSourceNames

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 271 · function

```
const TArray<FName> & FGameplayTagNode::GetAllSourceNames() const
```

Границы Ctags · строки 271–271

```
271 Возвращает SourceNames
```

<a id="sym-1431460"></a>

## FGameplayTagNode::GetDevComment

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 276 · function

```
FString FGameplayTagNode::GetDevComment() const
```

AST · строки 276–276

```
276 Возвращает DevComment
```

<a id="sym-1431461"></a>

## FGameplayTagNode::Hash

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 284 · prototype

```
void FGameplayTagNode::Hash(FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431912)

Комментарий исходника

```
Update the hasher with a deterministic hash of the data on this. Used for e.g. IncrementalCook keys.
Does not include data from this node's child or parent nodes.
```

<a id="sym-1431462"></a>

## UGameplayTagsManager::~UGameplayTagsManager

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 341 · prototype

```
UGameplayTagsManager::~UGameplayTagsManager()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431882)

Комментарий исходника

```
Destructor
```

<a id="sym-1431463"></a>

## UGameplayTagsManager::Get

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 344 · function

```
UGameplayTagsManager & UGameplayTagsManager::Get()
```

Границы Ctags · строки 344–352

```
346 Если (SingletonManager == nullptr)
348   Вызывает InitializeManager()
351 Возвращает *SingletonManager
```

<a id="sym-1431464"></a>

## UGameplayTagsManager::GetIfAllocated

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 355 · function

```
UGameplayTagsManager * UGameplayTagsManager::GetIfAllocated()
```

AST · строки 355–355

```
355 Возвращает SingletonManager
```

<a id="sym-1431465"></a>

## UGameplayTagsManager::RequestGameplayTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 365 · prototype

```
void UGameplayTagsManager::RequestGameplayTagContainer(const TArray<FString> & TagStrings,FGameplayTagContainer & OutTagsContainer,bool bErrorIfNotFound=true) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431918)

Комментарий исходника

```
Adds the gameplay tags corresponding to the strings in the array TagStrings to OutTagsContainer

@param TagStrings Array of strings to search for as tags to add to the tag container
@param OutTagsContainer Container to add the found tags to.
@param ErrorIfNotfound: ensure() that tags exists.
```

<a id="sym-1431466"></a>

## UGameplayTagsManager::RequestGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 375 · prototype

```
FGameplayTag UGameplayTagsManager::RequestGameplayTag(FName TagName,bool ErrorIfNotFound=true) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431919)

Комментарий исходника

```
Gets the FGameplayTag that corresponds to the TagName

@param TagName The Name of the tag to search for
@param ErrorIfNotfound: ensure() that tag exists.

@return Will return the corresponding FGameplayTag or an empty one if not found.
```

<a id="sym-1431467"></a>

## UGameplayTagsManager::IsValidGameplayTagString

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 384 · prototype

```
bool UGameplayTagsManager::IsValidGameplayTagString(const TCHAR * TagString,FText * OutError=nullptr,FString * OutFixedString=nullptr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431921)

Комментарий исходника

```
Returns true if this is a valid gameplay tag string (foo.bar.baz). If false, it will fill 
@param TagString String to check for validity
@param OutError If non-null and string invalid, will fill in with an error message
@param OutFixedString If non-null and string invalid, will attempt to fix. Will be empty if no fix is possible
@return True if this can be added to the tag dictionary, false if there's a syntax error
```

<a id="sym-1431468"></a>

## UGameplayTagsManager::IsValidGameplayTagString

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 385 · prototype

```
bool UGameplayTagsManager::IsValidGameplayTagString(const FString & TagString,FText * OutError=nullptr,FString * OutFixedString=nullptr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431922)

<a id="sym-1431469"></a>

## UGameplayTagsManager::IsValidGameplayTagString

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 386 · prototype

```
bool UGameplayTagsManager::IsValidGameplayTagString(const FStringView & TagString,FText * OutError=nullptr,FStringBuilderBase * OutFixedString=nullptr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431923)

<a id="sym-1431470"></a>

## UGameplayTagsManager::FindGameplayTagFromPartialString_Slow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 392 · prototype

```
FGameplayTag UGameplayTagsManager::FindGameplayTagFromPartialString_Slow(FString PartialString) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431924)

Комментарий исходника

```
Searches for a gameplay tag given a partial string. This is slow and intended mainly for console commands/utilities to make
developer life's easier. This will attempt to match as best as it can. If you pass "A.b" it will match on "A.b." before it matches "a.b.c".
```

<a id="sym-1431471"></a>

## UGameplayTagsManager::AddNativeGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 403 · prototype

```
FGameplayTag UGameplayTagsManager::AddNativeGameplayTag(FName TagName,const FString & TagDevComment=TEXT ("(Native)"))
```

[Разбор связанной реализации](symbols-1432.md#sym-1431925)

Комментарий исходника

```
Registers the given name as a gameplay tag, and tracks that it is being directly referenced from code
This can be called after initial engine startup but can invalidate FastReplication

@param TagName The Name of the tag to add
@param TagDevComment The developer comment clarifying the usage of the tag

@return Will return the corresponding FGameplayTag
```

<a id="sym-1431472"></a>

## UGameplayTagsManager::AddNativeGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 407 · prototype

```
void UGameplayTagsManager::AddNativeGameplayTag(FNativeGameplayTag * TagSource)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431926)

Комментарий исходника

```
Only callable from FNativeGameplayTag, these functions do less error checking and can happen after initial tag loading is done
```

<a id="sym-1431473"></a>

## UGameplayTagsManager::RemoveNativeGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 408 · prototype

```
void UGameplayTagsManager::RemoveNativeGameplayTag(const FNativeGameplayTag * TagSource)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431927)

<a id="sym-1431474"></a>

## UGameplayTagsManager::DoneAddingNativeTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 412 · prototype

```
void UGameplayTagsManager::DoneAddingNativeTags()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431933)

Комментарий исходника

```
Call to flush the list of native tags, once called it is unsafe to add more
```

<a id="sym-1431475"></a>

## UGameplayTagsManager::OnLastChanceToAddNativeTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 416 · prototype

```
FSimpleMulticastDelegate & UGameplayTagsManager::OnLastChanceToAddNativeTags()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431932)

Комментарий исходника

```
This is a delegate that is called during initialization/initial loading and signals the last chance to add tags before we are considered to be fully loaded (all tags registered).
```

<a id="sym-1431476"></a>

## UGameplayTagsManager::CallOrRegister_OnAddNativeTagsDelegate

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 422 · prototype

```
FDelegateHandle UGameplayTagsManager::CallOrRegister_OnAddNativeTagsDelegate(const FSimpleMulticastDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431928)

Комментарий исходника

```
Register a callback for initialization to add additional native tags right before fully initializing gameplay tags.
Or, if the startup native tags have already been added, execute Delegate before the end of the current module load.
```

<a id="sym-1431477"></a>

## UGameplayTagsManager::CallOrRegister_OnDoneAddingNativeTagsDelegate

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 429 · prototype

```
FDelegateHandle UGameplayTagsManager::CallOrRegister_OnDoneAddingNativeTagsDelegate(const FSimpleMulticastDelegate::FDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431929)

Комментарий исходника

```
Register a callback for when native tags are done being added (this is also a safe point to consider that the gameplay tags have fully been initialized).
Or, if the native tags have already been added (and thus we have registered all valid tags), then execute this Delegate immediately.
This is useful if your code is potentially executed during load time, and therefore any tags in your block of code could be not-yet-loaded, but possibly valid after being loaded.
```

<a id="sym-1431478"></a>

## UGameplayTagsManager::UnregisterNativeTagDelegate

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 435 · prototype

```
void UGameplayTagsManager::UnregisterNativeTagDelegate(FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431930)

Комментарий исходника

```
Unregisters a previously registered callback from either OnAddNativeTagsDelegate or OnDoneAddingNativeTagsDelegate.
If the delegate has already activated or the handle is empty this will do nothing.
```

<a id="sym-1431479"></a>

## UGameplayTagsManager::RequestGameplayTagParents

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 446 · prototype

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagParents(const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431935)

Комментарий исходника

```
Gets a Tag Container containing the supplied tag and all of its parents as explicit tags.
For example, passing in x.y.z would return a tag container with x.y.z, x.y, and x.
This will only work for tags that have been properly registered.

@param GameplayTag The tag to use at the child most tag for this container

@return A tag container with the supplied tag and all its parents added explicitly, or an empty container if that failed
```

<a id="sym-1431480"></a>

## UGameplayTagsManager::ExtractParentTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 458 · prototype

```
bool UGameplayTagsManager::ExtractParentTags(const FGameplayTag & GameplayTag,TArray<FGameplayTag> & UniqueParentTags) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431936)

Комментарий исходника

```
Fills in an array of gameplay tags with all of tags that are the parents of the passed in tag.
For example, passing in x.y.z would add x.y and x to UniqueParentTags if they was not already there.
This is used by the GameplayTagContainer code and may work for unregistered tags depending on serialization settings.

@param GameplayTag The gameplay tag to extract parent tags from
@param UniqueParentTags A list of parent tags that will be added to if necessary

@return true if any tags were added to UniqueParentTags
```

<a id="sym-1431481"></a>

## UGameplayTagsManager::RequestGameplayTagChildren

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 467 · prototype

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagChildren(const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431938)

Комментарий исходника

```
Gets a Tag Container containing the all tags in the hierarchy that are children of this tag. Does not return the original tag

@param GameplayTag					The Tag to use at the parent tag

@return A Tag Container with the supplied tag and all its parents added explicitly
```

<a id="sym-1431482"></a>

## UGameplayTagsManager::RequestGameplayTagDirectParent

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 470 · prototype

```
FGameplayTag UGameplayTagsManager::RequestGameplayTagDirectParent(const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431939)

Комментарий исходника

```
Returns direct parent GameplayTag of this GameplayTag, calling on x.y will return x
```

<a id="sym-1431483"></a>

## UGameplayTagsManager::GetSingleTagContainer

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 473 · function

```
const FGameplayTagContainer * UGameplayTagsManager::GetSingleTagContainer(const FGameplayTag & GameplayTag) const
```

Возвращает результат GetSingleTagContainerPtr с аргументами GameplayTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–476

```
475 Возвращает GetSingleTagContainerPtr(GameplayTag)
```

<a id="sym-1431484"></a>

## UGameplayTagsManager::FindTagNode

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 485 · function

```
TSharedPtr<FGameplayTagNode> UGameplayTagsManager::FindTagNode(const FGameplayTag & GameplayTag) const
```

AST · строки 485–512

```
487 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
489 Объявляет — const TSharedPtr<FGameplayTagNode>* Node = GameplayTagNodeMap.Find(GameplayTag);
491 Если (Node)
493   Возвращает *Node
495 Ветка препроцессора — #if WITH_EDITOR
497   Если (GIsEditor && GameplayTag.IsValid())
499     Объявляет — FGameplayTag RedirectedTag = GameplayTag;
501     Вызывает RedirectSingleGameplayTag(RedirectedTag, nullptr)
503     Записывает в Node значение GameplayTagNodeMap.Find(RedirectedTag)
505     Если (Node)
507       Возвращает *Node
511 Возвращает nullptr
```

<a id="sym-1431485"></a>

## UGameplayTagsManager::FindTagNode

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 521 · function

```
TSharedPtr<FGameplayTagNode> UGameplayTagsManager::FindTagNode(FName TagName) const
```

AST · строки 521–525

```
523 Объявляет — FGameplayTag PossibleTag(TagName);
524 Возвращает FindTagNode(PossibleTag)
```

<a id="sym-1431486"></a>

## UGameplayTagsManager::LoadGameplayTagTables

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 528 · prototype

```
void UGameplayTagsManager::LoadGameplayTagTables(bool bAllowAsyncLoad=false)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431846)

Комментарий исходника

```
Loads the tag tables referenced in the GameplayTagSettings object
```

<a id="sym-1431487"></a>

## UGameplayTagsManager::AddTagIniSearchPath

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 531 · prototype

```
void UGameplayTagsManager::AddTagIniSearchPath(const FString & RootDir,const TSet<FString> * PluginConfigsCache=nullptr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431847)

Комментарий исходника

```
Loads tag inis contained in the specified path, passes an optional PluginConfigCache to speed up disk searches
```

<a id="sym-1431488"></a>

## UGameplayTagsManager::RemoveTagIniSearchPath

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 534 · prototype

```
bool UGameplayTagsManager::RemoveTagIniSearchPath(const FString & RootDir)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431848)

Комментарий исходника

```
Tries to remove the specified search path, will return true if anything was removed
```

<a id="sym-1431489"></a>

## UGameplayTagsManager::GetTagSourceSearchPaths

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 537 · prototype

```
void UGameplayTagsManager::GetTagSourceSearchPaths(TArray<FString> & OutPaths)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431849)

Комментарий исходника

```
Gets all the current directories to look for tag sources in
```

<a id="sym-1431490"></a>

## UGameplayTagsManager::GetNumTagSourceSearchPaths

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 540 · prototype

```
int32 UGameplayTagsManager::GetNumTagSourceSearchPaths()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431850)

Комментарий исходника

```
Gets the number of tag source search paths
```

<a id="sym-1431491"></a>

## UGameplayTagsManager::ConstructGameplayTagTree

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 543 · prototype

```
void UGameplayTagsManager::ConstructGameplayTagTree()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431853)

Комментарий исходника

```
Helper function to construct the gameplay tag tree
```

<a id="sym-1431492"></a>

## UGameplayTagsManager::DestroyGameplayTagTree

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 546 · prototype

```
void UGameplayTagsManager::DestroyGameplayTagTree()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431883)

Комментарий исходника

```
Helper function to destroy the gameplay tag tree
```

<a id="sym-1431493"></a>

## UGameplayTagsManager::SplitGameplayTagFName

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 549 · prototype

```
void UGameplayTagsManager::SplitGameplayTagFName(const FGameplayTag & Tag,TArray<FName> & OutNames) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431941)

Комментарий исходника

```
Splits a tag such as x.y.z into an array of names {x,y,z}
```

<a id="sym-1431494"></a>

## UGameplayTagsManager::RequestAllGameplayTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 552 · prototype

```
void UGameplayTagsManager::RequestAllGameplayTags(FGameplayTagContainer & TagContainer,bool OnlyIncludeDictionaryTags) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431937)

Комментарий исходника

```
Gets the list of all registered tags, setting OnlyIncludeDictionaryTags will exclude implicitly added tags if possible
```

<a id="sym-1431495"></a>

## UGameplayTagsManager::ValidateTagCreation

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 555 · prototype

```
bool UGameplayTagsManager::ValidateTagCreation(FName TagName) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431946)

Комментарий исходника

```
Returns true if if the passed in name is in the tag dictionary and can be created
```

<a id="sym-1431496"></a>

## UGameplayTagsManager::FindTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 558 · prototype

```
const FGameplayTagSource * UGameplayTagsManager::FindTagSource(FName TagSourceName) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431913)

Комментарий исходника

```
Returns the tag source for a given tag source name and type, or null if not found
```

<a id="sym-1431497"></a>

## UGameplayTagsManager::FindTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 561 · prototype

```
FGameplayTagSource * UGameplayTagsManager::FindTagSource(FName TagSourceName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431914)

Комментарий исходника

```
Returns the tag source for a given tag source name and type, or null if not found
```

<a id="sym-1431498"></a>

## UGameplayTagsManager::FindTagSourcesWithType

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 564 · prototype

```
void UGameplayTagsManager::FindTagSourcesWithType(EGameplayTagSourceType TagSourceType,TArray<const FGameplayTagSource * > & OutArray) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431916)

Комментарий исходника

```
Fills in an array with all tag sources of a specific type
```

<a id="sym-1431499"></a>

## UGameplayTagsManager::FindTagsWithSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 566 · prototype

```
void UGameplayTagsManager::FindTagsWithSource(FStringView PackageNameOrPath,TArray<FGameplayTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431915)

<a id="sym-1431500"></a>

## UGameplayTagsManager::GameplayTagsMatchDepth

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 576 · prototype

```
int32 UGameplayTagsManager::GameplayTagsMatchDepth(const FGameplayTag & GameplayTagOne,const FGameplayTag & GameplayTagTwo) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431942)

Комментарий исходника

```
Check to see how closely two FGameplayTags match. Higher values indicate more matching terms in the tags.

@param GameplayTagOne	The first tag to compare
@param GameplayTagTwo	The second tag to compare

@return the length of the longest matching pair
```

<a id="sym-1431501"></a>

## UGameplayTagsManager::GetNumberOfTagNodes

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 582 · prototype

```
int32 UGameplayTagsManager::GetNumberOfTagNodes(const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431944)

Комментарий исходника

```
Returns the number of parents a particular gameplay tag has.  Useful as a quick way to determine which tags may
be more "specific" than other tags without comparing whether they are in the same hierarchy or anything else.
Example: "TagA.SubTagA" has 2 Tag Nodes.  "TagA.SubTagA.LeafTagA" has 3 Tag Nodes.
```

<a id="sym-1431502"></a>

## UGameplayTagsManager::ShouldImportTagsFromINI

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 585 · prototype

```
bool UGameplayTagsManager::ShouldImportTagsFromINI() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431861)

Комментарий исходника

```
Returns true if we should import tags from UGameplayTagsSettings objects (configured by INI files)
```

<a id="sym-1431503"></a>

## UGameplayTagsManager::ShouldWarnOnInvalidTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 588 · function

```
bool UGameplayTagsManager::ShouldWarnOnInvalidTags() const
```

AST · строки 588–591

```
590 Возвращает bShouldWarnOnInvalidTags
```

<a id="sym-1431504"></a>

## UGameplayTagsManager::ShouldClearInvalidTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 595 · function

```
bool UGameplayTagsManager::ShouldClearInvalidTags() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 595–598

```
597 Возвращает false
```

<a id="sym-1431505"></a>

## UGameplayTagsManager::ShouldUseFastReplication

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 601 · function

```
bool UGameplayTagsManager::ShouldUseFastReplication() const
```

AST · строки 601–604

```
603 Возвращает bUseFastReplication
```

<a id="sym-1431506"></a>

## UGameplayTagsManager::ShouldUseDynamicReplication

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 607 · function

```
bool UGameplayTagsManager::ShouldUseDynamicReplication() const
```

AST · строки 607–610

```
609 Возвращает !bUseFastReplication && bUseDynamicReplication
```

<a id="sym-1431507"></a>

## UGameplayTagsManager::ShouldUnloadTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 613 · prototype

```
bool UGameplayTagsManager::ShouldUnloadTags() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431862)

Комментарий исходника

```
If we are allowed to unload tags
```

<a id="sym-1431508"></a>

## UGameplayTagsManager::SetShouldUnloadTagsOverride

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 616 · prototype

```
void UGameplayTagsManager::SetShouldUnloadTagsOverride(bool bShouldUnloadTags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431863)

Комментарий исходника

```
Pushes an override that supersedes bShouldAllowUnloadingTags to allow/disallow unloading of GameplayTags in controlled scenarios
```

<a id="sym-1431509"></a>

## UGameplayTagsManager::ClearShouldUnloadTagsOverride

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 619 · prototype

```
void UGameplayTagsManager::ClearShouldUnloadTagsOverride()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431864)

Комментарий исходника

```
Clears runtime overrides, reverting to bShouldAllowUnloadingTags when determining GameplayTags unload behavior
```

<a id="sym-1431510"></a>

## UGameplayTagsManager::SetShouldDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 622 · prototype

```
void UGameplayTagsManager::SetShouldDeferGameplayTagTreeRebuilds(bool bShouldDeferRebuilds)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431865)

Комментарий исходника

```
Pushes an override that suppresses calls to HandleGameplayTagTreeChanged that would result in a complete rebuild of the GameplayTag tree
```

<a id="sym-1431511"></a>

## UGameplayTagsManager::ClearShouldDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 625 · prototype

```
void UGameplayTagsManager::ClearShouldDeferGameplayTagTreeRebuilds(bool bRebuildTree)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431866)

Комментарий исходника

```
Stops suppressing GameplayTag tree rebuilds and (optionally) rebuilds the tree
```

<a id="sym-1431512"></a>

## UGameplayTagsManager::PushDeferOnGameplayTagTreeChangedBroadcast

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 628 · prototype

```
void UGameplayTagsManager::PushDeferOnGameplayTagTreeChangedBroadcast()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431857)

Комментарий исходника

```
Temporarily disables IGameplayTagsModule::OnGameplayTagTreeChanged callback for changes to the gameplay tag tree. This does not stop it from actually rebuilding the tree
```

<a id="sym-1431513"></a>

## UGameplayTagsManager::PopDeferOnGameplayTagTreeChangedBroadcast

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 631 · prototype

```
void UGameplayTagsManager::PopDeferOnGameplayTagTreeChangedBroadcast()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431858)

Комментарий исходника

```
Re-enables OnGameplayTagTreeChanged callbacks, there must be one call to this function for every Push. This will execute callbacks immediately if they were deferred
```

<a id="sym-1431514"></a>

## UGameplayTagsManager::GetNetworkGameplayTagNodeIndexHash

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 634 · function

```
uint32 UGameplayTagsManager::GetNetworkGameplayTagNodeIndexHash() const
```

AST · строки 634–634

```
634 Вызывает VerifyNetworkIndex()
634 Возвращает NetworkGameplayTagNodeIndexHash
```

<a id="sym-1431515"></a>

## UGameplayTagsManager::GetRestrictedTagConfigFiles

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 637 · prototype

```
void UGameplayTagsManager::GetRestrictedTagConfigFiles(TArray<FString> & RestrictedConfigFiles) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431867)

Комментарий исходника

```
Returns a list of the ini files that contain restricted tags
```

<a id="sym-1431516"></a>

## UGameplayTagsManager::GetRestrictedTagSources

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 640 · prototype

```
void UGameplayTagsManager::GetRestrictedTagSources(TArray<const FGameplayTagSource * > & Sources) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431868)

Комментарий исходника

```
Returns a list of the source files that contain restricted tags
```

<a id="sym-1431517"></a>

## UGameplayTagsManager::GetOwnersForTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 643 · prototype

```
void UGameplayTagsManager::GetOwnersForTagSource(const FString & SourceName,TArray<FString> & OutOwners) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431869)

Комментарий исходника

```
Returns a list of the owners for a restricted tag config file. May be empty
```

<a id="sym-1431518"></a>

## UGameplayTagsManager::GameplayTagContainerLoaded

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 646 · prototype

```
void UGameplayTagsManager::GameplayTagContainerLoaded(FGameplayTagContainer & Container,FProperty * SerializingProperty) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431870)

Комментарий исходника

```
Notification that a tag container has been loaded via serialize
```

<a id="sym-1431519"></a>

## UGameplayTagsManager::SingleGameplayTagLoaded

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 649 · prototype

```
void UGameplayTagsManager::SingleGameplayTagLoaded(FGameplayTag & Tag,FProperty * SerializingProperty) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431871)

Комментарий исходника

```
Notification that a gameplay tag has been loaded via serialize
```

<a id="sym-1431520"></a>

## UGameplayTagsManager::RedirectTagsForContainer

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 652 · prototype

```
void UGameplayTagsManager::RedirectTagsForContainer(FGameplayTagContainer & Container,FProperty * SerializingProperty) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431872)

Комментарий исходника

```
Handles redirectors for an entire container, will also error on invalid tags
```

<a id="sym-1431521"></a>

## UGameplayTagsManager::RedirectSingleGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 655 · prototype

```
void UGameplayTagsManager::RedirectSingleGameplayTag(FGameplayTag & Tag,FProperty * SerializingProperty) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431873)

Комментарий исходника

```
Handles redirectors for a single tag, will also error on invalid tag. This is only called for when individual tags are serialized on their own
```

<a id="sym-1431522"></a>

## UGameplayTagsManager::ImportSingleGameplayTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 658 · prototype

```
bool UGameplayTagsManager::ImportSingleGameplayTag(FGameplayTag & Tag,FName ImportedTagName,bool bImportFromSerialize=false) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431874)

Комментарий исходника

```
Handles establishing a single tag from an imported tag name (accounts for redirects too). Called when tags are imported via text.
```

<a id="sym-1431523"></a>

## UGameplayTagsManager::GetTagNameFromNetIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 661 · prototype

```
FName UGameplayTagsManager::GetTagNameFromNetIndex(FGameplayTagNetIndex Index) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431855)

Комментарий исходника

```
Gets a tag name from net index and vice versa, used for replication efficiency
```

<a id="sym-1431524"></a>

## UGameplayTagsManager::GetNetIndexFromTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 662 · prototype

```
FGameplayTagNetIndex UGameplayTagsManager::GetNetIndexFromTag(const FGameplayTag & InTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431856)

<a id="sym-1431525"></a>

## UGameplayTagsManager::GetNetIndexTrueBitNum

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 665 · function

```
int32 UGameplayTagsManager::GetNetIndexTrueBitNum() const
```

AST · строки 665–665

```
665 Вызывает VerifyNetworkIndex()
665 Возвращает NetIndexTrueBitNum
```

<a id="sym-1431526"></a>

## UGameplayTagsManager::GetNetIndexFirstBitSegment

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 668 · function

```
int32 UGameplayTagsManager::GetNetIndexFirstBitSegment() const
```

AST · строки 668–668

```
668 Вызывает VerifyNetworkIndex()
668 Возвращает NetIndexFirstBitSegment
```

<a id="sym-1431527"></a>

## UGameplayTagsManager::GetInvalidTagNetIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 671 · function

```
FGameplayTagNetIndex UGameplayTagsManager::GetInvalidTagNetIndex() const
```

AST · строки 671–671

```
671 Вызывает VerifyNetworkIndex()
671 Возвращает InvalidTagNetIndex
```

<a id="sym-1431528"></a>

## UGameplayTagsManager::GetNetworkGameplayTagNodeIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 673 · function

```
const TArray<TSharedPtr<FGameplayTagNode>> & UGameplayTagsManager::GetNetworkGameplayTagNodeIndex() const
```

Границы Ctags · строки 673–673

```
673 Вызывает VerifyNetworkIndex()
673 Возвращает NetworkGameplayTagNodeIndex
```

<a id="sym-1431529"></a>

## UGameplayTagsManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 675 · prototype

```
UGameplayTagsManager::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnGameplayTagLoaded,const FGameplayTag &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1431530"></a>

## UGameplayTagsManager::GetFilteredGameplayRootTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 695 · prototype

```
void UGameplayTagsManager::GetFilteredGameplayRootTags(const FString & InFilterString,TArray<TSharedPtr<FGameplayTagNode>> & OutTagArray) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431891)

Комментарий исходника

```
Gets a Filtered copy of the GameplayRootTags Array based on the comma delimited filter string passed in
```

<a id="sym-1431531"></a>

## UGameplayTagsManager::GetCategoriesMetaFromPropertyHandle

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 698 · prototype

```
FString UGameplayTagsManager::GetCategoriesMetaFromPropertyHandle(TSharedPtr<class IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431892)

Комментарий исходника

```
Returns "Categories" meta property from given handle, used for filtering by tag widget
```

<a id="sym-1431532"></a>

## UGameplayTagsManager::StaticGetCategoriesMetaFromPropertyHandle

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 701 · prototype

```
FString UGameplayTagsManager::StaticGetCategoriesMetaFromPropertyHandle(TSharedPtr<class IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431893)

Комментарий исходника

```
Helper function, made to be called by custom OnGetCategoriesMetaFromPropertyHandle handlers
```

<a id="sym-1431533"></a>

## UGameplayTagsManager::GetCategoriesMetaFromField

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 705 · function

```
FString UGameplayTagsManager::GetCategoriesMetaFromField(TFieldType * Field)
```

AST · строки 705–717

```
707 Вызывает check(Field)
708 Если (Field->HasMetaData(NAME_Categories))
710   Возвращает Field->GetMetaData(NAME_Categories)
712 Иначе
712   Если (Field->HasMetaData(NAME_GameplayTagFilter))
714     Возвращает Field->GetMetaData(NAME_GameplayTagFilter)
716 Возвращает FString()
```

<a id="sym-1431534"></a>

## UGameplayTagsManager::GetCategoriesMetaFromFunction

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 720 · prototype

```
FString UGameplayTagsManager::GetCategoriesMetaFromFunction(const UFunction * Func,FName ParamName=NAME_None)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431894)

Комментарий исходника

```
Returns "GameplayTagFilter" meta property from given function, used for filtering by tag widget for any parameters of the function that end up as BP pins
```

<a id="sym-1431535"></a>

## UGameplayTagsManager::GetAllTagsFromSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 723 · prototype

```
void UGameplayTagsManager::GetAllTagsFromSource(FName TagSource,TArray<TSharedPtr<FGameplayTagNode>> & OutTagArray) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431895)

Комментарий исходника

```
Gets a list of all gameplay tag nodes added by the specific source
```

<a id="sym-1431536"></a>

## UGameplayTagsManager::IsDictionaryTag

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 726 · prototype

```
bool UGameplayTagsManager::IsDictionaryTag(FName TagName) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431896)

Комментарий исходника

```
Returns true if this tag was explicitly registered, this is false for implictly added parent tags
```

<a id="sym-1431537"></a>

## UGameplayTagsManager::GetTagEditorData

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 729 · prototype

```
bool UGameplayTagsManager::GetTagEditorData(FName TagName,FString & OutComment,FName & OutFirstTagSource,bool & bOutIsTagExplicit,bool & bOutIsRestrictedTag,bool & bOutAllowNonRestrictedChildren) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431897)

Комментарий исходника

```
Returns information about tag. If not found return false
```

<a id="sym-1431538"></a>

## UGameplayTagsManager::GetTagEditorData

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 732 · prototype

```
bool UGameplayTagsManager::GetTagEditorData(FName TagName,FString & OutComment,TArray<FName> & OutTagSources,bool & bOutIsTagExplicit,bool & bOutIsRestrictedTag,bool & bOutAllowNonRestrictedChildren) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431898)

Комментарий исходника

```
Returns information about tag. If not found return false
```

<a id="sym-1431539"></a>

## UGameplayTagsManager::EditorRefreshGameplayTagTree

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 741 · prototype

```
void UGameplayTagsManager::EditorRefreshGameplayTagTree()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431899)

Комментарий исходника

```
Refresh the gameplaytag tree due to an editor change
```

<a id="sym-1431540"></a>

## UGameplayTagsManager::SuspendEditorRefreshGameplayTagTree

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 744 · prototype

```
void UGameplayTagsManager::SuspendEditorRefreshGameplayTagTree(FGuid SuspendToken)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431900)

Комментарий исходника

```
Suspends EditorRefreshGameplayTagTree requests
```

<a id="sym-1431541"></a>

## UGameplayTagsManager::ResumeEditorRefreshGameplayTagTree

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 747 · prototype

```
void UGameplayTagsManager::ResumeEditorRefreshGameplayTagTree(FGuid SuspendToken)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431901)

Комментарий исходника

```
Resumes EditorRefreshGameplayTagTree requests; triggers a refresh if a request was made while it was suspended
```

<a id="sym-1431542"></a>

## UGameplayTagsManager::RequestGameplayTagChildrenInDictionary

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 750 · prototype

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagChildrenInDictionary(const FGameplayTag & GameplayTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431902)

Комментарий исходника

```
Gets a Tag Container containing all of the tags in the hierarchy that are children of this tag, and were explicitly added to the dictionary
```

<a id="sym-1431543"></a>

## UGameplayTagsManager::RequestGameplayTagDirectDescendantsInDictionary

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 753 · prototype

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagDirectDescendantsInDictionary(const FGameplayTag & GameplayTag,EGameplayTagSelectionType SelectionType) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431903)

Комментарий исходника

```
Gets a Tag Container containing all of the tags in the hierarchy that are children of this tag, were explicitly added to the dictionary, and do not have any explicitly added tags between them and the specified tag
```

<a id="sym-1431544"></a>

## UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 757 · prototype

```
UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGameplayTagDoubleClickedEditor,FGameplayTag,FSimpleMulticastDelegate &)
```

Явное объявление · строки 757–757

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGameplayTagDoubleClickedEditor,FGameplayTag,FSimpleMulticastDelegate &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1431545"></a>

## UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 761 · prototype

```
UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnGetCategoriesMetaFromPropertyHandle,TSharedPtr<IPropertyHandle>,FString &)
```

Явное объявление · строки 761–761

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGetCategoriesMetaFromPropertyHandle,TSharedPtr<IPropertyHandle>,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1431546"></a>

## UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 765 · prototype

```
UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnFilterGameplayTagChildren,const FString &,TSharedPtr<FGameplayTagNode> &,bool &)
```

Явное объявление · строки 765–765

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterGameplayTagChildren,const FString &,TSharedPtr<FGameplayTagNode> &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1431547"></a>

## UGameplayTagsManager::FFilterGameplayTagContext::FFilterGameplayTagContext

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 781 · function

```
UGameplayTagsManager::FFilterGameplayTagContext::FFilterGameplayTagContext(const FString & InFilterString,const TSharedPtr<FGameplayTagNode> & InTagNode,const FGameplayTagSource * InTagSource,const TSharedPtr<IPropertyHandle> & InReferencingPropertyHandle)
```

AST · строки 781–783

```
782 Инициализирует — : FilterString(InFilterString), TagNode(InTagNode), TagSource(InTagSource), ReferencingPropertyHandle(InReferencingPropertyHandle)
783 Пустое тело функции.
```

<a id="sym-1431548"></a>

## UGameplayTagsManager::FFilterGameplayTagContext::FFilterGameplayTagContext

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 785 · function

```
UGameplayTagsManager::FFilterGameplayTagContext::FFilterGameplayTagContext(const TSharedPtr<FGameplayTagNode> & InTagNode,const FGameplayTagSource * InTagSource,const TArray<FAssetData> & InTagSourceAssets,const FString & InFilterString=FString ())
```

AST · строки 785–787

```
786 Инициализирует — : FilterString(InFilterString), TagNode(InTagNode), TagSource(InTagSource), TagSourceAssets(InTagSourceAssets)
787 Пустое тело функции.
```

<a id="sym-1431549"></a>

## UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 794 · prototype

```
UGameplayTagsManager::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnFilterGameplayTag,const FFilterGameplayTagContext &,bool &)
```

Явное объявление · строки 794–794

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnFilterGameplayTag,const FFilterGameplayTagContext &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1431550"></a>

## UGameplayTagsManager::NotifyGameplayTagDoubleClickedEditor

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 797 · prototype

```
void UGameplayTagsManager::NotifyGameplayTagDoubleClickedEditor(FString TagName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431904)

<a id="sym-1431551"></a>

## UGameplayTagsManager::ShowGameplayTagAsHyperLinkEditor

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 799 · prototype

```
bool UGameplayTagsManager::ShowGameplayTagAsHyperLinkEditor(FString TagName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431905)

<a id="sym-1431552"></a>

## UGameplayTagsManager::CreateCookDependency

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 807 · prototype

```
UE::Cook::FCookDependency UGameplayTagsManager::CreateCookDependency(const FGameplayTag & Tag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431908)

Комментарий исходника

```
Used for incremental cooking. Create an FCookDependency for a gameplay tag.
Packages that pass this dependency to AddCookLoadDependency or AddCookSaveDependency in their OnCookEvent or
(if Ar.IsCooking()) Serialize function will be invalidated and recooked by the incremental cook whenever those
tags change.
```

<a id="sym-1431553"></a>

## UGameplayTagsManager::AppendDependencyHash

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 809 · prototype

```
void UGameplayTagsManager::AppendDependencyHash(const FName & TagName,FBlake3 & OutHasher) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431909)

<a id="sym-1431554"></a>

## UGameplayTagsManager::DumpSources

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 812 · prototype

```
void UGameplayTagsManager::DumpSources(FOutputDevice & Out) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431947)

Комментарий исходника

```
Implementation of console command GameplayTags.DumpSources
```

<a id="sym-1431555"></a>

## UGameplayTagsManager::PrintReplicationIndices

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 815 · prototype

```
void UGameplayTagsManager::PrintReplicationIndices()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431887)

<a id="sym-1431556"></a>

## UGameplayTagsManager::GetNumGameplayTagNodes

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 816 · function

```
int32 UGameplayTagsManager::GetNumGameplayTagNodes() const
```

Возвращает результат GameplayTagNodeMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 816–816

```
816 Возвращает GameplayTagNodeMap.Num()
```

<a id="sym-1431557"></a>

## UGameplayTagsManager::PrintReplicationFrequencyReport

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 821 · prototype

```
void UGameplayTagsManager::PrintReplicationFrequencyReport()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431888)

<a id="sym-1431558"></a>

## UGameplayTagsManager::NotifyTagReplicated

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 822 · prototype

```
void UGameplayTagsManager::NotifyTagReplicated(FGameplayTag Tag,bool WasInContainer)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431889)

<a id="sym-1431559"></a>

## UGameplayTagsManager::InitializeManager

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 832 · prototype

```
void UGameplayTagsManager::InitializeManager()
```

Комментарий исходника

```
Initializes the manager
```

<a id="sym-1431560"></a>

## UGameplayTagsManager::OnDoneAddingNativeTagsDelegate

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 835 · prototype

```
FSimpleMulticastDelegate & UGameplayTagsManager::OnDoneAddingNativeTagsDelegate()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431931)

Комментарий исходника

```
finished loading/adding native tags
```

<a id="sym-1431561"></a>

## UGameplayTagsManager::GetSingleTagContainerPtr

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 854 · function

```
const FGameplayTagContainer * UGameplayTagsManager::GetSingleTagContainerPtr(const FGameplayTag & GameplayTag) const
```

AST · строки 854–880

```
857 Объявляет — const TSharedPtr<FGameplayTagNode>* Node = GameplayTagNodeMap.Find(GameplayTag);
859 Если (Node)
861   Возвращает &(*Node)->GetSingleTagContainer()
863 Ветка препроцессора — #if WITH_EDITOR
865   Если (GIsEditor && GameplayTag.IsValid())
867     Объявляет — FGameplayTag RedirectedTag = GameplayTag;
869     Вызывает RedirectSingleGameplayTag(RedirectedTag, nullptr)
871     Записывает в Node значение GameplayTagNodeMap.Find(RedirectedTag)
873     Если (Node)
875       Возвращает &(*Node)->GetSingleTagContainer()
879 Возвращает nullptr
```

<a id="sym-1431562"></a>

## UGameplayTagsManager::InsertTagIntoNodeArray

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 898 · prototype

```
int32 UGameplayTagsManager::InsertTagIntoNodeArray(FName Tag,FName FullTag,TSharedPtr<FGameplayTagNode> ParentNode,TArray<TSharedPtr<FGameplayTagNode>> & NodeArray,FName SourceName,const FString & DevComment,bool bIsExplicitTag,bool bIsRestrictedTag,bool bAllowNonRestrictedChildren)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431884)

Комментарий исходника

```
Helper function to insert a tag into a tag node array

@param Tag							Short name of tag to insert
@param FullTag						Full tag, passed in for performance
@param ParentNode					Parent node, if any, for the tag
@param NodeArray						Node array to insert the new node into, if necessary (if the tag already exists, no insertion will occur)
@param SourceName					File tag was added from
@param DevComment					Comment from developer about this tag
@param bIsExplicitTag				Is the tag explicitly defined or is it implied by the existence of a child tag
@param bIsRestrictedTag				Is the tag a restricted tag or a regular gameplay tag
@param bAllowNonRestrictedChildren	If the tag is a restricted tag, can it have regular gameplay tag children or should all of its children be restricted tags as well?

@return Index of the node of the tag
```

<a id="sym-1431563"></a>

## UGameplayTagsManager::PopulateTreeFromDataTable

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 901 · prototype

```
void UGameplayTagsManager::PopulateTreeFromDataTable(class UDataTable * Table)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431877)

Комментарий исходника

```
Helper function to populate the tag tree from each table
```

<a id="sym-1431564"></a>

## UGameplayTagsManager::AddTagTableRow

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 903 · prototype

```
void UGameplayTagsManager::AddTagTableRow(const FGameplayTagTableRow & TagRow,FName SourceName,bool bIsRestrictedTag=false)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431878)

<a id="sym-1431565"></a>

## UGameplayTagsManager::AddChildrenTags

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 905 · prototype

```
void UGameplayTagsManager::AddChildrenTags(FGameplayTagContainer & TagContainer,TSharedPtr<FGameplayTagNode> GameplayTagNode,bool RecurseAll=true,bool OnlyIncludeDictionaryTags=false) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431940)

<a id="sym-1431566"></a>

## UGameplayTagsManager::AddRestrictedGameplayTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 907 · prototype

```
void UGameplayTagsManager::AddRestrictedGameplayTagSource(const FString & FileName)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431851)

<a id="sym-1431567"></a>

## UGameplayTagsManager::AddTagsFromAdditionalLooseIniFiles

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 909 · prototype

```
void UGameplayTagsManager::AddTagsFromAdditionalLooseIniFiles(const TArray<FString> & IniFileList)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431852)

<a id="sym-1431568"></a>

## UGameplayTagsManager::GetAllParentNodeNames

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 918 · prototype

```
void UGameplayTagsManager::GetAllParentNodeNames(TSet<FName> & NamesList,TSharedPtr<FGameplayTagNode> GameplayTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431945)

Комментарий исходника

```
Helper function for GameplayTagsMatch to get all parents when doing a parent match,
NOTE: Must never be made public as it uses the FNames which should never be exposed

@param NameList		The list we are adding all parent complete names too
@param GameplayTag	The current Tag we are adding to the list
```

<a id="sym-1431569"></a>

## UGameplayTagsManager::FindOrAddTagSource

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 921 · prototype

```
FGameplayTagSource * UGameplayTagsManager::FindOrAddTagSource(FName TagSourceName,EGameplayTagSourceType SourceType,const FString & RootDirToUse=FString ())
```

[Разбор связанной реализации](symbols-1432.md#sym-1431917)

Комментарий исходника

```
Returns the tag source for a given tag source name, or null if not found
```

<a id="sym-1431570"></a>

## UGameplayTagsManager::ConstructNetIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 924 · prototype

```
void UGameplayTagsManager::ConstructNetIndex()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431854)

Комментарий исходника

```
Constructs the net indices for each tag
```

<a id="sym-1431571"></a>

## UGameplayTagsManager::MarkChildrenOfNodeConflict

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 927 · prototype

```
void UGameplayTagsManager::MarkChildrenOfNodeConflict(TSharedPtr<FGameplayTagNode> CurNode)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431879)

Комментарий исходника

```
Marks all of the nodes that descend from CurNode as having an ancestor node that has a source conflict.
```

<a id="sym-1431572"></a>

## UGameplayTagsManager::VerifyNetworkIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 929 · function

```
void UGameplayTagsManager::VerifyNetworkIndex() const
```

AST · строки 929–939

```
931 Если (!bUseFastReplication)
933   Вызывает UE_LOGF(LogGameplayTags, Warning, "%s called when not using FastReplication (not rebuilding the fast replication cache)", __func__)
935 Иначе
935   Если (bNetworkIndexInvalidated)
937     Вызывает const_cast<UGameplayTagsManager*>(this)->ConstructNetIndex()
```

<a id="sym-1431573"></a>

## UGameplayTagsManager::InvalidateNetworkIndex

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 941 · function

```
void UGameplayTagsManager::InvalidateNetworkIndex()
```

Выполняет присваивание bNetworkIndexInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 941–941

```
941 Записывает в bNetworkIndexInvalidated значение true
```

<a id="sym-1431574"></a>

## UGameplayTagsManager::BroadcastOnGameplayTagTreeChanged

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 944 · prototype

```
void UGameplayTagsManager::BroadcastOnGameplayTagTreeChanged()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431880)

Комментарий исходника

```
Called in both editor and game when the tag tree changes during startup or editing
```

<a id="sym-1431575"></a>

## UGameplayTagsManager::HandleGameplayTagTreeChanged

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 947 · prototype

```
void UGameplayTagsManager::HandleGameplayTagTreeChanged(bool bRecreateTree)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431881)

Комментарий исходника

```
Call after modifying the tag tree nodes, this will either call the full editor refresh or a limited game refresh
```

<a id="sym-1431576"></a>

## UGameplayTagsManager::HandleModuleObjectsLoaded

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 950 · prototype

```
void UGameplayTagsManager::HandleModuleObjectsLoaded(FName InModuleName,bool bCanProcessNewlyLoadedObjects)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431934)

Комментарий исходника

```
Handles pending tag changes
```

<a id="sym-1431577"></a>

## UGameplayTagsManager::PushDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 953 · prototype

```
void UGameplayTagsManager::PushDeferGameplayTagTreeRebuilds()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431859)

Комментарий исходника

```
Temporarily disables any game or editor rebuilds of the gameplay tag tree, this should only be used when making multiple tag changes at once
```

<a id="sym-1431578"></a>

## UGameplayTagsManager::PopDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 956 · prototype

```
void UGameplayTagsManager::PopDeferGameplayTagTreeRebuilds()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431860)

Комментарий исходника

```
Re-enables game and editor rebuilds of the gameplay tag tree, there must be one call to this function for every Push. This will rebuild the tree immediately if it was deferred
```

<a id="sym-1431579"></a>

## UGameplayTagsManager::CreateGameplayTagCookDependency

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 960 · prototype

```
GameplayTagUtil::FGameplayTagCookDependency UGameplayTagsManager::CreateGameplayTagCookDependency(const FGameplayTag & Tag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431910)

<a id="sym-1431580"></a>

## UGameplayTagsManager::ValidateGameplayTagCookDependencies

Source/Runtime/GameplayTags/Classes/GameplayTagsManager.h, строка 962 · prototype

```
void UGameplayTagsManager::ValidateGameplayTagCookDependencies(const FCbFieldViewIterator & Args,UE::Cook::FCookDependencyContext & Context) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431911)

<a id="sym-1431581"></a>

## FGameplayTagCategoryRemap::GENERATED_USTRUCT_BODY

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 18 · prototype

```
FGameplayTagCategoryRemap::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1431582"></a>

## operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 26 · function

```
bool operator ==(const FGameplayTagCategoryRemap & A,const FGameplayTagCategoryRemap & B)
```

AST · строки 26–29

```
28 Возвращает A.BaseCategory == B.BaseCategory && A.RemapCategories == B.RemapCategories
```

<a id="sym-1431583"></a>

## UGameplayTagsList::SortTags

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 51 · prototype

```
void UGameplayTagsList::SortTags()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431965)

Комментарий исходника

```
Sorts tags alphabetically
```

<a id="sym-1431584"></a>

## URestrictedGameplayTagsList::SortTags

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 69 · prototype

```
void URestrictedGameplayTagsList::SortTags()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431967)

Комментарий исходника

```
Sorts tags alphabetically
```

<a id="sym-1431585"></a>

## FRestrictedConfigInfo::operator ==

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 84 · prototype

```
bool FRestrictedConfigInfo::operator ==(const FRestrictedConfigInfo & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431968)

<a id="sym-1431586"></a>

## FRestrictedConfigInfo::operator !=

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 85 · prototype

```
bool FRestrictedConfigInfo::operator !=(const FRestrictedConfigInfo & Other) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431969)

<a id="sym-1431587"></a>

## UGameplayTagsSettings::PreEditChange

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 182 · prototype

```
void UGameplayTagsSettings::PreEditChange(FProperty * PropertyThatWillChange)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431971)

<a id="sym-1431588"></a>

## UGameplayTagsSettings::PostEditChangeProperty

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 183 · prototype

```
void UGameplayTagsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431972)

<a id="sym-1431589"></a>

## UGameplayTagsDeveloperSettings::GetCategoryName

Source/Runtime/GameplayTags/Classes/GameplayTagsSettings.h, строка 197 · prototype

```
FName UGameplayTagsDeveloperSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431974)

<a id="sym-1431590"></a>

## UBlueprintGameplayTagLibrary::UBlueprintGameplayTagLibrary

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 10 · function

```
UBlueprintGameplayTagLibrary::UBlueprintGameplayTagLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1431591"></a>

## UBlueprintGameplayTagLibrary::MatchesTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 15 · function

```
bool UBlueprintGameplayTagLibrary::MatchesTag(FGameplayTag TagOne,FGameplayTag TagTwo,bool bExactMatch)
```

AST · строки 15–23

```
17 Если (bExactMatch)
19   Возвращает TagOne.MatchesTagExact(TagTwo)
22 Возвращает TagOne.MatchesTag(TagTwo)
```

<a id="sym-1431592"></a>

## UBlueprintGameplayTagLibrary::MatchesAnyTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 25 · function

```
bool UBlueprintGameplayTagLibrary::MatchesAnyTags(FGameplayTag TagOne,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

AST · строки 25–32

```
27 Если (bExactMatch)
29   Возвращает TagOne.MatchesAnyExact(OtherContainer)
31 Возвращает TagOne.MatchesAny(OtherContainer)
```

<a id="sym-1431593"></a>

## UBlueprintGameplayTagLibrary::EqualEqual_GameplayTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 34 · function

```
bool UBlueprintGameplayTagLibrary::EqualEqual_GameplayTag(FGameplayTag A,FGameplayTag B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 34–37

```
36 Возвращает A == B
```

<a id="sym-1431594"></a>

## UBlueprintGameplayTagLibrary::NotEqual_GameplayTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 39 · function

```
bool UBlueprintGameplayTagLibrary::NotEqual_GameplayTag(FGameplayTag A,FGameplayTag B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 39–42

```
41 Возвращает A != B
```

<a id="sym-1431595"></a>

## UBlueprintGameplayTagLibrary::IsGameplayTagValid

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 44 · function

```
bool UBlueprintGameplayTagLibrary::IsGameplayTagValid(FGameplayTag GameplayTag)
```

Возвращает результат GameplayTag.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает GameplayTag.IsValid()
```

<a id="sym-1431596"></a>

## UBlueprintGameplayTagLibrary::GetTagName

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 49 · function

```
FName UBlueprintGameplayTagLibrary::GetTagName(const FGameplayTag & GameplayTag)
```

Возвращает результат GameplayTag.GetTagName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает GameplayTag.GetTagName()
```

<a id="sym-1431597"></a>

## UBlueprintGameplayTagLibrary::MakeLiteralGameplayTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 54 · function

```
FGameplayTag UBlueprintGameplayTagLibrary::MakeLiteralGameplayTag(FGameplayTag Value)
```

AST · строки 54–57

```
56 Возвращает Value
```

<a id="sym-1431598"></a>

## UBlueprintGameplayTagLibrary::GetNumGameplayTagsInContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 59 · function

```
int32 UBlueprintGameplayTagLibrary::GetNumGameplayTagsInContainer(const FGameplayTagContainer & TagContainer)
```

Возвращает результат TagContainer.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TagContainer.Num()
```

<a id="sym-1431599"></a>

## UBlueprintGameplayTagLibrary::HasTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 64 · function

```
bool UBlueprintGameplayTagLibrary::HasTag(const FGameplayTagContainer & TagContainer,FGameplayTag Tag,bool bExactMatch)
```

AST · строки 64–71

```
66 Если (bExactMatch)
68   Возвращает TagContainer.HasTagExact(Tag)
70 Возвращает TagContainer.HasTag(Tag)
```

<a id="sym-1431600"></a>

## UBlueprintGameplayTagLibrary::HasAnyTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 73 · function

```
bool UBlueprintGameplayTagLibrary::HasAnyTags(const FGameplayTagContainer & TagContainer,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

AST · строки 73–80

```
75 Если (bExactMatch)
77   Возвращает TagContainer.HasAnyExact(OtherContainer)
79 Возвращает TagContainer.HasAny(OtherContainer)
```

<a id="sym-1431601"></a>

## UBlueprintGameplayTagLibrary::HasAllTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 82 · function

```
bool UBlueprintGameplayTagLibrary::HasAllTags(const FGameplayTagContainer & TagContainer,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

AST · строки 82–89

```
84 Если (bExactMatch)
86   Возвращает TagContainer.HasAllExact(OtherContainer)
88 Возвращает TagContainer.HasAll(OtherContainer)
```

<a id="sym-1431602"></a>

## UBlueprintGameplayTagLibrary::Filter

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 91 · function

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::Filter(const FGameplayTagContainer & TagContainer,const FGameplayTagContainer & OtherContainer,bool bExactMatch)
```

AST · строки 91–98

```
93 Если (bExactMatch)
95   Возвращает TagContainer.FilterExact(OtherContainer)
97 Возвращает TagContainer.Filter(OtherContainer)
```

<a id="sym-1431603"></a>

## UBlueprintGameplayTagLibrary::IsTagQueryEmpty

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 100 · function

```
bool UBlueprintGameplayTagLibrary::IsTagQueryEmpty(const FGameplayTagQuery & TagQuery)
```

Возвращает результат TagQuery.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает TagQuery.IsEmpty()
```

<a id="sym-1431604"></a>

## UBlueprintGameplayTagLibrary::DoesContainerMatchTagQuery

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 105 · function

```
bool UBlueprintGameplayTagLibrary::DoesContainerMatchTagQuery(const FGameplayTagContainer & TagContainer,const FGameplayTagQuery & TagQuery)
```

Возвращает результат TagQuery.Matches с аргументами TagContainer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 105–108

```
107 Возвращает TagQuery.Matches(TagContainer)
```

<a id="sym-1431605"></a>

## UBlueprintGameplayTagLibrary::GetAllActorsOfClassMatchingTagQuery

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 110 · function

```
void UBlueprintGameplayTagLibrary::GetAllActorsOfClassMatchingTagQuery(UObject * WorldContextObject,TSubclassOf<AActor> ActorClass,const FGameplayTagQuery & GameplayTagQuery,TArray<AActor * > & OutActors)
```

AST · строки 110–153

```
115 Вызывает OutActors.Empty()
117 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
120 Если (ActorClass && World)
122   Объявляет — bool bHasLoggedMissingInterface = false;
123   Цикл — for (TActorIterator<AActor> It(World, ActorClass); It; ++It)
125     Объявляет — AActor* Actor = *It;
126     Вызывает check(Actor != nullptr)
127     Если (IsValid(Actor))
129       Объявляет — IGameplayTagAssetInterface* GameplayTagAssetInterface = Cast<IGameplayTagAssetInterface>(Actor);
130       Если (GameplayTagAssetInterface != nullptr)
132         Объявляет — FGameplayTagContainer OwnedGameplayTags;
133         Вызывает GameplayTagAssetInterface->GetOwnedGameplayTags(OwnedGameplayTags)
135         Если (OwnedGameplayTags.MatchesQuery(GameplayTagQuery))
137           Вызывает OutActors.Add(Actor)
140       Иначе
142         Если (!bHasLoggedMissingInterface)
144           Вызывает UE_LOGF(LogGameplayTags, Warning, "At least one actor (%ls) of class %ls does not implement IGameplTagAssetInterface.  Unable to find owned tags, so cannot determine if actor matches gameplay tag query.  Presuming it does not.", *Actor->GetName(), *ActorClass->GetName())
147           Записывает в bHasLoggedMissingInterface значение true
```

<a id="sym-1431606"></a>

## UBlueprintGameplayTagLibrary::EqualEqual_GameplayTagContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 155 · function

```
bool UBlueprintGameplayTagLibrary::EqualEqual_GameplayTagContainer(const FGameplayTagContainer & A,const FGameplayTagContainer & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 155–158

```
157 Возвращает A == B
```

<a id="sym-1431607"></a>

## UBlueprintGameplayTagLibrary::NotEqual_GameplayTagContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 160 · function

```
bool UBlueprintGameplayTagLibrary::NotEqual_GameplayTagContainer(const FGameplayTagContainer & A,const FGameplayTagContainer & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 160–163

```
162 Возвращает A != B
```

<a id="sym-1431608"></a>

## UBlueprintGameplayTagLibrary::MakeLiteralGameplayTagContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 165 · function

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::MakeLiteralGameplayTagContainer(FGameplayTagContainer Value)
```

AST · строки 165–168

```
167 Возвращает Value
```

<a id="sym-1431609"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromArray

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 170 · function

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromArray(const TArray<FGameplayTag> & GameplayTags)
```

Возвращает результат FGameplayTagContainer::CreateFromArray с аргументами GameplayTags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает FGameplayTagContainer::CreateFromArray(GameplayTags)
```

<a id="sym-1431610"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 175 · function

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::MakeGameplayTagContainerFromTag(FGameplayTag SingleTag)
```

Возвращает результат FGameplayTagContainer с аргументами SingleTag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FGameplayTagContainer(SingleTag)
```

<a id="sym-1431611"></a>

## UBlueprintGameplayTagLibrary::BreakGameplayTagContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 180 · function

```
void UBlueprintGameplayTagLibrary::BreakGameplayTagContainer(const FGameplayTagContainer & GameplayTagContainer,TArray<FGameplayTag> & GameplayTags)
```

Передаёт управление GameplayTagContainer.GetGameplayTagArray с аргументами GameplayTags. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает GameplayTagContainer.GetGameplayTagArray(GameplayTags)
```

<a id="sym-1431612"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 185 · function

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery(FGameplayTagQuery TagQuery)
```

AST · строки 185–188

```
187 Возвращает TagQuery
```

<a id="sym-1431613"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAnyTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 190 · function

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAnyTags(const FGameplayTagContainer & InTags)
```

Возвращает результат FGameplayTagQuery::MakeQuery_MatchAnyTags с аргументами InTags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает FGameplayTagQuery::MakeQuery_MatchAnyTags(InTags)
```

<a id="sym-1431614"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAllTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 195 · function

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchAllTags(const FGameplayTagContainer & InTags)
```

Возвращает результат FGameplayTagQuery::MakeQuery_MatchAllTags с аргументами InTags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает FGameplayTagQuery::MakeQuery_MatchAllTags(InTags)
```

<a id="sym-1431615"></a>

## UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchNoTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 200 · function

```
FGameplayTagQuery UBlueprintGameplayTagLibrary::MakeGameplayTagQuery_MatchNoTags(const FGameplayTagContainer & InTags)
```

Возвращает результат FGameplayTagQuery::MakeQuery_MatchNoTags с аргументами InTags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает FGameplayTagQuery::MakeQuery_MatchNoTags(InTags)
```

<a id="sym-1431616"></a>

## UBlueprintGameplayTagLibrary::HasAllMatchingGameplayTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 205 · function

```
bool UBlueprintGameplayTagLibrary::HasAllMatchingGameplayTags(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface,const FGameplayTagContainer & OtherContainer)
```

AST · строки 205–212

```
207 Если (IGameplayTagAssetInterface* Interface = TagContainerInterface.GetInterface())
209   Возвращает Interface->HasAllMatchingGameplayTags(OtherContainer)
211 Возвращает OtherContainer.IsEmpty()
```

<a id="sym-1431617"></a>

## UBlueprintGameplayTagLibrary::DoesTagAssetInterfaceHaveTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 214 · function

```
bool UBlueprintGameplayTagLibrary::DoesTagAssetInterfaceHaveTag(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface,FGameplayTag Tag)
```

AST · строки 214–221

```
216 Если (IGameplayTagAssetInterface* Interface = TagContainerInterface.GetInterface())
218   Возвращает Interface->HasMatchingGameplayTag(Tag)
220 Возвращает false
```

<a id="sym-1431618"></a>

## UBlueprintGameplayTagLibrary::HasAnyMatchingGameplayTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 223 · function

```
bool UBlueprintGameplayTagLibrary::HasAnyMatchingGameplayTags(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface,const FGameplayTagContainer & OtherContainer)
```

AST · строки 223–230

```
225 Если (IGameplayTagAssetInterface* Interface = TagContainerInterface.GetInterface())
227   Возвращает Interface->HasAnyMatchingGameplayTags(OtherContainer)
229 Возвращает false
```

<a id="sym-1431619"></a>

## UBlueprintGameplayTagLibrary::AppendGameplayTagContainers

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 232 · function

```
void UBlueprintGameplayTagLibrary::AppendGameplayTagContainers(FGameplayTagContainer & InOutTagContainer,const FGameplayTagContainer & InTagContainer)
```

Передаёт управление InOutTagContainer.AppendTags с аргументами InTagContainer. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает InOutTagContainer.AppendTags(InTagContainer)
```

<a id="sym-1431620"></a>

## UBlueprintGameplayTagLibrary::AddGameplayTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 237 · function

```
void UBlueprintGameplayTagLibrary::AddGameplayTag(FGameplayTagContainer & TagContainer,FGameplayTag Tag)
```

Передаёт управление TagContainer.AddTag с аргументами Tag. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает TagContainer.AddTag(Tag)
```

<a id="sym-1431621"></a>

## UBlueprintGameplayTagLibrary::RemoveGameplayTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 242 · function

```
bool UBlueprintGameplayTagLibrary::RemoveGameplayTag(FGameplayTagContainer & TagContainer,FGameplayTag Tag)
```

Возвращает результат TagContainer.RemoveTag с аргументами Tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает TagContainer.RemoveTag(Tag)
```

<a id="sym-1431622"></a>

## UBlueprintGameplayTagLibrary::NotEqual_TagTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 247 · function

```
bool UBlueprintGameplayTagLibrary::NotEqual_TagTag(FGameplayTag A,FString B)
```

AST · строки 247–250

```
249 Возвращает A.ToString() != B
```

<a id="sym-1431623"></a>

## UBlueprintGameplayTagLibrary::NotEqual_TagContainerTagContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 252 · function

```
bool UBlueprintGameplayTagLibrary::NotEqual_TagContainerTagContainer(FGameplayTagContainer A,FString B)
```

AST · строки 252–318

```
254 Объявляет — FGameplayTagContainer TagContainer;
256 Объявляет — const FString OpenParenthesesStr("(");
257 Объявляет — const FString CloseParenthesesStr(")");
260 Объявляет — FString TagString = MoveTemp(B);
261 Если (TagString.StartsWith(OpenParenthesesStr, ESearchCase::CaseSensitive) && TagString.EndsWith(CloseParenthesesStr, ESearchCase::CaseSensitive))
263   Вызывает TagString.LeftChopInline(1, EAllowShrinking::No)
264   Вызывает TagString.RightChopInline(1, EAllowShrinking::No)
266   Объявляет — const FString EqualStr("=");
268   Вызывает TagString.Split(EqualStr, nullptr, &TagString, ESearchCase::CaseSensitive)
270   Вызывает TagString.LeftChopInline(1, EAllowShrinking::No)
271   Вызывает TagString.RightChopInline(1, EAllowShrinking::No)
273   Объявляет — FString ReadTag;
274   Объявляет — FString Remainder;
276   Объявляет — const FString CommaStr(",");
277   Объявляет — const FString QuoteStr("\"");
279   Цикл с условием — while (TagString.Split(CommaStr, &ReadTag, &Remainder, ESearchCase::CaseSensitive))
281     Вызывает ReadTag.Split(EqualStr, nullptr, &ReadTag, ESearchCase::CaseSensitive)
282     Если (ReadTag.EndsWith(CloseParenthesesStr, ESearchCase::CaseSensitive))
284       Вызывает ReadTag.LeftChopInline(1, EAllowShrinking::No)
285       Если (ReadTag.StartsWith(QuoteStr, ESearchCase::CaseSensitive) && ReadTag.EndsWith(QuoteStr, ESearchCase::CaseSensitive))
287         Вызывает ReadTag.LeftChopInline(1, EAllowShrinking::No)
288         Вызывает ReadTag.RightChopInline(1, EAllowShrinking::No)
291     Записывает в TagString значение Remainder
293     Объявляет — const FGameplayTag Tag = FGameplayTag::RequestGameplayTag(FName(*ReadTag));
294     Вызывает TagContainer.AddTag(Tag)
296   Если (Remainder.IsEmpty())
298     Записывает в Remainder значение MoveTemp(TagString)
300   Если (!Remainder.IsEmpty())
302     Вызывает Remainder.Split(EqualStr, nullptr, &Remainder, ESearchCase::CaseSensitive)
303     Если (Remainder.EndsWith(CloseParenthesesStr, ESearchCase::CaseSensitive))
305       Вызывает Remainder.LeftChopInline(1, EAllowShrinking::No)
306       Если (Remainder.StartsWith(QuoteStr, ESearchCase::CaseSensitive) && Remainder.EndsWith(QuoteStr, ESearchCase::CaseSensitive))
308         Вызывает Remainder.LeftChopInline(1, EAllowShrinking::No)
309         Вызывает Remainder.RightChopInline(1, EAllowShrinking::No)
312     Объявляет — const FGameplayTag Tag = FGameplayTag::RequestGameplayTag(FName(*Remainder));
313     Вызывает TagContainer.AddTag(Tag)
317 Возвращает A != TagContainer
```

<a id="sym-1431624"></a>

## UBlueprintGameplayTagLibrary::GetOwnedGameplayTags

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 320 · function

```
FGameplayTagContainer UBlueprintGameplayTagLibrary::GetOwnedGameplayTags(TScriptInterface<IGameplayTagAssetInterface> TagContainerInterface)
```

AST · строки 320–336

```
329 Объявляет — FGameplayTagContainer OwnedTags;
330 Если (TagContainerInterface)
332   Вызывает TagContainerInterface->GetOwnedGameplayTags(OwnedTags)
335 Возвращает OwnedTags
```

<a id="sym-1431625"></a>

## UBlueprintGameplayTagLibrary::Conv_ObjectToGameplayTagAssetInterface

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 338 · function

```
TScriptInterface<IGameplayTagAssetInterface> UBlueprintGameplayTagLibrary::Conv_ObjectToGameplayTagAssetInterface(UObject * InObject)
```

AST · строки 338–341

```
340 Возвращает TScriptInterface<IGameplayTagAssetInterface>(InObject)
```

<a id="sym-1431626"></a>

## UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTagContainer

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 343 · function

```
FString UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTagContainer(const FGameplayTagContainer & TagContainer)
```

Возвращает результат TagContainer.ToStringSimple без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает TagContainer.ToStringSimple()
```

<a id="sym-1431627"></a>

## UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTag

Source/Runtime/GameplayTags/Private/BlueprintGameplayTagLibrary.cpp, строка 348 · function

```
FString UBlueprintGameplayTagLibrary::GetDebugStringFromGameplayTag(FGameplayTag GameplayTag)
```

Возвращает результат GameplayTag.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 348–351

```
350 Возвращает GameplayTag.ToString()
```

<a id="sym-1431628"></a>

## UGameplayTagAssetInterface::UGameplayTagAssetInterface

Source/Runtime/GameplayTags/Private/GameplayTagAssetInterface.cpp, строка 8 · function

```
UGameplayTagAssetInterface::UGameplayTagAssetInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1431629"></a>

## IGameplayTagAssetInterface::HasMatchingGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagAssetInterface.cpp, строка 13 · function

```
bool IGameplayTagAssetInterface::HasMatchingGameplayTag(FGameplayTag TagToCheck) const
```

AST · строки 13–19

```
15 Объявляет — FGameplayTagContainer OwnedTags;
16 Вызывает GetOwnedGameplayTags(OwnedTags)
18 Возвращает OwnedTags.HasTag(TagToCheck)
```

<a id="sym-1431630"></a>

## IGameplayTagAssetInterface::HasAllMatchingGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagAssetInterface.cpp, строка 21 · function

```
bool IGameplayTagAssetInterface::HasAllMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

AST · строки 21–27

```
23 Объявляет — FGameplayTagContainer OwnedTags;
24 Вызывает GetOwnedGameplayTags(OwnedTags)
26 Возвращает OwnedTags.HasAll(TagContainer)
```

<a id="sym-1431631"></a>

## IGameplayTagAssetInterface::HasAnyMatchingGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagAssetInterface.cpp, строка 29 · function

```
bool IGameplayTagAssetInterface::HasAnyMatchingGameplayTags(const FGameplayTagContainer & TagContainer) const
```

AST · строки 29–35

```
31 Объявляет — FGameplayTagContainer OwnedTags;
32 Вызывает GetOwnedGameplayTags(OwnedTags)
34 Возвращает OwnedTags.HasAny(TagContainer)
```

<a id="sym-1431632"></a>

## IGameplayTagAssetInterface::BP_GetOwnedGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagAssetInterface.cpp, строка 37 · function

```
FGameplayTagContainer IGameplayTagAssetInterface::BP_GetOwnedGameplayTags() const
```

AST · строки 37–48

```
42 Объявляет — TScriptInterface<IGameplayTagAssetInterface> GameplayTagAssetInterface;
43 Объявляет — IGameplayTagAssetInterface* NonConstThis = const_cast<IGameplayTagAssetInterface*>(this);
44 Вызывает GameplayTagAssetInterface.SetObject(Cast<UObject>(NonConstThis))
45 Вызывает GameplayTagAssetInterface.SetInterface(NonConstThis)
47 Возвращает UBlueprintGameplayTagLibrary::GetOwnedGameplayTags(GameplayTagAssetInterface)
```

<a id="sym-1431633"></a>

## DEFINE_STAT

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_FGameplayTagContainer_DoesTagContainerMatch)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1431634"></a>

## SerializeTagNetIndexPacked

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 69 · function

```
void SerializeTagNetIndexPacked(FArchive & Ar,FGameplayTagNetIndex & Value,const int32 NetIndexFirstBitSegment,const int32 MaxBits)
```

AST · строки 69–126

```
72 Если (NetIndexFirstBitSegment <= 0 || NetIndexFirstBitSegment >= MaxBits)
74   Если (Ar.IsLoading())
76     Записывает в Value значение 0
78   Вызывает Ar.SerializeBits(&Value, MaxBits)
79   Завершает вызов без значения
83 Объявляет — const uint32 BitMasks[] = {0x00, 0x01, 0x03, 0x07, 0x0f, 0x1f, 0x3f, 0x7f, 0xff, 0x1ff, 0x3ff, 0x7ff, 0xfff, 0x1fff, 0x3fff, 0x7fff, 0xffff};
84 Объявляет — const uint32 MoreBits[] = {0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x20, 0x40, 0x80, 0x100, 0x200, 0x400, 0x800, 0x1000, 0x2000, 0x4000, 0x8000};
86 Объявляет — const int32 FirstSegment = NetIndexFirstBitSegment;
87 Объявляет — const int32 SecondSegment = MaxBits - NetIndexFirstBitSegment;
89 Если (Ar.IsSaving())
91   Объявляет — uint32 Mask = BitMasks[FirstSegment];
92   Если (Value > Mask)
94     Объявляет — uint32 FirstDataSegment = ((Value & Mask) | MoreBits[FirstSegment+1]);
95     Объявляет — uint32 SecondDataSegment = (Value >> FirstSegment);
97     Объявляет — uint32 SerializedValue = FirstDataSegment | (SecondDataSegment << (FirstSegment+1));
99     Вызывает Ar.SerializeBits(&SerializedValue, MaxBits + 1)
101   Иначе
103     Объявляет — uint32 SerializedValue = Value;
104     Вызывает Ar.SerializeBits(&SerializedValue, NetIndexFirstBitSegment + 1)
108 Иначе
110   Объявляет — uint32 FirstData = 0;
111   Вызывает Ar.SerializeBits(&FirstData, FirstSegment + 1)
112   Объявляет — uint32 More = FirstData & MoreBits[FirstSegment+1];
113   Если (More)
115     Объявляет — uint32 SecondData = 0;
116     Вызывает Ar.SerializeBits(&SecondData, SecondSegment)
117     Записывает в Value значение IntCastChecked<uint16, uint32>(SecondData << FirstSegment)
118     Обновляет Value операцией |= с (FirstData & BitMasks[FirstSegment])
120   Иначе
122     Записывает в Value значение IntCastChecked<uint16, uint32>(FirstData)
```

<a id="sym-1431635"></a>

## FQueryEvaluator::FQueryEvaluator

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 133 · function

```
FQueryEvaluator::FQueryEvaluator(FGameplayTagQuery const & Q)
```

AST · строки 133–138

```
134 Инициализирует — : Query(Q), CurStreamIdx(0), Version(EGameplayTagQueryStreamVersion::LatestVersion), bReadError(false)
138 Пустое тело функции.
```

<a id="sym-1431636"></a>

## FQueryEvaluator::Eval

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 141 · prototype

```
bool FQueryEvaluator::Eval(FGameplayTagContainer const & Tags)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431653)

Комментарий исходника

```
Evaluates the query against the given tag container and returns the result (true if matching, false otherwise).
```

<a id="sym-1431637"></a>

## FQueryEvaluator::Read

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 144 · prototype

```
void FQueryEvaluator::Read(struct FGameplayTagQueryExpression & E)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431654)

Комментарий исходника

```
Parses the token stream into an FExpr.
```

<a id="sym-1431638"></a>

## FQueryEvaluator::EvalAnyTagsMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 152 · prototype

```
bool FQueryEvaluator::EvalAnyTagsMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431656)

<a id="sym-1431639"></a>

## FQueryEvaluator::EvalAllTagsMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 153 · prototype

```
bool FQueryEvaluator::EvalAllTagsMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431657)

<a id="sym-1431640"></a>

## FQueryEvaluator::EvalNoTagsMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 154 · prototype

```
bool FQueryEvaluator::EvalNoTagsMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431658)

<a id="sym-1431641"></a>

## FQueryEvaluator::EvalAnyTagsExactMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 155 · prototype

```
bool FQueryEvaluator::EvalAnyTagsExactMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431659)

<a id="sym-1431642"></a>

## FQueryEvaluator::EvalAllTagsExactMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 156 · prototype

```
bool FQueryEvaluator::EvalAllTagsExactMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431660)

<a id="sym-1431643"></a>

## FQueryEvaluator::EvalAnyExprMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 159 · prototype

```
bool FQueryEvaluator::EvalAnyExprMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431661)

<a id="sym-1431644"></a>

## FQueryEvaluator::EvalAllExprMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 160 · prototype

```
bool FQueryEvaluator::EvalAllExprMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431662)

<a id="sym-1431645"></a>

## FQueryEvaluator::EvalNoExprMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 161 · prototype

```
bool FQueryEvaluator::EvalNoExprMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431663)

<a id="sym-1431646"></a>

## FQueryEvaluator::EvalExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 163 · prototype

```
bool FQueryEvaluator::EvalExpr(FGameplayTagContainer const & Tags,bool bSkip=false)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431664)

<a id="sym-1431647"></a>

## FQueryEvaluator::ReadExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 164 · prototype

```
void FQueryEvaluator::ReadExpr(struct FGameplayTagQueryExpression & E)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431655)

<a id="sym-1431648"></a>

## FQueryEvaluator::CreateEditableQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 168 · prototype

```
UEditableGameplayTagQuery * FQueryEvaluator::CreateEditableQuery()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431738)

<a id="sym-1431649"></a>

## FQueryEvaluator::ReadEditableQueryExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 171 · prototype

```
UEditableGameplayTagQueryExpression * FQueryEvaluator::ReadEditableQueryExpr(UObject * ExprOuter)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431739)

<a id="sym-1431650"></a>

## FQueryEvaluator::ReadEditableQueryTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 172 · prototype

```
void FQueryEvaluator::ReadEditableQueryTags(UEditableGameplayTagQueryExpression * EditableQueryExpr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431740)

<a id="sym-1431651"></a>

## FQueryEvaluator::ReadEditableQueryExprList

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 173 · prototype

```
void FQueryEvaluator::ReadEditableQueryExprList(UEditableGameplayTagQueryExpression * EditableQueryExpr)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431741)

<a id="sym-1431652"></a>

## FQueryEvaluator::GetToken

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 177 · function

```
uint8 FQueryEvaluator::GetToken()
```

AST · строки 177–187

```
179 Если (Query.QueryTokenStream.IsValidIndex(CurStreamIdx))
181   Возвращает Query.QueryTokenStream[CurStreamIdx++]
184 Вызывает UE_LOGF(LogGameplayTags, Warning, "Error parsing FGameplayTagQuery!")
185 Записывает в bReadError значение true
186 Возвращает 0
```

<a id="sym-1431653"></a>

## FQueryEvaluator::Eval

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 190 · function

```
bool FQueryEvaluator::Eval(FGameplayTagContainer const & Tags)
```

AST · строки 190–212

```
192 Записывает в CurStreamIdx значение 0
195 Записывает в Version значение GetToken()
196 Если (bReadError)
198   Возвращает false
201 Объявляет — bool bRet = false;
203 Объявляет — uint8 const bHasRootExpression = GetToken();
204 Если (!bReadError && bHasRootExpression)
206   Записывает в bRet значение EvalExpr(Tags)
210 Вызывает ensure(CurStreamIdx == Query.QueryTokenStream.Num())
211 Возвращает bRet
```

<a id="sym-1431654"></a>

## FQueryEvaluator::Read

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 214 · function

```
void FQueryEvaluator::Read(FGameplayTagQueryExpression & E)
```

AST · строки 214–234

```
216 Записывает в E значение FGameplayTagQueryExpression()
217 Записывает в CurStreamIdx значение 0
219 Если (Query.QueryTokenStream.Num() > 0)
222   Записывает в Version значение GetToken()
223   Если (!bReadError)
225     Объявляет — uint8 const bHasRootExpression = GetToken();
226     Если (!bReadError && bHasRootExpression)
228       Вызывает ReadExpr(E)
232   Вызывает ensure(CurStreamIdx == Query.QueryTokenStream.Num())
```

<a id="sym-1431655"></a>

## FQueryEvaluator::ReadExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 236 · function

```
void FQueryEvaluator::ReadExpr(FGameplayTagQueryExpression & E)
```

AST · строки 236–281

```
238 Записывает в E.ExprType значение (EGameplayTagQueryExprType) GetToken()
239 Если (bReadError)
241   Завершает вызов без значения
244 Если (E.UsesTagSet())
247   Объявляет — int32 NumTags = GetToken();
248   Если (bReadError)
250     Завершает вызов без значения
253   Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
255     Объявляет — int32 const TagIdx = GetToken();
256     Если (bReadError)
258       Завершает вызов без значения
261     Объявляет — FGameplayTag Tag = Query.GetTagFromIndex(TagIdx);
262     Вызывает E.AddTag(Tag)
265 Иначе
268   Объявляет — int32 NumExprs = GetToken();
269   Если (bReadError)
271     Завершает вызов без значения
274   Цикл — for (int32 Idx = 0; Idx < NumExprs; ++Idx)
276     Объявляет — FGameplayTagQueryExpression Exp;
277     Вызывает ReadExpr(Exp)
278     Вызывает E.AddExpr(Exp)
```

<a id="sym-1431656"></a>

## FQueryEvaluator::EvalAnyTagsMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 284 · function

```
bool FQueryEvaluator::EvalAnyTagsMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 284–320

```
286 Объявляет — bool bShortCircuit = bSkip;
287 Объявляет — bool Result = false;
290 Объявляет — int32 const NumTags = GetToken();
291 Если (bReadError)
293   Возвращает false
296 Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
298   Объявляет — int32 const TagIdx = GetToken();
299   Если (bReadError)
301     Возвращает false
304   Если (bShortCircuit == false)
306     Объявляет — FGameplayTag Tag = Query.GetTagFromIndex(TagIdx);
308     Объявляет — bool bHasTag = Tags.HasTag(Tag);
310     Если (bHasTag)
313       Записывает в bShortCircuit значение true
314       Записывает в Result значение true
319 Возвращает Result
```

<a id="sym-1431657"></a>

## FQueryEvaluator::EvalAllTagsMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 322 · function

```
bool FQueryEvaluator::EvalAllTagsMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 322–359

```
324 Объявляет — bool bShortCircuit = bSkip;
327 Объявляет — bool Result = true;
330 Объявляет — int32 const NumTags = GetToken();
331 Если (bReadError)
333   Возвращает false
336 Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
338   Объявляет — int32 const TagIdx = GetToken();
339   Если (bReadError)
341     Возвращает false
344   Если (bShortCircuit == false)
346     Объявляет — FGameplayTag const Tag = Query.GetTagFromIndex(TagIdx);
347     Объявляет — bool const bHasTag = Tags.HasTag(Tag);
349     Если (bHasTag == false)
352       Записывает в bShortCircuit значение true
353       Записывает в Result значение false
358 Возвращает Result
```

<a id="sym-1431658"></a>

## FQueryEvaluator::EvalNoTagsMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 361 · function

```
bool FQueryEvaluator::EvalNoTagsMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 361–398

```
363 Объявляет — bool bShortCircuit = bSkip;
366 Объявляет — bool Result = true;
369 Объявляет — int32 const NumTags = GetToken();
370 Если (bReadError)
372   Возвращает false
375 Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
377   Объявляет — int32 const TagIdx = GetToken();
378   Если (bReadError)
380     Возвращает false
383   Если (bShortCircuit == false)
385     Объявляет — FGameplayTag const Tag = Query.GetTagFromIndex(TagIdx);
386     Объявляет — bool const bHasTag = Tags.HasTag(Tag);
388     Если (bHasTag == true)
391       Записывает в bShortCircuit значение true
392       Записывает в Result значение false
397 Возвращает Result
```

<a id="sym-1431659"></a>

## FQueryEvaluator::EvalAnyTagsExactMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 400 · function

```
bool FQueryEvaluator::EvalAnyTagsExactMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 400–436

```
402 Объявляет — bool bShortCircuit = bSkip;
403 Объявляет — bool Result = false;
406 Объявляет — int32 const NumTags = GetToken();
407 Если (bReadError)
409   Возвращает false
412 Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
414   Объявляет — int32 const TagIdx = GetToken();
415   Если (bReadError)
417     Возвращает false
420   Если (bShortCircuit == false)
422     Объявляет — FGameplayTag Tag = Query.GetTagFromIndex(TagIdx);
424     Объявляет — bool bHasTag = Tags.HasTagExact(Tag);
426     Если (bHasTag)
429       Записывает в bShortCircuit значение true
430       Записывает в Result значение true
435 Возвращает Result
```

<a id="sym-1431660"></a>

## FQueryEvaluator::EvalAllTagsExactMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 438 · function

```
bool FQueryEvaluator::EvalAllTagsExactMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 438–475

```
440 Объявляет — bool bShortCircuit = bSkip;
443 Объявляет — bool Result = true;
446 Объявляет — int32 const NumTags = GetToken();
447 Если (bReadError)
449   Возвращает false
452 Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
454   Объявляет — int32 const TagIdx = GetToken();
455   Если (bReadError)
457     Возвращает false
460   Если (bShortCircuit == false)
462     Объявляет — FGameplayTag const Tag = Query.GetTagFromIndex(TagIdx);
463     Объявляет — bool const bHasTag = Tags.HasTagExact(Tag);
465     Если (bHasTag == false)
468       Записывает в bShortCircuit значение true
469       Записывает в Result значение false
474 Возвращает Result
```

<a id="sym-1431661"></a>

## FQueryEvaluator::EvalAnyExprMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 477 · function

```
bool FQueryEvaluator::EvalAnyExprMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 477–506

```
479 Объявляет — bool bShortCircuit = bSkip;
482 Объявляет — bool Result = false;
485 Объявляет — int32 const NumExprs = GetToken();
486 Если (bReadError)
488   Возвращает false
491 Цикл — for (int32 Idx = 0; Idx < NumExprs; ++Idx)
493   Объявляет — bool const bExprResult = EvalExpr(Tags, bShortCircuit);
494   Если (bShortCircuit == false)
496     Если (bExprResult == true)
499       Записывает в Result значение true
500       Записывает в bShortCircuit значение true
505 Возвращает Result
```

<a id="sym-1431662"></a>

## FQueryEvaluator::EvalAllExprMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 507 · function

```
bool FQueryEvaluator::EvalAllExprMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 507–536

```
509 Объявляет — bool bShortCircuit = bSkip;
512 Объявляет — bool Result = true;
515 Объявляет — int32 const NumExprs = GetToken();
516 Если (bReadError)
518   Возвращает false
521 Цикл — for (int32 Idx = 0; Idx < NumExprs; ++Idx)
523   Объявляет — bool const bExprResult = EvalExpr(Tags, bShortCircuit);
524   Если (bShortCircuit == false)
526     Если (bExprResult == false)
529       Записывает в Result значение false
530       Записывает в bShortCircuit значение true
535 Возвращает Result
```

<a id="sym-1431663"></a>

## FQueryEvaluator::EvalNoExprMatch

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 537 · function

```
bool FQueryEvaluator::EvalNoExprMatch(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 537–566

```
539 Объявляет — bool bShortCircuit = bSkip;
542 Объявляет — bool Result = true;
545 Объявляет — int32 const NumExprs = GetToken();
546 Если (bReadError)
548   Возвращает false
551 Цикл — for (int32 Idx = 0; Idx < NumExprs; ++Idx)
553   Объявляет — bool const bExprResult = EvalExpr(Tags, bShortCircuit);
554   Если (bShortCircuit == false)
556     Если (bExprResult == true)
559       Записывает в Result значение false
560       Записывает в bShortCircuit значение true
565 Возвращает Result
```

<a id="sym-1431664"></a>

## FQueryEvaluator::EvalExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 569 · function

```
bool FQueryEvaluator::EvalExpr(FGameplayTagContainer const & Tags,bool bSkip)
```

AST · строки 569–601

```
571 Объявляет — EGameplayTagQueryExprType const ExprType = (EGameplayTagQueryExprType) GetToken();
572 Если (bReadError)
574   Возвращает false
578 Выбор ветви — switch (ExprType)
580   Ветка EGameplayTagQueryExprType::AnyTagsMatch
581     Возвращает EvalAnyTagsMatch(Tags, bSkip)
582   Ветка EGameplayTagQueryExprType::AllTagsMatch
583     Возвращает EvalAllTagsMatch(Tags, bSkip)
584   Ветка EGameplayTagQueryExprType::NoTagsMatch
585     Возвращает EvalNoTagsMatch(Tags, bSkip)
586   Ветка EGameplayTagQueryExprType::AnyTagsExactMatch
587     Возвращает EvalAnyTagsExactMatch(Tags, bSkip)
588   Ветка EGameplayTagQueryExprType::AllTagsExactMatch
589     Возвращает EvalAllTagsExactMatch(Tags, bSkip)
591   Ветка EGameplayTagQueryExprType::AnyExprMatch
592     Возвращает EvalAnyExprMatch(Tags, bSkip)
593   Ветка EGameplayTagQueryExprType::AllExprMatch
594     Возвращает EvalAllExprMatch(Tags, bSkip)
595   Ветка EGameplayTagQueryExprType::NoExprMatch
596     Возвращает EvalNoExprMatch(Tags, bSkip)
599 Вызывает ensureAlwaysMsgf(false, TEXT("Encountered invalid query expression type: %s"), *UEnum::GetValueAsString(ExprType))
600 Возвращает false
```

<a id="sym-1431665"></a>

## FGameplayTagContainer::GetGameplayTagArray

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 603 · function

```
const TArray<FGameplayTag> & FGameplayTagContainer::GetGameplayTagArray() const
```

Границы Ctags · строки 603–606

```
605 Возвращает GameplayTags
```

<a id="sym-1431666"></a>

## FGameplayTagContainer::operator =

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 608 · function

```
FGameplayTagContainer & FGameplayTagContainer::operator =(FGameplayTagContainer const & Other)
```

Границы Ctags · строки 608–622

```
611 Если (this == &Other)
613   Возвращает *this
615 Вызывает GameplayTags.Empty(Other.GameplayTags.Num())
616 Вызывает GameplayTags.Append(Other.GameplayTags)
618 Вызывает ParentTags.Empty(Other.ParentTags.Num())
619 Вызывает ParentTags.Append(Other.ParentTags)
621 Возвращает *this
```

<a id="sym-1431667"></a>

## FGameplayTagContainer::operator =

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 624 · function

```
FGameplayTagContainer & FGameplayTagContainer::operator =(FGameplayTagContainer && Other)
```

Границы Ctags · строки 624–629

```
626 Записывает в GameplayTags значение MoveTemp(Other.GameplayTags)
627 Записывает в ParentTags значение MoveTemp(Other.ParentTags)
628 Возвращает *this
```

<a id="sym-1431668"></a>

## FGameplayTagContainer::operator ==

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 631 · function

```
bool FGameplayTagContainer::operator ==(FGameplayTagContainer const & Other) const
```

AST · строки 631–640

```
634 Если (GameplayTags.Num() != Other.GameplayTags.Num())
636   Возвращает false
639 Возвращает HasAllExact(Other)
```

<a id="sym-1431669"></a>

## FGameplayTagContainer::operator !=

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 642 · function

```
bool FGameplayTagContainer::operator !=(FGameplayTagContainer const & Other) const
```

AST · строки 642–645

```
644 Возвращает !operator==(Other)
```

<a id="sym-1431670"></a>

## FGameplayTagContainer::RemoveTagByExplicitName

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 647 · function

```
bool FGameplayTagContainer::RemoveTagByExplicitName(const FName & TagName)
```

AST · строки 647–662

```
649 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_RemoveTagByExplicitName)
652 Перебор — for (auto GameplayTag : this->GameplayTags)
654   Если (GameplayTag.GetTagName() == TagName)
656     Вызывает RemoveTag(GameplayTag)
657     Возвращает true
661 Возвращает false
```

<a id="sym-1431671"></a>

## FGameplayTagContainer::AddParentsForTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 664 · function

```
void FGameplayTagContainer::AddParentsForTag(const FGameplayTag & Tag)
```

AST · строки 664–667

```
666 Вызывает UGameplayTagsManager::Get().ExtractParentTags(Tag, ParentTags)
```

<a id="sym-1431672"></a>

## FGameplayTagContainer::FillParentTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 669 · function

```
void FGameplayTagContainer::FillParentTags()
```

AST · строки 669–683

```
671 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_FillParentTags)
673 Вызывает ParentTags.Reset()
675 Если (GameplayTags.Num() > 0)
677   Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
678   Перебор — for (const FGameplayTag& Tag : GameplayTags)
680     Вызывает TagManager.ExtractParentTags(Tag, ParentTags)
```

<a id="sym-1431673"></a>

## FGameplayTagContainer::GetGameplayTagParents

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 685 · function

```
FGameplayTagContainer FGameplayTagContainer::GetGameplayTagParents() const
```

AST · строки 685–699

```
687 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_GetGameplayTagParents)
689 Объявляет — FGameplayTagContainer ResultContainer;
690 Записывает в ResultContainer.GameplayTags значение GameplayTags
693 Перебор — for (const FGameplayTag& Tag : ParentTags)
695   Вызывает ResultContainer.GameplayTags.AddUnique(Tag)
698 Возвращает ResultContainer
```

<a id="sym-1431674"></a>

## FGameplayTagContainer::Filter

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 701 · function

```
FGameplayTagContainer FGameplayTagContainer::Filter(const FGameplayTagContainer & OtherContainer) const
```

AST · строки 701–716

```
703 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_Filter)
705 Объявляет — FGameplayTagContainer ResultContainer;
707 Перебор — for (const FGameplayTag& Tag : GameplayTags)
709   Если (Tag.MatchesAny(OtherContainer))
711     Вызывает ResultContainer.AddTagFast(Tag)
715 Возвращает ResultContainer
```

<a id="sym-1431675"></a>

## FGameplayTagContainer::FilterExact

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 718 · function

```
FGameplayTagContainer FGameplayTagContainer::FilterExact(const FGameplayTagContainer & OtherContainer) const
```

AST · строки 718–733

```
720 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_Filter)
722 Объявляет — FGameplayTagContainer ResultContainer;
724 Перебор — for (const FGameplayTag& Tag : GameplayTags)
726   Если (Tag.MatchesAnyExact(OtherContainer))
728     Вызывает ResultContainer.AddTagFast(Tag)
732 Возвращает ResultContainer
```

<a id="sym-1431676"></a>

## FGameplayTagContainer::MatchesQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 735 · function

```
bool FGameplayTagContainer::MatchesQuery(const FGameplayTagQuery & Query) const
```

Возвращает результат Query.Matches с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–738

```
737 Возвращает Query.Matches(*this)
```

<a id="sym-1431677"></a>

## FGameplayTagContainer::AppendTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 740 · function

```
void FGameplayTagContainer::AppendTags(FGameplayTagContainer const & Other)
```

AST · строки 740–793

```
742 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_AppendTags, GEnableGameplayTagDetailedStats)
743 Если (Other.IsEmpty())
745   Завершает вызов без значения
748 Объявляет — int32 OldTagNum = GameplayTags.Num();
749 Вызывает GameplayTags.Reserve(OldTagNum + Other.GameplayTags.Num())
751 Перебор — for(const FGameplayTag& OtherTag : Other.GameplayTags)
753   Объявляет — int32 SearchIndex = 0;
754   Цикл с условием — while (true)
756     Если (SearchIndex >= OldTagNum)
759       Вызывает GameplayTags.Add(OtherTag)
760       Выходит из ближайшего цикла или switch — break;
762     Иначе
762       Если (GameplayTags[SearchIndex] == OtherTag)
765         Выходит из ближайшего цикла или switch — break;
768     Операция — SearchIndex++
773 Записывает в OldTagNum значение ParentTags.Num()
774 Вызывает ParentTags.Reserve(OldTagNum + Other.ParentTags.Num())
775 Перебор — for (const FGameplayTag& OtherTag : Other.ParentTags)
777   Объявляет — int32 SearchIndex = 0;
778   Цикл с условием — while (true)
780     Если (SearchIndex >= OldTagNum)
782       Вызывает ParentTags.Add(OtherTag)
783       Выходит из ближайшего цикла или switch — break;
785     Иначе
785       Если (ParentTags[SearchIndex] == OtherTag)
787         Выходит из ближайшего цикла или switch — break;
790     Операция — SearchIndex++
```

<a id="sym-1431678"></a>

## FGameplayTagContainer::AppendMatchingTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 795 · function

```
void FGameplayTagContainer::AppendMatchingTags(FGameplayTagContainer const & OtherA,FGameplayTagContainer const & OtherB)
```

AST · строки 795–806

```
797 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_AppendMatchingTags, GEnableGameplayTagDetailedStats)
799 Перебор — for(const FGameplayTag& OtherATag : OtherA.GameplayTags)
801   Если (OtherATag.MatchesAny(OtherB))
803     Вызывает AddTag(OtherATag)
```

<a id="sym-1431679"></a>

## FGameplayTagContainer::AddTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 808 · function

```
void FGameplayTagContainer::AddTag(const FGameplayTag & TagToAdd)
```

AST · строки 808–819

```
810 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_AddTag, GEnableGameplayTagDetailedStats)
812 Если (TagToAdd.IsValid())
815   Вызывает GameplayTags.AddUnique(TagToAdd)
817   Вызывает UGameplayTagsManager::Get().ExtractParentTags(TagToAdd, ParentTags)
```

<a id="sym-1431680"></a>

## FGameplayTagContainer::AddTagFast

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 821 · function

```
void FGameplayTagContainer::AddTagFast(const FGameplayTag & TagToAdd)
```

AST · строки 821–825

```
823 Вызывает GameplayTags.Add(TagToAdd)
824 Вызывает UGameplayTagsManager::Get().ExtractParentTags(TagToAdd, ParentTags)
```

<a id="sym-1431681"></a>

## FGameplayTagContainer::AddLeafTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 827 · function

```
bool FGameplayTagContainer::AddLeafTag(const FGameplayTag & TagToAdd)
```

AST · строки 827–858

```
830 Если (HasTagExact(TagToAdd))
832   Возвращает true
836 Если (HasTag(TagToAdd))
838   Возвращает false
841 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(TagToAdd);
843 Если (ensureMsgf(TagNode.IsValid(), TEXT("AddLeafTag passed invalid gameplay tag %s, only registered tags can be queried"), *TagToAdd.GetTagName().ToString()))
846   Перебор — for (const FGameplayTag& ParentTag : TagNode->GetSingleTagContainer().ParentTags)
848     Если (HasTagExact(ParentTag))
850       Вызывает RemoveTag(ParentTag)
856 Вызывает AddTag(TagToAdd)
857 Возвращает true
```

<a id="sym-1431682"></a>

## FGameplayTagContainer::RemoveTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 860 · function

```
bool FGameplayTagContainer::RemoveTag(const FGameplayTag & TagToRemove,bool bDeferParentTags)
```

AST · строки 860–876

```
862 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_RemoveTag)
864 Объявляет — int32 NumChanged = GameplayTags.RemoveSingle(TagToRemove);
866 Если (NumChanged > 0)
868   Если (!bDeferParentTags)
871     Вызывает FillParentTags()
873   Возвращает true
875 Возвращает false
```

<a id="sym-1431683"></a>

## FGameplayTagContainer::RemoveTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 878 · function

```
void FGameplayTagContainer::RemoveTags(const FGameplayTagContainer & TagsToRemove)
```

AST · строки 878–894

```
880 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTagContainer_RemoveTags)
882 Объявляет — int32 NumChanged = 0;
884 Перебор — for (auto Tag : TagsToRemove)
886   Обновляет NumChanged операцией += с GameplayTags.RemoveSingle(Tag)
889 Если (NumChanged > 0)
892   Вызывает FillParentTags()
```

<a id="sym-1431684"></a>

## FGameplayTagContainer::Reset

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 896 · function

```
void FGameplayTagContainer::Reset(int32 Slack)
```

AST · строки 896–902

```
898 Вызывает GameplayTags.Reset(Slack)
901 Вызывает ParentTags.Reset(Slack)
```

<a id="sym-1431685"></a>

## FGameplayTagContainer::Serialize

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 904 · function

```
bool FGameplayTagContainer::Serialize(FStructuredArchive::FSlot Slot)
```

AST · строки 904–970

```
906 Объявляет — FArchive& UnderlyingArchive = Slot.GetUnderlyingArchive();
908 Объявляет — const bool bOldTagVer = UnderlyingArchive.UEVer() < VER_UE4_GAMEPLAY_TAG_CONTAINER_TAG_TYPE_CHANGE;
910 Если (bOldTagVer)
912   Объявляет — TArray<FName> Tags_DEPRECATED;
913   Операция — Slot << Tags_DEPRECATED
915   Вызывает UE_LOGF(LogGameplayTags, Error, "Failed to load old GameplayTag container, too old to migrate correctly")
917 Иначе
919   Операция — Slot << GameplayTags
923 Если (UnderlyingArchive.IsLoading() )
925   Если (UnderlyingArchive.IsPersistent() && !(UnderlyingArchive.GetPortFlags() & PPF_Duplicate) && !(UnderlyingArchive.GetPortFlags() & PPF_DuplicateForPIE))
929     Вызывает UGameplayTagsManager::Get().GameplayTagContainerLoaded(*this, UnderlyingArchive.GetSerializedProperty())
932   Вызывает FillParentTags()
935 Если (UnderlyingArchive.IsSaving())
938   Ветка препроцессора — #if WITH_EDITOR
939     Объявляет — FObjectSavePackageSerializeContext* SaveContext = nullptr;
940     Объявляет — bool bCreateDependencies = false;
941     Если (UnderlyingArchive.IsCooking())
943       Объявляет — FArchiveSavePackageData* SavePackageData = const_cast<FArchive&>(UnderlyingArchive).GetSavePackageData();
944       Вызывает check(SavePackageData)
945       Записывает в SaveContext значение &SavePackageData->SavePackageContext
947       Если (SaveContext->IsHarvestingCookDependencies())
949         Записывает в bCreateDependencies значение true
955   Перебор — for (const FGameplayTag& Tag : GameplayTags)
957     Вызывает UnderlyingArchive.MarkSearchableName(FGameplayTag::StaticStruct(), Tag.TagName)
959     Ветка препроцессора — #if WITH_EDITOR
960       Если (bCreateDependencies)
962         Вызывает SaveContext->AddCookLoadDependency(UGameplayTagsManager::Get().CreateCookDependency(Tag))
969 Возвращает true
```

<a id="sym-1431686"></a>

## FGameplayTagContainer::ToString

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 972 · function

```
FString FGameplayTagContainer::ToString() const
```

AST · строки 972–979

```
974 Объявляет — FString ExportString;
975 Вызывает ExportString.Reserve(2048)
976 Вызывает FGameplayTagContainer::StaticStruct()->ExportText(ExportString, this, this, nullptr, 0, nullptr)
978 Возвращает ExportString
```

<a id="sym-1431687"></a>

## FGameplayTagContainer::FromExportString

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 981 · function

```
void FGameplayTagContainer::FromExportString(const FString & ExportString,int32 PortFlags)
```

AST · строки 981–987

```
983 Вызывает Reset()
985 Объявляет — FOutputDeviceNull NullOut;
986 Вызывает FGameplayTagContainer::StaticStruct()->ImportText(*ExportString, this, nullptr, PortFlags, &NullOut, TEXT("FGameplayTagContainer"), true)
```

<a id="sym-1431688"></a>

## FGameplayTagContainer::ImportTextItem

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 989 · function

```
bool FGameplayTagContainer::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 989–1003

```
992 Записывает в Buffer значение FGameplayTagContainer::StaticStruct()->ImportText(Buffer, this, Parent, PortFlags, ErrorText, TEXT("FGameplayTagContainer"), false)
994 Если (Buffer)
997   Вызывает GameplayTags.Remove(FGameplayTag())
1000   Вызывает FillParentTags()
1002 Возвращает true
```

<a id="sym-1431689"></a>

## FGameplayTagContainer::PostScriptConstruct

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1005 · function

```
void FGameplayTagContainer::PostScriptConstruct()
```

Передаёт управление FillParentTags без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1005–1008

```
1007 Вызывает FillParentTags()
```

<a id="sym-1431690"></a>

## FGameplayTagContainer::ToStringSimple

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1010 · function

```
FString FGameplayTagContainer::ToStringSimple(bool bQuoted) const
```

AST · строки 1010–1031

```
1012 Объявляет — FString RetString;
1013 Цикл — for (int i = 0; i < GameplayTags.Num(); ++i)
1015   Если (bQuoted)
1017     Обновляет RetString операцией += с TEXT("\"")
1019   Обновляет RetString операцией += с GameplayTags[i].ToString()
1020   Если (bQuoted)
1022     Обновляет RetString операцией += с TEXT("\"")
1025   Если (i < GameplayTags.Num() - 1)
1027     Обновляет RetString операцией += с TEXT(", ")
1030 Возвращает RetString
```

<a id="sym-1431691"></a>

## FGameplayTagContainer::ToStringsMaxLen

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1033 · function

```
TArray<FString> FGameplayTagContainer::ToStringsMaxLen(int32 MaxLen) const
```

AST · строки 1033–1064

```
1038 Объявляет — TArray<FString> RetStrings;
1039 Объявляет — FString CurLine;
1040 Вызывает CurLine.Reserve(MaxLen)
1041 Цикл — for (int32 i = 0; i < GameplayTags.Num(); ++i)
1043   Объявляет — FString TagString = GameplayTags[i].ToString();
1044   Если (i < GameplayTags.Num() - 1)
1046     Обновляет TagString операцией += с TEXT(",")
1049   Если (CurLine.Len() + TagString.Len() + 1 >= MaxLen)
1051     Вызывает RetStrings.Add(CurLine)
1052     Записывает в CurLine значение TagString
1054   Иначе
1056     Обновляет CurLine операцией += с TagString + TEXT(" ")
1059 Если (CurLine.Len() > 0)
1061   Вызывает RetStrings.Add(CurLine)
1063 Возвращает RetStrings
```

<a id="sym-1431692"></a>

## FGameplayTagContainer::NetSerialize

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1066 · function

```
bool FGameplayTagContainer::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1066–1123

```
1069 Объявляет — uint8 IsEmpty = GameplayTags.Num() == 0;
1070 Вызывает Ar.SerializeBits(&IsEmpty, 1)
1071 Если (IsEmpty)
1073   Если (GameplayTags.Num() > 0)
1075     Вызывает Reset()
1077   Записывает в bOutSuccess значение true
1078   Возвращает true
1083 Объявляет — const int32 NumBitsForContainerSize = UGameplayTagsManager::Get().NumBitsForContainerSize;
1085 Если (Ar.IsSaving())
1087   Объявляет — uint16 NumTags = IntCastChecked<uint16, int32>(GameplayTags.Num());
1088   Объявляет — const uint16 MaxSize = (1 << NumBitsForContainerSize) - 1;
1089   Если (!ensureMsgf(GameplayTags.Num() <= MaxSize, TEXT("TagContainer has %d elements when max is %d! Tags: %s"), GameplayTags.Num(), MaxSize, *ToStringSimple()))
1091     Записывает в NumTags значение MaxSize
1094   Вызывает Ar.SerializeBits(&NumTags, NumBitsForContainerSize)
1095   Цикл — for (int32 idx=0; idx < NumTags;++idx)
1097     Объявляет — FGameplayTag& Tag = GameplayTags[idx];
1098     Вызывает Tag.NetSerialize_Packed(Ar, Map, bOutSuccess)
1100     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1101       Вызывает UGameplayTagsManager::Get().NotifyTagReplicated(Tag, true)
1105 Иначе
1108   Объявляет — uint16 NumTags = 0;
1109   Вызывает Ar.SerializeBits(&NumTags, NumBitsForContainerSize)
1111   Вызывает GameplayTags.Empty(NumTags)
1112   Вызывает GameplayTags.AddDefaulted(NumTags)
1113   Цикл — for (int32 idx = 0; idx < NumTags; ++idx)
1115     Вызывает GameplayTags[idx].NetSerialize_Packed(Ar, Map, bOutSuccess)
1117   Вызывает FillParentTags()
1121 Записывает в bOutSuccess значение true
1122 Возвращает true
```

<a id="sym-1431693"></a>

## FGameplayTagContainer::ToMatchingText

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1125 · function

```
FText FGameplayTagContainer::ToMatchingText(EGameplayContainerMatchType MatchType,bool bInvertCondition) const
```

AST · строки 1125–1161

```
1127 Операция — enum class EMatchingTypes : int8 { Inverted = 0x01, All = 0x02 }
1133 Операция — #define LOCTEXT_NAMESPACE "FGameplayTagContainer"
1134 Объявляет — const FText MatchingDescription[] = { LOCTEXT("MatchesAnyGameplayTags", "Has any tags in set: {GameplayTagSet}"), LOCTEXT("NotMatchesAnyGameplayTags", "Does not have any tags in set: {GameplayTagSet}"), LOCTEXT("MatchesAllGameplayTags", "Has all tags in set: {GameplayTagSet}"), LOCTEXT("NotMatchesAllGameplayTags", "Does not have all tags in set: {GameplayTagSet}") };
1141 Операция — #undef LOCTEXT_NAMESPACE
1143 Объявляет — int32 DescriptionIndex = bInvertCondition ? static_cast<int32>(EMatchingTypes::Inverted) : 0;
1144 Выбор ветви — switch (MatchType)
1146   Ветка EGameplayContainerMatchType::All
1147     Обновляет DescriptionIndex операцией |= с static_cast<int32>(EMatchingTypes::All)
1148     Выходит из ближайшего цикла или switch — break;
1150   Ветка EGameplayContainerMatchType::Any
1151     Выходит из ближайшего цикла или switch — break;
1153   Ветка default
1154     Вызывает UE_LOGF(LogGameplayTags, Warning, "Invalid value for TagsToMatch (EGameplayContainerMatchType) %d.  Should only be Any or All.", static_cast<int32>(MatchType))
1155     Выходит из ближайшего цикла или switch — break;
1158 Объявляет — FFormatNamedArguments Arguments;
1159 Вызывает Arguments.Add(TEXT("GameplayTagSet"), FText::FromString(*ToString()))
1160 Возвращает FText::Format(MatchingDescription[DescriptionIndex], Arguments)
```

<a id="sym-1431694"></a>

## FGameplayTag::GetSingleTagContainer

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1163 · function

```
FGameplayTagContainer FGameplayTag::GetSingleTagContainer() const
```

AST · строки 1163–1178

```
1165 Вызывает SCOPE_CYCLE_COUNTER(STAT_FGameplayTag_GetSingleTagContainer)
1167 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(*this);
1169 Если (TagNode.IsValid())
1171   Возвращает TagNode->GetSingleTagContainer()
1175 Вызывает ensureMsgf(!IsValid(), TEXT("GetSingleTagContainer passed invalid gameplay tag %s, only registered tags can be queried"), *GetTagName().ToString())
1177 Возвращает FGameplayTagContainer::EmptyContainer
```

<a id="sym-1431695"></a>

## FGameplayTag::RequestGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1180 · function

```
FGameplayTag FGameplayTag::RequestGameplayTag(const FName & TagName,bool ErrorIfNotFound)
```

AST · строки 1180–1183

```
1182 Возвращает UGameplayTagsManager::Get().RequestGameplayTag(TagName, ErrorIfNotFound)
```

<a id="sym-1431696"></a>

## FGameplayTag::IsValidGameplayTagString

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1185 · function

```
bool FGameplayTag::IsValidGameplayTagString(const FString & TagString,FText * OutError,FString * OutFixedString)
```

AST · строки 1185–1188

```
1187 Возвращает UGameplayTagsManager::Get().IsValidGameplayTagString(TagString, OutError, OutFixedString)
```

<a id="sym-1431697"></a>

## FGameplayTag::GetGameplayTagParents

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1190 · function

```
FGameplayTagContainer FGameplayTag::GetGameplayTagParents() const
```

AST · строки 1190–1193

```
1192 Возвращает UGameplayTagsManager::Get().RequestGameplayTagParents(*this)
```

<a id="sym-1431698"></a>

## FGameplayTag::ParseParentTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1195 · function

```
void FGameplayTag::ParseParentTags(TArray<FGameplayTag> & UniqueParentTags) const
```

AST · строки 1195–1215

```
1198 Объявляет — FName RawTag = GetTagName();
1199 Объявляет — TStringBuilder<FName::StringBufferSize> TagBuffer(InPlace, RawTag);
1200 Объявляет — FStringView TagView = TagBuffer.ToView();
1202 Объявляет — int32 DotIndex = UE::String::FindLastChar(TagView, TEXT('.'));
1204 Цикл с условием — while (DotIndex != INDEX_NONE)
1207   Вызывает TagView.LeftInline(DotIndex)
1208   Записывает в DotIndex значение UE::String::FindLastChar(TagView, TEXT('.'))
1211   Объявляет — FGameplayTag ParentTag = FGameplayTag(FName(TagView));
1213   Вызывает UniqueParentTags.AddUnique(MoveTemp(ParentTag))
```

<a id="sym-1431699"></a>

## FGameplayTag::GetTagLeafName

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1217 · function

```
FName FGameplayTag::GetTagLeafName() const
```

AST · строки 1217–1235

```
1219 Объявляет — FName RawTag = GetTagName();
1220 Если (RawTag.IsNone())
1222   Возвращает RawTag
1225 Объявляет — const TStringBuilder<FName::StringBufferSize> TagBuffer(InPlace, RawTag);
1226 Объявляет — FStringView TagView = TagBuffer.ToView();
1227 Объявляет — const int32 DotIndex = UE::String::FindLastChar(TagView, TEXT('.'));
1228 Если (DotIndex == INDEX_NONE)
1230   Возвращает RawTag
1233 Вызывает TagView.RightChopInline(DotIndex + 1)
1234 Возвращает FName(TagView)
```

<a id="sym-1431700"></a>

## FGameplayTag::MatchesTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1237 · function

```
bool FGameplayTag::MatchesTag(const FGameplayTag & TagToCheck) const
```

AST · строки 1237–1253

```
1239 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FGameplayTag_MatchesTag, GEnableGameplayTagDetailedStats)
1241 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(*this);
1243 Если (TagNode.IsValid())
1245   Возвращает TagNode->GetSingleTagContainer().HasTag(TagToCheck)
1250 Вызывает ensureMsgf(!IsValid(), TEXT("MatchesTag called on an invalid gameplay tag %s, only registered tags can be used in containers"), *GetTagName().ToString())
1252 Возвращает false
```

<a id="sym-1431701"></a>

## FGameplayTag::MatchesAny

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1255 · function

```
bool FGameplayTag::MatchesAny(const FGameplayTagContainer & ContainerToCheck) const
```

AST · строки 1255–1271

```
1257 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FGameplayTag_MatchesAny, GEnableGameplayTagDetailedStats)
1259 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = UGameplayTagsManager::Get().FindTagNode(*this);
1261 Если (TagNode.IsValid())
1263   Возвращает TagNode->GetSingleTagContainer().HasAny(ContainerToCheck)
1268 Вызывает ensureMsgf(!IsValid(), TEXT("MatchesAny called on an invalid gameplay tag %s, only registered tags can be used in containers"), *GetTagName().ToString())
1270 Возвращает false
```

<a id="sym-1431702"></a>

## FGameplayTag::MatchesTagDepth

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1273 · function

```
int32 FGameplayTag::MatchesTagDepth(const FGameplayTag & TagToCheck) const
```

AST · строки 1273–1276

```
1275 Возвращает UGameplayTagsManager::Get().GameplayTagsMatchDepth(*this, TagToCheck)
```

<a id="sym-1431703"></a>

## FGameplayTag::FGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1278 · function

```
FGameplayTag::FGameplayTag(const FName & Name)
```

AST · строки 1278–1282

```
1279 Инициализирует — : TagName(Name)
1280 Пустое тело функции.
```

<a id="sym-1431704"></a>

## FGameplayTag::SerializeFromMismatchedTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1284 · function

```
bool FGameplayTag::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1284–1292

```
1286 Если (Tag.Type == NAME_NameProperty)
1288   Операция — Slot << TagName
1289   Возвращает true
1291 Возвращает false
```

<a id="sym-1431705"></a>

## FGameplayTag::RequestDirectParent

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1294 · function

```
FGameplayTag FGameplayTag::RequestDirectParent() const
```

AST · строки 1294–1297

```
1296 Возвращает UGameplayTagsManager::Get().RequestGameplayTagDirectParent(*this)
```

<a id="sym-1431706"></a>

## FGameplayTag::NetSerialize

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1299 · function

```
bool FGameplayTag::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1299–1312

```
1301 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
1302   Если (Ar.IsSaving())
1304     Вызывает UGameplayTagsManager::Get().NotifyTagReplicated(*this, false)
1308 Вызывает NetSerialize_Packed(Ar, Map, bOutSuccess)
1310 Записывает в bOutSuccess значение true
1311 Возвращает true
```

<a id="sym-1431707"></a>

## CreateNetfieldExportGroupForNetworkGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1314 · function

```
TSharedPtr<FNetFieldExportGroup> CreateNetfieldExportGroupForNetworkGameplayTags(const UGameplayTagsManager & TagManager,const TCHAR * NetFieldExportGroupName)
```

AST · строки 1314–1334

```
1316 Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = TSharedPtr<FNetFieldExportGroup>(new FNetFieldExportGroup());
1318 Объявляет — const TArray<TSharedPtr<FGameplayTagNode>>& NetworkGameplayTagNodeIndex = TagManager.GetNetworkGameplayTagNodeIndex();
1320 Записывает в NetFieldExportGroup->PathName значение NetFieldExportGroupName
1321 Вызывает NetFieldExportGroup->NetFieldExports.SetNum(NetworkGameplayTagNodeIndex.Num())
1323 Цикл — for (int32 i = 0; i < NetworkGameplayTagNodeIndex.Num(); i++)
1325   Объявляет — FNetFieldExport NetFieldExport( i, 0, NetworkGameplayTagNodeIndex[i]->GetCompleteTagName());
1330   Записывает в NetFieldExportGroup->NetFieldExports[i] значение NetFieldExport
1333 Возвращает NetFieldExportGroup
```

<a id="sym-1431708"></a>

## FGameplayTag::NetSerialize_ForReplayUsingFastReplication

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1336 · function

```
bool FGameplayTag::NetSerialize_ForReplayUsingFastReplication(FArchive & Ar,UPackageMapClient & PackageMapClient)
```

AST · строки 1336–1398

```
1338 Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
1339 Объявляет — FGameplayTagNetIndex NetIndex = INVALID_TAGNETINDEX;
1342 Объявляет — const TCHAR* NetFieldExportGroupName = TEXT("NetworkGameplayTagNodeIndex");
1345 Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = PackageMapClient.GetNetFieldExportGroup(NetFieldExportGroupName);
1347 Если (Ar.IsSaving())
1350   Если (!NetFieldExportGroup.IsValid())
1352     Записывает в NetFieldExportGroup значение CreateNetfieldExportGroupForNetworkGameplayTags(TagManager, NetFieldExportGroupName)
1353     Вызывает PackageMapClient.AddNetFieldExportGroup(NetFieldExportGroupName, NetFieldExportGroup)
1356   Записывает в NetIndex значение TagManager.GetNetIndexFromTag(*this)
1358   Если (NetIndex != TagManager.GetInvalidTagNetIndex() && NetIndex != INVALID_TAGNETINDEX)
1360     Вызывает PackageMapClient.TrackNetFieldExport(NetFieldExportGroup.Get(), NetIndex)
1362   Иначе
1364     Записывает в NetIndex значение INVALID_TAGNETINDEX
1368 Объявляет — uint32 NetIndex32 = NetIndex;
1369 Вызывает Ar.SerializeIntPacked(NetIndex32)
1370 Записывает в NetIndex значение IntCastChecked<uint16, uint32>(NetIndex32)
1372 Если (Ar.IsLoading())
1375   Если (NetIndex != INVALID_TAGNETINDEX && ensure(NetFieldExportGroup.IsValid()) && ensure(NetIndex < NetFieldExportGroup->NetFieldExports.Num()))
1377     Записывает в TagName значение NetFieldExportGroup->NetFieldExports[NetIndex].ExportName
1380     Объявляет — const FGameplayTag Tag = TagManager.RequestGameplayTag(TagName, false);
1383     Если (!Tag.IsValid() && !NetFieldExportGroup->NetFieldExports[NetIndex].bIncompatible)
1385       Вызывает UE_LOGF(LogGameplayTags, Warning, "Gameplay tag not found (marking incompatible): %ls", *TagName.ToString())
1386       Записывает в NetFieldExportGroup->NetFieldExports[NetIndex].bIncompatible значение true
1389     Записывает в TagName значение Tag.TagName
1391   Иначе
1393     Записывает в TagName значение NAME_None
1397 Возвращает true
```

<a id="sym-1431709"></a>

## UE::GameplayTags::GameplayTagDynamicSerialization::NetSerialize_ForReplay

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1403 · function

```
bool UE::GameplayTags::GameplayTagDynamicSerialization::NetSerialize_ForReplay(FGameplayTag & GameplayTag,FArchive & Ar,UPackageMapClient & PackageMapClient)
```

AST · строки 1403–1499

```
1405 Объявляет — using namespace UE::Net;
1407 Объявляет — const FNetTokenResolveContext* NetTokenResolveContext = PackageMapClient.GetNetTokenResolveContext();
1408 Объявляет — FGameplayTagTokenStore* TagTokenDataStore = NetTokenResolveContext ? NetTokenResolveContext->NetTokenStore->GetDataStore<UE::Net::FGameplayTagTokenStore>() : nullptr;
1409 Если (!TagTokenDataStore)
1411   Возвращает false
1414 Объявляет — const TCHAR* NetFieldExportGroupName = TEXT("NetworkGameplayTagDynamicIndex");
1415 Объявляет — TSharedPtr<FNetFieldExportGroup> NetFieldExportGroup = PackageMapClient.GetNetFieldExportGroup(NetFieldExportGroupName);
1416 Объявляет — FNetToken TagToken;
1418 Если (Ar.IsSaving())
1420   Записывает в TagToken значение TagTokenDataStore->GetOrCreateToken(GameplayTag)
1424   Вызывает TagTokenDataStore->WriteNetToken(Ar, TagToken)
1427   Если (TagToken.IsValid())
1430     Если (!NetFieldExportGroup.IsValid())
1432       Записывает в NetFieldExportGroup значение TSharedPtr<FNetFieldExportGroup>(new FNetFieldExportGroup())
1433       Записывает в NetFieldExportGroup->PathName значение NetFieldExportGroupName
1434       Вызывает PackageMapClient.AddNetFieldExportGroup(NetFieldExportGroupName, NetFieldExportGroup)
1438     Объявляет — const uint32 TagTokenIndex = TagToken.GetIndex();
1439     Если (!NetFieldExportGroup->NetFieldExports.IsValidIndex(TagTokenIndex))
1441       Вызывает NetFieldExportGroup->NetFieldExports.SetNum(TagTokenIndex + 1, EAllowShrinking::No)
1442       Записывает в NetFieldExportGroup->bDirtyForReplay значение true
1444     Вызывает ensure(NetFieldExportGroup->NetFieldExports.IsValidIndex(TagTokenIndex))
1445     Объявляет — FNetFieldExport& NetFieldExport = NetFieldExportGroup->NetFieldExports[TagTokenIndex];
1448     Если (!NetFieldExport.bExported)
1450       Записывает в NetFieldExport значение FNetFieldExport(TagTokenIndex, 0, GameplayTag.GetTagName())
1451       Вызывает UE_LOGF(LogGameplayTags, Verbose, "Replay> Exported Tag %ls as NetFieldIndex %u", *NetFieldExport.ExportName.ToString(), TagTokenIndex)
1455     Вызывает PackageMapClient.TrackNetFieldExport(NetFieldExportGroup.Get(), TagTokenIndex)
1457   Возвращает true
1459 Иначе
1459   Если (Ar.IsLoading())
1462     Записывает в TagToken значение TagTokenDataStore->ReadNetToken(Ar)
1464     Если (Ar.IsError())
1466       Возвращает false
1469     Если (TagToken.IsValid())
1471       Объявляет — const uint32 TagTokenIndex = TagToken.GetIndex();
1472       Если (ensure(NetFieldExportGroup.IsValid()) && ensure(TagTokenIndex < (uint32)NetFieldExportGroup->NetFieldExports.Num()))
1474         Объявляет — FName TagName = NetFieldExportGroup->NetFieldExports[TagTokenIndex].ExportName;
1478         Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
1479         Записывает в GameplayTag значение TagManager.RequestGameplayTag(TagName, false)
1482         Если (!GameplayTag.IsValid() && !NetFieldExportGroup->NetFieldExports[TagTokenIndex].bIncompatible)
1484           Вызывает UE_LOGF(LogGameplayTags, Warning, "Gameplay tag not found (marking incompatible): %ls", *TagName.ToString())
1485           Записывает в NetFieldExportGroup->NetFieldExports[TagTokenIndex].bIncompatible значение true
1487         Возвращает true
1489       Иначе
1491         Записывает в GameplayTag значение FGameplayTag()
1492         Возвращает false
1495     Записывает в GameplayTag значение FGameplayTag()
1496     Возвращает true
1498 Возвращает false
```

<a id="sym-1431710"></a>

## UE::GameplayTags::GameplayTagDynamicSerialization::NetSerialize

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1501 · function

```
bool UE::GameplayTags::GameplayTagDynamicSerialization::NetSerialize(FGameplayTag & GameplayTag,FArchive & Ar,UPackageMap * Map)
```

AST · строки 1501–1568

```
1503 Объявляет — using namespace UE::Net;
1506 Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Map);
1507 Если (const bool bIsReplay = PackageMapClient && PackageMapClient->GetConnection() && PackageMapClient->GetConnection()->IsInternalAck())
1509   Возвращает NetSerialize_ForReplay(GameplayTag, Ar, *PackageMapClient)
1512 Если (Ar.IsSaving())
1514   Объявляет — UE::Net::FNetTokenExportContext* ExportContext = FNetTokenExportContext::GetNetTokenExportContext(Ar);
1515   Объявляет — UE::Net::FNetTokenStore* NetTokenStore = ExportContext ? ExportContext->GetNetTokenStore() : nullptr;
1516   Объявляет — FGameplayTagTokenStore* TagTokenStore = NetTokenStore ? NetTokenStore->GetDataStore<UE::Net::FGameplayTagTokenStore>() : nullptr;
1517   Если (ensure(TagTokenStore))
1519     Объявляет — FNetToken TagToken;
1520     Если (GameplayTag.IsValid())
1522       Записывает в TagToken значение TagTokenStore->GetOrCreateToken(GameplayTag)
1525     Вызывает UE_NET_TRACE_DYNAMIC_NAME_SCOPE(*TagToken.ToString(), static_cast<FNetBitWriter&>(Ar), GetTraceCollector(static_cast<FNetBitWriter&>(Ar)), ENetTraceVerbosity::VeryVerbose)
1529     Вызывает TagTokenStore->WriteNetToken(Ar, TagToken)
1532     Вызывает ExportContext->AddNetTokenPendingExport(TagToken)
1534     Возвращает true
1536   Иначе
1538     Вызывает UE_LOGF(LogGameplayTags, Error, "FGameplayTag::NetSerialize::Could not find required FGameplayTagTokenStore")
1539     Вызывает ensure(false)
1542 Иначе
1542   Если (Ar.IsLoading())
1545     Объявляет — const FNetTokenResolveContext* NetTokenResolveContext = Map ? Map->GetNetTokenResolveContext() : nullptr;
1546     Объявляет — FGameplayTagTokenStore* TagTokenStore = NetTokenResolveContext ? NetTokenResolveContext->NetTokenStore->GetDataStore<UE::Net::FGameplayTagTokenStore>() : nullptr;
1547     Если (ensure(TagTokenStore))
1550       Объявляет — FNetToken TagToken = TagTokenStore->ReadNetToken(Ar);
1551       Если (Ar.IsError())
1553         Возвращает false
1557       Записывает в GameplayTag значение TagTokenStore->ResolveToken(TagToken, NetTokenResolveContext->RemoteNetTokenStoreState)
1558       Возвращает true
1560     Иначе
1562       Вызывает UE_LOGF(LogGameplayTags, Error, "FGameplayTag::NetSerialize::Could not find required FGameplayTagTokenStore")
1563       Вызывает ensure(false)
1564       Вызывает Ar.SetError()
1567 Возвращает false
```

<a id="sym-1431711"></a>

## FGameplayTag::NetSerialize_Packed

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1572 · function

```
bool FGameplayTag::NetSerialize_Packed(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 1572–1630

```
1574 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_FGameplayTag_NetSerialize, GEnableGameplayTagDetailedStats)
1575 Объявляет — UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
1578 Объявляет — bool bUseFastReplication = TagManager.ShouldUseFastReplication();
1579 Объявляет — bool bUseDynamicReplication = TagManager.ShouldUseDynamicReplication();
1581 Вызывает Ar.UsingCustomVersion(FEngineNetworkCustomVersion::Guid)
1582 Объявляет — const bool bSerializeReplicationMethod = (Ar.EngineNetVer() >= FEngineNetworkCustomVersion::CustomExports);
1583 Если (bSerializeReplicationMethod)
1585   Вызывает Ar.SerializeBits(&bUseFastReplication, 1)
1586   Если (!bUseFastReplication)
1588     Вызывает Ar.SerializeBits(&bUseDynamicReplication, 1)
1591 Иначе
1593   Записывает в bUseFastReplication значение GOldReplaysUseGameplayTagFastReplication
1594   Записывает в bUseDynamicReplication значение false
1597 Если (bUseFastReplication)
1599   Объявляет — UPackageMapClient* PackageMapClient = Cast<UPackageMapClient>(Map);
1601   Объявляет — const bool bIsReplay = PackageMapClient && PackageMapClient->GetConnection() && PackageMapClient->GetConnection()->IsInternalAck();
1602   Если (bIsReplay)
1604     Возвращает NetSerialize_ForReplayUsingFastReplication(Ar, *PackageMapClient)
1607   Объявляет — FGameplayTagNetIndex NetIndex = INVALID_TAGNETINDEX;
1608   Если (Ar.IsSaving())
1610     Записывает в NetIndex значение TagManager.GetNetIndexFromTag(*this)
1611     Вызывает SerializeTagNetIndexPacked(Ar, NetIndex, TagManager.GetNetIndexFirstBitSegment(), TagManager.GetNetIndexTrueBitNum())
1613   Иначе
1615     Вызывает SerializeTagNetIndexPacked(Ar, NetIndex, TagManager.GetNetIndexFirstBitSegment(), TagManager.GetNetIndexTrueBitNum())
1616     Записывает в TagName значение TagManager.GetTagNameFromNetIndex(NetIndex)
1619 Иначе
1619   Если (bUseDynamicReplication)
1621     Вызывает UE::GameplayTags::GameplayTagDynamicSerialization::NetSerialize(*this, Ar, Map)
1623   Иначе
1625     Операция — Ar << TagName
1628 Записывает в bOutSuccess значение true
1629 Возвращает true
```

<a id="sym-1431712"></a>

## FGameplayTag::PostSerialize

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1632 · function

```
void FGameplayTag::PostSerialize(const FArchive & Ar)
```

AST · строки 1632–1663

```
1636 Если (Ar.IsLoading() && Ar.IsPersistent() && !(Ar.GetPortFlags() & PPF_Duplicate) && !(Ar.GetPortFlags() & PPF_DuplicateForPIE))
1639   Вызывает UGameplayTagsManager::Get().SingleGameplayTagLoaded(*this, Ar.GetSerializedProperty())
1642 Если (Ar.IsSaving())
1644   Если (IsValid())
1647     Вызывает Ar.MarkSearchableName(FGameplayTag::StaticStruct(), TagName)
1649   Ветка препроцессора — #if WITH_EDITOR
1650     Если (Ar.IsCooking())
1652       Объявляет — FArchiveSavePackageData* SavePackageData = const_cast<FArchive&>(Ar).GetSavePackageData();
1653       Вызывает check(SavePackageData)
1654       Объявляет — FObjectSavePackageSerializeContext& SaveContext = SavePackageData->SavePackageContext;
1656       Если (SaveContext.IsHarvestingCookDependencies())
1658         Вызывает SaveContext.AddCookLoadDependency(UGameplayTagsManager::Get().CreateCookDependency(*this))
```

<a id="sym-1431713"></a>

## FGameplayTag::ImportTextItem

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1665 · function

```
bool FGameplayTag::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 1665–1695

```
1667 Объявляет — FString ImportedTag;
1668 Объявляет — const TCHAR* NewBuffer = FPropertyHelpers::ReadToken(Buffer, ImportedTag, true);
1669 Если (!NewBuffer)
1672   Возвращает false
1675 Объявляет — const TCHAR* OriginalBuffer = Buffer;
1676 Записывает в Buffer значение NewBuffer
1678 Если (ImportedTag == TEXT("None") || ImportedTag.IsEmpty())
1681   Записывает в TagName значение NAME_None
1682   Возвращает true
1685 Если (ImportedTag[0] == '(')
1688   Объявляет — UScriptStruct* ScriptStruct = FGameplayTag::StaticStruct();
1689   Записывает в Buffer значение ScriptStruct->ImportText(OriginalBuffer, this, Parent, PortFlags, ErrorText, ScriptStruct->GetName(), false)
1690   Вызывает UGameplayTagsManager::Get().ImportSingleGameplayTag(*this, TagName, !!(PortFlags & PPF_SerializedAsImportText))
1691   Возвращает true
1694 Возвращает UGameplayTagsManager::Get().ImportSingleGameplayTag(*this, FName(*ImportedTag), !!(PortFlags & PPF_SerializedAsImportText))
```

<a id="sym-1431714"></a>

## FGameplayTag::FromExportString

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1697 · function

```
void FGameplayTag::FromExportString(const FString & ExportString,int32 PortFlags)
```

AST · строки 1697–1703

```
1699 Записывает в TagName значение NAME_None
1701 Объявляет — FOutputDeviceNull NullOut;
1702 Вызывает FGameplayTag::StaticStruct()->ImportText(*ExportString, this, nullptr, PortFlags, &NullOut, TEXT("FGameplayTag"), true)
```

<a id="sym-1431715"></a>

## FGameplayTagNativeAdder::FGameplayTagNativeAdder

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1705 · function

```
FGameplayTagNativeAdder::FGameplayTagNativeAdder()
```

AST · строки 1705–1709

```
1707 Записывает в AddTagsHandle значение UGameplayTagsManager::CallOrRegister_OnAddNativeTagsDelegate( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FGameplayTagNativeAdder::AddTags))
```

<a id="sym-1431716"></a>

## FGameplayTagNativeAdder::~FGameplayTagNativeAdder

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1711 · function

```
FGameplayTagNativeAdder::~FGameplayTagNativeAdder()
```

Передаёт управление UGameplayTagsManager::UnregisterNativeTagDelegate с аргументами AddTagsHandle. Сам вызов записан как отдельная инструкция.

AST · строки 1711–1714

```
1713 Вызывает UGameplayTagsManager::UnregisterNativeTagDelegate(AddTagsHandle)
```

<a id="sym-1431717"></a>

## FGameplayTagQuery::FGameplayTagQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1716 · function

```
FGameplayTagQuery::FGameplayTagQuery()
```

AST · строки 1716–1719

```
1717 Инициализирует — : TokenStreamVersion(EGameplayTagQueryStreamVersion::LatestVersion)
1718 Пустое тело функции.
```

<a id="sym-1431718"></a>

## FGameplayTagQuery::FGameplayTagQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1721 · function

```
FGameplayTagQuery::FGameplayTagQuery(FGameplayTagQuery const & Other)
```

AST · строки 1721–1724

```
1723 Записывает в *this значение Other
```

<a id="sym-1431719"></a>

## FGameplayTagQuery::FGameplayTagQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1726 · function

```
FGameplayTagQuery::FGameplayTagQuery(FGameplayTagQuery && Other)
```

AST · строки 1726–1729

```
1728 Записывает в *this значение MoveTemp(Other)
```

<a id="sym-1431720"></a>

## FGameplayTagQuery::operator =

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1732 · function

```
FGameplayTagQuery & FGameplayTagQuery::operator =(FGameplayTagQuery const & Other)
```

Границы Ctags · строки 1732–1743

```
1734 Если (this != &Other)
1736   Записывает в TokenStreamVersion значение Other.TokenStreamVersion
1737   Записывает в TagDictionary значение Other.TagDictionary
1738   Записывает в QueryTokenStream значение Other.QueryTokenStream
1739   Записывает в UserDescription значение Other.UserDescription
1740   Записывает в AutoDescription значение Other.AutoDescription
1742 Возвращает *this
```

<a id="sym-1431721"></a>

## FGameplayTagQuery::operator =

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1745 · function

```
FGameplayTagQuery & FGameplayTagQuery::operator =(FGameplayTagQuery && Other)
```

Границы Ctags · строки 1745–1753

```
1747 Записывает в TokenStreamVersion значение Other.TokenStreamVersion
1748 Записывает в TagDictionary значение MoveTemp(Other.TagDictionary)
1749 Записывает в QueryTokenStream значение MoveTemp(Other.QueryTokenStream)
1750 Записывает в UserDescription значение MoveTemp(Other.UserDescription)
1751 Записывает в AutoDescription значение MoveTemp(Other.AutoDescription)
1752 Возвращает *this
```

<a id="sym-1431722"></a>

## FGameplayTagQuery::operator ==

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1755 · function

```
bool FGameplayTagQuery::operator ==(const FGameplayTagQuery & Other) const
```

AST · строки 1755–1762

```
1757 Возвращает TokenStreamVersion == Other.TokenStreamVersion && TagDictionary == Other.TagDictionary && QueryTokenStream == Other.QueryTokenStream && UserDescription == Other.UserDescription && AutoDescription == Other.AutoDescription
```

<a id="sym-1431723"></a>

## FGameplayTagQuery::operator !=

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1764 · function

```
bool FGameplayTagQuery::operator !=(const FGameplayTagQuery & Other) const
```

AST · строки 1764–1767

```
1766 Возвращает !(*this == Other)
```

<a id="sym-1431724"></a>

## FGameplayTagQuery::Matches

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1769 · function

```
bool FGameplayTagQuery::Matches(FGameplayTagContainer const & Tags) const
```

AST · строки 1769–1778

```
1771 Если (IsEmpty())
1773   Возвращает false
1776 Объявляет — FQueryEvaluator QE(*this);
1777 Возвращает QE.Eval(Tags)
```

<a id="sym-1431725"></a>

## FGameplayTagQuery::IsEmpty

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1780 · function

```
bool FGameplayTagQuery::IsEmpty() const
```

AST · строки 1780–1783

```
1782 Возвращает (QueryTokenStream.Num() == 0)
```

<a id="sym-1431726"></a>

## FGameplayTagQuery::Clear

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1785 · function

```
void FGameplayTagQuery::Clear()
```

AST · строки 1785–1788

```
1787 Записывает в *this значение FGameplayTagQuery::EmptyQuery
```

<a id="sym-1431727"></a>

## FGameplayTagQuery::GetQueryExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1790 · function

```
void FGameplayTagQuery::GetQueryExpr(FGameplayTagQueryExpression & OutExpr) const
```

AST · строки 1790–1795

```
1793 Объявляет — FQueryEvaluator QE(*this);
1794 Вызывает QE.Read(OutExpr)
```

<a id="sym-1431728"></a>

## FGameplayTagQuery::GetGameplayTagArray

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1797 · function

```
const TArray<FGameplayTag> & FGameplayTagQuery::GetGameplayTagArray() const
```

Границы Ctags · строки 1797–1800

```
1799 Возвращает TagDictionary
```

<a id="sym-1431729"></a>

## FGameplayTagQuery::Serialize

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1802 · function

```
void FGameplayTagQuery::Serialize(FArchive & Ar)
```

AST · строки 1802–1816

```
1804 Операция — Ar << TokenStreamVersion
1805 Операция — Ar << TagDictionary
1806 Операция — Ar << QueryTokenStream
1808 Ветка препроцессора — #if WITH_EDITOR
1809   Если (!Ar.IsCooking())
1812     Операция — Ar << UserDescription
1813     Операция — Ar << AutoDescription
```

<a id="sym-1431730"></a>

## FGameplayTagQuery::Build

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1818 · function

```
void FGameplayTagQuery::Build(FGameplayTagQueryExpression & RootQueryExpr,FString InUserDescription)
```

AST · строки 1818–1833

```
1820 Записывает в TokenStreamVersion значение EGameplayTagQueryStreamVersion::LatestVersion
1821 Записывает в UserDescription значение InUserDescription
1824 Вызывает QueryTokenStream.Reset(128)
1825 Вызывает TagDictionary.Reset()
1828 Вызывает QueryTokenStream.Add(EGameplayTagQueryStreamVersion::LatestVersion)
1831 Вызывает QueryTokenStream.Add(1)
1832 Вызывает RootQueryExpr.EmitTokens(QueryTokenStream, TagDictionary)
```

<a id="sym-1431731"></a>

## FGameplayTagQuery::BuildQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1836 · function

```
FGameplayTagQuery FGameplayTagQuery::BuildQuery(FGameplayTagQueryExpression & RootQueryExpr,FString InDescription)
```

AST · строки 1836–1841

```
1838 Объявляет — FGameplayTagQuery Q;
1839 Вызывает Q.Build(RootQueryExpr, InDescription)
1840 Возвращает Q
```

<a id="sym-1431732"></a>

## FGameplayTagQuery::MakeQuery_MatchAnyTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1844 · function

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchAnyTags(FGameplayTagContainer const & InTags)
```

AST · строки 1844–1852

```
1846 Возвращает FGameplayTagQuery::BuildQuery ( FGameplayTagQueryExpression() .AnyTagsMatch() .AddTags(InTags) )
```

<a id="sym-1431733"></a>

## FGameplayTagQuery::MakeQuery_MatchAllTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1855 · function

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchAllTags(FGameplayTagContainer const & InTags)
```

AST · строки 1855–1863

```
1857 Возвращает FGameplayTagQuery::BuildQuery ( FGameplayTagQueryExpression() .AllTagsMatch() .AddTags(InTags) )
```

<a id="sym-1431734"></a>

## FGameplayTagQuery::MakeQuery_MatchNoTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1866 · function

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchNoTags(FGameplayTagContainer const & InTags)
```

AST · строки 1866–1874

```
1868 Возвращает FGameplayTagQuery::BuildQuery ( FGameplayTagQueryExpression() .NoTagsMatch() .AddTags(InTags) )
```

<a id="sym-1431735"></a>

## FGameplayTagQuery::MakeQuery_ExactMatchAnyTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1877 · function

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_ExactMatchAnyTags(FGameplayTagContainer const & InTags)
```

AST · строки 1877–1885

```
1879 Возвращает FGameplayTagQuery::BuildQuery ( FGameplayTagQueryExpression() .AnyTagsExactMatch() .AddTags(InTags) )
```

<a id="sym-1431736"></a>

## FGameplayTagQuery::MakeQuery_ExactMatchAllTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1888 · function

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_ExactMatchAllTags(FGameplayTagContainer const & InTags)
```

AST · строки 1888–1896

```
1890 Возвращает FGameplayTagQuery::BuildQuery ( FGameplayTagQueryExpression() .AllTagsExactMatch() .AddTags(InTags) )
```

<a id="sym-1431737"></a>

## FGameplayTagQuery::MakeQuery_MatchTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1899 · function

```
FGameplayTagQuery FGameplayTagQuery::MakeQuery_MatchTag(FGameplayTag const & InTag)
```

AST · строки 1899–1907

```
1901 Возвращает FGameplayTagQuery::BuildQuery ( FGameplayTagQueryExpression() .AllTagsMatch() .AddTag(InTag) )
```

<a id="sym-1431738"></a>

## FQueryEvaluator::CreateEditableQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1912 · function

```
UEditableGameplayTagQuery * FQueryEvaluator::CreateEditableQuery()
```

AST · строки 1912–1936

```
1914 Записывает в CurStreamIdx значение 0
1916 Объявляет — UEditableGameplayTagQuery* const EditableQuery = NewObject<UEditableGameplayTagQuery>(GetTransientPackage(), NAME_None, RF_Transactional);
1919 Если (!Query.IsEmpty())
1921   Записывает в Version значение GetToken()
1922   Если (!bReadError)
1924     Объявляет — uint8 const bHasRootExpression = GetToken();
1925     Если (!bReadError && bHasRootExpression)
1927       Записывает в EditableQuery->RootExpression значение ReadEditableQueryExpr(EditableQuery)
1930   Вызывает ensure(CurStreamIdx == Query.QueryTokenStream.Num())
1933 Записывает в EditableQuery->UserDescription значение Query.UserDescription
1935 Возвращает EditableQuery
```

<a id="sym-1431739"></a>

## FQueryEvaluator::ReadEditableQueryExpr

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 1938 · function

```
UEditableGameplayTagQueryExpression * FQueryEvaluator::ReadEditableQueryExpr(UObject * ExprOuter)
```

AST · строки 1938–2000

```
1940 Объявляет — EGameplayTagQueryExprType const ExprType = (EGameplayTagQueryExprType) GetToken();
1941 Если (bReadError)
1943   Возвращает nullptr
1946 Объявляет — UClass* ExprClass = nullptr;
1947 Выбор ветви — switch (ExprType)
1949   Ветка EGameplayTagQueryExprType::AnyTagsMatch
1950     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_AnyTagsMatch::StaticClass()
1951     Выходит из ближайшего цикла или switch — break;
1952   Ветка EGameplayTagQueryExprType::AllTagsMatch
1953     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_AllTagsMatch::StaticClass()
1954     Выходит из ближайшего цикла или switch — break;
1955   Ветка EGameplayTagQueryExprType::NoTagsMatch
1956     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_NoTagsMatch::StaticClass()
1957     Выходит из ближайшего цикла или switch — break;
1958   Ветка EGameplayTagQueryExprType::AnyExprMatch
1959     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_AnyExprMatch::StaticClass()
1960     Выходит из ближайшего цикла или switch — break;
1961   Ветка EGameplayTagQueryExprType::AllExprMatch
1962     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_AllExprMatch::StaticClass()
1963     Выходит из ближайшего цикла или switch — break;
1964   Ветка EGameplayTagQueryExprType::NoExprMatch
1965     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_NoExprMatch::StaticClass()
1966     Выходит из ближайшего цикла или switch — break;
1967   Ветка EGameplayTagQueryExprType::AnyTagsExactMatch
1968     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_AnyTagsExactMatch::StaticClass()
1969     Выходит из ближайшего цикла или switch — break;
1970   Ветка EGameplayTagQueryExprType::AllTagsExactMatch
1971     Записывает в ExprClass значение UEditableGameplayTagQueryExpression_AllTagsExactMatch::StaticClass()
1972     Выходит из ближайшего цикла или switch — break;
1975 Объявляет — UEditableGameplayTagQueryExpression* NewExpr = nullptr;
1976 Если (ExprClass)
1978   Записывает в NewExpr значение NewObject<UEditableGameplayTagQueryExpression>(ExprOuter, ExprClass, NAME_None, RF_Transactional)
1979   Если (NewExpr)
1981     Выбор ветви — switch (ExprType)
1983       Ветка EGameplayTagQueryExprType::AnyTagsMatch
1984       Ветка EGameplayTagQueryExprType::AllTagsMatch
1985       Ветка EGameplayTagQueryExprType::NoTagsMatch
1986       Ветка EGameplayTagQueryExprType::AnyTagsExactMatch
1987       Ветка EGameplayTagQueryExprType::AllTagsExactMatch
1988         Вызывает ReadEditableQueryTags(NewExpr)
1989         Выходит из ближайшего цикла или switch — break;
1990       Ветка EGameplayTagQueryExprType::AnyExprMatch
1991       Ветка EGameplayTagQueryExprType::AllExprMatch
1992       Ветка EGameplayTagQueryExprType::NoExprMatch
1993         Вызывает ReadEditableQueryExprList(NewExpr)
1994         Выходит из ближайшего цикла или switch — break;
1999 Возвращает NewExpr
```

<a id="sym-1431740"></a>

## FQueryEvaluator::ReadEditableQueryTags

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2002 · function

```
void FQueryEvaluator::ReadEditableQueryTags(UEditableGameplayTagQueryExpression * EditableQueryExpr)
```

AST · строки 2002–2049

```
2005 Объявляет — FGameplayTagContainer* Tags = nullptr;
2006 Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_AnyTagsMatch::StaticClass()))
2008   Записывает в Tags значение &((UEditableGameplayTagQueryExpression_AnyTagsMatch*)EditableQueryExpr)->Tags
2010 Иначе
2010   Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_AllTagsMatch::StaticClass()))
2012     Записывает в Tags значение &((UEditableGameplayTagQueryExpression_AllTagsMatch*)EditableQueryExpr)->Tags
2014   Иначе
2014     Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_NoTagsMatch::StaticClass()))
2016       Записывает в Tags значение &((UEditableGameplayTagQueryExpression_NoTagsMatch*)EditableQueryExpr)->Tags
2018     Иначе
2018       Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_AnyTagsExactMatch::StaticClass()))
2020         Записывает в Tags значение &((UEditableGameplayTagQueryExpression_AnyTagsExactMatch*)EditableQueryExpr)->Tags
2022       Иначе
2022         Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_AllTagsExactMatch::StaticClass()))
2024           Записывает в Tags значение &((UEditableGameplayTagQueryExpression_AllTagsExactMatch*)EditableQueryExpr)->Tags
2026 Вызывает ensure(Tags)
2028 Если (Tags)
2031   Объявляет — int32 const NumTags = GetToken();
2032   Если (bReadError)
2034     Завершает вызов без значения
2037   Цикл — for (int32 Idx = 0; Idx < NumTags; ++Idx)
2039     Объявляет — int32 const TagIdx = GetToken();
2040     Если (bReadError)
2042       Завершает вызов без значения
2045     Объявляет — FGameplayTag const Tag = Query.GetTagFromIndex(TagIdx);
2046     Вызывает Tags->AddTag(Tag)
```

<a id="sym-1431741"></a>

## FQueryEvaluator::ReadEditableQueryExprList

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2051 · function

```
void FQueryEvaluator::ReadEditableQueryExprList(UEditableGameplayTagQueryExpression * EditableQueryExpr)
```

AST · строки 2051–2085

```
2054 Операция — using ExpressionArrayType = decltype(UEditableGameplayTagQueryExpression_AnyExprMatch::Expressions);
2055 Объявляет — ExpressionArrayType* ExprList = nullptr;
2056 Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_AnyExprMatch::StaticClass()))
2058   Записывает в ExprList значение &((UEditableGameplayTagQueryExpression_AnyExprMatch*)EditableQueryExpr)->Expressions
2060 Иначе
2060   Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_AllExprMatch::StaticClass()))
2062     Записывает в ExprList значение &((UEditableGameplayTagQueryExpression_AllExprMatch*)EditableQueryExpr)->Expressions
2064   Иначе
2064     Если (EditableQueryExpr->IsA(UEditableGameplayTagQueryExpression_NoExprMatch::StaticClass()))
2066       Записывает в ExprList значение &((UEditableGameplayTagQueryExpression_NoExprMatch*)EditableQueryExpr)->Expressions
2068 Вызывает ensure(ExprList)
2070 Если (ExprList)
2073   Объявляет — int32 const NumExprs = GetToken();
2074   Если (bReadError)
2076     Завершает вызов без значения
2079   Цикл — for (int32 Idx = 0; Idx < NumExprs; ++Idx)
2081     Объявляет — UEditableGameplayTagQueryExpression* const NewExpr = ReadEditableQueryExpr(EditableQueryExpr);
2082     Вызывает ExprList->Add(NewExpr)
```

<a id="sym-1431742"></a>

## FGameplayTagQuery::CreateEditableQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2087 · function

```
UEditableGameplayTagQuery * FGameplayTagQuery::CreateEditableQuery() const
```

AST · строки 2087–2091

```
2089 Объявляет — FQueryEvaluator QE(*this);
2090 Возвращает QE.CreateEditableQuery()
```

<a id="sym-1431743"></a>

## FGameplayTagQuery::BuildFromEditableQuery

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2093 · function

```
void FGameplayTagQuery::BuildFromEditableQuery(UEditableGameplayTagQuery & EditableQuery)
```

AST · строки 2093–2103

```
2095 Вызывает QueryTokenStream.Reset()
2096 Вызывает TagDictionary.Reset()
2098 Записывает в UserDescription значение EditableQuery.UserDescription
2101 Вызывает QueryTokenStream.Add(EGameplayTagQueryStreamVersion::LatestVersion)
2102 Вызывает EditableQuery.EmitTokens(QueryTokenStream, TagDictionary, &AutoDescription)
```

<a id="sym-1431744"></a>

## UEditableGameplayTagQuery::GetTagQueryExportText

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2105 · function

```
FString UEditableGameplayTagQuery::GetTagQueryExportText(FGameplayTagQuery const & TagQuery)
```

AST · строки 2105–2113

```
2107 Записывает в TagQueryExportText_Helper значение TagQuery
2108 Объявляет — FProperty* const TQProperty = FindFProperty<FProperty>(GetClass(), TEXT("TagQueryExportText_Helper"));
2110 Объявляет — FString OutString;
2111 Вызывает TQProperty->ExportTextItem_Direct(OutString, (void*)&TagQueryExportText_Helper, (void*)&TagQueryExportText_Helper, this, 0)
2112 Возвращает OutString
```

<a id="sym-1431745"></a>

## UEditableGameplayTagQuery::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2115 · function

```
void UEditableGameplayTagQuery::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2115–2136

```
2117 Если (DebugString)
2120   Вызывает DebugString->Empty()
2123 Если (RootExpression)
2125   Вызывает TokenStream.Add(1)
2126   Вызывает RootExpression->EmitTokens(TokenStream, TagDictionary, DebugString)
2128 Иначе
2130   Вызывает TokenStream.Add(0)
2131   Если (DebugString)
2133     Вызывает DebugString->Append(TEXT("undefined"))
```

<a id="sym-1431746"></a>

## UEditableGameplayTagQueryExpression::EmitTagTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2138 · function

```
void UEditableGameplayTagQueryExpression::EmitTagTokens(FGameplayTagContainer const & TagsToEmit,TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2138–2164

```
2140 Объявляет — uint8 const NumTags = (uint8)TagsToEmit.Num();
2141 Вызывает TokenStream.Add(NumTags)
2143 Объявляет — bool bFirstTag = true;
2145 Перебор — for (auto T : TagsToEmit)
2147   Объявляет — int32 TagIdx = TagDictionary.AddUnique(T);
2148   Вызывает check(TagIdx <= 255)
2149   Вызывает TokenStream.Add((uint8)TagIdx)
2151   Если (DebugString)
2153     Если (bFirstTag == false)
2155       Вызывает DebugString->Append(TEXT(","))
2158     Вызывает DebugString->Append(TEXT(" "))
2159     Вызывает DebugString->Append(T.ToString())
2162   Записывает в bFirstTag значение false
```

<a id="sym-1431747"></a>

## UEditableGameplayTagQueryExpression::EmitExprListTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2166 · function

```
void UEditableGameplayTagQueryExpression::EmitExprListTokens(TArray<UEditableGameplayTagQueryExpression * > const & ExprList,TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2166–2201

```
2168 Объявляет — uint8 const NumExprs = (uint8)ExprList.Num();
2169 Вызывает TokenStream.Add(NumExprs)
2171 Объявляет — bool bFirstExpr = true;
2173 Перебор — for (auto E : ExprList)
2175   Если (DebugString)
2177     Если (bFirstExpr == false)
2179       Вызывает DebugString->Append(TEXT(","))
2182     Вызывает DebugString->Append(TEXT(" "))
2185   Если (E)
2187     Вызывает E->EmitTokens(TokenStream, TagDictionary, DebugString)
2189   Иначе
2192     Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::Undefined)
2193     Если (DebugString)
2195       Вызывает DebugString->Append(TEXT("undefined"))
2199   Записывает в bFirstExpr значение false
```

<a id="sym-1431748"></a>

## UEditableGameplayTagQueryExpression_AnyTagsMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2203 · function

```
void UEditableGameplayTagQueryExpression_AnyTagsMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2203–2218

```
2205 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::AnyTagsMatch)
2207 Если (DebugString)
2209   Вызывает DebugString->Append(TEXT(" ANY("))
2212 Вызывает EmitTagTokens(Tags, TokenStream, TagDictionary, DebugString)
2214 Если (DebugString)
2216   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431749"></a>

## UEditableGameplayTagQueryExpression_AllTagsMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2220 · function

```
void UEditableGameplayTagQueryExpression_AllTagsMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2220–2235

```
2222 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::AllTagsMatch)
2224 Если (DebugString)
2226   Вызывает DebugString->Append(TEXT(" ALL("))
2229 Вызывает EmitTagTokens(Tags, TokenStream, TagDictionary, DebugString)
2231 Если (DebugString)
2233   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431750"></a>

## UEditableGameplayTagQueryExpression_NoTagsMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2237 · function

```
void UEditableGameplayTagQueryExpression_NoTagsMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2237–2252

```
2239 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::NoTagsMatch)
2241 Если (DebugString)
2243   Вызывает DebugString->Append(TEXT(" NONE("))
2246 Вызывает EmitTagTokens(Tags, TokenStream, TagDictionary, DebugString)
2248 Если (DebugString)
2250   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431751"></a>

## UEditableGameplayTagQueryExpression_AnyTagsExactMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2254 · function

```
void UEditableGameplayTagQueryExpression_AnyTagsExactMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2254–2270

```
2257 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::AnyTagsExactMatch)
2259 Если (DebugString)
2261   Вызывает DebugString->Append(TEXT(" ANY_EXACT("))
2264 Вызывает EmitTagTokens(Tags, TokenStream, TagDictionary, DebugString)
2266 Если (DebugString)
2268   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431752"></a>

## UEditableGameplayTagQueryExpression_AllTagsExactMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2272 · function

```
void UEditableGameplayTagQueryExpression_AllTagsExactMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2272–2288

```
2275 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::AllTagsExactMatch)
2277 Если (DebugString)
2279   Вызывает DebugString->Append(TEXT(" ALL_EXACT("))
2282 Вызывает EmitTagTokens(Tags, TokenStream, TagDictionary, DebugString)
2284 Если (DebugString)
2286   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431753"></a>

## UEditableGameplayTagQueryExpression_AnyExprMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2290 · function

```
void UEditableGameplayTagQueryExpression_AnyExprMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2290–2305

```
2292 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::AnyExprMatch)
2294 Если (DebugString)
2296   Вызывает DebugString->Append(TEXT(" ANY("))
2299 Вызывает EmitExprListTokens(Expressions, TokenStream, TagDictionary, DebugString)
2301 Если (DebugString)
2303   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431754"></a>

## UEditableGameplayTagQueryExpression_AllExprMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2307 · function

```
void UEditableGameplayTagQueryExpression_AllExprMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2307–2322

```
2309 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::AllExprMatch)
2311 Если (DebugString)
2313   Вызывает DebugString->Append(TEXT(" ALL("))
2316 Вызывает EmitExprListTokens(Expressions, TokenStream, TagDictionary, DebugString)
2318 Если (DebugString)
2320   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431755"></a>

## UEditableGameplayTagQueryExpression_NoExprMatch::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2324 · function

```
void UEditableGameplayTagQueryExpression_NoExprMatch::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary,FString * DebugString) const
```

AST · строки 2324–2339

```
2326 Вызывает TokenStream.Add((uint8)EGameplayTagQueryExprType::NoExprMatch)
2328 Если (DebugString)
2330   Вызывает DebugString->Append(TEXT(" NONE("))
2333 Вызывает EmitExprListTokens(Expressions, TokenStream, TagDictionary, DebugString)
2335 Если (DebugString)
2337   Вызывает DebugString->Append(TEXT(" )"))
```

<a id="sym-1431756"></a>

## FGameplayTagQueryExpression::AddTag

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2343 · function

```
FGameplayTagQueryExpression & FGameplayTagQueryExpression::AddTag(FName TagName)
```

Границы Ctags · строки 2343–2347

```
2345 Объявляет — FGameplayTag const Tag = UGameplayTagsManager::Get().RequestGameplayTag(TagName);
2346 Возвращает AddTag(Tag)
```

<a id="sym-1431757"></a>

## FGameplayTagQueryExpression::EmitTokens

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2349 · function

```
void FGameplayTagQueryExpression::EmitTokens(TArray<uint8> & TokenStream,TArray<FGameplayTag> & TagDictionary) const
```

AST · строки 2349–2393

```
2352 Вызывает TokenStream.Add(static_cast<uint8>(ExprType))
2355 Выбор ветви — switch (ExprType)
2357   Ветка EGameplayTagQueryExprType::AnyTagsMatch
2358   Ветка EGameplayTagQueryExprType::AllTagsMatch
2359   Ветка EGameplayTagQueryExprType::NoTagsMatch
2360   Ветка EGameplayTagQueryExprType::AnyTagsExactMatch
2361   Ветка EGameplayTagQueryExprType::AllTagsExactMatch
2364     Объявляет — uint8 NumTags = (uint8)TagSet.Num();
2365     Вызывает TokenStream.Add(NumTags)
2367     Перебор — for (auto Tag : TagSet)
2369       Объявляет — int32 TagIdx = TagDictionary.AddUnique(Tag);
2370       Вызывает check(TagIdx <= 254)
2371       Вызывает TokenStream.Add((uint8)TagIdx)
2374     Выходит из ближайшего цикла или switch — break;
2376   Ветка EGameplayTagQueryExprType::AnyExprMatch
2377   Ветка EGameplayTagQueryExprType::AllExprMatch
2378   Ветка EGameplayTagQueryExprType::NoExprMatch
2381     Объявляет — uint8 NumExprs = (uint8)ExprSet.Num();
2382     Вызывает TokenStream.Add(NumExprs)
2384     Перебор — for (auto& E : ExprSet)
2386       Вызывает E.EmitTokens(TokenStream, TagDictionary)
2389     Выходит из ближайшего цикла или switch — break;
2390   Ветка default
2391     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1431758"></a>

## FGameplayTagQueryExpression::ConvertToJsonObject

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2395 · function

```
bool FGameplayTagQueryExpression::ConvertToJsonObject(TSharedRef<FJsonObject> & OutObject) const
```

AST · строки 2395–2430

```
2397 Объявляет — TArray<TSharedPtr<FJsonValue>> TagSetArray;
2398 Объявляет — TArray<TSharedPtr<FJsonValue>> ExprSetArray;
2399 Перебор — for (const FGameplayTag& GameplayTag : TagSet)
2401   Объявляет — TSharedRef<FJsonObject> TagJsonObject = MakeShared<FJsonObject>();
2402   Если (FJsonObjectConverter::UStructToJsonObject(FGameplayTag::StaticStruct(), &GameplayTag, TagJsonObject))
2404     Вызывает TagSetArray.Add(MakeShared<FJsonValueObject>(TagJsonObject).ToSharedPtr())
2406   Иначе
2408     Вызывает UE_LOGF(LogGameplayTags, Error, "Failed to convert GameplayTag (%ls) to json", *GameplayTag.ToString())
2409     Возвращает false
2412 Перебор — for (const FGameplayTagQueryExpression& TagQueryExpression : ExprSet)
2414   Объявляет — TSharedRef<FJsonObject> ExprJsonObject = MakeShared<FJsonObject>();
2415   Если (TagQueryExpression.ConvertToJsonObject(ExprJsonObject))
2417     Вызывает ExprSetArray.Add(MakeShared<FJsonValueObject>(ExprJsonObject).ToSharedPtr())
2419   Иначе
2421     Вызывает UE_LOGF(LogGameplayTags, Error, "Failed to convert tag query expression to json")
2422     Возвращает false
2426 Вызывает OutObject->SetStringField(TEXT("ExprType"), UEnum::GetValueAsString(ExprType))
2427 Вызывает OutObject->SetArrayField(TEXT("ExprSet"), ExprSetArray)
2428 Вызывает OutObject->SetArrayField(TEXT("TagSet"), TagSetArray)
2429 Возвращает true
```

<a id="sym-1431759"></a>

## FGameplayTagQueryExpression::MakeFromJsonObject

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2432 · function

```
bool FGameplayTagQueryExpression::MakeFromJsonObject(const TSharedRef<FJsonObject> & InObject,FGameplayTagQueryExpression & OutQueryExpression)
```

AST · строки 2432–2488

```
2434 Объявляет — FGameplayTagQueryExpression ReturnQueryExpression;
2436 Объявляет — FString FoundExprType;
2437 Если (InObject->TryGetStringField(TEXT("ExprType"), FoundExprType))
2439   Записывает в ReturnQueryExpression.ExprType значение (EGameplayTagQueryExprType)StaticEnum<EGameplayTagQueryExprType>()->GetValueByNameString(FoundExprType)
2441 Иначе
2443   Вызывает UE_LOGF(LogGameplayTags, Error, "Failed to get ExprType from json object. Unable to make GameplayTagQueryExpression")
2444   Возвращает false
2448 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagSetArray;
2449 Если (InObject->TryGetArrayField(TEXT("TagSet"), TagSetArray))
2451   Перебор — for (const TSharedPtr<FJsonValue>& GameplayTagObject : *TagSetArray)
2453     Объявляет — FGameplayTag GameplayTag;
2454     Если (FJsonObjectConverter::JsonObjectToUStruct(GameplayTagObject->AsObject().ToSharedRef(), FGameplayTag::StaticStruct(), &GameplayTag))
2456       Вызывает ReturnQueryExpression.TagSet.Add(GameplayTag)
2458     Иначе
2460       Вызывает UE_LOGF(LogGameplayTags, Error, "Failed to make GameplayTag from Json")
2461       Возвращает false
2467 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ExprSetArray;
2468 Если (InObject->TryGetArrayField(TEXT("ExprSet"), ExprSetArray))
2470   Перебор — for (const TSharedPtr<FJsonValue>& ExprJsonObject : *ExprSetArray)
2472     Объявляет — FGameplayTagQueryExpression TagQueryExpression;
2473     Если (MakeFromJsonObject(ExprJsonObject->AsObject().ToSharedRef(), TagQueryExpression))
2475       Вызывает ReturnQueryExpression.ExprSet.Add(TagQueryExpression)
2477     Иначе
2479       Вызывает UE_LOGF(LogGameplayTags, Error, "Failed to make GameplayTagQueryExpression from Json")
2480       Возвращает false
2486 Записывает в OutQueryExpression значение MoveTemp(ReturnQueryExpression)
2487 Возвращает true
```

<a id="sym-1431760"></a>

## GameplayTagPrintReplicationMap

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2492 · function

```
void GameplayTagPrintReplicationMap()
```

AST · строки 2492–2495

```
2494 Вызывает UGameplayTagsManager::Get().PrintReplicationFrequencyReport()
```

<a id="sym-1431761"></a>

## GameplayTagPrintReplicationIndices

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2503 · function

```
void GameplayTagPrintReplicationIndices()
```

AST · строки 2503–2506

```
2505 Вызывает UGameplayTagsManager::Get().PrintReplicationIndices()
```

<a id="sym-1431762"></a>

## TagPackingTest

Source/Runtime/GameplayTags/Private/GameplayTagContainer.cpp, строка 2514 · function

```
void TagPackingTest()
```

AST · строки 2514–2543

```
2516 Цикл — for (int32 TotalNetIndexBits=1; TotalNetIndexBits <= 16; ++TotalNetIndexBits)
2518   Цикл — for (int32 NetIndexBitsPerComponent=0; NetIndexBitsPerComponent <= TotalNetIndexBits; NetIndexBitsPerComponent++)
2520     Цикл — for (int32 NetIndex=0; NetIndex < FMath::Pow(2.f, TotalNetIndexBits); ++NetIndex)
2522       Объявляет — FGameplayTagNetIndex NI = IntCastChecked<uint16, int32>(NetIndex);
2524       Объявляет — FNetBitWriter BitWriter(nullptr, 1024 * 8);
2525       Вызывает SerializeTagNetIndexPacked(BitWriter, NI, NetIndexBitsPerComponent, TotalNetIndexBits)
2527       Объявляет — FNetBitReader Reader(nullptr, BitWriter.GetData(), BitWriter.GetNumBits());
2529       Объявляет — FGameplayTagNetIndex NewIndex;
2530       Вызывает SerializeTagNetIndexPacked(Reader, NewIndex, NetIndexBitsPerComponent, TotalNetIndexBits)
2532       Если (ensureAlways((NewIndex == NI)) == false)
2534         Операция — NetIndex--
2535         Переходит к следующей итерации — continue;
2541 Вызывает UE_LOGF(LogGameplayTags, Warning, "TagPackingTest completed!")
```

<a id="sym-1431763"></a>

## UE::Net::FGameplayTagContainerAccessorForNetSerializer::GetGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 22 · function

```
const TArray<FGameplayTag> & UE::Net::FGameplayTagContainerAccessorForNetSerializer::GetGameplayTags() const
```

Границы Ctags · строки 22–22

```
22 Возвращает GameplayTags
```

<a id="sym-1431764"></a>

## UE::Net::FGameplayTagContainerAccessorForNetSerializer::GetGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 23 · function

```
TArray<FGameplayTag> & UE::Net::FGameplayTagContainerAccessorForNetSerializer::GetGameplayTags()
```

Границы Ctags · строки 23–23

```
23 Возвращает GameplayTags
```

<a id="sym-1431765"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Serialize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 48 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431781)

<a id="sym-1431766"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Deserialize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 49 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431782)

<a id="sym-1431767"></a>

## UE::Net::FGameplayTagContainerNetSerializer::SerializeDelta

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 51 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::SerializeDelta(FNetSerializationContext &,const FNetSerializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431783)

<a id="sym-1431768"></a>

## UE::Net::FGameplayTagContainerNetSerializer::DeserializeDelta

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 52 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::DeserializeDelta(FNetSerializationContext &,const FNetDeserializeDeltaArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431784)

<a id="sym-1431769"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Quantize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 54 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431785)

<a id="sym-1431770"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Dequantize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 55 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431786)

<a id="sym-1431771"></a>

## UE::Net::FGameplayTagContainerNetSerializer::IsEqual

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 57 · prototype

```
bool UE::Net::FGameplayTagContainerNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431787)

<a id="sym-1431772"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Validate

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 58 · prototype

```
bool UE::Net::FGameplayTagContainerNetSerializer::Validate(FNetSerializationContext &,const FNetValidateArgs & Args)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431788)

<a id="sym-1431773"></a>

## UE::Net::FGameplayTagContainerNetSerializer::CloneDynamicState

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 60 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::CloneDynamicState(FNetSerializationContext &,const FNetCloneDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431790)

<a id="sym-1431774"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FreeDynamicState

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 61 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::FreeDynamicState(FNetSerializationContext &,const FNetFreeDynamicStateArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431791)

<a id="sym-1431775"></a>

## UE::Net::FGameplayTagContainerNetSerializer::CollectNetReferences

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 63 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::CollectNetReferences(FNetSerializationContext &,const FNetCollectReferencesArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431789)

<a id="sym-1431776"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 69 · prototype

```
UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431795)

<a id="sym-1431777"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 72 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431796)

<a id="sym-1431778"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431797)

<a id="sym-1431779"></a>

## UE::Net::FGameplayTagContainerNetSerializer::GameplayTagContainerToSerializationHelper

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 76 · prototype

```
void UE::Net::FGameplayTagContainerNetSerializer::GameplayTagContainerToSerializationHelper(const SourceType & TagContainer,FGameplayTagContainerNetSerializerSerializationHelper & Out)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431792)

<a id="sym-1431780"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 82 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayTagContainerNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1431781"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Serialize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 90 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 90–95

```
92 Объявляет — FNetSerializeArgs InternalArgs = Args;
93 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
94 Возвращает StructNetSerializer->Serialize(Context, InternalArgs)
```

<a id="sym-1431782"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Deserialize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 97 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 97–102

```
99 Объявляет — FNetDeserializeArgs InternalArgs = Args;
100 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
101 Возвращает StructNetSerializer->Deserialize(Context, InternalArgs)
```

<a id="sym-1431783"></a>

## UE::Net::FGameplayTagContainerNetSerializer::SerializeDelta

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 104 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::SerializeDelta(FNetSerializationContext & Context,const FNetSerializeDeltaArgs & Args)
```

AST · строки 104–109

```
106 Объявляет — FNetSerializeDeltaArgs InternalArgs = Args;
107 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
108 Возвращает StructNetSerializer->SerializeDelta(Context, InternalArgs)
```

<a id="sym-1431784"></a>

## UE::Net::FGameplayTagContainerNetSerializer::DeserializeDelta

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 111 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::DeserializeDelta(FNetSerializationContext & Context,const FNetDeserializeDeltaArgs & Args)
```

AST · строки 111–116

```
113 Объявляет — FNetDeserializeDeltaArgs InternalArgs = Args;
114 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
115 Возвращает StructNetSerializer->DeserializeDelta(Context, InternalArgs)
```

<a id="sym-1431785"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Quantize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 118 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 118–145

```
120 Объявляет — const UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
121 Если (const bool bUseFastReplication = TagManager.ShouldUseFastReplication())
123   Объявляет — FGameplayTagContainerNetSerializerSerializationHelper IntermediateValue;
126   Если (!Context.IsInitializingDefaultState())
128     Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
129     Вызывает GameplayTagContainerToSerializationHelper(SourceValue, IntermediateValue)
132   Объявляет — FNetQuantizeArgs InternalArgs = Args;
133   Записывает в InternalArgs.Source значение NetSerializerValuePointer(&IntermediateValue)
134   Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
135   Возвращает StructNetSerializer->Quantize(Context, InternalArgs)
137 Иначе
140   Объявляет — FNetQuantizeArgs InternalArgs = Args;
141   Записывает в InternalArgs.Source значение Args.Source
142   Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
143   Возвращает StructNetSerializer->Quantize(Context, InternalArgs)
```

<a id="sym-1431786"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Dequantize

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 147 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 147–159

```
149 Объявляет — FGameplayTagContainerNetSerializerSerializationHelper IntermediateValue;
151 Объявляет — FNetDequantizeArgs InternalArgs = Args;
152 Записывает в InternalArgs.Target значение NetSerializerValuePointer(&IntermediateValue)
153 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
155 Вызывает StructNetSerializer->Dequantize(Context, InternalArgs)
157 Объявляет — FGameplayTagContainer& TargetValue = *reinterpret_cast<FGameplayTagContainer*>(Args.Target);
158 Записывает в TargetValue значение FGameplayTagContainer::CreateFromArray(IntermediateValue.GameplayTags)
```

<a id="sym-1431787"></a>

## UE::Net::FGameplayTagContainerNetSerializer::IsEqual

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 161 · function

```
bool UE::Net::FGameplayTagContainerNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 161–232

```
163 Если (Args.bStateIsQuantized)
165   Объявляет — const UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
166   Если (const bool bUseFastReplication = TagManager.ShouldUseFastReplication())
168     Объявляет — FNetIsEqualArgs InternalArgs = Args;
169     Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
170     Возвращает StructNetSerializer->IsEqual(Context, InternalArgs)
172   Иначе
176     Объявляет — SourceType SourceValue0;
177     Объявляет — SourceType SourceValue1;
179     Объявляет — FNetDequantizeArgs DequantizeArgs = {};
180     Записывает в DequantizeArgs.NetSerializerConfig значение Args.NetSerializerConfig
182     Записывает в DequantizeArgs.Source значение Args.Source0
183     Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&SourceValue0)
184     Вызывает Dequantize(Context, DequantizeArgs)
186     Записывает в DequantizeArgs.Source значение Args.Source1
187     Записывает в DequantizeArgs.Target значение NetSerializerValuePointer(&SourceValue1)
188     Вызывает Dequantize(Context, DequantizeArgs)
190     Если (SourceValue0.GetGameplayTags().Num() != SourceValue1.GetGameplayTags().Num())
192       Возвращает false
195     Если (!SourceValue0.HasAllExact(SourceValue1))
197       Возвращает false
201     Если (!SourceValue1.HasAllExact(SourceValue0))
203       Возвращает false
206     Возвращает true
209 Иначе
211   Объявляет — const SourceType& SourceValue0 = *reinterpret_cast<const SourceType*>(Args.Source0);
212   Объявляет — const SourceType& SourceValue1 = *reinterpret_cast<const SourceType*>(Args.Source1);
214   Если (SourceValue0.GetGameplayTags().Num() != SourceValue1.GetGameplayTags().Num())
216     Возвращает false
219   Если (!SourceValue0.HasAllExact(SourceValue1))
221     Возвращает false
225   Если (!SourceValue1.HasAllExact(SourceValue0))
227     Возвращает false
230   Возвращает true
```

<a id="sym-1431788"></a>

## UE::Net::FGameplayTagContainerNetSerializer::Validate

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 234 · function

```
bool UE::Net::FGameplayTagContainerNetSerializer::Validate(FNetSerializationContext & Context,const FNetValidateArgs & Args)
```

AST · строки 234–262

```
236 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
238 Объявляет — const int32 NumBitsForContainerSize = UGameplayTagsManager::Get().NumBitsForContainerSize;
240 Если (NumBitsForContainerSize <= 0 || NumBitsForContainerSize > 31)
243   Вызывает checkf(NumBitsForContainerSize > 0, TEXT("Incorrectly configured GameplayTagsManager with %d bits for container size."), NumBitsForContainerSize)
244   Возвращает false
247 Объявляет — const uint32 NumTags = static_cast<uint32>(SourceValue.GetGameplayTags().Num());
248 Объявляет — const uint32 MaxSize = (1U << static_cast<uint32>(NumBitsForContainerSize)) - 1U;
249 Если (NumTags > MaxSize)
251   Возвращает false
254 Объявляет — FGameplayTagContainerNetSerializerSerializationHelper IntermediateValue;
255 Вызывает GameplayTagContainerToSerializationHelper(SourceValue, IntermediateValue)
257 Объявляет — FNetValidateArgs InternalArgs = Args;
258 Записывает в InternalArgs.Source значение NetSerializerValuePointer(&SourceValue.GetGameplayTags())
259 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
261 Возвращает StructNetSerializer->Validate(Context, InternalArgs)
```

<a id="sym-1431789"></a>

## UE::Net::FGameplayTagContainerNetSerializer::CollectNetReferences

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 264 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::CollectNetReferences(FNetSerializationContext & Context,const FNetCollectReferencesArgs & Args)
```

AST · строки 264–267

```
265 Пустое тело функции.
```

<a id="sym-1431790"></a>

## UE::Net::FGameplayTagContainerNetSerializer::CloneDynamicState

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 269 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::CloneDynamicState(FNetSerializationContext & Context,const FNetCloneDynamicStateArgs & Args)
```

AST · строки 269–274

```
271 Объявляет — FNetCloneDynamicStateArgs InternalArgs = Args;
272 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
273 Возвращает StructNetSerializer->CloneDynamicState(Context, InternalArgs)
```

<a id="sym-1431791"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FreeDynamicState

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 276 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::FreeDynamicState(FNetSerializationContext & Context,const FNetFreeDynamicStateArgs & Args)
```

AST · строки 276–281

```
278 Объявляет — FNetFreeDynamicStateArgs InternalArgs = Args;
279 Записывает в InternalArgs.NetSerializerConfig значение &StructNetSerializerConfig
280 Возвращает StructNetSerializer->FreeDynamicState(Context, InternalArgs)
```

<a id="sym-1431792"></a>

## UE::Net::FGameplayTagContainerNetSerializer::GameplayTagContainerToSerializationHelper

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 283 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::GameplayTagContainerToSerializationHelper(const SourceType & TagContainer,FGameplayTagContainerNetSerializerSerializationHelper & Out)
```

AST · строки 283–337

```
285 Объявляет — const UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
286 Объявляет — const int32 TagCount = TagContainer.GetGameplayTags().Num();
287 Если (TagCount <= 0)
289   Завершает вызов без значения
292 Операция — struct FPair { SIZE_T ArrayIndex; FGameplayTagNetIndex TagIndex; }
299 Объявляет — TArray<FPair> SortedArray;
300 Вызывает SortedArray.AddZeroed(TagCount)
302 Объявляет — FPair* IndexPairs = SortedArray.GetData();
303 Объявляет — SIZE_T IndexPairCount = 0;
304 Перебор — for (const FGameplayTag& Tag : TagContainer)
306   Записывает в IndexPairs[IndexPairCount].ArrayIndex значение IndexPairCount
307   Записывает в IndexPairs[IndexPairCount].TagIndex значение TagManager.GetNetIndexFromTag(Tag)
308   Операция — ++IndexPairCount
311 Объявляет — auto&& SortByTagIndex = [](const FPair& Value0, const FPair& Value1)->bool { if (Value0.TagIndex != Value1.TagIndex) { return Value0.TagIndex < Value1.TagIndex; } else { return Value0.ArrayIndex < Value1.ArrayIndex; } };
322 Вызывает Algo::Sort(SortedArray, SortByTagIndex)
327 Вызывает Out.GameplayTags.SetNum(TagCount)
328 Объявляет — FGameplayTag* TargetTags = Out.GameplayTags.GetData();
329 Объявляет — const FGameplayTag* SourceTags = TagContainer.GetGameplayTags().GetData();
330 Объявляет — SIZE_T TargetIndex = 0;
331 Перебор — for (const FPair& Pair : SortedArray)
333   Записывает в TargetTags[TargetIndex] значение SourceTags[Pair.ArrayIndex]
334   Операция — ++TargetIndex
```

<a id="sym-1431793"></a>

## UE::Net::FGameplayTagContainerNetSerializer::GameplayTagContainerToSerializationHelper::__anon312044510102

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 312 · function

```
bool UE::Net::FGameplayTagContainerNetSerializer::GameplayTagContainerToSerializationHelper::__anon312044510102(const FPair& Value0, const FPair& Value1)
```

Лямбда AST · строки 312–321

```
311 Захват лямбды — []
313 Если (Value0.TagIndex != Value1.TagIndex)
315   Возвращает Value0.TagIndex < Value1.TagIndex
317 Иначе
319   Возвращает Value0.ArrayIndex < Value1.ArrayIndex
```

<a id="sym-1431794"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 340 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTagContainer,FGameplayTagContainerNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1431795"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 342 · function

```
UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayTagContainer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 342–345

```
344 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTagContainer)
```

<a id="sym-1431796"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 347 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayTagContainer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 347–350

```
349 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTagContainer)
```

<a id="sym-1431797"></a>

## UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry

Source/Runtime/GameplayTags/Private/GameplayTagContainerNetSerializer.cpp, строка 352 · function

```
void UE::Net::FGameplayTagContainerNetSerializer::FNetSerializerRegistryDelegates::OnPostFreezeNetSerializerRegistry()
```

Границы Ctags · строки 352–368

```
354 Объявляет — UStruct* Struct = FGameplayTagContainerNetSerializerSerializationHelper::StaticStruct();
355 Записывает в StructNetSerializerConfig.StateDescriptor значение FReplicationStateDescriptorBuilder::CreateDescriptorForStruct(Struct)
356 Объявляет — const FReplicationStateDescriptor* Descriptor = StructNetSerializerConfig.StateDescriptor.GetReference();
358 Вызывает check(Descriptor != nullptr)
360 Вызывает check(!EnumHasAnyFlags(Descriptor->Traits, EReplicationStateTraits::HasObjectReference))
363 Операция — static_assert(offsetof(FQuantizedType, QuantizedStruct) == 0U, "Expected buffer for struct to be first member of FQuantizedType.");
364 Если (sizeof(FQuantizedType::QuantizedStruct) < Descriptor->InternalSize || alignof(FQuantizedType) < Descriptor->InternalAlignment)
366   Вызывает LowLevelFatalError(TEXT("FQuantizedType::QuantizedStruct has size %u and alignment %u but requires size %u and alignment %u."), uint32(sizeof(FQuantizedType::QuantizedStruct)), uint32(alignof(FQuantizedType)), uint32(Descriptor->InternalSize), uint32(Descriptor->InternalAlignment))
```

<a id="sym-1431798"></a>

## UE::Net::FGameplayTagAccessorForNetSerializer::SetTagName

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 23 · function

```
void UE::Net::FGameplayTagAccessorForNetSerializer::SetTagName(const FName InTagName)
```

Выполняет присваивание TagName из InTagName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 23–23

```
23 Записывает в TagName значение InTagName
```

<a id="sym-1431799"></a>

## UE::Net::FGameplayTagNetSerializer::Serialize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 56 · prototype

```
void UE::Net::FGameplayTagNetSerializer::Serialize(FNetSerializationContext &,const FNetSerializeArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431807)

<a id="sym-1431800"></a>

## UE::Net::FGameplayTagNetSerializer::Deserialize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 57 · prototype

```
void UE::Net::FGameplayTagNetSerializer::Deserialize(FNetSerializationContext &,const FNetDeserializeArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431808)

<a id="sym-1431801"></a>

## UE::Net::FGameplayTagNetSerializer::Quantize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 59 · prototype

```
void UE::Net::FGameplayTagNetSerializer::Quantize(FNetSerializationContext &,const FNetQuantizeArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431809)

<a id="sym-1431802"></a>

## UE::Net::FGameplayTagNetSerializer::Dequantize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 60 · prototype

```
void UE::Net::FGameplayTagNetSerializer::Dequantize(FNetSerializationContext &,const FNetDequantizeArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431810)

<a id="sym-1431803"></a>

## UE::Net::FGameplayTagNetSerializer::IsEqual

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 62 · prototype

```
bool UE::Net::FGameplayTagNetSerializer::IsEqual(FNetSerializationContext &,const FNetIsEqualArgs &)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431811)

<a id="sym-1431804"></a>

## UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 70 · prototype

```
UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431813)

<a id="sym-1431805"></a>

## UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 73 · prototype

```
void UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431814)

<a id="sym-1431806"></a>

## UE::Net::UE_NET_IMPLEMENT_SERIALIZER

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 78 · prototype

```
UE::Net::UE_NET_IMPLEMENT_SERIALIZER(FGameplayTagNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1964)

<a id="sym-1431807"></a>

## UE::Net::FGameplayTagNetSerializer::Serialize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 83 · function

```
void UE::Net::FGameplayTagNetSerializer::Serialize(FNetSerializationContext & Context,const FNetSerializeArgs & Args)
```

AST · строки 83–107

```
85 Объявляет — const QuantizedType& Value = *reinterpret_cast<QuantizedType*>(Args.Source);
87 Объявляет — FNetBitStreamWriter* Writer = Context.GetBitStreamWriter();
89 Если (Writer->WriteBool(Value.bUseFastReplication))
91   Вызывает WritePackedUint16(Writer, Value.TagIndex)
93 Иначе
96   Если (Context.IsInitializingDefaultState())
98     Завершает вызов без значения
102   Вызывает Context.GetNetTokenStore()->WriteNetTokenWithKnownType<FGameplayTagTokenStore>(Context, Value.TagNetToken)
105   Вызывает FNetTokenStore::AppendExport(Context, Value.TagNetToken)
```

<a id="sym-1431808"></a>

## UE::Net::FGameplayTagNetSerializer::Deserialize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 109 · function

```
void UE::Net::FGameplayTagNetSerializer::Deserialize(FNetSerializationContext & Context,const FNetDeserializeArgs & Args)
```

AST · строки 109–138

```
111 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
113 Объявляет — FNetBitStreamReader* Reader = Context.GetBitStreamReader();
115 Записывает в TargetValue значение {}
117 Если (const bool bUseFastReplication = Reader->ReadBool())
119   Записывает в TargetValue.TagIndex значение ReadPackedUint16(Reader)
120   Записывает в TargetValue.bUseFastReplication значение true
122 Иначе
124   Объявляет — FNetToken NetToken = Context.GetNetTokenStore()->ReadNetTokenWithKnownType<FGameplayTagTokenStore>(Context);
125   Если (Reader->IsOverflown())
127     Завершает вызов без значения
130   Если (Reader->IsOverflown())
132     Завершает вызов без значения
136   Записывает в TargetValue.TagNetToken значение NetToken
```

<a id="sym-1431809"></a>

## UE::Net::FGameplayTagNetSerializer::Quantize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 140 · function

```
void UE::Net::FGameplayTagNetSerializer::Quantize(FNetSerializationContext & Context,const FNetQuantizeArgs & Args)
```

AST · строки 140–178

```
142 Объявляет — const SourceType& SourceValue = *reinterpret_cast<const SourceType*>(Args.Source);
143 Объявляет — QuantizedType& TargetValue = *reinterpret_cast<QuantizedType*>(Args.Target);
145 Записывает в TargetValue значение {}
147 Объявляет — const UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
149 Объявляет — const bool bUseFastReplication = TagManager.ShouldUseFastReplication();
151 Если (bUseFastReplication)
153   Записывает в TargetValue.bUseFastReplication значение true
156   Объявляет — FGameplayTagNetIndex TagIndex = TagManager.GetNetIndexFromTag(SourceValue);
157   Если (TagIndex == TagManager.GetInvalidTagNetIndex())
159     Записывает в TargetValue.TagIndex значение InvalidTagIndex
161   Иначе
163     Записывает в TargetValue.TagIndex значение TagIndex
166 Иначе
168   Если (FGameplayTagTokenStore* TagTokenStore = Context.GetNetTokenStore()->GetDataStore<FGameplayTagTokenStore>())
170     Записывает в TargetValue.TagNetToken значение TagTokenStore->GetOrCreateToken(SourceValue)
172   Иначе
174     Вызывает UE_LOGF(LogGameplayTags, Error, "FGameplayTagNetSerializer::Quantize Could not find required FGameplayTagTokenStore")
175     Вызывает ensure(false)
```

<a id="sym-1431810"></a>

## UE::Net::FGameplayTagNetSerializer::Dequantize

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 180 · function

```
void UE::Net::FGameplayTagNetSerializer::Dequantize(FNetSerializationContext & Context,const FNetDequantizeArgs & Args)
```

AST · строки 180–216

```
182 Объявляет — const QuantizedType& Source = *reinterpret_cast<const QuantizedType*>(Args.Source);
183 Объявляет — SourceType& Target = *reinterpret_cast<SourceType*>(Args.Target);
185 Если (Source.bUseFastReplication)
187   Если (Source.TagIndex != InvalidTagIndex)
189     Объявляет — FGameplayTagAccessorForNetSerializer& TargetAccessor = *reinterpret_cast<FGameplayTagAccessorForNetSerializer*>(Args.Target);
190     Объявляет — const UGameplayTagsManager& TagManager = UGameplayTagsManager::Get();
191     Вызывает TargetAccessor.SetTagName(TagManager.GetTagNameFromNetIndex(Source.TagIndex))
193   Иначе
196     Записывает в Target значение FGameplayTag()
199 Иначе
201   Если (FGameplayTagTokenStore* TagTokenStore = Context.GetNetTokenStore()->GetDataStore<FGameplayTagTokenStore>())
203     Записывает в Target значение TagTokenStore->ResolveToken(Source.TagNetToken, Context.GetRemoteNetTokenStoreState())
205   Иначе
207     Вызывает UE_LOGF(LogGameplayTags, Error, "FGameplayTagNetSerializer::Dequantize Could not find required FGameplayTagTokenStore")
208     Вызывает ensure(false)
211     Записывает в Target значение FGameplayTag()
213     Завершает вызов без значения
```

<a id="sym-1431811"></a>

## UE::Net::FGameplayTagNetSerializer::IsEqual

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 218 · function

```
bool UE::Net::FGameplayTagNetSerializer::IsEqual(FNetSerializationContext & Context,const FNetIsEqualArgs & Args)
```

AST · строки 218–264

```
220 Если (Args.bStateIsQuantized)
222   Объявляет — const QuantizedType& Value0 = *reinterpret_cast<const QuantizedType*>(Args.Source0);
223   Объявляет — const QuantizedType& Value1 = *reinterpret_cast<const QuantizedType*>(Args.Source1);
225   Если (Value0.bUseFastReplication != Value1.bUseFastReplication)
227     Возвращает false
230   Если (Value0.bUseFastReplication)
232     Возвращает Value0.TagIndex == Value1.TagIndex
234   Иначе
237     Если (Value0.TagNetToken.IsAssignedByAuthority() != Value1.TagNetToken.IsAssignedByAuthority())
239       Объявляет — FGameplayTagTokenStore* TagTokenStore = Context.GetNetTokenStore()->GetDataStore<FGameplayTagTokenStore>();
240       Объявляет — const UE::Net::FNetTokenStoreState* RemoteNetTokenStoreState = Context.GetRemoteNetTokenStoreState();
242       Объявляет — const FGameplayTag Tag0 = TagTokenStore->ResolveToken(Value0.TagNetToken, RemoteNetTokenStoreState);
243       Объявляет — const FGameplayTag Tag1 = TagTokenStore->ResolveToken(Value1.TagNetToken, RemoteNetTokenStoreState);
245       Если (Tag0 != Tag1)
247         Возвращает false
250     Иначе
250       Если (Value0.TagNetToken != Value1.TagNetToken)
252         Возвращает false
254     Возвращает true
257 Иначе
259   Объявляет — const SourceType& Value0 = *reinterpret_cast<SourceType*>(Args.Source0);
260   Объявляет — const SourceType& Value1 = *reinterpret_cast<SourceType*>(Args.Source1);
262   Возвращает Value0.GetTagName() == Value1.GetTagName()
```

<a id="sym-1431812"></a>

## UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 267 · prototype

```
UE::Net::UE_NET_IMPLEMENT_NAMED_STRUCT_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTag,FGameplayTagNetSerializer)
```

[Одноимённые определения макроса](macros.md#macro-1959)

<a id="sym-1431813"></a>

## UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 269 · function

```
UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::~FNetSerializerRegistryDelegates()
```

Передаёт управление UE_NET_UNREGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayTag. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 269–272

```
271 Вызывает UE_NET_UNREGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTag)
```

<a id="sym-1431814"></a>

## UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry

Source/Runtime/GameplayTags/Private/GameplayTagNetSerializer.cpp, строка 274 · function

```
void UE::Net::FGameplayTagNetSerializer::FNetSerializerRegistryDelegates::OnPreFreezeNetSerializerRegistry()
```

Передаёт управление UE_NET_REGISTER_NETSERIALIZER_INFO с аргументами PropertyNetSerializerRegistry_NAME_GameplayTag. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 274–277

```
276 Вызывает UE_NET_REGISTER_NETSERIALIZER_INFO(PropertyNetSerializerRegistry_NAME_GameplayTag)
```

<a id="sym-1431815"></a>

## FGameplayTagRedirectors::Get

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 14 · function

```
FGameplayTagRedirectors & FGameplayTagRedirectors::Get()
```

Границы Ctags · строки 14–18

```
16 Объявляет — static FGameplayTagRedirectors Singleton;
17 Возвращает Singleton
```

<a id="sym-1431816"></a>

## FGameplayTagRedirectors::FGameplayTagRedirectors

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 20 · function

```
FGameplayTagRedirectors::FGameplayTagRedirectors()
```

AST · строки 20–66

```
22 Объявляет — UGameplayTagsSettings* MutableDefault = GetMutableDefault<UGameplayTagsSettings>();
25 Объявляет — bool bFoundDeprecated = false;
26 Объявляет — const FConfigSection* PackageRedirects = GConfig->GetSection(TEXT("/Script/Engine.Engine"), false, GEngineIni);
28 Если (PackageRedirects)
30   Цикл — for (FConfigSection::TConstIterator It(*PackageRedirects); It; ++It)
32     Если (It.Key() == TEXT("+GameplayTagRedirects"))
34       Объявляет — FName OldTagName = NAME_None;
35       Объявляет — FName NewTagName;
37       Если (FParse::Value(*It.Value().GetValue(), TEXT("OldTagName="), OldTagName))
39         Если (FParse::Value(*It.Value().GetValue(), TEXT("NewTagName="), NewTagName))
41           Объявляет — FGameplayTagRedirect Redirect;
42           Записывает в Redirect.OldTagName значение OldTagName
43           Записывает в Redirect.NewTagName значение NewTagName
45           Вызывает MutableDefault->GameplayTagRedirects.AddUnique(Redirect)
47           Записывает в bFoundDeprecated значение true
54 Если (bFoundDeprecated)
56   Вызывает UE_LOGF(LogGameplayTags, Error, "GameplayTagRedirects is in a deprecated location, after editing GameplayTags developer settings you must remove these manually")
59 Ветка препроцессора — #if WITH_EDITOR
62   Вызывает UGameplayTagsManager::OnEditorRefreshGameplayTagTree.AddRaw(this, &FGameplayTagRedirectors::RefreshTagRedirects)
65 Вызывает RefreshTagRedirects()
```

<a id="sym-1431817"></a>

## FGameplayTagRedirectors::AddRedirectsFromSource

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 68 · function

```
void FGameplayTagRedirectors::AddRedirectsFromSource(const FGameplayTagSource * Source)
```

AST · строки 68–74

```
70 Если (Source && Source->SourceTagList)
72   Вызывает AddRedirects(Source->SourceTagList->GameplayTagRedirects)
```

<a id="sym-1431818"></a>

## FGameplayTagRedirectors::RefreshTagRedirects

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 76 · function

```
void FGameplayTagRedirectors::RefreshTagRedirects()
```

AST · строки 76–94

```
78 Вызывает TagRedirects.Empty()
81 Объявляет — const UGameplayTagsSettings* Default = GetDefault<UGameplayTagsSettings>();
82 Вызывает AddRedirects(Default->GameplayTagRedirects)
85 Объявляет — UGameplayTagsManager& GameplayTagsManager = UGameplayTagsManager::Get();
86 Объявляет — TArray<FGameplayTagRedirect> RedirectsFromTagSources;
87 Объявляет — TArray<const FGameplayTagSource*> TagListSources;
88 Вызывает GameplayTagsManager.FindTagSourcesWithType(EGameplayTagSourceType::TagList, TagListSources)
89 Перебор — for (const FGameplayTagSource* Source : TagListSources)
91   Вызывает AddRedirectsFromSource(Source)
```

<a id="sym-1431819"></a>

## FGameplayTagRedirectors::RedirectTag

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 96 · function

```
bool FGameplayTagRedirectors::RedirectTag(const FName & InTagName,FGameplayTag & OutTag) const
```

AST · строки 96–105

```
98 Если (const FGameplayTag* NewTag = TagRedirects.Find(InTagName))
100   Записывает в OutTag значение *NewTag
101   Возвращает true
104 Возвращает false
```

<a id="sym-1431820"></a>

## FGameplayTagRedirectors::AddRedirects

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 107 · function

```
void FGameplayTagRedirectors::AddRedirects(const TArray<FGameplayTagRedirect> & Redirects)
```

AST · строки 107–156

```
109 Перебор — for (const FGameplayTagRedirect& Redirect : Redirects)
111   Объявляет — FName OldTagName = Redirect.OldTagName;
112   Объявляет — FName NewTagName = Redirect.NewTagName;
114   Объявляет — const FGameplayTag* ExistingRedirect = TagRedirects.Find(OldTagName);
115   Если (!ExistingRedirect)
119     Объявляет — int32 IterationsLeft = 10;
120     Цикл с условием — while (NewTagName != NAME_None)
122       Объявляет — bool bFoundRedirect = false;
125       Перебор — for (const FGameplayTagRedirect& SecondRedirect : Redirects)
127         Если (SecondRedirect.OldTagName == NewTagName)
129           Записывает в NewTagName значение SecondRedirect.NewTagName
130           Записывает в bFoundRedirect значение true
131           Выходит из ближайшего цикла или switch — break;
134       Операция — IterationsLeft--
136       Если (!bFoundRedirect)
138         Выходит из ближайшего цикла или switch — break;
141       Если (IterationsLeft <= 0)
143         Вызывает UE_LOGF(LogGameplayTags, Warning, "Invalid new tag %ls!  Cannot replace old tag %ls.", *Redirect.NewTagName.ToString(), *Redirect.OldTagName.ToString())
144         Выходит из ближайшего цикла или switch — break;
149     Вызывает TagRedirects.Add(OldTagName, FGameplayTag(NewTagName))
151   Иначе
153     Вызывает ensureMsgf(ExistingRedirect->GetTagName() == NewTagName, TEXT("Old tag %s is being redirected to more than one tag. Please remove all the redirections except for one. NewTagName:%s ExistingRedirect:%s"), *OldTagName.ToString(), *NewTagName.ToString(), *ExistingRedirect->GetTagName().ToString())
```

<a id="sym-1431821"></a>

## FGameplayTagRedirectors::Hash

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 159 · function

```
void FGameplayTagRedirectors::Hash(FBlake3 & Hasher)
```

AST · строки 159–185

```
161 Объявляет — TArray<FName> SortedKeys;
162 Вызывает TagRedirects.GenerateKeyArray(SortedKeys)
163 Вызывает Algo::Sort(SortedKeys, FNameLexicalLess())
165 Объявляет — FNameBuilder Builder;
166 Перебор — for (FName Key : SortedKeys)
168   Объявляет — FGameplayTag* Value = TagRedirects.Find(Key);
169   Вызывает check(Value)
170   Вызывает Builder.Reset()
171   Операция — Builder << Key
172   Перебор — for (TCHAR& C : Builder)
174     Записывает в C значение FChar::ToLower(C)
176   Вызывает Hasher.Update(*Builder, Builder.Len() * sizeof(**Builder))
177   Вызывает Builder.Reset()
178   Операция — Builder << Value->GetTagName()
179   Перебор — for (TCHAR& C : Builder)
181     Записывает в C значение FChar::ToLower(C)
183   Вызывает Hasher.Update(*Builder, Builder.Len() * sizeof(**Builder))
```

<a id="sym-1431822"></a>

## FGameplayTagRedirectors::FindRedirectorsFromTargetTagName

Source/Runtime/GameplayTags/Private/GameplayTagRedirectors.cpp, строка 187 · function

```
bool FGameplayTagRedirectors::FindRedirectorsFromTargetTagName(const FName & TargetTagName,TArray<FName> & SourceTagNames) const
```

AST · строки 187–198

```
189 Перебор — for (const TPair<FName, FGameplayTag>& It : TagRedirects) // we should have a reverse map instead of looping
191   Если (It.Value.GetTagName() == TargetTagName)
193     Вызывает SourceTagNames.Add(It.Key)
197 Возвращает !SourceTagNames.IsEmpty()
```

<a id="sym-1431823"></a>

## UE::Net::FGameplayTagTokenStore::FGameplayTagTokenStore

Source/Runtime/GameplayTags/Private/GameplayTagTokenStore.cpp, строка 10 · function

```
UE::Net::FGameplayTagTokenStore::FGameplayTagTokenStore(FNetTokenStore & TokenStore)
```

AST · строки 10–12

```
10 Инициализирует — : FNameTokenStore(TokenStore)
11 Пустое тело функции.
```

<a id="sym-1431824"></a>

## UE::Net::FGameplayTagTokenStore::GetOrCreateToken

Source/Runtime/GameplayTags/Private/GameplayTagTokenStore.cpp, строка 14 · function

```
FNetToken UE::Net::FGameplayTagTokenStore::GetOrCreateToken(FGameplayTag Tag)
```

AST · строки 14–17

```
16 Возвращает FNameTokenStore::GetOrCreateToken(Tag.GetTagName())
```

<a id="sym-1431825"></a>

## UE::Net::FGameplayTagTokenStore::ResolveToken

Source/Runtime/GameplayTags/Private/GameplayTagTokenStore.cpp, строка 19 · function

```
FGameplayTag UE::Net::FGameplayTagTokenStore::ResolveToken(FNetToken Token,const FNetTokenStoreState * RemoteTokenStoreState) const
```

AST · строки 19–23

```
21 Объявляет — const FName TagName = FNameTokenStore::ResolveToken(Token, RemoteTokenStoreState);
22 Возвращает TagName.IsNone() ? FGameplayTag() : UGameplayTagsManager::Get().RequestGameplayTag(TagName)
```

<a id="sym-1431826"></a>

## __anonc8e52c7b0102

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 75 · function

```
__anonc8e52c7b0102()
```

Лямбда AST · строки 75–77

```
74 Захват лямбды — []
76 Вызывает UGameplayTagsManager::Get().PrintReplicationIndices()
```

<a id="sym-1431827"></a>

## __anonc8e52c7b0202

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 88 · function

```
__anonc8e52c7b0202()
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — []
89 Вызывает UGameplayTagsManager::Get().PrintReplicationFrequencyReport()
```

<a id="sym-1431828"></a>

## __anonc8e52c7b0302

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 99 · function

```
__anonc8e52c7b0302(FOutputDevice& Out)
```

Лямбда AST · строки 99–101

```
99 Захват лямбды — []
100 Вызывает UGameplayTagsManager::Get().DumpSources(Out)
```

<a id="sym-1431829"></a>

## FCompareFGameplayTagNodeByTag::operator ()

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 113 · function

```
bool FCompareFGameplayTagNodeByTag::operator ()(const TSharedPtr<FGameplayTagNode> & A,const TSharedPtr<FGameplayTagNode> & B) const
```

AST · строки 113–119

```
118 Возвращает (A->GetCompleteTagName().Compare(B->GetCompleteTagName())) < 0
```

<a id="sym-1431830"></a>

## GameplayTagUtil::GetRestrictedConfigsFromIni

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 124 · function

```
void GameplayTagUtil::GetRestrictedConfigsFromIni(const FString & IniFilePath,TArray<FRestrictedConfigInfo> & OutRestrictedConfigs)
```

AST · строки 124–141

```
126 Объявляет — FConfigFile ConfigFile;
127 Вызывает ConfigFile.Read(IniFilePath)
129 Объявляет — TArray<FString> IniConfigStrings;
130 Если (ConfigFile.GetArray(TEXT("/Script/GameplayTags.GameplayTagsSettings"), TEXT("RestrictedConfigFiles"), IniConfigStrings))
132   Перебор — for (const FString& ConfigString : IniConfigStrings)
134     Объявляет — FRestrictedConfigInfo Config;
135     Если (FRestrictedConfigInfo::StaticStruct()->ImportText(*ConfigString, &Config, nullptr, PPF_None, nullptr, FRestrictedConfigInfo::StaticStruct()->GetName()))
137       Вызывает OutRestrictedConfigs.Add(Config)
```

<a id="sym-1431831"></a>

## GameplayTagUtil::GatherGameplayTagStringsRecursive

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 144 · function

```
void GameplayTagUtil::GatherGameplayTagStringsRecursive(const FGameplayTagNode & RootNode,TArray<FString> & Out)
```

AST · строки 144–152

```
146 Вызывает Out.Add(RootNode.GetCompleteTagString())
148 Перебор — for (const TSharedPtr<FGameplayTagNode>& ChildNode : RootNode.GetChildTagNodes())
150   Вызывает GatherGameplayTagStringsRecursive(*ChildNode, Out)
```

<a id="sym-1431832"></a>

## GameplayTagUtil::DumpGameplayTagStrings

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 154 · function

```
void GameplayTagUtil::DumpGameplayTagStrings(const FGameplayTagNode & RootNode,const FString & Filename)
```

AST · строки 154–165

```
156 Объявляет — TArray<FString> Lines;
157 Вызывает GatherGameplayTagStringsRecursive(RootNode, Lines)
158 Вызывает Lines.Sort()
160 Объявляет — FString TagDumpFilename = FPaths::ProjectSavedDir() / Filename;
161 Если (!FFileHelper::SaveStringArrayToFile(Lines, *TagDumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
163   Вызывает UE_LOGF(LogGameplayTags, Display, "Wrote Tag Dump: %ls", *TagDumpFilename)
```

<a id="sym-1431833"></a>

## GameplayTagUtil::DumpRegisteredSearchPaths

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 167 · function

```
void GameplayTagUtil::DumpRegisteredSearchPaths(const TMap<FString,FGameplayTagSearchPathInfo> & RegisteredSearchPaths,const FString & Filename)
```

AST · строки 167–192

```
169 Объявляет — TArray<FString> Lines;
170 Перебор — for (const TPair<FString, FGameplayTagSearchPathInfo>& Pair : RegisteredSearchPaths)
172   Вызывает Lines.Add(FString::Printf(TEXT("%s bWasSearched:%d bWasAddedToTree:%d"), *Pair.Key, int32(Pair.Value.bWasSearched), int32(Pair.Value.bWasAddedToTree)))
174   Цикл — for (int32 Idx = 0; Idx < Pair.Value.SourcesInPath.Num(); ++Idx)
176     Вызывает Lines.Add(FString::Printf(TEXT("%s SourcesInPath[%d]: %s"), *Pair.Key, Idx, *Pair.Value.SourcesInPath[Idx].ToString()))
179   Цикл — for (int32 Idx = 0; Idx < Pair.Value.TagIniList.Num(); ++Idx)
181     Вызывает Lines.Add(FString::Printf(TEXT("%s TagIniList[%d]: %s"), *Pair.Key, Idx, *Pair.Value.TagIniList[Idx]))
185 Вызывает Lines.Sort()
187 Объявляет — FString DumpFilename = FPaths::ProjectSavedDir() / Filename;
188 Если (!FFileHelper::SaveStringArrayToFile(Lines, *DumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
190   Вызывает UE_LOGF(LogGameplayTags, Display, "Wrote RegisteredSearchPaths Dump: %ls", *DumpFilename)
```

<a id="sym-1431834"></a>

## GameplayTagUtil::DumpRestrictedGameplayTagSourceNames

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 194 · function

```
void GameplayTagUtil::DumpRestrictedGameplayTagSourceNames(const TSet<FName> & RestrictedGameplayTagSourceNames,const FString & Filename)
```

AST · строки 194–210

```
196 Объявляет — TArray<FString> Lines;
198 Перебор — for (const FName Name : RestrictedGameplayTagSourceNames)
200   Вызывает Lines.Add(Name.ToString())
203 Вызывает Lines.Sort()
205 Объявляет — FString DumpFilename = FPaths::ProjectSavedDir() / Filename;
206 Если (!FFileHelper::SaveStringArrayToFile(Lines, *DumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM))
208   Вызывает UE_LOGF(LogGameplayTags, Display, "Wrote RestrictedGameplayTagSourceNames Dump: %ls", *DumpFilename)
```

<a id="sym-1431835"></a>

## GameplayTagUtil::FGameplayTagCookDependency::FGameplayTagCookDependency

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 217 · function

```
GameplayTagUtil::FGameplayTagCookDependency::FGameplayTagCookDependency()
```

AST · строки 217–221

```
218 Инициализирует — : TagName() , SourceTagNames() , bTagExists(false)
221 Пустое тело функции.
```

<a id="sym-1431836"></a>

## GameplayTagUtil::FGameplayTagCookDependency::Save

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 223 · function

```
void GameplayTagUtil::FGameplayTagCookDependency::Save(FCbWriter & Writer)
```

AST · строки 223–231

```
225 Операция — Writer << TagName
227 Вызывает SourceTagNames.Sort(FNameLexicalLess())
228 Операция — Writer << SourceTagNames
230 Операция — Writer << bTagExists
```

<a id="sym-1431837"></a>

## GameplayTagUtil::FGameplayTagCookDependency::Load

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 233 · function

```
bool GameplayTagUtil::FGameplayTagCookDependency::Load(FCbFieldViewIterator & Args)
```

AST · строки 233–247

```
235 Объявляет — FUtf8StringView TagNameAsString = Args.AsString();
236 Записывает в TagName значение FName(TagNameAsString)
238 Объявляет — bool bSuccess = LoadFromCompactBinary((++Args), SourceTagNames);
239 Если (!bSuccess)
241   Возвращает false
244 Записывает в bTagExists значение (++Args).AsBool()
246 Возвращает true
```

<a id="sym-1431838"></a>

## GameplayTagUtil::FGameplayTagCookDependency::Hash

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 249 · function

```
void GameplayTagUtil::FGameplayTagCookDependency::Hash(FBlake3 & OutHasher)
```

AST · строки 249–264

```
251 Объявляет — FString TagNameString = TagName.ToString();
252 Вызывает TagNameString.ToLowerInline()
253 Вызывает OutHasher.Update(TagNameString.GetCharArray().GetData(), TagNameString.NumBytesWithoutNull())
255 Вызывает SourceTagNames.Sort(FNameLexicalLess())
256 Перебор — for (const FName& SourceTagName : SourceTagNames)
258   Объявляет — FString SourceTagNameString = SourceTagName.ToString();
259   Вызывает SourceTagNameString.ToLowerInline()
260   Вызывает OutHasher.Update(SourceTagNameString.GetCharArray().GetData(), SourceTagNameString.NumBytesWithoutNull())
263 Вызывает OutHasher.Update(&bTagExists, sizeof(bTagExists))
```

<a id="sym-1431839"></a>

## FGameplayTagSource::GetConfigFileName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 280 · function

```
FString FGameplayTagSource::GetConfigFileName() const
```

AST · строки 280–292

```
282 Если (SourceTagList)
284   Возвращает SourceTagList->ConfigFileName
286 Если (SourceRestrictedTagList)
288   Возвращает SourceRestrictedTagList->ConfigFileName
291 Возвращает FString()
```

<a id="sym-1431840"></a>

## FGameplayTagSource::GetNativeName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 294 · function

```
FName FGameplayTagSource::GetNativeName()
```

AST · строки 294–297

```
296 Возвращает NAME_Native
```

<a id="sym-1431841"></a>

## FGameplayTagSource::GetDefaultName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 299 · function

```
FName FGameplayTagSource::GetDefaultName()
```

AST · строки 299–302

```
301 Возвращает NAME_DefaultGameplayTagsIni
```

<a id="sym-1431842"></a>

## FGameplayTagSource::GetFavoriteName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 307 · function

```
FName FGameplayTagSource::GetFavoriteName()
```

AST · строки 307–310

```
309 Возвращает GetDefault<UGameplayTagsDeveloperSettings>()->FavoriteTagSource
```

<a id="sym-1431843"></a>

## FGameplayTagSource::SetFavoriteName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 312 · function

```
void FGameplayTagSource::SetFavoriteName(FName TagSourceToFavorite)
```

AST · строки 312–326

```
314 Объявляет — UGameplayTagsDeveloperSettings* MutableSettings = GetMutableDefault<UGameplayTagsDeveloperSettings>();
316 Если (MutableSettings->FavoriteTagSource != TagSourceToFavorite)
318   Вызывает MutableSettings->Modify()
319   Записывает в MutableSettings->FavoriteTagSource значение TagSourceToFavorite
321   Объявляет — FPropertyChangedEvent ChangeEvent(MutableSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UGameplayTagsDeveloperSettings, FavoriteTagSource)), EPropertyChangeType::ValueSet);
322   Вызывает MutableSettings->PostEditChangeProperty(ChangeEvent)
324   Вызывает MutableSettings->SaveConfig()
```

<a id="sym-1431844"></a>

## FGameplayTagSource::GetTransientEditorName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 328 · function

```
FName FGameplayTagSource::GetTransientEditorName()
```

AST · строки 328–331

```
330 Возвращает NAME_TransientEditor
```

<a id="sym-1431845"></a>

## UGameplayTagsManager::UGameplayTagsManager

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 339 · function

```
UGameplayTagsManager::UGameplayTagsManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 339–350

```
340 Инициализирует — : Super(ObjectInitializer)
342 Записывает в bUseFastReplication значение false
343 Записывает в bShouldWarnOnInvalidTags значение true
344 Записывает в bDoneAddingNativeTags значение false
345 Записывает в bShouldAllowUnloadingTags значение false
346 Записывает в NetIndexFirstBitSegment значение 16
347 Записывает в NetIndexTrueBitNum значение 16
348 Записывает в NumBitsForContainerSize значение 6
349 Записывает в NetworkGameplayTagNodeIndexHash значение 0
```

<a id="sym-1431846"></a>

## UGameplayTagsManager::LoadGameplayTagTables

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 361 · function

```
void UGameplayTagsManager::LoadGameplayTagTables(bool bAllowAsyncLoad)
```

AST с фрагментами · строки 361–412

```
363 Вызывает SCOPE_CYCLE_COUNTER(STAT_GameplayTags_LoadGameplayTags)
365 Объявляет — const UGameplayTagsSettings* Default = GetDefault<UGameplayTagsSettings>();
366 Вызывает check(Default)
368 Вызывает GameplayTagTables.Empty()
371 Операция — (void)GetDefault<URestrictedGameplayTagsList>()
373 Ветка препроцессора — #if !UE_BUILD_SHIPPING && !UE_BUILD_TEST && DO_ENSURE
375   Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
377     Вызывает ensureMsgf(ClassIt->ClassConfigName != Default->GetClass()->ClassConfigName || *ClassIt == UGameplayTagsSettings::StaticClass() || *ClassIt == URestrictedGameplayTagsList::StaticClass(), TEXT("Class %s is using the GameplayTags config file which UGameplayTagsManager will attempt to unload after building the gameplay tag tree. ") TEXT("This may cause the GameplayTags config file to be reloaded, consuming additional memory."), *ClassIt->GetPathName() )
385 Ветка препроцессора — #if !WITH_EDITOR
387   Если (bAllowAsyncLoad && !IsLoading() && Default->GameplayTagTableList.Num() > 0)
389     Перебор — for (FSoftObjectPath DataTablePath : Default->GameplayTagTableList)
391       Вызывает LoadPackageAsync(DataTablePath.GetLongPackageName())
394     Завершает вызов без значения
398 Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::LoadGameplayTagTables"))
399 Перебор — for (FSoftObjectPath DataTablePath : Default->GameplayTagTableList)
401   Объявляет — UDataTable* TagTable = LoadObject<UDataTable>(nullptr, *DataTablePath.ToString(), nullptr, LOAD_None, nullptr);
406   Если (TagTable)
408     Вызывает TagTable->ConditionalPreload()
410   Вызывает GameplayTagTables.Add(TagTable)
```

<a id="sym-1431847"></a>

## UGameplayTagsManager::AddTagIniSearchPath

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 414 · function

```
void UGameplayTagsManager::AddTagIniSearchPath(const FString & RootDir,const TSet<FString> * PluginConfigsCache)
```

AST · строки 414–485

```
416 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameplayTagsManager::AddTagIniSearchPath)
417 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_GameplayTags_AddTagIniSearchPath)
419 Объявляет — FGameplayTagSearchPathInfo* PathInfo = RegisteredSearchPaths.Find(RootDir);
421 Если (!PathInfo)
423   Записывает в PathInfo значение &RegisteredSearchPaths.FindOrAdd(RootDir)
426 Если (!PathInfo->bWasSearched)
428   Вызывает PathInfo->Reset()
432   Если (PluginConfigsCache == nullptr)
434     Объявляет — TArray<FString> FilesInDirectory;
435     Вызывает IFileManager::Get().FindFilesRecursive(FilesInDirectory, *RootDir, TEXT("*.ini"), true, false)
437     Если (FilesInDirectory.Num() > 0)
439       Вызывает FilesInDirectory.Sort()
441       Перебор — for (const FString& IniFilePath : FilesInDirectory)
443         Объявляет — const FName TagSource = FName(*FPaths::GetCleanFilename(IniFilePath));
444         Вызывает PathInfo->SourcesInPath.Add(TagSource)
445         Вызывает PathInfo->TagIniList.Add(FConfigCacheIni::NormalizeConfigIniPath(IniFilePath))
449   Иначе
451     Перебор — for (const FString& IniFilePath : *PluginConfigsCache)
454       Если (IniFilePath.StartsWith(RootDir))
456         Объявляет — const FName TagSource = FName(*FPaths::GetCleanFilename(IniFilePath));
457         Вызывает PathInfo->SourcesInPath.Add(TagSource)
458         Вызывает PathInfo->TagIniList.Add(FConfigCacheIni::NormalizeConfigIniPath(IniFilePath))
462   Записывает в PathInfo->bWasSearched значение true
465 Если (!PathInfo->bWasAddedToTree)
467   Перебор — for (const FString& IniFilePath : PathInfo->TagIniList)
469     Объявляет — TArray<FRestrictedConfigInfo> IniRestrictedConfigs;
470     Вызывает GameplayTagUtil::GetRestrictedConfigsFromIni(IniFilePath, IniRestrictedConfigs)
471     Объявляет — const FString IniDirectory = FPaths::GetPath(IniFilePath);
472     Перебор — for (const FRestrictedConfigInfo& Config : IniRestrictedConfigs)
474       Объявляет — const FString RestrictedFileName = FString::Printf(TEXT("%s/%s"), *IniDirectory, *Config.RestrictedConfigName);
475       Вызывает AddRestrictedGameplayTagSource(RestrictedFileName)
479   Вызывает AddTagsFromAdditionalLooseIniFiles(PathInfo->TagIniList)
481   Записывает в PathInfo->bWasAddedToTree значение true
483   Вызывает HandleGameplayTagTreeChanged(false)
```

<a id="sym-1431848"></a>

## UGameplayTagsManager::RemoveTagIniSearchPath

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 487 · function

```
bool UGameplayTagsManager::RemoveTagIniSearchPath(const FString & RootDir)
```

AST · строки 487–509

```
489 Вызывает SCOPE_SECONDS_ACCUMULATOR(STAT_GameplayTags_RemoveTagIniSearchPath)
491 Если (!ShouldUnloadTags())
494   Возвращает false
497 Объявляет — FGameplayTagSearchPathInfo* PathInfo = RegisteredSearchPaths.Find(RootDir);
499 Если (PathInfo)
502   Вызывает RegisteredSearchPaths.Remove(RootDir)
504   Вызывает HandleGameplayTagTreeChanged(true)
506   Возвращает true
508 Возвращает false
```

<a id="sym-1431849"></a>

## UGameplayTagsManager::GetTagSourceSearchPaths

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 511 · function

```
void UGameplayTagsManager::GetTagSourceSearchPaths(TArray<FString> & OutPaths)
```

AST · строки 511–515

```
513 Вызывает OutPaths.Reset()
514 Вызывает RegisteredSearchPaths.GenerateKeyArray(OutPaths)
```

<a id="sym-1431850"></a>

## UGameplayTagsManager::GetNumTagSourceSearchPaths

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 517 · function

```
int32 UGameplayTagsManager::GetNumTagSourceSearchPaths()
```

Возвращает результат RegisteredSearchPaths.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–520

```
519 Возвращает RegisteredSearchPaths.Num()
```

<a id="sym-1431851"></a>

## UGameplayTagsManager::AddRestrictedGameplayTagSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 522 · function

```
void UGameplayTagsManager::AddRestrictedGameplayTagSource(const FString & FileName)
```

AST · строки 522–557

```
524 Объявляет — FName TagSource = FName(*FPaths::GetCleanFilename(FileName));
525 Если (TagSource == NAME_None)
527   Завершает вызов без значения
530 Если (RestrictedGameplayTagSourceNames.Contains(TagSource))
533   Завершает вызов без значения
536 Вызывает RestrictedGameplayTagSourceNames.Add(TagSource)
537 Объявляет — FGameplayTagSource* FoundSource = FindOrAddTagSource(TagSource, EGameplayTagSourceType::RestrictedTagList);
540 Вызывает FindOrAddTagSource(TagSource, EGameplayTagSourceType::TagList)
542 Если (FoundSource && FoundSource->SourceRestrictedTagList)
544   Вызывает FoundSource->SourceRestrictedTagList->LoadConfig(URestrictedGameplayTagsList::StaticClass(), *FileName)
546   Ветка препроцессора — #if WITH_EDITOR
547     Если (GIsEditor || IsRunningCommandlet())
549       Вызывает FoundSource->SourceRestrictedTagList->SortTags()
552   Перебор — for (const FRestrictedGameplayTagTableRow& TableRow : FoundSource->SourceRestrictedTagList->RestrictedGameplayTagList)
554     Вызывает AddTagTableRow(TableRow, TagSource, true)
```

<a id="sym-1431852"></a>

## UGameplayTagsManager::AddTagsFromAdditionalLooseIniFiles

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 559 · function

```
void UGameplayTagsManager::AddTagsFromAdditionalLooseIniFiles(const TArray<FString> & IniFileList)
```

AST · строки 559–604

```
562 Перебор — for (const FString& IniFilePath : IniFileList)
564   Объявляет — const FName TagSource = FName(*FPaths::GetCleanFilename(IniFilePath));
567   Если (RestrictedGameplayTagSourceNames.Contains(TagSource))
569     Переходит к следующей итерации — continue;
572   Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
574   Объявляет — FGameplayTagSource* FoundSource = FindOrAddTagSource(TagSource, EGameplayTagSourceType::TagList);
576   Вызывает UE_CLOGF(GAMEPLAYTAGS_VERBOSE, LogGameplayTags, Display, "Loading Tag File: %ls", *IniFilePath)
578   Если (FoundSource && FoundSource->SourceTagList)
580     Записывает в FoundSource->SourceTagList->ConfigFileName значение IniFilePath
582     Вызывает FoundSource->SourceTagList->LoadConfig(UGameplayTagsList::StaticClass(), *IniFilePath)
587     Вызывает GConfig->Remove(IniFilePath)
589     Вызывает FGameplayTagRedirectors::Get().AddRedirectsFromSource(FoundSource)
591     Ветка препроцессора — #if WITH_EDITOR
592       Если (GIsEditor || IsRunningCommandlet())
594         Вызывает FoundSource->SourceTagList->SortTags()
598     Перебор — for (const FGameplayTagTableRow& TableRow : FoundSource->SourceTagList->GameplayTagList)
600       Вызывает AddTagTableRow(TableRow, TagSource)
```

<a id="sym-1431853"></a>

## UGameplayTagsManager::ConstructGameplayTagTree

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 606 · function

```
void UGameplayTagsManager::ConstructGameplayTagTree()
```

AST с фрагментами · строки 606–763

```
608 Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree"))
609 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
610 Объявляет — TGuardValue<bool> GuardRebuilding(bIsConstructingGameplayTagTree, true);
611 Если (!GameplayRootTag.IsValid())
613   Записывает в GameplayRootTag значение MakeShareable(new FGameplayTagNode())
616   Записывает в InvalidTagCharacters значение GetDefault<UGameplayTagsSettings>()->InvalidTagCharacters
617   Вызывает InvalidTagCharacters.Append(TEXT("\r\n\t"))
620   Если (ShouldImportTagsFromINI())
622     Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: ImportINI prefixes"))
624     Объявляет — TArray<FString> RestrictedGameplayTagFiles;
625     Вызывает GetRestrictedTagConfigFiles(RestrictedGameplayTagFiles)
626     Вызывает RestrictedGameplayTagFiles.Sort()
628     Перебор — for (const FString& FileName : RestrictedGameplayTagFiles)
630       Вызывает AddRestrictedGameplayTagSource(FileName)
635   Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: Add native tags"))
637   Перебор — for (FName TagToAdd : LegacyNativeTags)
639     Вызывает AddTagTableRow(FGameplayTagTableRow(TagToAdd), FGameplayTagSource::GetNativeName())
642   Перебор — for (const class FNativeGameplayTag* NativeTag : FNativeGameplayTag::GetRegisteredNativeTags())
644     Вызывает FindOrAddTagSource(NativeTag->GetModuleName(), EGameplayTagSourceType::Native)
645     Вызывает AddTagTableRow(NativeTag->GetGameplayTagTableRow(), NativeTag->GetModuleName())
650   Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: Construct from data asset"))
651   Перебор — for (UDataTable* DataTable : GameplayTagTables)
653     Если (DataTable)
655       Вызывает PopulateTreeFromDataTable(DataTable)
661   Вызывает FindOrAddTagSource(FGameplayTagSource::GetNativeName(), EGameplayTagSourceType::Native)
663   Если (ShouldImportTagsFromINI())
665     Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: ImportINI tags"))
667     Ветка препроцессора — #if WITH_EDITOR
668       Вызывает GetMutableDefault<UGameplayTagsSettings>()->SortTags()
671     Объявляет — const UGameplayTagsSettings* Default = GetDefault<UGameplayTagsSettings>();
673     Объявляет — FName TagSource = FGameplayTagSource::GetDefaultName();
674     Объявляет — FGameplayTagSource* DefaultSource = FindOrAddTagSource(TagSource, EGameplayTagSourceType::DefaultTagList);
676     Перебор — for (const FGameplayTagTableRow& TableRow : Default->GameplayTagList)
678       Вызывает AddTagTableRow(TableRow, TagSource)
682     Объявляет — FString DefaultPath = FPaths::ProjectConfigDir() / TEXT("Tags");
683     Вызывает AddTagIniSearchPath(DefaultPath)
686     Перебор — for (TPair<FString, FGameplayTagSearchPathInfo>& Pair : RegisteredSearchPaths)
688       Если (!Pair.Value.IsValid())
690         Вызывает AddTagIniSearchPath(Pair.Key)
695   Если (!GIsEditor)
697     Вызывает GConfig->SafeUnloadBranch(*GGameplayTagsIni)
700   Ветка препроцессора — #if WITH_EDITOR
702     Перебор — for (FName TransientTag : TransientEditorTags)
704       Вызывает AddTagTableRow(FGameplayTagTableRow(TransientTag), FGameplayTagSource::GetTransientEditorName())
708   Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: Request common tags"))
710   Объявляет — const UGameplayTagsSettings* Default = GetDefault<UGameplayTagsSettings>();
713   Вызывает CommonlyReplicatedTags.Empty()
714   Перебор — for (FName TagName : Default->CommonlyReplicatedTags)
716     Если (TagName.IsNone())
719       Переходит к следующей итерации — continue;
722     Объявляет — FGameplayTag Tag = RequestGameplayTag(TagName, false);
723     Если (Tag.IsValid())
725       Вызывает CommonlyReplicatedTags.Add(Tag)
727     Иначе
729       Вызывает UE_LOGF(LogGameplayTags, Warning, "%ls was found in the CommonlyReplicatedTags list but doesn't appear to be a valid tag!", *TagName.ToString())
733   Записывает в bUseFastReplication значение Default->FastReplication
734   Записывает в bUseDynamicReplication значение Default->bDynamicReplication
735   Записывает в bShouldWarnOnInvalidTags значение Default->WarnOnInvalidTags
736   Записывает в NumBitsForContainerSize значение Default->NumBitsForContainerSize
737   Записывает в NetIndexFirstBitSegment значение Default->NetIndexFirstBitSegment
739   Ветка препроцессора — #if WITH_EDITOR
740     Если (GIsEditor)
742       Записывает в bShouldAllowUnloadingTags значение Default->AllowEditorTagUnloading
744     Фрагмент с неоднозначным синтаксисом — else
747   Записывает в bShouldAllowUnloadingTags значение Default->AllowGameTagUnloading
752   Если (ShouldUseFastReplication())
754     Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: Reconstruct NetIndex"))
755     Вызывает InvalidateNetworkIndex()
759   Вызывает SCOPE_LOG_GAMEPLAYTAGS(TEXT("UGameplayTagsManager::ConstructGameplayTagTree: GameplayTagTreeChangedEvent.Broadcast"))
760   Вызывает BroadcastOnGameplayTagTreeChanged()
```

<a id="sym-1431854"></a>

## UGameplayTagsManager::ConstructNetIndex

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 767 · function

```
void UGameplayTagsManager::ConstructNetIndex()
```

AST · строки 767–837

```
769 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
771 Записывает в bNetworkIndexInvalidated значение false
773 Вызывает NetworkGameplayTagNodeIndex.Empty()
775 Вызывает GameplayTagNodeMap.GenerateValueArray(NetworkGameplayTagNodeIndex)
777 Вызывает NetworkGameplayTagNodeIndex.Sort(FCompareFGameplayTagNodeByTag())
779 Вызывает check(CommonlyReplicatedTags.Num() <= NetworkGameplayTagNodeIndex.Num())
782 Цикл — for (int32 CommonIdx=0; CommonIdx < CommonlyReplicatedTags.Num(); ++CommonIdx)
784   Объявляет — int32 BaseIdx=0;
785   Объявляет — FGameplayTag& Tag = CommonlyReplicatedTags[CommonIdx];
787   Объявляет — bool Found = false;
788   Цикл — for (int32 findidx=0; findidx < NetworkGameplayTagNodeIndex.Num(); ++findidx)
790     Если (NetworkGameplayTagNodeIndex[findidx]->GetCompleteTag() == Tag)
792       Вызывает NetworkGameplayTagNodeIndex.Swap(findidx, CommonIdx)
793       Записывает в Found значение true
794       Выходит из ближайшего цикла или switch — break;
799   Вызывает checkf( Found, TEXT("Tag %s not found in NetworkGameplayTagNodeIndex"), *Tag.ToString() )
803 Если (NetworkGameplayTagNodeIndex.Num() >= INVALID_TAGNETINDEX)
805   Вызывает ensureMsgf(false, TEXT("Too many tags (%d) in dictionary for networking! Remove tags or increase tag net index size (%d)"), NetworkGameplayTagNodeIndex.Num(), INVALID_TAGNETINDEX)
807   Вызывает NetworkGameplayTagNodeIndex.SetNum(INVALID_TAGNETINDEX - 1)
810 Записывает в InvalidTagNetIndex значение IntCastChecked<uint16, int32>(NetworkGameplayTagNodeIndex.Num() + 1)
811 Записывает в NetIndexTrueBitNum значение FMath::CeilToInt(FMath::Log2(static_cast<float>(InvalidTagNetIndex)))
814 Записывает в NetIndexFirstBitSegment значение FMath::Min<int32>(GetDefault<UGameplayTagsSettings>()->NetIndexFirstBitSegment, NetIndexTrueBitNum)
816 Вызывает UE_CLOGF(PrintNetIndiceAssignment, LogGameplayTags, Display, "Assigning NetIndices to %d tags.", NetworkGameplayTagNodeIndex.Num() )
818 Записывает в NetworkGameplayTagNodeIndexHash значение 0
820 Цикл — for (FGameplayTagNetIndex i = 0; i < NetworkGameplayTagNodeIndex.Num(); i++)
822   Если (NetworkGameplayTagNodeIndex[i].IsValid())
824     Записывает в NetworkGameplayTagNodeIndex[i]->NetIndex значение i
826     Записывает в NetworkGameplayTagNodeIndexHash значение FCrc::StrCrc32(*NetworkGameplayTagNodeIndex[i]->GetCompleteTagString().ToLower(), NetworkGameplayTagNodeIndexHash)
828     Вызывает UE_CLOGF(PrintNetIndiceAssignment, LogGameplayTags, Display, "Assigning NetIndex (%d) to Tag (%ls)", i, *NetworkGameplayTagNodeIndex[i]->GetCompleteTag().ToString())
830   Иначе
832     Вызывает UE_LOGF(LogGameplayTags, Warning, "TagNode Indice %d is invalid!", i)
836 Вызывает UE_LOGF(LogGameplayTags, Log, "NetworkGameplayTagNodeIndexHash is %x", NetworkGameplayTagNodeIndexHash)
```

<a id="sym-1431855"></a>

## UGameplayTagsManager::GetTagNameFromNetIndex

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 839 · function

```
FName UGameplayTagsManager::GetTagNameFromNetIndex(FGameplayTagNetIndex Index) const
```

AST · строки 839–850

```
841 Вызывает VerifyNetworkIndex()
843 Если (Index >= NetworkGameplayTagNodeIndex.Num())
846   Вызывает ensureMsgf(Index == InvalidTagNetIndex, TEXT("Received invalid tag net index %d! Tag index is out of sync on client!"), Index)
847   Возвращает NAME_None
849 Возвращает NetworkGameplayTagNodeIndex[Index]->GetCompleteTagName()
```

<a id="sym-1431856"></a>

## UGameplayTagsManager::GetNetIndexFromTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 852 · function

```
FGameplayTagNetIndex UGameplayTagsManager::GetNetIndexFromTag(const FGameplayTag & InTag) const
```

AST · строки 852–864

```
854 Вызывает VerifyNetworkIndex()
856 Объявляет — TSharedPtr<FGameplayTagNode> GameplayTagNode = FindTagNode(InTag);
858 Если (GameplayTagNode.IsValid())
860   Возвращает GameplayTagNode->GetNetIndex()
863 Возвращает InvalidTagNetIndex
```

<a id="sym-1431857"></a>

## UGameplayTagsManager::PushDeferOnGameplayTagTreeChangedBroadcast

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 866 · function

```
void UGameplayTagsManager::PushDeferOnGameplayTagTreeChangedBroadcast()
```

AST · строки 866–869

```
868 Операция — ++DeferBroadcastOnGameplayTagTreeChanged
```

<a id="sym-1431858"></a>

## UGameplayTagsManager::PopDeferOnGameplayTagTreeChangedBroadcast

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 871 · function

```
void UGameplayTagsManager::PopDeferOnGameplayTagTreeChangedBroadcast()
```

AST · строки 871–880

```
873 Операция — --DeferBroadcastOnGameplayTagTreeChanged
874 Вызывает ensure(DeferBroadcastOnGameplayTagTreeChanged >= 0)
875 Если (DeferBroadcastOnGameplayTagTreeChanged == 0 && bBroadcastOnGameplayTagTreeChangedWasDeferred)
877   Записывает в bBroadcastOnGameplayTagTreeChangedWasDeferred значение false
878   Вызывает BroadcastOnGameplayTagTreeChanged()
```

<a id="sym-1431859"></a>

## UGameplayTagsManager::PushDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 882 · function

```
void UGameplayTagsManager::PushDeferGameplayTagTreeRebuilds()
```

AST · строки 882–885

```
884 Операция — ++DeferGameplayTagTreeRebuilds
```

<a id="sym-1431860"></a>

## UGameplayTagsManager::PopDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 887 · function

```
void UGameplayTagsManager::PopDeferGameplayTagTreeRebuilds()
```

AST · строки 887–896

```
889 Операция — --DeferGameplayTagTreeRebuilds
890 Вызывает ensure(DeferGameplayTagTreeRebuilds >= 0)
891 Если (DeferGameplayTagTreeRebuilds == 0 && bGameplayTagTreeRebuildWasDeferred)
893   Записывает в bGameplayTagTreeRebuildWasDeferred значение false
894   Вызывает HandleGameplayTagTreeChanged(true)
```

<a id="sym-1431861"></a>

## UGameplayTagsManager::ShouldImportTagsFromINI

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 898 · function

```
bool UGameplayTagsManager::ShouldImportTagsFromINI() const
```

AST · строки 898–901

```
900 Возвращает GetDefault<UGameplayTagsSettings>()->ImportTagsFromConfig
```

<a id="sym-1431862"></a>

## UGameplayTagsManager::ShouldUnloadTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 903 · function

```
bool UGameplayTagsManager::ShouldUnloadTags() const
```

AST · строки 903–926

```
905 Ветка препроцессора — #if WITH_EDITOR
906   Если (bShouldAllowUnloadingTags && GIsEditor && GEngine)
909     Объявляет — FWorldContext* PIEWorldContext = GEngine->GetWorldContextFromPIEInstance(0);
910     Объявляет — UGameplayTagsSettings* MutableDefault = GetMutableDefault<UGameplayTagsSettings>();
912     Если (PIEWorldContext && !MutableDefault->AllowGameTagUnloading)
914       Вызывает UE_LOGF(LogGameplayTags, Warning, "Ignoring request to unload tags during Play In Editor because AllowGameTagUnloading=false")
915       Возвращает false
920 Если (ShouldAllowUnloadingTagsOverride.IsSet())
922   Возвращает ShouldAllowUnloadingTagsOverride.GetValue()
925 Возвращает bShouldAllowUnloadingTags
```

<a id="sym-1431863"></a>

## UGameplayTagsManager::SetShouldUnloadTagsOverride

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 928 · function

```
void UGameplayTagsManager::SetShouldUnloadTagsOverride(bool bShouldUnloadTags)
```

Выполняет присваивание ShouldAllowUnloadingTagsOverride из bShouldUnloadTags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 928–931

```
930 Записывает в ShouldAllowUnloadingTagsOverride значение bShouldUnloadTags
```

<a id="sym-1431864"></a>

## UGameplayTagsManager::ClearShouldUnloadTagsOverride

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 933 · function

```
void UGameplayTagsManager::ClearShouldUnloadTagsOverride()
```

Передаёт управление ShouldAllowUnloadingTagsOverride.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 933–936

```
935 Вызывает ShouldAllowUnloadingTagsOverride.Reset()
```

<a id="sym-1431865"></a>

## UGameplayTagsManager::SetShouldDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 938 · function

```
void UGameplayTagsManager::SetShouldDeferGameplayTagTreeRebuilds(bool bShouldDeferRebuilds)
```

AST · строки 938–952

```
940 Объявляет — bool bWasDeferred = ShouldDeferGameplayTagTreeRebuilds.IsSet() && ShouldDeferGameplayTagTreeRebuilds.GetValue();
942 Записывает в ShouldDeferGameplayTagTreeRebuilds значение bShouldDeferRebuilds
944 Если (!bWasDeferred && bShouldDeferRebuilds)
946   Вызывает PushDeferGameplayTagTreeRebuilds()
948 Иначе
948   Если (bWasDeferred && !bShouldDeferRebuilds)
950     Вызывает PopDeferGameplayTagTreeRebuilds()
```

<a id="sym-1431866"></a>

## UGameplayTagsManager::ClearShouldDeferGameplayTagTreeRebuilds

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 954 · function

```
void UGameplayTagsManager::ClearShouldDeferGameplayTagTreeRebuilds(bool bRebuildTree)
```

AST · строки 954–965

```
956 Объявляет — bool bWasDeferred = ShouldDeferGameplayTagTreeRebuilds.IsSet() && ShouldDeferGameplayTagTreeRebuilds.GetValue();
958 Вызывает ShouldDeferGameplayTagTreeRebuilds.Reset()
960 Если (bWasDeferred)
963   Вызывает PopDeferGameplayTagTreeRebuilds()
```

<a id="sym-1431867"></a>

## UGameplayTagsManager::GetRestrictedTagConfigFiles

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 967 · function

```
void UGameplayTagsManager::GetRestrictedTagConfigFiles(TArray<FString> & RestrictedConfigFiles) const
```

AST · строки 967–991

```
969 Объявляет — const UGameplayTagsSettings* Default = GetDefault<UGameplayTagsSettings>();
971 Если (Default)
973   Перебор — for (const FRestrictedConfigInfo& Config : Default->RestrictedConfigFiles)
975     Вызывает RestrictedConfigFiles.Add(FString::Printf(TEXT("%sTags/%s"), *FPaths::SourceConfigDir(), *Config.RestrictedConfigName))
979 Перебор — for (const TPair<FString, FGameplayTagSearchPathInfo>& Pair : RegisteredSearchPaths)
981   Перебор — for (const FString& IniFilePath : Pair.Value.TagIniList)
983     Объявляет — TArray<FRestrictedConfigInfo> IniRestrictedConfigs;
984     Вызывает GameplayTagUtil::GetRestrictedConfigsFromIni(IniFilePath, IniRestrictedConfigs)
985     Перебор — for (const FRestrictedConfigInfo& Config : IniRestrictedConfigs)
987       Вызывает RestrictedConfigFiles.Add(FString::Printf(TEXT("%s/%s"), *FPaths::GetPath(IniFilePath), *Config.RestrictedConfigName))
```

<a id="sym-1431868"></a>

## UGameplayTagsManager::GetRestrictedTagSources

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 993 · function

```
void UGameplayTagsManager::GetRestrictedTagSources(TArray<const FGameplayTagSource * > & Sources) const
```

AST · строки 993–1002

```
995 Перебор — for (const TPair<FName, FGameplayTagSource>& Pair : TagSources)
997   Если (Pair.Value.SourceType == EGameplayTagSourceType::RestrictedTagList)
999     Вызывает Sources.Add(&Pair.Value)
```

<a id="sym-1431869"></a>

## UGameplayTagsManager::GetOwnersForTagSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1004 · function

```
void UGameplayTagsManager::GetOwnersForTagSource(const FString & SourceName,TArray<FString> & OutOwners) const
```

AST · строки 1004–1019

```
1006 Объявляет — const UGameplayTagsSettings* Default = GetDefault<UGameplayTagsSettings>();
1008 Если (Default)
1010   Перебор — for (const FRestrictedConfigInfo& Config : Default->RestrictedConfigFiles)
1012     Если (Config.RestrictedConfigName.Equals(SourceName))
1014       Записывает в OutOwners значение Config.Owners
1015       Завершает вызов без значения
```

<a id="sym-1431870"></a>

## UGameplayTagsManager::GameplayTagContainerLoaded

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1021 · function

```
void UGameplayTagsManager::GameplayTagContainerLoaded(FGameplayTagContainer & Container,FProperty * SerializingProperty) const
```

AST · строки 1021–1032

```
1023 Вызывает RedirectTagsForContainer(Container, SerializingProperty)
1025 Если (OnGameplayTagLoadedDelegate.IsBound())
1027   Перебор — for (const FGameplayTag& Tag : Container)
1029     Вызывает OnGameplayTagLoadedDelegate.Broadcast(Tag)
```

<a id="sym-1431871"></a>

## UGameplayTagsManager::SingleGameplayTagLoaded

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1034 · function

```
void UGameplayTagsManager::SingleGameplayTagLoaded(FGameplayTag & Tag,FProperty * SerializingProperty) const
```

AST · строки 1034–1039

```
1036 Вызывает RedirectSingleGameplayTag(Tag, SerializingProperty)
1038 Вызывает OnGameplayTagLoadedDelegate.Broadcast(Tag)
```

<a id="sym-1431872"></a>

## UGameplayTagsManager::RedirectTagsForContainer

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1041 · function

```
void UGameplayTagsManager::RedirectTagsForContainer(FGameplayTagContainer & Container,FProperty * SerializingProperty) const
```

AST · строки 1041–1096

```
1043 Объявляет — TArray<FName> NamesToRemove;
1044 Объявляет — TArray<FGameplayTag> TagsToAdd;
1049 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
1051 Цикл — for (auto TagIt = Container.CreateConstIterator(); TagIt; ++TagIt)
1053   Объявляет — const FName TagName = TagIt->GetTagName();
1055   Объявляет — FGameplayTag NewTag;
1056   Если (FGameplayTagRedirectors::Get().RedirectTag(TagName, NewTag))
1058     Вызывает NamesToRemove.Add(TagName)
1059     Если (NewTag.IsValid())
1061       Вызывает TagsToAdd.Add(MoveTemp(NewTag))
1064   Ветка препроцессора — #if WITH_EDITOR
1065     Вложенное определение — else if (SerializingProperty)
1086 Перебор — for (FName RemoveName : NamesToRemove)
1088   Вызывает Container.RemoveTag(FGameplayTag(RemoveName))
1092 Перебор — for (FGameplayTag& AddTag : TagsToAdd)
1094   Вызывает Container.AddTag(MoveTemp(AddTag))
```

<a id="sym-1431873"></a>

## UGameplayTagsManager::RedirectSingleGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1098 · function

```
void UGameplayTagsManager::RedirectSingleGameplayTag(FGameplayTag & Tag,FProperty * SerializingProperty) const
```

AST с фрагментами · строки 1098–1128

```
1100 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
1102 Объявляет — const FName TagName = Tag.GetTagName();
1103 Объявляет — FGameplayTag NewTag;
1104 Если (FGameplayTagRedirectors::Get().RedirectTag(TagName, NewTag))
1106   Если (NewTag.IsValid())
1108     Записывает в Tag значение NewTag
1111 Ветка препроцессора — #if WITH_EDITOR
1112   Объявляет — else if (!TagName.IsNone() && SerializingProperty)
1115   Объявляет — FGameplayTag OldTag = RequestGameplayTag(TagName, false);
1116   Если (!OldTag.IsValid())
1118     Если (ShouldWarnOnInvalidTags())
1120       Объявляет — FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
1121       Объявляет — UObject* LoadingObject = LoadContext ? LoadContext->SerializedObject : nullptr;
1122       Объявляет — UPackage* LoadingPackage = LoadingObject ? LoadingObject->GetPackage() : nullptr;
1123       Вызывает UE_ASSET_LOG(LogGameplayTags, Warning, *GetPathNameSafe(LoadingObject), TEXT("Invalid GameplayTag %s found in property %s. Package:%s"), *TagName.ToString(), *GetPathNameSafe(SerializingProperty), *GetNameSafe(LoadingPackage))
```

<a id="sym-1431874"></a>

## UGameplayTagsManager::ImportSingleGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1130 · function

```
bool UGameplayTagsManager::ImportSingleGameplayTag(FGameplayTag & Tag,FName ImportedTagName,bool bImportFromSerialize) const
```

AST · строки 1130–1193

```
1133 Если (ImportedTagName == NAME_None)
1135   Возвращает true
1138 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
1139 Объявляет — bool bRetVal = false;
1140 Объявляет — FGameplayTag RedirectedTag;
1141 Если (FGameplayTagRedirectors::Get().RedirectTag(ImportedTagName, RedirectedTag))
1143   Записывает в Tag значение RedirectedTag
1144   Записывает в bRetVal значение true
1146 Иначе
1146   Если (ValidateTagCreation(ImportedTagName))
1149     Записывает в Tag.TagName значение ImportedTagName
1150     Записывает в bRetVal значение true
1153 Если (!bRetVal && bImportFromSerialize && !ImportedTagName.IsNone())
1155   Ветка препроцессора — #if WITH_EDITOR
1156     Если (ShouldWarnOnInvalidTags())
1159       Объявляет — const FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
1160       Объявляет — const UObject* LoadingObject = LoadContext ? LoadContext->SerializedObject : nullptr;
1161       Объявляет — UPackage* LoadingPackage = LoadingObject ? LoadingObject->GetPackage() : nullptr;
1162       Если (LoadingObject)
1165         Вызывает CallOrRegister_OnDoneAddingNativeTagsDelegate(FSimpleMulticastDelegate::FDelegate::CreateWeakLambda(this, [this, ImportedTagName, AssetName = GetPathNameSafe(LoadingObject), FullObjectPath = LoadingObject->GetFullName(), PackageNameString = GetNameSafe(LoadingPackage)]() { // Verify it again -- it could have been a late-loading native tag if (!ValidateTagCreation(ImportedTagName)) { UE_ASSET_LOG(LogGameplayTags, Warning, *AssetName, TEXT("Invalid GameplayTag %s found in object %s. Package: %s"), *ImportedTagName.ToString(), *FullObjectPath, *PackageNameString); } }))
1178   Записывает в Tag.TagName значение ImportedTagName
1179   Записывает в bRetVal значение true
1182 Если (bRetVal)
1184   Вызывает OnGameplayTagLoadedDelegate.Broadcast(Tag)
1186 Иначе
1189   Записывает в Tag.TagName значение NAME_None
1192 Возвращает bRetVal
```

<a id="sym-1431875"></a>

## UGameplayTagsManager::ImportSingleGameplayTag::__anonc8e52c7b0402

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1167 · function

```
UGameplayTagsManager::ImportSingleGameplayTag::__anonc8e52c7b0402()
```

Лямбда AST · строки 1167–1173

```
1166 Захват лямбды — [this, ImportedTagName, AssetName = GetPathNameSafe(LoadingObject), FullObjectPath = LoadingObject->GetFullName(), PackageNameString = GetNameSafe(LoadingPackage)]
1169 Если (!ValidateTagCreation(ImportedTagName))
1171   Вызывает UE_ASSET_LOG(LogGameplayTags, Warning, *AssetName, TEXT("Invalid GameplayTag %s found in object %s. Package: %s"), *ImportedTagName.ToString(), *FullObjectPath, *PackageNameString)
```

<a id="sym-1431876"></a>

## UGameplayTagsManager::InitializeManager

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1195 · function

```
UE_AUTORTFM_ALWAYS_OPEN void UGameplayTagsManager::InitializeManager()
```

AST · строки 1195–1215

```
1198 Вызывает check(!IsEngineExitRequested())
1199 Вызывает check(!SingletonManager)
1201 Вызывает SCOPED_BOOT_TIMING("UGameplayTagsManager::InitializeManager")
1202 Вызывает SCOPE_LOG_TIME_IN_SECONDS(TEXT("UGameplayTagsManager::InitializeManager"), nullptr)
1204 Записывает в SingletonManager значение NewObject<UGameplayTagsManager>(GetTransientPackage(), NAME_None)
1205 Вызывает SingletonManager->AddToRoot()
1207 Вызывает SingletonManager->ChildNodesCache.Empty(CVarGameplayTagsLruCacheSize.GetValueOnAnyThread())
1210 Вызывает SingletonManager->LoadGameplayTagTables(false)
1211 Вызывает SingletonManager->ConstructGameplayTagTree()
1214 Вызывает FCoreDelegates::GetOnPostEngineInit().AddUObject(SingletonManager, &UGameplayTagsManager::DoneAddingNativeTags)
```

<a id="sym-1431877"></a>

## UGameplayTagsManager::PopulateTreeFromDataTable

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1217 · function

```
void UGameplayTagsManager::PopulateTreeFromDataTable(class UDataTable * InTable)
```

AST · строки 1217–1236

```
1219 Вызывает checkf(GameplayRootTag.IsValid(), TEXT("ConstructGameplayTagTree() must be called before PopulateTreeFromDataTable()"))
1220 Объявляет — static const FString ContextString("UGameplayTagsManager::PopulateTreeFromDataTable");
1222 Объявляет — TArray<FGameplayTagTableRow*> TagTableRows;
1223 Вызывает InTable->GetAllRows<FGameplayTagTableRow>(ContextString, TagTableRows)
1225 Объявляет — FName SourceName = InTable->GetOutermost()->GetFName();
1227 Объявляет — FGameplayTagSource* FoundSource = FindOrAddTagSource(SourceName, EGameplayTagSourceType::DataTable);
1229 Перебор — for (const FGameplayTagTableRow* TagRow : TagTableRows)
1231   Если (TagRow)
1233     Вызывает AddTagTableRow(*TagRow, SourceName)
```

<a id="sym-1431878"></a>

## UGameplayTagsManager::AddTagTableRow

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1238 · function

```
void UGameplayTagsManager::AddTagTableRow(const FGameplayTagTableRow & TagRow,FName SourceName,bool bIsRestrictedTag)
```

AST · строки 1238–1391

```
1240 Объявляет — TSharedPtr<FGameplayTagNode> CurNode = GameplayRootTag;
1241 Объявляет — TArray<TSharedPtr<FGameplayTagNode>, TInlineAllocator<6>> AncestorNodes;
1242 Объявляет — bool bAllowNonRestrictedChildren = true;
1244 Объявляет — const FRestrictedGameplayTagTableRow* RestrictedTagRow = static_cast<const FRestrictedGameplayTagTableRow*>(&TagRow);
1245 Если (bIsRestrictedTag && RestrictedTagRow)
1247   Записывает в bAllowNonRestrictedChildren значение RestrictedTagRow->bAllowNonRestrictedChildren
1252 Объявляет — FName OriginalTagName = TagRow.Tag;
1253 Объявляет — FNameBuilder FullTagString(OriginalTagName);
1255 Ветка препроцессора — #if WITH_EDITOR
1259   Объявляет — FText ErrorText;
1260   Объявляет — FNameBuilder FixedString;
1262   Если (!IsValidGameplayTagString(FullTagString, &ErrorText, &FixedString))
1264     Если (FixedString.Len() == 0)
1267       Вызывает UE_LOGF(LogGameplayTags, Error, "Invalid tag %ls from source %ls: %ls!", *FullTagString, *SourceName.ToString(), *ErrorText.ToString())
1268       Завершает вызов без значения
1270     Иначе
1272       Вызывает UE_LOGF(LogGameplayTags, Error, "Invalid tag %ls from source %ls: %ls! Replacing with %ls, you may need to modify InvalidTagCharacters", *FullTagString, *SourceName.ToString(), *ErrorText.ToString(), *FixedString)
1273       Вызывает FullTagString.Reset()
1274       Операция — FullTagString << FixedString
1275       Записывает в OriginalTagName значение FName(*FixedString)
1281 Операция — struct FRequiredTag { FName ShortTagName; FName FullTagName; bool bIsExplicitTag; }
1288 Объявляет — TArray<FRequiredTag, TInlineAllocator<6>> RequiredTags;
1292 Объявляет — UE::TConditionalScopeLock Lock(GameplayTagMapCritical, !bIsConstructingGameplayTagTree);
1294 Объявляет — constexpr FAsciiSet Period(".");
1298 Объявляет — const FStringView FullTagView(FullTagString);
1299 Объявляет — FStringView Remainder(FullTagView);
1300 Цикл с условием — while (!Remainder.IsEmpty())
1302   Объявляет — const FStringView CurrentFullTag = Remainder;
1304   Объявляет — const FStringView SubTag = FAsciiSet::FindSuffixWithout(Remainder, Period);
1305   Вызывает Remainder.LeftChopInline(SubTag.Len())
1308   Объявляет — const FStringView Skip = FAsciiSet::FindSuffixWith(Remainder, Period);
1309   Вызывает Remainder.LeftChopInline(Skip.Len())
1312   Если (SubTag.IsEmpty())
1314     Переходит к следующей итерации — continue;
1317   Объявляет — const bool bIsExplicitTag = CurrentFullTag.Len() == FullTagView.Len();
1318   Объявляет — const FName FullTagName = bIsExplicitTag ? OriginalTagName : FName(CurrentFullTag);
1321   Ветка препроцессора — #if !WITH_EDITOR
1322     Если (!bIsExplicitTag)
1324       Объявляет — TSharedPtr<FGameplayTagNode> *FoundNode = GameplayTagNodeMap.Find(FGameplayTag(FullTagName));
1325       Если (FoundNode && FoundNode->IsValid())
1328         Записывает в CurNode значение *FoundNode
1329         Выходит из ближайшего цикла или switch — break;
1334   Вызывает RequiredTags.Emplace( FRequiredTag { .ShortTagName = FName(SubTag), .FullTagName = FullTagName, .bIsExplicitTag = bIsExplicitTag } )
1345 Объявляет — bool bHasSeenConflict = false;
1348 Цикл с условием — while (!RequiredTags.IsEmpty())
1350   Объявляет — const FRequiredTag CurrentTag = RequiredTags.Pop();
1352   Объявляет — TArray< TSharedPtr<FGameplayTagNode> >& ChildTags = CurNode.Get()->GetChildTagNodes();
1353   Объявляет — int32 InsertionIdx = InsertTagIntoNodeArray(CurrentTag.ShortTagName, CurrentTag.FullTagName, CurNode, ChildTags, SourceName, TagRow.DevComment, CurrentTag.bIsExplicitTag, bIsRestrictedTag, bAllowNonRestrictedChildren);
1354   Записывает в CurNode значение ChildTags[InsertionIdx]
1357   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1358     Если (bIsRestrictedTag)
1360       Записывает в CurNode->bAncestorHasConflict значение bHasSeenConflict
1363       Если (CurNode->GetFirstSourceName() != SourceName && (CurNode->bIsExplicitTag && CurrentTag.bIsExplicitTag))
1366         Перебор — for (TSharedPtr<FGameplayTagNode> CurAncestorNode : AncestorNodes)
1368           Записывает в CurAncestorNode->bDescendantHasConflict значение true
1372         Записывает в CurNode->bNodeHasConflict значение true
1375         Вызывает CurNode->SourceNames.Add(SourceName)
1378         Вызывает MarkChildrenOfNodeConflict(CurNode)
1382       Если (CurNode->bNodeHasConflict)
1384         Записывает в bHasSeenConflict значение true
1387       Вызывает AncestorNodes.Add(CurNode)
```

<a id="sym-1431879"></a>

## UGameplayTagsManager::MarkChildrenOfNodeConflict

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1393 · function

```
void UGameplayTagsManager::MarkChildrenOfNodeConflict(TSharedPtr<FGameplayTagNode> CurNode)
```

AST · строки 1393–1403

```
1395 Ветка препроцессора — #if WITH_EDITORONLY_DATA
1396   Объявляет — TArray< TSharedPtr<FGameplayTagNode> >& ChildTags = CurNode.Get()->GetChildTagNodes();
1397   Перебор — for (TSharedPtr<FGameplayTagNode> ChildNode : ChildTags)
1399     Записывает в ChildNode->bAncestorHasConflict значение true
1400     Вызывает MarkChildrenOfNodeConflict(ChildNode)
```

<a id="sym-1431880"></a>

## UGameplayTagsManager::BroadcastOnGameplayTagTreeChanged

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1405 · function

```
void UGameplayTagsManager::BroadcastOnGameplayTagTreeChanged()
```

AST · строки 1405–1415

```
1407 Если (DeferBroadcastOnGameplayTagTreeChanged > 0)
1409   Записывает в bBroadcastOnGameplayTagTreeChangedWasDeferred значение true
1411 Иначе
1413   Вызывает IGameplayTagsModule::OnGameplayTagTreeChanged.Broadcast()
```

<a id="sym-1431881"></a>

## UGameplayTagsManager::HandleGameplayTagTreeChanged

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1417 · function

```
void UGameplayTagsManager::HandleGameplayTagTreeChanged(bool bRecreateTree)
```

AST · строки 1417–1457

```
1420 Если (!bIsConstructingGameplayTagTree && bDoneAddingNativeTags)
1422   Если (bRecreateTree && DeferGameplayTagTreeRebuilds > 0)
1425     Записывает в bGameplayTagTreeRebuildWasDeferred значение true
1426     Записывает в bRecreateTree значение false
1429   Если (bRecreateTree)
1431     Ветка препроцессора — #if WITH_EDITOR
1432       Если (GIsEditor)
1435         Вызывает EditorRefreshGameplayTagTree()
1436         Завершает вызов без значения
1439     Вызывает DestroyGameplayTagTree()
1440     Вызывает ConstructGameplayTagTree()
1442   Иначе
1445     Если (ShouldUseFastReplication())
1447       Вызывает InvalidateNetworkIndex()
1450     Вызывает BroadcastOnGameplayTagTreeChanged()
1453 Иначе
1453   Если (bRecreateTree)
1455     Записывает в bNeedsTreeRebuildOnDoneAddingGameplayTags значение true
```

<a id="sym-1431882"></a>

## UGameplayTagsManager::~UGameplayTagsManager

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1459 · function

```
UGameplayTagsManager::~UGameplayTagsManager()
```

AST · строки 1459–1463

```
1461 Вызывает DestroyGameplayTagTree()
1462 Записывает в SingletonManager значение nullptr
```

<a id="sym-1431883"></a>

## UGameplayTagsManager::DestroyGameplayTagTree

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1465 · function

```
void UGameplayTagsManager::DestroyGameplayTagTree()
```

AST · строки 1465–1483

```
1467 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
1469 Если (GameplayRootTag.IsValid())
1471   Вызывает GameplayRootTag->ResetNode()
1472   Вызывает GameplayRootTag.Reset()
1473   Вызывает GameplayTagNodeMap.Reset()
1475 Вызывает RestrictedGameplayTagSourceNames.Reset()
1477 Перебор — for (TPair<FString, FGameplayTagSearchPathInfo>& Pair : RegisteredSearchPaths)
1479   Записывает в Pair.Value.bWasAddedToTree значение false
1482 Вызывает ChildNodesCache.Empty(ChildNodesCache.Max())
```

<a id="sym-1431884"></a>

## UGameplayTagsManager::InsertTagIntoNodeArray

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1485 · function

```
int32 UGameplayTagsManager::InsertTagIntoNodeArray(FName Tag,FName FullTag,TSharedPtr<FGameplayTagNode> ParentNode,TArray<TSharedPtr<FGameplayTagNode>> & NodeArray,FName SourceName,const FString & DevComment,bool bIsExplicitTag,bool bIsRestrictedTag,bool bAllowNonRestrictedChildren)
```

AST · строки 1485–1574

```
1487 Объявляет — int32 FoundNodeIdx = INDEX_NONE;
1488 Объявляет — int32 WhereToInsert = INDEX_NONE;
1493 Объявляет — int32 LowerBoundIndex = Algo::LowerBoundBy(NodeArray, Tag, [](const TSharedPtr<FGameplayTagNode>& N) -> FName { return N->GetSimpleTagName(); }, [](const FName& A, const FName& B) { return A != B && UE::ComparisonUtility::CompareWithNumericSuffix(A, B) < 0; });
1497 Если (LowerBoundIndex < NodeArray.Num())
1499   Объявляет — FGameplayTagNode* CurrNode = NodeArray[LowerBoundIndex].Get();
1500   Если (CurrNode->GetSimpleTagName() == Tag)
1502     Записывает в FoundNodeIdx значение LowerBoundIndex
1503     Ветка препроцессора — #if WITH_EDITORONLY_DATA
1506       Если (bAllowNonRestrictedChildren == false || bIsExplicitTag)
1509         Если (CurrNode->bIsExplicitTag && bIsExplicitTag)
1516           Если (bIsRestrictedTag)
1521         Записывает в CurrNode->bAllowNonRestrictedChildren значение bAllowNonRestrictedChildren
1522         Записывает в CurrNode->bIsExplicitTag значение CurrNode->bIsExplicitTag || bIsExplicitTag
1526   Иначе
1529     Записывает в WhereToInsert значение LowerBoundIndex
1533 Если (FoundNodeIdx == INDEX_NONE)
1535   Если (WhereToInsert == INDEX_NONE)
1538     Записывает в WhereToInsert значение NodeArray.Num()
1542   Объявляет — TSharedPtr<FGameplayTagNode> TagNode = MakeShareable(new FGameplayTagNode(Tag, FullTag, ParentNode != GameplayRootTag ? ParentNode : nullptr, bIsExplicitTag, bIsRestrictedTag, bAllowNonRestrictedChildren));
1545   Записывает в FoundNodeIdx значение NodeArray.Insert(TagNode, WhereToInsert)
1547   Объявляет — FGameplayTag GameplayTag = TagNode->GetCompleteTag();
1550   Вызывает ensure(GameplayTag.GetTagName() == FullTag)
1555   Объявляет — UE::TConditionalScopeLock Lock(GameplayTagMapCritical, !bIsConstructingGameplayTagTree);
1556   Вызывает GameplayTagNodeMap.Add(GameplayTag, TagNode)
1559   Вызывает ChildNodesCache.Empty(ChildNodesCache.Max())
1563 Ветка препроцессора — #if WITH_EDITOR
1565   Вызывает NodeArray[FoundNodeIdx]->SourceNames.AddUnique(SourceName)
1567   Если (NodeArray[FoundNodeIdx]->DevComment.IsEmpty() && !DevComment.IsEmpty())
1569     Записывает в NodeArray[FoundNodeIdx]->DevComment значение DevComment
1573 Возвращает FoundNodeIdx
```

<a id="sym-1431885"></a>

## UGameplayTagsManager::InsertTagIntoNodeArray::__anonc8e52c7b0502

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1494 · function

```
FName UGameplayTagsManager::InsertTagIntoNodeArray::__anonc8e52c7b0502(const TSharedPtr<FGameplayTagNode>& N)
```

Лямбда AST · строки 1494–1494

```
1494 Захват лямбды — []
1494 Возвращает N->GetSimpleTagName()
```

<a id="sym-1431886"></a>

## UGameplayTagsManager::InsertTagIntoNodeArray::__anonc8e52c7b0602

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1495 · function

```
UGameplayTagsManager::InsertTagIntoNodeArray::__anonc8e52c7b0602(const FName& A, const FName& B)
```

Лямбда AST · строки 1495–1495

```
1495 Захват лямбды — []
1495 Возвращает A != B && UE::ComparisonUtility::CompareWithNumericSuffix(A, B) < 0
```

<a id="sym-1431887"></a>

## UGameplayTagsManager::PrintReplicationIndices

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1576 · function

```
void UGameplayTagsManager::PrintReplicationIndices()
```

AST · строки 1576–1592

```
1578 Вызывает VerifyNetworkIndex()
1580 Вызывает UE_LOGF(LogGameplayTags, Display, "::PrintReplicationIndices (TOTAL %d)", GameplayTagNodeMap.Num())
1582 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
1584 Перебор — for (auto It : GameplayTagNodeMap)
1586   Объявляет — FGameplayTag Tag = It.Key;
1587   Объявляет — TSharedPtr<FGameplayTagNode> Node = It.Value;
1589   Вызывает UE_LOGF(LogGameplayTags, Display, "Tag %ls NetIndex: %d", *Tag.ToString(), Node->GetNetIndex())
```

<a id="sym-1431888"></a>

## UGameplayTagsManager::PrintReplicationFrequencyReport

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1595 · function

```
void UGameplayTagsManager::PrintReplicationFrequencyReport()
```

AST · строки 1595–1696

```
1597 Вызывает VerifyNetworkIndex()
1599 Вызывает UE_LOGF(LogGameplayTags, Warning, "=================================")
1600 Вызывает UE_LOGF(LogGameplayTags, Warning, "Gameplay Tags Replication Report")
1602 Вызывает UE_LOGF(LogGameplayTags, Warning, "\nTags replicated solo:")
1603 Вызывает ReplicationCountMap_SingleTags.ValueSort(TGreater<int32>())
1604 Перебор — for (auto& It : ReplicationCountMap_SingleTags)
1606   Вызывает UE_LOGF(LogGameplayTags, Warning, "%ls - %d", *It.Key.ToString(), It.Value)
1611 Вызывает UE_LOGF(LogGameplayTags, Warning, "\nTags replicated in containers:")
1612 Вызывает ReplicationCountMap_Containers.ValueSort(TGreater<int32>())
1613 Перебор — for (auto& It : ReplicationCountMap_Containers)
1615   Вызывает UE_LOGF(LogGameplayTags, Warning, "%ls - %d", *It.Key.ToString(), It.Value)
1620 Вызывает UE_LOGF(LogGameplayTags, Warning, "\nAll Tags replicated:")
1621 Вызывает ReplicationCountMap.ValueSort(TGreater<int32>())
1622 Перебор — for (auto& It : ReplicationCountMap)
1624   Вызывает UE_LOGF(LogGameplayTags, Warning, "%ls - %d", *It.Key.ToString(), It.Value)
1627 Объявляет — TMap<int32, int32> SavingsMap;
1628 Объявляет — int32 BaselineCost = 0;
1629 Цикл — for (int32 Bits=1; Bits < NetIndexTrueBitNum; ++Bits)
1631   Объявляет — int32 TotalSavings = 0;
1632   Записывает в BaselineCost значение 0
1634   Объявляет — FGameplayTagNetIndex ExpectedNetIndex=0;
1635   Перебор — for (auto& It : ReplicationCountMap)
1637     Объявляет — int32 ExpectedCostBits = 0;
1638     Объявляет — bool FirstSeg = ExpectedNetIndex < FMath::Pow(2.f, Bits);
1639     Если (FirstSeg)
1642       Записывает в ExpectedCostBits значение Bits+1
1644     Иначе
1647       Записывает в ExpectedCostBits значение NetIndexTrueBitNum+1
1650     Объявляет — int32 Savings = (NetIndexTrueBitNum - ExpectedCostBits) * It.Value;
1651     Обновляет BaselineCost операцией += с NetIndexTrueBitNum * It.Value
1654     Операция — ExpectedNetIndex++
1655     Обновляет TotalSavings операцией += с Savings
1658   Записывает в SavingsMap.FindOrAdd(Bits) значение TotalSavings
1661 Вызывает SavingsMap.ValueSort(TGreater<int32>())
1662 Объявляет — int32 BestBits = 0;
1663 Перебор — for (auto& It : SavingsMap)
1665   Если (BestBits == 0)
1667     Записывает в BestBits значение It.Key
1670   Вызывает UE_LOGF(LogGameplayTags, Warning, "%d bits would save %d (%.2f)", It.Key, It.Value, (float)It.Value / (float)BaselineCost)
1673 Вызывает UE_LOGF(LogGameplayTags, Warning, "\nSuggested config:")
1676 Объявляет — int32 Count=0;
1677 Перебор — for (auto& It : ReplicationCountMap)
1679   Вызывает UE_LOGF(LogGameplayTags, Warning, "+CommonlyReplicatedTags=%ls", *It.Key.ToString())
1681   Если (Count == FMath::Pow(2.f, BestBits))
1684     Вызывает UE_LOGF(LogGameplayTags, Warning, "")
1687   Если (Count++ >= FMath::Pow(2.f, BestBits+1))
1689     Выходит из ближайшего цикла или switch — break;
1693 Вызывает UE_LOGF(LogGameplayTags, Warning, "NetIndexFirstBitSegment=%d", BestBits)
1695 Вызывает UE_LOGF(LogGameplayTags, Warning, "=================================")
```

<a id="sym-1431889"></a>

## UGameplayTagsManager::NotifyTagReplicated

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1698 · function

```
void UGameplayTagsManager::NotifyTagReplicated(FGameplayTag Tag,bool WasInContainer)
```

AST · строки 1698–1711

```
1700 Операция — ReplicationCountMap.FindOrAdd(Tag)++
1702 Если (WasInContainer)
1704   Операция — ReplicationCountMap_Containers.FindOrAdd(Tag)++
1706 Иначе
1708   Операция — ReplicationCountMap_SingleTags.FindOrAdd(Tag)++
```

<a id="sym-1431890"></a>

## RecursiveRootTagSearch

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1716 · function

```
void RecursiveRootTagSearch(const FString & InFilterString,const TArray<TSharedPtr<FGameplayTagNode>> & GameplayRootTags,TArray<TSharedPtr<FGameplayTagNode>> & OutTagArray)
```

AST · строки 1716–1742

```
1718 Объявляет — FString CurrentFilter, RestOfFilter;
1719 Если (!InFilterString.Split(TEXT("."), &CurrentFilter, &RestOfFilter))
1721   Записывает в CurrentFilter значение InFilterString
1724 Цикл — for (int32 iTag = 0; iTag < GameplayRootTags.Num(); ++iTag)
1726   Объявляет — FString RootTagName = GameplayRootTags[iTag].Get()->GetSimpleTagName().ToString();
1728   Если (RootTagName == CurrentFilter)
1730     Если (RestOfFilter.IsEmpty())
1733       Вызывает OutTagArray.Add(GameplayRootTags[iTag])
1735     Иначе
1738       Вызывает RecursiveRootTagSearch(RestOfFilter, GameplayRootTags[iTag]->GetChildTagNodes(), OutTagArray)
```

<a id="sym-1431891"></a>

## UGameplayTagsManager::GetFilteredGameplayRootTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1744 · function

```
void UGameplayTagsManager::GetFilteredGameplayRootTags(const FString & InFilterString,TArray<TSharedPtr<FGameplayTagNode>> & OutTagArray) const
```

AST · строки 1744–1791

```
1746 Объявляет — TArray<FString> PreRemappedFilters;
1747 Объявляет — TArray<FString> Filters;
1748 Объявляет — TArray<TSharedPtr<FGameplayTagNode>>& GameplayRootTags = GameplayRootTag->GetChildTagNodes();
1750 Вызывает OutTagArray.Empty()
1751 Если ( InFilterString.ParseIntoArray( PreRemappedFilters, TEXT( "," ), true ) > 0 )
1753   Объявляет — const UGameplayTagsSettings* CDO = GetDefault<UGameplayTagsSettings>();
1754   Перебор — for (FString& Str : PreRemappedFilters)
1756     Объявляет — bool Remapped = false;
1757     Перебор — for (const FGameplayTagCategoryRemap& RemapInfo : CDO->CategoryRemapping)
1759       Если (RemapInfo.BaseCategory == Str)
1761         Записывает в Remapped значение true
1762         Вызывает Filters.Append(RemapInfo.RemapCategories)
1765     Если (Remapped == false)
1767       Вызывает Filters.Add(Str)
1772   Цикл — for (int32 iFilter = 0; iFilter < Filters.Num(); ++iFilter)
1774     Вызывает RecursiveRootTagSearch(Filters[iFilter], GameplayRootTags, OutTagArray)
1777   Если (OutTagArray.Num() == 0)
1782     Записывает в OutTagArray значение GameplayRootTags
1786 Иначе
1789   Записывает в OutTagArray значение GameplayRootTags
```

<a id="sym-1431892"></a>

## UGameplayTagsManager::GetCategoriesMetaFromPropertyHandle

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1793 · function

```
FString UGameplayTagsManager::GetCategoriesMetaFromPropertyHandle(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 1793–1804

```
1796 Объявляет — FString DelegateOverrideString;
1797 Вызывает OnGetCategoriesMetaFromPropertyHandle.Broadcast(PropertyHandle, DelegateOverrideString)
1798 Если (DelegateOverrideString.IsEmpty() == false)
1800   Возвращает DelegateOverrideString
1803 Возвращает StaticGetCategoriesMetaFromPropertyHandle(PropertyHandle)
```

<a id="sym-1431893"></a>

## UGameplayTagsManager::StaticGetCategoriesMetaFromPropertyHandle

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1806 · function

```
FString UGameplayTagsManager::StaticGetCategoriesMetaFromPropertyHandle(TSharedPtr<class IPropertyHandle> PropertyHandle)
```

AST · строки 1806–1874

```
1808 Объявляет — FString Categories;
1810 Цикл с условием — while(PropertyHandle.IsValid())
1812   Если (FProperty* Property = PropertyHandle->GetProperty())
1818     Записывает в Categories значение GetCategoriesMetaFromField(Property)
1819     Если (!Categories.IsEmpty())
1821       Выходит из ближайшего цикла или switch — break;
1828     Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
1830       Записывает в Categories значение GetCategoriesMetaFromField<UScriptStruct>(StructProperty->Struct)
1831       Если (!Categories.IsEmpty())
1833         Выходит из ближайшего цикла или switch — break;
1838     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
1840       Записывает в Categories значение GetCategoriesMetaFromField(ArrayProperty->Inner)
1841       Если (!Categories.IsEmpty())
1843         Выходит из ближайшего цикла или switch — break;
1848     Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
1850       Записывает в Categories значение GetCategoriesMetaFromField(MapProperty->KeyProp)
1851       Если (!Categories.IsEmpty())
1853         Выходит из ближайшего цикла или switch — break;
1858   Объявляет — TSharedPtr<IPropertyHandle> ParentHandle = PropertyHandle->GetParentHandle();
1860   Если (ParentHandle.IsValid())
1864     Если (PropertyHandle->GetOuterBaseClass() != ParentHandle->GetOuterBaseClass())
1866       Выходит из ближайшего цикла или switch — break;
1870   Записывает в PropertyHandle значение ParentHandle
1873 Возвращает Categories
```

<a id="sym-1431894"></a>

## UGameplayTagsManager::GetCategoriesMetaFromFunction

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1876 · function

```
FString UGameplayTagsManager::GetCategoriesMetaFromFunction(const UFunction * ThisFunction,FName ParamName)
```

AST · строки 1876–1899

```
1878 Объявляет — FString FilterString;
1879 Если (ThisFunction)
1882   Если (!ParamName.IsNone())
1884     Объявляет — FProperty* ParamProp = FindFProperty<FProperty>(ThisFunction, ParamName);
1885     Если (ParamProp)
1887       Записывает в FilterString значение GetCategoriesMetaFromField(ParamProp)
1892   Если (FilterString.IsEmpty())
1894     Записывает в FilterString значение GetCategoriesMetaFromField(ThisFunction)
1898 Возвращает FilterString
```

<a id="sym-1431895"></a>

## UGameplayTagsManager::GetAllTagsFromSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1901 · function

```
void UGameplayTagsManager::GetAllTagsFromSource(FName TagSource,TArray<TSharedPtr<FGameplayTagNode>> & OutTagArray) const
```

AST · строки 1901–1912

```
1903 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
1905 Перебор — for (const TPair<FGameplayTag, TSharedPtr<FGameplayTagNode>>& NodePair : GameplayTagNodeMap)
1907   Если (NodePair.Value->SourceNames.Contains(TagSource))
1909     Вызывает OutTagArray.Add(NodePair.Value)
```

<a id="sym-1431896"></a>

## UGameplayTagsManager::IsDictionaryTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1914 · function

```
bool UGameplayTagsManager::IsDictionaryTag(FName TagName) const
```

AST · строки 1914–1923

```
1916 Объявляет — TSharedPtr<FGameplayTagNode> Node = FindTagNode(TagName);
1917 Если (Node.IsValid() && Node->bIsExplicitTag)
1919   Возвращает true
1922 Возвращает false
```

<a id="sym-1431897"></a>

## UGameplayTagsManager::GetTagEditorData

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1925 · function

```
bool UGameplayTagsManager::GetTagEditorData(FName TagName,FString & OutComment,FName & OutFirstTagSource,bool & bOutIsTagExplicit,bool & bOutIsRestrictedTag,bool & bOutAllowNonRestrictedChildren) const
```

AST · строки 1925–1938

```
1927 Объявляет — TSharedPtr<FGameplayTagNode> Node = FindTagNode(TagName);
1928 Если (Node.IsValid())
1930   Записывает в OutComment значение Node->DevComment
1931   Записывает в OutFirstTagSource значение Node->GetFirstSourceName()
1932   Записывает в bOutIsTagExplicit значение Node->bIsExplicitTag
1933   Записывает в bOutIsRestrictedTag значение Node->bIsRestrictedTag
1934   Записывает в bOutAllowNonRestrictedChildren значение Node->bAllowNonRestrictedChildren
1935   Возвращает true
1937 Возвращает false
```

<a id="sym-1431898"></a>

## UGameplayTagsManager::GetTagEditorData

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1940 · function

```
bool UGameplayTagsManager::GetTagEditorData(FName TagName,FString & OutComment,TArray<FName> & OutTagSources,bool & bOutIsTagExplicit,bool & bOutIsRestrictedTag,bool & bOutAllowNonRestrictedChildren) const
```

AST · строки 1940–1953

```
1942 Объявляет — TSharedPtr<FGameplayTagNode> Node = FindTagNode(TagName);
1943 Если (Node.IsValid())
1945   Записывает в OutComment значение Node->DevComment
1946   Записывает в OutTagSources значение Node->GetAllSourceNames()
1947   Записывает в bOutIsTagExplicit значение Node->bIsExplicitTag
1948   Записывает в bOutIsRestrictedTag значение Node->bIsRestrictedTag
1949   Записывает в bOutAllowNonRestrictedChildren значение Node->bAllowNonRestrictedChildren
1950   Возвращает true
1952 Возвращает false
```

<a id="sym-1431899"></a>

## UGameplayTagsManager::EditorRefreshGameplayTagTree

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1957 · function

```
void UGameplayTagsManager::EditorRefreshGameplayTagTree()
```

AST с фрагментами · строки 1957–1980

```
1959 Если (DeferGameplayTagTreeRebuilds > 0)
1962   Записывает в bGameplayTagTreeRebuildWasDeferred значение true
1964   Завершает вызов без значения
1967 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameplayTagsManager::EditorRefreshGameplayTagTree)
1970 Перебор — for (TPair<FString, FGameplayTagSearchPathInfo>& Pair : RegisteredSearchPaths)
1972   Записывает в Pair.Value.bWasSearched значение false
1975 Вызывает DestroyGameplayTagTree()
1976 Вызывает LoadGameplayTagTables(false)
1977 Вызывает ConstructGameplayTagTree()
1979 Вызывает OnEditorRefreshGameplayTagTree.Broadcast()
```

<a id="sym-1431900"></a>

## UGameplayTagsManager::SuspendEditorRefreshGameplayTagTree

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1982 · function

```
void UGameplayTagsManager::SuspendEditorRefreshGameplayTagTree(FGuid SuspendToken)
```

Передаёт управление PushDeferGameplayTagTreeRebuilds без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1982–1985

```
1984 Вызывает PushDeferGameplayTagTreeRebuilds()
```

<a id="sym-1431901"></a>

## UGameplayTagsManager::ResumeEditorRefreshGameplayTagTree

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1987 · function

```
void UGameplayTagsManager::ResumeEditorRefreshGameplayTagTree(FGuid SuspendToken)
```

Передаёт управление PopDeferGameplayTagTreeRebuilds без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1987–1990

```
1989 Вызывает PopDeferGameplayTagTreeRebuilds()
```

<a id="sym-1431902"></a>

## UGameplayTagsManager::RequestGameplayTagChildrenInDictionary

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 1994 · function

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagChildrenInDictionary(const FGameplayTag & GameplayTag) const
```

AST · строки 1994–2005

```
1997 Объявляет — FGameplayTagContainer TagContainer;
1999 Объявляет — TSharedPtr<FGameplayTagNode> GameplayTagNode = FindTagNode(GameplayTag);
2000 Если (GameplayTagNode.IsValid())
2002   Вызывает AddChildrenTags(TagContainer, GameplayTagNode, true, true)
2004 Возвращает TagContainer
```

<a id="sym-1431903"></a>

## UGameplayTagsManager::RequestGameplayTagDirectDescendantsInDictionary

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2008 · function

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagDirectDescendantsInDictionary(const FGameplayTag & GameplayTag,EGameplayTagSelectionType SelectionType) const
```

AST · строки 2008–2046

```
2010 Объявляет — bool bIncludeRestrictedTags = (SelectionType == EGameplayTagSelectionType::RestrictedOnly || SelectionType == EGameplayTagSelectionType::All);
2011 Объявляет — bool bIncludeNonRestrictedTags = (SelectionType == EGameplayTagSelectionType::NonRestrictedOnly || SelectionType == EGameplayTagSelectionType::All);
2014 Объявляет — FGameplayTagContainer TagContainer;
2016 Объявляет — TSharedPtr<FGameplayTagNode> GameplayTagNode = FindTagNode(GameplayTag);
2017 Если (GameplayTagNode.IsValid())
2019   Объявляет — TArray< TSharedPtr<FGameplayTagNode> >& ChildrenNodes = GameplayTagNode->GetChildTagNodes();
2020   Объявляет — int32 CurrArraySize = ChildrenNodes.Num();
2021   Цикл — for (int32 Idx = 0; Idx < CurrArraySize; ++Idx)
2023     Объявляет — TSharedPtr<FGameplayTagNode> ChildNode = ChildrenNodes[Idx];
2024     Если (ChildNode.IsValid())
2027       Если (ChildNode->GetFirstSourceName() == NAME_None)
2029         Объявляет — TArray< TSharedPtr<FGameplayTagNode> >& GrandChildrenNodes = ChildNode->GetChildTagNodes();
2030         Вызывает ChildrenNodes.Append(GrandChildrenNodes)
2031         Записывает в CurrArraySize значение ChildrenNodes.Num()
2033       Иначе
2036         Если ((ChildNode->bIsRestrictedTag && bIncludeRestrictedTags) || (!ChildNode->bIsRestrictedTag && bIncludeNonRestrictedTags))
2039           Вызывает TagContainer.AddTag(ChildNode->GetCompleteTag())
2045 Возвращает TagContainer
```

<a id="sym-1431904"></a>

## UGameplayTagsManager::NotifyGameplayTagDoubleClickedEditor

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2049 · function

```
void UGameplayTagsManager::NotifyGameplayTagDoubleClickedEditor(FString TagName)
```

AST · строки 2049–2058

```
2051 Объявляет — FGameplayTag Tag = RequestGameplayTag(FName(*TagName), false);
2052 Если (Tag.IsValid())
2054   Объявляет — FSimpleMulticastDelegate Delegate;
2055   Вызывает OnGatherGameplayTagDoubleClickedEditor.Broadcast(Tag, Delegate)
2056   Вызывает Delegate.Broadcast()
```

<a id="sym-1431905"></a>

## UGameplayTagsManager::ShowGameplayTagAsHyperLinkEditor

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2060 · function

```
bool UGameplayTagsManager::ShowGameplayTagAsHyperLinkEditor(FString TagName)
```

AST · строки 2060–2070

```
2062 Объявляет — FGameplayTag Tag = RequestGameplayTag(FName(*TagName), false);
2063 Если (Tag.IsValid())
2065   Объявляет — FSimpleMulticastDelegate Delegate;
2066   Вызывает OnGatherGameplayTagDoubleClickedEditor.Broadcast(Tag, Delegate)
2067   Возвращает Delegate.IsBound()
2069 Возвращает false
```

<a id="sym-1431906"></a>

## UGameplayTagsManagerIncrementalCookFunctions::Validate

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2075 · function

```
void UGameplayTagsManagerIncrementalCookFunctions::Validate(FCbFieldViewIterator Args,UE::Cook::FCookDependencyContext & Context)
```

AST · строки 2075–2079

```
2077 Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
2078 Вызывает Manager.ValidateGameplayTagCookDependencies(Args, Context)
```

<a id="sym-1431907"></a>

## UE_COOK_DEPENDENCY_FUNCTION

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2082 · prototype

```
UE_COOK_DEPENDENCY_FUNCTION(GameplayTagDependency,UGameplayTagsManagerIncrementalCookFunctions::Validate)
```

[Одноимённые определения макроса](macros.md#macro-1910)

<a id="sym-1431908"></a>

## UGameplayTagsManager::CreateCookDependency

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2084 · function

```
UE::Cook::FCookDependency UGameplayTagsManager::CreateCookDependency(const FGameplayTag & Tag) const
```

AST · строки 2084–2093

```
2086 Объявляет — GameplayTagUtil::FGameplayTagCookDependency Dependencies = CreateGameplayTagCookDependency(Tag);
2088 Объявляет — FCbWriter Writer;
2089 Вызывает Dependencies.Save(Writer)
2090 Объявляет — FCbFieldIterator Fields = Writer.Save();
2092 Возвращает UE::Cook::FCookDependency::Function(UE_COOK_DEPENDENCY_FUNCTION_CALL(GameplayTagDependency), MoveTemp(Fields))
```

<a id="sym-1431909"></a>

## UGameplayTagsManager::AppendDependencyHash

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2095 · function

```
void UGameplayTagsManager::AppendDependencyHash(const FName & TagName,FBlake3 & OutHasher) const
```

AST · строки 2095–2100

```
2097 Объявляет — FGameplayTag Tag(TagName);
2098 Объявляет — GameplayTagUtil::FGameplayTagCookDependency Dependencies = CreateGameplayTagCookDependency(Tag);
2099 Вызывает Dependencies.Hash(OutHasher)
```

<a id="sym-1431910"></a>

## UGameplayTagsManager::CreateGameplayTagCookDependency

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2102 · function

```
GameplayTagUtil::FGameplayTagCookDependency UGameplayTagsManager::CreateGameplayTagCookDependency(const FGameplayTag & Tag) const
```

AST · строки 2102–2119

```
2104 Объявляет — GameplayTagUtil::FGameplayTagCookDependency Dependencies;
2106 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2109 Объявляет — bool bRedirectorFound = FGameplayTagRedirectors::Get().FindRedirectorsFromTargetTagName(Tag.GetTagName(), Dependencies.SourceTagNames);
2112 Объявляет — const TSharedPtr<FGameplayTagNode>* Node = GameplayTagNodeMap.Find(Tag);
2113 Записывает в Dependencies.bTagExists значение (Node && Node->IsValid()) ? true : false
2115 Записывает в Dependencies.TagName значение Tag.GetTagName()
2118 Возвращает Dependencies
```

<a id="sym-1431911"></a>

## UGameplayTagsManager::ValidateGameplayTagCookDependencies

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2121 · function

```
void UGameplayTagsManager::ValidateGameplayTagCookDependencies(const FCbFieldViewIterator & Args,UE::Cook::FCookDependencyContext & Context) const
```

AST · строки 2121–2190

```
2123 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2125 Объявляет — FCbFieldViewIterator ArgsField(Args);
2126 Объявляет — GameplayTagUtil::FGameplayTagCookDependency Dependency;
2127 Объявляет — bool bSuccess = Dependency.Load(ArgsField);
2128 Если (!bSuccess)
2130   Вызывает Context.LogInvalidated(FString::Printf(TEXT("Failed to load the parameters.")))
2131   Завершает вызов без значения
2134 Объявляет — const FGameplayTag Tag(Dependency.TagName);
2135 Объявляет — const TSharedPtr<FGameplayTagNode>* Node = GameplayTagNodeMap.Find(Tag);
2136 Объявляет — bool bTagExists = (Node && Node->IsValid()) ? true : false;
2137 Если (bTagExists != Dependency.bTagExists)
2139   Если (bTagExists)
2141     Вызывает Context.LogInvalidated(FString::Printf(TEXT("Tag %s was missing but does exist now."), *Dependency.TagName.ToString()))
2143   Иначе
2145     Вызывает Context.LogInvalidated(FString::Printf(TEXT("Tag %s used to exist but is now missing."), *Dependency.TagName.ToString()))
2148   Завершает вызов без значения
2151 Если (Dependency.SourceTagNames.IsEmpty())
2154   Объявляет — FGameplayTag TargetTag;
2155   Объявляет — bool bRedirectorFound = FGameplayTagRedirectors::Get().RedirectTag(Dependency.TagName, TargetTag);
2156   Если (bRedirectorFound)
2158     Вызывает Context.LogInvalidated(FString::Printf(TEXT("New redirection for tag %s. Target tag is %s."), *Dependency.TagName.ToString(), *TargetTag.GetTagName().ToString()))
2161     Завершает вызов без значения
2164 Иначе
2169   Перебор — for (const FName& SourceTagName : Dependency.SourceTagNames)
2171     Объявляет — FGameplayTag TargetTag;
2172     Объявляет — bool bRedirectorFound = FGameplayTagRedirectors::Get().RedirectTag(SourceTagName, TargetTag);
2173     Если (!bRedirectorFound)
2175       Вызывает Context.LogInvalidated(FString::Printf(TEXT("Tag %s used to be redirected to %s but the redirection can't be found anymore."), *SourceTagName.ToString(), *Dependency.TagName.ToString()))
2177       Завершает вызов без значения
2180     Объявляет — FName TargetTagName = TargetTag.GetTagName();
2181     Если (TargetTagName != Dependency.TagName)
2183       Вызывает Context.LogInvalidated(FString::Printf(TEXT("Tag %s redirection was modified. It used to be redirected to %s and is now redirected to %s."), *SourceTagName.ToString(), *Dependency.TagName.ToString(), *TargetTagName.ToString()))
2186       Завершает вызов без значения
```

<a id="sym-1431912"></a>

## FGameplayTagNode::Hash

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2192 · function

```
void FGameplayTagNode::Hash(FBlake3 & Hasher)
```

AST · строки 2192–2227

```
2194 Объявляет — FNameBuilder Builder;
2195 Операция — Builder << Tag
2196 Перебор — for (TCHAR& C : Builder)
2198   Записывает в C значение FChar::ToLower(C)
2200 Вызывает Hasher.Update(*Builder, Builder.Len() * sizeof(**Builder))
2201 Объявляет — TArray<FName> SortedNames = SourceNames;
2202 Вызывает Algo::Sort(SortedNames, FNameLexicalLess())
2203 Перебор — for (FName SourceName : SortedNames)
2205   Вызывает Builder.Reset()
2206   Операция — Builder << SourceName
2207   Перебор — for (TCHAR& C : Builder)
2209     Записывает в C значение FChar::ToLower(C)
2211   Вызывает Hasher.Update(*Builder, Builder.Len() * sizeof(**Builder))
2213 Вызывает Hasher.Update(*DevComment, DevComment.Len() * sizeof(**DevComment))
2215 Объявляет — uint8 Flags = 0;
2216 Объявляет — int32 BitCount = 0;
2217 Обновляет Flags операцией |= с (bIsRestrictedTag ? 1 : 0) << BitCount++
2218 Обновляет Flags операцией |= с (bAllowNonRestrictedChildren ? 1 : 0) << BitCount++
2219 Обновляет Flags операцией |= с (bIsExplicitTag ? 1 : 0) << BitCount++
2225 Вызывает check(BitCount <= sizeof(Flags) * 8)
2226 Вызывает Hasher.Update(&Flags, sizeof(Flags))
```

<a id="sym-1431913"></a>

## UGameplayTagsManager::FindTagSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2230 · function

```
const FGameplayTagSource * UGameplayTagsManager::FindTagSource(FName TagSourceName) const
```

Возвращает результат TagSources.Find с аргументами TagSourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2230–2233

```
2232 Возвращает TagSources.Find(TagSourceName)
```

<a id="sym-1431914"></a>

## UGameplayTagsManager::FindTagSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2235 · function

```
FGameplayTagSource * UGameplayTagsManager::FindTagSource(FName TagSourceName)
```

Возвращает результат TagSources.Find с аргументами TagSourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2235–2238

```
2237 Возвращает TagSources.Find(TagSourceName)
```

<a id="sym-1431915"></a>

## UGameplayTagsManager::FindTagsWithSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2240 · function

```
void UGameplayTagsManager::FindTagsWithSource(FStringView PackageNameOrPath,TArray<FGameplayTag> & OutTags) const
```

AST · строки 2240–2280

```
2242 Перебор — for (const auto& TagSourceEntry : TagSources)
2244   Объявляет — const FGameplayTagSource& Source = TagSourceEntry.Value;
2246   Объявляет — FString SourcePackagePath;
2247   Выбор ветви — switch (Source.SourceType)
2249     Ветка EGameplayTagSourceType::TagList
2250       Если (Source.SourceTagList)
2252         Объявляет — const FString ContentFilePath = FPaths::GetPath(Source.SourceTagList->ConfigFileName) / TEXT("../../Content/");
2253         Объявляет — FString RootContentPath;
2254         Если (FPackageName::TryConvertFilenameToLongPackageName(ContentFilePath, RootContentPath))
2256           Записывает в SourcePackagePath значение *RootContentPath
2259       Выходит из ближайшего цикла или switch — break;
2260     Ветка EGameplayTagSourceType::DataTable
2261       Записывает в SourcePackagePath значение Source.SourceName.ToString()
2262       Выходит из ближайшего цикла или switch — break;
2263     Ветка EGameplayTagSourceType::Native
2264       Записывает в SourcePackagePath значение Source.SourceName.ToString()
2265     Ветка default
2266       Выходит из ближайшего цикла или switch — break;
2269   Если (SourcePackagePath.StartsWith(PackageNameOrPath))
2271     Если (Source.SourceTagList)
2273       Перебор — for (const FGameplayTagTableRow& Row : Source.SourceTagList->GameplayTagList)
2275         Вызывает OutTags.Add(FGameplayTag(Row.Tag))
```

<a id="sym-1431916"></a>

## UGameplayTagsManager::FindTagSourcesWithType

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2282 · function

```
void UGameplayTagsManager::FindTagSourcesWithType(EGameplayTagSourceType TagSourceType,TArray<const FGameplayTagSource * > & OutArray) const
```

AST · строки 2282–2291

```
2284 Цикл — for (auto TagSourceIt = TagSources.CreateConstIterator(); TagSourceIt; ++TagSourceIt)
2286   Если (TagSourceIt.Value().SourceType == TagSourceType)
2288     Вызывает OutArray.Add(&TagSourceIt.Value())
```

<a id="sym-1431917"></a>

## UGameplayTagsManager::FindOrAddTagSource

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2293 · function

```
FGameplayTagSource * UGameplayTagsManager::FindOrAddTagSource(FName TagSourceName,EGameplayTagSourceType SourceType,const FString & RootDirToUse)
```

AST · строки 2293–2356

```
2295 Объявляет — FGameplayTagSource* FoundSource = FindTagSource(TagSourceName);
2296 Если (FoundSource)
2298   Если (SourceType == FoundSource->SourceType)
2300     Возвращает FoundSource
2303   Возвращает nullptr
2308 Объявляет — FGameplayTagSource* NewSource = &TagSources.Add(TagSourceName, FGameplayTagSource(TagSourceName, SourceType));
2310 Если (SourceType == EGameplayTagSourceType::Native)
2312   Записывает в NewSource->SourceTagList значение NewObject<UGameplayTagsList>(this, TagSourceName, RF_Transient)
2314 Иначе
2314   Если (SourceType == EGameplayTagSourceType::DefaultTagList)
2316     Записывает в NewSource->SourceTagList значение GetMutableDefault<UGameplayTagsSettings>()
2318   Иначе
2318     Если (SourceType == EGameplayTagSourceType::TagList)
2320       Записывает в NewSource->SourceTagList значение NewObject<UGameplayTagsList>(this, TagSourceName, RF_Transient)
2321       Если (RootDirToUse.IsEmpty())
2323         Записывает в NewSource->SourceTagList->ConfigFileName значение FString::Printf(TEXT("%sTags/%s"), *FPaths::SourceConfigDir(), *TagSourceName.ToString())
2325       Иначе
2328         Записывает в NewSource->SourceTagList->ConfigFileName значение RootDirToUse / *TagSourceName.ToString()
2329         Вызывает RegisteredSearchPaths.FindOrAdd(RootDirToUse)
2331       Если (GUObjectArray.IsDisregardForGC(this))
2333         Вызывает NewSource->SourceTagList->AddToRoot()
2336     Иначе
2336       Если (SourceType == EGameplayTagSourceType::RestrictedTagList)
2338         Записывает в NewSource->SourceRestrictedTagList значение NewObject<URestrictedGameplayTagsList>(this, TagSourceName, RF_Transient)
2339         Если (RootDirToUse.IsEmpty())
2341           Записывает в NewSource->SourceRestrictedTagList->ConfigFileName значение FString::Printf(TEXT("%sTags/%s"), *FPaths::SourceConfigDir(), *TagSourceName.ToString())
2343         Иначе
2346           Записывает в NewSource->SourceRestrictedTagList->ConfigFileName значение RootDirToUse / *TagSourceName.ToString()
2347           Вызывает RegisteredSearchPaths.FindOrAdd(RootDirToUse)
2349         Если (GUObjectArray.IsDisregardForGC(this))
2351           Вызывает NewSource->SourceRestrictedTagList->AddToRoot()
2355 Возвращает NewSource
```

<a id="sym-1431918"></a>

## UGameplayTagsManager::RequestGameplayTagContainer

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2360 · function

```
void UGameplayTagsManager::RequestGameplayTagContainer(const TArray<FString> & TagStrings,FGameplayTagContainer & OutTagsContainer,bool bErrorIfNotFound) const
```

AST · строки 2360–2370

```
2362 Перебор — for (const FString& CurrentTagString : TagStrings)
2364   Объявляет — FGameplayTag RequestedTag = RequestGameplayTag(FName(*(CurrentTagString.TrimStartAndEnd())), bErrorIfNotFound);
2365   Если (RequestedTag.IsValid())
2367     Вызывает OutTagsContainer.AddTag(RequestedTag)
```

<a id="sym-1431919"></a>

## UGameplayTagsManager::RequestGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2372 · function

```
FGameplayTag UGameplayTagsManager::RequestGameplayTag(FName TagName,bool ErrorIfNotFound) const
```

AST · строки 2372–2427

```
2374 Вызывает SCOPE_CYCLE_COUNTER(STAT_UGameplayTagsManager_RequestGameplayTag)
2378 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2382 Объявляет — FGameplayTag RedirectedTag;
2383 Если (FGameplayTagRedirectors::Get().RedirectTag(TagName, RedirectedTag))
2386   Если (GameplayTagNodeMap.Contains(RedirectedTag))
2388     Возвращает RedirectedTag
2392   Если (ErrorIfNotFound)
2394     Объявляет — static TSet<FName> MissingRedirectedTagNames;
2395     Если (!MissingRedirectedTagNames.Contains(TagName))
2397       Объявляет — const FString RedirectedToName = RedirectedTag.GetTagName().ToString();
2398       Вызывает ensureAlwaysMsgf(false, TEXT("Requested Gameplay Tag %s was redirected to %s but %s was not found. Fix or remove the redirect from config."), *TagName.ToString(), *RedirectedToName, *RedirectedToName)
2399       Вызывает MissingRedirectedTagNames.Add(TagName)
2405   Возвращает FGameplayTag()
2409 Объявляет — const FGameplayTag PossibleTag(TagName);
2410 Если (GameplayTagNodeMap.Contains(PossibleTag))
2412   Возвращает PossibleTag
2416 Если (ErrorIfNotFound)
2418   Объявляет — static TSet<FName> MissingTagName;
2419   Если (!MissingTagName.Contains(TagName))
2421     Вызывает ensureAlwaysMsgf(false, TEXT("Requested Gameplay Tag %s was not found, tags must be loaded from config or registered as a native tag"), *TagName.ToString())
2422     Вызывает MissingTagName.Add(TagName)
2426 Возвращает FGameplayTag()
```

<a id="sym-1431920"></a>

## UE::GameplayTags::Private::IsValidGameplayTagString

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2433 · function

```
bool UE::GameplayTags::Private::IsValidGameplayTagString(const FStringView & TagString,FText * OutError,FixedStringType * OutFixedString,const FString & InvalidTagCharacters)
```

AST · строки 2433–2552

```
2435 Объявляет — bool bIsValid = true;
2436 Объявляет — FStringView FixedString = TagString;
2437 Объявляет — TArray<FText> Errors;
2439 Если (FixedString.IsEmpty())
2441   Вызывает Errors.Add(LOCTEXT("EmptyStringError", "Tag may not be empty"))
2442   Записывает в bIsValid значение false
2445 Объявляет — constexpr FAsciiSet Period(".");
2446 Объявляет — constexpr FAsciiSet Space(" ");
2447 Объявляет — constexpr FAsciiSet TrimSet = Period | Space;
2449 Если (const FStringView Trimmed = FAsciiSet::TrimPrefixWith(FixedString, TrimSet); Trimmed.Len() != FixedString.Len())
2451   Если (OutError)
2453     Объявляет — const FStringView Removed = FixedString.LeftChop(Trimmed.Len());
2454     Если (FAsciiSet::HasAny(Removed, Period))
2456       Вызывает Errors.Add(LOCTEXT("StartWithPeriod", "Tag may not begin with a period ('.')"))
2458     Если (FAsciiSet::HasAny(Removed, Space))
2460       Вызывает Errors.Add(LOCTEXT("StartWithSpace", "Tag may not begin with a space"))
2463   Записывает в bIsValid значение false
2464   Записывает в FixedString значение Trimmed
2467 Если (const FStringView Trimmed = FAsciiSet::TrimSuffixWith(FixedString, TrimSet); Trimmed.Len() != FixedString.Len())
2469   Если (OutError)
2471     Объявляет — const FStringView Removed = FixedString.RightChop(Trimmed.Len());
2472     Если (FAsciiSet::HasAny(Removed, Period))
2474       Вызывает Errors.Add(LOCTEXT("EndWithPeriod", "Tag may not end with a period ('.')"))
2476     Если (FAsciiSet::HasAny(Removed, Space))
2478       Вызывает Errors.Add(LOCTEXT("EndWithSpace", "Tag may not end with a space"))
2481   Записывает в bIsValid значение false
2482   Записывает в FixedString значение Trimmed
2506 Объявляет — FText ErrorText;
2507 Объявляет — const FText TagContext = LOCTEXT("GameplayTagContext", "Tag");
2508 Если (!FName::IsValidXName(FixedString, InvalidTagCharacters, OutError ? &ErrorText : nullptr, &TagContext))
2510   Если (OutError)
2512     Вызывает Errors.Add(MoveTemp(ErrorText))
2514   Если (OutFixedString)
2516     Вызывает OutFixedString->Reset()
2517     Вызывает OutFixedString->Reserve(FixedString.Len())
2518     Перебор — for (const TCHAR& Char : FixedString)
2520       Объявляет — int32 CharIndex;
2521       Если (InvalidTagCharacters.FindChar(Char, CharIndex))
2523         Обновляет *OutFixedString операцией += с TEXT('_')
2525       Иначе
2527         Обновляет *OutFixedString операцией += с Char
2531   Записывает в bIsValid значение false
2533 Иначе
2533   Если (OutFixedString)
2535     Вызывает OutFixedString->Reset()
2536     Обновляет *OutFixedString операцией += с FixedString
2539 Если (OutError)
2541   Если (!Errors.IsEmpty())
2543     Записывает в *OutError значение FText::Join(LOCTEXT("ErrorDelimiter", ", "), Errors)
2545   Иначе
2547     Записывает в *OutError значение FText()
2551 Возвращает bIsValid
```

<a id="sym-1431921"></a>

## UGameplayTagsManager::IsValidGameplayTagString

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2556 · function

```
bool UGameplayTagsManager::IsValidGameplayTagString(const TCHAR * TagString,FText * OutError,FString * OutFixedString)
```

AST · строки 2556–2559

```
2558 Возвращает UE::GameplayTags::Private::IsValidGameplayTagString(FStringView(TagString), OutError, OutFixedString, InvalidTagCharacters)
```

<a id="sym-1431922"></a>

## UGameplayTagsManager::IsValidGameplayTagString

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2561 · function

```
bool UGameplayTagsManager::IsValidGameplayTagString(const FString & TagString,FText * OutError,FString * OutFixedString)
```

AST · строки 2561–2564

```
2563 Возвращает UE::GameplayTags::Private::IsValidGameplayTagString(FStringView(TagString), OutError, OutFixedString, InvalidTagCharacters)
```

<a id="sym-1431923"></a>

## UGameplayTagsManager::IsValidGameplayTagString

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2566 · function

```
bool UGameplayTagsManager::IsValidGameplayTagString(const FStringView & TagString,FText * OutError,FStringBuilderBase * OutFixedString)
```

AST · строки 2566–2569

```
2568 Возвращает UE::GameplayTags::Private::IsValidGameplayTagString(FStringView(TagString), OutError, OutFixedString, InvalidTagCharacters)
```

<a id="sym-1431924"></a>

## UGameplayTagsManager::FindGameplayTagFromPartialString_Slow

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2571 · function

```
FGameplayTag UGameplayTagsManager::FindGameplayTagFromPartialString_Slow(FString PartialString) const
```

AST · строки 2571–2604

```
2575 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2578 Объявляет — FGameplayTag PossibleTag(*PartialString);
2579 Если (GameplayTagNodeMap.Contains(PossibleTag))
2581   Возвращает PossibleTag
2585 Объявляет — FGameplayTag FoundTag;
2586 Объявляет — FGameplayTagContainer AllTags;
2587 Вызывает RequestAllGameplayTags(AllTags, false)
2589 Объявляет — int32 BestMatchLength = MAX_int32;
2590 Перебор — for (FGameplayTag MatchTag : AllTags)
2592   Объявляет — FString Str = MatchTag.ToString();
2593   Если (Str.Contains(PartialString))
2595     Если (Str.Len() < BestMatchLength)
2597       Записывает в FoundTag значение MatchTag
2598       Записывает в BestMatchLength значение Str.Len()
2603 Возвращает FoundTag
```

<a id="sym-1431925"></a>

## UGameplayTagsManager::AddNativeGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2606 · function

```
FGameplayTag UGameplayTagsManager::AddNativeGameplayTag(FName TagName,const FString & TagDevComment)
```

AST · строки 2606–2626

```
2608 Если (TagName.IsNone())
2610   Возвращает FGameplayTag()
2613 Объявляет — FGameplayTag NewTag = FGameplayTag(TagName);
2615 Если (!LegacyNativeTags.Contains(TagName))
2617   Вызывает LegacyNativeTags.Add(TagName)
2621 Вызывает AddTagTableRow(FGameplayTagTableRow(TagName, TagDevComment), FGameplayTagSource::GetNativeName())
2623 Вызывает HandleGameplayTagTreeChanged(false)
2625 Возвращает NewTag
```

<a id="sym-1431926"></a>

## UGameplayTagsManager::AddNativeGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2628 · function

```
void UGameplayTagsManager::AddNativeGameplayTag(FNativeGameplayTag * TagSource)
```

AST · строки 2628–2637

```
2630 Объявляет — const FGameplayTagSource* NativeSource = FindOrAddTagSource(TagSource->GetModuleName(), EGameplayTagSourceType::Native);
2631 Вызывает NativeSource->SourceTagList->GameplayTagList.Add(TagSource->GetGameplayTagTableRow())
2634 Вызывает AddTagTableRow(TagSource->GetGameplayTagTableRow(), NativeSource->SourceName)
2636 Вызывает HandleGameplayTagTreeChanged(false)
```

<a id="sym-1431927"></a>

## UGameplayTagsManager::RemoveNativeGameplayTag

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2639 · function

```
void UGameplayTagsManager::RemoveNativeGameplayTag(const FNativeGameplayTag * TagSource)
```

AST · строки 2639–2649

```
2641 Если (!ShouldUnloadTags())
2644   Завершает вызов без значения
2648 Вызывает HandleGameplayTagTreeChanged(true)
```

<a id="sym-1431928"></a>

## UGameplayTagsManager::CallOrRegister_OnAddNativeTagsDelegate

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2653 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDelegateHandle UGameplayTagsManager::CallOrRegister_OnAddNativeTagsDelegate(const FSimpleMulticastDelegate::FDelegate & Delegate)
```

AST · строки 2653–2666

```
2655 Объявляет — UGameplayTagsManager* Manager = UGameplayTagsManager::GetIfAllocated();
2656 Если (Manager && Manager->bDoneAddingNativeTags)
2658   Если (!Manager->HandleModuleObjectsLoadedHandle.IsValid())
2661     Записывает в Manager->HandleModuleObjectsLoadedHandle значение FModuleManager::Get().OnProcessLoadedObjectsCallback().AddUObject(Manager, &UGameplayTagsManager::HandleModuleObjectsLoaded)
2665 Возвращает OnLastChanceToAddNativeTags().Add(Delegate)
```

<a id="sym-1431929"></a>

## UGameplayTagsManager::CallOrRegister_OnDoneAddingNativeTagsDelegate

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2668 · function

```
FDelegateHandle UGameplayTagsManager::CallOrRegister_OnDoneAddingNativeTagsDelegate(const FSimpleMulticastDelegate::FDelegate & Delegate)
```

AST · строки 2668–2680

```
2670 Объявляет — UGameplayTagsManager* Manager = UGameplayTagsManager::GetIfAllocated();
2671 Если (Manager && Manager->bDoneAddingNativeTags)
2673   Вызывает Delegate.Execute()
2674   Возвращает FDelegateHandle{}
2676 Иначе
2678   Возвращает OnDoneAddingNativeTagsDelegate().Add(Delegate)
```

<a id="sym-1431930"></a>

## UGameplayTagsManager::UnregisterNativeTagDelegate

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2682 · function

```
void UGameplayTagsManager::UnregisterNativeTagDelegate(FDelegateHandle DelegateHandle)
```

AST · строки 2682–2691

```
2684 Если (DelegateHandle.IsValid() && !IsEngineExitRequested())
2686   Если (!OnLastChanceToAddNativeTags().Remove(DelegateHandle))
2688     Вызывает OnDoneAddingNativeTagsDelegate().Remove(DelegateHandle)
```

<a id="sym-1431931"></a>

## UGameplayTagsManager::OnDoneAddingNativeTagsDelegate

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2693 · function

```
FSimpleMulticastDelegate & UGameplayTagsManager::OnDoneAddingNativeTagsDelegate()
```

Границы Ctags · строки 2693–2697

```
2695 Объявляет — static FSimpleMulticastDelegate Delegate;
2696 Возвращает Delegate
```

<a id="sym-1431932"></a>

## UGameplayTagsManager::OnLastChanceToAddNativeTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2699 · function

```
FSimpleMulticastDelegate & UGameplayTagsManager::OnLastChanceToAddNativeTags()
```

Границы Ctags · строки 2699–2703

```
2701 Объявляет — static FSimpleMulticastDelegate Delegate;
2702 Возвращает Delegate
```

<a id="sym-1431933"></a>

## UGameplayTagsManager::DoneAddingNativeTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2705 · function

```
void UGameplayTagsManager::DoneAddingNativeTags()
```

AST · строки 2705–2753

```
2710 Если (GEngine && !bDoneAddingNativeTags)
2712   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameplayTagsManager::DoneAddingNativeTags)
2714   Объявляет — FSimpleMulticastDelegate& AddNativeTagsDelegate = OnLastChanceToAddNativeTags();
2716   Вызывает UE_CLOGF(GAMEPLAYTAGS_VERBOSE, LogGameplayTags, Display, "UGameplayTagsManager::DoneAddingNativeTags. DelegateIsBound: %d", (int32)AddNativeTagsDelegate.IsBound())
2717   Вызывает AddNativeTagsDelegate.Broadcast()
2718   Вызывает AddNativeTagsDelegate.Clear()
2720   Записывает в bDoneAddingNativeTags значение true
2722   Объявляет — bool bNeedsRebuild = bNeedsTreeRebuildOnDoneAddingGameplayTags;
2723   Если (!bNeedsRebuild)
2725     Перебор — for (const TPair<FString, FGameplayTagSearchPathInfo>& Pair : RegisteredSearchPaths)
2727       Если (!Pair.Value.bWasSearched || !Pair.Value.bWasAddedToTree)
2729         Записывает в bNeedsRebuild значение true
2730         Выходит из ближайшего цикла или switch — break;
2735   Если (bNeedsRebuild)
2738     Вызывает DestroyGameplayTagTree()
2739     Вызывает ConstructGameplayTagTree()
2742   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2743     Если (FParse::Param(FCommandLine::Get(), TEXT("DumpStartupGameplayTagManagerState")))
2745       Вызывает GameplayTagUtil::DumpGameplayTagStrings(*GameplayRootTag, TEXT("GameplayTagManager/Tags.txt"))
2746       Вызывает GameplayTagUtil::DumpRegisteredSearchPaths(RegisteredSearchPaths, TEXT("GameplayTagManager/RegisteredSearchPaths.txt"))
2747       Вызывает GameplayTagUtil::DumpRestrictedGameplayTagSourceNames(RestrictedGameplayTagSourceNames, TEXT("GameplayTagManager/RestrictedGameplayTagSourceNames.txt"))
2751   Вызывает OnDoneAddingNativeTagsDelegate().Broadcast()
```

<a id="sym-1431934"></a>

## UGameplayTagsManager::HandleModuleObjectsLoaded

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2755 · function

```
void UGameplayTagsManager::HandleModuleObjectsLoaded(FName InModuleName,bool bCanProcessNewlyLoadedObjects)
```

AST · строки 2755–2767

```
2758 Вызывает FModuleManager::Get().OnProcessLoadedObjectsCallback().Remove(HandleModuleObjectsLoadedHandle)
2759 Вызывает HandleModuleObjectsLoadedHandle.Reset()
2762 Объявляет — FSimpleMulticastDelegate& AddNativeTagsDelegate = OnLastChanceToAddNativeTags();
2763 Вызывает PushDeferOnGameplayTagTreeChangedBroadcast()
2764 Вызывает AddNativeTagsDelegate.Broadcast()
2765 Вызывает AddNativeTagsDelegate.Clear()
2766 Вызывает PopDeferOnGameplayTagTreeChangedBroadcast()
```

<a id="sym-1431935"></a>

## UGameplayTagsManager::RequestGameplayTagParents

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2771 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagParents(const FGameplayTag & GameplayTag) const
```

AST · строки 2771–2782

```
2773 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2775 Объявляет — const FGameplayTagContainer* ParentTags = GetSingleTagContainerPtr(GameplayTag);
2777 Если (ParentTags)
2779   Возвращает ParentTags->GetGameplayTagParents()
2781 Возвращает FGameplayTagContainer()
```

<a id="sym-1431936"></a>

## UGameplayTagsManager::ExtractParentTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2787 · function

```
bool UGameplayTagsManager::ExtractParentTags(const FGameplayTag & GameplayTag,TArray<FGameplayTag> & UniqueParentTags) const
```

AST · строки 2787–2831

```
2790 Если (!GameplayTag.IsValid())
2792   Возвращает false
2795 Объявляет — TArray<FGameplayTag> ValidationCopy;
2797 Если (0 != VALIDATE_EXTRACT_PARENT_TAGS)
2799   Записывает в ValidationCopy значение UniqueParentTags
2802 Объявляет — int32 OldSize = UniqueParentTags.Num();
2803 Объявляет — FName RawTag = GameplayTag.GetTagName();
2805 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2808 Объявляет — const TSharedPtr<FGameplayTagNode>*Node = GameplayTagNodeMap.Find(GameplayTag);
2809 Если (Node)
2812   Объявляет — const FGameplayTagContainer& SingleContainer = (*Node)->GetSingleTagContainer();
2813   Перебор — for (const FGameplayTag& ParentTag : SingleContainer.ParentTags)
2815     Вызывает UniqueParentTags.AddUnique(ParentTag)
2818   Если (0 != VALIDATE_EXTRACT_PARENT_TAGS)
2820     Вызывает GameplayTag.ParseParentTags(ValidationCopy)
2821     Вызывает ensureAlwaysMsgf(ValidationCopy == UniqueParentTags, TEXT("ExtractParentTags results are inconsistent for tag %s"), *GameplayTag.ToString())
2824 Иначе
2827   Вызывает GameplayTag.ParseParentTags(UniqueParentTags)
2830 Возвращает UniqueParentTags.Num() != OldSize
```

<a id="sym-1431937"></a>

## UGameplayTagsManager::RequestAllGameplayTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2833 · function

```
void UGameplayTagsManager::RequestAllGameplayTags(FGameplayTagContainer & TagContainer,bool OnlyIncludeDictionaryTags) const
```

AST · строки 2833–2845

```
2835 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2837 Перебор — for (const TPair<FGameplayTag, TSharedPtr<FGameplayTagNode>>& NodePair : GameplayTagNodeMap)
2839   Объявляет — const TSharedPtr<FGameplayTagNode>& TagNode = NodePair.Value;
2840   Если (!OnlyIncludeDictionaryTags || TagNode->IsExplicitTag())
2842     Вызывает TagContainer.AddTagFast(TagNode->GetCompleteTag())
```

<a id="sym-1431938"></a>

## UGameplayTagsManager::RequestGameplayTagChildren

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2847 · function

```
FGameplayTagContainer UGameplayTagsManager::RequestGameplayTagChildren(const FGameplayTag & GameplayTag) const
```

AST · строки 2847–2871

```
2849 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameplayTagsManager_RequestGameplayTagChildren)
2850 Объявляет — UE::TScopeLock Lock(GameplayTagMapCritical);
2852 Объявляет — FGameplayTagContainer TagContainer;
2854 Объявляет — TSharedPtr<FGameplayTagNode> GameplayTagNode = FindTagNode(GameplayTag);
2855 Если (GameplayTagNode.IsValid())
2857   Если (FGameplayTagContainer* Cached = ChildNodesCache.FindAndTouch(GameplayTag))
2859     Возвращает *Cached
2862   Вызывает AddChildrenTags(TagContainer, GameplayTagNode, true, false)
2864   Вызывает ChildNodesCache.SetMaxNumElements(CVarGameplayTagsLruCacheSize.GetValueOnAnyThread())
2865   Если (ChildNodesCache.Max() > 0)
2867     Вызывает ChildNodesCache.Add(GameplayTag, TagContainer)
2870 Возвращает TagContainer
```

<a id="sym-1431939"></a>

## UGameplayTagsManager::RequestGameplayTagDirectParent

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2873 · function

```
FGameplayTag UGameplayTagsManager::RequestGameplayTagDirectParent(const FGameplayTag & GameplayTag) const
```

AST · строки 2873–2885

```
2875 Объявляет — TSharedPtr<FGameplayTagNode> GameplayTagNode = FindTagNode(GameplayTag);
2876 Если (GameplayTagNode.IsValid())
2878   Объявляет — TSharedPtr<FGameplayTagNode> Parent = GameplayTagNode->GetParentTagNode();
2879   Если (Parent.IsValid())
2881     Возвращает Parent->GetCompleteTag()
2884 Возвращает FGameplayTag()
```

<a id="sym-1431940"></a>

## UGameplayTagsManager::AddChildrenTags

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2887 · function

```
void UGameplayTagsManager::AddChildrenTags(FGameplayTagContainer & TagContainer,TSharedPtr<FGameplayTagNode> GameplayTagNode,bool RecurseAll,bool OnlyIncludeDictionaryTags) const
```

AST · строки 2887–2924

```
2889 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UGameplayTagsManager_AddChildrenTags)
2891 Объявляет — TArray<FGameplayTag> TagsToAdd;
2892 Объявляет — TArray<TSharedPtr<FGameplayTagNode>> Queue;
2893 Вызывает Queue.Push(GameplayTagNode)
2894 Объявляет — bool bFirstOne = true;
2895 Цикл с условием — while (!Queue.IsEmpty())
2897   Объявляет — TSharedPtr<FGameplayTagNode> CurrentNode = Queue.Pop(EAllowShrinking::No);
2898   Если (CurrentNode.IsValid())
2900     Объявляет — bool bShouldInclude = !bFirstOne;
2902     Ветка препроцессора — #if WITH_EDITORONLY_DATA
2903       Если (OnlyIncludeDictionaryTags && !CurrentNode->IsExplicitTag())
2906         Записывает в bShouldInclude значение false
2910     Если (bShouldInclude)
2912       Вызывает TagsToAdd.Add(CurrentNode->GetCompleteTag())
2915     Если (bFirstOne || RecurseAll)
2917       Вызывает Queue.Append(CurrentNode->GetChildTagNodes())
2920     Записывает в bFirstOne значение false
2923 Вызывает TagContainer.AppendTags(FGameplayTagContainer::CreateFromArray(TagsToAdd))
```

<a id="sym-1431941"></a>

## UGameplayTagsManager::SplitGameplayTagFName

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2926 · function

```
void UGameplayTagsManager::SplitGameplayTagFName(const FGameplayTag & Tag,TArray<FName> & OutNames) const
```

AST · строки 2926–2934

```
2928 Объявляет — TSharedPtr<FGameplayTagNode> CurNode = FindTagNode(Tag);
2929 Цикл с условием — while (CurNode.IsValid())
2931   Вызывает OutNames.Insert(CurNode->GetSimpleTagName(), 0)
2932   Записывает в CurNode значение CurNode->GetParentTagNode()
```

<a id="sym-1431942"></a>

## UGameplayTagsManager::GameplayTagsMatchDepth

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2936 · function

```
int32 UGameplayTagsManager::GameplayTagsMatchDepth(const FGameplayTag & GameplayTagOne,const FGameplayTag & GameplayTagTwo) const
```

AST · строки 2936–2971

```
2938 Операция — using FTagsArray = TArray<FName, TInlineAllocator<32>>;
2940 Объявляет — auto GetTags = [this](FTagsArray& Tags, const FGameplayTag& GameplayTag) { for (TSharedPtr<FGameplayTagNode> TagNode = FindTagNode(GameplayTag); TagNode.IsValid(); TagNode = TagNode->GetParentTagNode()) { Tags.Add(TagNode->Tag); } };
2948 Объявляет — FTagsArray Tags1, Tags2;
2949 Вызывает GetTags(Tags1, GameplayTagOne)
2950 Вызывает GetTags(Tags2, GameplayTagTwo)
2953 Объявляет — int32 Index1 = Tags1.Num() - 1;
2954 Объявляет — int32 Index2 = Tags2.Num() - 1;
2956 Объявляет — int32 Depth = 0;
2958 Цикл — for (; Index1 >= 0 && Index2 >= 0; --Index1, --Index2)
2960   Если (Tags1[Index1] == Tags2[Index2])
2962     Операция — ++Depth
2964   Иначе
2966     Выходит из ближайшего цикла или switch — break;
2970 Возвращает Depth
```

<a id="sym-1431943"></a>

## UGameplayTagsManager::GameplayTagsMatchDepth::__anonc8e52c7b0702

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2941 · function

```
UGameplayTagsManager::GameplayTagsMatchDepth::__anonc8e52c7b0702(FTagsArray& Tags, const FGameplayTag& GameplayTag)
```

Лямбда AST · строки 2941–2946

```
2940 Захват лямбды — [this]
2942 Цикл — for (TSharedPtr<FGameplayTagNode> TagNode = FindTagNode(GameplayTag); TagNode.IsValid(); TagNode = TagNode->GetParentTagNode())
2944   Вызывает Tags.Add(TagNode->Tag)
```

<a id="sym-1431944"></a>

## UGameplayTagsManager::GetNumberOfTagNodes

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2973 · function

```
int32 UGameplayTagsManager::GetNumberOfTagNodes(const FGameplayTag & GameplayTag) const
```

AST · строки 2973–2985

```
2975 Объявляет — int32 Count = 0;
2977 Объявляет — TSharedPtr<FGameplayTagNode> TagNode = FindTagNode(GameplayTag);
2978 Цикл с условием — while (TagNode.IsValid())
2980   Операция — ++Count
2981   Записывает в TagNode значение TagNode->GetParentTagNode()
2984 Возвращает Count
```

<a id="sym-1431945"></a>

## UGameplayTagsManager::GetAllParentNodeNames

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 2989 · function

```
void UGameplayTagsManager::GetAllParentNodeNames(TSet<FName> & NamesList,TSharedPtr<FGameplayTagNode> GameplayTag) const
```

AST · строки 2989–2999

```
2991 Вызывает SCOPE_CYCLE_COUNTER(STAT_UGameplayTagsManager_GetAllParentNodeNames)
2993 Вызывает NamesList.Add(GameplayTag->GetCompleteTagName())
2994 Объявляет — TSharedPtr<FGameplayTagNode> Parent = GameplayTag->GetParentTagNode();
2995 Если (Parent.IsValid())
2997   Вызывает GetAllParentNodeNames(NamesList, Parent)
```

<a id="sym-1431946"></a>

## UGameplayTagsManager::ValidateTagCreation

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3003 · function

```
bool UGameplayTagsManager::ValidateTagCreation(FName TagName) const
```

AST · строки 3003–3008

```
3005 Вызывает SCOPE_CYCLE_COUNTER(STAT_UGameplayTagsManager_ValidateTagCreation)
3007 Возвращает FindTagNode(TagName).IsValid()
```

<a id="sym-1431947"></a>

## UGameplayTagsManager::DumpSources

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3011 · function

```
void UGameplayTagsManager::DumpSources(FOutputDevice & Out) const
```

AST · строки 3011–3022

```
3013 Перебор — for (const TPair<FName, FGameplayTagSource>& Pair : TagSources)
3015   Вызывает Out.Logf(TEXT("%s : %s"), *Pair.Key.ToString(), *UEnum::GetValueAsString(Pair.Value.SourceType))
3016   Объявляет — FString ConfigFilePath = Pair.Value.GetConfigFileName();
3017   Если (!ConfigFilePath.IsEmpty())
3019     Вызывает Out.Logf(TEXT("Config file path: %s"), *Pair.Value.SourceTagList->ConfigFileName)
```

<a id="sym-1431948"></a>

## FGameplayTagTableRow::FGameplayTagTableRow

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3025 · function

```
FGameplayTagTableRow::FGameplayTagTableRow(FGameplayTagTableRow const & Other)
```

AST · строки 3025–3028

```
3027 Записывает в *this значение Other
```

<a id="sym-1431949"></a>

## FGameplayTagTableRow::operator =

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3030 · function

```
FGameplayTagTableRow & FGameplayTagTableRow::operator =(FGameplayTagTableRow const & Other)
```

Границы Ctags · строки 3030–3042

```
3033 Если (this == &Other)
3035   Возвращает *this
3038 Записывает в Tag значение Other.Tag
3039 Записывает в DevComment значение Other.DevComment
3041 Возвращает *this
```

<a id="sym-1431950"></a>

## FGameplayTagTableRow::operator ==

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3044 · function

```
bool FGameplayTagTableRow::operator ==(FGameplayTagTableRow const & Other) const
```

AST · строки 3044–3047

```
3046 Возвращает (Tag == Other.Tag)
```

<a id="sym-1431951"></a>

## FGameplayTagTableRow::operator !=

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3049 · function

```
bool FGameplayTagTableRow::operator !=(FGameplayTagTableRow const & Other) const
```

AST · строки 3049–3052

```
3051 Возвращает (Tag != Other.Tag)
```

<a id="sym-1431952"></a>

## FGameplayTagTableRow::operator <

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3054 · function

```
bool FGameplayTagTableRow::operator <(FGameplayTagTableRow const & Other) const
```

AST · строки 3054–3057

```
3056 Возвращает UE::ComparisonUtility::CompareWithNumericSuffix(Tag, Other.Tag) < 0
```

<a id="sym-1431953"></a>

## FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3059 · function

```
FRestrictedGameplayTagTableRow::FRestrictedGameplayTagTableRow(FRestrictedGameplayTagTableRow const & Other)
```

AST · строки 3059–3062

```
3061 Записывает в *this значение Other
```

<a id="sym-1431954"></a>

## FRestrictedGameplayTagTableRow::operator =

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3064 · function

```
FRestrictedGameplayTagTableRow & FRestrictedGameplayTagTableRow::operator =(FRestrictedGameplayTagTableRow const & Other)
```

Границы Ctags · строки 3064–3076

```
3067 Если (this == &Other)
3069   Возвращает *this
3072 Вызывает Super::operator=(Other)
3073 Записывает в bAllowNonRestrictedChildren значение Other.bAllowNonRestrictedChildren
3075 Возвращает *this
```

<a id="sym-1431955"></a>

## FRestrictedGameplayTagTableRow::operator ==

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3078 · function

```
bool FRestrictedGameplayTagTableRow::operator ==(FRestrictedGameplayTagTableRow const & Other) const
```

AST · строки 3078–3091

```
3080 Если (bAllowNonRestrictedChildren != Other.bAllowNonRestrictedChildren)
3082   Возвращает false
3085 Если (Tag != Other.Tag)
3087   Возвращает false
3090 Возвращает true
```

<a id="sym-1431956"></a>

## FRestrictedGameplayTagTableRow::operator !=

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3093 · function

```
bool FRestrictedGameplayTagTableRow::operator !=(FRestrictedGameplayTagTableRow const & Other) const
```

AST · строки 3093–3106

```
3095 Если (bAllowNonRestrictedChildren == Other.bAllowNonRestrictedChildren)
3097   Возвращает false
3100 Если (Tag == Other.Tag)
3102   Возвращает false
3105 Возвращает true
```

<a id="sym-1431957"></a>

## FGameplayTagNode::FGameplayTagNode

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3108 · function

```
FGameplayTagNode::FGameplayTagNode(FName InTag,FName InFullTag,TSharedPtr<FGameplayTagNode> InParentNode,bool InIsExplicitTag,bool InIsRestrictedTag,bool InAllowNonRestrictedChildren)
```

AST · строки 3108–3135

```
3109 Инициализирует — : Tag(InTag) , ParentNode(InParentNode) , NetIndex(INVALID_TAGNETINDEX)
3114 Вызывает CompleteTagWithParents.GameplayTags.Add(FGameplayTag(InFullTag))
3116 Объявляет — FGameplayTagNode* RawParentNode = ParentNode.Get();
3117 Если (RawParentNode && RawParentNode->GetSimpleTagName() != NAME_None)
3120   Объявляет — const FGameplayTagContainer ParentContainer = RawParentNode->GetSingleTagContainer();
3122   Вызывает CompleteTagWithParents.ParentTags.Add(ParentContainer.GameplayTags[0])
3123   Вызывает CompleteTagWithParents.ParentTags.Append(ParentContainer.ParentTags)
3126 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3127   Записывает в bIsExplicitTag значение InIsExplicitTag
3128   Записывает в bIsRestrictedTag значение InIsRestrictedTag
3129   Записывает в bAllowNonRestrictedChildren значение InAllowNonRestrictedChildren
3131   Записывает в bDescendantHasConflict значение false
3132   Записывает в bNodeHasConflict значение false
3133   Записывает в bAncestorHasConflict значение false
```

<a id="sym-1431958"></a>

## FGameplayTagNode::ResetNode

Source/Runtime/GameplayTags/Private/GameplayTagsManager.cpp, строка 3137 · function

```
void FGameplayTagNode::ResetNode()
```

AST · строки 3137–3161

```
3139 Записывает в Tag значение NAME_None
3140 Вызывает CompleteTagWithParents.Reset()
3141 Записывает в NetIndex значение INVALID_TAGNETINDEX
3143 Цикл — for (int32 ChildIdx = 0; ChildIdx < ChildTags.Num(); ++ChildIdx)
3145   Вызывает ChildTags[ChildIdx]->ResetNode()
3148 Вызывает ChildTags.Empty()
3149 Вызывает ParentNode.Reset()
3151 Ветка препроцессора — #if WITH_EDITORONLY_DATA
3152   Вызывает SourceNames.Reset()
3153   Записывает в DevComment значение ""
3154   Записывает в bIsExplicitTag значение false
3155   Записывает в bIsRestrictedTag значение false
3156   Записывает в bAllowNonRestrictedChildren значение false
3157   Записывает в bDescendantHasConflict значение false
3158   Записывает в bNodeHasConflict значение false
3159   Записывает в bAncestorHasConflict значение false
```

<a id="sym-1431959"></a>

## FGameplayTagsModule::StartupModule

Source/Runtime/GameplayTags/Private/GameplayTagsModule.cpp, строка 14 · prototype

```
void FGameplayTagsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431962)

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-1431960"></a>

## FGameplayTagsModule::ShutdownModule

Source/Runtime/GameplayTags/Private/GameplayTagsModule.cpp, строка 15 · prototype

```
void FGameplayTagsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431963)

<a id="sym-1431961"></a>

## IMPLEMENT_MODULE

Source/Runtime/GameplayTags/Private/GameplayTagsModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FGameplayTagsModule,GameplayTags)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1431962"></a>

## FGameplayTagsModule::StartupModule

Source/Runtime/GameplayTags/Private/GameplayTagsModule.cpp, строка 22 · function

```
void FGameplayTagsModule::StartupModule()
```

Передаёт управление UGameplayTagsManager::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–26

```
25 Вызывает UGameplayTagsManager::Get()
```

<a id="sym-1431963"></a>

## FGameplayTagsModule::ShutdownModule

Source/Runtime/GameplayTags/Private/GameplayTagsModule.cpp, строка 34 · function

```
void FGameplayTagsModule::ShutdownModule()
```

AST · строки 34–44

```
36 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
37   Если (GameplayTagPrintReportOnShutdown)
39     Вызывает UGameplayTagsManager::Get().PrintReplicationFrequencyReport()
43 Записывает в UGameplayTagsManager::SingletonManager значение nullptr
```

<a id="sym-1431964"></a>

## UGameplayTagsList::UGameplayTagsList

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 10 · function

```
UGameplayTagsList::UGameplayTagsList(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1431965"></a>

## UGameplayTagsList::SortTags

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 16 · function

```
void UGameplayTagsList::SortTags()
```

Передаёт управление GameplayTagList.Sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает GameplayTagList.Sort()
```

<a id="sym-1431966"></a>

## URestrictedGameplayTagsList::URestrictedGameplayTagsList

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 21 · function

```
URestrictedGameplayTagsList::URestrictedGameplayTagsList(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–25

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1431967"></a>

## URestrictedGameplayTagsList::SortTags

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 27 · function

```
void URestrictedGameplayTagsList::SortTags()
```

Передаёт управление RestrictedGameplayTagList.Sort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает RestrictedGameplayTagList.Sort()
```

<a id="sym-1431968"></a>

## FRestrictedConfigInfo::operator ==

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 32 · function

```
bool FRestrictedConfigInfo::operator ==(const FRestrictedConfigInfo & Other) const
```

AST · строки 32–53

```
34 Если (RestrictedConfigName != Other.RestrictedConfigName)
36   Возвращает false
39 Если (Owners.Num() != Other.Owners.Num())
41   Возвращает false
44 Цикл — for (int32 Idx = 0; Idx < Owners.Num(); ++Idx)
46   Если (Owners[Idx] != Other.Owners[Idx])
48     Возвращает false
52 Возвращает true
```

<a id="sym-1431969"></a>

## FRestrictedConfigInfo::operator !=

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 55 · function

```
bool FRestrictedConfigInfo::operator !=(const FRestrictedConfigInfo & Other) const
```

AST · строки 55–58

```
57 Возвращает !(operator==(Other))
```

<a id="sym-1431970"></a>

## UGameplayTagsSettings::UGameplayTagsSettings

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 60 · function

```
UGameplayTagsSettings::UGameplayTagsSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 60–73

```
61 Инициализирует — : Super(ObjectInitializer)
63 Записывает в ConfigFileName значение GetDefaultConfigFilename()
64 Записывает в ImportTagsFromConfig значение true
65 Записывает в WarnOnInvalidTags значение true
66 Записывает в FastReplication значение false
67 Записывает в bDynamicReplication значение false
68 Записывает в AllowEditorTagUnloading значение true
69 Записывает в AllowGameTagUnloading значение false
70 Записывает в InvalidTagCharacters значение ("\"',")
71 Записывает в NumBitsForContainerSize значение 6
72 Записывает в NetIndexFirstBitSegment значение 16
```

<a id="sym-1431971"></a>

## UGameplayTagsSettings::PreEditChange

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 76 · function

```
void UGameplayTagsSettings::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 76–84

```
78 Вызывает Super::PreEditChange(PropertyThatWillChange)
80 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(UGameplayTagsSettings, RestrictedConfigFiles))
82   Записывает в RestrictedConfigFilesTempCopy значение RestrictedConfigFiles
```

<a id="sym-1431972"></a>

## UGameplayTagsSettings::PostEditChangeProperty

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 86 · function

```
void UGameplayTagsSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 86–135

```
88 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
89 Если (PropertyChangedEvent.Property)
91   Если (PropertyChangedEvent.Property->GetName() == "RestrictedConfigName")
93     Объявляет — UGameplayTagsManager& Manager = UGameplayTagsManager::Get();
94     Перебор — for (FRestrictedConfigInfo& Info : RestrictedConfigFiles)
96       Если (!Info.RestrictedConfigName.IsEmpty())
98         Если (!Info.RestrictedConfigName.EndsWith(TEXT(".ini")))
100           Вызывает Info.RestrictedConfigName.Append(TEXT(".ini"))
102         Объявляет — FGameplayTagSource* Source = Manager.FindOrAddTagSource(*Info.RestrictedConfigName, EGameplayTagSourceType::RestrictedTagList);
103         Если (!Source)
105           Объявляет — FNotificationInfo NotificationInfo(FText::Format(NSLOCTEXT("GameplayTagsSettings", "UnableToAddRestrictedTagSource", "Unable to add restricted tag source {0}. It may already be in use."), FText::FromString(Info.RestrictedConfigName)));
106           Вызывает FSlateNotificationManager::Get().AddNotification(NotificationInfo)
107           Вызывает Info.RestrictedConfigName.Empty()
114   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UGameplayTagsSettings, RestrictedConfigFiles))
116     Если (RestrictedConfigFilesTempCopy.Num() + 1 == RestrictedConfigFiles.Num())
118       Объявляет — int32 FoundIdx = RestrictedConfigFilesTempCopy.Num();
119       Цикл — for (int32 Idx = 0; Idx < RestrictedConfigFilesTempCopy.Num(); ++Idx)
121         Если (RestrictedConfigFilesTempCopy[Idx] != RestrictedConfigFiles[Idx])
123           Записывает в FoundIdx значение Idx
124           Выходит из ближайшего цикла или switch — break;
128       Вызывает ensure(FoundIdx < RestrictedConfigFiles.Num())
129       Вызывает RestrictedConfigFiles[FoundIdx].Owners.Add(FPlatformProcess::UserName())
133   Вызывает IGameplayTagsModule::OnTagSettingsChanged.Broadcast()
```

<a id="sym-1431973"></a>

## UGameplayTagsDeveloperSettings::UGameplayTagsDeveloperSettings

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 140 · function

```
UGameplayTagsDeveloperSettings::UGameplayTagsDeveloperSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 140–144

```
141 Инициализирует — : Super(ObjectInitializer)
142 Пустое тело функции.
```

<a id="sym-1431974"></a>

## UGameplayTagsDeveloperSettings::GetCategoryName

Source/Runtime/GameplayTags/Private/GameplayTagsSettings.cpp, строка 148 · function

```
FName UGameplayTagsDeveloperSettings::GetCategoryName() const
```

AST · строки 148–151

```
150 Возвращает NAME_Advanced
```

<a id="sym-1431975"></a>

## VerifyModuleCanContainGameplayTag

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 17 · function

```
bool VerifyModuleCanContainGameplayTag(FName ModuleName,FName TagName,const FModuleDescriptor * Module,TSharedPtr<IPlugin> OptionalOwnerPlugin)
```

AST · строки 17–49

```
19 Если (Module)
21   Если (!(Module->Type == EHostType::Runtime || Module->Type == EHostType::RuntimeAndProgram))
41     Вызывает ensureAlwaysMsgf(false, TEXT("Native Gameplay Tag '%s' defined in '%s'.  The module type is '%s' but needs to be 'Runtime' or 'RuntimeAndProgram'.  Client and Server tags must match."), *TagName.ToString(), *ModuleName.ToString(), EHostType::ToString(Module->Type))
45   Возвращает true
48 Возвращает false
```

<a id="sym-1431976"></a>

## FNativeGameplayTag::FNativeGameplayTag

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 53 · function

```
FNativeGameplayTag::FNativeGameplayTag(FName InPluginName,FName InModuleName,FName TagName,const FString & TagDevComment,ENativeGameplayTagToken)
```

AST · строки 53–77

```
60 Ветка препроцессора — #if !UE_BUILD_SHIPPING
61   Записывает в PluginName значение InPluginName
62   Записывает в ModuleName значение InModuleName
63   Записывает в ModulePackageName значение FPackageName::GetModuleScriptPackageName(InModuleName)
66 Записывает в InternalTag значение TagName.IsNone() ? FGameplayTag() : FGameplayTag(TagName)
67 Ветка препроцессора — #if WITH_EDITOR
68   Записывает в DeveloperComment значение TagDevComment
71 Вызывает GetRegisteredNativeTags().Add(this)
73 Если (UGameplayTagsManager* Manager = UGameplayTagsManager::GetIfAllocated())
75   Вызывает Manager->AddNativeGameplayTag(this)
```

<a id="sym-1431977"></a>

## FNativeGameplayTag::~FNativeGameplayTag

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 79 · function

```
FNativeGameplayTag::~FNativeGameplayTag()
```

AST · строки 79–87

```
81 Вызывает GetRegisteredNativeTags().Remove(this)
83 Если (UGameplayTagsManager* Manager = UGameplayTagsManager::GetIfAllocated())
85   Вызывает Manager->RemoveNativeGameplayTag(this)
```

<a id="sym-1431978"></a>

## FNativeGameplayTag::ValidateTagRegistration

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 93 · function

```
void FNativeGameplayTag::ValidateTagRegistration() const
```

AST · строки 93–126

```
95 Если (bValidated)
97   Завершает вызов без значения
100 Записывает в bValidated значение true
103 Если (const FProjectDescriptor* const CurrentProject = IProjectManager::Get().GetCurrentProject())
105   Объявляет — const FModuleDescriptor* ProjectModule = CurrentProject->Modules.FindByPredicate([this](const FModuleDescriptor& Module) { return Module.Name == ModuleName; });
108   Если (!VerifyModuleCanContainGameplayTag(ModuleName, InternalTag.GetTagName(), ProjectModule, TSharedPtr<IPlugin>()))
110     Объявляет — const FModuleDescriptor* PluginModule = nullptr;
113     Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName.ToString());
114     Если (Plugin.IsValid())
116       Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
117       Записывает в PluginModule значение PluginDescriptor.Modules.FindByPredicate([this](const FModuleDescriptor& Module) { return Module.Name == ModuleName; })
120     Если (!VerifyModuleCanContainGameplayTag(ModuleName, InternalTag.GetTagName(), PluginModule, Plugin))
122       Вызывает ensureAlwaysMsgf(false, TEXT("Unable to find information about module '%s' in plugin '%s'"), *ModuleName.ToString(), *PluginName.ToString())
```

<a id="sym-1431979"></a>

## FNativeGameplayTag::ValidateTagRegistration::__anonedb215270102

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 106 · function

```
FNativeGameplayTag::ValidateTagRegistration::__anonedb215270102(const FModuleDescriptor& Module)
```

Лямбда AST · строки 106–106

```
106 Захват лямбды — [this]
106 Возвращает Module.Name == ModuleName
```

<a id="sym-1431980"></a>

## FNativeGameplayTag::ValidateTagRegistration::__anonedb215270202

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 117 · function

```
FNativeGameplayTag::ValidateTagRegistration::__anonedb215270202(const FModuleDescriptor& Module)
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this]
117 Возвращает Module.Name == ModuleName
```

<a id="sym-1431981"></a>

## FNativeGameplayTag::GetRegisteredNativeTags

Source/Runtime/GameplayTags/Private/NativeGameplayTags.cpp, строка 130 · function

```
TSet<const FNativeGameplayTag * > & FNativeGameplayTag::GetRegisteredNativeTags()
```

Границы Ctags · строки 130–134

```
132 Объявляет — static TSet<const class FNativeGameplayTag*> RegisteredNativeTags;
133 Возвращает RegisteredNativeTags
```

<a id="sym-1431982"></a>

## FGameplayTagQueryTest_Empty::RunTest

Source/Runtime/GameplayTags/Private/Tests/GameplayTagQueryTests.cpp, строка 11 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FGameplayTagQueryTest_Empty,"System.GameplayTags.GameplayTagQuery.Empty",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGameplayTagQueryTest_Empty::RunTest(const FString & Parameters)
```

AST · строки 11–106

```
13 Объявляет — FGameplayTagContainer AllGameplayTags;
14 Вызывает UGameplayTagsManager::Get().RequestAllGameplayTags(AllGameplayTags, true)
15 Если ( AllGameplayTags.IsEmpty() )
17   Вызывает AddInfo(TEXT("GameplayTags are not defined for this Project. Skipping test."))
18   Возвращает true
21 Объявляет — FGameplayTag RandomTag = AllGameplayTags.First();
22 Объявляет — FGameplayTagContainer EmptyTagContainer;
23 Объявляет — FGameplayTagContainer NonEmptyContainer{ RandomTag };
27 Объявляет — FGameplayTagQuery Query;
28 Вызывает TestFalse("Match Empty Query w/ Empty Container", Query.Matches(EmptyTagContainer))
29 Вызывает TestFalse("Match Empty Query w/ Non-Empty Container", Query.Matches(NonEmptyContainer))
34 Объявляет — FGameplayTagQuery Query;
35 Объявляет — FGameplayTagQueryExpression TempExpression;
37 Вызывает TempExpression.AllExprMatch()
38 Вызывает Query.Build(TempExpression, TEXT("Empty Tag Query Expression - AllExprMatch"))
39 Вызывает TestTrue(TEXT("Match Empty AllExprMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
40 Вызывает TestTrue(TEXT("Match Empty AllExprMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
42 Вызывает TempExpression.AllTagsMatch()
43 Вызывает Query.Build(TempExpression, TEXT("Empty Tag Query Expression - AllTagsMatch"))
44 Вызывает TestTrue(TEXT("Match Empty AllTagsMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
45 Вызывает TestTrue(TEXT("Match Empty AllTagsMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
47 Вызывает TempExpression.AnyExprMatch()
48 Вызывает Query.Build(TempExpression, TEXT("Empty Tag Query Expression - AnyExprMatch"))
49 Вызывает TestFalse(TEXT("Match Empty AnyExprMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
50 Вызывает TestFalse(TEXT("Match Empty AnyExprMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
52 Вызывает TempExpression.AnyTagsMatch()
53 Вызывает Query.Build(TempExpression, TEXT("Empty Tag Query Expression - AnyTagsMatch"))
54 Вызывает TestFalse(TEXT("Match Empty AnyTagsMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
55 Вызывает TestFalse(TEXT("Match Empty AnyTagsMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
57 Вызывает TempExpression.NoExprMatch()
58 Вызывает Query.Build(TempExpression, TEXT("Empty Tag Query Expression - NoExprMatch"))
59 Вызывает TestTrue(TEXT("Match Empty NoExprMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
60 Вызывает TestTrue(TEXT("Match Empty NoExprMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
62 Вызывает TempExpression.NoTagsMatch()
63 Вызывает Query.Build(TempExpression, TEXT("Empty Tag Query Expression - NoTagsMatch"))
64 Вызывает TestTrue(TEXT("Match Empty NoTagsMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
65 Вызывает TestTrue(TEXT("Match Empty NoTagsMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
70 Объявляет — FGameplayTagQuery Query;
71 Объявляет — FGameplayTagQueryExpression TempExpression;
72 Записывает в TempExpression.TagSet значение TArray<FGameplayTag>{ RandomTag }
74 Вызывает TempExpression.AllExprMatch()
75 Вызывает Query.Build(TempExpression, TEXT("Non-Empty Tag Query Expression - AllExprMatch"))
76 Вызывает TestTrue(TEXT("Match Non-Empty AllExprMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
77 Вызывает TestTrue(TEXT("Match Non-Empty AllExprMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
79 Вызывает TempExpression.AllTagsMatch()
80 Вызывает Query.Build(TempExpression, TEXT("Non-Empty Tag Query Expression - AllTagsMatch"))
81 Вызывает TestFalse(TEXT("Match Non-Empty AllTagsMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
82 Вызывает TestTrue(TEXT("Match Non-Empty AllTagsMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
84 Вызывает TempExpression.AnyExprMatch()
85 Вызывает Query.Build(TempExpression, TEXT("Non-Empty Tag Query Expression - AnyExprMatch"))
86 Вызывает TestFalse(TEXT("Match Non-Empty AnyExprMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
87 Вызывает TestFalse(TEXT("Match Non-Empty AnyExprMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
89 Вызывает TempExpression.AnyTagsMatch()
90 Вызывает Query.Build(TempExpression, TEXT("Non-Empty Tag Query Expression - AnyTagsMatch"))
91 Вызывает TestFalse(TEXT("Match Non-Empty AnyTagsMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
92 Вызывает TestTrue(TEXT("Match Non-Empty AnyTagsMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
94 Вызывает TempExpression.NoExprMatch()
95 Вызывает Query.Build(TempExpression, TEXT("Non-Empty Tag Query Expression - NoExprMatch"))
96 Вызывает TestTrue(TEXT("Match Non-Empty NoExprMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
97 Вызывает TestTrue(TEXT("Match Non-Empty NoExprMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
99 Вызывает TempExpression.NoTagsMatch()
100 Вызывает Query.Build(TempExpression, TEXT("Non-Empty Tag Query Expression - NoTagsMatch"))
101 Вызывает TestTrue(TEXT("Match Non-Empty NoTagsMatch w/ Empty Container"), Query.Matches(EmptyTagContainer))
102 Вызывает TestFalse(TEXT("Match Non-Empty NoTagsMatch w/ Non-Empty Container"), Query.Matches(NonEmptyContainer))
105 Возвращает true
```

<a id="sym-1431983"></a>

## FGameplayTagTestBase::FGameplayTagTestBase

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 20 · function

```
FGameplayTagTestBase::FGameplayTagTestBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 20–23

```
21 Инициализирует — : FAutomationTestBase(InName, bInComplexTask)
22 Пустое тело функции.
```

<a id="sym-1431984"></a>

## FGameplayTagTestBase::CreateGameplayDataTable

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 25 · function

```
UDataTable * FGameplayTagTestBase::CreateGameplayDataTable()
```

AST · строки 25–110

```
27 Объявляет — constexpr FStringView TestTags[] = { TEXTVIEW("Effect.Damage"), TEXTVIEW("Effect.Damage.Basic"), TEXTVIEW("Effect.Damage.Type1"), TEXTVIEW("Effect.Damage.Type2"), TEXTVIEW("Effect.Damage.Reduce"), TEXTVIEW("Effect.Damage.Buffable"), TEXTVIEW("Effect.Damage.Buff"), TEXTVIEW("Effect.Damage.Physical"), TEXTVIEW("Effect.Damage.Fire"), TEXTVIEW("Effect.Damage.Buffed.FireBuff"), TEXTVIEW("Effect.Damage.Mitigated.Armor"), TEXTVIEW("Effect.Lifesteal"), TEXTVIEW("Effect.Shield"), TEXTVIEW("Effect.Buff"), TEXTVIEW("Effect.Immune"), TEXTVIEW("Effect.FireDamage"), TEXTVIEW("Effect.Shield.Absorb"), TEXTVIEW("Effect.Protect.Damage"), TEXTVIEW("Stackable"), TEXTVIEW("Stack.DiminishingReturns"), TEXTVIEW("GameplayCue.Burning"), TEXTVIEW("Expensive.Status.Tag.Type.1"), TEXTVIEW("Expensive.Status.Tag.Type.2"), TEXTVIEW("Expensive.Status.Tag.Type.3"), TEXTVIEW("Expensive.Status.Tag.Type.4"), TEXTVIEW("Expensive.Status.Tag.Type.5"), TEXTVIEW("Expensive.Status.Tag.Type.6"), TEXTVIEW("Expensive.Status.Tag.Type.7"), TEXTVIEW("Expensive.Status.Tag.Type.8"), TEXTVIEW("Expensive.Status.Tag.Type.9"), TEXTVIEW("Expensive.Status.Tag.Type.10"), TEXTVIEW("Expensive.Status.Tag.Type.11"), TEXTVIEW("Expensive.Status.Tag.Type.12"), TEXTVIEW("Expensive.Status.Tag.Type.13"), TEXTVIEW("Expensive.Status.Tag.Type.14"), TEXTVIEW("Expensive.Status.Tag.Type.15"), TEXTVIEW("Expensive.Status.Tag.Type.16"), TEXTVIEW("Expensive.Status.Tag.Type.17"), TEXTVIEW("Expensive.Status.Tag.Type.18"), TEXTVIEW("Expensive.Status.Tag.Type.19"), TEXTVIEW("Expensive.Status.Tag.Type.20"), TEXTVIEW("Expensive.Status.Tag.Type.21"), TEXTVIEW("Expensive.Status.Tag.Type.22"), TEXTVIEW("Expensive.Status.Tag.Type.23"), TEXTVIEW("Expensive.Status.Tag.Type.24"), TEXTVIEW("Expensive.Status.Tag.Type.25"), TEXTVIEW("Expensive.Status.Tag.Type.26"), TEXTVIEW("Expensive.Status.Tag.Type.27"), TEXTVIEW("Expensive.Status.Tag.Type.28"), TEXTVIEW("Expensive.Status.Tag.Type.29"), TEXTVIEW("Expensive.Status.Tag.Type.30"), TEXTVIEW("Expensive.Status.Tag.Type.31"), TEXTVIEW("Expensive.Status.Tag.Type.32"), TEXTVIEW("Expensive.Status.Tag.Type.33"), TEXTVIEW("Expensive.Status.Tag.Type.34"), TEXTVIEW("Expensive.Status.Tag.Type.35"), TEXTVIEW("Expensive.Status.Tag.Type.36"), TEXTVIEW("Expensive.Status.Tag.Type.37"), TEXTVIEW("Expensive.Status.Tag.Type.38"), TEXTVIEW("Expensive.Status.Tag.Type.39"), TEXTVIEW("Expensive.Status.Tag.Type.40"), };
92 Объявляет — auto DataTable = NewObject<UDataTable>(GetTransientPackage(), FName("TempDataTable"));
93 Записывает в DataTable->RowStruct значение FGameplayTagTableRow::StaticStruct()
96 Объявляет — FString CSV(",Tag,CategoryText,");
97 Цикл — for (int32 Count = 0; Count < UE_ARRAY_COUNT(TestTags); Count++)
99   Вызывает CSV.Appendf(TEXT("\r\n%d,%.*s"), Count, TestTags[Count].Len(), TestTags[Count].GetData())
102 Вызывает DataTable->CreateTableFromCSVString(CSV)
104 Объявляет — const FGameplayTagTableRow * Row = (const FGameplayTagTableRow*)DataTable->GetRowMap()["0"];
105 Если (Row)
107   Вызывает check(Row->Tag == TEXT("Effect.Damage"))
109 Возвращает DataTable
```

<a id="sym-1431985"></a>

## FGameplayTagTestBase::GetTagForString

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 112 · function

```
FGameplayTag FGameplayTagTestBase::GetTagForString(FStringView String)
```

AST · строки 112–115

```
114 Возвращает UGameplayTagsManager::Get().RequestGameplayTag(FName(String))
```

<a id="sym-1431986"></a>

## FGameplayTagTestBase::GameplayTagTest_SimpleTest

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 117 · function

```
void FGameplayTagTestBase::GameplayTagTest_SimpleTest()
```

AST · строки 117–122

```
119 Объявляет — FName TagName = FName("Stack.DiminishingReturns");
120 Объявляет — FGameplayTag Tag = UGameplayTagsManager::Get().RequestGameplayTag(TagName);
121 Вызывает TestTrueExpr(Tag.GetTagName() == TagName)
```

<a id="sym-1431987"></a>

## FGameplayTagTestBase::GameplayTagTest_TagComparisonTest

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 124 · function

```
void FGameplayTagTestBase::GameplayTagTest_TagComparisonTest()
```

AST · строки 124–144

```
126 Объявляет — FGameplayTag EffectDamageTag = GetTagForString(TEXT("Effect.Damage"));
127 Объявляет — FGameplayTag EffectDamage1Tag = GetTagForString(TEXT("Effect.Damage.Type1"));
128 Объявляет — FGameplayTag EffectDamage2Tag = GetTagForString(TEXT("Effect.Damage.Type2"));
129 Объявляет — FGameplayTag CueTag = GetTagForString(TEXT("GameplayCue.Burning"));
130 Объявляет — FGameplayTag EmptyTag;
132 Вызывает TestTrueExpr(EffectDamage1Tag == EffectDamage1Tag)
133 Вызывает TestTrueExpr(EffectDamage1Tag != EffectDamage2Tag)
134 Вызывает TestTrueExpr(EffectDamage1Tag != EffectDamageTag)
136 Вызывает TestTrueExpr(EffectDamage1Tag.MatchesTag(EffectDamageTag))
137 Вызывает TestTrueExpr(!EffectDamage1Tag.MatchesTagExact(EffectDamageTag))
138 Вызывает TestTrueExpr(!EffectDamage1Tag.MatchesTag(EmptyTag))
139 Вызывает TestTrueExpr(!EffectDamage1Tag.MatchesTagExact(EmptyTag))
140 Вызывает TestTrueExpr(!EmptyTag.MatchesTag(EmptyTag))
141 Вызывает TestTrueExpr(!EmptyTag.MatchesTagExact(EmptyTag))
143 Вызывает TestTrueExpr(EffectDamage1Tag.RequestDirectParent() == EffectDamageTag)
```

<a id="sym-1431988"></a>

## FGameplayTagTestBase::GameplayTagTest_TagContainerTest

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 146 · function

```
void FGameplayTagTestBase::GameplayTagTest_TagContainerTest()
```

AST · строки 146–240

```
148 Объявляет — FGameplayTag EffectDamageTag = GetTagForString(TEXT("Effect.Damage"));
149 Объявляет — FGameplayTag EffectDamage1Tag = GetTagForString(TEXT("Effect.Damage.Type1"));
150 Объявляет — FGameplayTag EffectDamage2Tag = GetTagForString(TEXT("Effect.Damage.Type2"));
151 Объявляет — FGameplayTag CueTag = GetTagForString(TEXT("GameplayCue.Burning"));
152 Объявляет — FGameplayTag EmptyTag;
154 Объявляет — FGameplayTagContainer EmptyContainer;
156 Объявляет — FGameplayTagContainer TagContainer;
157 Вызывает TagContainer.AddTag(EffectDamage1Tag)
158 Вызывает TagContainer.AddTag(CueTag)
160 Объявляет — FGameplayTagContainer ReverseTagContainer;
161 Вызывает ReverseTagContainer.AddTag(CueTag)
162 Вызывает ReverseTagContainer.AddTag(EffectDamage1Tag)
164 Объявляет — FGameplayTagContainer TagContainer2;
165 Вызывает TagContainer2.AddTag(EffectDamage2Tag)
166 Вызывает TagContainer2.AddTag(CueTag)
168 Вызывает TestTrueExpr(TagContainer == TagContainer)
169 Вызывает TestTrueExpr(TagContainer == ReverseTagContainer)
170 Вызывает TestTrueExpr(TagContainer != TagContainer2)
172 Объявляет — FGameplayTagContainer TagContainerCopy = TagContainer;
174 Вызывает TestTrueExpr(TagContainerCopy == TagContainer)
175 Вызывает TestTrueExpr(TagContainerCopy != TagContainer2)
177 Вызывает TagContainerCopy.Reset()
178 Вызывает TagContainerCopy.AppendTags(TagContainer)
180 Вызывает TestTrueExpr(TagContainerCopy == TagContainer)
181 Вызывает TestTrueExpr(TagContainerCopy != TagContainer2)
183 Вызывает TestTrueExpr(TagContainer.HasAny(TagContainer2))
184 Вызывает TestTrueExpr(TagContainer.HasAnyExact(TagContainer2))
185 Вызывает TestTrueExpr(!TagContainer.HasAll(TagContainer2))
186 Вызывает TestTrueExpr(!TagContainer.HasAllExact(TagContainer2))
187 Вызывает TestTrueExpr(TagContainer.HasAll(TagContainerCopy))
188 Вызывает TestTrueExpr(TagContainer.HasAllExact(TagContainerCopy))
190 Вызывает TestTrueExpr(TagContainer.HasAll(EmptyContainer))
191 Вызывает TestTrueExpr(TagContainer.HasAllExact(EmptyContainer))
192 Вызывает TestTrueExpr(!TagContainer.HasAny(EmptyContainer))
193 Вызывает TestTrueExpr(!TagContainer.HasAnyExact(EmptyContainer))
195 Вызывает TestTrueExpr(EmptyContainer.HasAll(EmptyContainer))
196 Вызывает TestTrueExpr(EmptyContainer.HasAllExact(EmptyContainer))
197 Вызывает TestTrueExpr(!EmptyContainer.HasAny(EmptyContainer))
198 Вызывает TestTrueExpr(!EmptyContainer.HasAnyExact(EmptyContainer))
200 Вызывает TestTrueExpr(!EmptyContainer.HasAll(TagContainer))
201 Вызывает TestTrueExpr(!EmptyContainer.HasAllExact(TagContainer))
202 Вызывает TestTrueExpr(!EmptyContainer.HasAny(TagContainer))
203 Вызывает TestTrueExpr(!EmptyContainer.HasAnyExact(TagContainer))
205 Вызывает TestTrueExpr(TagContainer.HasTag(EffectDamageTag))
206 Вызывает TestTrueExpr(!TagContainer.HasTagExact(EffectDamageTag))
207 Вызывает TestTrueExpr(!TagContainer.HasTag(EmptyTag))
208 Вызывает TestTrueExpr(!TagContainer.HasTagExact(EmptyTag))
210 Вызывает TestTrueExpr(EffectDamage1Tag.MatchesAny(FGameplayTagContainer(EffectDamageTag)))
211 Вызывает TestTrueExpr(!EffectDamage1Tag.MatchesAnyExact(FGameplayTagContainer(EffectDamageTag)))
213 Вызывает TestTrueExpr(EffectDamage1Tag.MatchesAny(TagContainer))
215 Объявляет — FGameplayTagContainer FilteredTagContainer = TagContainer.FilterExact(TagContainer2);
216 Вызывает TestTrueExpr(FilteredTagContainer.HasTagExact(CueTag))
217 Вызывает TestTrueExpr(!FilteredTagContainer.HasTagExact(EffectDamage1Tag))
219 Записывает в FilteredTagContainer значение TagContainer.Filter(FGameplayTagContainer(EffectDamageTag))
220 Вызывает TestTrueExpr(!FilteredTagContainer.HasTagExact(CueTag))
221 Вызывает TestTrueExpr(FilteredTagContainer.HasTagExact(EffectDamage1Tag))
223 Вызывает FilteredTagContainer.Reset()
224 Вызывает FilteredTagContainer.AppendMatchingTags(TagContainer, TagContainer2)
226 Вызывает TestTrueExpr(FilteredTagContainer.HasTagExact(CueTag))
227 Вызывает TestTrueExpr(!FilteredTagContainer.HasTagExact(EffectDamage1Tag))
229 Объявляет — FGameplayTagContainer SingleTagContainer = EffectDamage1Tag.GetSingleTagContainer();
230 Объявляет — FGameplayTagContainer ParentContainer = EffectDamage1Tag.GetGameplayTagParents();
232 Вызывает TestTrueExpr(SingleTagContainer.HasTagExact(EffectDamage1Tag))
233 Вызывает TestTrueExpr(SingleTagContainer.HasTag(EffectDamageTag))
234 Вызывает TestTrueExpr(!SingleTagContainer.HasTagExact(EffectDamageTag))
236 Вызывает TestTrueExpr(ParentContainer.HasTagExact(EffectDamage1Tag))
237 Вызывает TestTrueExpr(ParentContainer.HasTag(EffectDamageTag))
238 Вызывает TestTrueExpr(ParentContainer.HasTagExact(EffectDamageTag))
```

<a id="sym-1431989"></a>

## FGameplayTagTestBase::GameplayTagTest_PerfTest

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 242 · function

```
void FGameplayTagTestBase::GameplayTagTest_PerfTest()
```

AST · строки 242–401

```
244 Объявляет — FGameplayTag EffectDamageTag = GetTagForString(TEXT("Effect.Damage"));
245 Объявляет — FGameplayTag EffectDamage1Tag = GetTagForString(TEXT("Effect.Damage.Type1"));
246 Объявляет — FGameplayTag EffectDamage2Tag = GetTagForString(TEXT("Effect.Damage.Type2"));
247 Объявляет — FGameplayTag CueTag = GetTagForString(TEXT("GameplayCue.Burning"));
249 Объявляет — FGameplayTagContainer TagContainer;
251 Объявляет — bool bResult = true;
252 Объявляет — int32 SmallTest = 1000, LargeTest = 10000;
255 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d get tag"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
256 Цикл — for (int32 i = 0; i < LargeTest; i++)
258   Вызывает UGameplayTagsManager::Get().RequestGameplayTag(FName("Effect.Damage"))
263 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d container constructions"), SmallTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
264 Цикл — for (int32 i = 0; i < SmallTest; i++)
266   Записывает в TagContainer значение FGameplayTagContainer()
267   Вызывает TagContainer.AddTag(EffectDamage1Tag)
268   Вызывает TagContainer.AddTag(EffectDamage2Tag)
269   Вызывает TagContainer.AddTag(CueTag)
270   Цикл — for (int32 j = 1; j <= 40; j++)
272     Вызывает TagContainer.AddTag(GetTagForString(WriteToString<64>(TEXT("Expensive.Status.Tag.Type."), j)))
278 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d container copy and move"), SmallTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
279 Цикл — for (int32 i = 0; i < SmallTest; i++)
281   Объявляет — FGameplayTagContainer TagContainerNew(EffectDamageTag);
282   Записывает в TagContainerNew значение TagContainer
284   Объявляет — FGameplayTagContainer MovedContainer = MoveTemp(TagContainerNew);
286   Обновляет bResult операцией &= с (MovedContainer.Num() == TagContainer.Num())
291 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d container addtag"), SmallTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
292 Цикл — for (int32 i = 0; i < SmallTest; i++)
294   Объявляет — FGameplayTagContainer TagContainerNew;
296   Цикл — for (auto It = TagContainer.CreateConstIterator(); It; ++It)
298     Вызывает TagContainerNew.AddTag(*It)
304 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d container partial appends"), SmallTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
305 Цикл — for (int32 i = 0; i < SmallTest; i++)
307   Объявляет — FGameplayTagContainer TagContainerNew(EffectDamage1Tag);
309   Вызывает TagContainerNew.AppendTags(TagContainer)
314 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d container full appends"), SmallTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
315 Цикл — for (int32 i = 0; i < SmallTest; i++)
317   Объявляет — FGameplayTagContainer TagContainerNew = TagContainer;
319   Вызывает TagContainerNew.AppendTags(TagContainer)
324 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d container gets"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
325 Цикл — for (int32 i = 0; i < LargeTest; i++)
327   Объявляет — FGameplayTagContainer TagContainerNew = EffectDamage1Tag.GetSingleTagContainer();
332 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d parent gets"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
333 Цикл — for (int32 i = 0; i < LargeTest; i++)
335   Объявляет — FGameplayTagContainer TagContainerParents = EffectDamage1Tag.GetGameplayTagParents();
339 Объявляет — FGameplayTagContainer TagContainer2;
340 Вызывает TagContainer2.AddTag(EffectDamage1Tag)
341 Вызывает TagContainer2.AddTag(EffectDamage2Tag)
342 Вызывает TagContainer2.AddTag(CueTag)
345 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d MatchesAnyExact checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
346 Цикл — for (int32 i = 0; i < LargeTest; i++)
348   Обновляет bResult операцией &= с EffectDamage1Tag.MatchesAnyExact(TagContainer)
353 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d MatchesAny checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
354 Цикл — for (int32 i = 0; i < LargeTest; i++)
356   Обновляет bResult операцией &= с EffectDamage1Tag.MatchesAny(TagContainer)
361 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d MatchesTag checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
362 Цикл — for (int32 i = 0; i < LargeTest; i++)
364   Обновляет bResult операцией &= с EffectDamage1Tag.MatchesTag(EffectDamageTag)
369 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d HasTagExact checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
370 Цикл — for (int32 i = 0; i < LargeTest; i++)
372   Обновляет bResult операцией &= с TagContainer.HasTagExact(EffectDamage1Tag)
377 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d HasTag checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
378 Цикл — for (int32 i = 0; i < LargeTest; i++)
380   Обновляет bResult операцией &= с TagContainer.HasTag(EffectDamage1Tag)
385 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d HasAll checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
386 Цикл — for (int32 i = 0; i < LargeTest; i++)
388   Обновляет bResult операцией &= с TagContainer.HasAll(TagContainer2)
393 Объявляет — FScopeLogTime LogTimePtr(*FString::Printf(TEXT("%d HasAny checks"), LargeTest), nullptr, FScopeLogTime::ScopeLog_Milliseconds);
394 Цикл — for (int32 i = 0; i < LargeTest; i++)
396   Обновляет bResult операцией &= с TagContainer.HasAny(TagContainer2)
400 Вызывает TestTrue(TEXT("Performance Tests succeeded"), bResult)
```

<a id="sym-1431990"></a>

## FGameplayTagTest::RunTest

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 406 · function

```
IMPLEMENT_CUSTOM_SIMPLE_AUTOMATION_TEST (FGameplayTagTest,FGameplayTagTestBase,"System.GameplayTags.GameplayTag",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::EngineFilter)bool FGameplayTagTest::RunTest(const FString & Parameters)
```

AST · строки 406–420

```
409 Объявляет — UDataTable* DataTable = CreateGameplayDataTable();
411 Вызывает UGameplayTagsManager::Get().PopulateTreeFromDataTable(DataTable)
414 Вызывает GameplayTagTest_SimpleTest()
415 Вызывает GameplayTagTest_TagComparisonTest()
416 Вызывает GameplayTagTest_TagContainerTest()
417 Вызывает GameplayTagTest_PerfTest()
419 Возвращает !HasAnyErrors()
```

<a id="sym-1431991"></a>

## CHECK

Source/Runtime/GameplayTags/Private/Tests/GameplayTagTests.cpp, строка 435 · prototype

```
CHECK(bValid)
```

[Одноимённые определения макроса](macros.md#macro-174)

<a id="sym-1431992"></a>

## FGameplayTagRedirect::FGameplayTagRedirect

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 24 · function

```
FGameplayTagRedirect::FGameplayTagRedirect()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1431993"></a>

## operator ==

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 32 · function

```
bool operator ==(const FGameplayTagRedirect & A,const FGameplayTagRedirect & B)
```

AST · строки 32–35

```
34 Возвращает A.OldTagName == B.OldTagName && A.NewTagName == B.NewTagName
```

<a id="sym-1431994"></a>

## FGameplayTagRedirect::operator ==

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 38 · function

```
bool FGameplayTagRedirect::operator ==(FName OtherOldTagName) const
```

Результат определяет оператор == для левого операнда OldTagName и правого операнда OtherOldTagName.

AST · строки 38–41

```
40 Возвращает OldTagName == OtherOldTagName
```

<a id="sym-1431995"></a>

## FGameplayTagRedirectors::Get

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 48 · prototype

```
FGameplayTagRedirectors & FGameplayTagRedirectors::Get()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431815)

<a id="sym-1431996"></a>

## FGameplayTagRedirectors::RedirectTag

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 51 · prototype

```
bool FGameplayTagRedirectors::RedirectTag(const FName & InTagName,FGameplayTag & OutTag) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431819)

Комментарий исходника

```
Sees if the tag name should be redirected to a different tag, returns false if there is no active redirect
```

<a id="sym-1431997"></a>

## FGameplayTagRedirectors::AddRedirectsFromSource

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 54 · prototype

```
void FGameplayTagRedirectors::AddRedirectsFromSource(const struct FGameplayTagSource * Source)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431817)

Комментарий исходника

```
Adds redirects from the specified source. Faster than refreshing the entire list
```

<a id="sym-1431998"></a>

## FGameplayTagRedirectors::RefreshTagRedirects

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 57 · prototype

```
void FGameplayTagRedirectors::RefreshTagRedirects()
```

[Разбор связанной реализации](symbols-1432.md#sym-1431818)

Комментарий исходника

```
Refreshes the redirect map after a config change
```

<a id="sym-1431999"></a>

## FGameplayTagRedirectors::Hash

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 61 · prototype

```
void FGameplayTagRedirectors::Hash(FBlake3 & Hasher)
```

[Разбор связанной реализации](symbols-1432.md#sym-1431821)

Комментарий исходника

```
Update the hasher with a deterministic hash of the existing redirects. Used for e.g. IncrementalCook keys.
```

<a id="sym-1432000"></a>

## FGameplayTagRedirectors::FindRedirectorsFromTargetTagName

Source/Runtime/GameplayTags/Public/GameplayTagRedirectors.h, строка 68 · prototype

```
bool FGameplayTagRedirectors::FindRedirectorsFromTargetTagName(const FName & TargetTagName,TArray<FName> & SourceTagNames) const
```

[Разбор связанной реализации](symbols-1432.md#sym-1431822)

Комментарий исходника

```
Find all source tag names from a target tag name. Only used in the cook so far. 
The reverse lookup is done with a loop, there is nothing to make it fast so used only if you have to. Or better, 
make a reverse lookup structure!
```

