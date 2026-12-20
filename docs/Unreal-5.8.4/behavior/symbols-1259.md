# Записи 1258001–1259000

[По модулям](README.md) · [Предыдущий том](symbols-1258.md) · [Следующий том](symbols-1260.md)

<a id="sym-1258001"></a>

## FPropertyTag::SerializeTaggedProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 78 · prototype

```
UE_INTERNAL void FPropertyTag::SerializeTaggedProperty(FStructuredArchive::FSlot Slot,FProperty * Property,uint8 * Value,const uint8 * Defaults) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1258002"></a>

## FPropertyTagScope::FPropertyTagScope

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 87 · function

```
FPropertyTagScope::FPropertyTagScope(const FPropertyTag * InCurrentPropertyTag)
```

AST · строки 87–91

```
88 Инициализирует — : PropertyTagToRestore(CurrentPropertyTag)
90 Записывает в CurrentPropertyTag значение InCurrentPropertyTag
```

<a id="sym-1258003"></a>

## FPropertyTagScope::~FPropertyTagScope

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 93 · function

```
FPropertyTagScope::~FPropertyTagScope()
```

Выполняет присваивание CurrentPropertyTag из PropertyTagToRestore. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в CurrentPropertyTag значение PropertyTagToRestore
```

<a id="sym-1258004"></a>

## FPropertyTagScope::GetCurrentPropertyTag

Source/Runtime/CoreUObject/Public/UObject/PropertyTag.h, строка 98 · function

```
UE_FORCEINLINE_HINT const FPropertyTag * FPropertyTagScope::GetCurrentPropertyTag()
```

Границы Ctags · строки 98–101

```
100 Возвращает CurrentPropertyTag
```

<a id="sym-1258005"></a>

## FPropertyTempVal::FPropertyTempVal

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 18 · prototype

```
FPropertyTempVal::FPropertyTempVal(FProperty * InProp)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246226)

<a id="sym-1258006"></a>

## FPropertyTempVal::~FPropertyTempVal

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 19 · prototype

```
FPropertyTempVal::~FPropertyTempVal()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246227)

<a id="sym-1258007"></a>

## FPropertyTempVal::FPropertyTempVal

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 22 · prototype

```
FPropertyTempVal::FPropertyTempVal(const FPropertyTempVal &)
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1258008"></a>

## FPropertyTempVal::operator =

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 23 · prototype

```
FPropertyTempVal & FPropertyTempVal::operator =(const FPropertyTempVal &)
```

Явное объявление · строки 23–23

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1258009"></a>

## FPropertyTempVal::Serialize

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 26 · prototype

```
void FPropertyTempVal::Serialize(FArchive & Ar,const void * Defaults=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246228)

Комментарий исходника

```
Serializes the instance
```

<a id="sym-1258010"></a>

## FPropertyTempVal::ExportText

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 29 · prototype

```
void FPropertyTempVal::ExportText(FString & ValueStr,const void * Defaults=nullptr,UObject * Parent=nullptr,int32 PortFlags=0,UObject * ExportRootScope=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246229)

Комментарий исходника

```
Exports the text of the instance
```

<a id="sym-1258011"></a>

## FPropertyTempVal::Get

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 32 · function

```
UE_FORCEINLINE_HINT void * FPropertyTempVal::Get()
```

AST · строки 32–35

```
34 Возвращает Value
```

<a id="sym-1258012"></a>

## FPropertyTempVal::Get

Source/Runtime/CoreUObject/Public/UObject/PropertyTempVal.h, строка 38 · function

```
UE_FORCEINLINE_HINT const void * FPropertyTempVal::Get() const
```

AST · строки 38–41

```
40 Возвращает Value
```

<a id="sym-1258013"></a>

## UE::FPropertyTypeName::FPropertyTypeName

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 48 · prototype

```
UE::FPropertyTypeName::FPropertyTypeName()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258014"></a>

## UE::FPropertyTypeName::FPropertyTypeName

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 50 · prototype

```
UE_API UE::FPropertyTypeName::FPropertyTypeName(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246251)

<a id="sym-1258015"></a>

## UE::FPropertyTypeName::IsEmpty

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 52 · function

```
bool UE::FPropertyTypeName::IsEmpty() const
```

Результат определяет оператор == для левого операнда Index и правого операнда 0.

AST · строки 52–55

```
54 Возвращает Index == 0
```

<a id="sym-1258016"></a>

## UE::FPropertyTypeName::GetName

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 63 · prototype

```
UE_API FName UE::FPropertyTypeName::GetName() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246252)

Комментарий исходника

```
Returns the type at the root of this property type name.

Example: MapProperty(StructProperty(KeyStruct),EnumProperty(ByteEnum,ByteProperty))
- GetName() -> MapProperty
```

<a id="sym-1258017"></a>

## UE::FPropertyTypeName::GetParameterCount

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 71 · prototype

```
UE_API int32 UE::FPropertyTypeName::GetParameterCount() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246253)

Комментарий исходника

```
Returns the number of type parameters under the root of this property type name.

Example: MapProperty(StructProperty(KeyStruct),EnumProperty(ByteEnum,ByteProperty))
- GetParameterCount() -> 2
```

<a id="sym-1258018"></a>

## UE::FPropertyTypeName::GetParameter

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 82 · prototype

```
UE_API FPropertyTypeName UE::FPropertyTypeName::GetParameter(int32 ParamIndex) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246254)

Комментарий исходника

```
Returns the indexed parameter under the root of this property type name.

An out-of-bounds index will return an empty type name.

Example: MapProperty(StructProperty(KeyStruct),EnumProperty(ByteEnum,ByteProperty))
- GetParameter(0) -> StructProperty(KeyStruct)
- GetParameter(1) -> EnumProperty(ByteEnum,ByteProperty)
```

<a id="sym-1258019"></a>

## UE::FPropertyTypeName::GetParameterName

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 93 · function

```
FName UE::FPropertyTypeName::GetParameterName(int32 ParamIndex) const
```

AST · строки 93–96

```
95 Возвращает GetParameter(ParamIndex).GetName()
```

<a id="sym-1258020"></a>

## UE::FPropertyTypeName::Reset

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 101 · function

```
void UE::FPropertyTypeName::Reset()
```

Выполняет присваивание Index из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в Index значение 0
```

<a id="sym-1258021"></a>

## UE::FPropertyTypeName::IsStruct

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 107 · prototype

```
UE_API bool UE::FPropertyTypeName::IsStruct(FName StructName) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246255)

Комментарий исходника

```
Returns true if this is StructProperty with a first parameter of StructName.
```

<a id="sym-1258022"></a>

## UE::FPropertyTypeName::IsEnum

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 109 · prototype

```
UE_API bool UE::FPropertyTypeName::IsEnum(FName EnumName) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246256)

Комментарий исходника

```
Returns true if this is EnumProperty or ByteProperty with a first parameter of EnumName.
```

<a id="sym-1258023"></a>

## UE::FPropertyTypeNameBuilder::AddName

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 154 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::AddName(FName Name)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246266)

Комментарий исходника

```
Add a name without any type parameters.
```

<a id="sym-1258024"></a>

## UE::FPropertyTypeNameBuilder::AddGuid

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 157 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::AddGuid(const FGuid & Guid)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246267)

Комментарий исходника

```
Add a guid in the format DigitsWithHyphensLower.
```

<a id="sym-1258025"></a>

## UE::FPropertyTypeNameBuilder::AddPath

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 160 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::AddPath(const UField * Field)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246268)

Комментарий исходника

```
Add a path in the format ObjectName(/Path/Name,Outer0,Outer1,Outer2)
```

<a id="sym-1258026"></a>

## UE::FPropertyTypeNameBuilder::AddType

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 163 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::AddType(FPropertyTypeName Name)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246269)

Комментарий исходника

```
Add a type name with its parameters.
```

<a id="sym-1258027"></a>

## UE::FPropertyTypeNameBuilder::BeginParameters

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 166 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::BeginParameters()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246264)

Комментарий исходника

```
Mark the beginning of the type parameters for the last added type.
```

<a id="sym-1258028"></a>

## UE::FPropertyTypeNameBuilder::EndParameters

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 169 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::EndParameters()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246265)

Комментарий исходника

```
Mark the end of the type parameters for the matching begin.
```

<a id="sym-1258029"></a>

## UE::FPropertyTypeNameBuilder::Build

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 172 · prototype

```
UE_API FPropertyTypeName UE::FPropertyTypeNameBuilder::Build() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246272)

Комментарий исходника

```
Build from the types that have been added.
```

<a id="sym-1258030"></a>

## UE::FPropertyTypeNameBuilder::Reset

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 175 · prototype

```
UE_API void UE::FPropertyTypeNameBuilder::Reset()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246273)

Комментарий исходника

```
Resets the builder to allow it to be reused.
```

<a id="sym-1258031"></a>

## UE::FPropertyTypeNameBuilder::TryParse

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 185 · prototype

```
UE_API bool UE::FPropertyTypeNameBuilder::TryParse(FStringView Name)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246270)

Комментарий исходника

```
Try to parse and add a complete type name with its type parameters.

Builder is restored to its previous state when parsing fails.

@param Name A name in the format returned by operator<<(FStringBuilderBase&, const FPropertyTypeName&).
@return true if a name was parsed into the builder, false on failure.
```

<a id="sym-1258032"></a>

## UE::begin

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 188 · function

```
UE_REWRITE auto UE::begin(const FPropertyTypeNameBuilder & Builder)
```

Возвращает результат Builder.Nodes.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает Builder.Nodes.begin()
```

<a id="sym-1258033"></a>

## UE::end

Source/Runtime/CoreUObject/Public/UObject/PropertyTypeName.h, строка 189 · function

```
UE_REWRITE auto UE::end(const FPropertyTypeNameBuilder & Builder)
```

Возвращает результат Builder.Nodes.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает Builder.Nodes.end()
```

<a id="sym-1258034"></a>

## FPropertyVisitorInfo::FPropertyVisitorInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 33 · function

```
FPropertyVisitorInfo::FPropertyVisitorInfo(const FProperty * InProperty,int32 InIndex=INDEX_NONE,EPropertyVisitorInfoType InPropertyInfo=EPropertyVisitorInfoType::None,const UStruct * InParentStructType=nullptr)
```

AST · строки 33–43

```
38 Инициализирует — : Property(InProperty) , ParentStructType(InParentStructType) , Index(InIndex) , PropertyInfo(InPropertyInfo)
42 Пустое тело функции.
```

<a id="sym-1258035"></a>

## FPropertyVisitorInfo::FPropertyVisitorInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 45 · function

```
FPropertyVisitorInfo::FPropertyVisitorInfo(const FProperty * InProperty,const UStruct * InParentStructType)
```

AST · строки 45–49

```
46 Инициализирует — : Property(InProperty) , ParentStructType(InParentStructType)
48 Пустое тело функции.
```

<a id="sym-1258036"></a>

## FPropertyVisitorInfo::FPropertyVisitorInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 51 · prototype

```
FPropertyVisitorInfo::FPropertyVisitorInfo(const FPropertyVisitorInfo &)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258037"></a>

## FPropertyVisitorInfo::FPropertyVisitorInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 52 · prototype

```
FPropertyVisitorInfo::FPropertyVisitorInfo(FPropertyVisitorInfo &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258038"></a>

## FPropertyVisitorInfo::operator =

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 54 · prototype

```
FPropertyVisitorInfo & FPropertyVisitorInfo::operator =(const FPropertyVisitorInfo &)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258039"></a>

## FPropertyVisitorInfo::operator =

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 55 · prototype

```
FPropertyVisitorInfo & FPropertyVisitorInfo::operator =(FPropertyVisitorInfo &&)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258040"></a>

## FPropertyVisitorInfo::Identical

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 57 · prototype

```
bool FPropertyVisitorInfo::Identical(const FPropertyVisitorInfo & Other) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246283)

<a id="sym-1258041"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 60 · function

```
bool operator ==(const FPropertyVisitorInfo & A,const FPropertyVisitorInfo & B)
```

AST · строки 60–63

```
62 Возвращает A.Property == B.Property && A.PropertyInfo == B.PropertyInfo && A.Index == B.Index
```

<a id="sym-1258042"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 64 · function

```
bool operator !=(const FPropertyVisitorInfo & A,const FPropertyVisitorInfo & B)
```

AST · строки 64–67

```
66 Возвращает !(A == B)
```

<a id="sym-1258043"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 69 · function

```
uint32 GetTypeHash(const FPropertyVisitorInfo & A)
```

AST · строки 69–72

```
71 Возвращает HashCombine(HashCombine(GetTypeHash(A.Property), GetTypeHash(A.PropertyInfo)), GetTypeHash(A.Index))
```

<a id="sym-1258044"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 99 · prototype

```
FPropertyVisitorPath::FPropertyVisitorPath()
```

Явное объявление · строки 99–99

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258045"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 100 · function

```
FPropertyVisitorPath::FPropertyVisitorPath(TFunction<void (const FPropertyVisitorInfo &)> InOnPushFunc,TFunction<void (const FPropertyVisitorInfo &)> InOnPopFunc)
```

AST · строки 100–104

```
101 Инициализирует — : OnPushFunc(InOnPushFunc) , OnPopFunc(InOnPopFunc)
103 Пустое тело функции.
```

<a id="sym-1258046"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 106 · prototype

```
FPropertyVisitorPath::FPropertyVisitorPath(const FPropertyVisitorPath &)
```

Явное объявление · строки 106–106

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258047"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 107 · prototype

```
FPropertyVisitorPath::FPropertyVisitorPath(FPropertyVisitorPath &&)
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258048"></a>

## FPropertyVisitorPath::operator =

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 109 · prototype

```
FPropertyVisitorPath & FPropertyVisitorPath::operator =(const FPropertyVisitorPath &)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258049"></a>

## FPropertyVisitorPath::operator =

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 110 · prototype

```
FPropertyVisitorPath & FPropertyVisitorPath::operator =(FPropertyVisitorPath &&)
```

Явное объявление · строки 110–110

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258050"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 112 · function

```
FPropertyVisitorPath::FPropertyVisitorPath(const FPropertyVisitorInfo & Info)
```

Передаёт управление Push с аргументами Info. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает Push(Info)
```

<a id="sym-1258051"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 117 · function

```
FPropertyVisitorPath::FPropertyVisitorPath(TArrayView<const FPropertyVisitorInfo> InPath)
```

Выполняет присваивание Path из InPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в Path значение InPath
```

<a id="sym-1258052"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 122 · prototype

```
FPropertyVisitorPath::FPropertyVisitorPath(const FPropertyChangedEvent & PropertyEvent,const FEditPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246285)

<a id="sym-1258053"></a>

## FPropertyVisitorPath::FPropertyVisitorPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 123 · prototype

```
FPropertyVisitorPath::FPropertyVisitorPath(const FArchiveSerializedPropertyChain & PropertyChain)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246286)

<a id="sym-1258054"></a>

## FPropertyVisitorPath::Push

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 125 · function

```
void FPropertyVisitorPath::Push(const FPropertyVisitorInfo & Info)
```

AST · строки 125–132

```
127 Вызывает Path.Push(Info)
128 Если (OnPushFunc)
130   Вызывает OnPushFunc(Info)
```

<a id="sym-1258055"></a>

## FPropertyVisitorPath::Pop

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 134 · function

```
FPropertyVisitorInfo FPropertyVisitorPath::Pop()
```

AST · строки 134–142

```
136 Объявляет — FPropertyVisitorInfo Info = Path.Pop(EAllowShrinking::No);
137 Если (OnPopFunc)
139   Вызывает OnPopFunc(Info)
141 Возвращает MoveTemp(Info)
```

<a id="sym-1258056"></a>

## FPropertyVisitorPath::Num

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 144 · function

```
int32 FPropertyVisitorPath::Num() const
```

Возвращает результат Path.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает Path.Num()
```

<a id="sym-1258057"></a>

## FPropertyVisitorPath::Top

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 149 · function

```
FPropertyVisitorInfo & FPropertyVisitorPath::Top()
```

Возвращает результат Path.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 149–152

```
151 Возвращает Path.Top()
```

<a id="sym-1258058"></a>

## FPropertyVisitorPath::Top

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 154 · function

```
const FPropertyVisitorInfo & FPropertyVisitorPath::Top() const
```

Возвращает результат Path.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 154–157

```
156 Возвращает Path.Top()
```

<a id="sym-1258059"></a>

## FPropertyVisitorPath::GetPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 159 · function

```
const TArray<FPropertyVisitorInfo> & FPropertyVisitorPath::GetPath() const
```

Границы Ctags · строки 159–162

```
161 Возвращает Path
```

<a id="sym-1258060"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 164 · function

```
bool operator ==(const FPropertyVisitorPath & A,const FPropertyVisitorPath & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 164–167

```
166 Возвращает A.Path == B.Path
```

<a id="sym-1258061"></a>

## operator !=

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 168 · function

```
bool operator !=(const FPropertyVisitorPath & A,const FPropertyVisitorPath & B)
```

AST · строки 168–171

```
170 Возвращает !(A == B)
```

<a id="sym-1258062"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 173 · function

```
uint32 GetTypeHash(const FPropertyVisitorPath & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает GetTypeHash(A.Path)
```

<a id="sym-1258063"></a>

## FPropertyVisitorPath::ToString

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 178 · prototype

```
FString FPropertyVisitorPath::ToString(const TCHAR * Separator=TEXT (".")) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246287)

<a id="sym-1258064"></a>

## FPropertyVisitorPath::ToString

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 179 · prototype

```
void FPropertyVisitorPath::ToString(FStringBuilderBase & Out,const TCHAR * Separator=TEXT (".")) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246288)

<a id="sym-1258065"></a>

## FPropertyVisitorPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 180 · prototype

```
void FPropertyVisitorPath::AppendString(FStringBuilderBase & Out,const TCHAR * Separator=TEXT (".")) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246289)

<a id="sym-1258066"></a>

## FPropertyVisitorPath::Contained

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 188 · prototype

```
bool FPropertyVisitorPath::Contained(const FPropertyVisitorPath & OtherPath,bool * bIsEqual=nullptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246290)

Комментарий исходника

```
Is this property path contained in the specified one
@param OtherPath property path to check if it is contained in
@param bIsEqual optional parameter to know if it fully match
@return true if it is contained in the specified path
```

<a id="sym-1258067"></a>

## FPropertyVisitorPath::GetPropertyDataPtr

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 195 · prototype

```
void * FPropertyVisitorPath::GetPropertyDataPtr(UObject * Object) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246291)

Комментарий исходника

```
Retrieves the data using the specified root object
@param Object to search into
@return
```

<a id="sym-1258068"></a>

## FPropertyVisitorPath::GetRootIterator

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 204 · function

```
Iterator FPropertyVisitorPath::GetRootIterator() const
```

Возвращает результат Iterator с аргументами Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает Iterator(Path)
```

<a id="sym-1258069"></a>

## FPropertyVisitorPath::InvalidIterator

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 213 · prototype

```
Iterator FPropertyVisitorPath::InvalidIterator()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246284)

Комментарий исходника

```
Invalid iterator pointing to an empty path
@return an iterator to an empty path
```

<a id="sym-1258070"></a>

## FPropertyVisitorPath::ToSerializedPropertyChain

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 222 · prototype

```
FArchiveSerializedPropertyChain FPropertyVisitorPath::ToSerializedPropertyChain() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246292)

Комментарий исходника

```
Converts path to an archive serialized property chain
This method useful when APIs like in the FOverridableManager are taking in a
FArchiveSerializedPropertyChain parameter and would like to use them.
It is used in many places in the FProperty::ImportText
@return the archive serialized property chain built from the property path
```

<a id="sym-1258071"></a>

## FPropertyVisitorScope::FPropertyVisitorScope

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 233 · function

```
FPropertyVisitorScope::FPropertyVisitorScope(FPropertyVisitorPath & InPath,const FPropertyVisitorInfo & Info)
```

AST · строки 233–237

```
234 Инициализирует — : Path(InPath)
236 Вызывает Path.Push(Info)
```

<a id="sym-1258072"></a>

## FPropertyVisitorScope::~FPropertyVisitorScope

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 239 · function

```
FPropertyVisitorScope::~FPropertyVisitorScope()
```

Передаёт управление Path.Pop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает Path.Pop()
```

<a id="sym-1258073"></a>

## FPropertyVisitorData::FPropertyVisitorData

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 250 · function

```
FPropertyVisitorData::FPropertyVisitorData(void * InPropertyData,void * InParentStructData)
```

AST · строки 250–253

```
251 Инициализирует — : PropertyData(InPropertyData) , ParentStructData(InParentStructData)
253 Пустое тело функции.
```

<a id="sym-1258074"></a>

## FPropertyVisitorData::VisitPropertyData

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 256 · function

```
FPropertyVisitorData FPropertyVisitorData::VisitPropertyData(void * InPropertyData) const
```

Возвращает результат FPropertyVisitorData с аргументами InPropertyData, ParentStructData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает FPropertyVisitorData(InPropertyData, ParentStructData)
```

<a id="sym-1258075"></a>

## FPropertyVisitorContext::FPropertyVisitorContext

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 277 · function

```
FPropertyVisitorContext::FPropertyVisitorContext(FPropertyVisitorPath & InPath,const FPropertyVisitorData & InData,const EScope InScope=EScope::All)
```

AST · строки 277–281

```
278 Инициализирует — : Path(InPath) , Data(InData) , Scope(InScope)
281 Пустое тело функции.
```

<a id="sym-1258076"></a>

## FPropertyVisitorContext::VisitPropertyData

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 284 · function

```
FPropertyVisitorContext FPropertyVisitorContext::VisitPropertyData(void * InPropertyData) const
```

AST · строки 284–288

```
286 Объявляет — FPropertyVisitorData PropertyData = Data.VisitPropertyData(InPropertyData);
287 Возвращает FPropertyVisitorContext(Path, PropertyData, Scope)
```

<a id="sym-1258077"></a>

## PropertyVisitorHelpers::Private::ResolveVisitedPathInfo

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 302 · function

```
void * PropertyVisitorHelpers::Private::ResolveVisitedPathInfo(const Type * This,void * Data,const FPropertyVisitorInfo & Info)
```

Возвращает результат This->ResolveVisitedPathInfo с аргументами Data, Info. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает This->ResolveVisitedPathInfo(Data, Info)
```

<a id="sym-1258078"></a>

## PropertyVisitorHelpers::ResolveVisitedPath

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 314 · function

```
void * PropertyVisitorHelpers::ResolveVisitedPath(const Type * RootObject,void * RootData,const FPropertyVisitorPath & Path)
```

AST · строки 314–328

```
316 Объявляет — void* FoundPropertyData = nullptr;
317 Если (const TArray<FPropertyVisitorInfo>& PathArray = Path.GetPath(); PathArray.Num() > 0)
320   Записывает в FoundPropertyData значение Private::ResolveVisitedPathInfo(RootObject, RootData, PathArray[0])
321   Цикл — for (int32 PathIndex = 1; FoundPropertyData && PathIndex < PathArray.Num(); ++PathIndex)
323     Объявляет — const FPropertyVisitorInfo& PreviousInfo = PathArray[PathIndex - 1];
324     Записывает в FoundPropertyData значение Private::ResolveVisitedPathInfo(PreviousInfo.Property, FoundPropertyData, PathArray[PathIndex])
327 Возвращает FoundPropertyData
```

<a id="sym-1258079"></a>

## PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 335 · function

```
void * PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic(Type * This,FPropertyVisitorPath & Path,void * Data,const FPropertyVisitorInfo & Info)
```

AST · строки 335–362

```
337 Объявляет — void* FoundInnerData = nullptr;
339 Объявляет — FPropertyVisitorData VisitorData(Data, /*ParentStructData*/nullptr);
341 Объявляет — FPropertyVisitorContext Context(Path, VisitorData);
342 Вызывает This->Visit(Context, [&FoundInnerData, &Info, InnerPathDepth = Path.Num() + 1](const FPropertyVisitorContext& Context) { const FPropertyVisitorPath& InnerPath = Context.Path; const FPropertyVisitorData& InnerVisitorData = Context.Data; if (InnerPath.Num() < InnerPathDepth) { return EPropertyVisitorControlFlow::StepInto; } void* InnerData = InnerVisitorData.PropertyData; if (Info == InnerPath.Top()) { FoundInnerData = InnerData; return EPropertyVisitorControlFlow::Stop; } return EPropertyVisitorControlFlow::StepOver; })
361 Возвращает FoundInnerData
```

<a id="sym-1258080"></a>

## PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic::__anon47a864100102

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 343 · function

```
PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic::__anon47a864100102(const FPropertyVisitorContext& Context)
```

Лямбда AST · строки 343–360

```
342 Захват лямбды — [&FoundInnerData, &Info, InnerPathDepth = Path.Num() + 1]
344 Объявляет — const FPropertyVisitorPath& InnerPath = Context.Path;
345 Объявляет — const FPropertyVisitorData& InnerVisitorData = Context.Data;
347 Если (InnerPath.Num() < InnerPathDepth)
349   Возвращает EPropertyVisitorControlFlow::StepInto
352 Объявляет — void* InnerData = InnerVisitorData.PropertyData;
354 Если (Info == InnerPath.Top())
356   Записывает в FoundInnerData значение InnerData
357   Возвращает EPropertyVisitorControlFlow::Stop
359 Возвращает EPropertyVisitorControlFlow::StepOver
```

<a id="sym-1258081"></a>

## PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 364 · function

```
void * PropertyVisitorHelpers::ResolveVisitedPathInfo_Generic(Type * This,void * Data,const FPropertyVisitorInfo & Info)
```

AST · строки 364–368

```
366 Объявляет — FPropertyVisitorPath Path;
367 Возвращает ResolveVisitedPathInfo_Generic(This, Path, Data, Info)
```

<a id="sym-1258082"></a>

## PropertyVisitorHelpers::VisitProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 371 · prototype

```
EPropertyVisitorControlFlow PropertyVisitorHelpers::VisitProperty(const UStruct * PropertyOwner,const FProperty * Property,FPropertyVisitorPath & Path,const FPropertyVisitorData & InData,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorPath &,const FPropertyVisitorData &)> InFunc)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246293)

<a id="sym-1258083"></a>

## PropertyVisitorHelpers::VisitProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 374 · prototype

```
EPropertyVisitorControlFlow PropertyVisitorHelpers::VisitProperty(const UStruct * PropertyOwner,const FProperty * Property,FPropertyVisitorContext & Context,const TFunctionRef<EPropertyVisitorControlFlow (const FPropertyVisitorContext &)> InFunc)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246295)

Комментарий исходника

```
Visit the property from an instance.
```

<a id="sym-1258084"></a>

## PropertyVisitorHelpers::PathToString

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 377 · prototype

```
FString PropertyVisitorHelpers::PathToString(TArrayView<const FPropertyVisitorInfo> Path,const TCHAR * Separator=TEXT ("."))
```

[Разбор связанной реализации](symbols-1247.md#sym-1246296)

Комментарий исходника

```
Convert the given path to a string
```

<a id="sym-1258085"></a>

## PropertyVisitorHelpers::PathToString

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 378 · prototype

```
void PropertyVisitorHelpers::PathToString(TArrayView<const FPropertyVisitorInfo> Path,FStringBuilderBase & Out,const TCHAR * Separator=TEXT ("."))
```

[Разбор связанной реализации](symbols-1247.md#sym-1246297)

<a id="sym-1258086"></a>

## PropertyVisitorHelpers::PathAppendString

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 379 · prototype

```
void PropertyVisitorHelpers::PathAppendString(TArrayView<const FPropertyVisitorInfo> Path,FStringBuilderBase & Out,const TCHAR * Separator=TEXT ("."))
```

[Разбор связанной реализации](symbols-1247.md#sym-1246298)

<a id="sym-1258087"></a>

## PropertyVisitorHelpers::PathIsContainedWithin

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 387 · prototype

```
bool PropertyVisitorHelpers::PathIsContainedWithin(TArrayView<const FPropertyVisitorInfo> Path,TArrayView<const FPropertyVisitorInfo> OtherPath,bool * bIsEqual=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246299)

Комментарий исходника

```
Is this property path contained in the specified one
@param OtherPath property path to check if it is contained in
@param bIsEqual optional parameter to know if it fully match
@return true if it is contained in the specified path
```

<a id="sym-1258088"></a>

## PropertyVisitorHelpers::PathToSerializedPropertyChain

Source/Runtime/CoreUObject/Public/UObject/PropertyVisitor.h, строка 390 · prototype

```
FArchiveSerializedPropertyChain PropertyVisitorHelpers::PathToSerializedPropertyChain(TArrayView<const FPropertyVisitorInfo> Path)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246300)

Комментарий исходника

```
Convert the given path to a serialized property chain
```

<a id="sym-1258089"></a>

## TPropertyWithSetterAndGetter::TPropertyWithSetterAndGetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 15 · function

```
TPropertyWithSetterAndGetter::TPropertyWithSetterAndGetter(FFieldVariant InOwner,const PropertyCodegenParams & Prop)
```

AST · строки 15–20

```
16 Инициализирует — : PropertyBaseClass(InOwner, Prop) , SetterFunc(Prop.SetterFunc) , GetterFunc(Prop.GetterFunc)
19 Пустое тело функции.
```

<a id="sym-1258090"></a>

## TPropertyWithSetterAndGetter::TPropertyWithSetterAndGetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 24 · function

```
TPropertyWithSetterAndGetter::TPropertyWithSetterAndGetter(SetterFuncPtr InSetterFunc,GetterFuncPtr InGetterFunc,UE::CodeGen::ConstInit::FPropertyParams PropertyParams,ArgTypes &&...InArgs)
```

AST · строки 24–29

```
25 Инициализирует — : PropertyBaseClass(PropertyParams, Forward<ArgTypes>(InArgs)...) , SetterFunc(InSetterFunc) , GetterFunc(InGetterFunc)
28 Пустое тело функции.
```

<a id="sym-1258091"></a>

## TPropertyWithSetterAndGetter::HasSetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 32 · function

```
bool TPropertyWithSetterAndGetter::HasSetter() const
```

AST · строки 32–35

```
34 Возвращает !!SetterFunc
```

<a id="sym-1258092"></a>

## TPropertyWithSetterAndGetter::HasGetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 37 · function

```
bool TPropertyWithSetterAndGetter::HasGetter() const
```

AST · строки 37–40

```
39 Возвращает !!GetterFunc
```

<a id="sym-1258093"></a>

## TPropertyWithSetterAndGetter::HasSetterOrGetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 42 · function

```
bool TPropertyWithSetterAndGetter::HasSetterOrGetter() const
```

AST · строки 42–45

```
44 Возвращает !!SetterFunc || !!GetterFunc
```

<a id="sym-1258094"></a>

## TPropertyWithSetterAndGetter::CallSetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 47 · function

```
void TPropertyWithSetterAndGetter::CallSetter(void * Container,const void * InValue) const
```

AST · строки 47–51

```
49 Вызывает checkf(SetterFunc, TEXT("Calling a setter on %s but the property has no setter defined."), *PropertyBaseClass::GetFullName())
50 Вызывает SetterFunc(Container, InValue)
```

<a id="sym-1258095"></a>

## TPropertyWithSetterAndGetter::CallGetter

Source/Runtime/CoreUObject/Public/UObject/PropertyWithSetterAndGetter.h, строка 53 · function

```
void TPropertyWithSetterAndGetter::CallGetter(const void * Container,void * OutValue) const
```

AST · строки 53–57

```
55 Вызывает checkf(GetterFunc, TEXT("Calling a getter on %s but the property has no getter defined."), *PropertyBaseClass::GetFullName())
56 Вызывает GetterFunc(Container, OutValue)
```

<a id="sym-1258096"></a>

## UPropertyWrapper::UPropertyWrapper

Source/Runtime/CoreUObject/Public/UObject/PropertyWrapper.h, строка 27 · function

```
UPropertyWrapper::UPropertyWrapper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–30

```
28 Инициализирует — : Super(ObjectInitializer)
29 Пустое тело функции.
```

<a id="sym-1258097"></a>

## UPropertyWrapper::SetProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyWrapper.h, строка 36 · function

```
void UPropertyWrapper::SetProperty(FProperty * InProperty)
```

Выполняет присваивание DestProperty из InProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в DestProperty значение InProperty
```

<a id="sym-1258098"></a>

## UPropertyWrapper::GetProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyWrapper.h, строка 41 · function

```
FProperty * UPropertyWrapper::GetProperty()
```

AST · строки 41–44

```
43 Возвращает DestProperty
```

<a id="sym-1258099"></a>

## UPropertyWrapper::GetProperty

Source/Runtime/CoreUObject/Public/UObject/PropertyWrapper.h, строка 46 · function

```
const FProperty * UPropertyWrapper::GetProperty() const
```

AST · строки 46–49

```
48 Возвращает DestProperty
```

<a id="sym-1258100"></a>

## UMulticastDelegatePropertyWrapper::UMulticastDelegatePropertyWrapper

Source/Runtime/CoreUObject/Public/UObject/PropertyWrapper.h, строка 58 · function

```
UMulticastDelegatePropertyWrapper::UMulticastDelegatePropertyWrapper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–61

```
59 Инициализирует — : Super(ObjectInitializer)
60 Пустое тело функции.
```

<a id="sym-1258101"></a>

## UMulticastInlineDelegatePropertyWrapper::UMulticastInlineDelegatePropertyWrapper

Source/Runtime/CoreUObject/Public/UObject/PropertyWrapper.h, строка 70 · function

```
UMulticastInlineDelegatePropertyWrapper::UMulticastInlineDelegatePropertyWrapper(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–73

```
71 Инициализирует — : Super(ObjectInitializer)
72 Пустое тело функции.
```

<a id="sym-1258102"></a>

## FPurgingReferenceCollector::HasObjectToPurge

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 11 · function

```
bool FPurgingReferenceCollector::HasObjectToPurge() const
```

AST · строки 11–14

```
13 Возвращает ObjectsToPurge.Num() > 0
```

<a id="sym-1258103"></a>

## FPurgingReferenceCollector::AddObjectToPurge

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 16 · function

```
void FPurgingReferenceCollector::AddObjectToPurge(const UObject * Object)
```

Передаёт управление ObjectsToPurge.Add с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ObjectsToPurge.Add(Object)
```

<a id="sym-1258104"></a>

## FPurgingReferenceCollector::IsIgnoringArchetypeRef

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 21 · function

```
bool FPurgingReferenceCollector::IsIgnoringArchetypeRef() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-1258105"></a>

## FPurgingReferenceCollector::IsIgnoringTransient

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 26 · function

```
bool FPurgingReferenceCollector::IsIgnoringTransient() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–29

```
28 Возвращает false
```

<a id="sym-1258106"></a>

## FPurgingReferenceCollector::HandleObjectReference

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 32 · function

```
void FPurgingReferenceCollector::HandleObjectReference(UObject * & Object,const UObject * ReferencingObject,const FProperty * ReferencingProperty)
```

Передаёт управление ConditionalPurgeObject с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает ConditionalPurgeObject(Object)
```

<a id="sym-1258107"></a>

## FPurgingReferenceCollector::HandleObjectReferences

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 37 · function

```
void FPurgingReferenceCollector::HandleObjectReferences(UObject ** InObjects,const int32 ObjectNum,const UObject * InReferencingObject,const FProperty * InReferencingProperty)
```

AST · строки 37–44

```
39 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < ObjectNum; ++ObjectIndex)
41   Объявляет — UObject*& Object = InObjects[ObjectIndex];
42   Вызывает ConditionalPurgeObject(Object)
```

<a id="sym-1258108"></a>

## FPurgingReferenceCollector::ConditionalPurgeObject

Source/Runtime/CoreUObject/Public/UObject/PurgingReferenceCollector.h, строка 46 · function

```
void FPurgingReferenceCollector::ConditionalPurgeObject(UObject * & Object)
```

AST · строки 46–52

```
48 Если (ObjectsToPurge.Contains(Object))
50   Записывает в Object значение nullptr
```

<a id="sym-1258109"></a>

## SetIncrementalReachabilityAnalysisEnabled

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 19 · prototype

```
void SetIncrementalReachabilityAnalysisEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243601)

Комментарий исходника

```
Enables or disables incremental reachability analysis.

@param	bEnabled True if incremental reachability analysis is to be enabled
```

<a id="sym-1258110"></a>

## GetIncrementalReachabilityAnalysisEnabled

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 24 · prototype

```
bool GetIncrementalReachabilityAnalysisEnabled()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243602)

Комментарий исходника

```
Returns true if incremental reachability analysis is enabled
```

<a id="sym-1258111"></a>

## SetReachabilityAnalysisTimeLimit

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 31 · prototype

```
void SetReachabilityAnalysisTimeLimit(float TimeLimitSeconds)
```

[Разбор связанной реализации](symbols-1244.md#sym-1243603)

Комментарий исходника

```
Sets time limit for incremental rachability analysis (if enabled).

@param	TimeLimitSeconds Time limit (in seconds) for incremental raachability analysis
```

<a id="sym-1258112"></a>

## GetReachabilityAnalysisTimeLimit

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 38 · prototype

```
float GetReachabilityAnalysisTimeLimit()
```

[Разбор связанной реализации](symbols-1244.md#sym-1243604)

Комментарий исходника

```
Returns the time limit for incremental rachability analysis.

@return	time limit (in seconds) for incremental rachability analysis.
```

<a id="sym-1258113"></a>

## UE::GC::Private::FIterationTimerStat::operator +=

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 65 · function

```
double UE::GC::Private::FIterationTimerStat::operator +=(double ElapsedTime)
```

AST · строки 65–75

```
67 Объявляет — int32 IterationIndex = NumIterations++;
68 Обновляет Total операцией += с ElapsedTime
69 Если (ElapsedTime > Max)
71   Записывает в Max значение ElapsedTime
72   Записывает в SlowestIteration значение IterationIndex
74 Возвращает Total
```

<a id="sym-1258114"></a>

## UE::GC::Private::FIterationTimerStat::ToString

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 77 · prototype

```
FString UE::GC::Private::FIterationTimerStat::ToString() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246332)

<a id="sym-1258115"></a>

## UE::GC::Private::FStats::DumpToLog

Source/Runtime/CoreUObject/Public/UObject/ReachabilityAnalysis.h, строка 121 · prototype

```
void UE::GC::Private::FStats::DumpToLog()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246333)

<a id="sym-1258116"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 61 · prototype

```
ENUM_CLASS_FLAGS(EReferenceChainSearchMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1258117"></a>

## FReferenceChainSearch::TReferenceInfo::TReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 97 · function

```
FReferenceChainSearch::TReferenceInfo::TReferenceInfo()
```

AST · строки 97–100

```
98 Инициализирует — : Type(EReferenceType::Unknown)
99 Пустое тело функции.
```

<a id="sym-1258118"></a>

## FReferenceChainSearch::TReferenceInfo::TReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 103 · function

```
FReferenceChainSearch::TReferenceInfo::TReferenceInfo(T * InObject)
```

AST · строки 103–107

```
104 Инициализирует — : Object(InObject) , Type(EReferenceType::Unknown)
106 Пустое тело функции.
```

<a id="sym-1258119"></a>

## FReferenceChainSearch::TReferenceInfo::TReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 110 · function

```
FReferenceChainSearch::TReferenceInfo::TReferenceInfo(T * InObject,EReferenceType InType,FString InReferencerName,TConstArrayView<uint64> InStackFrames={} )
```

AST · строки 110–121

```
116 Инициализирует — : Object(InObject) , StackFrames(InStackFrames) , Type(InType) , ReferencerName(MoveTemp(InReferencerName))
120 Пустое тело функции.
```

<a id="sym-1258120"></a>

## FReferenceChainSearch::TReferenceInfo::TReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 123 · prototype

```
FReferenceChainSearch::TReferenceInfo::TReferenceInfo(TReferenceInfo &&)
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258121"></a>

## FReferenceChainSearch::TReferenceInfo::operator =

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 124 · prototype

```
TReferenceInfo & FReferenceChainSearch::TReferenceInfo::operator =(TReferenceInfo &&)
```

Явное объявление · строки 124–124

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258122"></a>

## FReferenceChainSearch::TReferenceInfo::operator ==

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 126 · function

```
bool FReferenceChainSearch::TReferenceInfo::operator ==(const TReferenceInfo & Other) const
```

Результат определяет оператор == для левого операнда Object и правого операнда Other.Object.

AST · строки 126–129

```
128 Возвращает Object == Other.Object
```

<a id="sym-1258123"></a>

## FReferenceChainSearch::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 131 · function

```
uint32 FReferenceChainSearch::GetTypeHash(const TReferenceInfo & Info)
```

Возвращает результат GetTypeHash с аргументами Info.Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает GetTypeHash(Info.Object)
```

<a id="sym-1258124"></a>

## FReferenceChainSearch::TReferenceInfo::ToString

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 137 · function

```
FString FReferenceChainSearch::TReferenceInfo::ToString() const
```

AST · строки 137–155

```
139 Если (Type == EReferenceType::Property)
141   Возвращает FString::Printf(TEXT("->%s"), *ReferencerName)
143 Иначе
143   Если (Type == EReferenceType::AddReferencedObjects)
145     Если (!ReferencerName.IsEmpty())
147       Возвращает FString::Printf(TEXT("::AddReferencedObjects(): %s"), *ReferencerName)
149     Иначе
151       Возвращает TEXT("::AddReferencedObjects()")
154 Возвращает FString()
```

<a id="sym-1258125"></a>

## FReferenceChainSearch::FGraphNode::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 176 · function

```
int64 FReferenceChainSearch::FGraphNode::GetAllocatedSize() const
```

AST · строки 176–179

```
178 Возвращает ReferencedObjects.GetAllocatedSize() + ReferencedByObjects.GetAllocatedSize()
```

<a id="sym-1258126"></a>

## FReferenceChainSearch::FReferenceChain::FillReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 197 · prototype

```
void FReferenceChainSearch::FReferenceChain::FillReferenceInfo()
```

Комментарий исходника

```
Fills this chain with extended reference info for each node
```

<a id="sym-1258127"></a>

## FReferenceChainSearch::FReferenceChain::FReferenceChain

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 200 · function

```
FReferenceChainSearch::FReferenceChain::FReferenceChain()
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1258128"></a>

## FReferenceChainSearch::FReferenceChain::FReferenceChain

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 201 · function

```
FReferenceChainSearch::FReferenceChain::FReferenceChain(int32 ReserveDepth)
```

Передаёт управление Nodes.Reserve с аргументами ReserveDepth. Сам вызов записан как отдельная инструкция.

AST · строки 201–204

```
203 Вызывает Nodes.Reserve(ReserveDepth)
```

<a id="sym-1258129"></a>

## FReferenceChainSearch::FReferenceChain::FReferenceChain

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 206 · function

```
FReferenceChainSearch::FReferenceChain::FReferenceChain(FGraphNode * InTargetNode,TArray<FGraphNode * > InNodes,TArray<const FNodeReferenceInfo * > InReferenceInfos)
```

AST · строки 206–211

```
207 Инициализирует — : TargetNode(InTargetNode) , Nodes(MoveTemp(InNodes)) , ReferenceInfos(MoveTemp(InReferenceInfos))
210 Пустое тело функции.
```

<a id="sym-1258130"></a>

## FReferenceChainSearch::FReferenceChain::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 213 · function

```
int64 FReferenceChainSearch::FReferenceChain::GetAllocatedSize() const
```

AST · строки 213–216

```
215 Возвращает Nodes.GetAllocatedSize() + ReferenceInfos.GetAllocatedSize()
```

<a id="sym-1258131"></a>

## FReferenceChainSearch::FReferenceChain::AddNode

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 219 · function

```
void FReferenceChainSearch::FReferenceChain::AddNode(FGraphNode * InNode)
```

Передаёт управление Nodes.Add с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает Nodes.Add(InNode)
```

<a id="sym-1258132"></a>

## FReferenceChainSearch::FReferenceChain::InsertNode

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 223 · function

```
void FReferenceChainSearch::FReferenceChain::InsertNode(FGraphNode * InNode)
```

Передаёт управление Nodes.Insert с аргументами InNode, 0. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает Nodes.Insert(InNode, 0)
```

<a id="sym-1258133"></a>

## FReferenceChainSearch::FReferenceChain::GetNode

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 228 · function

```
FGraphNode * FReferenceChainSearch::FReferenceChain::GetNode(int32 NodeIndex) const
```

Возвращает результат индексирования Nodes значением NodeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Nodes.

AST · строки 228–231

```
230 Возвращает Nodes[NodeIndex]
```

<a id="sym-1258134"></a>

## FReferenceChainSearch::FReferenceChain::GetRootNode

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 232 · function

```
FGraphNode * FReferenceChainSearch::FReferenceChain::GetRootNode(FGraphNode * Exclude) const
```

AST · строки 232–240

```
234 Если (Nodes.Last() == Exclude && Nodes.Num() > 2)
236   Возвращает Nodes[Nodes.Num()-2]
239 Возвращает Nodes.Last()
```

<a id="sym-1258135"></a>

## FReferenceChainSearch::FReferenceChain::GetRootNode

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 241 · function

```
FGraphNode * FReferenceChainSearch::FReferenceChain::GetRootNode() const
```

Возвращает результат Nodes.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 241–244

```
243 Возвращает Nodes.Last()
```

<a id="sym-1258136"></a>

## FReferenceChainSearch::FReferenceChain::Num

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 246 · function

```
int32 FReferenceChainSearch::FReferenceChain::Num() const
```

Возвращает результат Nodes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает Nodes.Num()
```

<a id="sym-1258137"></a>

## FReferenceChainSearch::FReferenceChain::Split

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 251 · function

```
FReferenceChain * FReferenceChainSearch::FReferenceChain::Split()
```

AST · строки 251–255

```
253 Объявляет — FReferenceChain* NewChain = new FReferenceChain(*this);
254 Возвращает NewChain
```

<a id="sym-1258138"></a>

## FReferenceChainSearch::FReferenceChain::Contains

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 257 · function

```
bool FReferenceChainSearch::FReferenceChain::Contains(const FGraphNode * InNode) const
```

Возвращает результат Nodes.Contains с аргументами InNode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает Nodes.Contains(InNode)
```

<a id="sym-1258139"></a>

## FReferenceChainSearch::FReferenceChain::GetReferenceInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 262 · function

```
const FNodeReferenceInfo * FReferenceChainSearch::FReferenceChain::GetReferenceInfo(int32 NodeIndex) const
```

Возвращает результат индексирования ReferenceInfos значением NodeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа ReferenceInfos.

AST · строки 262–265

```
264 Возвращает ReferenceInfos[NodeIndex]
```

<a id="sym-1258140"></a>

## FReferenceChainSearch::FReferenceChain::IsExternal

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 267 · prototype

```
bool FReferenceChainSearch::FReferenceChain::IsExternal() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246472)

Комментарий исходника

```
Check if this reference chain represents an external reference (the root is not in target object)
```

<a id="sym-1258141"></a>

## FReferenceChainSearch::FReferenceChainSearch

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 286 · prototype

```
FReferenceChainSearch::FReferenceChainSearch(UObject * InObjectToFindReferencesTo,EReferenceChainSearchMode Mode=EReferenceChainSearchMode::PrintResults,ELogVerbosity::Type InVerbosityForPrint=ELogVerbosity::Log)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246473)

Комментарий исходника

```
Constructs a new search engine and finds references to the specified object
```

<a id="sym-1258142"></a>

## FReferenceChainSearch::FReferenceChainSearch

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 289 · prototype

```
FReferenceChainSearch::FReferenceChainSearch(TConstArrayView<UObject * > InObjectsToFindReferencesTo,EReferenceChainSearchMode Mode=EReferenceChainSearchMode::PrintResults,ELogVerbosity::Type InVerbosityForPrint=ELogVerbosity::Log)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246474)

<a id="sym-1258143"></a>

## FReferenceChainSearch::FReferenceChainSearch

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 294 · prototype

```
FReferenceChainSearch::FReferenceChainSearch(EReferenceChainSearchMode Mode)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246475)

Комментарий исходника

```
Constructs a new search engine but does not find references to any objects until one of the PerformSearch*() functions is called
```

<a id="sym-1258144"></a>

## FReferenceChainSearch::~FReferenceChainSearch

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 297 · prototype

```
FReferenceChainSearch::~FReferenceChainSearch()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246476)

Комментарий исходника

```
Destructor
```

<a id="sym-1258145"></a>

## FReferenceChainSearch::PerformSearchFromGCSnapshot

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 301 · prototype

```
void FReferenceChainSearch::PerformSearchFromGCSnapshot(UObject * InObjectToFindReferencesTo,FGCSnapshot & InSnapshot)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246478)

Комментарий исходника

```
Searches for references in a previous GC run snapshot temporarily acquiring its object info
```

<a id="sym-1258146"></a>

## FReferenceChainSearch::PerformSearchFromGCSnapshot

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 302 · prototype

```
void FReferenceChainSearch::PerformSearchFromGCSnapshot(TConstArrayView<UObject * > InObjectsToFindReferencesTo,FGCSnapshot & InSnapshot)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246479)

<a id="sym-1258147"></a>

## FReferenceChainSearch::PrintResults

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 310 · prototype

```
int32 FReferenceChainSearch::PrintResults(bool bDumpAllChains=false,UObject * TargetObject=nullptr,ELogVerbosity::Type VerbosityForPrint=ELogVerbosity::Log) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246481)

Комментарий исходника

```
Dumps results to log
@param bDumpAllChains - if set to false, the output will be trimmed to the first 100 reference chains
@returns The number of results printed.
```

<a id="sym-1258148"></a>

## FReferenceChainSearch::SetVerbosityForPrint

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 311 · prototype

```
void FReferenceChainSearch::SetVerbosityForPrint(ELogVerbosity::Type Verbosity)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246480)

<a id="sym-1258149"></a>

## FReferenceChainSearch::PrintResults

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 319 · prototype

```
int32 FReferenceChainSearch::PrintResults(TFunctionRef<bool (FCallbackParams & Params)> ReferenceCallback,bool bDumpAllChains=false,UObject * TargetObject=nullptr,ELogVerbosity::Type VerbosityForPrint=ELogVerbosity::Log) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246483)

Комментарий исходника

```
Dumps results to log
@param ReferenceCallback - function called when processing each reference, if true is returned the next reference will be processed otherwise printing will be aborted
@param bDumpAllChains - if set to false, the output will be trimmed to the first 100 reference chains
@returns The number of results printed.
```

<a id="sym-1258150"></a>

## FReferenceChainSearch::GetRootPath

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 322 · prototype

```
FString FReferenceChainSearch::GetRootPath(UObject * TargetObject=nullptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246485)

Комментарий исходника

```
Returns a string with a short report explaining the root path, will contain newlines
```

<a id="sym-1258151"></a>

## FReferenceChainSearch::GetRootPath

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 328 · prototype

```
FString FReferenceChainSearch::GetRootPath(TFunctionRef<bool (FCallbackParams & Params)> ReferenceCallback,UObject * TargetObject=nullptr) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246487)

Комментарий исходника

```
Returns a string with a short report explaining the root path, will contain newlines 
@param ReferenceCallback - function called when processing each reference, if true is returned the next reference will be processed otherwise printing will be aborted
```

<a id="sym-1258152"></a>

## FReferenceChainSearch::GetReferenceChains

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 331 · function

```
const TArray<FReferenceChain * > & FReferenceChainSearch::GetReferenceChains() const
```

Границы Ctags · строки 331–334

```
333 Возвращает ReferenceChains
```

<a id="sym-1258153"></a>

## FReferenceChainSearch::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 336 · prototype

```
int64 FReferenceChainSearch::GetAllocatedSize() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246477)

<a id="sym-1258154"></a>

## FReferenceChainSearch::FindAndPrintStaleReferencesToObject

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 343 · prototype

```
FString FReferenceChainSearch::FindAndPrintStaleReferencesToObject(UObject * ObjectToFindReferencesTo,EPrintStaleReferencesOptions Options)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246495)

Комментарий исходника

```
Attempts to find a reference chain leading to a world that should have been garbage collected
@param ObjectToFindReferencesTo World or its package (or any object from the world package that should've been destroyed)
@param Options Determines how the stale references messages should be logged
```

<a id="sym-1258155"></a>

## FReferenceChainSearch::FindAndPrintStaleReferencesToObjects

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 344 · prototype

```
TArray<FString> FReferenceChainSearch::FindAndPrintStaleReferencesToObjects(TConstArrayView<UObject * > ObjectsToFindReferencesTo,EPrintStaleReferencesOptions Options)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246496)

<a id="sym-1258156"></a>

## FReferenceChainSearch::Cleanup

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 364 · prototype

```
void FReferenceChainSearch::Cleanup()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246489)

Комментарий исходника

```
Frees memory
```

<a id="sym-1258157"></a>

## FReferenceChainSearch::LinkNodes

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 367 · prototype

```
void FReferenceChainSearch::LinkNodes(UObject * From,UObject * To,EReferenceType ReferenceType,FName PropertyName,TConstArrayView<uint64> StackFrames={})
```

Комментарий исходника

```
Link two nodes together with the given reference info
```

<a id="sym-1258158"></a>

## FReferenceChainSearch::LinkNodes

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 373 · prototype

```
void FReferenceChainSearch::LinkNodes(FGCObjectInfo * From,FGCObjectInfo * To,EReferenceType ReferenceType,FName PropertyName,TConstArrayView<uint64> StackFrames={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1258159"></a>

## FReferenceChainSearch::GetObjectFlags

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 382 · prototype

```
FString FReferenceChainSearch::GetObjectFlags(const FGCObjectInfo & InObject)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246469)

Комментарий исходника

```
Returns a string with all flags (we care about) set on an object
```

<a id="sym-1258160"></a>

## FReferenceChainSearch::DumpChain

Source/Runtime/CoreUObject/Public/UObject/ReferenceChainSearch.h, строка 385 · prototype

```
void FReferenceChainSearch::DumpChain(FReferenceChainSearch::FReferenceChain * Chain,TFunctionRef<bool (FCallbackParams & Params)> ReferenceCallback,TMap<uint64,FString> & CallstackCache,FOutputDevice & Out,ELogVerbosity::Type InVerbosityForPrint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246471)

Комментарий исходника

```
Dumps a reference chain to log
```

<a id="sym-1258161"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 45 · function

```
FReferenceToken::FReferenceToken()
```

AST · строки 45–48

```
46 Инициализирует — : EncodedBits(0)
47 Пустое тело функции.
```

<a id="sym-1258162"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 50 · function

```
FReferenceToken::FReferenceToken(const UObject * Object)
```

AST · строки 50–53

```
51 Инициализирует — : EncodedBits(BitCast<uint64>(Object) | static_cast<uint64>(EReferenceTokenType::Object))
52 Пустое тело функции.
```

<a id="sym-1258163"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 55 · function

```
FReferenceToken::FReferenceToken(const FGCObject * GCObject)
```

AST · строки 55–58

```
56 Инициализирует — : EncodedBits(BitCast<uint64>(GCObject) | static_cast<uint64>(EReferenceTokenType::GCObject))
57 Пустое тело функции.
```

<a id="sym-1258164"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 60 · function

```
FReferenceToken::FReferenceToken(const Verse::VCell * Cell)
```

AST · строки 60–63

```
61 Инициализирует — : EncodedBits(BitCast<uint64>(Cell) | static_cast<uint64>(EReferenceTokenType::VerseCell))
62 Пустое тело функции.
```

<a id="sym-1258165"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 65 · function

```
FReferenceToken::FReferenceToken(const FGCObjectInfo * GCObjectInfo)
```

AST · строки 65–68

```
66 Инициализирует — : EncodedBits(BitCast<uint64>(GCObjectInfo) | static_cast<uint64>(EReferenceTokenType::GCObjectInfo))
67 Пустое тело функции.
```

<a id="sym-1258166"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 70 · function

```
FReferenceToken::FReferenceToken(const FGCVerseCellInfo * GCVerseCellInfo)
```

AST · строки 70–73

```
71 Инициализирует — : EncodedBits(BitCast<uint64>(GCVerseCellInfo) | static_cast<uint64>(EReferenceTokenType::GCVerseCellInfo))
72 Пустое тело функции.
```

<a id="sym-1258167"></a>

## FReferenceToken::FReferenceToken

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 75 · function

```
FReferenceToken::FReferenceToken(EReferenceTokenType TokenType)
```

AST · строки 75–79

```
76 Инициализирует — : EncodedBits(static_cast<uint64>(TokenType))
78 Вызывает checkf((EncodedBits & EncodingBits) == 0, TEXT("Reference token type constructor can only be used with the pointer-less types"))
```

<a id="sym-1258168"></a>

## FReferenceToken::GetType

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 81 · function

```
EReferenceTokenType FReferenceToken::GetType() const
```

AST · строки 81–86

```
84 Объявляет — EReferenceTokenType Type = static_cast<EReferenceTokenType>(EncodedBits & EncodingBits);
85 Возвращает Type == EReferenceTokenType::None ? static_cast<EReferenceTokenType>(EncodedBits) : Type
```

<a id="sym-1258169"></a>

## FReferenceToken::IsObject

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 88 · function

```
bool FReferenceToken::IsObject() const
```

AST · строки 88–91

```
90 Возвращает GetType() == EReferenceTokenType::Object
```

<a id="sym-1258170"></a>

## FReferenceToken::AsObject

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 93 · function

```
UObject * FReferenceToken::AsObject() const
```

AST · строки 93–97

```
95 Вызывает checkSlow(IsObject())
96 Возвращает BitCast<UObject*>(EncodedBits & ~EncodingBits)
```

<a id="sym-1258171"></a>

## FReferenceToken::IsGCObject

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 99 · function

```
bool FReferenceToken::IsGCObject() const
```

AST · строки 99–102

```
101 Возвращает GetType() == EReferenceTokenType::GCObject
```

<a id="sym-1258172"></a>

## FReferenceToken::AsGCObject

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 104 · function

```
FGCObject * FReferenceToken::AsGCObject() const
```

AST · строки 104–108

```
106 Вызывает checkSlow(IsGCObject())
107 Возвращает BitCast<FGCObject*>(EncodedBits & ~EncodingBits)
```

<a id="sym-1258173"></a>

## FReferenceToken::IsGCObjectInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 110 · function

```
bool FReferenceToken::IsGCObjectInfo() const
```

AST · строки 110–113

```
112 Возвращает GetType() == EReferenceTokenType::GCObjectInfo
```

<a id="sym-1258174"></a>

## FReferenceToken::AsGCObjectInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 115 · function

```
FGCObjectInfo * FReferenceToken::AsGCObjectInfo() const
```

AST · строки 115–119

```
117 Вызывает checkSlow(IsGCObjectInfo())
118 Возвращает BitCast<FGCObjectInfo*>(EncodedBits & ~EncodingBits)
```

<a id="sym-1258175"></a>

## FReferenceToken::IsVerseCell

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 121 · function

```
bool FReferenceToken::IsVerseCell() const
```

AST · строки 121–124

```
123 Возвращает GetType() == EReferenceTokenType::VerseCell
```

<a id="sym-1258176"></a>

## FReferenceToken::AsVerseCell

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 126 · function

```
Verse::VCell * FReferenceToken::AsVerseCell() const
```

AST · строки 126–130

```
128 Вызывает checkSlow(IsVerseCell())
129 Возвращает BitCast<Verse::VCell*>(EncodedBits & ~EncodingBits)
```

<a id="sym-1258177"></a>

## FReferenceToken::IsGCVerseCellInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 132 · function

```
bool FReferenceToken::IsGCVerseCellInfo() const
```

AST · строки 132–135

```
134 Возвращает GetType() == EReferenceTokenType::GCVerseCellInfo
```

<a id="sym-1258178"></a>

## FReferenceToken::AsGCVerseCellInfo

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 137 · function

```
FGCVerseCellInfo * FReferenceToken::AsGCVerseCellInfo() const
```

AST · строки 137–141

```
139 Вызывает checkSlow(IsGCVerseCellInfo())
140 Возвращает BitCast<FGCVerseCellInfo*>(EncodedBits & ~EncodingBits)
```

<a id="sym-1258179"></a>

## FReferenceToken::GetDescription

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 144 · prototype

```
FString FReferenceToken::GetDescription() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246497)

Комментарий исходника

```
Returns a formatted string with reference's info
```

<a id="sym-1258180"></a>

## FReferenceToken::GetDescription

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 145 · prototype

```
FString FReferenceToken::GetDescription(FName PropertyName,const TCHAR * DefaultPropertyName) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246498)

<a id="sym-1258181"></a>

## FReferenceToken::GetMemberName

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 148 · prototype

```
FString FReferenceToken::GetMemberName(UE::GC::FMemberId & MemberId) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246499)

Комментарий исходника

```
Convert the member id to a member name
```

<a id="sym-1258182"></a>

## FReferenceToken::operator ==

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 150 · function

```
bool FReferenceToken::operator ==(const FReferenceToken & Other) const
```

Результат определяет оператор == для левого операнда EncodedBits и правого операнда Other.EncodedBits.

AST · строки 150–153

```
152 Возвращает EncodedBits == Other.EncodedBits
```

<a id="sym-1258183"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ReferenceToken.h, строка 155 · function

```
uint32 GetTypeHash(const FReferenceToken & Info)
```

Возвращает результат GetTypeHash с аргументами Info.EncodedBits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GetTypeHash(Info.EncodedBits)
```

<a id="sym-1258184"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/CoreUObject/Public/UObject/ReferencerFinder.h, строка 21 · prototype

```
ENUM_CLASS_FLAGS(EReferencerFinderFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1258185"></a>

## FReferencerFinder::GetAllReferencers

Source/Runtime/CoreUObject/Public/UObject/ReferencerFinder.h, строка 29 · prototype

```
TArray<UObject * > FReferencerFinder::GetAllReferencers(const TArray<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,EReferencerFinderFlags Flags=EReferencerFinderFlags::None)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246516)

<a id="sym-1258186"></a>

## FReferencerFinder::GetAllReferencers

Source/Runtime/CoreUObject/Public/UObject/ReferencerFinder.h, строка 30 · prototype

```
TArray<UObject * > FReferencerFinder::GetAllReferencers(const TSet<UObject * > & Referencees,const TSet<UObject * > * ObjectsToIgnore,EReferencerFinderFlags Flags=EReferencerFinderFlags::None)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246517)

<a id="sym-1258187"></a>

## FReferencerFinder::NotifyRegistrationComplete

Source/Runtime/CoreUObject/Public/UObject/ReferencerFinder.h, строка 33 · prototype

```
void FReferencerFinder::NotifyRegistrationComplete()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246503)

Комментарий исходника

```
Called when the initial load phase is complete and we're done registering native UObject classes
```

<a id="sym-1258188"></a>

## StaticClass

Source/Runtime/CoreUObject/Public/UObject/ReflectedTypeAccessors.h, строка 14 · function

```
UClass * StaticClass()
```

Возвращает результат ClassType::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает ClassType::StaticClass()
```

<a id="sym-1258189"></a>

## StaticStruct

Source/Runtime/CoreUObject/Public/UObject/ReflectedTypeAccessors.h, строка 19 · function

```
UScriptStruct * StaticStruct()
```

Возвращает результат StructType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает StructType::StaticStruct()
```

<a id="sym-1258190"></a>

## FCompiledInObjects::GetClasses

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 49 · function

```
TConstArrayView<UClass * > FCompiledInObjects::GetClasses() const
```

AST · строки 49–52

```
51 Возвращает MakeArrayView(reinterpret_cast<UClass* const*>(Classes.GetData()), Classes.Num())
```

<a id="sym-1258191"></a>

## FCompiledInObjects::GetStructs

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 53 · function

```
TConstArrayView<UScriptStruct * > FCompiledInObjects::GetStructs() const
```

AST · строки 53–56

```
55 Возвращает MakeArrayView(reinterpret_cast<UScriptStruct* const*>(Structs.GetData()), Structs.Num())
```

<a id="sym-1258192"></a>

## FCompiledInObjects::GetEnums

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 57 · function

```
TConstArrayView<UEnum * > FCompiledInObjects::GetEnums() const
```

AST · строки 57–60

```
59 Возвращает MakeArrayView(reinterpret_cast<UEnum* const*>(Enums.GetData()), Enums.Num())
```

<a id="sym-1258193"></a>

## FRegisterCompiledInObjects::FRegisterCompiledInObjects

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 70 · function

```
FRegisterCompiledInObjects::FRegisterCompiledInObjects(FCompiledInObjects InObjects)
```

AST · строки 70–74

```
71 Инициализирует — : Objects(InObjects)
73 Вызывает Register()
```

<a id="sym-1258194"></a>

## FRegisterCompiledInObjects::Register

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 81 · prototype

```
void FRegisterCompiledInObjects::Register()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242582)

Комментарий исходника

```
Register all our objects for deferred construction
```

<a id="sym-1258195"></a>

## FRegisterIntrinsicClass::FRegisterIntrinsicClass

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 88 · function

```
FRegisterIntrinsicClass::FRegisterIntrinsicClass(UClass * InClass,FIntrinsicClassConstructor * InConstructor)
```

AST · строки 88–93

```
89 Инициализирует — : Class(InClass) , Constructor(InConstructor)
92 Вызывает Register()
```

<a id="sym-1258196"></a>

## FRegisterIntrinsicClass::Register

Source/Runtime/CoreUObject/Public/UObject/RegisterCompiledInObjects.h, строка 101 · prototype

```
void FRegisterIntrinsicClass::Register()
```

[Разбор связанной реализации](symbols-1243.md#sym-1242583)

Комментарий исходника

```
Register all our objects for deferred construction
```

<a id="sym-1258197"></a>

## IReload::~IReload

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 22 · prototype

```
IReload::~IReload()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258198"></a>

## IReload::GetType

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 27 · prototype

```
EActiveReloadType IReload::GetType() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258199"></a>

## IReload::GetPrefix

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 32 · prototype

```
const TCHAR * IReload::GetPrefix() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258200"></a>

## IReload::GetEnableReinstancing

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 37 · prototype

```
bool IReload::GetEnableReinstancing(bool bHasChanged) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258201"></a>

## IReload::NotifyFunctionRemap

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 42 · prototype

```
void IReload::NotifyFunctionRemap(FNativeFuncPtr NewFunctionPointer,FNativeFuncPtr OldFunctionPointer)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258202"></a>

## IReload::NotifyChange

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 47 · prototype

```
void IReload::NotifyChange(UClass * New,UClass * Old)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258203"></a>

## IReload::NotifyChange

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 48 · prototype

```
void IReload::NotifyChange(UEnum * New,UEnum * Old)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258204"></a>

## IReload::NotifyChange

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 49 · prototype

```
void IReload::NotifyChange(UScriptStruct * New,UScriptStruct * Old)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258205"></a>

## IReload::NotifyChange

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 50 · prototype

```
void IReload::NotifyChange(UPackage * New,UPackage * Old)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258206"></a>

## IReload::Reinstance

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 55 · prototype

```
void IReload::Reinstance()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258207"></a>

## IReload::GetReinstancedCDO

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 61 · prototype

```
UObject * IReload::GetReinstancedCDO(UObject * CDO)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258208"></a>

## IReload::GetReinstancedCDO

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 62 · prototype

```
const UObject * IReload::GetReinstancedCDO(const UObject * CDO)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258209"></a>

## IReload::GetReinstancedClasses

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 67 · prototype

```
const TMap<UClass *,UClass * > & IReload::GetReinstancedClasses()
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258210"></a>

## IReload::GetNewClasses

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 72 · prototype

```
const TArray<UClass * > & IReload::GetNewClasses()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258211"></a>

## ReloadNotifyFunctionRemap

Source/Runtime/CoreUObject/Public/UObject/Reload.h, строка 82 · function

```
bool ReloadNotifyFunctionRemap(FNativeFuncPtr NewFunctionPointer,FNativeFuncPtr OldFunctionPointer)
```

AST · строки 82–92

```
84 Ветка препроцессора — #if WITH_RELOAD
85   Если (IReload* Reload = GetActiveReloadInterface())
87     Вызывает Reload->NotifyFunctionRemap(NewFunctionPointer, OldFunctionPointer)
88     Возвращает true
91 Возвращает false
```

<a id="sym-1258212"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRemoteExec,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1258213"></a>

## FRemoteTransactionId::FRemoteTransactionId

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 15 · prototype

```
FRemoteTransactionId::FRemoteTransactionId()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258214"></a>

## FRemoteTransactionId::FRemoteTransactionId

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 16 · function

```
FRemoteTransactionId::FRemoteTransactionId(uint32 InId)
```

AST · строки 16–19

```
17 Инициализирует — : Id(InId)
18 Пустое тело функции.
```

<a id="sym-1258215"></a>

## FRemoteTransactionId::Invalid

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 21 · function

```
FRemoteTransactionId FRemoteTransactionId::Invalid()
```

Возвращает результат FRemoteTransactionId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает FRemoteTransactionId()
```

<a id="sym-1258216"></a>

## FRemoteTransactionId::operator ==

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 26 · function

```
bool FRemoteTransactionId::operator ==(const FRemoteTransactionId & Rhs) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Rhs.Id.

AST · строки 26–26

```
26 Возвращает Id == Rhs.Id
```

<a id="sym-1258217"></a>

## FRemoteTransactionId::operator !=

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 27 · function

```
bool FRemoteTransactionId::operator !=(const FRemoteTransactionId & Rhs) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Rhs.Id.

AST · строки 27–27

```
27 Возвращает Id != Rhs.Id
```

<a id="sym-1258218"></a>

## FRemoteTransactionId::GetIdNumber

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 29 · function

```
uint32 FRemoteTransactionId::GetIdNumber() const
```

AST · строки 29–32

```
31 Возвращает Id
```

<a id="sym-1258219"></a>

## FRemoteTransactionId::IsValid

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 33 · function

```
bool FRemoteTransactionId::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 33–36

```
35 Возвращает Id != 0
```

<a id="sym-1258220"></a>

## FRemoteTransactionId::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 37 · function

```
FString FRemoteTransactionId::ToString() const
```

Возвращает результат FString::FromInt с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает FString::FromInt(Id)
```

<a id="sym-1258221"></a>

## FRemoteTransactionId::operator =

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 41 · function

```
void FRemoteTransactionId::operator =(FRemoteTransactionId Other)
```

Выполняет присваивание Id из Other.Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 41–44

```
43 Записывает в Id значение Other.Id
```

<a id="sym-1258222"></a>

## EnumToString

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 58 · prototype

```
const TCHAR * EnumToString(ERemoteWorkType WorkType)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246584)

<a id="sym-1258223"></a>

## FRemoteWorkPriority::GetWorkType

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 77 · function

```
ERemoteWorkType FRemoteWorkPriority::GetWorkType() const
```

AST · строки 77–77

```
77 Возвращает !(UnpackPriorityElement(PackedData, 0)) ? ERemoteWorkType::Migration : ERemoteWorkType::Normal
```

<a id="sym-1258224"></a>

## FRemoteWorkPriority::GetRootServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 78 · function

```
FRemoteServerId FRemoteWorkPriority::GetRootServerId() const
```

AST · строки 78–78

```
78 Возвращает FRemoteServerId::FromIdNumber((uint32)UnpackPriorityElement(PackedData, 1))
```

<a id="sym-1258225"></a>

## FRemoteWorkPriority::GetWorkDepth

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 79 · function

```
uint32 FRemoteWorkPriority::GetWorkDepth() const
```

AST · строки 79–79

```
79 Возвращает (uint32)UnpackPriorityElement(PackedData, 2)
```

<a id="sym-1258226"></a>

## FRemoteWorkPriority::GetUniqueId

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 80 · function

```
uint32 FRemoteWorkPriority::GetUniqueId() const
```

AST · строки 80–80

```
80 Возвращает (uint32)UnpackPriorityElement(PackedData, 3)
```

<a id="sym-1258227"></a>

## FRemoteWorkPriority::IsValid

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 81 · function

```
bool FRemoteWorkPriority::IsValid() const
```

AST · строки 81–81

```
81 Возвращает GetRootServerId().IsValid()
```

<a id="sym-1258228"></a>

## FRemoteWorkPriority::FRemoteWorkPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 83 · function

```
FRemoteWorkPriority::FRemoteWorkPriority()
```

AST · строки 83–86

```
85 Записывает в PackedData значение PackPriority(ERemoteWorkType::Normal, 0, 0, 0)
```

<a id="sym-1258229"></a>

## FRemoteWorkPriority::CreateRootWorkPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 88 · prototype

```
FRemoteWorkPriority FRemoteWorkPriority::CreateRootWorkPriority(FRemoteServerId ServerId,ERemoteWorkType WorkType=ERemoteWorkType::Normal)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246586)

<a id="sym-1258230"></a>

## FRemoteWorkPriority::CreateDependentWorkPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 91 · prototype

```
FRemoteWorkPriority FRemoteWorkPriority::CreateDependentWorkPriority() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246587)

Комментарий исходника

```
creates a copy of this priority with the WorkDepth decreased by 1
```

<a id="sym-1258231"></a>

## FRemoteWorkPriority::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 93 · prototype

```
FString FRemoteWorkPriority::ToString() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246585)

<a id="sym-1258232"></a>

## FRemoteWorkPriority::PackPriorityImpl

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 97 · function

```
uint64 FRemoteWorkPriority::PackPriorityImpl(TIntegerSequence<int32,Bits...>,ArgTypes...InValues)
```

AST · строки 97–116

```
99 Операция — static_assert(sizeof...(Bits) == sizeof...(ArgTypes));
100 Операция — static_assert((Bits + ...) <= 64, "sum of the bit sizes must be <= 64");
102 Объявляет — int32 BitWidths[] = { Bits... };
103 Объявляет — uint64 Values[] = { static_cast<uint64>(InValues)... };
105 Объявляет — uint64 Result = 0;
106 Объявляет — int32 Offset = 64;
108 Цикл — for(int32 Index = 0; Index < sizeof...(Bits); Index++)
110   Обновляет Offset операцией -= с BitWidths[Index]
111   Объявляет — uint64 Mask = (1ULL << BitWidths[Index]) - 1;
112   Обновляет Result операцией |= с (Values[Index] & Mask) << Offset
115 Возвращает Result
```

<a id="sym-1258233"></a>

## FRemoteWorkPriority::UnpackPriorityElementImpl

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 119 · function

```
uint64 FRemoteWorkPriority::UnpackPriorityElementImpl(TIntegerSequence<int32,Bits...>,uint64 PackedPriority,int32 OutIndex)
```

AST · строки 119–141

```
121 Операция — static_assert((Bits + ...) <= 64, "sum of the bit sizes must be <= 64");
123 Объявляет — int32 BitWidths[] = { Bits... };
125 Объявляет — int32 Offset = 64;
126 Объявляет — uint64 Result = 0;
127 Цикл — for(int32 Index = 0; Index < sizeof...(Bits); Index++)
129   Обновляет Offset операцией -= с BitWidths[Index]
131   Объявляет — uint64 Mask = (1ULL << BitWidths[Index]) - 1;
133   Если (Index == OutIndex)
135     Записывает в Result значение (PackedPriority >> Offset) & Mask
136     Выходит из ближайшего цикла или switch — break;
140 Возвращает Result
```

<a id="sym-1258234"></a>

## FRemoteWorkPriority::PackPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 144 · function

```
uint64 FRemoteWorkPriority::PackPriority(ArgTypes...Values)
```

Возвращает результат PackPriorityImpl с аргументами FPriorityPacking{}, Values.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает PackPriorityImpl(FPriorityPacking{}, Values...)
```

<a id="sym-1258235"></a>

## FRemoteWorkPriority::UnpackPriorityElement

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 149 · function

```
uint64 FRemoteWorkPriority::UnpackPriorityElement(uint64 PackedPriority,int32 OutIndex)
```

Возвращает результат UnpackPriorityElementImpl с аргументами FPriorityPacking{}, PackedPriority, OutIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает UnpackPriorityElementImpl(FPriorityPacking{}, PackedPriority, OutIndex)
```

<a id="sym-1258236"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 155 · prototype

```
FArchive & operator <<(FArchive & Ar,FRemoteWorkPriority & Priority)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246592)

<a id="sym-1258237"></a>

## IsHigherPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 156 · prototype

```
bool IsHigherPriority(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246588)

<a id="sym-1258238"></a>

## IsEqualPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 157 · prototype

```
bool IsEqualPriority(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246589)

<a id="sym-1258239"></a>

## IsHigherOrEqualPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 158 · prototype

```
bool IsHigherOrEqualPriority(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246590)

<a id="sym-1258240"></a>

## operator ==

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 159 · prototype

```
bool operator ==(FRemoteWorkPriority Lhs,FRemoteWorkPriority Rhs)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246591)

<a id="sym-1258241"></a>

## FRemoteSubsystemBase::FRemoteSubsystemBase

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 169 · prototype

```
FRemoteSubsystemBase::FRemoteSubsystemBase()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258242"></a>

## FRemoteSubsystemBase::FRemoteSubsystemBase

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 170 · function

```
FRemoteSubsystemBase::FRemoteSubsystemBase(FRemoteServerId InLocalServerId)
```

AST · строки 170–170

```
170 Инициализирует — : LocalServerId(InLocalServerId)
170 Пустое тело функции.
```

<a id="sym-1258243"></a>

## FRemoteSubsystemBase::~FRemoteSubsystemBase

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 171 · prototype

```
FRemoteSubsystemBase::~FRemoteSubsystemBase()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258244"></a>

## FRemoteSubsystemBase::GetLocalServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 173 · function

```
FRemoteServerId FRemoteSubsystemBase::GetLocalServerId() const
```

AST · строки 173–173

```
173 Возвращает LocalServerId
```

<a id="sym-1258245"></a>

## FRemoteSubsystemBase::GetRequestCount

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 175 · function

```
int32 FRemoteSubsystemBase::GetRequestCount() const
```

Возвращает результат Requests.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Requests.Num()
```

<a id="sym-1258246"></a>

## FRemoteSubsystemBase::CreateRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 178 · prototype

```
void * FRemoteSubsystemBase::CreateRequest(FRemoteTransactionId RequestId,FRemoteWorkPriority Priority)
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258247"></a>

## FRemoteSubsystemBase::DestroyRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 179 · prototype

```
void FRemoteSubsystemBase::DestroyRequest(FRemoteTransactionId RequestId)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258248"></a>

## FRemoteSubsystemBase::SetActiveRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 180 · prototype

```
void FRemoteSubsystemBase::SetActiveRequest(FRemoteTransactionId RequestId)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258249"></a>

## FRemoteSubsystemBase::ClearActiveRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 181 · prototype

```
void FRemoteSubsystemBase::ClearActiveRequest()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258250"></a>

## FRemoteSubsystemBase::ActivateForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 183 · prototype

```
void FRemoteSubsystemBase::ActivateForTesting()
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258251"></a>

## FRemoteSubsystemBase::DeactivateForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 184 · prototype

```
void FRemoteSubsystemBase::DeactivateForTesting()
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258252"></a>

## FRemoteSubsystemBase::NameForDebug

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 187 · prototype

```
const TCHAR * FRemoteSubsystemBase::NameForDebug()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258253"></a>

## FRemoteSubsystemBase::BeginRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 188 · prototype

```
void FRemoteSubsystemBase::BeginRequest()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258254"></a>

## FRemoteSubsystemBase::TickSubsystem

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 189 · prototype

```
void FRemoteSubsystemBase::TickSubsystem()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258255"></a>

## FRemoteSubsystemBase::TickRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 190 · prototype

```
void FRemoteSubsystemBase::TickRequest()
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258256"></a>

## FRemoteSubsystemBase::TickAbortedRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 191 · prototype

```
void FRemoteSubsystemBase::TickAbortedRequest()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258257"></a>

## FRemoteSubsystemBase::AreDependenciesSatisfied

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 192 · prototype

```
bool FRemoteSubsystemBase::AreDependenciesSatisfied() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258258"></a>

## FRemoteSubsystemBase::BeginMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 193 · prototype

```
void FRemoteSubsystemBase::BeginMultiServerCommit(TArray<FRemoteServerId> & OutMultiServerCommitRemoteServers)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258259"></a>

## FRemoteSubsystemBase::ExecuteMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 194 · prototype

```
void FRemoteSubsystemBase::ExecuteMultiServerCommit()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258260"></a>

## FRemoteSubsystemBase::AbortMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 195 · prototype

```
void FRemoteSubsystemBase::AbortMultiServerCommit()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258261"></a>

## FRemoteSubsystemBase::CommitMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 196 · prototype

```
void FRemoteSubsystemBase::CommitMultiServerCommit()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258262"></a>

## FRemoteSubsystemBase::EndRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 198 · prototype

```
void FRemoteSubsystemBase::EndRequest(bool bTransactionCommitted)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1258263"></a>

## FRemoteSubsystem::~FRemoteSubsystem

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 209 · function

```
FRemoteSubsystem::~FRemoteSubsystem()
```

AST · строки 209–215

```
211 Если (Instance == this)
213   Записывает в Instance значение nullptr
```

<a id="sym-1258264"></a>

## FRemoteSubsystem::ActivateForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 217 · function

```
void FRemoteSubsystem::ActivateForTesting()
```

AST · строки 217–220

```
219 Записывает в Instance значение static_cast<SubsystemType*>(this)
```

<a id="sym-1258265"></a>

## FRemoteSubsystem::DeactivateForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 222 · function

```
void FRemoteSubsystem::DeactivateForTesting()
```

Выполняет присваивание Instance из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в Instance значение nullptr
```

<a id="sym-1258266"></a>

## FRemoteSubsystem::GetRequestByIndex

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 229 · function

```
RequestType * FRemoteSubsystem::GetRequestByIndex(int32 RequestIndex) const
```

AST · строки 229–233

```
231 Объявляет — const TTuple<FRemoteTransactionId, void*> RequestData = Requests[RequestIndex];
232 Возвращает static_cast<RequestType*>(RequestData.Get<1>())
```

<a id="sym-1258267"></a>

## FRemoteSubsystem::TryGetRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 235 · function

```
RequestType * FRemoteSubsystem::TryGetRequest(FRemoteTransactionId RequestId) const
```

AST · строки 235–245

```
237 Цикл — for (int32 RequestIndex = 0; RequestIndex < Requests.Num(); RequestIndex++)
239   Объявляет — const TTuple<FRemoteTransactionId, void*>& RequestData = Requests[RequestIndex];
240   Если (RequestData.Get<0>() == RequestId)
241     Возвращает static_cast<RequestType*>(RequestData.Get<1>())
244 Возвращает nullptr
```

<a id="sym-1258268"></a>

## FRemoteSubsystem::TryGetRequestIndex

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 247 · function

```
int32 FRemoteSubsystem::TryGetRequestIndex(FRemoteTransactionId RequestId) const
```

AST · строки 247–262

```
249 Объявляет — int32 Result = INDEX_NONE;
251 Цикл — for (int32 RequestIndex = 0; RequestIndex < Requests.Num(); RequestIndex++)
253   Объявляет — const TTuple<FRemoteTransactionId, void*>& RequestData = Requests[RequestIndex];
254   Если (RequestData.Get<0>() == RequestId)
256     Записывает в Result значение RequestIndex
257     Выходит из ближайшего цикла или switch — break;
261 Возвращает Result
```

<a id="sym-1258269"></a>

## FRemoteSubsystem::CreateRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 264 · function

```
void * FRemoteSubsystem::CreateRequest(FRemoteTransactionId RequestId,FRemoteWorkPriority Priority)
```

AST · строки 264–271

```
266 Объявляет — RequestType* Request = new RequestType{};
267 Записывает в Request->RequestId значение RequestId
268 Записывает в Request->Priority значение Priority
269 Вызывает Requests.Add(TTuple<FRemoteTransactionId, void*>(RequestId, Request))
270 Возвращает Request
```

<a id="sym-1258270"></a>

## FRemoteSubsystem::DestroyRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 273 · function

```
void FRemoteSubsystem::DestroyRequest(FRemoteTransactionId RequestId)
```

AST · строки 273–280

```
275 Объявляет — int32 RequestIndex = TryGetRequestIndex(RequestId);
276 Вызывает check(RequestIndex != INDEX_NONE)
277 Объявляет — RequestType* Request = GetRequestByIndex(RequestIndex);
278 Вызывает Requests.RemoveAt(RequestIndex, EAllowShrinking::No)
279 Операция — delete Request
```

<a id="sym-1258271"></a>

## FRemoteSubsystem::SetActiveRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 282 · function

```
void FRemoteSubsystem::SetActiveRequest(FRemoteTransactionId RequestId)
```

AST · строки 282–286

```
284 Записывает в ActiveRequest значение TryGetRequest(RequestId)
285 Вызывает check(ActiveRequest)
```

<a id="sym-1258272"></a>

## FRemoteSubsystem::ClearActiveRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 288 · function

```
void FRemoteSubsystem::ClearActiveRequest()
```

Выполняет присваивание ActiveRequest из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 288–291

```
290 Записывает в ActiveRequest значение nullptr
```

<a id="sym-1258273"></a>

## UE::RemoteExecutor::FSpeculationExecutionScope::FSpeculationExecutionScope

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 337 · prototype

```
UE::RemoteExecutor::FSpeculationExecutionScope::FSpeculationExecutionScope()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246557)

<a id="sym-1258274"></a>

## UE::RemoteExecutor::FSpeculationExecutionScope::~FSpeculationExecutionScope

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 338 · prototype

```
UE::RemoteExecutor::FSpeculationExecutionScope::~FSpeculationExecutionScope()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246558)

<a id="sym-1258275"></a>

## UE::RemoteExecutor::CreateRemoteExecutor

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 359 · prototype

```
FRemoteExecutor * UE::RemoteExecutor::CreateRemoteExecutor(FRemoteServerId LocalServerId,FRemoteExecutorDelegates * Delegates)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246553)

<a id="sym-1258276"></a>

## UE::RemoteExecutor::DestroyRemoteExecutor

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 363 · prototype

```
void UE::RemoteExecutor::DestroyRemoteExecutor(FRemoteExecutor * Executor)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246554)

<a id="sym-1258277"></a>

## UE::RemoteExecutor::SetRemoteExecutorForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 365 · prototype

```
void UE::RemoteExecutor::SetRemoteExecutorForTesting(FRemoteExecutor * Executor)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246555)

<a id="sym-1258278"></a>

## UE::RemoteExecutor::SetSingleStepModeForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 366 · prototype

```
void UE::RemoteExecutor::SetSingleStepModeForTesting(bool bEnable)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246556)

<a id="sym-1258279"></a>

## UE::RemoteExecutor::IsRemoteExecutorActive

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 368 · prototype

```
bool UE::RemoteExecutor::IsRemoteExecutorActive()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246559)

<a id="sym-1258280"></a>

## UE::RemoteExecutor::IsSpeculationMode

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 370 · prototype

```
bool UE::RemoteExecutor::IsSpeculationMode()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246560)

<a id="sym-1258281"></a>

## UE::RemoteExecutor::RegisterRemoteSubsystem

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 371 · prototype

```
void UE::RemoteExecutor::RegisterRemoteSubsystem(FRemoteExecutor * Executor,FRemoteSubsystemBase * Subsystem)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246561)

<a id="sym-1258282"></a>

## UE::RemoteExecutor::NotifyNetworkIsWaiting

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 374 · prototype

```
void UE::RemoteExecutor::NotifyNetworkIsWaiting()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246562)

Комментарий исходника

```
Notify the executor that the network is waiting (we should tick it next chance we get)
```

<a id="sym-1258283"></a>

## UE::RemoteExecutor::ExecuteTransactional

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 376 · prototype

```
void UE::RemoteExecutor::ExecuteTransactional(FName WorkName,const TFunctionRef<void (void)> & Work)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246578)

<a id="sym-1258284"></a>

## UE::RemoteExecutor::ExecuteTransactionalWithExplicitPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 377 · prototype

```
void UE::RemoteExecutor::ExecuteTransactionalWithExplicitPriority(FName WorkName,FRemoteWorkPriority WorkPriority,const TFunctionRef<void (void)> & Work)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246577)

<a id="sym-1258285"></a>

## UE::RemoteExecutor::EnqueueWorkWithExplicitPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 378 · prototype

```
void UE::RemoteExecutor::EnqueueWorkWithExplicitPriority(FName WorkName,FRemoteWorkPriority WorkPriority,bool bIsTransactional,TUniqueFunction<void (void)> && Work)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246579)

<a id="sym-1258286"></a>

## UE::RemoteExecutor::EnqueueWork

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 379 · prototype

```
void UE::RemoteExecutor::EnqueueWork(FName WorkName,bool bIsTransactional,TUniqueFunction<void (void)> && Work)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246580)

<a id="sym-1258287"></a>

## UE::RemoteExecutor::EnqueueMigrationWork

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 380 · prototype

```
void UE::RemoteExecutor::EnqueueMigrationWork(FName WorkName,TUniqueFunction<void (void)> && InWork)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246581)

<a id="sym-1258288"></a>

## UE::RemoteExecutor::EnqueueWorkListWithExplicitPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 381 · prototype

```
void UE::RemoteExecutor::EnqueueWorkListWithExplicitPriority(FName WorkName,FRemoteWorkPriority WorkPriority,bool bIsTransactional,TArray<TUniqueFunction<void (void)>> && WorkList)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246582)

<a id="sym-1258289"></a>

## UE::RemoteExecutor::EnqueueWorkList

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 382 · prototype

```
void UE::RemoteExecutor::EnqueueWorkList(FName WorkName,bool bIsTransactional,TArray<TUniqueFunction<void (void)>> && WorkList)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246583)

<a id="sym-1258290"></a>

## UE::RemoteExecutor::ExecutePendingWork

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 383 · prototype

```
void UE::RemoteExecutor::ExecutePendingWork()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246575)

<a id="sym-1258291"></a>

## UE::RemoteExecutor::HasPendingWork

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 384 · prototype

```
bool UE::RemoteExecutor::HasPendingWork()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246576)

<a id="sym-1258292"></a>

## UE::RemoteExecutor::AbortCurrentTransaction

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 386 · prototype

```
void UE::RemoteExecutor::AbortCurrentTransaction(EAbortTransactionBehavior AbortBehavior,ERemoteExecutorAbortReason AbortReason,FStringView AbortDescription)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246563)

<a id="sym-1258293"></a>

## UE::RemoteExecutor::AbortTransactionRequiresDependencies

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 388 · prototype

```
void UE::RemoteExecutor::AbortTransactionRequiresDependencies(FStringView Description)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246564)

<a id="sym-1258294"></a>

## UE::RemoteExecutor::AbortTransactionAndAbandonWork

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 389 · prototype

```
void UE::RemoteExecutor::AbortTransactionAndAbandonWork(FStringView Description)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246565)

<a id="sym-1258295"></a>

## UE::RemoteExecutor::TransactionRequiresMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 391 · prototype

```
void UE::RemoteExecutor::TransactionRequiresMultiServerCommit(FStringView Description)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246566)

<a id="sym-1258296"></a>

## UE::RemoteExecutor::BeginRemoteMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 393 · prototype

```
void UE::RemoteExecutor::BeginRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId,FRemoteWorkPriority RequestPriority)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246567)

<a id="sym-1258297"></a>

## UE::RemoteExecutor::ReadyRemoteMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 394 · prototype

```
void UE::RemoteExecutor::ReadyRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246573)

<a id="sym-1258298"></a>

## UE::RemoteExecutor::AbandonRemoteMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 395 · prototype

```
void UE::RemoteExecutor::AbandonRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246569)

<a id="sym-1258299"></a>

## UE::RemoteExecutor::EndRemoteMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 396 · prototype

```
void UE::RemoteExecutor::EndRemoteMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246568)

<a id="sym-1258300"></a>

## UE::RemoteExecutor::EnqueueRemoteMultiServerCommitAction

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 397 · prototype

```
void UE::RemoteExecutor::EnqueueRemoteMultiServerCommitAction(FRemoteServerId ServerId,FRemoteTransactionId RequestId,TUniqueFunction<void ()> && Action)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246570)

<a id="sym-1258301"></a>

## UE::RemoteExecutor::ReadyMultiServerCommitResponse

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 399 · prototype

```
void UE::RemoteExecutor::ReadyMultiServerCommitResponse(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246571)

<a id="sym-1258302"></a>

## UE::RemoteExecutor::AbortMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 400 · prototype

```
void UE::RemoteExecutor::AbortMultiServerCommit(FRemoteServerId ServerId,FRemoteTransactionId RequestId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246572)

<a id="sym-1258303"></a>

## UE::RemoteExecutor::CreateRootWorkPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteExecutor.h, строка 402 · prototype

```
FRemoteWorkPriority UE::RemoteExecutor::CreateRootWorkPriority()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246574)

<a id="sym-1258304"></a>

## UE::FRemoteHeapOutgoingLineRequest::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 96 · function

```
FString UE::FRemoteHeapOutgoingLineRequest::ToString() const
```

AST · строки 96–104

```
98 Возвращает FString::Format(TEXT("[address %llx dest %s %s %s%s]"), {Address, *DestinationServerId.ToString(), *RequestPriority.ToString(), RequestedAccess == ERemoteHeapLineState::Exclusive ? TEXT("exclusive") : TEXT("read"), bNeedsData ? TEXT(" needs-data") : TEXT("")})
```

<a id="sym-1258305"></a>

## UE::FRemoteHeapLineRequest::AreAcksSatisfied

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 126 · function

```
bool UE::FRemoteHeapLineRequest::AreAcksSatisfied() const
```

AST · строки 126–140

```
128 Если (ReceivedAcks.Num() < NeededAcks.Num())
130   Возвращает false
132 Перебор — for (const FRemoteServerId& Needed : NeededAcks)
134   Если (!ReceivedAcks.Contains(Needed))
136     Возвращает false
139 Возвращает true
```

<a id="sym-1258306"></a>

## UE::FRemoteHeap::NotifyIndividualRequestsDeallocated

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 159 · prototype

```
void UE::FRemoteHeap::NotifyIndividualRequestsDeallocated(const TArray<FRemoteHeapOutgoingLineRequest> & IndividualRequests)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246621)

<a id="sym-1258307"></a>

## UE::FRemoteHeap::ForwardIndividualRequests

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 160 · prototype

```
void UE::FRemoteHeap::ForwardIndividualRequests(FRemoteServerId DestinationServer,const TArray<FRemoteHeapOutgoingLineRequest> & IndividualRequests,bool bForceNeedsData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246620)

<a id="sym-1258308"></a>

## UE::FRemoteHeap::FindHeapLine

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 163 · prototype

```
SRemoteHeapLineEntry * UE::FRemoteHeap::FindHeapLine(uint64 Address)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246622)

<a id="sym-1258309"></a>

## UE::FRemoteHeap::FindHeapLine

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 164 · prototype

```
const SRemoteHeapLineEntry * UE::FRemoteHeap::FindHeapLine(uint64 Address) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246623)

<a id="sym-1258310"></a>

## UE::FRemoteHeap::ProcessExclusiveLineRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 165 · prototype

```
ELineRequestAction UE::FRemoteHeap::ProcessExclusiveLineRequest(FRemoteHeapOutgoingLineRequests & LineRequests,SRemoteHeapLineEntry & LineEntry,const FRemoteHeapOutgoingLineRequest & HighestPriorityRequest)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246624)

<a id="sym-1258311"></a>

## UE::FRemoteHeap::ProcessSharedLineRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 166 · prototype

```
ELineRequestAction UE::FRemoteHeap::ProcessSharedLineRequest(FRemoteHeapOutgoingLineRequests & LineRequests,SRemoteHeapLineEntry & LineEntry,const FRemoteHeapOutgoingLineRequest & HighestPriorityRequest)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246625)

<a id="sym-1258312"></a>

## UE::FRemoteHeap::CreateInstance

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 170 · prototype

```
void UE::FRemoteHeap::CreateInstance(class FRemoteExecutor * Executor,FRemoteServerId LocalServerId,FRemoteHeapAllocatorOverride * AllocatorOverride=nullptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246618)

<a id="sym-1258313"></a>

## UE::FRemoteHeap::GetRemoteHeapBaseAddressForServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 171 · prototype

```
uint64 UE::FRemoteHeap::GetRemoteHeapBaseAddressForServerId(FRemoteServerId ServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246607)

<a id="sym-1258314"></a>

## UE::FRemoteHeap::GetHeapLinesForTesting

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 173 · function

```
const TArray<SRemoteHeapLineEntry> & UE::FRemoteHeap::GetHeapLinesForTesting() const
```

Границы Ctags · строки 173–173

```
173 Возвращает HeapLines
```

<a id="sym-1258315"></a>

## UE::FRemoteHeap::NameForDebug

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 175 · function

```
const TCHAR * UE::FRemoteHeap::NameForDebug()
```

Возвращает результат TEXT с аргументами "RemoteHeap". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает TEXT("RemoteHeap")
```

<a id="sym-1258316"></a>

## UE::FRemoteHeap::BeginRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 176 · prototype

```
void UE::FRemoteHeap::BeginRequest()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246619)

<a id="sym-1258317"></a>

## UE::FRemoteHeap::TickSubsystem

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 177 · prototype

```
void UE::FRemoteHeap::TickSubsystem()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246626)

<a id="sym-1258318"></a>

## UE::FRemoteHeap::TickRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 178 · prototype

```
void UE::FRemoteHeap::TickRequest()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246627)

<a id="sym-1258319"></a>

## UE::FRemoteHeap::TickAbortedRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 179 · prototype

```
void UE::FRemoteHeap::TickAbortedRequest()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246628)

<a id="sym-1258320"></a>

## UE::FRemoteHeap::AreDependenciesSatisfied

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 180 · prototype

```
bool UE::FRemoteHeap::AreDependenciesSatisfied() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246629)

<a id="sym-1258321"></a>

## UE::FRemoteHeap::EndRequest

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 181 · prototype

```
void UE::FRemoteHeap::EndRequest(bool bTransactionCommitted)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246630)

<a id="sym-1258322"></a>

## UE::FRemoteHeap::BeginMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 183 · prototype

```
void UE::FRemoteHeap::BeginMultiServerCommit(TArray<FRemoteServerId> & OutMultiServerCommitRemoteServers)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246631)

<a id="sym-1258323"></a>

## UE::FRemoteHeap::ExecuteMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 184 · prototype

```
void UE::FRemoteHeap::ExecuteMultiServerCommit()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246632)

<a id="sym-1258324"></a>

## UE::FRemoteHeap::AbortMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 185 · prototype

```
void UE::FRemoteHeap::AbortMultiServerCommit()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246633)

<a id="sym-1258325"></a>

## UE::FRemoteHeap::CommitMultiServerCommit

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 186 · prototype

```
void UE::FRemoteHeap::CommitMultiServerCommit()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246634)

<a id="sym-1258326"></a>

## UE::FRemoteHeap::OnLineReceived

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 188 · prototype

```
void UE::FRemoteHeap::OnLineReceived(uint64 Address,const TArray<uint8> & Data,FRemoteServerId LastMutatorServerId,uint64 LineVersion,FRemoteServerId SenderServerId,uint64 AllocationBase,uint64 AllocationSize)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246635)

<a id="sym-1258327"></a>

## UE::FRemoteHeap::OnReadLineRequested

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 192 · prototype

```
void UE::FRemoteHeap::OnReadLineRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246638)

<a id="sym-1258328"></a>

## UE::FRemoteHeap::OnExclusiveRequested

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 195 · prototype

```
void UE::FRemoteHeap::OnExclusiveRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination,bool bNeedsData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246639)

<a id="sym-1258329"></a>

## UE::FRemoteHeap::OnExclusiveAck

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 198 · prototype

```
void UE::FRemoteHeap::OnExclusiveAck(uint64 Address,uint64 LineVersion,FRemoteServerId AckingServer,const TArray<FRemoteServerId> & ForwardedServers)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246640)

<a id="sym-1258330"></a>

## UE::FRemoteHeap::OnLineDeallocated

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 202 · prototype

```
void UE::FRemoteHeap::OnLineDeallocated(uint64 Address)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246641)

<a id="sym-1258331"></a>

## UE::FRemoteHeap::ExtractHeapRangeReadonly

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 204 · prototype

```
void UE::FRemoteHeap::ExtractHeapRangeReadonly(uint64 StartAddress,uint64 Size,void * DstData,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246642)

<a id="sym-1258332"></a>

## UE::FRemoteHeap::InsertHeapRangeMutable

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 205 · prototype

```
void UE::FRemoteHeap::InsertHeapRangeMutable(uint64 StartAddress,uint64 Size,const void * SrcData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246643)

<a id="sym-1258333"></a>

## UE::FRemoteHeap::RemoteHeapRead1

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 207 · prototype

```
uint8 UE::FRemoteHeap::RemoteHeapRead1(uint64 Addr,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246644)

<a id="sym-1258334"></a>

## UE::FRemoteHeap::RemoteHeapWrite1

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 208 · prototype

```
void UE::FRemoteHeap::RemoteHeapWrite1(uint64 Addr,uint8 Value)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246645)

<a id="sym-1258335"></a>

## UE::FRemoteHeap::RemoteHeapRead2

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 210 · prototype

```
uint16 UE::FRemoteHeap::RemoteHeapRead2(uint64 Addr,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246646)

<a id="sym-1258336"></a>

## UE::FRemoteHeap::RemoteHeapWrite2

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 211 · prototype

```
void UE::FRemoteHeap::RemoteHeapWrite2(uint64 Addr,uint16 Value)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246647)

<a id="sym-1258337"></a>

## UE::FRemoteHeap::RemoteHeapRead4

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 213 · prototype

```
uint32 UE::FRemoteHeap::RemoteHeapRead4(uint64 Addr,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246648)

<a id="sym-1258338"></a>

## UE::FRemoteHeap::RemoteHeapWrite4

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 214 · prototype

```
void UE::FRemoteHeap::RemoteHeapWrite4(uint64 Addr,uint32 Value)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246649)

<a id="sym-1258339"></a>

## UE::FRemoteHeap::RemoteHeapRead8

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 216 · prototype

```
uint64 UE::FRemoteHeap::RemoteHeapRead8(uint64 Addr,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246650)

<a id="sym-1258340"></a>

## UE::FRemoteHeap::RemoteHeapWrite8

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 217 · prototype

```
void UE::FRemoteHeap::RemoteHeapWrite8(uint64 Addr,uint64 Value)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246651)

<a id="sym-1258341"></a>

## UE::FRemoteHeap::RemoteHeapRead

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 219 · prototype

```
void UE::FRemoteHeap::RemoteHeapRead(void * DestPointer,uint64 Size,uint64 SourceAddress,bool bWillWriteHint)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246652)

<a id="sym-1258342"></a>

## UE::FRemoteHeap::RemoteHeapWrite

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 220 · prototype

```
void UE::FRemoteHeap::RemoteHeapWrite(uint64 DestAddress,uint64 Size,const void * SourcePointer)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246653)

<a id="sym-1258343"></a>

## UE::FRemoteHeap::RemoteHeapAllocate

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 222 · prototype

```
void * UE::FRemoteHeap::RemoteHeapAllocate(uint64 Size)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246654)

<a id="sym-1258344"></a>

## UE::FRemoteHeap::RemoteHeapDeallocate

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 223 · prototype

```
void UE::FRemoteHeap::RemoteHeapDeallocate(void * Ptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246655)

<a id="sym-1258345"></a>

## UE::RemoteHeapOnLineReceived

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 226 · prototype

```
void UE::RemoteHeapOnLineReceived(uint64 Address,const TArray<uint8> & Data,FRemoteServerId LastMutatorServerId,uint64 LineVersion,FRemoteServerId SenderServerId,uint64 AllocationBase,uint64 AllocationSize)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246656)

<a id="sym-1258346"></a>

## UE::RemoteHeapOnLineRequested

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 229 · prototype

```
void UE::RemoteHeapOnLineRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246657)

<a id="sym-1258347"></a>

## UE::RemoteHeapOnExclusiveRequested

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 231 · prototype

```
void UE::RemoteHeapOnExclusiveRequested(uint64 Address,FRemoteWorkPriority Priority,FRemoteServerId Destination,bool bNeedsData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246658)

<a id="sym-1258348"></a>

## UE::RemoteHeapOnExclusiveAck

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 233 · prototype

```
void UE::RemoteHeapOnExclusiveAck(uint64 Address,uint64 LineVersion,FRemoteServerId AckingServer,const TArray<FRemoteServerId> & ForwardedServers)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246659)

<a id="sym-1258349"></a>

## UE::RemoteHeapOnLineDeallocated

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 236 · prototype

```
void UE::RemoteHeapOnLineDeallocated(uint64 Address)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246660)

<a id="sym-1258350"></a>

## UE::RemoteHeapDeallocate

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 237 · prototype

```
void UE::RemoteHeapDeallocate(uint64 Address)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246661)

<a id="sym-1258351"></a>

## UE::FRemoteHeapCoverage::Reset

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 289 · prototype

```
void UE::FRemoteHeapCoverage::Reset()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246601)

Комментарий исходника

```
Clears coverage. Call at the start of each test.
```

<a id="sym-1258352"></a>

## UE::FRemoteHeapCoverage::RecordFlow

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 292 · prototype

```
void UE::FRemoteHeapCoverage::RecordFlow(ERemoteHeapCoverageFlow Flow)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246602)

Комментарий исходника

```
Records that a flow was reached.
```

<a id="sym-1258353"></a>

## UE::FRemoteHeapCoverage::GetCoveredFlows

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 295 · prototype

```
uint64 UE::FRemoteHeapCoverage::GetCoveredFlows()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246603)

Комментарий исходника

```
Returns the coverage bitfield (since last Reset).
```

<a id="sym-1258354"></a>

## UE::FRemoteHeapCoverage::IsFlowCovered

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 298 · prototype

```
bool UE::FRemoteHeapCoverage::IsFlowCovered(ERemoteHeapCoverageFlow Flow)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246604)

Комментарий исходника

```
Returns true if the given flow was hit since the last Reset.
```

<a id="sym-1258355"></a>

## UE::FRemoteHeapCoverage::GetFullCoverageMask

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 301 · prototype

```
uint64 UE::FRemoteHeapCoverage::GetFullCoverageMask()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246605)

Комментарий исходника

```
Returns a mask with a bit set for every defined flow (i.e. full coverage).
```

<a id="sym-1258356"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::~ForAnyElementType

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 315 · prototype

```
UE::FRemoteHeapAllocator::ForAnyElementType::~ForAnyElementType()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246663)

<a id="sym-1258357"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::GetAllocation

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 317 · function

```
void * UE::FRemoteHeapAllocator::ForAnyElementType::GetAllocation() const
```

AST · строки 317–320

```
319 Возвращает Allocation
```

<a id="sym-1258358"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::GetInitialCapacity

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 322 · function

```
SizeType UE::FRemoteHeapAllocator::ForAnyElementType::GetInitialCapacity() const
```

AST · строки 322–325

```
324 Возвращает 0
```

<a id="sym-1258359"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::CalculateSlackReserve

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 327 · function

```
SizeType UE::FRemoteHeapAllocator::ForAnyElementType::CalculateSlackReserve(SizeType NewMax,SizeType NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackReserve с аргументами NewMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–330

```
329 Возвращает DefaultCalculateSlackReserve(NewMax, NumBytesPerElement, false)
```

<a id="sym-1258360"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::CalculateSlackShrink

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 332 · function

```
SizeType UE::FRemoteHeapAllocator::ForAnyElementType::CalculateSlackShrink(SizeType NewMax,SizeType CurrentMax,SizeType NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackShrink с аргументами NewMax, CurrentMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–335

```
334 Возвращает DefaultCalculateSlackShrink(NewMax, CurrentMax, NumBytesPerElement, false)
```

<a id="sym-1258361"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::CalculateSlackGrow

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 337 · function

```
SizeType UE::FRemoteHeapAllocator::ForAnyElementType::CalculateSlackGrow(SizeType NewMax,SizeType CurrentMax,SizeType NumBytesPerElement) const
```

Возвращает результат DefaultCalculateSlackGrow с аргументами NewMax, CurrentMax, NumBytesPerElement, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает DefaultCalculateSlackGrow(NewMax, CurrentMax, NumBytesPerElement, false)
```

<a id="sym-1258362"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::GetAllocatedSize

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 342 · function

```
SizeType UE::FRemoteHeapAllocator::ForAnyElementType::GetAllocatedSize(SizeType CurrentMax,SizeType NumBytesPerElement) const
```

AST · строки 342–345

```
344 Возвращает CurrentMax * NumBytesPerElement
```

<a id="sym-1258363"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::HasAllocation

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 347 · function

```
bool UE::FRemoteHeapAllocator::ForAnyElementType::HasAllocation() const
```

Результат определяет оператор != для левого операнда Allocation и правого операнда nullptr.

AST · строки 347–350

```
349 Возвращает Allocation != nullptr
```

<a id="sym-1258364"></a>

## UE::FRemoteHeapAllocator::ForAnyElementType::ResizeAllocation

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 352 · prototype

```
void UE::FRemoteHeapAllocator::ForAnyElementType::ResizeAllocation(SizeType CurrentNum,SizeType NewMax,SizeType NumBytesPerElement)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258365"></a>

## UE::FRemoteHeapAllocator::ForElementType::GetAllocation

Source/Runtime/CoreUObject/Public/UObject/RemoteHeap.h, строка 361 · function

```
ElementType * UE::FRemoteHeapAllocator::ForElementType::GetAllocation() const
```

AST · строки 361–364

```
363 Возвращает (ElementType*)ForAnyElementType::GetAllocation()
```

<a id="sym-1258366"></a>

## UE::RemoteObject::IsPointerOnRemoteHeap

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 25 · prototype

```
bool UE::RemoteObject::IsPointerOnRemoteHeap(const void * Pointer)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246664)

<a id="sym-1258367"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::FRemoteObjectClass

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 37 · prototype

```
UE::RemoteObject::Handle::FRemoteObjectClass::FRemoteObjectClass()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258368"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::FRemoteObjectClass

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 38 · prototype

```
UE::RemoteObject::Handle::FRemoteObjectClass::FRemoteObjectClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246707)

<a id="sym-1258369"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::IsNative

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 40 · function

```
bool UE::RemoteObject::Handle::FRemoteObjectClass::IsNative() const
```

AST · строки 40–43

```
42 Возвращает !(PathNameOrClass & 1)
```

<a id="sym-1258370"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::IsValid

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 45 · function

```
bool UE::RemoteObject::Handle::FRemoteObjectClass::IsValid() const
```

AST · строки 45–48

```
47 Возвращает !!PathNameOrClass
```

<a id="sym-1258371"></a>

## UE::RemoteObject::Handle::FRemoteObjectClass::GetClass

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 50 · prototype

```
UClass * UE::RemoteObject::Handle::FRemoteObjectClass::GetClass() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246708)

<a id="sym-1258372"></a>

## UE::RemoteObject::Handle::FRemoteObjectStub::FRemoteObjectStub

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 74 · prototype

```
UE::RemoteObject::Handle::FRemoteObjectStub::FRemoteObjectStub()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258373"></a>

## UE::RemoteObject::Handle::FRemoteObjectStub::FRemoteObjectStub

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 76 · prototype

```
UE::RemoteObject::Handle::FRemoteObjectStub::FRemoteObjectStub(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246709)

<a id="sym-1258374"></a>

## UE::RemoteObject::Handle::GetRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 103 · prototype

```
FRemoteObjectId UE::RemoteObject::Handle::GetRemoteObjectId(TFunctionRef<const UObject * ()> CodeThatReturnsRawUObjectPtr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246722)

Комментарий исходника

```
Advanced use only.
If you are in a situation where you are using raw pointer API's that potentially cause migrations, but you need to
grab the FRemoteObjectId of that UObject, you can use this function.
For the duration of the passed-in CodeThatReturnsRawUObjectPtr, we will disable attempts to resolve remote object pointers.
The UObject that is returned from CodeThatReturnsRawUObjectPtr will be converted to a FRemoteObjectId.
@param CodeThatReturnsRawUObjectPtr a short lambda or function that accesses nothing but the single UObject it is returning.
@return the FRemoteObjectId for the returned value. It can be invalid (in the case of nullptr).
```

<a id="sym-1258375"></a>

## UE::RemoteObject::Handle::ResolveObject

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 111 · prototype

```
UObject * UE::RemoteObject::Handle::ResolveObject(FRemoteObjectStub * Stub,ERemoteReferenceType RefType=ERemoteReferenceType::Strong)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246723)

Комментарий исходника

```
Resolves a remote object given its stub, aborting the active transaction if the object is unavailable
@param Stub Basic data required to migrate a remote object
@param RefType Reference type that wants to resolve an object
@return Resolved object
```

<a id="sym-1258376"></a>

## UE::RemoteObject::Handle::ResolveObject

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 119 · prototype

```
UObject * UE::RemoteObject::Handle::ResolveObject(UObject * Object,ERemoteReferenceType RefType=ERemoteReferenceType::Strong)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246724)

Комментарий исходника

```
Resolves a remote object, aborting the active transaction if the object is unavailable
@param Object Object to resolve (remote object memory that has not yet been GC'd)
@param RefType Reference type that wants to resolve an object
@return Resolved object
```

<a id="sym-1258377"></a>

## UE::RemoteObject::Handle::TouchResidentObject

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 121 · prototype

```
void UE::RemoteObject::Handle::TouchResidentObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246725)

<a id="sym-1258378"></a>

## UE::RemoteObject::Handle::GetClass

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 127 · prototype

```
UClass * UE::RemoteObject::Handle::GetClass(FRemoteObjectId ObjectId,ERemoteObjectGetClassBehavior GetClassBehavior)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246727)

Комментарий исходника

```
Attempts to Get the Class of a given ObjectId without performing a migration.  This will succeed if the ObjectId has ever been local.
If the RemoteObjectId has never been local, you can decide if a Migration will occur or Null should be returned.
```

<a id="sym-1258379"></a>

## UE::RemoteObject::Handle::CanResolveObject

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 135 · prototype

```
bool UE::RemoteObject::Handle::CanResolveObject(FRemoteObjectId ObjectId,ECanResolveObjectBehavior CanResolveObjectBehavior)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246726)

Комментарий исходника

```
Determine if an Object can be resolved (exists in memory, or could be migrated)
@param ObjectId The ObjectId to consider for resolution
@param CanResolveObjectBehavior which behavior semantics should we consider when determining if an object is resolvable?
@return True if a remote object can be resolved using the given behavior semantics
```

<a id="sym-1258380"></a>

## UE::RemoteObject::Handle::GetResidence

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 142 · prototype

```
EResidence UE::RemoteObject::Handle::GetResidence(FRemoteObjectId ObjectId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246710)

Комментарий исходника

```
Gets the current residency of an object
@param ObjectId Id of the object to check
@return Residency of the object
```

<a id="sym-1258381"></a>

## UE::RemoteObject::Handle::GetResidence

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 149 · prototype

```
EResidence UE::RemoteObject::Handle::GetResidence(const FRemoteObjectStub * Stub)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246711)

Комментарий исходника

```
Gets the current residency of an object
@param Stub Remote object stub representing the object to check
@return Residency of the object
```

<a id="sym-1258382"></a>

## UE::RemoteObject::Handle::GetResidence

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 156 · prototype

```
EResidence UE::RemoteObject::Handle::GetResidence(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246712)

Комментарий исходника

```
Gets the current residency of an object
@param Object Object whose residency is to be checked
@return Residency of the object
```

<a id="sym-1258383"></a>

## UE::RemoteObject::Handle::IsRemote

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 163 · prototype

```
bool UE::RemoteObject::Handle::IsRemote(FRemoteObjectId ObjectId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246713)

Комментарий исходника

```
Checks if an object associated with the specified unique id is remote
@return True if an object associated with the specified unique id is remote
```

<a id="sym-1258384"></a>

## UE::RemoteObject::Handle::IsRemote

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 170 · prototype

```
bool UE::RemoteObject::Handle::IsRemote(const FRemoteObjectStub * Stub)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246714)

Комментарий исходника

```
Checks if an object associated with the specified stub is remote
@return True if an object associated with the specified stub is remote
```

<a id="sym-1258385"></a>

## UE::RemoteObject::Handle::IsRemote

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 177 · prototype

```
bool UE::RemoteObject::Handle::IsRemote(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246715)

Комментарий исходника

```
Checks if an object (memory that has not yet been GC'd) is remote
@return True if the object is remote
```

<a id="sym-1258386"></a>

## UE::RemoteObject::Handle::IsOwned

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 182 · prototype

```
bool UE::RemoteObject::Handle::IsOwned(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246716)

Комментарий исходника

```
Checks if a locally resident object is owned by this server
```

<a id="sym-1258387"></a>

## UE::RemoteObject::Handle::IsOwned

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 191 · prototype

```
bool UE::RemoteObject::Handle::IsOwned(FRemoteObjectId ObjectId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246717)

Комментарий исходника

```
Checks if an object id is owned by this server
We are only able to check if we own the object. If we don't
own the object then we don't have a reliable way of knowing
who the owner is, which is why the below GetOwnerServerId
function requires the object be locally resident
```

<a id="sym-1258388"></a>

## UE::RemoteObject::Handle::IsValid

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 199 · prototype

```
bool UE::RemoteObject::Handle::IsValid(FRemoteObjectId ObjectId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246718)

Комментарий исходника

```
Checks if an object id represents a valid object in the same sense as the global IsValid(Object)
This information may not be accurate if an object has been marked as garbage on a remote server and hasn't been migrated back yet
@params ObjectId remote object id
@return true if an object id represents an object that is in memory and is not marked as garbage or a remote object which was not marked as garbage when it was being migrated, otherwise false (or when the provided id is not internally known)
```

<a id="sym-1258389"></a>

## UE::RemoteObject::Handle::GetOwnerServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 204 · prototype

```
FRemoteServerId UE::RemoteObject::Handle::GetOwnerServerId(const UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246720)

Комментарий исходника

```
Get the owner server id for a locally resident object
```

<a id="sym-1258390"></a>

## UE::RemoteObject::Handle::GetOwnerServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 209 · prototype

```
FRemoteServerId UE::RemoteObject::Handle::GetOwnerServerId(FRemoteObjectId ObjectId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246719)

Комментарий исходника

```
Get the owner server id for the specified object id (may not report the correct owner if the object is not local)
```

<a id="sym-1258391"></a>

## UE::RemoteObject::Handle::ChangeOwnerServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 214 · prototype

```
void UE::RemoteObject::Handle::ChangeOwnerServerId(const UObject * Object,FRemoteServerId NewOwnerServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246721)

Комментарий исходника

```
Sets the owner server id for a locally resident object
```

<a id="sym-1258392"></a>

## UE::RemoteObject::Handle::IsTransactionallyPostMigratingObjects

Source/Runtime/CoreUObject/Public/UObject/RemoteObject.h, строка 219 · prototype

```
bool UE::RemoteObject::Handle::IsTransactionallyPostMigratingObjects()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246728)

Комментарий исходника

```
Checks if the current callstack is inside of a transactional PostMigrate step of migrating objects to this server
```

<a id="sym-1258393"></a>

## FRemoteObjectTables::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 20 · function

```
bool FRemoteObjectTables::Compare(const FRemoteObjectTables & InOtherTables) const
```

AST · строки 20–23

```
22 Возвращает Names == InOtherTables.Names && RemoteIds == InOtherTables.RemoteIds
```

<a id="sym-1258394"></a>

## FRemoteObjectTables::Num

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 25 · function

```
UE_FORCEINLINE_HINT int32 FRemoteObjectTables::Num() const
```

Возвращает результат Names.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Names.Num()
```

<a id="sym-1258395"></a>

## FRemoteObjectTables::AddUniqueName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 30 · function

```
FNameIndexType FRemoteObjectTables::AddUniqueName(const FName & Name)
```

AST · строки 30–38

```
32 Объявляет — int32 NameIndex = Names.IndexOfByKey(Name);
33 Если (NameIndex == INDEX_NONE)
35   Записывает в NameIndex значение Names.Add(Name)
37 Возвращает IntCastChecked<FNameIndexType>(NameIndex)
```

<a id="sym-1258396"></a>

## FRemoteObjectTables::Serialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 40 · prototype

```
void FRemoteObjectTables::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246765)

<a id="sym-1258397"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 43 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteObjectTables & Tables)
```

Границы Ctags · строки 43–47

```
45 Вызывает Tables.Serialize(Ar)
46 Возвращает Ar
```

<a id="sym-1258398"></a>

## FPackedRemoteObjectPathName::Num

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 61 · function

```
UE_FORCEINLINE_HINT int32 FPackedRemoteObjectPathName::Num() const
```

Возвращает результат Names.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Names.Num()
```

<a id="sym-1258399"></a>

## FPackedRemoteObjectPathName::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 69 · function

```
bool FPackedRemoteObjectPathName::Compare(const FPackedRemoteObjectPathName & InOtherPathName) const
```

AST · строки 69–72

```
71 Возвращает RemoteIds == InOtherPathName.RemoteIds && Names == InOtherPathName.Names
```

<a id="sym-1258400"></a>

## FPackedRemoteObjectPathName::GetSegmentName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 74 · function

```
UE_FORCEINLINE_HINT FName FPackedRemoteObjectPathName::GetSegmentName(int32 InSegmentIndex,const FRemoteObjectTables & InTables) const
```

AST · строки 74–77

```
76 Возвращает InTables.Names[Names[InSegmentIndex]]
```

<a id="sym-1258401"></a>

## FPackedRemoteObjectPathName::GetSegmentId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 79 · function

```
UE_FORCEINLINE_HINT FRemoteObjectId FPackedRemoteObjectPathName::GetSegmentId(int32 InSegmentIndex,const FRemoteObjectTables & InTables) const
```

AST · строки 79–82

```
81 Возвращает InTables.RemoteIds[RemoteIds[InSegmentIndex]]
```

<a id="sym-1258402"></a>

## FPackedRemoteObjectPathName::Resolve

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 84 · prototype

```
UObject * FPackedRemoteObjectPathName::Resolve(const FRemoteObjectTables & InTables) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246766)

<a id="sym-1258403"></a>

## FPackedRemoteObjectPathName::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 85 · prototype

```
FString FPackedRemoteObjectPathName::ToString(const FRemoteObjectTables & InTables,int32 InMinPathSegmentIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246768)

<a id="sym-1258404"></a>

## FPackedRemoteObjectPathName::Serialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 86 · prototype

```
void FPackedRemoteObjectPathName::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246767)

<a id="sym-1258405"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 89 · function

```
FArchive & operator <<(FArchive & Ar,FPackedRemoteObjectPathName & PathName)
```

Границы Ctags · строки 89–93

```
91 Вызывает PathName.Serialize(Ar)
92 Возвращает Ar
```

<a id="sym-1258406"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 102 · prototype

```
FRemoteObjectPathName::FRemoteObjectPathName()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258407"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 103 · prototype

```
FRemoteObjectPathName::FRemoteObjectPathName(FRemoteObjectPathName &&)
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258408"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 104 · prototype

```
FRemoteObjectPathName::FRemoteObjectPathName(UObject * InObject)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246770)

<a id="sym-1258409"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 105 · prototype

```
FRemoteObjectPathName::FRemoteObjectPathName(FRemoteObjectId RemoteId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246771)

<a id="sym-1258410"></a>

## FRemoteObjectPathName::operator =

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 106 · prototype

```
FRemoteObjectPathName & FRemoteObjectPathName::operator =(FRemoteObjectPathName &&)
```

Явное объявление · строки 106–106

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258411"></a>

## FRemoteObjectPathName::FRemoteObjectPathName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 108 · prototype

```
FRemoteObjectPathName::FRemoteObjectPathName(const FRemoteObjectPathName &)
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258412"></a>

## FRemoteObjectPathName::operator =

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 109 · prototype

```
FRemoteObjectPathName & FRemoteObjectPathName::operator =(const FRemoteObjectPathName &)
```

Явное объявление · строки 109–109

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258413"></a>

## FRemoteObjectPathName::GetSegmentName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 111 · function

```
UE_FORCEINLINE_HINT FName FRemoteObjectPathName::GetSegmentName(int32 InSegmentIndex,const FRemoteObjectTables &) const
```

Возвращает результат индексирования Names значением InSegmentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Names.

AST · строки 111–114

```
113 Возвращает Names[InSegmentIndex]
```

<a id="sym-1258414"></a>

## FRemoteObjectPathName::GetSegmentId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 116 · function

```
UE_FORCEINLINE_HINT FRemoteObjectId FRemoteObjectPathName::GetSegmentId(int32 InSegmentIndex,const FRemoteObjectTables &) const
```

Возвращает результат индексирования RemoteIds значением InSegmentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа RemoteIds.

AST · строки 116–119

```
118 Возвращает RemoteIds[InSegmentIndex]
```

<a id="sym-1258415"></a>

## FRemoteObjectPathName::GetObjectName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 121 · function

```
UE_FORCEINLINE_HINT FName FRemoteObjectPathName::GetObjectName() const
```

AST · строки 121–128

```
123 Если (Names.Num())
125   Возвращает Names[0]
127 Возвращает FName()
```

<a id="sym-1258416"></a>

## FRemoteObjectPathName::Resolve

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 130 · prototype

```
UObject * FRemoteObjectPathName::Resolve() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246772)

<a id="sym-1258417"></a>

## FRemoteObjectPathName::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectPathName.h, строка 131 · prototype

```
FString FRemoteObjectPathName::ToString(int32 InMinPathSegmentIndex=0) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246773)

<a id="sym-1258418"></a>

## FRemoteObjectBytes::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 27 · function

```
bool FRemoteObjectBytes::Compare(const FRemoteObjectBytes & InOtherData) const
```

Результат определяет оператор == для левого операнда Bytes и правого операнда InOtherData.Bytes.

AST · строки 27–30

```
29 Возвращает Bytes == InOtherData.Bytes
```

<a id="sym-1258419"></a>

## FPackedRemoteObjectHeader::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 42 · function

```
bool FPackedRemoteObjectHeader::Compare(const FPackedRemoteObjectHeader & InOtherHeader) const
```

AST · строки 42–45

```
44 Возвращает NameIndex == InOtherHeader.NameIndex && IdIndex == InOtherHeader.IdIndex && ClassIndex == InOtherHeader.ClassIndex
```

<a id="sym-1258420"></a>

## FSerializedRemoteObjectIterator::FSerializedRemoteObjectIterator

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 58 · function

```
FSerializedRemoteObjectIterator::FSerializedRemoteObjectIterator(const FRemoteObjectData & InData,int32 InIndex=0)
```

AST · строки 58–62

```
59 Инициализирует — : Data(InData) , Index(InIndex)
61 Пустое тело функции.
```

<a id="sym-1258421"></a>

## FSerializedRemoteObjectIterator::operator ++

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 63 · function

```
FSerializedRemoteObjectIterator & FSerializedRemoteObjectIterator::operator ++()
```

Границы Ctags · строки 63–67

```
65 Операция — ++Index
66 Возвращает *this
```

<a id="sym-1258422"></a>

## FSerializedRemoteObjectIterator::UEOpEquals

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 69 · function

```
bool FSerializedRemoteObjectIterator::UEOpEquals(const FSerializedRemoteObjectIterator & Other) const
```

AST · строки 69–72

```
71 Возвращает (Index == Other.Index)
```

<a id="sym-1258423"></a>

## FSerializedRemoteObjectIterator::GetIndex

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 73 · function

```
int32 FSerializedRemoteObjectIterator::GetIndex() const
```

AST · строки 73–76

```
75 Возвращает Index
```

<a id="sym-1258424"></a>

## FSerializedRemoteObjectIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 78 · prototype

```
FSerializedRemoteObjectIterator::operator bool() const
```

[Разбор связанной реализации](symbols-1259.md#sym-1258438)

Комментарий исходника

```
operator bool is for the old UE-style iterator iteration support
```

<a id="sym-1258425"></a>

## FSerializedRemoteObjectIterator::GetId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 79 · prototype

```
FRemoteObjectId FSerializedRemoteObjectIterator::GetId() const
```

[Разбор связанной реализации](symbols-1259.md#sym-1258439)

<a id="sym-1258426"></a>

## FSerializedRemoteObjectIterator::GetName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 80 · prototype

```
FName FSerializedRemoteObjectIterator::GetName() const
```

[Разбор связанной реализации](symbols-1259.md#sym-1258440)

<a id="sym-1258427"></a>

## FSerializedRemoteObjectIterator::GetClass

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 81 · prototype

```
UClass * FSerializedRemoteObjectIterator::GetClass() const
```

[Разбор связанной реализации](symbols-1259.md#sym-1258441)

<a id="sym-1258428"></a>

## FSerializedRemoteObjectIterator::operator *

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 82 · function

```
FRemoteObjectId FSerializedRemoteObjectIterator::operator *() const
```

Возвращает результат GetId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GetId()
```

<a id="sym-1258429"></a>

## FRemoteObjectData::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 107 · prototype

```
bool FRemoteObjectData::Compare(const FRemoteObjectData & InOtherData) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246930)

Комментарий исходника

```
Returns true if both structures contain identical data
```

<a id="sym-1258430"></a>

## FRemoteObjectData::GetNumBytes

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 112 · function

```
int32 FRemoteObjectData::GetNumBytes() const
```

AST · строки 112–120

```
114 Объявляет — int32 Num = 0;
115 Перебор — for (const FRemoteObjectBytes& Chunk : Bytes)
117   Обновляет Num операцией += с Chunk.Bytes.Num()
119 Возвращает Num
```

<a id="sym-1258431"></a>

## FRemoteObjectData::GetRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 125 · function

```
FRemoteObjectId FRemoteObjectData::GetRemoteObjectId(FRemoteObjectTables::FNameIndexType IdIndex) const
```

Возвращает результат индексирования Tables.RemoteIds значением IdIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Tables.RemoteIds.

AST · строки 125–128

```
127 Возвращает Tables.RemoteIds[IdIndex]
```

<a id="sym-1258432"></a>

## FRemoteObjectData::GetSerializedObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 135 · function

```
FRemoteObjectId FRemoteObjectData::GetSerializedObjectId(int32 ObjectIndex) const
```

Возвращает результат GetRemoteObjectId с аргументами SerializedObjectHeaders[ObjectIndex].IdIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает GetRemoteObjectId(SerializedObjectHeaders[ObjectIndex].IdIndex)
```

<a id="sym-1258433"></a>

## FRemoteObjectData::GetRootSerializedObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 144 · function

```
FRemoteObjectId FRemoteObjectData::GetRootSerializedObjectId() const
```

AST · строки 144–147

```
146 Возвращает SerializedObjectHeaders.Num() ? GetSerializedObjectId(0) : FRemoteObjectId()
```

<a id="sym-1258434"></a>

## FRemoteObjectData::GetName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 152 · function

```
FName FRemoteObjectData::GetName(FRemoteObjectTables::FNameIndexType NameIndex) const
```

Возвращает результат индексирования Tables.Names значением NameIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Tables.Names.

AST · строки 152–155

```
154 Возвращает Tables.Names[NameIndex]
```

<a id="sym-1258435"></a>

## FRemoteObjectData::GetName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 160 · function

```
FName FRemoteObjectData::GetName(FRemoteObjectId RemoteId) const
```

AST · строки 160–170

```
162 Цикл — for (int32 ObjectIndex = 0; ObjectIndex < SerializedObjectHeaders.Num(); ++ObjectIndex)
164   Если (GetSerializedObjectId(ObjectIndex) == RemoteId)
166     Возвращает GetName(SerializedObjectHeaders[ObjectIndex].NameIndex)
169 Возвращает FName()
```

<a id="sym-1258436"></a>

## FRemoteObjectData::begin

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 177 · function

```
FSerializedRemoteObjectIterator FRemoteObjectData::begin() const
```

Возвращает результат FSerializedRemoteObjectIterator с аргументами *this, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–180

```
179 Возвращает FSerializedRemoteObjectIterator(*this, 0)
```

<a id="sym-1258437"></a>

## FRemoteObjectData::end

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 181 · function

```
FSerializedRemoteObjectIterator FRemoteObjectData::end() const
```

AST · строки 181–184

```
183 Возвращает FSerializedRemoteObjectIterator(*this, SerializedObjectHeaders.Num())
```

<a id="sym-1258438"></a>

## FSerializedRemoteObjectIterator::operator bool

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 187 · function

```
FSerializedRemoteObjectIterator::operator bool() const
```

Границы Ctags · строки 187–190

```
189 Возвращает Index < Data.SerializedObjectHeaders.Num()
```

<a id="sym-1258439"></a>

## FSerializedRemoteObjectIterator::GetId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 191 · function

```
FRemoteObjectId FSerializedRemoteObjectIterator::GetId() const
```

AST · строки 191–194

```
193 Возвращает Data.Tables.RemoteIds[Data.SerializedObjectHeaders[Index].IdIndex]
```

<a id="sym-1258440"></a>

## FSerializedRemoteObjectIterator::GetName

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 195 · function

```
FName FSerializedRemoteObjectIterator::GetName() const
```

AST · строки 195–198

```
197 Возвращает Data.Tables.Names[Data.SerializedObjectHeaders[Index].NameIndex]
```

<a id="sym-1258441"></a>

## FSerializedRemoteObjectIterator::GetClass

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 199 · function

```
UClass * FSerializedRemoteObjectIterator::GetClass() const
```

AST · строки 199–202

```
201 Возвращает Cast<UClass>(Data.PathNames[Data.SerializedObjectHeaders[Index].ClassIndex].Resolve(Data.Tables))
```

<a id="sym-1258442"></a>

## UE::RemoteObject::Serialization::Network::EnqueueRPC

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 213 · prototype

```
void UE::RemoteObject::Serialization::Network::EnqueueRPC(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parameters)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246905)

Комментарий исходника

```
Add a RPC, and its arguments, for an object to a queue to be processed later.

There is a queue per root object that contains all RPCs for that root object or any of its sub-objects.

If SubObject is null then its assumed the RPC is for the actor.
```

<a id="sym-1258443"></a>

## UE::RemoteObject::Serialization::Network::SerializeRPCQueue

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 221 · prototype

```
void UE::RemoteObject::Serialization::Network::SerializeRPCQueue(UObject * RootObject,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246906)

Комментарий исходника

```
Serialize and deserialize and RPC queue for a root object.

Each RPC that is serialized will be removed from the root object's queue, while each RPC that is deserialized
will be added to the root object's queue.
```

<a id="sym-1258444"></a>

## UE::RemoteObject::Serialization::Network::ProcessRPCQueue

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 226 · prototype

```
void UE::RemoteObject::Serialization::Network::ProcessRPCQueue(UObject * RootObject)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246908)

Комментарий исходника

```
Process all RPCs queued up for a root object and its components and sub-objects.
```

<a id="sym-1258445"></a>

## UE::RemoteObject::Transfer::OnObjectDataReceived

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 247 · prototype

```
void UE::RemoteObject::Transfer::OnObjectDataReceived(FRemoteServerId OwnerServerId,FRemoteObjectId ObjectId,FRemoteServerId RemoteServerId,FRemoteObjectData & Data)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246985)

Комментарий исходника

```
Called when remote object data has been received from a remote server
@param ObjectId Remote object id
@param RemoteServerId Server that sent object data
@param Data Remote object data. Data ownership is transferred to the remote object queue
```

<a id="sym-1258446"></a>

## UE::RemoteObject::Transfer::OnObjectDataDenied

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 254 · prototype

```
void UE::RemoteObject::Transfer::OnObjectDataDenied(FRemoteObjectId ObjectId,FRemoteServerId RemoteServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246986)

Комментарий исходника

```
Called when a remote object request was denied by a remote server
@param ObjectId Remote object id
@param RemoteServerId Server that owns the object data
```

<a id="sym-1258447"></a>

## UE::RemoteObject::Transfer::TransferObjectOwnershipToRemoteServer

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 261 · prototype

```
void UE::RemoteObject::Transfer::TransferObjectOwnershipToRemoteServer(UObject * Object,FRemoteServerId DestinationServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246977)

Комментарий исходника

```
Migrates and transfers ownership of an object to a remote server
@param Object Local object to migrate
@param DestinationServerId Id of a remote server to receive the object and assume ownership
```

<a id="sym-1258448"></a>

## UE::RemoteObject::Transfer::MigrateObjectToRemoteServer

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 268 · prototype

```
void UE::RemoteObject::Transfer::MigrateObjectToRemoteServer(FRemoteObjectId ObjectId,FRemoteServerId DestinationServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246981)

Комментарий исходника

```
Migrates an object to a remote server without changing ownership
@param ObjectId Remote object id
@param DestinationServerId Id of a remote server to receive the object
```

<a id="sym-1258449"></a>

## UE::RemoteObject::Transfer::MigrateObjectToRemoteServerWithExplicitPriority

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 269 · prototype

```
void UE::RemoteObject::Transfer::MigrateObjectToRemoteServerWithExplicitPriority(FRemoteWorkPriority RequestPriority,FRemoteObjectId Id,FRemoteServerId DestinationServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246982)

<a id="sym-1258450"></a>

## UE::RemoteObject::Transfer::MigrateObjectFromRemoteServer

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 277 · prototype

```
void UE::RemoteObject::Transfer::MigrateObjectFromRemoteServer(FRemoteObjectId ObjectId,FRemoteServerId CurrentOwnerServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246975)

Комментарий исходника

```
Migrates an object from a remote server (temp function)
@param ObjectId Remote object id
@param CurrentOwnerServerId Id of a remote server that currently owns the object
@return Migrated object
```

<a id="sym-1258451"></a>

## UE::RemoteObject::Transfer::TransactionallyMigrateObjects

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 283 · prototype

```
void UE::RemoteObject::Transfer::TransactionallyMigrateObjects(TRefCountPtr<FTransactionalMigrationData> MigratedData)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246974)

Комментарий исходника

```
Deserializes objects (possibly creating them in the process) using data from a remote server and a migration context inside of a transaction
@param MigratedData Data received from a remote server coupled with the migration context struct
```

<a id="sym-1258452"></a>

## UE::RemoteObject::Transfer::TouchResidentObject

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 288 · prototype

```
void UE::RemoteObject::Transfer::TouchResidentObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246976)

Комментарий исходника

```
Reports code that touches a resident object
```

<a id="sym-1258453"></a>

## UE::RemoteObject::Transfer::RegisterRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 295 · prototype

```
void UE::RemoteObject::Transfer::RegisterRemoteObjectId(FRemoteObjectId Id,FRemoteServerId ResidentServerId=FRemoteServerId ())
```

[Разбор связанной реализации](symbols-1247.md#sym-1246979)

Комментарий исходника

```
Registers object ID as known to be owned by another server, without migrating it
@param ObjectId Remote object id
@param ResidentServerId (optional) Id of a remote server where the object currently resides. Note that the resident server id will only be updated for objects that have not yet been registered on this server.
```

<a id="sym-1258454"></a>

## UE::RemoteObject::Transfer::GetAllBorrowedObjects

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 300 · prototype

```
void UE::RemoteObject::Transfer::GetAllBorrowedObjects(TArray<FRemoteObjectId> & OutBorrowedObjectIds)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246980)

Комментарий исходника

```
Returns the list of all object IDs currently borrowed from another server.
```

<a id="sym-1258455"></a>

## UE::RemoteObject::Transfer::RegisterSharedObject

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 306 · prototype

```
void UE::RemoteObject::Transfer::RegisterSharedObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246978)

Комментарий исходника

```
Registers object for sharing, marking it as owned by the current server
@param Object to make shareable
```

<a id="sym-1258456"></a>

## UE::RemoteObject::Transfer::InitRemoteObjectTransfer

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 310 · prototype

```
void UE::RemoteObject::Transfer::InitRemoteObjectTransfer(class FRemoteExecutor * Executor)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246987)

<a id="sym-1258457"></a>

## UE::RemoteObject::Transfer::ReturnObjectDataToOwnedServers

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 315 · prototype

```
int32 UE::RemoteObject::Transfer::ReturnObjectDataToOwnedServers()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246983)

Комментарий исходника

```
Returns object data that has not yet been deserialized on this server to their respective owners
```

<a id="sym-1258458"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 364 · prototype

```
FRemoteObjectReference::FRemoteObjectReference()
```

Явное объявление · строки 364–364

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258459"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 366 · prototype

```
FRemoteObjectReference::FRemoteObjectReference(const FRemoteObjectReference &)
```

Явное объявление · строки 366–366

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258460"></a>

## FRemoteObjectReference::operator =

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 367 · prototype

```
FRemoteObjectReference & FRemoteObjectReference::operator =(const FRemoteObjectReference &)
```

Явное объявление · строки 367–367

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258461"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 369 · prototype

```
FRemoteObjectReference::FRemoteObjectReference(const FObjectPtr & Ptr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246994)

<a id="sym-1258462"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 372 · function

```
FRemoteObjectReference::FRemoteObjectReference(const TObjectPtr<T> & Ptr)
```

AST · строки 372–375

```
373 Инициализирует — : FRemoteObjectReference(FObjectPtr(Ptr.GetHandle()))
374 Пустое тело функции.
```

<a id="sym-1258463"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 377 · prototype

```
FRemoteObjectReference::FRemoteObjectReference(const FWeakObjectPtr & WeakPtr)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246995)

<a id="sym-1258464"></a>

## FRemoteObjectReference::FRemoteObjectReference

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 380 · function

```
FRemoteObjectReference::FRemoteObjectReference(const TWeakObjectPtr<T> & WeakPtr)
```

AST · строки 380–383

```
381 Инициализирует — : FRemoteObjectReference((FWeakObjectPtr)WeakPtr)
382 Пустое тело функции.
```

<a id="sym-1258465"></a>

## FRemoteObjectReference::operator ==

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 385 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectReference::operator ==(const FRemoteObjectReference & Other) const
```

Результат определяет оператор == для левого операнда ObjectId и правого операнда Other.ObjectId.

AST · строки 385–388

```
387 Возвращает ObjectId == Other.ObjectId
```

<a id="sym-1258466"></a>

## FRemoteObjectReference::ToObjectPtr

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 390 · prototype

```
FObjectPtr FRemoteObjectReference::ToObjectPtr() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246996)

<a id="sym-1258467"></a>

## FRemoteObjectReference::ToWeakPtr

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 391 · prototype

```
FWeakObjectPtr FRemoteObjectReference::ToWeakPtr() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246997)

<a id="sym-1258468"></a>

## FRemoteObjectReference::Resolve

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 392 · prototype

```
UObject * FRemoteObjectReference::Resolve() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246998)

<a id="sym-1258469"></a>

## FRemoteObjectReference::GetRemoteId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 394 · function

```
UE_FORCEINLINE_HINT FRemoteObjectId FRemoteObjectReference::GetRemoteId() const
```

AST · строки 394–397

```
396 Возвращает ObjectId
```

<a id="sym-1258470"></a>

## FRemoteObjectReference::GetSharingServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 398 · function

```
UE_FORCEINLINE_HINT FRemoteServerId FRemoteObjectReference::GetSharingServerId() const
```

AST · строки 398–401

```
400 Возвращает ServerId
```

<a id="sym-1258471"></a>

## FRemoteObjectReference::GetResidence

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 403 · function

```
UE_FORCEINLINE_HINT EResidence FRemoteObjectReference::GetResidence() const
```

Возвращает результат UE::RemoteObject::Handle::GetResidence с аргументами ObjectId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает UE::RemoteObject::Handle::GetResidence(ObjectId)
```

<a id="sym-1258472"></a>

## FRemoteObjectReference::IsRemote

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 409 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectReference::IsRemote() const
```

AST · строки 409–412

```
411 Возвращает GetResidence() == EResidence::Remote
```

<a id="sym-1258473"></a>

## FRemoteObjectReference::Serialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 414 · prototype

```
bool FRemoteObjectReference::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247001)

<a id="sym-1258474"></a>

## FRemoteObjectReference::NetSerialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 415 · prototype

```
bool FRemoteObjectReference::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246999)

<a id="sym-1258475"></a>

## FRemoteObjectReference::NetDequantize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 421 · prototype

```
void FRemoteObjectReference::NetDequantize(FRemoteObjectId InObjectId,FRemoteServerId InServerId,const FRemoteObjectPathName & InPath)
```

[Разбор связанной реализации](symbols-1247.md#sym-1247000)

<a id="sym-1258476"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTransfer.h, строка 434 · function

```
FArchive & operator <<(FArchive & Ar,FRemoteObjectReference & Ref)
```

Границы Ctags · строки 434–438

```
436 Вызывает Ref.Serialize(Ar)
437 Возвращает Ar
```

<a id="sym-1258477"></a>

## FRemoteServerId::FRemoteServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 68 · prototype

```
FRemoteServerId::FRemoteServerId()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258478"></a>

## FRemoteServerId::FRemoteServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 69 · prototype

```
FRemoteServerId::FRemoteServerId(const FRemoteServerId &)
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258479"></a>

## FRemoteServerId::operator =

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 70 · prototype

```
FRemoteServerId & FRemoteServerId::operator =(const FRemoteServerId &)
```

Явное объявление · строки 70–70

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258480"></a>

## FRemoteServerId::FRemoteServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 72 · function

```
FRemoteServerId::FRemoteServerId(ERemoteServerIdConstants InId)
```

AST · строки 72–75

```
73 Инициализирует — : Id((uint32)InId)
74 Пустое тело функции.
```

<a id="sym-1258481"></a>

## FRemoteServerId::FromString

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 77 · prototype

```
FRemoteServerId FRemoteServerId::FromString(const FStringView & InText)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246753)

<a id="sym-1258482"></a>

## FRemoteServerId::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 78 · prototype

```
FString FRemoteServerId::ToString() const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246754)

<a id="sym-1258483"></a>

## FRemoteServerId::GetIdNumber

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 80 · function

```
uint32 FRemoteServerId::GetIdNumber() const
```

AST · строки 80–83

```
82 Возвращает GetGlobalized().Id
```

<a id="sym-1258484"></a>

## FRemoteServerId::IsValid

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 85 · function

```
bool FRemoteServerId::IsValid() const
```

AST · строки 85–88

```
87 Возвращает Id != (uint32)ERemoteServerIdConstants::Invalid
```

<a id="sym-1258485"></a>

## FRemoteServerId::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 90 · function

```
int32 FRemoteServerId::Compare(FRemoteServerId Other) const
```

AST · строки 90–94

```
92 Вызывает VerifyComparableServerIds(Id, Other.Id)
93 Возвращает (int32)GlobalizeId(Id) - (int32)GlobalizeId(Other.Id)
```

<a id="sym-1258486"></a>

## FRemoteServerId::operator ==

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 96 · function

```
bool FRemoteServerId::operator ==(FRemoteServerId Other) const
```

AST · строки 96–99

```
98 Возвращает Compare(Other) == 0
```

<a id="sym-1258487"></a>

## FRemoteServerId::operator !=

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 100 · function

```
bool FRemoteServerId::operator !=(FRemoteServerId Other) const
```

AST · строки 100–103

```
102 Возвращает Compare(Other) != 0
```

<a id="sym-1258488"></a>

## FRemoteServerId::operator <

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 104 · function

```
bool FRemoteServerId::operator <(FRemoteServerId Other) const
```

AST · строки 104–107

```
106 Возвращает Compare(Other) < 0
```

<a id="sym-1258489"></a>

## FRemoteServerId::operator <=

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 108 · function

```
bool FRemoteServerId::operator <=(FRemoteServerId Other) const
```

AST · строки 108–111

```
110 Возвращает Compare(Other) <= 0
```

<a id="sym-1258490"></a>

## FRemoteServerId::IsAsset

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 112 · function

```
bool FRemoteServerId::IsAsset() const
```

AST · строки 112–115

```
114 Возвращает (Id == (uint32)ERemoteServerIdConstants::Asset)
```

<a id="sym-1258491"></a>

## FRemoteServerId::IsDatabase

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 116 · function

```
bool FRemoteServerId::IsDatabase() const
```

AST · строки 116–119

```
118 Возвращает (Id == (uint32)ERemoteServerIdConstants::Database)
```

<a id="sym-1258492"></a>

## FRemoteServerId::IsLocal

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 120 · function

```
bool FRemoteServerId::IsLocal() const
```

AST · строки 120–123

```
122 Возвращает (Id == (uint32)ERemoteServerIdConstants::Local) || (*this == GlobalServerId)
```

<a id="sym-1258493"></a>

## FRemoteServerId::GetLocalServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 125 · function

```
UE_FORCEINLINE_HINT FRemoteServerId FRemoteServerId::GetLocalServerId()
```

Возвращает результат FRemoteServerId с аргументами ERemoteServerIdConstants::Local. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает FRemoteServerId(ERemoteServerIdConstants::Local)
```

<a id="sym-1258494"></a>

## FRemoteServerId::InitGlobalServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 132 · prototype

```
void FRemoteServerId::InitGlobalServerId(FRemoteServerId Id)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246669)

<a id="sym-1258495"></a>

## FRemoteServerId::IsGlobalServerIdInitialized

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 134 · prototype

```
bool FRemoteServerId::IsGlobalServerIdInitialized()
```

[Разбор связанной реализации](symbols-1247.md#sym-1246670)

<a id="sym-1258496"></a>

## FRemoteServerId::FromIdNumber

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 136 · prototype

```
FRemoteServerId FRemoteServerId::FromIdNumber(uint32 InNumber)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246752)

<a id="sym-1258497"></a>

## FRemoteServerId::Serialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 138 · prototype

```
bool FRemoteServerId::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246755)

<a id="sym-1258498"></a>

## FRemoteServerId::NetSerialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 139 · prototype

```
bool FRemoteServerId::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246756)

<a id="sym-1258499"></a>

## FRemoteServerId::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 141 · function

```
UE_FORCEINLINE_HINT uint32 FRemoteServerId::GetTypeHash() const
```

AST · строки 141–144

```
143 Возвращает ::GetTypeHash(GetLocalized().Id)
```

<a id="sym-1258500"></a>

## FRemoteServerId::GetLocalized

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 150 · function

```
FRemoteServerId FRemoteServerId::GetLocalized() const
```

AST · строки 150–153

```
152 Возвращает (Id == GlobalServerId.Id) ? FRemoteServerId(ERemoteServerIdConstants::Local) : *this
```

<a id="sym-1258501"></a>

## FRemoteServerId::GetGlobalized

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 155 · function

```
FRemoteServerId FRemoteServerId::GetGlobalized() const
```

AST · строки 155–163

```
157 Если (Id == (uint32)ERemoteServerIdConstants::Local)
159   Вызывает checkf(GlobalServerId.Id != (uint32)ERemoteServerIdConstants::Local, TEXT("Unable to convert Local server id to global. Global server id hasn't been initialized yet."))
160   Возвращает GlobalServerId
162 Возвращает *this
```

<a id="sym-1258502"></a>

## FRemoteServerId::VerifyComparableServerIds

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 165 · function

```
void FRemoteServerId::VerifyComparableServerIds(uint32 Id0,uint32 Id1)
```

AST · строки 165–176

```
167 Ветка препроцессора — #if DO_CHECK
168   Если (!IsGlobalServerIdInitialized())
170     Вызывает checkf(Id0 != (uint32)ERemoteServerIdConstants::Local || Id1 == (uint32)ERemoteServerIdConstants::Invalid || Id1 >= (uint32)ERemoteServerIdConstants::FirstReserved, TEXT("When the global server id is not initialized it's only possible to compare predefined server IDs (lhs: %u, rhs: %u)"), Id0, Id1)
172     Вызывает checkf(Id1 != (uint32)ERemoteServerIdConstants::Local || Id0 == (uint32)ERemoteServerIdConstants::Invalid || Id0 >= (uint32)ERemoteServerIdConstants::FirstReserved, TEXT("When the global server id is not initialized it's only possible to compare predefined server IDs (lhs: %u, rhs: Local)"), Id0)
```

<a id="sym-1258503"></a>

## FRemoteServerId::GlobalizeId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 178 · function

```
uint32 FRemoteServerId::GlobalizeId(uint32 InId)
```

AST · строки 178–185

```
180 Если (InId == (uint32)ERemoteServerIdConstants::Local)
182   Возвращает GlobalServerId.Id
184 Возвращает InId
```

<a id="sym-1258504"></a>

## FRemoteServerId::FRemoteServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 190 · function

```
FRemoteServerId::FRemoteServerId(uint32 InId,ERemoteServerIdConstants)
```

AST · строки 190–193

```
191 Инициализирует — : Id(InId)
192 Пустое тело функции.
```

<a id="sym-1258505"></a>

## FRemoteObjectId::GetComparableValue

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 229 · function

```
int64 FRemoteObjectId::GetComparableValue() const
```

AST · строки 229–232

```
231 Возвращает int64(SerialNumber) | (int64(FRemoteServerId::GlobalizeId(ServerId)) << REMOTE_OBJECT_SERIAL_NUMBER_BIT_SIZE)
```

<a id="sym-1258506"></a>

## FRemoteObjectId::Compare

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 234 · function

```
int64 FRemoteObjectId::Compare(FRemoteObjectId Other) const
```

AST · строки 234–238

```
236 Вызывает FRemoteServerId::VerifyComparableServerIds(ServerId, Other.ServerId)
237 Возвращает GetComparableValue() - Other.GetComparableValue()
```

<a id="sym-1258507"></a>

## FRemoteObjectId::GetLocalized

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 240 · function

```
FRemoteObjectId FRemoteObjectId::GetLocalized() const
```

AST · строки 240–243

```
242 Возвращает FRemoteObjectId(GetServerId().GetLocalized(), SerialNumber)
```

<a id="sym-1258508"></a>

## FRemoteObjectId::GetGlobalized

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 245 · function

```
FRemoteObjectId FRemoteObjectId::GetGlobalized() const
```

AST · строки 245–248

```
247 Возвращает FRemoteObjectId(GetServerId().GetGlobalized(), SerialNumber)
```

<a id="sym-1258509"></a>

## FRemoteObjectId::FRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 257 · prototype

```
FRemoteObjectId::FRemoteObjectId()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258510"></a>

## FRemoteObjectId::CreateFromInt

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 259 · function

```
FRemoteObjectId FRemoteObjectId::CreateFromInt(uint64 InRawId)
```

AST · строки 259–264

```
261 Объявляет — FRemoteObjectId RemoteObjectId;
262 Записывает в RemoteObjectId.Id значение InRawId
263 Возвращает RemoteObjectId
```

<a id="sym-1258511"></a>

## FRemoteObjectId::FRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 266 · function

```
FRemoteObjectId::FRemoteObjectId(FRemoteServerId InServerId,uint64 InSerialNumber)
```

AST · строки 266–274

```
267 Инициализирует — : Reserved(0) , SerialNumber(InSerialNumber) , ServerId(InServerId.Id)
272 Вызывает ensure((uint64_t)SerialNumber <= MAX_REMOTE_OBJECT_SERIAL_NUMBER)
273 Вызывает ensure((uint64_t)InServerId.Id <= MAX_REMOTE_OBJECT_SERVER_ID)
```

<a id="sym-1258512"></a>

## FRemoteObjectId::FRemoteObjectId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 276 · prototype

```
FRemoteObjectId::FRemoteObjectId(const UObjectBase * InObject)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246748)

<a id="sym-1258513"></a>

## FRemoteObjectId::GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 278 · function

```
UE_FORCEINLINE_HINT uint32 FRemoteObjectId::GetTypeHash() const
```

AST · строки 278–281

```
280 Возвращает ::GetTypeHash(GetLocalized().Id)
```

<a id="sym-1258514"></a>

## FRemoteObjectId::operator ==

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 283 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::operator ==(const FRemoteObjectId & Other) const
```

AST · строки 283–287

```
286 Возвращает Compare(Other) == 0
```

<a id="sym-1258515"></a>

## FRemoteObjectId::operator !=

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 288 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::operator !=(const FRemoteObjectId & Other) const
```

AST · строки 288–292

```
291 Возвращает Compare(Other) != 0
```

<a id="sym-1258516"></a>

## FRemoteObjectId::operator <

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 293 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::operator <(const FRemoteObjectId & Other) const
```

AST · строки 293–296

```
295 Возвращает Compare(Other) < 0
```

<a id="sym-1258517"></a>

## FRemoteObjectId::operator <=

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 297 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::operator <=(const FRemoteObjectId & Other) const
```

AST · строки 297–300

```
299 Возвращает Compare(Other) <= 0
```

<a id="sym-1258518"></a>

## FRemoteObjectId::operator >

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 301 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::operator >(const FRemoteObjectId & Other) const
```

AST · строки 301–304

```
303 Возвращает Compare(Other) > 0
```

<a id="sym-1258519"></a>

## FRemoteObjectId::operator >=

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 305 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::operator >=(const FRemoteObjectId & Other) const
```

AST · строки 305–308

```
307 Возвращает Compare(Other) >= 0
```

<a id="sym-1258520"></a>

## FRemoteObjectId::IsValid

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 309 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::IsValid() const
```

AST · строки 309–312

```
311 Возвращает *this != FRemoteObjectId()
```

<a id="sym-1258521"></a>

## FRemoteObjectId::GetIdNumber

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 314 · function

```
UE_FORCEINLINE_HINT uint64 FRemoteObjectId::GetIdNumber() const
```

AST · строки 314–317

```
316 Возвращает GetGlobalized().Id
```

<a id="sym-1258522"></a>

## FRemoteObjectId::GetServerId

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 319 · function

```
UE_FORCEINLINE_HINT FRemoteServerId FRemoteObjectId::GetServerId() const
```

Возвращает результат FRemoteServerId с аргументами ServerId, ERemoteServerIdConstants::Invalid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает FRemoteServerId(ServerId, ERemoteServerIdConstants::Invalid)
```

<a id="sym-1258523"></a>

## FRemoteObjectId::IsAsset

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 324 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::IsAsset() const
```

AST · строки 324–327

```
326 Возвращает GetServerId().IsAsset()
```

<a id="sym-1258524"></a>

## FRemoteObjectId::IsLocal

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 329 · function

```
UE_FORCEINLINE_HINT bool FRemoteObjectId::IsLocal() const
```

AST · строки 329–332

```
331 Возвращает GetServerId().IsLocal()
```

<a id="sym-1258525"></a>

## FRemoteObjectId::ToString

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 334 · prototype

```
FString FRemoteObjectId::ToString(ERemoteIdToStringVerbosity InVerbosityOverride=ERemoteIdToStringVerbosity::Default) const
```

[Разбор связанной реализации](symbols-1247.md#sym-1246746)

<a id="sym-1258526"></a>

## FRemoteObjectId::FromString

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 335 · prototype

```
FRemoteObjectId FRemoteObjectId::FromString(const FStringView & InText)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246747)

<a id="sym-1258527"></a>

## FRemoteObjectId::Generate

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 338 · prototype

```
FRemoteObjectId FRemoteObjectId::Generate(UObjectBase * InObject,const TCHAR * InName,EInternalObjectFlags InInitialFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246744)

<a id="sym-1258528"></a>

## FRemoteObjectId::Generate

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 349 · prototype

```
FRemoteObjectId FRemoteObjectId::Generate(UObjectBase * InObject,const TCHAR * InName,const TCHAR * InOuterPathName,EInternalObjectFlags InInitialFlags=EInternalObjectFlags::None)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246743)

Комментарий исходника

```
Generates remote id for the specified object (assigns the server id of the remote object id based on the fact if the object was loaded or not (Asset / Local).
Note that this happens BEFORE the object is added the to global GUObjectArray
@param InObject Object to generated the id for
@param InName Name of the object (because it might not have one set yet)
@param InOuterPathName Pathname of the Outer object (when the Outer is not set yet, can be null if the Outer is set)
@param InInitialFlags Initial internal flags the specified object is being constructed with
@return Remote id
```

<a id="sym-1258529"></a>

## FRemoteObjectId::Generate

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 350 · prototype

```
FRemoteObjectId FRemoteObjectId::Generate(ERemoteServerIdConstants ServerId)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246745)

<a id="sym-1258530"></a>

## FRemoteObjectId::IsMigratingAsset

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 351 · prototype

```
bool FRemoteObjectId::IsMigratingAsset(UObjectBase * InObject)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246739)

<a id="sym-1258531"></a>

## FRemoteObjectId::Serialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 353 · prototype

```
bool FRemoteObjectId::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246749)

<a id="sym-1258532"></a>

## FRemoteObjectId::NetSerialize

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 354 · prototype

```
bool FRemoteObjectId::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246750)

<a id="sym-1258533"></a>

## FRemoteObjectId::IsAssetInternal

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 365 · prototype

```
bool FRemoteObjectId::IsAssetInternal(UObjectBase * InObject,EInternalObjectFlags InInitialFlags)
```

[Разбор связанной реализации](symbols-1247.md#sym-1246740)

<a id="sym-1258534"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 368 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FRemoteObjectId & ObjectId)
```

Возвращает результат ObjectId.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–371

```
370 Возвращает ObjectId.GetTypeHash()
```

<a id="sym-1258535"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/RemoteObjectTypes.h, строка 373 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const FRemoteServerId & ServerId)
```

Возвращает результат ServerId.GetTypeHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает ServerId.GetTypeHash()
```

<a id="sym-1258536"></a>

## FSavePackageArgs::IsCooking

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 67 · function

```
bool FSavePackageArgs::IsCooking() const
```

Результат определяет оператор != для левого операнда ArchiveCookData и правого операнда nullptr.

AST · строки 67–67

```
67 Возвращает ArchiveCookData != nullptr
```

<a id="sym-1258537"></a>

## FSavePackageArgs::GetTargetPlatform

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 68 · function

```
const ITargetPlatform * FSavePackageArgs::GetTargetPlatform() const
```

AST · строки 68–68

```
68 Возвращает ArchiveCookData ? &ArchiveCookData->TargetPlatform : nullptr
```

<a id="sym-1258538"></a>

## FSavePackageArgs::FSavePackageArgs

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 100 · prototype

```
FSavePackageArgs::FSavePackageArgs()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258539"></a>

## FSavePackageArgs::FSavePackageArgs

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 101 · prototype

```
FSavePackageArgs::FSavePackageArgs(const FSavePackageArgs &)
```

Явное объявление · строки 101–101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258540"></a>

## FSavePackageArgs::FSavePackageArgs

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 102 · prototype

```
FSavePackageArgs::FSavePackageArgs(FSavePackageArgs &&)
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258541"></a>

## FSavePackageArgs::operator =

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 103 · prototype

```
FSavePackageArgs & FSavePackageArgs::operator =(const FSavePackageArgs &)
```

Явное объявление · строки 103–103

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258542"></a>

## FSavePackageArgs::operator =

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 104 · prototype

```
FSavePackageArgs & FSavePackageArgs::operator =(FSavePackageArgs &&)
```

Явное объявление · строки 104–104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258543"></a>

## FImportsValidationContext::FImportsValidationContext

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 110 · function

```
FImportsValidationContext::FImportsValidationContext(const UPackage * InPackage,const TSet<TObjectPtr<UObject>> & InImports,FOutputDevice * InOutputDevice)
```

AST · строки 110–114

```
111 Инициализирует — : Package(InPackage) , Imports(InImports) , OutputDevice(InOutputDevice)
114 Пустое тело функции.
```

<a id="sym-1258544"></a>

## FExportsValidationContext::FExportsValidationContext

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 130 · function

```
FExportsValidationContext::FExportsValidationContext(const UPackage * InPackage,const TSet<UObject * > & InExports,const TMap<UObject *,FObjectSaveOverride> & InSaveOverrides,EFlags InFlags,const ITargetPlatform * InTargetPlatform,FOutputDevice * InOutputDevice)
```

AST · строки 130–138

```
132 Инициализирует — : Package(InPackage) , Exports(InExports) , SaveOverrides(InSaveOverrides) , Flags(InFlags) , TargetPlatform(InTargetPlatform) , OutputDevice(InOutputDevice)
138 Пустое тело функции.
```

<a id="sym-1258545"></a>

## FSavePackageSettings::FSavePackageSettings

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 156 · prototype

```
FSavePackageSettings::FSavePackageSettings()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258546"></a>

## FSavePackageSettings::GetDefaultSettings

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 159 · prototype

```
FSavePackageSettings & FSavePackageSettings::GetDefaultSettings()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247391)

Комментарий исходника

```
Get the default settings by save when none are specified.
```

<a id="sym-1258547"></a>

## FSavePackageSettings::IsDefault

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 161 · function

```
bool FSavePackageSettings::IsDefault() const
```

AST · строки 161–164

```
163 Возвращает ExternalImportValidations.Num() == 0 && ExternalExportValidations.Num() == 0
```

<a id="sym-1258548"></a>

## FSavePackageSettings::GetExternalImportValidations

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 166 · function

```
const TArray<TFunction<ExternalImportValidationFunc>> & FSavePackageSettings::GetExternalImportValidations() const
```

Границы Ctags · строки 166–169

```
168 Возвращает ExternalImportValidations
```

<a id="sym-1258549"></a>

## FSavePackageSettings::GetExternalExportValidations

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 170 · function

```
const TArray<TFunction<ExternalExportValidationFunc>> & FSavePackageSettings::GetExternalExportValidations() const
```

Границы Ctags · строки 170–173

```
172 Возвращает ExternalExportValidations
```

<a id="sym-1258550"></a>

## FSavePackageSettings::AddExternalImportValidation

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 175 · function

```
void FSavePackageSettings::AddExternalImportValidation(TFunction<ExternalImportValidationFunc> InValidation)
```

AST · строки 175–178

```
177 Вызывает ExternalImportValidations.Add(MoveTemp(InValidation))
```

<a id="sym-1258551"></a>

## FSavePackageSettings::AddExternalExportValidation

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 179 · function

```
void FSavePackageSettings::AddExternalExportValidation(TFunction<ExternalExportValidationFunc> InValidation)
```

AST · строки 179–182

```
181 Вызывает ExternalExportValidations.Add(MoveTemp(InValidation))
```

<a id="sym-1258552"></a>

## FSavePackageContext::FSavePackageContext

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 193 · function

```
FSavePackageContext::FSavePackageContext(const ITargetPlatform * InTargetPlatform,IPackageWriter * InPackageWriter,FSavePackageSettings InSettings=FSavePackageSettings ())
```

AST · строки 193–202

```
194 Инициализирует — : TargetPlatform(InTargetPlatform) , PackageWriter(InPackageWriter) , SavePackageSettings(MoveTemp(InSettings))
198 Если (PackageWriter)
200   Записывает в PackageWriterCapabilities значение PackageWriter->GetCapabilities()
```

<a id="sym-1258553"></a>

## FSavePackageContext::~FSavePackageContext

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 204 · prototype

```
FSavePackageContext::~FSavePackageContext()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247499)

<a id="sym-1258554"></a>

## FSavePackageContext::GetExternalImportValidations

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 206 · function

```
const TArray<TFunction<FSavePackageSettings::ExternalImportValidationFunc>> & FSavePackageContext::GetExternalImportValidations() const
```

Возвращает результат SavePackageSettings.GetExternalImportValidations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает SavePackageSettings.GetExternalImportValidations()
```

<a id="sym-1258555"></a>

## FSavePackageContext::GetExternalExportValidations

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 211 · function

```
const TArray<TFunction<FSavePackageSettings::ExternalExportValidationFunc>> & FSavePackageContext::GetExternalExportValidations() const
```

Возвращает результат SavePackageSettings.GetExternalExportValidations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–214

```
213 Возвращает SavePackageSettings.GetExternalExportValidations()
```

<a id="sym-1258556"></a>

## UE::SavePackageUtilities::IsUpdatingLoadedPath

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 230 · prototype

```
bool UE::SavePackageUtilities::IsUpdatingLoadedPath(bool bIsCooking,const FPackagePath & TargetPackagePath,uint32 SaveFlags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247409)

Комментарий исходника

```
Return whether the given save parameters indicate the LoadedPath of the package being saved should be updated.
This allows us to update the in-memory package when it is saved in editor to match its new save file.
```

<a id="sym-1258557"></a>

## UE::SavePackageUtilities::IsProceduralSave

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 237 · prototype

```
bool UE::SavePackageUtilities::IsProceduralSave(bool bIsCooking,const FPackagePath & TargetPackagePath,uint32 SaveFlags)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247410)

Комментарий исходника

```
Return whether the given save parameters indicate the package is a procedural save.
Any save without the the possibility of user-generated edits to the package is a procedural save (Cooking, EditorDomain).
This allows us to execute transforms that only need to be executed in response to new user data.
```

<a id="sym-1258558"></a>

## UE::SavePackageUtilities::CallPreSave

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 240 · prototype

```
void UE::SavePackageUtilities::CallPreSave(UObject * Object,FObjectSaveContextData & ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247411)

Комментарий исходника

```
Call the PreSave function on the given object and log a warning if there is an incorrect override.
```

<a id="sym-1258559"></a>

## UE::SavePackageUtilities::CallCookEventPlatformCookDependencies

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 244 · prototype

```
void UE::SavePackageUtilities::CallCookEventPlatformCookDependencies(UObject * Object,FObjectSaveContextData & ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247412)

Комментарий исходника

```
Call the CookEvent UE::Cook::ECookEvent::PlatformCookDependencies on the given object.
```

<a id="sym-1258560"></a>

## UE::SavePackageUtilities::CallPreSaveRoot

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 248 · prototype

```
void UE::SavePackageUtilities::CallPreSaveRoot(UObject * Object,FObjectSaveContextData & ObjectSaveContext)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247413)

Комментарий исходника

```
Call the PreSaveRoot function on the given object.
```

<a id="sym-1258561"></a>

## UE::SavePackageUtilities::CallPostSaveRoot

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 251 · prototype

```
void UE::SavePackageUtilities::CallPostSaveRoot(UObject * Object,FObjectSaveContextData & ObjectSaveContext,bool bCleanupRequired)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247414)

Комментарий исходника

```
Call the PostSaveRoot function on the given object.
```

<a id="sym-1258562"></a>

## UE::SavePackageUtilities::NormalizeTopLevelFlags

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 254 · prototype

```
EObjectFlags UE::SavePackageUtilities::NormalizeTopLevelFlags(EObjectFlags TopLevelFlags,bool bIsCooking)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247415)

Комментарий исходника

```
Add any required TopLevelFlags based on the save parameters.
```

<a id="sym-1258563"></a>

## UE::SavePackageUtilities::IncrementOutstandingAsyncWrites

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 256 · prototype

```
void UE::SavePackageUtilities::IncrementOutstandingAsyncWrites()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247416)

<a id="sym-1258564"></a>

## UE::SavePackageUtilities::DecrementOutstandingAsyncWrites

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 257 · prototype

```
void UE::SavePackageUtilities::DecrementOutstandingAsyncWrites()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247417)

<a id="sym-1258565"></a>

## UE::SavePackageUtilities::ResetCookStats

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 259 · prototype

```
void UE::SavePackageUtilities::ResetCookStats()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247418)

<a id="sym-1258566"></a>

## UE::SavePackageUtilities::GetNumPackagesSaved

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 260 · prototype

```
int32 UE::SavePackageUtilities::GetNumPackagesSaved()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247419)

<a id="sym-1258567"></a>

## UE::SavePackageUtilities::DECLARE_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 264 · prototype

```
UE::SavePackageUtilities::DECLARE_DELEGATE_TwoParams(FAddResaveOnDemandPackage,FName,FName)
```

Явное объявление · строки 264–264

```
Объявляет одноадресный делегат. Аргументы объявления — (FAddResaveOnDemandPackage,FName,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1258568"></a>

## UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::FArchiveSavePackageCollector

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 286 · prototype

```
UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::FArchiveSavePackageCollector()
```

Явное объявление · строки 286–286

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258569"></a>

## UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::FArchiveSavePackageCollector

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 288 · prototype

```
UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::FArchiveSavePackageCollector(FArchiveSavePackageData & InSavePackageData,bool bFilterEditorOnly,bool bSaveUnversioned,bool bCooking)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247006)

Комментарий исходника

```
Convenience constructor that calls SetArchiveFlags.
```

<a id="sym-1258570"></a>

## UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::SetArchiveFlags

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 292 · prototype

```
void UE::SavePackageUtilities::Private::FArchiveSavePackageCollector::SetArchiveFlags(FArchiveSavePackageData & InSavePackageData,bool bFilterEditorOnly,bool bSaveUnversioned,bool bCooking)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247007)

Комментарий исходника

```
Set up the Archive with flags and properties needed to act as a collector of references during SavePackage.
```

<a id="sym-1258571"></a>

## UE::SavePackageUtilities::Private::GetSavePackagePortFlags

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 297 · prototype

```
uint32 UE::SavePackageUtilities::Private::GetSavePackagePortFlags()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247008)

Комментарий исходника

```
The portflags used for SavePackage archives.
```

<a id="sym-1258572"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/CoreUObject/Public/UObject/SavePackage.h, строка 301 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSavePackage,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1258573"></a>

## FBlueprintContext::GetThreadSingleton

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 78 · prototype

```
FBlueprintContext * FBlueprintContext::GetThreadSingleton()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247583)

<a id="sym-1258574"></a>

## FBlueprintContext::FBlueprintContext

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 80 · prototype

```
FBlueprintContext::FBlueprintContext()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247581)

<a id="sym-1258575"></a>

## FBlueprintContext::GetVirtualStackAllocator

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 82 · function

```
FVirtualStackAllocator * FBlueprintContext::GetVirtualStackAllocator()
```

Применяет унарный оператор & к VirtualStackAllocator и возвращает результат.

AST · строки 82–82

```
82 Возвращает &VirtualStackAllocator
```

<a id="sym-1258576"></a>

## FunctionCallspace::ToString

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 109 · function

```
const TCHAR * FunctionCallspace::ToString(FunctionCallspace::Type Callspace)
```

AST · строки 109–122

```
111 Выбор ветви — switch (Callspace)
113   Ветка Absorbed
114     Возвращает TEXT("Absorbed")
115   Ветка Remote
116     Возвращает TEXT("Remote")
117   Ветка Local
118     Возвращает TEXT("Local")
121 Возвращает TEXT("")
```

<a id="sym-1258577"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 175 · function

```
UE_FORCEINLINE_HINT FArchive & operator <<(FArchive & Ar,EFunctionFlags & Flags)
```

Границы Ctags · строки 175–179

```
177 Операция — Ar << (uint32&)Flags
178 Возвращает Ar
```

<a id="sym-1258578"></a>

## FScriptInstrumentationSignal::FScriptInstrumentationSignal

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 380 · prototype

```
FScriptInstrumentationSignal::FScriptInstrumentationSignal(EScriptInstrumentation::Type InEventType,const UObject * InContextObject,const struct FFrame & InStackFrame,const FName EventNameIn=NAME_None)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247617)

<a id="sym-1258579"></a>

## FScriptInstrumentationSignal::FScriptInstrumentationSignal

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 382 · function

```
FScriptInstrumentationSignal::FScriptInstrumentationSignal(EScriptInstrumentation::Type InEventType,const UObject * InContextObject,UFunction * InFunction,const int32 LinkId=INDEX_NONE)
```

AST · строки 382–390

```
383 Инициализирует — : EventType(InEventType) , ContextObject(InContextObject) , Function(InFunction) , EventName(NAME_None) , StackFramePtr(nullptr) , LatentLinkId(LinkId)
389 Пустое тело функции.
```

<a id="sym-1258580"></a>

## FScriptInstrumentationSignal::GetType

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 393 · function

```
EScriptInstrumentation::Type FScriptInstrumentationSignal::GetType() const
```

AST · строки 393–393

```
393 Возвращает EventType
```

<a id="sym-1258581"></a>

## FScriptInstrumentationSignal::SetType

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 396 · function

```
void FScriptInstrumentationSignal::SetType(EScriptInstrumentation::Type InType)
```

Выполняет присваивание EventType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 396–396

```
396 Записывает в EventType значение InType
```

<a id="sym-1258582"></a>

## FScriptInstrumentationSignal::IsContextObjectValid

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 399 · function

```
bool FScriptInstrumentationSignal::IsContextObjectValid() const
```

Результат определяет оператор != для левого операнда ContextObject и правого операнда nullptr.

AST · строки 399–399

```
399 Возвращает ContextObject != nullptr
```

<a id="sym-1258583"></a>

## FScriptInstrumentationSignal::GetContextObject

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 402 · function

```
const UObject * FScriptInstrumentationSignal::GetContextObject() const
```

AST · строки 402–402

```
402 Возвращает ContextObject
```

<a id="sym-1258584"></a>

## FScriptInstrumentationSignal::IsStackFrameValid

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 405 · function

```
bool FScriptInstrumentationSignal::IsStackFrameValid() const
```

Результат определяет оператор != для левого операнда StackFramePtr и правого операнда nullptr.

AST · строки 405–405

```
405 Возвращает StackFramePtr != nullptr
```

<a id="sym-1258585"></a>

## FScriptInstrumentationSignal::GetStackFrame

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 408 · function

```
const FFrame & FScriptInstrumentationSignal::GetStackFrame() const
```

Границы Ctags · строки 408–408

```
408 Возвращает *StackFramePtr
```

<a id="sym-1258586"></a>

## FScriptInstrumentationSignal::GetClass

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 411 · prototype

```
const UClass * FScriptInstrumentationSignal::GetClass() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247618)

Комментарий исходника

```
Returns the owner class name of the active instance
```

<a id="sym-1258587"></a>

## FScriptInstrumentationSignal::GetFunctionClassScope

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 414 · prototype

```
const UClass * FScriptInstrumentationSignal::GetFunctionClassScope() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247619)

Комментарий исходника

```
Returns the function scope class
```

<a id="sym-1258588"></a>

## FScriptInstrumentationSignal::GetFunctionName

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 417 · prototype

```
FName FScriptInstrumentationSignal::GetFunctionName() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247620)

Комментарий исходника

```
Returns the name of the active function
```

<a id="sym-1258589"></a>

## FScriptInstrumentationSignal::GetScriptCodeOffset

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 420 · prototype

```
int32 FScriptInstrumentationSignal::GetScriptCodeOffset() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247621)

Комментарий исходника

```
Returns the script code offset
```

<a id="sym-1258590"></a>

## FScriptInstrumentationSignal::GetLatentLinkId

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 423 · function

```
int32 FScriptInstrumentationSignal::GetLatentLinkId() const
```

AST · строки 423–423

```
423 Возвращает LatentLinkId
```

<a id="sym-1258591"></a>

## FBlueprintCoreDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 445 · prototype

```
FBlueprintCoreDelegates::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnScriptDebuggingEvent,const UObject *,const struct FFrame &,const FBlueprintExceptionInfo &)
```

Явное объявление · строки 445–445

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptDebuggingEvent,const UObject *,const struct FFrame &,const FBlueprintExceptionInfo &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1258592"></a>

## FBlueprintCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 447 · prototype

```
FBlueprintCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnScriptInstrumentEvent,const FScriptInstrumentationSignal &)
```

Явное объявление · строки 447–447

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnScriptInstrumentEvent,const FScriptInstrumentationSignal &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1258593"></a>

## FBlueprintCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 449 · prototype

```
FBlueprintCoreDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnToggleScriptProfiler,bool)
```

Явное объявление · строки 449–449

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnToggleScriptProfiler,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1258594"></a>

## FBlueprintCoreDelegates::ThrowScriptException

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 460 · prototype

```
void FBlueprintCoreDelegates::ThrowScriptException(const UObject * ActiveObject,struct FFrame & StackFrame,const FBlueprintExceptionInfo & Info)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247584)

<a id="sym-1258595"></a>

## FBlueprintCoreDelegates::InstrumentScriptEvent

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 461 · prototype

```
void FBlueprintCoreDelegates::InstrumentScriptEvent(const FScriptInstrumentationSignal & Info)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247585)

<a id="sym-1258596"></a>

## FBlueprintCoreDelegates::SetScriptMaximumLoopIterations

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 462 · prototype

```
void FBlueprintCoreDelegates::SetScriptMaximumLoopIterations(const int32 MaximumLoopIterations)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247586)

<a id="sym-1258597"></a>

## FBlueprintCoreDelegates::IsDebuggingEnabled

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 463 · prototype

```
bool FBlueprintCoreDelegates::IsDebuggingEnabled()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247587)

<a id="sym-1258598"></a>

## FBlueprintContextTracker::FBlueprintContextTracker

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 473 · prototype

```
FBlueprintContextTracker::FBlueprintContextTracker()
```

Явное объявление · строки 473–473

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258599"></a>

## FBlueprintContextTracker::Get

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 476 · prototype

```
FBlueprintContextTracker & FBlueprintContextTracker::Get()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247588)

Комментарий исходника

```
@return Reference to the FBlueprintContextTracker for the current thread, creating the FBlueprintContextTracker if none exists
```

<a id="sym-1258600"></a>

## FBlueprintContextTracker::TryGet

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 479 · prototype

```
const FBlueprintContextTracker * FBlueprintContextTracker::TryGet()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247589)

Комментарий исходника

```
@return Pointer to the FBlueprintContextTracker for the current thread, if any
```

<a id="sym-1258601"></a>

## FBlueprintContextTracker::ResetRunaway

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 482 · prototype

```
void FBlueprintContextTracker::ResetRunaway()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247590)

Комментарий исходника

```
Resets runaway tracking, will unset flag
```

<a id="sym-1258602"></a>

## FBlueprintContextTracker::AddRunaway

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 485 · function

```
UE_FORCEINLINE_HINT int32 FBlueprintContextTracker::AddRunaway()
```

AST · строки 485–488

```
487 Возвращает ++Runaway
```

<a id="sym-1258603"></a>

## FBlueprintContextTracker::EnterScriptContext

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 491 · prototype

```
void FBlueprintContextTracker::EnterScriptContext(const class UObject * ContextObject,const class UFunction * ContextFunction)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247591)

Комментарий исходника

```
Called at the start of a script function execution
```

<a id="sym-1258604"></a>

## FBlueprintContextTracker::ExitScriptContext

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 494 · prototype

```
void FBlueprintContextTracker::ExitScriptContext()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247592)

Комментарий исходника

```
Called at the end of a script function execution
```

<a id="sym-1258605"></a>

## FBlueprintContextTracker::EnforceScriptTimeLimit

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 497 · prototype

```
void FBlueprintContextTracker::EnforceScriptTimeLimit()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247593)

Комментарий исходника

```
Called periodically when branching occurs. Sets bScriptTimedOut and maxes out Runaway if the script time limit is exceeded.
```

<a id="sym-1258606"></a>

## FBlueprintContextTracker::RecordAccessViolation

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 500 · prototype

```
bool FBlueprintContextTracker::RecordAccessViolation(const UObject * Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247594)

Комментарий исходника

```
Record an access violation warning for a specific object, returns true if warning should be logged
```

<a id="sym-1258607"></a>

## FBlueprintContextTracker::GetScriptEntryTag

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 503 · function

```
UE_FORCEINLINE_HINT int32 FBlueprintContextTracker::GetScriptEntryTag() const
```

AST · строки 503–506

```
505 Возвращает ScriptEntryTag
```

<a id="sym-1258608"></a>

## FBlueprintContextTracker::GetCurrentScriptStack

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 509 · function

```
UE_FORCEINLINE_HINT TArrayView<const FFrame * const> FBlueprintContextTracker::GetCurrentScriptStack() const
```

AST · строки 509–512

```
511 Возвращает MakeArrayView<const FFrame* const>(ScriptStack.GetData(), ScriptStack.Num())
```

<a id="sym-1258609"></a>

## FBlueprintContextTracker::GetCurrentScriptStackWritable

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 514 · function

```
UE_FORCEINLINE_HINT TArrayView<FFrame * const> FBlueprintContextTracker::GetCurrentScriptStackWritable() const
```

AST · строки 514–517

```
516 Возвращает MakeArrayView<FFrame* const>(ScriptStack.GetData(), ScriptStack.Num())
```

<a id="sym-1258610"></a>

## FBlueprintContextTracker::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 520 · prototype

```
FBlueprintContextTracker::DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnEnterScriptContext,const struct FBlueprintContextTracker &,const UObject *,const UFunction *)
```

Явное объявление · строки 520–520

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEnterScriptContext,const struct FBlueprintContextTracker &,const UObject *,const UFunction *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1258611"></a>

## FBlueprintContextTracker::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 524 · prototype

```
FBlueprintContextTracker::DECLARE_MULTICAST_DELEGATE_OneParam(FOnExitScriptContext,const struct FBlueprintContextTracker &)
```

Явное объявление · строки 524–524

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExitScriptContext,const struct FBlueprintContextTracker &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1258612"></a>

## FEditorScriptExecutionGuard::FEditorScriptExecutionGuard

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 557 · prototype

```
FEditorScriptExecutionGuard::FEditorScriptExecutionGuard()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247597)

<a id="sym-1258613"></a>

## FEditorScriptExecutionGuard::~FEditorScriptExecutionGuard

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 558 · prototype

```
FEditorScriptExecutionGuard::~FEditorScriptExecutionGuard()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247598)

<a id="sym-1258614"></a>

## FBlueprintEventTimer::FThreadedTimerManager::FThreadedTimerManager

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 574 · function

```
FBlueprintEventTimer::FThreadedTimerManager::FThreadedTimerManager()
```

AST · строки 574–577

```
575 Инициализирует — : ActiveTimer(nullptr) , ActiveVMScope(nullptr)
577 Пустое тело функции.
```

<a id="sym-1258615"></a>

## FBlueprintEventTimer::FPausableScopeTimer::FPausableScopeTimer

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 589 · function

```
FBlueprintEventTimer::FPausableScopeTimer::FPausableScopeTimer()
```

AST · строки 589–594

```
590 Инициализирует — : PreviouslyActiveTimer(nullptr) , TotalTime(0.0) , StartTime(0.0)
593 Пустое тело функции.
```

<a id="sym-1258616"></a>

## FBlueprintEventTimer::FPausableScopeTimer::Start

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 596 · prototype

```
void FBlueprintEventTimer::FPausableScopeTimer::Start()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247637)

<a id="sym-1258617"></a>

## FBlueprintEventTimer::FPausableScopeTimer::Pause

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 597 · function

```
void FBlueprintEventTimer::FPausableScopeTimer::Pause(double CurrentTime)
```

AST · строки 597–597

```
597 Обновляет TotalTime операцией += с CurrentTime - StartTime
```

<a id="sym-1258618"></a>

## FBlueprintEventTimer::FPausableScopeTimer::Resume

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 598 · function

```
void FBlueprintEventTimer::FPausableScopeTimer::Resume()
```

AST · строки 598–598

```
598 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1258619"></a>

## FBlueprintEventTimer::FPausableScopeTimer::Stop

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 599 · prototype

```
double FBlueprintEventTimer::FPausableScopeTimer::Stop()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247638)

<a id="sym-1258620"></a>

## FBlueprintEventTimer::FScopedVMTimer::FScopedVMTimer

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 609 · prototype

```
FBlueprintEventTimer::FScopedVMTimer::FScopedVMTimer()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247639)

<a id="sym-1258621"></a>

## FBlueprintEventTimer::FScopedVMTimer::~FScopedVMTimer

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 610 · prototype

```
FBlueprintEventTimer::FScopedVMTimer::~FScopedVMTimer()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247640)

<a id="sym-1258622"></a>

## FBlueprintEventTimer::FScopedNativeTimer::FScopedNativeTimer

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 618 · prototype

```
FBlueprintEventTimer::FScopedNativeTimer::FScopedNativeTimer()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247641)

<a id="sym-1258623"></a>

## FBlueprintEventTimer::FScopedNativeTimer::~FScopedNativeTimer

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 619 · prototype

```
FBlueprintEventTimer::FScopedNativeTimer::~FScopedNativeTimer()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247642)

<a id="sym-1258624"></a>

## IsValidCPPIdentifierChar

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 632 · prototype

```
bool IsValidCPPIdentifierChar(TCHAR Char)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247599)

Комментарий исходника

```
@return True if the char can be used in an identifier in c++
```

<a id="sym-1258625"></a>

## ToValidCPPIdentifierChars

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 635 · prototype

```
FString ToValidCPPIdentifierChars(TCHAR Char)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247600)

Комментарий исходника

```
@return A string that contains only Char if Char IsValidCPPIdentifierChar, otherwise returns a corresponding sequence of valid c++ chars
```

<a id="sym-1258626"></a>

## UnicodeToCPPIdentifier

Source/Runtime/CoreUObject/Public/UObject/Script.h, строка 643 · prototype

```
FString UnicodeToCPPIdentifier(const FString & InName,bool bDeprecated,const TCHAR * Prefix)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247601)

Комментарий исходника

```
@param InName The string to transform
@param bDeprecated whether the name has been deprecated
@Param Prefix The prefix to be prepended to the return value, accepts nullptr or empty string
@return A corresponding string that contains only valid c++ characters and is prefixed with Prefix
```

<a id="sym-1258627"></a>

## FScriptInterface::Serialize

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 38 · prototype

```
FArchive & FScriptInterface::Serialize(FArchive & Ar,class UClass * InterfaceType)
```

[Разбор связанной реализации](symbols-1249.md#sym-1248472)

Комментарий исходника

```
Serialize ScriptInterface
```

<a id="sym-1258628"></a>

## FScriptInterface::FScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 44 · prototype

```
FScriptInterface::FScriptInterface()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258629"></a>

## FScriptInterface::FScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 49 · function

```
FScriptInterface::FScriptInterface(UObject * InObjectPointer,void * InInterfacePointer)
```

AST · строки 49–51

```
50 Инициализирует — : ObjectPointer(InObjectPointer), InterfacePointer(InInterfacePointer)
51 Пустое тело функции.
```

<a id="sym-1258630"></a>

## FScriptInterface::FScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 56 · prototype

```
FScriptInterface::FScriptInterface(const FScriptInterface &)
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258631"></a>

## FScriptInterface::operator =

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 57 · prototype

```
FScriptInterface & FScriptInterface::operator =(const FScriptInterface &)
```

Явное объявление · строки 57–57

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258632"></a>

## FScriptInterface::GetObject

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 62 · function

```
UE_FORCEINLINE_HINT UObject * FScriptInterface::GetObject() const
```

AST · строки 62–65

```
64 Возвращает ObjectPointer
```

<a id="sym-1258633"></a>

## FScriptInterface::GetObjectRef

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 70 · function

```
UE_FORCEINLINE_HINT TObjectPtr<UObject> & FScriptInterface::GetObjectRef()
```

Границы Ctags · строки 70–73

```
72 Возвращает ObjectPointer
```

<a id="sym-1258634"></a>

## FScriptInterface::GetInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 78 · function

```
UE_FORCEINLINE_HINT void * FScriptInterface::GetInterface() const
```

Выбирает возвращаемое выражение по условию ObjectPointer. При истинном условии вычисляется InterfacePointer, при ложном — nullptr.

AST · строки 78–83

```
82 Возвращает ObjectPointer ? InterfacePointer : nullptr
```

<a id="sym-1258635"></a>

## FScriptInterface::SetObject

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 88 · function

```
void FScriptInterface::SetObject(UObject * InObjectPointer)
```

AST · строки 88–95

```
90 Записывает в ObjectPointer значение InObjectPointer
91 Если ( ObjectPointer == nullptr )
93   Вызывает SetInterface(nullptr)
```

<a id="sym-1258636"></a>

## FScriptInterface::SetInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 100 · function

```
UE_FORCEINLINE_HINT void FScriptInterface::SetInterface(void * InInterfacePointer)
```

Выполняет присваивание InterfacePointer из InInterfacePointer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в InterfacePointer значение InInterfacePointer
```

<a id="sym-1258637"></a>

## FScriptInterface::operator ==

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 108 · function

```
UE_FORCEINLINE_HINT bool FScriptInterface::operator ==(const FScriptInterface & Other) const
```

AST · строки 108–111

```
110 Возвращает GetInterface() == Other.GetInterface() && ObjectPointer == Other.GetObject()
```

<a id="sym-1258638"></a>

## FScriptInterface::operator !=

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 112 · function

```
UE_FORCEINLINE_HINT bool FScriptInterface::operator !=(const FScriptInterface & Other) const
```

AST · строки 112–115

```
114 Возвращает GetInterface() != Other.GetInterface() || ObjectPointer != Other.GetObject()
```

<a id="sym-1258639"></a>

## FScriptInterface::AddReferencedObjects

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 117 · function

```
void FScriptInterface::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами ObjectPointer. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает Collector.AddReferencedObject(ObjectPointer)
```

<a id="sym-1258640"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 122 · function

```
uint32 GetTypeHash(const FScriptInterface & Instance)
```

Возвращает результат GetTypeHash с аргументами Instance.InterfacePointer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает GetTypeHash(Instance.InterfacePointer)
```

<a id="sym-1258641"></a>

## TScriptInterface::TScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 147 · prototype

```
TScriptInterface::TScriptInterface()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258642"></a>

## TScriptInterface::TScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 152 · function

```
TScriptInterface::TScriptInterface(TYPE_OF_NULLPTR)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1258643"></a>

## TScriptInterface::TScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 161 · function

```
TScriptInterface::TScriptInterface(U && Source)
```

AST · строки 161–185

```
164 Объявляет — UObjectType* SourceObject = ImplicitConv<UObjectType*>(Source);
165 Вызывает SetObject(SourceObject)
167 Если (std::is_base_of<InInterfaceType, std::remove_pointer_t<std::remove_reference_t<U>>>::value)
171   Вызывает SetInterface(Source)
173 Иначе
176   Объявляет — InInterfaceType* SourceInterface = Cast<InInterfaceType>(SourceObject);
177   Вызывает SetInterface(SourceInterface)
178   Если ( SourceObject && !SourceInterface && !SourceObject->GetClass()->ImplementsInterface(InterfaceType::UClassType::StaticClass()))
182     Вызывает SetObject(nullptr)
```

<a id="sym-1258644"></a>

## TScriptInterface::TScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 194 · function

```
TScriptInterface::TScriptInterface(const TScriptInterface<OtherInterfaceType> & Other)
```

AST · строки 194–200

```
196 Вызывает SetObject(Other.GetObject())
198 Объявляет — InInterfaceType* SourceInterface = Other.GetInterface();
199 Вызывает SetInterface(SourceInterface)
```

<a id="sym-1258645"></a>

## TScriptInterface::TScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 206 · function

```
TScriptInterface::TScriptInterface(TObjectPtr<ObjectType> SourceObject)
```

AST · строки 206–209

```
207 Инициализирует — : TScriptInterface(SourceObject.Get())
208 Пустое тело функции.
```

<a id="sym-1258646"></a>

## TScriptInterface::TScriptInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 214 · prototype

```
TScriptInterface::TScriptInterface(const TScriptInterface &)
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258647"></a>

## TScriptInterface::operator =

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 215 · prototype

```
TScriptInterface & TScriptInterface::operator =(const TScriptInterface &)
```

Явное объявление · строки 215–215

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258648"></a>

## TScriptInterface::operator =

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 220 · function

```
TScriptInterface & TScriptInterface::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 220–224

```
222 Записывает в *this значение TScriptInterface()
223 Возвращает *this
```

<a id="sym-1258649"></a>

## TScriptInterface::operator =

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 233 · function

```
TScriptInterface & TScriptInterface::operator =(U && Source)
```

Границы Ctags · строки 233–237

```
235 Записывает в *this значение TScriptInterface(Source)
236 Возвращает *this
```

<a id="sym-1258650"></a>

## TScriptInterface::operator =

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 246 · function

```
TScriptInterface & TScriptInterface::operator =(const TScriptInterface<OtherInterfaceType> & Other)
```

Границы Ctags · строки 246–250

```
248 Записывает в *this значение TScriptInterface(Other)
249 Возвращает *this
```

<a id="sym-1258651"></a>

## TScriptInterface::operator =

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 256 · function

```
TScriptInterface & TScriptInterface::operator =(TObjectPtr<ObjectType> SourceObject)
```

Границы Ctags · строки 256–260

```
258 Записывает в *this значение TScriptInterface(SourceObject)
259 Возвращает *this
```

<a id="sym-1258652"></a>

## TScriptInterface::operator ==

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 269 · function

```
UE_FORCEINLINE_HINT bool TScriptInterface::operator ==(const OtherInterface * Other) const
```

AST · строки 269–272

```
271 Возвращает GetInterface() == Other
```

<a id="sym-1258653"></a>

## TScriptInterface::operator !=

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 277 · function

```
UE_FORCEINLINE_HINT bool TScriptInterface::operator !=(const OtherInterface * Other) const
```

AST · строки 277–280

```
279 Возвращает GetInterface() != Other
```

<a id="sym-1258654"></a>

## TScriptInterface::operator ==

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 285 · function

```
UE_FORCEINLINE_HINT bool TScriptInterface::operator ==(const TScriptInterface & Other) const
```

AST · строки 285–288

```
287 Возвращает GetInterface() == Other.GetInterface() && GetObject() == Other.GetObject()
```

<a id="sym-1258655"></a>

## TScriptInterface::operator !=

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 289 · function

```
UE_FORCEINLINE_HINT bool TScriptInterface::operator !=(const TScriptInterface & Other) const
```

AST · строки 289–292

```
291 Возвращает GetInterface() != Other.GetInterface() || GetObject() != Other.GetObject()
```

<a id="sym-1258656"></a>

## TScriptInterface::operator ==

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 297 · function

```
UE_FORCEINLINE_HINT bool TScriptInterface::operator ==(TYPE_OF_NULLPTR) const
```

AST · строки 297–300

```
299 Возвращает GetInterface() == nullptr
```

<a id="sym-1258657"></a>

## TScriptInterface::operator !=

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 301 · function

```
UE_FORCEINLINE_HINT bool TScriptInterface::operator !=(TYPE_OF_NULLPTR) const
```

AST · строки 301–304

```
303 Возвращает GetInterface() != nullptr
```

<a id="sym-1258658"></a>

## TScriptInterface::operator ->

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 309 · function

```
UE_FORCEINLINE_HINT InInterfaceType * TScriptInterface::operator ->() const
```

Возвращает результат GetInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает GetInterface()
```

<a id="sym-1258659"></a>

## TScriptInterface::operator *

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 319 · function

```
UE_FORCEINLINE_HINT InInterfaceType & TScriptInterface::operator *() const
```

Границы Ctags · строки 319–322

```
321 Возвращает *GetInterface()
```

<a id="sym-1258660"></a>

## TScriptInterface::GetInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 327 · function

```
UE_FORCEINLINE_HINT InInterfaceType * TScriptInterface::GetInterface() const
```

AST · строки 327–330

```
329 Возвращает (InInterfaceType*)FScriptInterface::GetInterface()
```

<a id="sym-1258661"></a>

## TScriptInterface::SetInterface

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 335 · function

```
UE_FORCEINLINE_HINT void TScriptInterface::SetInterface(InInterfaceType * InInterfacePointer)
```

AST · строки 335–338

```
337 Вызывает FScriptInterface::SetInterface((void*)InInterfacePointer)
```

<a id="sym-1258662"></a>

## TScriptInterface::GetObject

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 343 · function

```
UE_FORCEINLINE_HINT UObjectType * TScriptInterface::GetObject() const
```

Возвращает результат FScriptInterface::GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 343–346

```
345 Возвращает FScriptInterface::GetObject()
```

<a id="sym-1258663"></a>

## TScriptInterface::GetObjectRef

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 351 · function

```
UE_FORCEINLINE_HINT TObjectPtr<UObjectType> & TScriptInterface::GetObjectRef()
```

Границы Ctags · строки 351–354

```
353 Возвращает *(TObjectPtr<UObjectType>*)&FScriptInterface::GetObjectRef()
```

<a id="sym-1258664"></a>

## TScriptInterface::SetObject

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 359 · function

```
UE_FORCEINLINE_HINT void TScriptInterface::SetObject(UObjectType * InObjectPointer)
```

AST · строки 359–362

```
361 Вызывает FScriptInterface::SetObject(const_cast<UObject*>(InObjectPointer))
```

<a id="sym-1258665"></a>

## TScriptInterface::operator bool

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 368 · function

```
UE_FORCEINLINE_HINT TScriptInterface::operator bool() const
```

Границы Ctags · строки 368–371

```
370 Возвращает GetInterface() != nullptr
```

<a id="sym-1258666"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/ScriptInterface.h, строка 373 · function

```
FArchive & operator <<(FArchive & Ar,TScriptInterface & Interface)
```

Границы Ctags · строки 373–376

```
375 Возвращает Interface.Serialize(Ar, InInterfaceType::UClassType::StaticClass())
```

<a id="sym-1258667"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 10 · prototype

```
EExprToken SerializeExpr(int32 &,FArchive &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258668"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 175 · prototype

```
XFER(uint8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Get expr token.
```

<a id="sym-1258669"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 183 · prototype

```
XFER(uint8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
A type conversion.
```

<a id="sym-1258670"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 184 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258671"></a>

## XFER_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 194 · prototype

```
XFER_OBJECT_POINTER(UClass *)
```

[Одноимённые определения макроса](macros.md#macro-2054)

<a id="sym-1258672"></a>

## FIXUP_EXPR_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 195 · prototype

```
FIXUP_EXPR_OBJECT_POINTER(UClass *)
```

[Одноимённые определения макроса](macros.md#macro-555)

<a id="sym-1258673"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 197 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258674"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 210 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258675"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 211 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258676"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 217 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258677"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 222 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258678"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 223 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258679"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 228 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258680"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 233 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258681"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 248 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258682"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 253 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258683"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 258 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258684"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 309 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258685"></a>

## FIXUP_EXPR_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 317 · prototype

```
FIXUP_EXPR_OBJECT_POINTER(UStruct *)
```

[Одноимённые определения макроса](macros.md#macro-555)

<a id="sym-1258686"></a>

## FIXUP_EXPR_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 331 · prototype

```
FIXUP_EXPR_OBJECT_POINTER(UStruct *)
```

[Одноимённые определения макроса](macros.md#macro-555)

<a id="sym-1258687"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 339 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258688"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 340 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258689"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 341 · prototype

```
XFERPTR(FField *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258690"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 342 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258691"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 348 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258692"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 349 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258693"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 354 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258694"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 359 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258695"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 364 · prototype

```
XFER(int64)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258696"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 369 · prototype

```
XFER(uint64)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258697"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 374 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258698"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 379 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258699"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 384 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258700"></a>

## XFERSTRING

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 389 · prototype

```
XFERSTRING()
```

[Одноимённые определения макроса](macros.md#macro-2051)

<a id="sym-1258701"></a>

## XFERUNICODESTRING

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 394 · prototype

```
XFERUNICODESTRING()
```

[Одноимённые определения макроса](macros.md#macro-2053)

<a id="sym-1258702"></a>

## XFERTEXT

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 399 · prototype

```
XFERTEXT()
```

[Одноимённые определения макроса](macros.md#macro-2052)

<a id="sym-1258703"></a>

## XFER_TOBJECT_PTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 404 · prototype

```
XFER_TOBJECT_PTR()
```

Реализация для этой записи пока не установлена.

<a id="sym-1258704"></a>

## FIXUP_EXPR_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 405 · prototype

```
FIXUP_EXPR_OBJECT_POINTER(TObjectPtr<UObject>)
```

[Одноимённые определения макроса](macros.md#macro-555)

<a id="sym-1258705"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 414 · prototype

```
XFER(uint8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258706"></a>

## XFERSTRING

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 421 · prototype

```
XFERSTRING()
```

[Одноимённые определения макроса](macros.md#macro-2051)

<a id="sym-1258707"></a>

## XFERUNICODESTRING

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 426 · prototype

```
XFERUNICODESTRING()
```

[Одноимённые определения макроса](macros.md#macro-2053)

<a id="sym-1258708"></a>

## Path

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 428 · prototype

```
FSoftObjectPath Path(LongPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258709"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 437 · prototype

```
SerializeExpr(iCode,Ar)
```

Комментарий исходника

```
else just write the string literal instructions:
```

<a id="sym-1258710"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 443 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258711"></a>

## XFERNAME

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 448 · prototype

```
XFERNAME()
```

[Одноимённые определения макроса](macros.md#macro-2049)

<a id="sym-1258712"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 455 · prototype

```
XFER(int64)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258713"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 455 · prototype

```
XFER(int64)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258714"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 455 · prototype

```
XFER(int64)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258715"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 459 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258716"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 459 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258717"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 459 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258718"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 467 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258719"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 467 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258720"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 467 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258721"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 471 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258722"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 471 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258723"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 471 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258724"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 477 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258725"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 477 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258726"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 477 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258727"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 485 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258728"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 485 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258729"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 485 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258730"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 485 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258731"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 487 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Translation
```

<a id="sym-1258732"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 487 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Translation
```

<a id="sym-1258733"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 487 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Translation
```

<a id="sym-1258734"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 489 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Scale
```

<a id="sym-1258735"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 489 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Scale
```

<a id="sym-1258736"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 489 · prototype

```
XFER(double)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Scale
```

<a id="sym-1258737"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 494 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258738"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 494 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258739"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 494 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258740"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 494 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Rotation
```

<a id="sym-1258741"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 496 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Translation
```

<a id="sym-1258742"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 496 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Translation
```

<a id="sym-1258743"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 496 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Translation
```

<a id="sym-1258744"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 498 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Scale
```

<a id="sym-1258745"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 498 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Scale
```

<a id="sym-1258746"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 498 · prototype

```
XFER(float)
```

[Одноимённые определения макроса](macros.md#macro-2048)

Комментарий исходника

```
Scale
```

<a id="sym-1258747"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 504 · prototype

```
XFERPTR(UScriptStruct *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258748"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 505 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258749"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 520 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

Комментарий исходника

```
Array Inner Prop
```

<a id="sym-1258750"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 527 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258751"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 528 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258752"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 532 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258753"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 533 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258754"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 538 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258755"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 539 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258756"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 545 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258757"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 546 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258758"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 552 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258759"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 553 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258760"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 554 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258761"></a>

## XFERPTR

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 560 · prototype

```
XFERPTR(FProperty *)
```

[Одноимённые определения макроса](macros.md#macro-2050)

<a id="sym-1258762"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 561 · prototype

```
XFER(uint8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258763"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 567 · prototype

```
XFER(uint8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258764"></a>

## XFER_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 572 · prototype

```
XFER_OBJECT_POINTER(UClass *)
```

[Одноимённые определения макроса](macros.md#macro-2054)

<a id="sym-1258765"></a>

## FIXUP_EXPR_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 573 · prototype

```
FIXUP_EXPR_OBJECT_POINTER(UClass *)
```

[Одноимённые определения макроса](macros.md#macro-555)

<a id="sym-1258766"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 575 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258767"></a>

## XFER_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 580 · prototype

```
XFER_OBJECT_POINTER(UClass *)
```

[Одноимённые определения макроса](macros.md#macro-2054)

<a id="sym-1258768"></a>

## FIXUP_EXPR_OBJECT_POINTER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 581 · prototype

```
FIXUP_EXPR_OBJECT_POINTER(UClass *)
```

[Одноимённые определения макроса](macros.md#macro-555)

<a id="sym-1258769"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 583 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258770"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 588 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258771"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 589 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258772"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 594 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258773"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 599 · prototype

```
XFER(uint16)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258774"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 600 · prototype

```
XFER(uint8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258775"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 601 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258776"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 606 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258777"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 607 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258778"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 618 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258779"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 619 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258780"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 624 · prototype

```
XFER(uint16)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258781"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 626 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258782"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 627 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258783"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 631 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258784"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 632 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258785"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 633 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258786"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 636 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258787"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 641 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258788"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 642 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258789"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 647 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258790"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 648 · prototype

```
XFER(CodeSkipSizeType)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258791"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 654 · prototype

```
XFER(int32)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258792"></a>

## XFER

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 655 · prototype

```
XFER(int8)
```

[Одноимённые определения макроса](macros.md#macro-2048)

<a id="sym-1258793"></a>

## SerializeExpr

Source/Runtime/CoreUObject/Public/UObject/ScriptSerialization.inl, строка 660 · prototype

```
SerializeExpr(iCode,Ar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258794"></a>

## FScriptStackTracker::FScriptStackTracker

Source/Runtime/CoreUObject/Public/UObject/ScriptStackTracker.h, строка 47 · function

```
FScriptStackTracker::FScriptStackTracker(bool bInIsEnabled=false)
```

AST · строки 47–52

```
48 Инициализирует — : bAvoidCapturing(false) , bIsEnabled(bInIsEnabled) , StartFrameCounter(0) , StopFrameCounter(0)
52 Пустое тело функции.
```

<a id="sym-1258795"></a>

## FScriptStackTracker::CaptureStackTrace

Source/Runtime/CoreUObject/Public/UObject/ScriptStackTracker.h, строка 57 · prototype

```
void FScriptStackTracker::CaptureStackTrace(const FFrame * StackFrame,int32 EntriesToIgnore=0)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247856)

Комментарий исходника

```
Captures the current stack and updates stack tracking information.
```

<a id="sym-1258796"></a>

## FScriptStackTracker::DumpStackTraces

Source/Runtime/CoreUObject/Public/UObject/ScriptStackTracker.h, строка 62 · prototype

```
void FScriptStackTracker::DumpStackTraces(int32 StackThreshold,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247857)

Комментарий исходника

```
Dumps capture stack trace summary to the passed in log.
```

<a id="sym-1258797"></a>

## FScriptStackTracker::ResetTracking

Source/Runtime/CoreUObject/Public/UObject/ScriptStackTracker.h, строка 65 · prototype

```
void FScriptStackTracker::ResetTracking()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247859)

Комментарий исходника

```
Resets stack tracking.
```

<a id="sym-1258798"></a>

## FScriptStackTracker::ToggleTracking

Source/Runtime/CoreUObject/Public/UObject/ScriptStackTracker.h, строка 68 · prototype

```
void FScriptStackTracker::ToggleTracking()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247860)

Комментарий исходника

```
Toggles tracking.
```

<a id="sym-1258799"></a>

## DECLARE_DELEGATE_TwoParams

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 44 · prototype

```
DECLARE_DELEGATE_TwoParams(FLoadSoftObjectPathAsyncDelegate,const FSoftObjectPath &,UObject *)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FLoadSoftObjectPathAsyncDelegate,const FSoftObjectPath &,UObject *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1258800"></a>

## __anon3ee4effb0102

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 46 · function

```
__anon3ee4effb0102(int32, FSoftObjectPath&)
```

Лямбда AST · строки 46–46

```
46 Захват лямбды — []
46 Пустое тело функции.
```

<a id="sym-1258801"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 60 · prototype

```
FSoftObjectPath::FSoftObjectPath()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258802"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 61 · prototype

```
FSoftObjectPath::FSoftObjectPath(const FSoftObjectPath & Other)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258803"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 62 · prototype

```
FSoftObjectPath::FSoftObjectPath(FSoftObjectPath && Other)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258804"></a>

## FSoftObjectPath::~FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 63 · prototype

```
FSoftObjectPath::~FSoftObjectPath()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258805"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 64 · prototype

```
FSoftObjectPath & FSoftObjectPath::operator =(const FSoftObjectPath & Path)
```

Явное объявление · строки 64–64

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258806"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 65 · prototype

```
FSoftObjectPath & FSoftObjectPath::operator =(FSoftObjectPath && Path)
```

Явное объявление · строки 65–65

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258807"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 68 · function

```
FSoftObjectPath::FSoftObjectPath(const FString & Path)
```

AST · строки 68–71

```
70 Вызывает SetPath(FStringView(Path))
```

<a id="sym-1258808"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 73 · function

```
FSoftObjectPath::FSoftObjectPath(FTopLevelAssetPath InAssetPath,TStringOverload<FWideString> InSubPathString)
```

AST · строки 73–76

```
75 Вызывает SetPath(InAssetPath, FUtf8String(InSubPathString.MoveTemp()))
```

<a id="sym-1258809"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 77 · function

```
FSoftObjectPath::FSoftObjectPath(FTopLevelAssetPath InAssetPath,TStringOverload<FUtf8String> InSubPathString)
```

AST · строки 77–80

```
79 Вызывает SetPath(InAssetPath, InSubPathString.MoveTemp())
```

<a id="sym-1258810"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 82 · function

```
FSoftObjectPath::FSoftObjectPath(FTopLevelAssetPath InAssetPath)
```

Передаёт управление SetPath с аргументами InAssetPath. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает SetPath(InAssetPath)
```

<a id="sym-1258811"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 86 · function

```
FSoftObjectPath::FSoftObjectPath(FWideStringView Path)
```

Передаёт управление SetPath с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает SetPath(Path)
```

<a id="sym-1258812"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 90 · function

```
FSoftObjectPath::FSoftObjectPath(FAnsiStringView Path)
```

Передаёт управление SetPath с аргументами Path. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает SetPath(Path)
```

<a id="sym-1258813"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 94 · function

```
FSoftObjectPath::FSoftObjectPath(const WIDECHAR * Path)
```

AST · строки 94–97

```
96 Вызывает SetPath(FWideStringView(Path))
```

<a id="sym-1258814"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 98 · function

```
FSoftObjectPath::FSoftObjectPath(const ANSICHAR * Path)
```

AST · строки 98–101

```
100 Вызывает SetPath(FAnsiStringView(Path))
```

<a id="sym-1258815"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 102 · function

```
FSoftObjectPath::FSoftObjectPath(TYPE_OF_NULLPTR)
```

AST · строки 102–104

```
103 Пустое тело функции.
```

<a id="sym-1258816"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 107 · function

```
FSoftObjectPath::FSoftObjectPath(const TObjectPtr<T> & InObject)
```

AST · строки 107–119

```
110 Если (InObject.IsResolved())
113   Вызывает SetPath(reinterpret_cast<const UObject*>(InObject.Get()))
115 Иначе
117   Вызывает SetPath(InObject.GetPathName())
```

<a id="sym-1258817"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 121 · function

```
FSoftObjectPath::FSoftObjectPath(const FObjectPtr & InObject)
```

AST · строки 121–132

```
124 Если (InObject.IsResolved())
126   Вызывает SetPath(InObject.Get())
128 Иначе
130   Вызывает SetPath(InObject.GetPathName())
```

<a id="sym-1258818"></a>

## FSoftObjectPath::FSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 135 · function

```
FSoftObjectPath::FSoftObjectPath(const UObject * InObject)
```

Передаёт управление SetPath с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 135–139

```
138 Вызывает SetPath(InObject)
```

<a id="sym-1258819"></a>

## FSoftObjectPath::ConstructFromPackageAsset

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 143 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromPackageAsset(FName InPackageName,FName InAssetName)
```

Комментарий исходника

```
Static methods for more meaningful construction sites.
```

<a id="sym-1258820"></a>

## FSoftObjectPath::ConstructFromAssetPathAndSubpath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 145 · prototype

```
FSoftObjectPath::ConstructFromAssetPathAndSubpath(FTopLevelAssetPath InAssetPath,TStringOverload<FWideString> InSubPathString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258821"></a>

## FSoftObjectPath::ConstructFromAssetPathAndSubpath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 146 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromAssetPathAndSubpath(FTopLevelAssetPath InAssetPath,TStringOverload<FUtf8String> InSubPathString)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247869)

<a id="sym-1258822"></a>

## FSoftObjectPath::ConstructFromAssetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 147 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromAssetPath(FTopLevelAssetPath InAssetPath)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247870)

<a id="sym-1258823"></a>

## FSoftObjectPath::ConstructFromStringPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 148 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromStringPath(FString && InPath)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247871)

<a id="sym-1258824"></a>

## FSoftObjectPath::ConstructFromStringPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 149 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromStringPath(FStringView InPath)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247872)

<a id="sym-1258825"></a>

## FSoftObjectPath::ConstructFromStringPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 150 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromStringPath(FUtf8StringView InPath)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247873)

<a id="sym-1258826"></a>

## FSoftObjectPath::ConstructFromObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 151 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromObject(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247875)

<a id="sym-1258827"></a>

## FSoftObjectPath::ConstructFromObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 152 · prototype

```
FSoftObjectPath FSoftObjectPath::ConstructFromObject(const FObjectPtr & InObject)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247874)

<a id="sym-1258828"></a>

## FSoftObjectPath::ConstructFromObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 154 · function

```
FSoftObjectPath FSoftObjectPath::ConstructFromObject(const TObjectPtr<T> & InObject)
```

AST · строки 154–157

```
156 Возвращает ConstructFromObject(InObject.Get())
```

<a id="sym-1258829"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 159 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(const FTopLevelAssetPath Path)
```

Границы Ctags · строки 159–163

```
161 Вызывает SetPath(Path)
162 Возвращает *this
```

<a id="sym-1258830"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 164 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(const FString & Path)
```

Границы Ctags · строки 164–168

```
166 Вызывает SetPath(FStringView(Path))
167 Возвращает *this
```

<a id="sym-1258831"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 169 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(FWideStringView Path)
```

Границы Ctags · строки 169–173

```
171 Вызывает SetPath(Path)
172 Возвращает *this
```

<a id="sym-1258832"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 174 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(FAnsiStringView Path)
```

Границы Ctags · строки 174–178

```
176 Вызывает SetPath(Path)
177 Возвращает *this
```

<a id="sym-1258833"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 179 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(const WIDECHAR * Path)
```

Границы Ctags · строки 179–183

```
181 Вызывает SetPath(FWideStringView(Path))
182 Возвращает *this
```

<a id="sym-1258834"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 184 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(const ANSICHAR * Path)
```

Границы Ctags · строки 184–188

```
186 Вызывает SetPath(FAnsiStringView(Path))
187 Возвращает *this
```

<a id="sym-1258835"></a>

## FSoftObjectPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 189 · function

```
FSoftObjectPath & FSoftObjectPath::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 189–193

```
191 Вызывает Reset()
192 Возвращает *this
```

<a id="sym-1258836"></a>

## FSoftObjectPath::ToString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 196 · prototype

```
FString FSoftObjectPath::ToString() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247876)

Комментарий исходника

```
Returns string representation of reference, in form /package/path.assetname[:subpath]
```

<a id="sym-1258837"></a>

## FSoftObjectPath::ToString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 199 · prototype

```
void FSoftObjectPath::ToString(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247877)

Комментарий исходника

```
Append string representation of reference, in form /package/path.assetname[:subpath]
```

<a id="sym-1258838"></a>

## FSoftObjectPath::ToString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 200 · prototype

```
void FSoftObjectPath::ToString(FUtf8StringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247878)

<a id="sym-1258839"></a>

## FSoftObjectPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 203 · prototype

```
void FSoftObjectPath::AppendString(FString & Builder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247881)

Комментарий исходника

```
Append string representation of reference, in form /package/path.assetname[:subpath]
```

<a id="sym-1258840"></a>

## FSoftObjectPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 204 · prototype

```
void FSoftObjectPath::AppendString(FStringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247879)

<a id="sym-1258841"></a>

## FSoftObjectPath::AppendString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 205 · prototype

```
void FSoftObjectPath::AppendString(FUtf8StringBuilderBase & Builder) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247880)

<a id="sym-1258842"></a>

## FSoftObjectPath::GetAssetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 208 · function

```
FTopLevelAssetPath FSoftObjectPath::GetAssetPath() const
```

AST · строки 208–211

```
210 Возвращает AssetPath
```

<a id="sym-1258843"></a>

## FSoftObjectPath::GetWithoutSubPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 214 · function

```
FSoftObjectPath FSoftObjectPath::GetWithoutSubPath() const
```

Возвращает результат FSoftObjectPath с аргументами AssetPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–217

```
216 Возвращает FSoftObjectPath(AssetPath)
```

<a id="sym-1258844"></a>

## FSoftObjectPath::GetAssetPathString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 220 · function

```
FString FSoftObjectPath::GetAssetPathString() const
```

AST · строки 220–228

```
222 Если (AssetPath.IsNull())
224   Возвращает FString()
227 Возвращает AssetPath.ToString()
```

<a id="sym-1258845"></a>

## FSoftObjectPath::GetSubPathString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 232 · function

```
FSoftObjectPath::GetSubPathString() const
```

Возвращает результат FString с аргументами SubPathString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FString(SubPathString)
```

<a id="sym-1258846"></a>

## FSoftObjectPath::GetSubPathUtf8String

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 236 · function

```
UE_FORCEINLINE_HINT const FUtf8String & FSoftObjectPath::GetSubPathUtf8String() const
```

Границы Ctags · строки 236–239

```
238 Возвращает SubPathString
```

<a id="sym-1258847"></a>

## FSoftObjectPath::SetSubPathString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 242 · function

```
FSoftObjectPath::SetSubPathString(TStringOverload<FWideString> InSubPathString)
```

AST · строки 242–245

```
244 Записывает в SubPathString значение FUtf8String(InSubPathString.MoveTemp())
```

<a id="sym-1258848"></a>

## FSoftObjectPath::SetSubPathString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 246 · function

```
UE_FORCEINLINE_HINT void FSoftObjectPath::SetSubPathString(TStringOverload<FUtf8String> InSubPathString)
```

AST · строки 246–249

```
248 Записывает в SubPathString значение InSubPathString.MoveTemp()
```

<a id="sym-1258849"></a>

## FSoftObjectPath::GetLongPackageName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 252 · function

```
FString FSoftObjectPath::GetLongPackageName() const
```

AST · строки 252–256

```
254 Объявляет — FName PackageName = GetAssetPath().GetPackageName();
255 Возвращает PackageName.IsNone() ? FString() : PackageName.ToString()
```

<a id="sym-1258850"></a>

## FSoftObjectPath::GetLongPackageFName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 259 · function

```
FName FSoftObjectPath::GetLongPackageFName() const
```

AST · строки 259–262

```
261 Возвращает GetAssetPath().GetPackageName()
```

<a id="sym-1258851"></a>

## FSoftObjectPath::GetAssetName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 265 · function

```
FString FSoftObjectPath::GetAssetName() const
```

AST · строки 265–269

```
267 Объявляет — FName AssetName = GetAssetPath().GetAssetName();
268 Возвращает AssetName.IsNone() ? FString() : AssetName.ToString()
```

<a id="sym-1258852"></a>

## FSoftObjectPath::GetAssetFName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 272 · function

```
FName FSoftObjectPath::GetAssetFName() const
```

AST · строки 272–275

```
274 Возвращает GetAssetPath().GetAssetName()
```

<a id="sym-1258853"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 278 · prototype

```
void FSoftObjectPath::SetPath(const FTopLevelAssetPath & InAssetPath)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247883)

Комментарий исходника

```
Sets asset path of this reference based on a string path
```

<a id="sym-1258854"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 280 · prototype

```
UE_SOFTOBJECTPATH_FSTRING_DEPRECATED (5.6,"FSoftObjectPath::SetPath with a wide string subpath has been deprecated - please use a UTF8 subpath instead.")void FSoftObjectPath::SetPath(const FTopLevelAssetPath & InAssetPath,TStringOverload<FWideString> InSubPathString)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 540](symbols-1248.md#sym-1247896) · [строка 679](symbols-1248.md#sym-1247900) · [строка 760](symbols-1248.md#sym-1247902) · [строка 977](symbols-1248.md#sym-1247913)

<a id="sym-1258855"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 281 · prototype

```
void FSoftObjectPath::SetPath(const FTopLevelAssetPath & InAssetPath,TStringOverload<FUtf8String> InSubPathString)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247885)

<a id="sym-1258856"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 282 · prototype

```
void FSoftObjectPath::SetPath(FWideStringView Path)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247886)

<a id="sym-1258857"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 283 · prototype

```
void FSoftObjectPath::SetPath(FAnsiStringView Path)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247887)

<a id="sym-1258858"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 284 · prototype

```
void FSoftObjectPath::SetPath(FUtf8StringView Path)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247888)

<a id="sym-1258859"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 285 · prototype

```
void FSoftObjectPath::SetPath(const UObject * InObject)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247889)

<a id="sym-1258860"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 286 · function

```
void FSoftObjectPath::SetPath(const WIDECHAR * Path)
```

AST · строки 286–289

```
288 Вызывает SetPath(FWideStringView(Path))
```

<a id="sym-1258861"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 290 · function

```
void FSoftObjectPath::SetPath(const ANSICHAR * Path)
```

AST · строки 290–293

```
292 Вызывает SetPath(FAnsiStringView(Path))
```

<a id="sym-1258862"></a>

## FSoftObjectPath::SetPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 294 · function

```
void FSoftObjectPath::SetPath(const FString & Path)
```

AST · строки 294–297

```
296 Вызывает SetPath(FStringView(Path))
```

<a id="sym-1258863"></a>

## FSoftObjectPath::RemapPackage

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 300 · prototype

```
bool FSoftObjectPath::RemapPackage(FName OldPackageName,FName NewPackageName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247904)

Комментарий исходника

```
Remap the package to handle renames.
```

<a id="sym-1258864"></a>

## FSoftObjectPath::TryLoad

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 308 · prototype

```
UObject * FSoftObjectPath::TryLoad(FUObjectSerializeContext * InLoadContext=nullptr,ELoadFlags LoadFlags=LOAD_None) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247905)

Комментарий исходника

```
Attempts to load the asset, this will call LoadObject which can be very slow
@param InLoadContext Optional load context when called from nested load callstack
@params LoadFlags Flags to forward to LoadObject e.g. LOAD_Quiet
@return Loaded UObject, or nullptr if the reference is null or the asset fails to load
```

<a id="sym-1258865"></a>

## FSoftObjectPath::LoadAsync

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 319 · prototype

```
int32 FSoftObjectPath::LoadAsync(FLoadSoftObjectPathAsyncDelegate InCompletionDelegate,FLoadAssetAsyncOptionalParams InOptionalParams=FLoadAssetAsyncOptionalParams ()) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247906)

Комментарий исходника

```
Attempts to asynchronously load the object referenced by this path.
This will call LoadAssetAsync to load the top level asset and resolve the sub paths before calling the delegate.
FStreamableManager can be used for more control over callback timing and garbage collection.

@param	InCompletionDelegate	Delegate to be invoked when the async load finishes, this will execute on the game thread as soon as the load succeeds or fails
@param	InOptionalParams		Optional parameters for async loading the asset
@return Unique ID associated with this load request (the same object or package can be associated with multiple IDs).
```

<a id="sym-1258866"></a>

## FSoftObjectPath::ResolveObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 326 · prototype

```
UObject * FSoftObjectPath::ResolveObject() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247908)

Комментарий исходника

```
Attempts to find a currently loaded object that matches this path

@return Found UObject, or nullptr if not currently in memory
```

<a id="sym-1258867"></a>

## FSoftObjectPath::Reset

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 329 · function

```
void FSoftObjectPath::Reset()
```

AST · строки 329–333

```
331 Вызывает AssetPath.Reset()
332 Вызывает SubPathString.Reset()
```

<a id="sym-1258868"></a>

## FSoftObjectPath::IsValid

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 336 · function

```
UE_FORCEINLINE_HINT bool FSoftObjectPath::IsValid() const
```

Возвращает результат AssetPath.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–339

```
338 Возвращает AssetPath.IsValid()
```

<a id="sym-1258869"></a>

## FSoftObjectPath::IsNull

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 342 · function

```
UE_FORCEINLINE_HINT bool FSoftObjectPath::IsNull() const
```

Возвращает результат AssetPath.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–345

```
344 Возвращает AssetPath.IsNull()
```

<a id="sym-1258870"></a>

## FSoftObjectPath::IsAsset

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 348 · function

```
UE_FORCEINLINE_HINT bool FSoftObjectPath::IsAsset() const
```

AST · строки 348–351

```
350 Возвращает !AssetPath.IsNull() && SubPathString.IsEmpty()
```

<a id="sym-1258871"></a>

## FSoftObjectPath::IsSubobject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 354 · function

```
UE_FORCEINLINE_HINT bool FSoftObjectPath::IsSubobject() const
```

AST · строки 354–357

```
356 Возвращает !AssetPath.IsNull() && !SubPathString.IsEmpty()
```

<a id="sym-1258872"></a>

## FSoftObjectPath::LexicalLess

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 360 · function

```
bool FSoftObjectPath::LexicalLess(const FSoftObjectPath & Other) const
```

AST · строки 360–368

```
362 Объявляет — int32 PathCompare = AssetPath.Compare(Other.AssetPath);
363 Если (PathCompare != 0)
365   Возвращает PathCompare < 0
367 Возвращает SubPathString.Compare(Other.SubPathString) < 0
```

<a id="sym-1258873"></a>

## FSoftObjectPath::FastLess

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 371 · function

```
bool FSoftObjectPath::FastLess(const FSoftObjectPath & Other) const
```

AST · строки 371–379

```
373 Объявляет — int32 PathCompare = AssetPath.CompareFast(Other.AssetPath);
374 Если (PathCompare != 0)
376   Возвращает PathCompare < 0
378 Возвращает SubPathString.Compare(Other.SubPathString) < 0
```

<a id="sym-1258874"></a>

## FSoftObjectPath::Serialize

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 382 · prototype

```
bool FSoftObjectPath::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247892)

Комментарий исходника

```
Struct overrides
```

<a id="sym-1258875"></a>

## FSoftObjectPath::Serialize

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 383 · prototype

```
bool FSoftObjectPath::Serialize(FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247893)

<a id="sym-1258876"></a>

## FSoftObjectPath::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 384 · prototype

```
bool FSoftObjectPath::operator ==(FSoftObjectPath const & Other) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247898)

<a id="sym-1258877"></a>

## FSoftObjectPath::operator !=

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 387 · function

```
bool FSoftObjectPath::operator !=(FSoftObjectPath const & Other) const
```

AST · строки 387–390

```
389 Возвращает !(*this == Other)
```

<a id="sym-1258878"></a>

## FSoftObjectPath::ExportTextItem

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 393 · prototype

```
bool FSoftObjectPath::ExportTextItem(FString & ValueStr,FSoftObjectPath const & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247899)

<a id="sym-1258879"></a>

## FSoftObjectPath::ImportTextItem

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 394 · prototype

```
bool FSoftObjectPath::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247900)

<a id="sym-1258880"></a>

## FSoftObjectPath::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 395 · prototype

```
bool FSoftObjectPath::SerializeFromMismatchedTag(struct FPropertyTag const & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247902)

<a id="sym-1258881"></a>

## FSoftObjectPath::SerializePath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 398 · prototype

```
void FSoftObjectPath::SerializePath(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247894)

Комментарий исходника

```
Serializes the internal path and also handles save/PIE fixups. Call this from the archiver overrides
```

<a id="sym-1258882"></a>

## FSoftObjectPath::SerializePathWithoutFixup

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 401 · prototype

```
void FSoftObjectPath::SerializePathWithoutFixup(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247896)

Комментарий исходника

```
Serializes the internal path without any save/PIE fixups. Only call this directly if you know what you are doing
```

<a id="sym-1258883"></a>

## FSoftObjectPath::PreSavePath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 404 · prototype

```
bool FSoftObjectPath::PreSavePath(bool * bReportSoftObjectPathRedirects=nullptr)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247890)

Комментарий исходника

```
Fixes up path for saving, call if saving with a method that skips SerializePath. This can modify the path, it will return true if it was modified
```

<a id="sym-1258884"></a>

## FSoftObjectPath::PostLoadPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 410 · prototype

```
void FSoftObjectPath::PostLoadPath(FArchive * InArchive) const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247891)

Комментарий исходника

```
Handles when a path has been loaded, call if loading with a method that skips SerializePath. This does not modify path but might call callbacks
@param InArchive The archive that loaded this path
```

<a id="sym-1258885"></a>

## FSoftObjectPath::FixupForPIE

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 413 · prototype

```
bool FSoftObjectPath::FixupForPIE(TFunctionRef<void (int32,FSoftObjectPath &)> InPreFixupForPIECustomFunction=FSoftObjectPath_DefaultPreFixupForPIEFunction)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247914)

Комментарий исходника

```
Fixes up this SoftObjectPath to add the PIE prefix depending on what is currently active, returns true if it was modified. The overload that takes an explicit PIE instance is preferred, if it's available.
```

<a id="sym-1258886"></a>

## FSoftObjectPath::FixupForPIE

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 416 · prototype

```
bool FSoftObjectPath::FixupForPIE(int32 PIEInstance,TFunctionRef<void (int32,FSoftObjectPath &)> InPreFixupForPIECustomFunction=FSoftObjectPath_DefaultPreFixupForPIEFunction)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247913)

Комментарий исходника

```
Fixes up this SoftObjectPath to add the PIE prefix for the given PIEInstance index, returns true if it was modified
```

<a id="sym-1258887"></a>

## FSoftObjectPath::FixupCoreRedirects

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 419 · prototype

```
bool FSoftObjectPath::FixupCoreRedirects()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247915)

Комментарий исходника

```
Fixes soft object path for CoreRedirects to handle renamed native objects, returns true if it was modified
```

<a id="sym-1258888"></a>

## GetTypeHash

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 421 · function

```
uint32 GetTypeHash(FSoftObjectPath const & This)
```

AST · строки 421–431

```
423 Объявляет — uint32 Hash = GetTypeHash(This.AssetPath);
425 Если (!This.SubPathString.IsEmpty())
427   Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(This.SubPathString))
430 Возвращает Hash
```

<a id="sym-1258889"></a>

## FSoftObjectPath::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 433 · prototype

```
FSoftObjectPath FSoftObjectPath::GetOrCreateIDForObject(FObjectPtr Object)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247910)

<a id="sym-1258890"></a>

## FSoftObjectPath::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 434 · function

```
UE_FORCEINLINE_HINT FSoftObjectPath FSoftObjectPath::GetOrCreateIDForObject(const UObject * Object)
```

AST · строки 434–437

```
436 Возвращает GetOrCreateIDForObject(FObjectPtr(const_cast<UObject*>(Object)))
```

<a id="sym-1258891"></a>

## FSoftObjectPath::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 439 · function

```
UE_FORCEINLINE_HINT FSoftObjectPath FSoftObjectPath::GetOrCreateIDForObject(TObjectPtr<T> Object)
```

AST · строки 439–448

```
447 Возвращает GetOrCreateIDForObject(FObjectPtr(Object))
```

<a id="sym-1258892"></a>

## FSoftObjectPath::AddPIEPackageName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 451 · prototype

```
void FSoftObjectPath::AddPIEPackageName(FName NewPIEPackageName)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247911)

Комментарий исходника

```
Adds list of packages names that have been created specifically for PIE, this is used for editor fixup
```

<a id="sym-1258893"></a>

## FSoftObjectPath::ClearPIEPackageNames

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 454 · prototype

```
void FSoftObjectPath::ClearPIEPackageNames()
```

[Разбор связанной реализации](symbols-1248.md#sym-1247912)

Комментарий исходника

```
Disables special PIE path handling, call when PIE finishes to clear list
```

<a id="sym-1258894"></a>

## FSoftObjectPath::ResolveObjectInternal

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 475 · prototype

```
UObject * FSoftObjectPath::ResolveObjectInternal() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247909)

<a id="sym-1258895"></a>

## FSoftObjectPathFastLess::operator ()

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 501 · function

```
bool FSoftObjectPathFastLess::operator ()(const FSoftObjectPath & Lhs,const FSoftObjectPath & Rhs) const
```

Возвращает результат Lhs.FastLess с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 501–504

```
503 Возвращает Lhs.FastLess(Rhs)
```

<a id="sym-1258896"></a>

## FSoftObjectPathLexicalLess::operator ()

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 510 · function

```
bool FSoftObjectPathLexicalLess::operator ()(const FSoftObjectPath & Lhs,const FSoftObjectPath & Rhs) const
```

Возвращает результат Lhs.LexicalLess с аргументами Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает Lhs.LexicalLess(Rhs)
```

<a id="sym-1258897"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 516 · function

```
FStringBuilderBase & operator <<(FStringBuilderBase & Builder,const FSoftObjectPath & Path)
```

Границы Ctags · строки 516–520

```
518 Вызывает Path.ToString(Builder)
519 Возвращает Builder
```

<a id="sym-1258898"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 521 · function

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,const FSoftObjectPath & Path)
```

Границы Ctags · строки 521–525

```
523 Вызывает Path.ToString(Builder)
524 Возвращает Builder
```

<a id="sym-1258899"></a>

## FSoftClassPath::FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 535 · prototype

```
FSoftClassPath::FSoftClassPath()
```

Явное объявление · строки 535–535

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258900"></a>

## FSoftClassPath::FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 536 · prototype

```
FSoftClassPath::FSoftClassPath(const FSoftClassPath & Other)
```

Явное объявление · строки 536–536

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258901"></a>

## FSoftClassPath::FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 537 · prototype

```
FSoftClassPath::FSoftClassPath(FSoftClassPath && Other)
```

Явное объявление · строки 537–537

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258902"></a>

## FSoftClassPath::~FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 538 · prototype

```
FSoftClassPath::~FSoftClassPath()
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258903"></a>

## FSoftClassPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 539 · prototype

```
FSoftClassPath & FSoftClassPath::operator =(const FSoftClassPath & Path)
```

Явное объявление · строки 539–539

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258904"></a>

## FSoftClassPath::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 540 · prototype

```
FSoftClassPath & FSoftClassPath::operator =(FSoftClassPath && Path)
```

Явное объявление · строки 540–540

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258905"></a>

## FSoftClassPath::FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 545 · function

```
FSoftClassPath::FSoftClassPath(const FString & PathString)
```

AST · строки 545–548

```
546 Инициализирует — : FSoftObjectPath(PathString)
547 Пустое тело функции.
```

<a id="sym-1258906"></a>

## FSoftClassPath::FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 553 · function

```
FSoftClassPath::FSoftClassPath(const UClass * InClass)
```

AST · строки 553–556

```
554 Инициализирует — : FSoftObjectPath(InClass)
555 Пустое тело функции.
```

<a id="sym-1258907"></a>

## FSoftClassPath::TryLoadClass

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 563 · function

```
UClass * FSoftClassPath::TryLoadClass() const
```

AST · строки 563–571

```
565 Если ( IsValid() )
567   Возвращает LoadClass<T>(nullptr, *ToString(), nullptr, LOAD_None, nullptr)
570 Возвращает nullptr
```

<a id="sym-1258908"></a>

## FSoftClassPath::ResolveClass

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 577 · prototype

```
UClass * FSoftClassPath::ResolveClass() const
```

[Разбор связанной реализации](symbols-1248.md#sym-1247918)

Комментарий исходника

```
Attempts to find a currently loaded object that matches this object ID
@return Found UClass, or NULL if not currently loaded
```

<a id="sym-1258909"></a>

## FSoftClassPath::SerializeFromMismatchedTag

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 579 · prototype

```
bool FSoftClassPath::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

Реализация для этой записи пока не установлена.

<a id="sym-1258910"></a>

## FSoftClassPath::GetOrCreateIDForClass

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 581 · prototype

```
FSoftClassPath FSoftClassPath::GetOrCreateIDForClass(const UClass * InClass)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247919)

<a id="sym-1258911"></a>

## FSoftClassPath::FSoftClassPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 585 · function

```
FSoftClassPath::FSoftClassPath(const UObject * InObject)
```

AST · строки 585–587

```
586 Пустое тело функции.
```

<a id="sym-1258912"></a>

## FSoftClassPath::GetOrCreateIDForObject

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 590 · prototype

```
FSoftObjectPath FSoftClassPath::GetOrCreateIDForObject(const UObject * Object)
```

Комментарий исходника

```
Forbidden. This class is for UClass only. Use FSoftObjectPath instead.
```

<a id="sym-1258913"></a>

## UE::SoftObjectPath::IsPackageType

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 637 · function

```
bool UE::SoftObjectPath::IsPackageType(ESoftObjectPathCollectType CollectType)
```

Результат определяет оператор != для левого операнда CollectType и правого операнда ESoftObjectPathCollectType::NonPackage.

AST · строки 637–640

```
639 Возвращает CollectType != ESoftObjectPathCollectType::NonPackage
```

<a id="sym-1258914"></a>

## UE::SoftObjectPath::IsObjectType

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 643 · function

```
bool UE::SoftObjectPath::IsObjectType(ESoftObjectPathCollectType CollectType)
```

AST · строки 643–647

```
645 Возвращает (CollectType != ESoftObjectPathCollectType::NonPackage) & (CollectType != ESoftObjectPathCollectType::PackageHeader)
```

<a id="sym-1258915"></a>

## UE::SoftObjectPath::IsCollectable

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 653 · function

```
bool UE::SoftObjectPath::IsCollectable(ESoftObjectPathCollectType CollectType)
```

AST · строки 653–658

```
655 Возвращает (CollectType != ESoftObjectPathCollectType::NonPackage) & (CollectType != ESoftObjectPathCollectType::PackageHeader) & (CollectType != ESoftObjectPathCollectType::NeverCollect)
```

<a id="sym-1258916"></a>

## FSoftObjectPathThreadContext::FSoftObjectPathThreadContext

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 680 · function

```
FSoftObjectPathThreadContext::FSoftObjectPathThreadContext()
```

AST · строки 680–682

```
681 Пустое тело функции.
```

<a id="sym-1258917"></a>

## FSoftObjectPathThreadContext::FSerializationOptions::FSerializationOptions

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 691 · function

```
FSoftObjectPathThreadContext::FSerializationOptions::FSerializationOptions()
```

AST · строки 691–694

```
692 Инициализирует — : CollectType(ESoftObjectPathCollectType::AlwaysCollect)
693 Пустое тело функции.
```

<a id="sym-1258918"></a>

## FSoftObjectPathThreadContext::FSerializationOptions::FSerializationOptions

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 696 · function

```
FSoftObjectPathThreadContext::FSerializationOptions::FSerializationOptions(FName InPackageName,FName InPropertyName,ESoftObjectPathCollectType InCollectType,ESoftObjectPathSerializeType InSerializeType)
```

AST · строки 696–702

```
697 Инициализирует — : PackageName(InPackageName) , PropertyName(InPropertyName) , CollectType(InCollectType) , SerializeType(InSerializeType)
701 Пустое тело функции.
```

<a id="sym-1258919"></a>

## FSoftObjectPathThreadContext::GetSerializationOptions

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 715 · prototype

```
bool FSoftObjectPathThreadContext::GetSerializationOptions(FName & OutPackageName,FName & OutPropertyName,ESoftObjectPathCollectType & OutCollectType,ESoftObjectPathSerializeType & OutSerializeType,FArchive * Archive=nullptr) const
```

Комментарий исходника

```
Returns the current serialization options that were added using SerializationScope or LinkerLoad

@param OutPackageName Package that this string asset belongs to
@param OutPropertyName Property that this path belongs to
@param OutCollectType Type of collecting that should be done
@param Archive The FArchive that is serializing this path if known. If null it will check FUObjectThreadContext
```

<a id="sym-1258920"></a>

## FSoftObjectPathSerializationScope::FSoftObjectPathSerializationScope

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 728 · function

```
FSoftObjectPathSerializationScope::FSoftObjectPathSerializationScope(FName SerializingPackageName,FName SerializingPropertyName,ESoftObjectPathCollectType CollectType,ESoftObjectPathSerializeType SerializeType)
```

AST · строки 728–731

```
730 Вызывает FSoftObjectPathThreadContext::Get().OptionStack.Emplace(SerializingPackageName, SerializingPropertyName, CollectType, SerializeType)
```

<a id="sym-1258921"></a>

## FSoftObjectPathSerializationScope::FSoftObjectPathSerializationScope

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 733 · function

```
FSoftObjectPathSerializationScope::FSoftObjectPathSerializationScope(ESoftObjectPathCollectType CollectType)
```

AST · строки 733–736

```
735 Вызывает FSoftObjectPathThreadContext::Get().OptionStack.Emplace(NAME_None, NAME_None, CollectType, ESoftObjectPathSerializeType::AlwaysSerialize)
```

<a id="sym-1258922"></a>

## FSoftObjectPathSerializationScope::~FSoftObjectPathSerializationScope

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 738 · function

```
FSoftObjectPathSerializationScope::~FSoftObjectPathSerializationScope()
```

AST · строки 738–741

```
740 Вызывает FSoftObjectPathThreadContext::Get().OptionStack.Pop()
```

<a id="sym-1258923"></a>

## FSoftObjectPathFixupArchive::FSoftObjectPathFixupArchive

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 773 · function

```
FSoftObjectPathFixupArchive::FSoftObjectPathFixupArchive(TFunction<void (FSoftObjectPath &)> InFixupFunction)
```

AST · строки 773–779

```
774 Инициализирует — : FixupFunction(InFixupFunction)
776 Вызывает this->SetIsSaving(true)
777 Записывает в this->ArShouldSkipBulkData значение true
778 Вызывает this->SetShouldSkipCompilingAssets(true)
```

<a id="sym-1258924"></a>

## FSoftObjectPathFixupArchive::__anon3ee4effb0402

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 783 · function

```
FSoftObjectPathFixupArchive::__anon3ee4effb0402(FSoftObjectPath& Value)
```

Лямбда AST · строки 783–788

```
782 Захват лямбды — [OldAssetPathString = InOldAssetPathString, NewAssetPath = FTopLevelAssetPath(InNewAssetPathString)]
784 Если (!Value.IsNull() && Value.GetAssetPathString().Equals(OldAssetPathString, ESearchCase::IgnoreCase))
786   Записывает в Value значение FSoftObjectPath(NewAssetPath, Value.GetSubPathUtf8String())
```

<a id="sym-1258925"></a>

## FSoftObjectPathFixupArchive::FSoftObjectPathFixupArchive

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 781 · function

```
FSoftObjectPathFixupArchive::FSoftObjectPathFixupArchive(const FString & InOldAssetPathString,const FString & InNewAssetPathString)
```

AST · строки 781–790

```
782 Инициализирует — : FSoftObjectPathFixupArchive([OldAssetPathString = InOldAssetPathString, NewAssetPath = FTopLevelAssetPath(InNewAssetPathString)](FSoftObjectPath& Value) { if (!Value.IsNull() && Value.GetAssetPathString().Equals(OldAssetPathString, ESearchCase::IgnoreCase)) { Value = FSoftObjectPath(NewAssetPath, Value.GetSubPathUtf8String()); } })
789 Пустое тело функции.
```

<a id="sym-1258926"></a>

## FSoftObjectPathFixupArchive::operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 792 · function

```
FArchive & FSoftObjectPathFixupArchive::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 792–796

```
794 Вызывает FixupFunction(Value)
795 Возвращает *this
```

<a id="sym-1258927"></a>

## FSoftObjectPathFixupArchive::operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 798 · function

```
FArchive & FSoftObjectPathFixupArchive::operator <<(FObjectPtr & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 798–802

```
801 Возвращает *this
```

<a id="sym-1258928"></a>

## FSoftObjectPathFixupArchive::Fixup

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 804 · function

```
void FSoftObjectPathFixupArchive::Fixup(UObject * Root)
```

AST · строки 804–813

```
806 Вызывает Root->Serialize(*this)
807 Объявляет — TArray<UObject*> SubObjects;
808 Вызывает GetObjectsWithOuter(Root, SubObjects)
809 Перебор — for (UObject* Obj : SubObjects)
811   Вызывает Obj->Serialize(*this)
```

<a id="sym-1258929"></a>

## UE::SoftObjectPath::Private::ConvertSoftObjectPaths

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 821 · function

```
TArray<FName> UE::SoftObjectPath::Private::ConvertSoftObjectPaths(TConstArrayView<FSoftObjectPath> InPaths)
```

AST с фрагментами · строки 821–832

```
823 Объявляет — TArray<FName> Out;
824 Вызывает Out.Reserve(InPaths.Num())
825 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Algo::Transform(InPaths, Out, [](const FSoftObjectPath& Path) { return FName(*Path.ToString()); });
830 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Out;
```

<a id="sym-1258930"></a>

## UE::SoftObjectPath::Private::ConvertSoftObjectPaths::__anon3ee4effb0502

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 827 · function

```
UE::SoftObjectPath::Private::ConvertSoftObjectPaths::__anon3ee4effb0502(const FSoftObjectPath& Path)
```

Лямбда AST · строки 827–829

```
826 Захват лямбды — []
828 Возвращает FName(*Path.ToString())
```

<a id="sym-1258931"></a>

## UE::SoftObjectPath::Private::ConvertObjectPathNames

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 835 · function

```
TArray<FSoftObjectPath> UE::SoftObjectPath::Private::ConvertObjectPathNames(TConstArrayView<FName> InPaths)
```

AST с фрагментами · строки 835–848

```
837 Объявляет — TArray<FSoftObjectPath> Out;
838 Вызывает Out.Reserve(InPaths.Num())
839 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Algo::Transform(InPaths, Out, [](FName Name) { FSoftObjectPath Result; Result.SetPath(Name.ToString()); return Result; });
846 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return Out;
```

<a id="sym-1258932"></a>

## UE::SoftObjectPath::Private::ConvertObjectPathNames::__anon3ee4effb0602

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 841 · function

```
UE::SoftObjectPath::Private::ConvertObjectPathNames::__anon3ee4effb0602(FName Name)
```

Лямбда AST · строки 841–845

```
840 Захват лямбды — []
842 Объявляет — FSoftObjectPath Result;
843 Вызывает Result.SetPath(Name.ToString())
844 Возвращает Result
```

<a id="sym-1258933"></a>

## operator <<

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPath.h, строка 853 · prototype

```
std::ostream & operator <<(std::ostream & Stream,const FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1248.md#sym-1247922)

<a id="sym-1258934"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 50 · prototype

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258935"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 51 · prototype

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr(const FSoftObjectPtr & Other)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258936"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 52 · prototype

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr(FSoftObjectPtr && Other)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258937"></a>

## FSoftObjectPtr::~FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 53 · prototype

```
UE_FORCEINLINE_HINT FSoftObjectPtr::~FSoftObjectPtr()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258938"></a>

## FSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 54 · prototype

```
UE_FORCEINLINE_HINT FSoftObjectPtr & FSoftObjectPtr::operator =(const FSoftObjectPtr & Other)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258939"></a>

## FSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 55 · prototype

```
UE_FORCEINLINE_HINT FSoftObjectPtr & FSoftObjectPtr::operator =(FSoftObjectPtr && Other)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258940"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 57 · function

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr(const FSoftObjectPath & ObjectPath)
```

AST · строки 57–60

```
58 Инициализирует — : Super(ObjectPath)
59 Пустое тело функции.
```

<a id="sym-1258941"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 62 · function

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr(FObjectPtr Object)
```

AST · строки 62–65

```
64 Записывает в (*this) значение Object
```

<a id="sym-1258942"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 66 · function

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr(const UObject * Object)
```

AST · строки 66–69

```
67 Инициализирует — : FSoftObjectPtr(FObjectPtr(const_cast<UObject*>(Object)))
68 Пустое тело функции.
```

<a id="sym-1258943"></a>

## FSoftObjectPtr::FSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 71 · function

```
UE_FORCEINLINE_HINT FSoftObjectPtr::FSoftObjectPtr(TObjectPtr<T> Object)
```

AST · строки 71–79

```
72 Инициализирует — : FSoftObjectPtr(FObjectPtr(Object))
73 Пустое тело функции.
```

<a id="sym-1258944"></a>

## FSoftObjectPtr::LoadSynchronous

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 82 · function

```
UObject * FSoftObjectPtr::LoadSynchronous(ELoadFlags LoadFlags=LOAD_None) const
```

AST · строки 82–93

```
84 Объявляет — UObject* Asset = Get();
85 Если (Asset == nullptr && !IsNull())
87   Вызывает ToSoftObjectPath().TryLoad(nullptr, LoadFlags)
90   Записывает в Asset значение Get()
92 Возвращает Asset
```

<a id="sym-1258945"></a>

## FSoftObjectPtr::ToSoftObjectPath

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 96 · function

```
UE_FORCEINLINE_HINT const FSoftObjectPath & FSoftObjectPtr::ToSoftObjectPath() const
```

Возвращает результат GetUniqueID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 96–99

```
98 Возвращает GetUniqueID()
```

<a id="sym-1258946"></a>

## FSoftObjectPtr::ToString

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 102 · function

```
UE_FORCEINLINE_HINT FString FSoftObjectPtr::ToString() const
```

AST · строки 102–105

```
104 Возвращает ToSoftObjectPath().ToString()
```

<a id="sym-1258947"></a>

## FSoftObjectPtr::GetLongPackageName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 108 · function

```
UE_FORCEINLINE_HINT FString FSoftObjectPtr::GetLongPackageName() const
```

AST · строки 108–111

```
110 Возвращает ToSoftObjectPath().GetLongPackageName()
```

<a id="sym-1258948"></a>

## FSoftObjectPtr::GetLongPackageFName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 114 · function

```
UE_FORCEINLINE_HINT FName FSoftObjectPtr::GetLongPackageFName() const
```

AST · строки 114–117

```
116 Возвращает ToSoftObjectPath().GetLongPackageFName()
```

<a id="sym-1258949"></a>

## FSoftObjectPtr::GetAssetName

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 120 · function

```
UE_FORCEINLINE_HINT FString FSoftObjectPtr::GetAssetName() const
```

AST · строки 120–123

```
122 Возвращает ToSoftObjectPath().GetAssetName()
```

<a id="sym-1258950"></a>

## FSoftObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 127 · function

```
UObject * FSoftObjectPtr::Get() const
```

AST · строки 127–137

```
129 Если (UE::GetPlayInEditorID() != INDEX_NONE)
132   Объявляет — TWeakObjectPtr<UObject> Result = GetUniqueID().ResolveObject();
134   Возвращает Result.Get()
136 Возвращает Super::Get()
```

<a id="sym-1258951"></a>

## FSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 142 · function

```
FSoftObjectPtr & FSoftObjectPtr::operator =(FObjectPtr Ptr)
```

Границы Ctags · строки 142–147

```
144 Объявляет — Super* SuperThis = this;
145 Записывает в (*SuperThis) значение Ptr
146 Возвращает *this
```

<a id="sym-1258952"></a>

## FSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 148 · function

```
UE_FORCEINLINE_HINT FSoftObjectPtr & FSoftObjectPtr::operator =(const UObject * Ptr)
```

Границы Ctags · строки 148–151

```
150 Возвращает *this = FObjectPtr(const_cast<UObject*>(Ptr))
```

<a id="sym-1258953"></a>

## FSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 153 · function

```
UE_FORCEINLINE_HINT FSoftObjectPtr & FSoftObjectPtr::operator =(TObjectPtr<T> Ptr)
```

Границы Ctags · строки 153–162

```
161 Возвращает *this = FObjectPtr(Ptr)
```

<a id="sym-1258954"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 181 · prototype

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258955"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 182 · prototype

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(const TSoftObjectPtr & Other)
```

Явное объявление · строки 182–182

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258956"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 183 · prototype

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(TSoftObjectPtr && Other)
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258957"></a>

## TSoftObjectPtr::~TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 184 · prototype

```
UE_FORCEINLINE_HINT TSoftObjectPtr::~TSoftObjectPtr()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1258958"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 185 · prototype

```
UE_FORCEINLINE_HINT TSoftObjectPtr & TSoftObjectPtr::operator =(const TSoftObjectPtr & Other)
```

Явное объявление · строки 185–185

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258959"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 186 · prototype

```
UE_FORCEINLINE_HINT TSoftObjectPtr & TSoftObjectPtr::operator =(TSoftObjectPtr && Other)
```

Явное объявление · строки 186–186

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1258960"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 193 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(const TSoftObjectPtr<U> & Other)
```

Границы Ctags · строки 193–196

```
195 Пустое тело функции.
```

<a id="sym-1258961"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 204 · function

```
TSoftObjectPtr::TSoftObjectPtr(const TSoftObjectPtr<U> & Other)
```

Границы Ctags · строки 204–207

```
206 Пустое тело функции.
```

<a id="sym-1258962"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 215 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(TSoftObjectPtr<U> && Other)
```

Границы Ctags · строки 215–218

```
217 Пустое тело функции.
```

<a id="sym-1258963"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 226 · function

```
TSoftObjectPtr::TSoftObjectPtr(TSoftObjectPtr<U> && Other)
```

Границы Ctags · строки 226–229

```
228 Пустое тело функции.
```

<a id="sym-1258964"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 237 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(U * Object)
```

Границы Ctags · строки 237–240

```
239 Пустое тело функции.
```

<a id="sym-1258965"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 248 · function

```
TSoftObjectPtr::TSoftObjectPtr(U * Object)
```

Границы Ctags · строки 248–251

```
250 Пустое тело функции.
```

<a id="sym-1258966"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 259 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(TNotNull<U * > Object)
```

Границы Ctags · строки 259–262

```
261 Пустое тело функции.
```

<a id="sym-1258967"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 268 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(TNotNull<TObjectPtr<U>> Object)
```

Границы Ctags · строки 268–271

```
270 Пустое тело функции.
```

<a id="sym-1258968"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 279 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(const TObjectPtr<U> Object)
```

Границы Ctags · строки 279–282

```
281 Пустое тело функции.
```

<a id="sym-1258969"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 290 · function

```
TSoftObjectPtr::TSoftObjectPtr(const TObjectPtr<U> Object)
```

Границы Ctags · строки 290–293

```
292 Пустое тело функции.
```

<a id="sym-1258970"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 297 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 297–300

```
299 Пустое тело функции.
```

<a id="sym-1258971"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 307 · function

```
UE_FORCEINLINE_HINT TSoftObjectPtr::TSoftObjectPtr(SoftObjectPathType ObjectPath)
```

AST · строки 307–316

```
308 Инициализирует — : SoftObjectPtr(MoveTemp(ObjectPath))
309 Пустое тело функции.
```

<a id="sym-1258972"></a>

## TSoftObjectPtr::TSoftObjectPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 320 · function

```
TSoftObjectPtr::TSoftObjectPtr(const FString & Path)
```

AST · строки 320–323

```
321 Инициализирует — : SoftObjectPtr(FSoftObjectPath(Path))
322 Пустое тело функции.
```

<a id="sym-1258973"></a>

## TSoftObjectPtr::Reset

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 327 · function

```
UE_FORCEINLINE_HINT void TSoftObjectPtr::Reset()
```

Передаёт управление SoftObjectPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает SoftObjectPtr.Reset()
```

<a id="sym-1258974"></a>

## TSoftObjectPtr::ResetWeakPtr

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 333 · function

```
UE_FORCEINLINE_HINT void TSoftObjectPtr::ResetWeakPtr()
```

Передаёт управление SoftObjectPtr.ResetWeakPtr без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 333–336

```
335 Вызывает SoftObjectPtr.ResetWeakPtr()
```

<a id="sym-1258975"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 343 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(U * Object)
```

Границы Ctags · строки 343–347

```
345 Записывает в SoftObjectPtr значение Object
346 Возвращает *this
```

<a id="sym-1258976"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 355 · function

```
TSoftObjectPtr::operator =(U * Object)
```

Границы Ctags · строки 355–359

```
357 Записывает в SoftObjectPtr значение Object
358 Возвращает *this
```

<a id="sym-1258977"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 368 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(TNotNull<U * > Object)
```

Границы Ctags · строки 368–372

```
370 Записывает в SoftObjectPtr значение Object
371 Возвращает *this
```

<a id="sym-1258978"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 378 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(TNotNull<TObjectPtr<U>> Object)
```

Границы Ctags · строки 378–382

```
380 Записывает в SoftObjectPtr значение static_cast<TObjectPtr<U>>(Object).Get()
381 Возвращает *this
```

<a id="sym-1258979"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 390 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(const TObjectPtr<U> Object)
```

Границы Ctags · строки 390–394

```
392 Записывает в SoftObjectPtr значение Object.Get()
393 Возвращает *this
```

<a id="sym-1258980"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 402 · function

```
TSoftObjectPtr::operator =(const TObjectPtr<U> Object)
```

Границы Ctags · строки 402–406

```
404 Записывает в SoftObjectPtr значение Object.Get()
405 Возвращает *this
```

<a id="sym-1258981"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 410 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 410–414

```
412 Записывает в SoftObjectPtr значение nullptr
413 Возвращает *this
```

<a id="sym-1258982"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 417 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(FSoftObjectPath ObjectPath)
```

Границы Ctags · строки 417–421

```
419 Записывает в SoftObjectPtr значение MoveTemp(ObjectPath)
420 Возвращает *this
```

<a id="sym-1258983"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 428 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(const TWeakObjectPtr<U> & Other)
```

Границы Ctags · строки 428–432

```
430 Записывает в SoftObjectPtr значение Other
431 Возвращает *this
```

<a id="sym-1258984"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 440 · function

```
TSoftObjectPtr::operator =(const TWeakObjectPtr<U> & Other)
```

Границы Ctags · строки 440–444

```
442 Записывает в SoftObjectPtr значение Other
443 Возвращает *this
```

<a id="sym-1258985"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 452 · function

```
TSoftObjectPtr & TSoftObjectPtr::operator =(TSoftObjectPtr<U> Other)
```

Границы Ctags · строки 452–456

```
454 Записывает в SoftObjectPtr значение MoveTemp(Other.SoftObjectPtr)
455 Возвращает *this
```

<a id="sym-1258986"></a>

## TSoftObjectPtr::operator =

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 464 · function

```
TSoftObjectPtr::operator =(TSoftObjectPtr<U> Other)
```

Границы Ctags · строки 464–468

```
466 Записывает в SoftObjectPtr значение MoveTemp(Other.SoftObjectPtr)
467 Возвращает *this
```

<a id="sym-1258987"></a>

## TSoftObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 476 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::operator ==(const TSoftObjectPtr & Rhs) const
```

Результат определяет оператор == для левого операнда SoftObjectPtr и правого операнда Rhs.SoftObjectPtr.

AST · строки 476–479

```
478 Возвращает SoftObjectPtr == Rhs.SoftObjectPtr
```

<a id="sym-1258988"></a>

## TSoftObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 484 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::operator ==(const TSoftObjectPtr<U> & Rhs) const
```

Результат определяет оператор == для левого операнда SoftObjectPtr и правого операнда Rhs.SoftObjectPtr.

AST · строки 484–487

```
486 Возвращает SoftObjectPtr == Rhs.SoftObjectPtr
```

<a id="sym-1258989"></a>

## TSoftObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 495 · function

```
TSoftObjectPtr::operator ==(const TSoftObjectPtr<U> & Rhs) const
```

Результат определяет оператор == для левого операнда SoftObjectPtr и правого операнда Rhs.SoftObjectPtr.

AST · строки 495–498

```
497 Возвращает SoftObjectPtr == Rhs.SoftObjectPtr
```

<a id="sym-1258990"></a>

## TSoftObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 505 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::operator ==(U * Rhs) const
```

AST · строки 505–508

```
507 Возвращает SoftObjectPtr == TSoftObjectPtr<U>(Rhs).SoftObjectPtr
```

<a id="sym-1258991"></a>

## TSoftObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 516 · function

```
TSoftObjectPtr::operator ==(U * Rhs) const
```

AST · строки 516–519

```
518 Возвращает SoftObjectPtr == TSoftObjectPtr<U>(Rhs).SoftObjectPtr
```

<a id="sym-1258992"></a>

## TSoftObjectPtr::operator ==

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 522 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::operator ==(TYPE_OF_NULLPTR) const
```

Результат определяет оператор == для левого операнда SoftObjectPtr и правого операнда nullptr.

AST · строки 522–525

```
524 Возвращает SoftObjectPtr == nullptr
```

<a id="sym-1258993"></a>

## TSoftObjectPtr::Get

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 532 · prototype

```
T * TSoftObjectPtr::Get() const
```

[Разбор связанной реализации](symbols-1260.md#sym-1259064)

Комментарий исходника

```
Dereference the soft pointer.

@return nullptr if this object is gone or the lazy pointer was null, otherwise a valid UObject pointer
```

<a id="sym-1258994"></a>

## TSoftObjectPtr::operator *

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 535 · function

```
UE_FORCEINLINE_HINT T & TSoftObjectPtr::operator *() const
```

Границы Ctags · строки 535–538

```
537 Возвращает *Get()
```

<a id="sym-1258995"></a>

## TSoftObjectPtr::operator ->

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 541 · function

```
UE_FORCEINLINE_HINT T * TSoftObjectPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает Get()
```

<a id="sym-1258996"></a>

## TSoftObjectPtr::LoadSynchronous

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 547 · function

```
T * TSoftObjectPtr::LoadSynchronous() const
```

AST · строки 547–551

```
549 Объявляет — UObject* Asset = SoftObjectPtr.LoadSynchronous();
550 Возвращает Cast<T>(Asset)
```

<a id="sym-1258997"></a>

## TSoftObjectPtr::LoadAsync

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 561 · function

```
int32 TSoftObjectPtr::LoadAsync(FLoadSoftObjectPathAsyncDelegate InCompletionDelegate,FLoadAssetAsyncOptionalParams InOptionalParams=FLoadAssetAsyncOptionalParams ()) const
```

AST · строки 561–564

```
563 Возвращает SoftObjectPtr.ToSoftObjectPath().LoadAsync(MoveTemp(InCompletionDelegate), MoveTemp(InOptionalParams))
```

<a id="sym-1258998"></a>

## TSoftObjectPtr::IsValid

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 571 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::IsValid() const
```

AST · строки 571–575

```
574 Возвращает Get() != nullptr
```

<a id="sym-1258999"></a>

## TSoftObjectPtr::IsPending

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 582 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::IsPending() const
```

Возвращает результат SoftObjectPtr.IsPending без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает SoftObjectPtr.IsPending()
```

<a id="sym-1259000"></a>

## TSoftObjectPtr::IsNull

Source/Runtime/CoreUObject/Public/UObject/SoftObjectPtr.h, строка 592 · function

```
UE_FORCEINLINE_HINT bool TSoftObjectPtr::IsNull() const
```

Возвращает результат SoftObjectPtr.IsNull без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает SoftObjectPtr.IsNull()
```

