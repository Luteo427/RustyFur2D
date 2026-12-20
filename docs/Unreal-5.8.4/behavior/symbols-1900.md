# Записи 1899001–1900000

[По модулям](README.md) · [Предыдущий том](symbols-1899.md) · [Следующий том](symbols-1901.md)

<a id="sym-1899001"></a>

## GetValueByPointerWithDefault

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1314 · function

```
GetValueByPointerWithDefault(DocumentType & document,const CharType (& source)[N],T2 defaultValue)
```

AST · строки 1314–1316

```
1315 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).GetWithDefault(document, defaultValue)
```

<a id="sym-1899002"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1321 · function

```
T::ValueType & SetValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,typename T::ValueType & value,typename T::AllocatorType & a)
```

Возвращает результат pointer.Set с аргументами root, value, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1321–1323

```
1322 Возвращает pointer.Set(root, value, a)
```

<a id="sym-1899003"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1326 · function

```
T::ValueType & SetValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,const typename T::ValueType & value,typename T::AllocatorType & a)
```

Возвращает результат pointer.Set с аргументами root, value, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1326–1328

```
1327 Возвращает pointer.Set(root, value, a)
```

<a id="sym-1899004"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1331 · function

```
T::ValueType & SetValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,const typename T::Ch * value,typename T::AllocatorType & a)
```

Возвращает результат pointer.Set с аргументами root, value, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1331–1333

```
1332 Возвращает pointer.Set(root, value, a)
```

<a id="sym-1899005"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1337 · function

```
T::ValueType & SetValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,const std::basic_string<typename T::Ch> & value,typename T::AllocatorType & a)
```

Возвращает результат pointer.Set с аргументами root, value, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1337–1339

```
1338 Возвращает pointer.Set(root, value, a)
```

<a id="sym-1899006"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1344 · function

```
SetValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,T2 value,typename T::AllocatorType & a)
```

Возвращает результат pointer.Set с аргументами root, value, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1344–1346

```
1345 Возвращает pointer.Set(root, value, a)
```

<a id="sym-1899007"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1349 · function

```
T::ValueType & SetValueByPointer(T & root,const CharType (& source)[N],typename T::ValueType & value,typename T::AllocatorType & a)
```

Границы Ctags · строки 1349–1351

```
1350 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Set(root, value, a)
```

<a id="sym-1899008"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1354 · function

```
T::ValueType & SetValueByPointer(T & root,const CharType (& source)[N],const typename T::ValueType & value,typename T::AllocatorType & a)
```

Границы Ctags · строки 1354–1356

```
1355 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Set(root, value, a)
```

<a id="sym-1899009"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1359 · function

```
T::ValueType & SetValueByPointer(T & root,const CharType (& source)[N],const typename T::Ch * value,typename T::AllocatorType & a)
```

Границы Ctags · строки 1359–1361

```
1360 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Set(root, value, a)
```

<a id="sym-1899010"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1365 · function

```
T::ValueType & SetValueByPointer(T & root,const CharType (& source)[N],const std::basic_string<typename T::Ch> & value,typename T::AllocatorType & a)
```

Границы Ctags · строки 1365–1367

```
1366 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Set(root, value, a)
```

<a id="sym-1899011"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1372 · function

```
SetValueByPointer(T & root,const CharType (& source)[N],T2 value,typename T::AllocatorType & a)
```

AST · строки 1372–1374

```
1373 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Set(root, value, a)
```

<a id="sym-1899012"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1379 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,typename DocumentType::ValueType & value)
```

Возвращает результат pointer.Set с аргументами document, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1379–1381

```
1380 Возвращает pointer.Set(document, value)
```

<a id="sym-1899013"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1384 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,const typename DocumentType::ValueType & value)
```

Возвращает результат pointer.Set с аргументами document, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1384–1386

```
1385 Возвращает pointer.Set(document, value)
```

<a id="sym-1899014"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1389 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,const typename DocumentType::Ch * value)
```

Возвращает результат pointer.Set с аргументами document, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1389–1391

```
1390 Возвращает pointer.Set(document, value)
```

<a id="sym-1899015"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1395 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,const std::basic_string<typename DocumentType::Ch> & value)
```

Возвращает результат pointer.Set с аргументами document, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1395–1397

```
1396 Возвращает pointer.Set(document, value)
```

<a id="sym-1899016"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1402 · function

```
SetValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,T2 value)
```

Возвращает результат pointer.Set с аргументами document, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1402–1404

```
1403 Возвращает pointer.Set(document, value)
```

<a id="sym-1899017"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1407 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const CharType (& source)[N],typename DocumentType::ValueType & value)
```

Границы Ctags · строки 1407–1409

```
1408 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Set(document, value)
```

<a id="sym-1899018"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1412 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const CharType (& source)[N],const typename DocumentType::ValueType & value)
```

Границы Ctags · строки 1412–1414

```
1413 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Set(document, value)
```

<a id="sym-1899019"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1417 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const CharType (& source)[N],const typename DocumentType::Ch * value)
```

Границы Ctags · строки 1417–1419

```
1418 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Set(document, value)
```

<a id="sym-1899020"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1423 · function

```
DocumentType::ValueType & SetValueByPointer(DocumentType & document,const CharType (& source)[N],const std::basic_string<typename DocumentType::Ch> & value)
```

Границы Ctags · строки 1423–1425

```
1424 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Set(document, value)
```

<a id="sym-1899021"></a>

## SetValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1430 · function

```
SetValueByPointer(DocumentType & document,const CharType (& source)[N],T2 value)
```

AST · строки 1430–1432

```
1431 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Set(document, value)
```

<a id="sym-1899022"></a>

## SwapValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1437 · function

```
T::ValueType & SwapValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer,typename T::ValueType & value,typename T::AllocatorType & a)
```

Возвращает результат pointer.Swap с аргументами root, value, a. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1437–1439

```
1438 Возвращает pointer.Swap(root, value, a)
```

<a id="sym-1899023"></a>

## SwapValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1442 · function

```
T::ValueType & SwapValueByPointer(T & root,const CharType (& source)[N],typename T::ValueType & value,typename T::AllocatorType & a)
```

Границы Ctags · строки 1442–1444

```
1443 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Swap(root, value, a)
```

<a id="sym-1899024"></a>

## SwapValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1447 · function

```
DocumentType::ValueType & SwapValueByPointer(DocumentType & document,const GenericPointer<typename DocumentType::ValueType> & pointer,typename DocumentType::ValueType & value)
```

Возвращает результат pointer.Swap с аргументами document, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1447–1449

```
1448 Возвращает pointer.Swap(document, value)
```

<a id="sym-1899025"></a>

## SwapValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1452 · function

```
DocumentType::ValueType & SwapValueByPointer(DocumentType & document,const CharType (& source)[N],typename DocumentType::ValueType & value)
```

Границы Ctags · строки 1452–1454

```
1453 Возвращает GenericPointer<typename DocumentType::ValueType>(source, N - 1).Swap(document, value)
```

<a id="sym-1899026"></a>

## EraseValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1459 · function

```
bool EraseValueByPointer(T & root,const GenericPointer<typename T::ValueType> & pointer)
```

Возвращает результат pointer.Erase с аргументами root. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1459–1461

```
1460 Возвращает pointer.Erase(root)
```

<a id="sym-1899027"></a>

## EraseValueByPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/pointer.h, строка 1464 · function

```
bool EraseValueByPointer(T & root,const CharType (& source)[N])
```

AST · строки 1464–1466

```
1465 Возвращает GenericPointer<typename T::ValueType>(source, N - 1).Erase(root)
```

<a id="sym-1899028"></a>

## PrettyWriter::PrettyWriter

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 58 · function

```
PrettyWriter::PrettyWriter(OutputStream & os,StackAllocator * allocator=0,size_t levelDepth=Base::kDefaultLevelDepth)
```

AST · строки 58–59

```
58 Инициализирует — : Base(os, allocator, levelDepth), indentChar_(' '), indentCharCount_(4), formatOptions_(kFormatDefault)
59 Пустое тело функции.
```

<a id="sym-1899029"></a>

## PrettyWriter::PrettyWriter

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 62 · function

```
PrettyWriter::PrettyWriter(StackAllocator * allocator=0,size_t levelDepth=Base::kDefaultLevelDepth)
```

AST · строки 62–63

```
62 Инициализирует — : Base(allocator, levelDepth), indentChar_(' '), indentCharCount_(4), formatOptions_(kFormatDefault)
63 Пустое тело функции.
```

<a id="sym-1899030"></a>

## PrettyWriter::PrettyWriter

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 66 · function

```
PrettyWriter::PrettyWriter(PrettyWriter && rhs)
```

AST · строки 66–67

```
66 Инициализирует — : Base(std::forward<PrettyWriter>(rhs)), indentChar_(rhs.indentChar_), indentCharCount_(rhs.indentCharCount_), formatOptions_(rhs.formatOptions_)
67 Пустое тело функции.
```

<a id="sym-1899031"></a>

## PrettyWriter::SetIndent

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 75 · function

```
PrettyWriter & PrettyWriter::SetIndent(Ch indentChar,unsigned indentCharCount)
```

Границы Ctags · строки 75–80

```
76 Вызывает RAPIDJSON_ASSERT(indentChar == ' ' || indentChar == '\t' || indentChar == '\n' || indentChar == '\r')
77 Записывает в indentChar_ значение indentChar
78 Записывает в indentCharCount_ значение indentCharCount
79 Возвращает *this
```

<a id="sym-1899032"></a>

## PrettyWriter::SetFormatOptions

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 85 · function

```
PrettyWriter & PrettyWriter::SetFormatOptions(PrettyFormatOptions options)
```

Границы Ctags · строки 85–88

```
86 Записывает в formatOptions_ значение options
87 Возвращает *this
```

<a id="sym-1899033"></a>

## PrettyWriter::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 95 · function

```
bool PrettyWriter::Null()
```

AST · строки 95–95

```
95 Вызывает PrettyPrefix(kNullType)
95 Возвращает Base::EndValue(Base::WriteNull())
```

<a id="sym-1899034"></a>

## PrettyWriter::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 96 · function

```
bool PrettyWriter::Bool(bool b)
```

AST · строки 96–96

```
96 Вызывает PrettyPrefix(b ? kTrueType : kFalseType)
96 Возвращает Base::EndValue(Base::WriteBool(b))
```

<a id="sym-1899035"></a>

## PrettyWriter::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 97 · function

```
bool PrettyWriter::Int(int i)
```

AST · строки 97–97

```
97 Вызывает PrettyPrefix(kNumberType)
97 Возвращает Base::EndValue(Base::WriteInt(i))
```

<a id="sym-1899036"></a>

## PrettyWriter::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 98 · function

```
bool PrettyWriter::Uint(unsigned u)
```

AST · строки 98–98

```
98 Вызывает PrettyPrefix(kNumberType)
98 Возвращает Base::EndValue(Base::WriteUint(u))
```

<a id="sym-1899037"></a>

## PrettyWriter::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 99 · function

```
bool PrettyWriter::Int64(int64_t i64)
```

AST · строки 99–99

```
99 Вызывает PrettyPrefix(kNumberType)
99 Возвращает Base::EndValue(Base::WriteInt64(i64))
```

<a id="sym-1899038"></a>

## PrettyWriter::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 100 · function

```
bool PrettyWriter::Uint64(uint64_t u64)
```

AST · строки 100–100

```
100 Вызывает PrettyPrefix(kNumberType)
100 Возвращает Base::EndValue(Base::WriteUint64(u64))
```

<a id="sym-1899039"></a>

## PrettyWriter::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 101 · function

```
bool PrettyWriter::Double(double d)
```

AST · строки 101–101

```
101 Вызывает PrettyPrefix(kNumberType)
101 Возвращает Base::EndValue(Base::WriteDouble(d))
```

<a id="sym-1899040"></a>

## PrettyWriter::RawNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 103 · function

```
bool PrettyWriter::RawNumber(const Ch * str,SizeType length,bool copy=false)
```

AST · строки 103–108

```
104 Вызывает RAPIDJSON_ASSERT(str != 0)
105 Операция — (void)copy
106 Вызывает PrettyPrefix(kNumberType)
107 Возвращает Base::EndValue(Base::WriteString(str, length))
```

<a id="sym-1899041"></a>

## PrettyWriter::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 110 · function

```
bool PrettyWriter::String(const Ch * str,SizeType length,bool copy=false)
```

AST · строки 110–115

```
111 Вызывает RAPIDJSON_ASSERT(str != 0)
112 Операция — (void)copy
113 Вызывает PrettyPrefix(kStringType)
114 Возвращает Base::EndValue(Base::WriteString(str, length))
```

<a id="sym-1899042"></a>

## PrettyWriter::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 118 · function

```
bool PrettyWriter::String(const std::basic_string<Ch> & str)
```

AST · строки 118–120

```
119 Возвращает String(str.data(), SizeType(str.size()))
```

<a id="sym-1899043"></a>

## PrettyWriter::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 123 · function

```
bool PrettyWriter::StartObject()
```

AST · строки 123–127

```
124 Вызывает PrettyPrefix(kObjectType)
125 Операция — new (Base::level_stack_.template Push<typename Base::Level>()) typename Base::Level(false)
126 Возвращает Base::WriteStartObject()
```

<a id="sym-1899044"></a>

## PrettyWriter::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 129 · function

```
bool PrettyWriter::Key(const Ch * str,SizeType length,bool copy=false)
```

Возвращает результат String с аргументами str, length, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–129

```
129 Возвращает String(str, length, copy)
```

<a id="sym-1899045"></a>

## PrettyWriter::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 132 · function

```
bool PrettyWriter::Key(const std::basic_string<Ch> & str)
```

AST · строки 132–134

```
133 Возвращает Key(str.data(), SizeType(str.size()))
```

<a id="sym-1899046"></a>

## PrettyWriter::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 137 · function

```
bool PrettyWriter::EndObject(SizeType memberCount=0)
```

AST · строки 137–155

```
138 Операция — (void)memberCount
139 Вызывает RAPIDJSON_ASSERT(Base::level_stack_.GetSize() >= sizeof(typename Base::Level))
140 Вызывает RAPIDJSON_ASSERT(!Base::level_stack_.template Top<typename Base::Level>()->inArray)
141 Вызывает RAPIDJSON_ASSERT(0 == Base::level_stack_.template Top<typename Base::Level>()->valueCount % 2)
143 Объявляет — bool empty = Base::level_stack_.template Pop<typename Base::Level>(1)->valueCount == 0;
145 Если (!empty)
146   Вызывает Base::os_->Put('\n')
147   Вызывает WriteIndent()
149 Объявляет — bool ret = Base::EndValue(Base::WriteEndObject());
150 Операция — (void)ret
151 Вызывает RAPIDJSON_ASSERT(ret == true)
152 Если (Base::level_stack_.Empty())
153   Вызывает Base::Flush()
154 Возвращает true
```

<a id="sym-1899047"></a>

## PrettyWriter::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 157 · function

```
bool PrettyWriter::StartArray()
```

AST · строки 157–161

```
158 Вызывает PrettyPrefix(kArrayType)
159 Операция — new (Base::level_stack_.template Push<typename Base::Level>()) typename Base::Level(true)
160 Возвращает Base::WriteStartArray()
```

<a id="sym-1899048"></a>

## PrettyWriter::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 163 · function

```
bool PrettyWriter::EndArray(SizeType memberCount=0)
```

AST · строки 163–179

```
164 Операция — (void)memberCount
165 Вызывает RAPIDJSON_ASSERT(Base::level_stack_.GetSize() >= sizeof(typename Base::Level))
166 Вызывает RAPIDJSON_ASSERT(Base::level_stack_.template Top<typename Base::Level>()->inArray)
167 Объявляет — bool empty = Base::level_stack_.template Pop<typename Base::Level>(1)->valueCount == 0;
169 Если (!empty && !(formatOptions_ & kFormatSingleLineArray))
170   Вызывает Base::os_->Put('\n')
171   Вызывает WriteIndent()
173 Объявляет — bool ret = Base::EndValue(Base::WriteEndArray());
174 Операция — (void)ret
175 Вызывает RAPIDJSON_ASSERT(ret == true)
176 Если (Base::level_stack_.Empty())
177   Вызывает Base::Flush()
178 Возвращает true
```

<a id="sym-1899049"></a>

## PrettyWriter::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 187 · function

```
bool PrettyWriter::String(const Ch * str)
```

AST · строки 187–187

```
187 Возвращает String(str, internal::StrLen(str))
```

<a id="sym-1899050"></a>

## PrettyWriter::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 188 · function

```
bool PrettyWriter::Key(const Ch * str)
```

AST · строки 188–188

```
188 Возвращает Key(str, internal::StrLen(str))
```

<a id="sym-1899051"></a>

## PrettyWriter::RawValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 201 · function

```
bool PrettyWriter::RawValue(const Ch * json,size_t length,Type type)
```

AST · строки 201–205

```
202 Вызывает RAPIDJSON_ASSERT(json != 0)
203 Вызывает PrettyPrefix(type)
204 Возвращает Base::EndValue(Base::WriteRawValue(json, length))
```

<a id="sym-1899052"></a>

## PrettyWriter::PrettyPrefix

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 208 · function

```
void PrettyWriter::PrettyPrefix(Type type)
```

AST · строки 208–250

```
209 Операция — (void)type
210 Если (Base::level_stack_.GetSize() != 0)
211   Объявляет — typename Base::Level* level = Base::level_stack_.template Top<typename Base::Level>();
213   Если (level->inArray)
214     Если (level->valueCount > 0)
215       Вызывает Base::os_->Put(',')
216       Если (formatOptions_ & kFormatSingleLineArray)
217         Вызывает Base::os_->Put(' ')
220     Если (!(formatOptions_ & kFormatSingleLineArray))
221       Вызывает Base::os_->Put('\n')
222       Вызывает WriteIndent()
225   Иначе
226     Если (level->valueCount > 0)
227       Если (level->valueCount % 2 == 0)
228         Вызывает Base::os_->Put(',')
229         Вызывает Base::os_->Put('\n')
231       Иначе
232         Вызывает Base::os_->Put(':')
233         Вызывает Base::os_->Put(' ')
236     Иначе
237       Вызывает Base::os_->Put('\n')
239     Если (level->valueCount % 2 == 0)
240       Вызывает WriteIndent()
242   Если (!level->inArray && level->valueCount % 2 == 0)
243     Вызывает RAPIDJSON_ASSERT(type == kStringType)
244   Операция — level->valueCount++
246 Иначе
247   Вызывает RAPIDJSON_ASSERT(!Base::hasRoot_)
248   Записывает в Base::hasRoot_ значение true
```

<a id="sym-1899053"></a>

## PrettyWriter::WriteIndent

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 252 · function

```
void PrettyWriter::WriteIndent()
```

AST · строки 252–255

```
253 Объявляет — size_t count = (Base::level_stack_.GetSize() / sizeof(typename Base::Level)) * indentCharCount_;
254 Вызывает PutN(*Base::os_, static_cast<typename OutputStream::Ch>(indentChar_), count)
```

<a id="sym-1899054"></a>

## PrettyWriter::PrettyWriter

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 263 · prototype

```
PrettyWriter::PrettyWriter(const PrettyWriter &)
```

Комментарий исходника

```
Prohibit copy constructor & assignment operator.
```

<a id="sym-1899055"></a>

## PrettyWriter::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/prettywriter.h, строка 264 · prototype

```
PrettyWriter & PrettyWriter::operator =(const PrettyWriter &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899056"></a>

## BaseReaderHandler::Default

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 203 · function

```
bool BaseReaderHandler::Default()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 203–203

```
203 Возвращает true
```

<a id="sym-1899057"></a>

## BaseReaderHandler::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 204 · function

```
bool BaseReaderHandler::Null()
```

AST · строки 204–204

```
204 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899058"></a>

## BaseReaderHandler::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 205 · function

```
bool BaseReaderHandler::Bool(bool)
```

AST · строки 205–205

```
205 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899059"></a>

## BaseReaderHandler::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 206 · function

```
bool BaseReaderHandler::Int(int)
```

AST · строки 206–206

```
206 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899060"></a>

## BaseReaderHandler::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 207 · function

```
bool BaseReaderHandler::Uint(unsigned)
```

AST · строки 207–207

```
207 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899061"></a>

## BaseReaderHandler::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 208 · function

```
bool BaseReaderHandler::Int64(int64_t)
```

AST · строки 208–208

```
208 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899062"></a>

## BaseReaderHandler::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 209 · function

```
bool BaseReaderHandler::Uint64(uint64_t)
```

AST · строки 209–209

```
209 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899063"></a>

## BaseReaderHandler::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 210 · function

```
bool BaseReaderHandler::Double(double)
```

AST · строки 210–210

```
210 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899064"></a>

## BaseReaderHandler::RawNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 212 · function

```
bool BaseReaderHandler::RawNumber(const Ch * str,SizeType len,bool copy)
```

AST · строки 212–212

```
212 Возвращает static_cast<Override&>(*this).String(str, len, copy)
```

<a id="sym-1899065"></a>

## BaseReaderHandler::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 213 · function

```
bool BaseReaderHandler::String(const Ch *,SizeType,bool)
```

AST · строки 213–213

```
213 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899066"></a>

## BaseReaderHandler::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 214 · function

```
bool BaseReaderHandler::StartObject()
```

AST · строки 214–214

```
214 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899067"></a>

## BaseReaderHandler::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 215 · function

```
bool BaseReaderHandler::Key(const Ch * str,SizeType len,bool copy)
```

AST · строки 215–215

```
215 Возвращает static_cast<Override&>(*this).String(str, len, copy)
```

<a id="sym-1899068"></a>

## BaseReaderHandler::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 216 · function

```
bool BaseReaderHandler::EndObject(SizeType)
```

AST · строки 216–216

```
216 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899069"></a>

## BaseReaderHandler::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 217 · function

```
bool BaseReaderHandler::StartArray()
```

AST · строки 217–217

```
217 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899070"></a>

## BaseReaderHandler::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 218 · function

```
bool BaseReaderHandler::EndArray(SizeType)
```

AST · строки 218–218

```
218 Возвращает static_cast<Override&>(*this).Default()
```

<a id="sym-1899071"></a>

## internal::StreamLocalCopy::StreamLocalCopy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 233 · function

```
internal::StreamLocalCopy::StreamLocalCopy(Stream & original)
```

AST · строки 233–233

```
233 Инициализирует — : s(original), original_(original)
233 Пустое тело функции.
```

<a id="sym-1899072"></a>

## internal::StreamLocalCopy::~StreamLocalCopy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 234 · function

```
internal::StreamLocalCopy::~StreamLocalCopy()
```

Выполняет присваивание original_ из s. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–234

```
234 Записывает в original_ значение s
```

<a id="sym-1899073"></a>

## internal::StreamLocalCopy::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 239 · prototype

```
StreamLocalCopy & internal::StreamLocalCopy::operator =(const StreamLocalCopy &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899074"></a>

## internal::StreamLocalCopy::StreamLocalCopy

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 248 · function

```
internal::StreamLocalCopy::StreamLocalCopy(Stream & original)
```

AST · строки 248–248

```
248 Инициализирует — : s(original)
248 Пустое тело функции.
```

<a id="sym-1899075"></a>

## internal::StreamLocalCopy::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 253 · prototype

```
StreamLocalCopy & internal::StreamLocalCopy::operator =(const StreamLocalCopy &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899076"></a>

## SkipWhitespace

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 266 · function

```
void SkipWhitespace(InputStream & is)
```

AST · строки 266–273

```
267 Объявляет — internal::StreamLocalCopy<InputStream> copy(is);
268 Операция — InputStream& s(copy.s)
270 Объявляет — typename InputStream::Ch c;
271 Цикл с условием — while ((c = s.Peek()) == ' ' || c == '\n' || c == '\r' || c == '\t')
272   Вызывает s.Take()
```

<a id="sym-1899077"></a>

## SkipWhitespace

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 275 · function

```
const char * SkipWhitespace(const char * p,const char * end)
```

AST · строки 275–279

```
276 Цикл с условием — while (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
277   Операция — ++p
278 Возвращает p
```

<a id="sym-1899078"></a>

## SkipWhitespace_SIMD

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 283 · function

```
const char * SkipWhitespace_SIMD(const char * p)
```

AST · строки 283–308

```
285 Если (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
286   Операция — ++p
287 Иначе
288   Возвращает p
291 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
292 Цикл с условием — while (p != nextAligned)
293   Если (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
294     Операция — ++p
295   Иначе
296     Возвращает p
299 Объявляет — static const char whitespace[16] = " \n\r\t";
300 Объявляет — const __m128i w = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespace[0]));
302 Цикл — for (;; p += 16)
303   Объявляет — const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
304   Объявляет — const int r = _mm_cmpistri(w, s, _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY | _SIDD_LEAST_SIGNIFICANT | _SIDD_NEGATIVE_POLARITY);
305   Если (r != 16)
306     Возвращает p + r
```

<a id="sym-1899079"></a>

## SkipWhitespace_SIMD

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 310 · function

```
const char * SkipWhitespace_SIMD(const char * p,const char * end)
```

AST · строки 310–329

```
312 Если (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
313   Операция — ++p
314 Иначе
315   Возвращает p
318 Объявляет — static const char whitespace[16] = " \n\r\t";
319 Объявляет — const __m128i w = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespace[0]));
321 Цикл — for (; p <= end - 16; p += 16)
322   Объявляет — const __m128i s = _mm_loadu_si128(reinterpret_cast<const __m128i *>(p));
323   Объявляет — const int r = _mm_cmpistri(w, s, _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY | _SIDD_LEAST_SIGNIFICANT | _SIDD_NEGATIVE_POLARITY);
324   Если (r != 16)
325     Возвращает p + r
328 Возвращает SkipWhitespace(p, end)
```

<a id="sym-1899080"></a>

## SkipWhitespace_SIMD

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 334 · function

```
const char * SkipWhitespace_SIMD(const char * p)
```

AST · строки 334–376

```
336 Если (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
337   Операция — ++p
338 Иначе
339   Возвращает p
342 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
343 Цикл с условием — while (p != nextAligned)
344   Если (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
345     Операция — ++p
346   Иначе
347     Возвращает p
350 Операция — #define C16(c) { c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c }
351 Объявляет — static const char whitespaces[4][16] = { C16(' '), C16('\n'), C16('\r'), C16('\t') };
352 Операция — #undef C16
354 Объявляет — const __m128i w0 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[0][0]));
355 Объявляет — const __m128i w1 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[1][0]));
356 Объявляет — const __m128i w2 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[2][0]));
357 Объявляет — const __m128i w3 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[3][0]));
359 Цикл — for (;; p += 16)
360   Объявляет — const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
361   Объявляет — __m128i x = _mm_cmpeq_epi8(s, w0);
362   Записывает в x значение _mm_or_si128(x, _mm_cmpeq_epi8(s, w1))
363   Записывает в x значение _mm_or_si128(x, _mm_cmpeq_epi8(s, w2))
364   Записывает в x значение _mm_or_si128(x, _mm_cmpeq_epi8(s, w3))
365   Объявляет — unsigned short r = static_cast<unsigned short>(~_mm_movemask_epi8(x));
366   Если (r != 0)
367     Ветка препроцессора — #ifdef _MSC_VER // Find the index of first non-whitespace
368       Объявляет — unsigned long offset;
369       Вызывает _BitScanForward(&offset, r)
370       Возвращает p + offset
371       Ветка препроцессора — #else
372         Возвращает p + __builtin_ffs(r) - 1
```

<a id="sym-1899081"></a>

## SkipWhitespace_SIMD

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 378 · function

```
const char * SkipWhitespace_SIMD(const char * p,const char * end)
```

AST · строки 378–414

```
380 Если (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
381   Операция — ++p
382 Иначе
383   Возвращает p
386 Операция — #define C16(c) { c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c }
387 Объявляет — static const char whitespaces[4][16] = { C16(' '), C16('\n'), C16('\r'), C16('\t') };
388 Операция — #undef C16
390 Объявляет — const __m128i w0 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[0][0]));
391 Объявляет — const __m128i w1 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[1][0]));
392 Объявляет — const __m128i w2 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[2][0]));
393 Объявляет — const __m128i w3 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[3][0]));
395 Цикл — for (; p <= end - 16; p += 16)
396   Объявляет — const __m128i s = _mm_loadu_si128(reinterpret_cast<const __m128i *>(p));
397   Объявляет — __m128i x = _mm_cmpeq_epi8(s, w0);
398   Записывает в x значение _mm_or_si128(x, _mm_cmpeq_epi8(s, w1))
399   Записывает в x значение _mm_or_si128(x, _mm_cmpeq_epi8(s, w2))
400   Записывает в x значение _mm_or_si128(x, _mm_cmpeq_epi8(s, w3))
401   Объявляет — unsigned short r = static_cast<unsigned short>(~_mm_movemask_epi8(x));
402   Если (r != 0)
403     Ветка препроцессора — #ifdef _MSC_VER // Find the index of first non-whitespace
404       Объявляет — unsigned long offset;
405       Вызывает _BitScanForward(&offset, r)
406       Возвращает p + offset
407       Ветка препроцессора — #else
408         Возвращает p + __builtin_ffs(r) - 1
413 Возвращает SkipWhitespace(p, end)
```

<a id="sym-1899082"></a>

## SkipWhitespace_SIMD

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 419 · function

```
const char * SkipWhitespace_SIMD(const char * p)
```

AST · строки 419–461

```
421 Если (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
422   Операция — ++p
423 Иначе
424   Возвращает p
427 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
428 Цикл с условием — while (p != nextAligned)
429   Если (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
430     Операция — ++p
431   Иначе
432     Возвращает p
434 Объявляет — const uint8x16_t w0 = vmovq_n_u8(' ');
435 Объявляет — const uint8x16_t w1 = vmovq_n_u8('\n');
436 Объявляет — const uint8x16_t w2 = vmovq_n_u8('\r');
437 Объявляет — const uint8x16_t w3 = vmovq_n_u8('\t');
439 Цикл — for (;; p += 16)
440   Объявляет — const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
441   Объявляет — uint8x16_t x = vceqq_u8(s, w0);
442   Записывает в x значение vorrq_u8(x, vceqq_u8(s, w1))
443   Записывает в x значение vorrq_u8(x, vceqq_u8(s, w2))
444   Записывает в x значение vorrq_u8(x, vceqq_u8(s, w3))
446   Записывает в x значение vmvnq_u8(x)
447   Записывает в x значение vrev64q_u8(x)
448   Объявляет — uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);
449   Объявляет — uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);
451   Если (low == 0)
452     Если (high != 0)
453       Объявляет — uint32_t lz = internal::clzll(high);
454       Возвращает p + 8 + (lz >> 3)
456   Иначе
457     Объявляет — uint32_t lz = internal::clzll(low);
458     Возвращает p + (lz >> 3)
```

<a id="sym-1899083"></a>

## SkipWhitespace_SIMD

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 463 · function

```
const char * SkipWhitespace_SIMD(const char * p,const char * end)
```

AST · строки 463–499

```
465 Если (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
466   Операция — ++p
467 Иначе
468   Возвращает p
470 Объявляет — const uint8x16_t w0 = vmovq_n_u8(' ');
471 Объявляет — const uint8x16_t w1 = vmovq_n_u8('\n');
472 Объявляет — const uint8x16_t w2 = vmovq_n_u8('\r');
473 Объявляет — const uint8x16_t w3 = vmovq_n_u8('\t');
475 Цикл — for (; p <= end - 16; p += 16)
476   Объявляет — const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
477   Объявляет — uint8x16_t x = vceqq_u8(s, w0);
478   Записывает в x значение vorrq_u8(x, vceqq_u8(s, w1))
479   Записывает в x значение vorrq_u8(x, vceqq_u8(s, w2))
480   Записывает в x значение vorrq_u8(x, vceqq_u8(s, w3))
482   Записывает в x значение vmvnq_u8(x)
483   Записывает в x значение vrev64q_u8(x)
484   Объявляет — uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);
485   Объявляет — uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);
487   Если (low == 0)
488     Если (high != 0)
489       Объявляет — uint32_t lz = internal::clzll(high);
490       Возвращает p + 8 + (lz >> 3)
492   Иначе
493     Объявляет — uint32_t lz = internal::clzll(low);
494     Возвращает p + (lz >> 3)
498 Возвращает SkipWhitespace(p, end)
```

<a id="sym-1899084"></a>

## SkipWhitespace

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 505 · function

```
void SkipWhitespace(InsituStringStream & is)
```

AST · строки 505–507

```
506 Записывает в is.src_ значение const_cast<char*>(SkipWhitespace_SIMD(is.src_))
```

<a id="sym-1899085"></a>

## SkipWhitespace

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 510 · function

```
void SkipWhitespace(StringStream & is)
```

AST · строки 510–512

```
511 Записывает в is.src_ значение SkipWhitespace_SIMD(is.src_)
```

<a id="sym-1899086"></a>

## SkipWhitespace

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 514 · function

```
void SkipWhitespace(EncodedInputStream<UTF8<>,MemoryStream> & is)
```

AST · строки 514–516

```
515 Записывает в is.is_.src_ значение SkipWhitespace_SIMD(is.is_.src_, is.is_.end_)
```

<a id="sym-1899087"></a>

## GenericReader::GenericReader

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 547 · function

```
GenericReader::GenericReader(StackAllocator * stackAllocator=0,size_t stackCapacity=kDefaultStackCapacity)
```

AST · строки 547–548

```
547 Инициализирует — : stack_(stackAllocator, stackCapacity), parseResult_(), state_(IterativeParsingStartState)
548 Пустое тело функции.
```

<a id="sym-1899088"></a>

## GenericReader::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 559 · function

```
ParseResult GenericReader::Parse(InputStream & is,Handler & handler)
```

AST · строки 559–590

```
560 Если (parseFlags & kParseIterativeFlag)
561   Возвращает IterativeParse<parseFlags>(is, handler)
563 Вызывает parseResult_.Clear()
565 Объявляет — ClearStackOnExit scope(*this);
567 Вызывает SkipWhitespaceAndComments<parseFlags>(is)
568 Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
570 Если (RAPIDJSON_UNLIKELY(is.Peek() == '\0'))
571   Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorDocumentEmpty, is.Tell())
572   Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
574 Иначе
575   Вызывает ParseValue<parseFlags>(is, handler)
576   Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
578   Если (!(parseFlags & kParseStopWhenDoneFlag))
579     Вызывает SkipWhitespaceAndComments<parseFlags>(is)
580     Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
582     Если (RAPIDJSON_UNLIKELY(is.Peek() != '\0'))
583       Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorDocumentRootNotSingular, is.Tell())
584       Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
589 Возвращает parseResult_
```

<a id="sym-1899089"></a>

## GenericReader::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 600 · function

```
ParseResult GenericReader::Parse(InputStream & is,Handler & handler)
```

AST · строки 600–602

```
601 Возвращает Parse<kParseDefaultFlags>(is, handler)
```

<a id="sym-1899090"></a>

## GenericReader::IterativeParseInit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 607 · function

```
void GenericReader::IterativeParseInit()
```

AST · строки 607–610

```
608 Вызывает parseResult_.Clear()
609 Записывает в state_ значение IterativeParsingStartState
```

<a id="sym-1899091"></a>

## GenericReader::IterativeParseNext

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 620 · function

```
bool GenericReader::IterativeParseNext(InputStream & is,Handler & handler)
```

AST · строки 620–672

```
621 Цикл с условием — while (RAPIDJSON_LIKELY(is.Peek() != '\0'))
622   Вызывает SkipWhitespaceAndComments<parseFlags>(is)
624   Объявляет — Token t = Tokenize(is.Peek());
625   Объявляет — IterativeParsingState n = Predict(state_, t);
626   Объявляет — IterativeParsingState d = Transit<parseFlags>(state_, t, n, is, handler);
629   Если (RAPIDJSON_UNLIKELY(IsIterativeParsingCompleteState(d)))
631     Если (d == IterativeParsingErrorState)
632       Вызывает HandleError(state_, is)
633       Возвращает false
637     Вызывает RAPIDJSON_ASSERT(d == IterativeParsingFinishState)
638     Записывает в state_ значение d
641     Если (!(parseFlags & kParseStopWhenDoneFlag))
643       Вызывает SkipWhitespaceAndComments<parseFlags>(is)
644       Если (is.Peek() != '\0')
646         Вызывает HandleError(state_, is)
647         Возвращает false
652     Возвращает true
656   Записывает в state_ значение d
659   Если (!IsIterativeParsingDelimiterState(n))
660     Возвращает true
664 Вызывает stack_.Clear()
666 Если (state_ != IterativeParsingFinishState)
667   Вызывает HandleError(state_, is)
668   Возвращает false
671 Возвращает true
```

<a id="sym-1899092"></a>

## GenericReader::IterativeParseComplete

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 677 · function

```
RAPIDJSON_FORCEINLINE bool GenericReader::IterativeParseComplete() const
```

Возвращает результат IsIterativeParsingCompleteState с аргументами state_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–679

```
678 Возвращает IsIterativeParsingCompleteState(state_)
```

<a id="sym-1899093"></a>

## GenericReader::HasParseError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 682 · function

```
bool GenericReader::HasParseError() const
```

Возвращает результат parseResult_.IsError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–682

```
682 Возвращает parseResult_.IsError()
```

<a id="sym-1899094"></a>

## GenericReader::GetParseErrorCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 685 · function

```
ParseErrorCode GenericReader::GetParseErrorCode() const
```

Возвращает результат parseResult_.Code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–685

```
685 Возвращает parseResult_.Code()
```

<a id="sym-1899095"></a>

## GenericReader::GetErrorOffset

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 688 · function

```
size_t GenericReader::GetErrorOffset() const
```

Возвращает результат parseResult_.Offset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–688

```
688 Возвращает parseResult_.Offset()
```

<a id="sym-1899096"></a>

## GenericReader::SetParseError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 691 · function

```
void GenericReader::SetParseError(ParseErrorCode code,size_t offset)
```

Передаёт управление parseResult_.Set с аргументами code, offset. Сам вызов записан как отдельная инструкция.

AST · строки 691–691

```
691 Вызывает parseResult_.Set(code, offset)
```

<a id="sym-1899097"></a>

## GenericReader::GenericReader

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 695 · prototype

```
GenericReader::GenericReader(const GenericReader &)
```

Комментарий исходника

```
Prohibit copy constructor & assignment operator.
```

<a id="sym-1899098"></a>

## GenericReader::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 696 · prototype

```
GenericReader & GenericReader::operator =(const GenericReader &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899099"></a>

## GenericReader::ClearStack

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 698 · function

```
void GenericReader::ClearStack()
```

Передаёт управление stack_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 698–698

```
698 Вызывает stack_.Clear()
```

<a id="sym-1899100"></a>

## GenericReader::ClearStackOnExit::ClearStackOnExit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 702 · function

```
GenericReader::ClearStackOnExit::ClearStackOnExit(GenericReader & r)
```

AST · строки 702–702

```
702 Инициализирует — : r_(r)
702 Пустое тело функции.
```

<a id="sym-1899101"></a>

## GenericReader::ClearStackOnExit::~ClearStackOnExit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 703 · function

```
GenericReader::ClearStackOnExit::~ClearStackOnExit()
```

Передаёт управление r_.ClearStack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–703

```
703 Вызывает r_.ClearStack()
```

<a id="sym-1899102"></a>

## GenericReader::ClearStackOnExit::ClearStackOnExit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 706 · prototype

```
GenericReader::ClearStackOnExit::ClearStackOnExit(const ClearStackOnExit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899103"></a>

## GenericReader::ClearStackOnExit::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 707 · prototype

```
ClearStackOnExit & GenericReader::ClearStackOnExit::operator =(const ClearStackOnExit &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899104"></a>

## GenericReader::SkipWhitespaceAndComments

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 711 · function

```
void GenericReader::SkipWhitespaceAndComments(InputStream & is)
```

AST · строки 711–736

```
712 Вызывает SkipWhitespace(is)
714 Если (parseFlags & kParseCommentsFlag)
715   Цикл с условием — while (RAPIDJSON_UNLIKELY(Consume(is, '/')))
716     Если (Consume(is, '*'))
717       Цикл с условием — while (true)
718         Если (RAPIDJSON_UNLIKELY(is.Peek() == '\0'))
719           Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorUnspecificSyntaxError, is.Tell())
720         Иначе
720           Если (Consume(is, '*'))
721             Если (Consume(is, '/'))
722               Выходит из ближайшего цикла или switch — break;
724           Иначе
725             Вызывает is.Take()
728     Иначе
728       Если (RAPIDJSON_LIKELY(Consume(is, '/')))
729         Цикл с условием — while (is.Peek() != '\0' && is.Take() != '\n')
730       Иначе
731         Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorUnspecificSyntaxError, is.Tell())
733     Вызывает SkipWhitespace(is)
```

<a id="sym-1899105"></a>

## GenericReader::ParseObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 740 · function

```
void GenericReader::ParseObject(InputStream & is,Handler & handler)
```

AST · строки 740–804

```
741 Вызывает RAPIDJSON_ASSERT(is.Peek() == '{')
742 Вызывает is.Take()
744 Если (RAPIDJSON_UNLIKELY(!handler.StartObject()))
745   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
747 Вызывает SkipWhitespaceAndComments<parseFlags>(is)
748 Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
750 Если (Consume(is, '}'))
751   Если (RAPIDJSON_UNLIKELY(!handler.EndObject(0)))
752     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
753   Завершает вызов без значения
756 Цикл — for (SizeType memberCount = 0;;)
757   Если (RAPIDJSON_UNLIKELY(is.Peek() != '"'))
758     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissName, is.Tell())
760   Вызывает ParseString<parseFlags>(is, handler, true)
761   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
763   Вызывает SkipWhitespaceAndComments<parseFlags>(is)
764   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
766   Если (RAPIDJSON_UNLIKELY(!Consume(is, ':')))
767     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissColon, is.Tell())
769   Вызывает SkipWhitespaceAndComments<parseFlags>(is)
770   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
772   Вызывает ParseValue<parseFlags>(is, handler)
773   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
775   Вызывает SkipWhitespaceAndComments<parseFlags>(is)
776   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
778   Операция — ++memberCount
780   Выбор ветви — switch (is.Peek())
781     Ветка ','
782       Вызывает is.Take()
783       Вызывает SkipWhitespaceAndComments<parseFlags>(is)
784       Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
785       Выходит из ближайшего цикла или switch — break;
786     Ветка '}'
787       Вызывает is.Take()
788       Если (RAPIDJSON_UNLIKELY(!handler.EndObject(memberCount)))
789         Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
790       Завершает вызов без значения
791     Ветка default
792       Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissCommaOrCurlyBracket, is.Tell())
792       Выходит из ближайшего цикла или switch — break;
795   Если (parseFlags & kParseTrailingCommasFlag)
796     Если (is.Peek() == '}')
797       Если (RAPIDJSON_UNLIKELY(!handler.EndObject(memberCount)))
798         Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
799       Вызывает is.Take()
800       Завершает вызов без значения
```

<a id="sym-1899106"></a>

## GenericReader::ParseArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 808 · function

```
void GenericReader::ParseArray(InputStream & is,Handler & handler)
```

AST · строки 808–853

```
809 Вызывает RAPIDJSON_ASSERT(is.Peek() == '[')
810 Вызывает is.Take()
812 Если (RAPIDJSON_UNLIKELY(!handler.StartArray()))
813   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
815 Вызывает SkipWhitespaceAndComments<parseFlags>(is)
816 Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
818 Если (Consume(is, ']'))
819   Если (RAPIDJSON_UNLIKELY(!handler.EndArray(0)))
820     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
821   Завершает вызов без значения
824 Цикл — for (SizeType elementCount = 0;;)
825   Вызывает ParseValue<parseFlags>(is, handler)
826   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
828   Операция — ++elementCount
829   Вызывает SkipWhitespaceAndComments<parseFlags>(is)
830   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
832   Если (Consume(is, ','))
833     Вызывает SkipWhitespaceAndComments<parseFlags>(is)
834     Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
836   Иначе
836     Если (Consume(is, ']'))
837       Если (RAPIDJSON_UNLIKELY(!handler.EndArray(elementCount)))
838         Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
839       Завершает вызов без значения
841     Иначе
842       Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorArrayMissCommaOrSquareBracket, is.Tell())
844   Если (parseFlags & kParseTrailingCommasFlag)
845     Если (is.Peek() == ']')
846       Если (RAPIDJSON_UNLIKELY(!handler.EndArray(elementCount)))
847         Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
848       Вызывает is.Take()
849       Завершает вызов без значения
```

<a id="sym-1899107"></a>

## GenericReader::ParseNull

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 856 · function

```
void GenericReader::ParseNull(InputStream & is,Handler & handler)
```

AST · строки 856–866

```
857 Вызывает RAPIDJSON_ASSERT(is.Peek() == 'n')
858 Вызывает is.Take()
860 Если (RAPIDJSON_LIKELY(Consume(is, 'u') && Consume(is, 'l') && Consume(is, 'l')))
861   Если (RAPIDJSON_UNLIKELY(!handler.Null()))
862     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
864 Иначе
865   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell())
```

<a id="sym-1899108"></a>

## GenericReader::ParseTrue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 869 · function

```
void GenericReader::ParseTrue(InputStream & is,Handler & handler)
```

AST · строки 869–879

```
870 Вызывает RAPIDJSON_ASSERT(is.Peek() == 't')
871 Вызывает is.Take()
873 Если (RAPIDJSON_LIKELY(Consume(is, 'r') && Consume(is, 'u') && Consume(is, 'e')))
874   Если (RAPIDJSON_UNLIKELY(!handler.Bool(true)))
875     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
877 Иначе
878   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell())
```

<a id="sym-1899109"></a>

## GenericReader::ParseFalse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 882 · function

```
void GenericReader::ParseFalse(InputStream & is,Handler & handler)
```

AST · строки 882–892

```
883 Вызывает RAPIDJSON_ASSERT(is.Peek() == 'f')
884 Вызывает is.Take()
886 Если (RAPIDJSON_LIKELY(Consume(is, 'a') && Consume(is, 'l') && Consume(is, 's') && Consume(is, 'e')))
887   Если (RAPIDJSON_UNLIKELY(!handler.Bool(false)))
888     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell())
890 Иначе
891   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell())
```

<a id="sym-1899110"></a>

## GenericReader::Consume

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 895 · function

```
RAPIDJSON_FORCEINLINE bool GenericReader::Consume(InputStream & is,typename InputStream::Ch expect)
```

AST · строки 895–902

```
896 Если (RAPIDJSON_LIKELY(is.Peek() == expect))
897   Вызывает is.Take()
898   Возвращает true
900 Иначе
901   Возвращает false
```

<a id="sym-1899111"></a>

## GenericReader::ParseHex4

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 906 · function

```
unsigned GenericReader::ParseHex4(InputStream & is,size_t escapeOffset)
```

AST · строки 906–925

```
907 Объявляет — unsigned codepoint = 0;
908 Цикл — for (int i = 0; i < 4; i++)
909   Объявляет — Ch c = is.Peek();
910   Обновляет codepoint операцией <<= с 4
911   Обновляет codepoint операцией += с static_cast<unsigned>(c)
912   Если (c >= '0' && c <= '9')
913     Обновляет codepoint операцией -= с '0'
914   Иначе
914     Если (c >= 'A' && c <= 'F')
915       Обновляет codepoint операцией -= с 'A' - 10
916     Иначе
916       Если (c >= 'a' && c <= 'f')
917         Обновляет codepoint операцией -= с 'a' - 10
918       Иначе
919         Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorStringUnicodeEscapeInvalidHex, escapeOffset)
920         Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(0)
922   Вызывает is.Take()
924 Возвращает codepoint
```

<a id="sym-1899112"></a>

## GenericReader::StackStream::StackStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 932 · function

```
GenericReader::StackStream::StackStream(internal::Stack<StackAllocator> & stack)
```

AST · строки 932–932

```
932 Инициализирует — : stack_(stack), length_(0)
932 Пустое тело функции.
```

<a id="sym-1899113"></a>

## GenericReader::StackStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 933 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::StackStream::Put(Ch c)
```

AST · строки 933–936

```
934 Записывает в *stack_.template Push<Ch>() значение c
935 Операция — ++length_
```

<a id="sym-1899114"></a>

## GenericReader::StackStream::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 938 · function

```
RAPIDJSON_FORCEINLINE void * GenericReader::StackStream::Push(SizeType count)
```

AST · строки 938–941

```
939 Обновляет length_ операцией += с count
940 Возвращает stack_.template Push<Ch>(count)
```

<a id="sym-1899115"></a>

## GenericReader::StackStream::Length

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 943 · function

```
size_t GenericReader::StackStream::Length() const
```

AST · строки 943–943

```
943 Возвращает length_
```

<a id="sym-1899116"></a>

## GenericReader::StackStream::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 945 · function

```
Ch * GenericReader::StackStream::Pop()
```

AST · строки 945–947

```
946 Возвращает stack_.template Pop<Ch>(length_)
```

<a id="sym-1899117"></a>

## GenericReader::StackStream::StackStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 950 · prototype

```
GenericReader::StackStream::StackStream(const StackStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899118"></a>

## GenericReader::StackStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 951 · prototype

```
StackStream & GenericReader::StackStream::operator =(const StackStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899119"></a>

## GenericReader::ParseString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 959 · function

```
void GenericReader::ParseString(InputStream & is,Handler & handler,bool isKey=false)
```

AST · строки 959–986

```
960 Объявляет — internal::StreamLocalCopy<InputStream> copy(is);
961 Операция — InputStream& s(copy.s)
963 Вызывает RAPIDJSON_ASSERT(s.Peek() == '\"')
964 Вызывает s.Take()
966 Объявляет — bool success = false;
967 Если (parseFlags & kParseInsituFlag)
968   Объявляет — typename InputStream::Ch *head = s.PutBegin();
969   Вызывает ParseStringToStream<parseFlags, SourceEncoding, SourceEncoding>(s, s)
970   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
971   Объявляет — size_t length = s.PutEnd(head) - 1;
972   Вызывает RAPIDJSON_ASSERT(length <= 0xFFFFFFFF)
973   Объявляет — const typename TargetEncoding::Ch* const str = reinterpret_cast<typename TargetEncoding::Ch*>(head);
974   Записывает в success значение (isKey ? handler.Key(str, SizeType(length), false) : handler.String(str, SizeType(length), false))
976 Иначе
977   Объявляет — StackStream<typename TargetEncoding::Ch> stackStream(stack_);
978   Вызывает ParseStringToStream<parseFlags, SourceEncoding, TargetEncoding>(s, stackStream)
979   Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
980   Объявляет — SizeType length = static_cast<SizeType>(stackStream.Length()) - 1;
981   Объявляет — const typename TargetEncoding::Ch* const str = stackStream.Pop();
982   Записывает в success значение (isKey ? handler.Key(str, length, true) : handler.String(str, length, true))
984 Если (RAPIDJSON_UNLIKELY(!success))
985   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, s.Tell())
```

<a id="sym-1899120"></a>

## GenericReader::ParseStringToStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 991 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::ParseStringToStream(InputStream & is,OutputStream & os)
```

AST · строки 991–1068

```
993 Операция — #define Z16 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
994 Объявляет — static const char escape[256] = { Z16, Z16, 0, 0,'\"', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, '/', Z16, Z16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,'\\', 0, 0, 0, 0, 0,'\b', 0, 0, 0,'\f', 0, 0, 0, 0, 0, 0, 0,'\n', 0, 0, 0,'\r', 0,'\t', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16 };
1001 Операция — #undef Z16
1004 Цикл — for (;;)
1006   Если (!(parseFlags & kParseValidateEncodingFlag))
1007     Вызывает ScanCopyUnescapedString(is, os)
1009   Объявляет — Ch c = is.Peek();
1010   Если (RAPIDJSON_UNLIKELY(c == '\\'))
1011     Объявляет — size_t escapeOffset = is.Tell();
1012     Вызывает is.Take()
1013     Объявляет — Ch e = is.Peek();
1014     Если ((sizeof(Ch) == 1 || unsigned(e) < 256) && RAPIDJSON_LIKELY(escape[static_cast<unsigned char>(e)]))
1015       Вызывает is.Take()
1016       Вызывает os.Put(static_cast<typename TEncoding::Ch>(escape[static_cast<unsigned char>(e)]))
1018     Иначе
1018       Если ((parseFlags & kParseEscapedApostropheFlag) && RAPIDJSON_LIKELY(e == '\''))
1019         Вызывает is.Take()
1020         Вызывает os.Put('\'')
1022       Иначе
1022         Если (RAPIDJSON_LIKELY(e == 'u'))
1023           Вызывает is.Take()
1024           Объявляет — unsigned codepoint = ParseHex4(is, escapeOffset);
1025           Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
1026           Если (RAPIDJSON_UNLIKELY(codepoint >= 0xD800 && codepoint <= 0xDFFF))
1028             Если (RAPIDJSON_LIKELY(codepoint <= 0xDBFF))
1030               Если (RAPIDJSON_UNLIKELY(!Consume(is, '\\') || !Consume(is, 'u')))
1031                 Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringUnicodeSurrogateInvalid, escapeOffset)
1032               Объявляет — unsigned codepoint2 = ParseHex4(is, escapeOffset);
1033               Операция — RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID
1034               Если (RAPIDJSON_UNLIKELY(codepoint2 < 0xDC00 || codepoint2 > 0xDFFF))
1035                 Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringUnicodeSurrogateInvalid, escapeOffset)
1036               Записывает в codepoint значение (((codepoint - 0xD800) << 10) | (codepoint2 - 0xDC00)) + 0x10000
1039             Иначе
1041               Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringUnicodeSurrogateInvalid, escapeOffset)
1044           Вызывает TEncoding::Encode(os, codepoint)
1046         Иначе
1047           Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringEscapeInvalid, escapeOffset)
1049   Иначе
1049     Если (RAPIDJSON_UNLIKELY(c == '"'))
1050       Вызывает is.Take()
1051       Вызывает os.Put('\0')
1052       Завершает вызов без значения
1054     Иначе
1054       Если (RAPIDJSON_UNLIKELY(static_cast<unsigned>(c) < 0x20))
1055         Если (c == '\0')
1056           Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringMissQuotationMark, is.Tell())
1057         Иначе
1058           Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringInvalidEncoding, is.Tell())
1060       Иначе
1061         Объявляет — size_t offset = is.Tell();
1062         Если (RAPIDJSON_UNLIKELY((parseFlags & kParseValidateEncodingFlag ? !Transcoder<SEncoding, TEncoding>::Validate(is, os) : !Transcoder<SEncoding, TEncoding>::Transcode(is, os))))
1065           Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorStringInvalidEncoding, offset)
```

<a id="sym-1899121"></a>

## GenericReader::ScanCopyUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1071 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::ScanCopyUnescapedString(InputStream &,OutputStream &)
```

AST · строки 1071–1073

```
1071 Пустое тело функции.
```

<a id="sym-1899122"></a>

## GenericReader::ScanCopyUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1077 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::ScanCopyUnescapedString(StringStream & is,StackStream<char> & os)
```

AST · строки 1077–1127

```
1078 Объявляет — const char* p = is.src_;
1081 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
1082 Цикл с условием — while (p != nextAligned)
1083   Если (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20))
1084     Записывает в is.src_ значение p
1085     Завершает вызов без значения
1087   Иначе
1088     Вызывает os.Put(*p++)
1091 Объявляет — static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
1092 Объявляет — static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
1093 Объявляет — static const char space[16] = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
1094 Объявляет — const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
1095 Объявляет — const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
1096 Объявляет — const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
1098 Цикл — for (;; p += 16)
1099   Объявляет — const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
1100   Объявляет — const __m128i t1 = _mm_cmpeq_epi8(s, dq);
1101   Объявляет — const __m128i t2 = _mm_cmpeq_epi8(s, bs);
1102   Объявляет — const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp);
1103   Объявляет — const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
1104   Объявляет — unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
1105   Если (RAPIDJSON_UNLIKELY(r != 0))
1106     Объявляет — SizeType length;
1107     Ветка препроцессора — #ifdef _MSC_VER // Find the index of first escaped
1108       Объявляет — unsigned long offset;
1109       Вызывает _BitScanForward(&offset, r)
1110       Записывает в length значение offset
1111       Ветка препроцессора — #else
1112         Записывает в length значение static_cast<SizeType>(__builtin_ffs(r) - 1)
1114     Если (length != 0)
1115       Объявляет — char* q = reinterpret_cast<char*>(os.Push(length));
1116       Цикл — for (size_t i = 0; i < length; i++)
1117         Записывает в q[i] значение p[i]
1119       Обновляет p операцией += с length
1121     Выходит из ближайшего цикла или switch — break;
1123   Вызывает _mm_storeu_si128(reinterpret_cast<__m128i *>(os.Push(16)), s)
1126 Записывает в is.src_ значение p
```

<a id="sym-1899123"></a>

## GenericReader::ScanCopyUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1130 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::ScanCopyUnescapedString(InsituStringStream & is,InsituStringStream & os)
```

AST · строки 1130–1186

```
1131 Вызывает RAPIDJSON_ASSERT(&is == &os)
1132 Операция — (void)os
1134 Если (is.src_ == is.dst_)
1135   Вызывает SkipUnescapedString(is)
1136   Завершает вызов без значения
1139 Объявляет — char* p = is.src_;
1140 Объявляет — char *q = is.dst_;
1143 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
1144 Цикл с условием — while (p != nextAligned)
1145   Если (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20))
1146     Записывает в is.src_ значение p
1147     Записывает в is.dst_ значение q
1148     Завершает вызов без значения
1150   Иначе
1151     Записывает в *q++ значение *p++
1154 Объявляет — static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
1155 Объявляет — static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
1156 Объявляет — static const char space[16] = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
1157 Объявляет — const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
1158 Объявляет — const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
1159 Объявляет — const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
1161 Цикл — for (;; p += 16, q += 16)
1162   Объявляет — const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
1163   Объявляет — const __m128i t1 = _mm_cmpeq_epi8(s, dq);
1164   Объявляет — const __m128i t2 = _mm_cmpeq_epi8(s, bs);
1165   Объявляет — const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp);
1166   Объявляет — const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
1167   Объявляет — unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
1168   Если (RAPIDJSON_UNLIKELY(r != 0))
1169     Объявляет — size_t length;
1170     Ветка препроцессора — #ifdef _MSC_VER // Find the index of first escaped
1171       Объявляет — unsigned long offset;
1172       Вызывает _BitScanForward(&offset, r)
1173       Записывает в length значение offset
1174       Ветка препроцессора — #else
1175         Записывает в length значение static_cast<size_t>(__builtin_ffs(r) - 1)
1177     Цикл — for (const char* pend = p + length; p != pend; )
1178       Записывает в *q++ значение *p++
1179     Выходит из ближайшего цикла или switch — break;
1181   Вызывает _mm_storeu_si128(reinterpret_cast<__m128i *>(q), s)
1184 Записывает в is.src_ значение p
1185 Записывает в is.dst_ значение q
```

<a id="sym-1899124"></a>

## GenericReader::SkipUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1189 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::SkipUnescapedString(InsituStringStream & is)
```

AST · строки 1189–1231

```
1190 Вызывает RAPIDJSON_ASSERT(is.src_ == is.dst_)
1191 Объявляет — char* p = is.src_;
1194 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
1195 Цикл — for (; p != nextAligned; p++)
1196   Если (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20))
1197     Записывает в is.src_ значение is.dst_ = p
1198     Завершает вызов без значения
1202 Объявляет — static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
1203 Объявляет — static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
1204 Объявляет — static const char space[16] = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
1205 Объявляет — const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
1206 Объявляет — const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
1207 Объявляет — const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
1209 Цикл — for (;; p += 16)
1210   Объявляет — const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
1211   Объявляет — const __m128i t1 = _mm_cmpeq_epi8(s, dq);
1212   Объявляет — const __m128i t2 = _mm_cmpeq_epi8(s, bs);
1213   Объявляет — const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp);
1214   Объявляет — const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
1215   Объявляет — unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
1216   Если (RAPIDJSON_UNLIKELY(r != 0))
1217     Объявляет — size_t length;
1218     Ветка препроцессора — #ifdef _MSC_VER // Find the index of first escaped
1219       Объявляет — unsigned long offset;
1220       Вызывает _BitScanForward(&offset, r)
1221       Записывает в length значение offset
1222       Ветка препроцессора — #else
1223         Записывает в length значение static_cast<size_t>(__builtin_ffs(r) - 1)
1225     Обновляет p операцией += с length
1226     Выходит из ближайшего цикла или switch — break;
1230 Записывает в is.src_ значение is.dst_ = p
```

<a id="sym-1899125"></a>

## GenericReader::ScanCopyUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1234 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::ScanCopyUnescapedString(StringStream & is,StackStream<char> & os)
```

AST · строки 1234–1291

```
1235 Объявляет — const char* p = is.src_;
1238 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
1239 Цикл с условием — while (p != nextAligned)
1240   Если (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20))
1241     Записывает в is.src_ значение p
1242     Завершает вызов без значения
1244   Иначе
1245     Вызывает os.Put(*p++)
1248 Объявляет — const uint8x16_t s0 = vmovq_n_u8('"');
1249 Объявляет — const uint8x16_t s1 = vmovq_n_u8('\\');
1250 Объявляет — const uint8x16_t s2 = vmovq_n_u8('\b');
1251 Объявляет — const uint8x16_t s3 = vmovq_n_u8(32);
1253 Цикл — for (;; p += 16)
1254   Объявляет — const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
1255   Объявляет — uint8x16_t x = vceqq_u8(s, s0);
1256   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s1))
1257   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s2))
1258   Записывает в x значение vorrq_u8(x, vcltq_u8(s, s3))
1260   Записывает в x значение vrev64q_u8(x)
1261   Объявляет — uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);
1262   Объявляет — uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);
1264   Объявляет — SizeType length = 0;
1265   Объявляет — bool escaped = false;
1266   Если (low == 0)
1267     Если (high != 0)
1268       Объявляет — uint32_t lz = internal::clzll(high);
1269       Записывает в length значение 8 + (lz >> 3)
1270       Записывает в escaped значение true
1272   Иначе
1273     Объявляет — uint32_t lz = internal::clzll(low);
1274     Записывает в length значение lz >> 3
1275     Записывает в escaped значение true
1277   Если (RAPIDJSON_UNLIKELY(escaped))
1278     Если (length != 0)
1279       Объявляет — char* q = reinterpret_cast<char*>(os.Push(length));
1280       Цикл — for (size_t i = 0; i < length; i++)
1281         Записывает в q[i] значение p[i]
1283       Обновляет p операцией += с length
1285     Выходит из ближайшего цикла или switch — break;
1287   Вызывает vst1q_u8(reinterpret_cast<uint8_t *>(os.Push(16)), s)
1290 Записывает в is.src_ значение p
```

<a id="sym-1899126"></a>

## GenericReader::ScanCopyUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1294 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::ScanCopyUnescapedString(InsituStringStream & is,InsituStringStream & os)
```

AST · строки 1294–1358

```
1295 Вызывает RAPIDJSON_ASSERT(&is == &os)
1296 Операция — (void)os
1298 Если (is.src_ == is.dst_)
1299   Вызывает SkipUnescapedString(is)
1300   Завершает вызов без значения
1303 Объявляет — char* p = is.src_;
1304 Объявляет — char *q = is.dst_;
1307 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
1308 Цикл с условием — while (p != nextAligned)
1309   Если (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20))
1310     Записывает в is.src_ значение p
1311     Записывает в is.dst_ значение q
1312     Завершает вызов без значения
1314   Иначе
1315     Записывает в *q++ значение *p++
1318 Объявляет — const uint8x16_t s0 = vmovq_n_u8('"');
1319 Объявляет — const uint8x16_t s1 = vmovq_n_u8('\\');
1320 Объявляет — const uint8x16_t s2 = vmovq_n_u8('\b');
1321 Объявляет — const uint8x16_t s3 = vmovq_n_u8(32);
1323 Цикл — for (;; p += 16, q += 16)
1324   Объявляет — const uint8x16_t s = vld1q_u8(reinterpret_cast<uint8_t *>(p));
1325   Объявляет — uint8x16_t x = vceqq_u8(s, s0);
1326   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s1))
1327   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s2))
1328   Записывает в x значение vorrq_u8(x, vcltq_u8(s, s3))
1330   Записывает в x значение vrev64q_u8(x)
1331   Объявляет — uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);
1332   Объявляет — uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);
1334   Объявляет — SizeType length = 0;
1335   Объявляет — bool escaped = false;
1336   Если (low == 0)
1337     Если (high != 0)
1338       Объявляет — uint32_t lz = internal::clzll(high);
1339       Записывает в length значение 8 + (lz >> 3)
1340       Записывает в escaped значение true
1342   Иначе
1343     Объявляет — uint32_t lz = internal::clzll(low);
1344     Записывает в length значение lz >> 3
1345     Записывает в escaped значение true
1347   Если (RAPIDJSON_UNLIKELY(escaped))
1348     Цикл — for (const char* pend = p + length; p != pend; )
1349       Записывает в *q++ значение *p++
1351     Выходит из ближайшего цикла или switch — break;
1353   Вызывает vst1q_u8(reinterpret_cast<uint8_t *>(q), s)
1356 Записывает в is.src_ значение p
1357 Записывает в is.dst_ значение q
```

<a id="sym-1899127"></a>

## GenericReader::SkipUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1361 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::SkipUnescapedString(InsituStringStream & is)
```

AST · строки 1361–1404

```
1362 Вызывает RAPIDJSON_ASSERT(is.src_ == is.dst_)
1363 Объявляет — char* p = is.src_;
1366 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
1367 Цикл — for (; p != nextAligned; p++)
1368   Если (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20))
1369     Записывает в is.src_ значение is.dst_ = p
1370     Завершает вызов без значения
1374 Объявляет — const uint8x16_t s0 = vmovq_n_u8('"');
1375 Объявляет — const uint8x16_t s1 = vmovq_n_u8('\\');
1376 Объявляет — const uint8x16_t s2 = vmovq_n_u8('\b');
1377 Объявляет — const uint8x16_t s3 = vmovq_n_u8(32);
1379 Цикл — for (;; p += 16)
1380   Объявляет — const uint8x16_t s = vld1q_u8(reinterpret_cast<uint8_t *>(p));
1381   Объявляет — uint8x16_t x = vceqq_u8(s, s0);
1382   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s1))
1383   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s2))
1384   Записывает в x значение vorrq_u8(x, vcltq_u8(s, s3))
1386   Записывает в x значение vrev64q_u8(x)
1387   Объявляет — uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);
1388   Объявляет — uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);
1390   Если (low == 0)
1391     Если (high != 0)
1392       Объявляет — uint32_t lz = internal::clzll(high);
1393       Обновляет p операцией += с 8 + (lz >> 3)
1394       Выходит из ближайшего цикла или switch — break;
1396   Иначе
1397     Объявляет — uint32_t lz = internal::clzll(low);
1398     Обновляет p операцией += с lz >> 3
1399     Выходит из ближайшего цикла или switch — break;
1403 Записывает в is.src_ значение is.dst_ = p
```

<a id="sym-1899128"></a>

## GenericReader::NumberStream::NumberStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1415 · function

```
GenericReader::NumberStream::NumberStream(GenericReader & reader,InputStream & s)
```

AST · строки 1415–1415

```
1415 Инициализирует — : is(s)
1415 Операция — (void)reader
```

<a id="sym-1899129"></a>

## GenericReader::NumberStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1417 · function

```
RAPIDJSON_FORCEINLINE Ch GenericReader::NumberStream::Peek() const
```

Возвращает результат is.Peek без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1417–1417

```
1417 Возвращает is.Peek()
```

<a id="sym-1899130"></a>

## GenericReader::NumberStream::TakePush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1418 · function

```
RAPIDJSON_FORCEINLINE Ch GenericReader::NumberStream::TakePush()
```

Возвращает результат is.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1418–1418

```
1418 Возвращает is.Take()
```

<a id="sym-1899131"></a>

## GenericReader::NumberStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1419 · function

```
RAPIDJSON_FORCEINLINE Ch GenericReader::NumberStream::Take()
```

Возвращает результат is.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1419–1419

```
1419 Возвращает is.Take()
```

<a id="sym-1899132"></a>

## GenericReader::NumberStream::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1420 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::NumberStream::Push(char)
```

AST · строки 1420–1420

```
1420 Пустое тело функции.
```

<a id="sym-1899133"></a>

## GenericReader::NumberStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1422 · function

```
size_t GenericReader::NumberStream::Tell()
```

Возвращает результат is.Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1422–1422

```
1422 Возвращает is.Tell()
```

<a id="sym-1899134"></a>

## GenericReader::NumberStream::Length

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1423 · function

```
size_t GenericReader::NumberStream::Length()
```

AST · строки 1423–1423

```
1423 Возвращает 0
```

<a id="sym-1899135"></a>

## GenericReader::NumberStream::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1424 · function

```
const StackCharacter * GenericReader::NumberStream::Pop()
```

AST · строки 1424–1424

```
1424 Возвращает 0
```

<a id="sym-1899136"></a>

## GenericReader::NumberStream::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1427 · prototype

```
NumberStream & GenericReader::NumberStream::operator =(const NumberStream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899137"></a>

## GenericReader::NumberStream::NumberStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1436 · function

```
GenericReader::NumberStream::NumberStream(GenericReader & reader,InputStream & s)
```

AST · строки 1436–1436

```
1436 Инициализирует — : Base(reader, s), stackStream(reader.stack_)
1436 Пустое тело функции.
```

<a id="sym-1899138"></a>

## GenericReader::NumberStream::TakePush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1438 · function

```
RAPIDJSON_FORCEINLINE Ch GenericReader::NumberStream::TakePush()
```

AST · строки 1438–1441

```
1439 Вызывает stackStream.Put(static_cast<StackCharacter>(Base::is.Peek()))
1440 Возвращает Base::is.Take()
```

<a id="sym-1899139"></a>

## GenericReader::NumberStream::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1443 · function

```
RAPIDJSON_FORCEINLINE void GenericReader::NumberStream::Push(StackCharacter c)
```

Передаёт управление stackStream.Put с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 1443–1445

```
1444 Вызывает stackStream.Put(c)
```

<a id="sym-1899140"></a>

## GenericReader::NumberStream::Length

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1447 · function

```
size_t GenericReader::NumberStream::Length()
```

Возвращает результат stackStream.Length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1447–1447

```
1447 Возвращает stackStream.Length()
```

<a id="sym-1899141"></a>

## GenericReader::NumberStream::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1449 · function

```
const StackCharacter * GenericReader::NumberStream::Pop()
```

AST · строки 1449–1452

```
1450 Вызывает stackStream.Put('\0')
1451 Возвращает stackStream.Pop()
```

<a id="sym-1899142"></a>

## GenericReader::NumberStream::NumberStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1462 · function

```
GenericReader::NumberStream::NumberStream(GenericReader & reader,InputStream & s)
```

AST · строки 1462–1462

```
1462 Инициализирует — : Base(reader, s)
1462 Пустое тело функции.
```

<a id="sym-1899143"></a>

## GenericReader::NumberStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1464 · function

```
RAPIDJSON_FORCEINLINE Ch GenericReader::NumberStream::Take()
```

Возвращает результат Base::TakePush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1464–1464

```
1464 Возвращает Base::TakePush()
```

<a id="sym-1899144"></a>

## GenericReader::ParseNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1468 · function

```
void GenericReader::ParseNumber(InputStream & is,Handler & handler)
```

AST · строки 1468–1748

```
1469 Операция — typedef typename internal::SelectIf<internal::BoolType<(parseFlags & kParseNumbersAsStringsFlag) != 0>, typename TargetEncoding::Ch, char>::Type NumberCharacter;
1471 Объявляет — internal::StreamLocalCopy<InputStream> copy(is);
1472 Объявляет — NumberStream<InputStream, NumberCharacter, ((parseFlags & kParseNumbersAsStringsFlag) != 0) ? ((parseFlags & kParseInsituFlag) == 0) : ((parseFlags & kParseFullPrecisionFlag) != 0), (parseFlags & kParseNumbersAsStringsFlag) != 0 && (parseFlags & kParseInsituFlag) == 0> s(*this, copy.s);
1479 Объявляет — size_t startOffset = s.Tell();
1480 Объявляет — double d = 0.0;
1481 Объявляет — bool useNanOrInf = false;
1484 Объявляет — bool minus = Consume(s, '-');
1487 Объявляет — unsigned i = 0;
1488 Объявляет — uint64_t i64 = 0;
1489 Объявляет — bool use64bit = false;
1490 Объявляет — int significandDigit = 0;
1491 Если (RAPIDJSON_UNLIKELY(s.Peek() == '0'))
1492   Записывает в i значение 0
1493   Вызывает s.TakePush()
1495 Иначе
1495   Если (RAPIDJSON_LIKELY(s.Peek() >= '1' && s.Peek() <= '9'))
1496     Записывает в i значение static_cast<unsigned>(s.TakePush() - '0')
1498     Если (minus)
1499       Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1500         Если (RAPIDJSON_UNLIKELY(i >= 214748364))
1501           Если (RAPIDJSON_LIKELY(i != 214748364 || s.Peek() > '8'))
1502             Записывает в i64 значение i
1503             Записывает в use64bit значение true
1504             Выходит из ближайшего цикла или switch — break;
1507         Записывает в i значение i * 10 + static_cast<unsigned>(s.TakePush() - '0')
1508         Операция — significandDigit++
1510     Иначе
1511       Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1512         Если (RAPIDJSON_UNLIKELY(i >= 429496729))
1513           Если (RAPIDJSON_LIKELY(i != 429496729 || s.Peek() > '5'))
1514             Записывает в i64 значение i
1515             Записывает в use64bit значение true
1516             Выходит из ближайшего цикла или switch — break;
1519         Записывает в i значение i * 10 + static_cast<unsigned>(s.TakePush() - '0')
1520         Операция — significandDigit++
1524   Иначе
1524     Если ((parseFlags & kParseNanAndInfFlag) && RAPIDJSON_LIKELY((s.Peek() == 'I' || s.Peek() == 'N')))
1525       Если (Consume(s, 'N'))
1526         Если (Consume(s, 'a') && Consume(s, 'N'))
1527           Записывает в d значение std::numeric_limits<double>::quiet_NaN()
1528           Записывает в useNanOrInf значение true
1531       Иначе
1531         Если (RAPIDJSON_LIKELY(Consume(s, 'I')))
1532           Если (Consume(s, 'n') && Consume(s, 'f'))
1533             Записывает в d значение (minus ? -std::numeric_limits<double>::infinity() : std::numeric_limits<double>::infinity())
1534             Записывает в useNanOrInf значение true
1536             Если (RAPIDJSON_UNLIKELY(s.Peek() == 'i' && !(Consume(s, 'i') && Consume(s, 'n') && Consume(s, 'i') && Consume(s, 't') && Consume(s, 'y'))))
1538               Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, s.Tell())
1543       Если (RAPIDJSON_UNLIKELY(!useNanOrInf))
1544         Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, s.Tell())
1547     Иначе
1548       Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, s.Tell())
1551 Объявляет — bool useDouble = false;
1552 Если (use64bit)
1553   Если (minus)
1554     Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1555       Если (RAPIDJSON_UNLIKELY(i64 >= RAPIDJSON_UINT64_C2(0x0CCCCCCC, 0xCCCCCCCC)))
1556         Если (RAPIDJSON_LIKELY(i64 != RAPIDJSON_UINT64_C2(0x0CCCCCCC, 0xCCCCCCCC) || s.Peek() > '8'))
1557           Записывает в d значение static_cast<double>(i64)
1558           Записывает в useDouble значение true
1559           Выходит из ближайшего цикла или switch — break;
1561       Записывает в i64 значение i64 * 10 + static_cast<unsigned>(s.TakePush() - '0')
1562       Операция — significandDigit++
1564   Иначе
1565     Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1566       Если (RAPIDJSON_UNLIKELY(i64 >= RAPIDJSON_UINT64_C2(0x19999999, 0x99999999)))
1567         Если (RAPIDJSON_LIKELY(i64 != RAPIDJSON_UINT64_C2(0x19999999, 0x99999999) || s.Peek() > '5'))
1568           Записывает в d значение static_cast<double>(i64)
1569           Записывает в useDouble значение true
1570           Выходит из ближайшего цикла или switch — break;
1572       Записывает в i64 значение i64 * 10 + static_cast<unsigned>(s.TakePush() - '0')
1573       Операция — significandDigit++
1578 Если (useDouble)
1579   Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1580     Записывает в d значение d * 10 + (s.TakePush() - '0')
1585 Объявляет — int expFrac = 0;
1586 Объявляет — size_t decimalPosition;
1587 Если (Consume(s, '.'))
1588   Записывает в decimalPosition значение s.Length()
1590   Если (RAPIDJSON_UNLIKELY(!(s.Peek() >= '0' && s.Peek() <= '9')))
1591     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorNumberMissFraction, s.Tell())
1593   Если (!useDouble)
1594     Ветка препроцессора — #if RAPIDJSON_64BIT
1596       Если (!use64bit)
1597         Записывает в i64 значение i
1599       Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1600         Если (i64 > RAPIDJSON_UINT64_C2(0x1FFFFF, 0xFFFFFFFF))
1601           Выходит из ближайшего цикла или switch — break;
1602         Иначе
1603           Записывает в i64 значение i64 * 10 + static_cast<unsigned>(s.TakePush() - '0')
1604           Операция — --expFrac
1605           Если (i64 != 0)
1606             Операция — significandDigit++
1610       Записывает в d значение static_cast<double>(i64)
1611       Ветка препроцессора — #else
1613         Записывает в d значение static_cast<double>(use64bit ? i64 : i)
1615     Записывает в useDouble значение true
1618   Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1619     Если (significandDigit < 17)
1620       Записывает в d значение d * 10.0 + (s.TakePush() - '0')
1621       Операция — --expFrac
1622       Если (RAPIDJSON_LIKELY(d > 0.0))
1623         Операция — significandDigit++
1625     Иначе
1626       Вызывает s.TakePush()
1629 Иначе
1630   Записывает в decimalPosition значение s.Length()
1633 Объявляет — int exp = 0;
1634 Если (Consume(s, 'e') || Consume(s, 'E'))
1635   Если (!useDouble)
1636     Записывает в d значение static_cast<double>(use64bit ? i64 : i)
1637     Записывает в useDouble значение true
1640   Объявляет — bool expMinus = false;
1641   Если (Consume(s, '+'))
1642     Операция — ;
1643   Иначе
1643     Если (Consume(s, '-'))
1644       Записывает в expMinus значение true
1646   Если (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1647     Записывает в exp значение static_cast<int>(s.Take() - '0')
1648     Если (expMinus)
1655       Вызывает RAPIDJSON_ASSERT(expFrac <= 0)
1656       Объявляет — int maxExp = (expFrac + 2147483639) / 10;
1658       Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1659         Записывает в exp значение exp * 10 + static_cast<int>(s.Take() - '0')
1660         Если (RAPIDJSON_UNLIKELY(exp > maxExp))
1661           Цикл с условием — while (RAPIDJSON_UNLIKELY(s.Peek() >= '0' && s.Peek() <= '9')) // Consume the rest of exponent
1662             Вызывает s.Take()
1666     Иначе
1667       Объявляет — int maxExp = 308 - expFrac;
1668       Цикл с условием — while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9'))
1669         Записывает в exp значение exp * 10 + static_cast<int>(s.Take() - '0')
1670         Если (RAPIDJSON_UNLIKELY(exp > maxExp))
1671           Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorNumberTooBig, startOffset)
1675   Иначе
1676     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorNumberMissExponent, s.Tell())
1678   Если (expMinus)
1679     Записывает в exp значение -exp
1683 Объявляет — bool cont = true;
1685 Если (parseFlags & kParseNumbersAsStringsFlag)
1686   Если (parseFlags & kParseInsituFlag)
1687     Вызывает s.Pop()
1688     Объявляет — typename InputStream::Ch* head = is.PutBegin();
1689     Объявляет — const size_t length = s.Tell() - startOffset;
1690     Вызывает RAPIDJSON_ASSERT(length <= 0xFFFFFFFF)
1692     Объявляет — const typename TargetEncoding::Ch* const str = reinterpret_cast<typename TargetEncoding::Ch*>(head);
1693     Записывает в cont значение handler.RawNumber(str, SizeType(length), false)
1695   Иначе
1696     Объявляет — SizeType numCharsToCopy = static_cast<SizeType>(s.Length());
1697     Объявляет — GenericStringStream<UTF8<NumberCharacter> > srcStream(s.Pop());
1698     Объявляет — StackStream<typename TargetEncoding::Ch> dstStream(stack_);
1699     Цикл с условием — while (numCharsToCopy--)
1700       Вызывает Transcoder<UTF8<typename TargetEncoding::Ch>, TargetEncoding>::Transcode(srcStream, dstStream)
1702     Вызывает dstStream.Put('\0')
1703     Объявляет — const typename TargetEncoding::Ch* str = dstStream.Pop();
1704     Объявляет — const SizeType length = static_cast<SizeType>(dstStream.Length()) - 1;
1705     Записывает в cont значение handler.RawNumber(str, SizeType(length), true)
1708 Иначе
1709   Объявляет — size_t length = s.Length();
1710   Объявляет — const NumberCharacter* decimal = s.Pop();
1712   Если (useDouble)
1713     Объявляет — int p = exp + expFrac;
1714     Если (parseFlags & kParseFullPrecisionFlag)
1715       Записывает в d значение internal::StrtodFullPrecision(d, p, decimal, length, decimalPosition, exp)
1716     Иначе
1717       Записывает в d значение internal::StrtodNormalPrecision(d, p)
1720     Если (d > (std::numeric_limits<double>::max)())
1723       Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorNumberTooBig, startOffset)
1726     Записывает в cont значение handler.Double(minus ? -d : d)
1728   Иначе
1728     Если (useNanOrInf)
1729       Записывает в cont значение handler.Double(d)
1731     Иначе
1732       Если (use64bit)
1733         Если (minus)
1734           Записывает в cont значение handler.Int64(static_cast<int64_t>(~i64 + 1))
1735         Иначе
1736           Записывает в cont значение handler.Uint64(i64)
1738       Иначе
1739         Если (minus)
1740           Записывает в cont значение handler.Int(static_cast<int32_t>(~i + 1))
1741         Иначе
1742           Записывает в cont значение handler.Uint(i)
1746 Если (RAPIDJSON_UNLIKELY(!cont))
1747   Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorTermination, startOffset)
```

<a id="sym-1899145"></a>

## GenericReader::ParseValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1752 · function

```
void GenericReader::ParseValue(InputStream & is,Handler & handler)
```

AST · строки 1752–1765

```
1753 Выбор ветви — switch (is.Peek())
1754   Ветка 'n'
1754     Вызывает ParseNull <parseFlags>(is, handler)
1754     Выходит из ближайшего цикла или switch — break;
1755   Ветка 't'
1755     Вызывает ParseTrue <parseFlags>(is, handler)
1755     Выходит из ближайшего цикла или switch — break;
1756   Ветка 'f'
1756     Вызывает ParseFalse <parseFlags>(is, handler)
1756     Выходит из ближайшего цикла или switch — break;
1757   Ветка '"'
1757     Вызывает ParseString<parseFlags>(is, handler)
1757     Выходит из ближайшего цикла или switch — break;
1758   Ветка '{'
1758     Вызывает ParseObject<parseFlags>(is, handler)
1758     Выходит из ближайшего цикла или switch — break;
1759   Ветка '['
1759     Вызывает ParseArray <parseFlags>(is, handler)
1759     Выходит из ближайшего цикла или switch — break;
1760   Ветка default
1761     Вызывает ParseNumber<parseFlags>(is, handler)
1762     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1899146"></a>

## GenericReader::Tokenize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1817 · function

```
RAPIDJSON_FORCEINLINE Token GenericReader::Tokenize(Ch c) const
```

AST · строки 1817–1842

```
1820 Операция — #define N NumberToken
1821 Операция — #define N16 N,N,N,N,N,N,N,N,N,N,N,N,N,N,N,N
1823 Объявляет — static const unsigned char tokenMap[256] = { N16, // 00~0F N16, // 10~1F N, N, StringToken, N, N, N, N, N, N, N, N, N, CommaToken, N, N, N, // 20~2F N, N, N, N, N, N, N, N, N, N, ColonToken, N, N, N, N, N, // 30~3F N16, // 40~4F N, N, N, N, N, N, N, N, N, N, N, LeftBracketToken, N, RightBracketToken, N, N, // 50~5F N, N, N, N, N, N, FalseToken, N, N, N, N, N, N, N, NullToken, N, // 60~6F N, N, N, N, TrueToken, N, N, N, N, N, N, LeftCurlyBracketToken, N, RightCurlyBracketToken, N, N, // 70~7F N16, N16, N16, N16, N16, N16, N16, N16 // 80~FF };
1834 Операция — #undef N
1835 Операция — #undef N16
1838 Если (sizeof(Ch) == 1 || static_cast<unsigned>(c) < 256)
1839   Возвращает static_cast<Token>(tokenMap[static_cast<unsigned char>(c)])
1840 Иначе
1841   Возвращает NumberToken
```

<a id="sym-1899147"></a>

## GenericReader::Predict

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 1844 · function

```
RAPIDJSON_FORCEINLINE IterativeParsingState GenericReader::Predict(IterativeParsingState state,Token token) const
```

AST · строки 1844–2006

```
1846 Объявляет — static const char G[cIterativeParsingStateCount][kTokenCount] = { // Finish(sink state) { IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState }, // Error(sink state) { IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState }, // Start { IterativeParsingArrayInitialState, // Left bracket IterativeParsingErrorState, // Right bracket IterativeParsingObjectInitialState, // Left curly bracket IterativeParsingErrorState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingErrorState, // Colon IterativeParsingValueState, // String IterativeParsingValueState, // False IterativeParsingValueState, // True IterativeParsingValueState, // Null IterativeParsingValueState // Number }, // ObjectInitial { IterativeParsingErrorState, // Left bracket IterativeParsingErrorState, // Right bracket IterativeParsingErrorState, // Left curly bracket IterativeParsingObjectFinishState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingErrorState, // Colon IterativeParsingMemberKeyState, // String IterativeParsingErrorState, // False IterativeParsingErrorState, // True IterativeParsingErrorState, // Null IterativeParsingErrorState // Number }, // MemberKey { IterativeParsingErrorState, // Left bracket IterativeParsingErrorState, // Right bracket IterativeParsingErrorState, // Left curly bracket IterativeParsingErrorState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingKeyValueDelimiterState, // Colon IterativeParsingErrorState, // String IterativeParsingErrorState, // False IterativeParsingErrorState, // True IterativeParsingErrorState, // Null IterativeParsingErrorState // Number }, // MemberValue { IterativeParsingErrorState, // Left bracket IterativeParsingErrorState, // Right bracket IterativeParsingErrorState, // Left curly bracket IterativeParsingObjectFinishState, // Right curly bracket IterativeParsingMemberDelimiterState, // Comma IterativeParsingErrorState, // Colon IterativeParsingErrorState, // String IterativeParsingErrorState, // False IterativeParsingErrorState, // True IterativeParsingErrorState, // Null IterativeParsingErrorState // Number }, // ObjectFinish(sink state) { IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState }, // ArrayInitial { IterativeParsingArrayInitialState, // Left bracket(push Element state) IterativeParsingArrayFinishState, // Right bracket IterativeParsingObjectInitialState, // Left curly bracket(push Element state) IterativeParsingErrorState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingErrorState, // Colon IterativeParsingElementState, // String IterativeParsingElementState, // False IterativeParsingElementState, // True IterativeParsingElementState, // Null IterativeParsingElementState // Number }, // Element { IterativeParsingErrorState, // Left bracket IterativeParsingArrayFinishState, // Right bracket IterativeParsingErrorState, // Left curly bracket IterativeParsingErrorState, // Right curly bracket IterativeParsingElementDelimiterState, // Comma IterativeParsingErrorState, // Colon IterativeParsingErrorState, // String IterativeParsingErrorState, // False IterativeParsingErrorState, // True IterativeParsingErrorState, // Null IterativeParsingErrorState // Number }, // ArrayFinish(sink state) { IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState }, // Single Value (sink state) { IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState }, // ElementDelimiter { IterativeParsingArrayInitialState, // Left bracket(push Element state) IterativeParsingArrayFinishState, // Right bracket IterativeParsingObjectInitialState, // Left curly bracket(push Element state) IterativeParsingErrorState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingErrorState, // Colon IterativeParsingElementState, // String IterativeParsingElementState, // False IterativeParsingElementState, // True IterativeParsingElementState, // Null IterativeParsingElementState // Number }, // MemberDelimiter { IterativeParsingErrorState, // Left bracket IterativeParsingErrorState, // Right bracket IterativeParsingErrorState, // Left curly bracket IterativeParsingObjectFinishState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingErrorState, // Colon IterativeParsingMemberKeyState, // String IterativeParsingErrorState, // False IterativeParsingErrorState, // True IterativeParsingErrorState, // Null IterativeParsingErrorState // Number }, // KeyValueDelimiter { IterativeParsingArrayInitialState, // Left bracket(push MemberValue state) IterativeParsingErrorState, // Right bracket IterativeParsingObjectInitialState, // Left curly bracket(push MemberValue state) IterativeParsingErrorState, // Right curly bracket IterativeParsingErrorState, // Comma IterativeParsingErrorState, // Colon IterativeParsingMemberValueState, // String IterativeParsingMemberValueState, // False IterativeParsingMemberValueState, // True IterativeParsingMemberValueState, // Null IterativeParsingMemberValueState // Number }, };
2005 Возвращает static_cast<IterativeParsingState>(G[state][token])
```

<a id="sym-1899148"></a>

## GenericReader::Transit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 2011 · function

```
RAPIDJSON_FORCEINLINE IterativeParsingState GenericReader::Transit(IterativeParsingState src,Token token,IterativeParsingState dst,InputStream & is,Handler & handler)
```

AST · строки 2011–2160

```
2012 Операция — (void)token
2014 Выбор ветви — switch (dst)
2015   Ветка IterativeParsingErrorState
2016     Возвращает dst
2018   Ветка IterativeParsingObjectInitialState
2019   Ветка IterativeParsingArrayInitialState
2023     Объявляет — IterativeParsingState n = src;
2024     Если (src == IterativeParsingArrayInitialState || src == IterativeParsingElementDelimiterState)
2025       Записывает в n значение IterativeParsingElementState
2026     Иначе
2026       Если (src == IterativeParsingKeyValueDelimiterState)
2027         Записывает в n значение IterativeParsingMemberValueState
2029     Записывает в *stack_.template Push<SizeType>(1) значение n
2031     Записывает в *stack_.template Push<SizeType>(1) значение 0
2033     Объявляет — bool hr = (dst == IterativeParsingObjectInitialState) ? handler.StartObject() : handler.StartArray();
2035     Если (!hr)
2036       Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorTermination, is.Tell())
2037       Возвращает IterativeParsingErrorState
2039     Иначе
2040       Вызывает is.Take()
2041       Возвращает dst
2045   Ветка IterativeParsingMemberKeyState
2046     Вызывает ParseString<parseFlags>(is, handler, true)
2047     Если (HasParseError())
2048       Возвращает IterativeParsingErrorState
2049     Иначе
2050       Возвращает dst
2052   Ветка IterativeParsingKeyValueDelimiterState
2053     Вызывает RAPIDJSON_ASSERT(token == ColonToken)
2054     Вызывает is.Take()
2055     Возвращает dst
2057   Ветка IterativeParsingMemberValueState
2059     Вызывает ParseValue<parseFlags>(is, handler)
2060     Если (HasParseError())
2061       Возвращает IterativeParsingErrorState
2063     Возвращает dst
2065   Ветка IterativeParsingElementState
2067     Вызывает ParseValue<parseFlags>(is, handler)
2068     Если (HasParseError())
2069       Возвращает IterativeParsingErrorState
2071     Возвращает dst
2073   Ветка IterativeParsingMemberDelimiterState
2074   Ветка IterativeParsingElementDelimiterState
2075     Вызывает is.Take()
2077     Записывает в *stack_.template Top<SizeType>() значение *stack_.template Top<SizeType>() + 1
2078     Возвращает dst
2080   Ветка IterativeParsingObjectFinishState
2083     Если (!(parseFlags & kParseTrailingCommasFlag) && src == IterativeParsingMemberDelimiterState)
2084       Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorObjectMissName, is.Tell())
2085       Возвращает IterativeParsingErrorState
2088     Объявляет — SizeType c = *stack_.template Pop<SizeType>(1);
2090     Если (src == IterativeParsingMemberValueState)
2091       Операция — ++c
2093     Объявляет — IterativeParsingState n = static_cast<IterativeParsingState>(*stack_.template Pop<SizeType>(1));
2095     Если (n == IterativeParsingStartState)
2096       Записывает в n значение IterativeParsingFinishState
2098     Объявляет — bool hr = handler.EndObject(c);
2100     Если (!hr)
2101       Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorTermination, is.Tell())
2102       Возвращает IterativeParsingErrorState
2104     Иначе
2105       Вызывает is.Take()
2106       Возвращает n
2110   Ветка IterativeParsingArrayFinishState
2113     Если (!(parseFlags & kParseTrailingCommasFlag) && src == IterativeParsingElementDelimiterState)
2114       Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorValueInvalid, is.Tell())
2115       Возвращает IterativeParsingErrorState
2118     Объявляет — SizeType c = *stack_.template Pop<SizeType>(1);
2120     Если (src == IterativeParsingElementState)
2121       Операция — ++c
2123     Объявляет — IterativeParsingState n = static_cast<IterativeParsingState>(*stack_.template Pop<SizeType>(1));
2125     Если (n == IterativeParsingStartState)
2126       Записывает в n значение IterativeParsingFinishState
2128     Объявляет — bool hr = handler.EndArray(c);
2130     Если (!hr)
2131       Вызывает RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorTermination, is.Tell())
2132       Возвращает IterativeParsingErrorState
2134     Иначе
2135       Вызывает is.Take()
2136       Возвращает n
2140   Ветка default
2151     Вызывает RAPIDJSON_ASSERT(dst == IterativeParsingValueState)
2154     Вызывает ParseValue<parseFlags>(is, handler)
2155     Если (HasParseError())
2156       Возвращает IterativeParsingErrorState
2158     Возвращает IterativeParsingFinishState
```

<a id="sym-1899149"></a>

## GenericReader::HandleError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 2163 · function

```
void GenericReader::HandleError(IterativeParsingState src,InputStream & is)
```

AST · строки 2163–2181

```
2164 Если (HasParseError())
2166   Завершает вызов без значения
2169 Выбор ветви — switch (src)
2170   Ветка IterativeParsingStartState
2170     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorDocumentEmpty, is.Tell())
2170     Завершает вызов без значения
2171   Ветка IterativeParsingFinishState
2171     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorDocumentRootNotSingular, is.Tell())
2171     Завершает вызов без значения
2172   Ветка IterativeParsingObjectInitialState
2173   Ветка IterativeParsingMemberDelimiterState
2173     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissName, is.Tell())
2173     Завершает вызов без значения
2174   Ветка IterativeParsingMemberKeyState
2174     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissColon, is.Tell())
2174     Завершает вызов без значения
2175   Ветка IterativeParsingMemberValueState
2175     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissCommaOrCurlyBracket, is.Tell())
2175     Завершает вызов без значения
2176   Ветка IterativeParsingKeyValueDelimiterState
2177   Ветка IterativeParsingArrayInitialState
2178   Ветка IterativeParsingElementDelimiterState
2178     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell())
2178     Завершает вызов без значения
2179   Ветка default
2179     Вызывает RAPIDJSON_ASSERT(src == IterativeParsingElementState)
2179     Вызывает RAPIDJSON_PARSE_ERROR(kParseErrorArrayMissCommaOrSquareBracket, is.Tell())
2179     Завершает вызов без значения
```

<a id="sym-1899150"></a>

## GenericReader::IsIterativeParsingDelimiterState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 2183 · function

```
RAPIDJSON_FORCEINLINE bool GenericReader::IsIterativeParsingDelimiterState(IterativeParsingState s) const
```

Результат определяет оператор >= для левого операнда s и правого операнда IterativeParsingElementDelimiterState.

AST · строки 2183–2185

```
2184 Возвращает s >= IterativeParsingElementDelimiterState
```

<a id="sym-1899151"></a>

## GenericReader::IsIterativeParsingCompleteState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 2187 · function

```
RAPIDJSON_FORCEINLINE bool GenericReader::IsIterativeParsingCompleteState(IterativeParsingState s) const
```

Результат определяет оператор <= для левого операнда s и правого операнда IterativeParsingErrorState.

AST · строки 2187–2189

```
2188 Возвращает s <= IterativeParsingErrorState
```

<a id="sym-1899152"></a>

## GenericReader::IterativeParse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/reader.h, строка 2192 · function

```
ParseResult GenericReader::IterativeParse(InputStream & is,Handler & handler)
```

AST · строки 2192–2224

```
2193 Вызывает parseResult_.Clear()
2194 Объявляет — ClearStackOnExit scope(*this);
2195 Объявляет — IterativeParsingState state = IterativeParsingStartState;
2197 Вызывает SkipWhitespaceAndComments<parseFlags>(is)
2198 Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
2199 Цикл с условием — while (is.Peek() != '\0')
2200   Объявляет — Token t = Tokenize(is.Peek());
2201   Объявляет — IterativeParsingState n = Predict(state, t);
2202   Объявляет — IterativeParsingState d = Transit<parseFlags>(state, t, n, is, handler);
2204   Если (d == IterativeParsingErrorState)
2205     Вызывает HandleError(state, is)
2206     Выходит из ближайшего цикла или switch — break;
2209   Записывает в state значение d
2212   Если ((parseFlags & kParseStopWhenDoneFlag) && state == IterativeParsingFinishState)
2213     Выходит из ближайшего цикла или switch — break;
2215   Вызывает SkipWhitespaceAndComments<parseFlags>(is)
2216   Вызывает RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_)
2220 Если (state != IterativeParsingFinishState)
2221   Вызывает HandleError(state, is)
2223 Возвращает parseResult_
```

<a id="sym-1899153"></a>

## internal::PrintInvalidKeywordData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 73 · function

```
void internal::PrintInvalidKeywordData(const char * keyword)
```

Передаёт управление printf с аргументами "    Fail keyword: '%s'\n", keyword. Сам вызов записан как отдельная инструкция.

AST · строки 73–75

```
74 Вызывает printf("    Fail keyword: '%s'\n", keyword)
```

<a id="sym-1899154"></a>

## internal::PrintInvalidKeywordData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 77 · function

```
void internal::PrintInvalidKeywordData(const wchar_t * keyword)
```

Передаёт управление wprintf с аргументами L"    Fail keyword: '%ls'\n", keyword. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает wprintf(L"    Fail keyword: '%ls'\n", keyword)
```

<a id="sym-1899155"></a>

## internal::PrintInvalidDocumentData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 81 · function

```
void internal::PrintInvalidDocumentData(const char * document)
```

Передаёт управление printf с аргументами "    Fail document: '%s'\n", document. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
82 Вызывает printf("    Fail document: '%s'\n", document)
```

<a id="sym-1899156"></a>

## internal::PrintInvalidDocumentData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 85 · function

```
void internal::PrintInvalidDocumentData(const wchar_t * document)
```

Передаёт управление wprintf с аргументами L"    Fail document: '%ls'\n", document. Сам вызов записан как отдельная инструкция.

AST · строки 85–87

```
86 Вызывает wprintf(L"    Fail document: '%ls'\n", document)
```

<a id="sym-1899157"></a>

## internal::PrintValidatorPointersData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 89 · function

```
void internal::PrintValidatorPointersData(const char * s,const char * d,unsigned depth)
```

Передаёт управление printf с аргументами "    Sch: %*s'%s'\n    Doc: %*s'%s'\n", depth * 4, " ", s, depth * 4, " ", d. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает printf("    Sch: %*s'%s'\n    Doc: %*s'%s'\n", depth * 4, " ", s, depth * 4, " ", d)
```

<a id="sym-1899158"></a>

## internal::PrintValidatorPointersData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 93 · function

```
void internal::PrintValidatorPointersData(const wchar_t * s,const wchar_t * d,unsigned depth)
```

Передаёт управление wprintf с аргументами L"    Sch: %*ls'%ls'\n    Doc: %*ls'%ls'\n", depth * 4, L" ", s, depth * 4, L" ", d. Сам вызов записан как отдельная инструкция.

AST · строки 93–95

```
94 Вызывает wprintf(L"    Sch: %*ls'%ls'\n    Doc: %*ls'%ls'\n", depth * 4, L" ", s, depth * 4, L" ", d)
```

<a id="sym-1899159"></a>

## internal::PrintSchemaIdsData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 97 · function

```
void internal::PrintSchemaIdsData(const char * base,const char * local,const char * resolved)
```

Передаёт управление printf с аргументами "    Resolving id: Base: '%s', Local: '%s', Resolved: '%s'\n", base, local, resolved. Сам вызов записан как отдельная инструкция.

AST · строки 97–99

```
98 Вызывает printf("    Resolving id: Base: '%s', Local: '%s', Resolved: '%s'\n", base, local, resolved)
```

<a id="sym-1899160"></a>

## internal::PrintSchemaIdsData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 101 · function

```
void internal::PrintSchemaIdsData(const wchar_t * base,const wchar_t * local,const wchar_t * resolved)
```

Передаёт управление wprintf с аргументами L"    Resolving id: Base: '%ls', Local: '%ls', Resolved: '%ls'\n", base, local, resolved. Сам вызов записан как отдельная инструкция.

AST · строки 101–103

```
102 Вызывает wprintf(L"    Resolving id: Base: '%ls', Local: '%ls', Resolved: '%ls'\n", base, local, resolved)
```

<a id="sym-1899161"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 105 · function

```
void internal::PrintMethodData(const char * method)
```

Передаёт управление printf с аргументами "%s\n", method. Сам вызов записан как отдельная инструкция.

AST · строки 105–107

```
106 Вызывает printf("%s\n", method)
```

<a id="sym-1899162"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 109 · function

```
void internal::PrintMethodData(const char * method,bool b)
```

Передаёт управление printf с аргументами "%s, Data: '%s'\n", method, b ? "true" : "false". Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает printf("%s, Data: '%s'\n", method, b ? "true" : "false")
```

<a id="sym-1899163"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 113 · function

```
void internal::PrintMethodData(const char * method,int64_t i)
```

Передаёт управление printf с аргументами "%s, Data: '%" PRId64 "'\n", method, i. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 113–115

```
114 Вызывает printf("%s, Data: '%" PRId64 "'\n", method, i)
```

<a id="sym-1899164"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 117 · function

```
void internal::PrintMethodData(const char * method,uint64_t u)
```

Передаёт управление printf с аргументами "%s, Data: '%" PRIu64 "'\n", method, u. Сам вызов записан как отдельная инструкция.

AST с фрагментами · строки 117–119

```
118 Вызывает printf("%s, Data: '%" PRIu64 "'\n", method, u)
```

<a id="sym-1899165"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 121 · function

```
void internal::PrintMethodData(const char * method,double d)
```

Передаёт управление printf с аргументами "%s, Data: '%lf'\n", method, d. Сам вызов записан как отдельная инструкция.

AST · строки 121–123

```
122 Вызывает printf("%s, Data: '%lf'\n", method, d)
```

<a id="sym-1899166"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 125 · function

```
void internal::PrintMethodData(const char * method,const char * s)
```

Передаёт управление printf с аргументами "%s, Data: '%s'\n", method, s. Сам вызов записан как отдельная инструкция.

AST · строки 125–127

```
126 Вызывает printf("%s, Data: '%s'\n", method, s)
```

<a id="sym-1899167"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 129 · function

```
void internal::PrintMethodData(const char * method,const wchar_t * s)
```

Передаёт управление wprintf с аргументами L"%hs, Data: '%ls'\n", method, s. Сам вызов записан как отдельная инструкция.

AST · строки 129–131

```
130 Вызывает wprintf(L"%hs, Data: '%ls'\n", method, s)
```

<a id="sym-1899168"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 133 · function

```
void internal::PrintMethodData(const char * method,const char * s1,const char * s2)
```

Передаёт управление printf с аргументами "%s, Data: '%s', '%s'\n", method, s1, s2. Сам вызов записан как отдельная инструкция.

AST · строки 133–135

```
134 Вызывает printf("%s, Data: '%s', '%s'\n", method, s1, s2)
```

<a id="sym-1899169"></a>

## internal::PrintMethodData

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 137 · function

```
void internal::PrintMethodData(const char * method,const wchar_t * s1,const wchar_t * s2)
```

Передаёт управление wprintf с аргументами L"%hs, Data: '%ls', '%ls'\n", method, s1, s2. Сам вызов записан как отдельная инструкция.

AST · строки 137–139

```
138 Вызывает wprintf(L"%hs, Data: '%ls', '%ls'\n", method, s1, s2)
```

<a id="sym-1899170"></a>

## Specification::Specification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 213 · function

```
Specification::Specification(SchemaDraft d)
```

AST · строки 213–213

```
213 Инициализирует — : draft(d), oapi(kVersionNone)
213 Пустое тело функции.
```

<a id="sym-1899171"></a>

## Specification::Specification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 214 · function

```
Specification::Specification(OpenApiVersion o)
```

AST · строки 214–219

```
214 Инициализирует — : oapi(o)
215 Если (oapi == kVersion20)
215   Записывает в draft значение kDraft04
216 Иначе
216   Если (oapi == kVersion30)
216     Записывает в draft значение kDraft05
217   Иначе
217     Если (oapi == kVersion31)
217       Записывает в draft значение kDraft2020_12
218     Иначе
218       Записывает в draft значение kDraft04
```

<a id="sym-1899172"></a>

## Specification::~Specification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 220 · function

```
Specification::~Specification()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1899173"></a>

## Specification::IsSupported

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 221 · function

```
bool Specification::IsSupported() const
```

AST · строки 221–223

```
222 Возвращает ((draft >= kDraftMin && draft <= kDraftMax) && ((oapi == kVersionNone) || (oapi >= kVersionMin && oapi <= kVersionMax)))
```

<a id="sym-1899174"></a>

## internal::ISchemaValidator::~ISchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 244 · function

```
internal::ISchemaValidator::~ISchemaValidator()
```

AST · строки 244–244

```
244 Пустое тело функции.
```

<a id="sym-1899175"></a>

## internal::ISchemaValidator::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 245 · prototype

```
bool internal::ISchemaValidator::IsValid() const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899176"></a>

## internal::ISchemaValidator::SetValidateFlags

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 246 · prototype

```
void internal::ISchemaValidator::SetValidateFlags(unsigned flags)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899177"></a>

## internal::ISchemaValidator::GetValidateFlags

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 247 · prototype

```
unsigned internal::ISchemaValidator::GetValidateFlags() const
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899178"></a>

## internal::ISchemaStateFactory::~ISchemaStateFactory

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 256 · function

```
internal::ISchemaStateFactory::~ISchemaStateFactory()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1899179"></a>

## internal::ISchemaStateFactory::CreateSchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 257 · prototype

```
ISchemaValidator * internal::ISchemaStateFactory::CreateSchemaValidator(const SchemaType &,const bool inheritContinueOnErrors)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899180"></a>

## internal::ISchemaStateFactory::DestroySchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 258 · prototype

```
void internal::ISchemaStateFactory::DestroySchemaValidator(ISchemaValidator * validator)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899181"></a>

## internal::ISchemaStateFactory::CreateHasher

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 259 · prototype

```
void * internal::ISchemaStateFactory::CreateHasher()
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899182"></a>

## internal::ISchemaStateFactory::GetHashCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 260 · prototype

```
uint64_t internal::ISchemaStateFactory::GetHashCode(void * hasher)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899183"></a>

## internal::ISchemaStateFactory::DestroryHasher

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 261 · prototype

```
void internal::ISchemaStateFactory::DestroryHasher(void * hasher)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899184"></a>

## internal::ISchemaStateFactory::MallocState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 262 · prototype

```
void * internal::ISchemaStateFactory::MallocState(size_t size)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899185"></a>

## internal::ISchemaStateFactory::FreeState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 263 · prototype

```
void internal::ISchemaStateFactory::FreeState(void * p)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899186"></a>

## internal::IValidationErrorHandler::~IValidationErrorHandler

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 275 · function

```
internal::IValidationErrorHandler::~IValidationErrorHandler()
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1899187"></a>

## internal::IValidationErrorHandler::NotMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 277 · prototype

```
void internal::IValidationErrorHandler::NotMultipleOf(int64_t actual,const SValue & expected)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899188"></a>

## internal::IValidationErrorHandler::NotMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 278 · prototype

```
void internal::IValidationErrorHandler::NotMultipleOf(uint64_t actual,const SValue & expected)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899189"></a>

## internal::IValidationErrorHandler::NotMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 279 · prototype

```
void internal::IValidationErrorHandler::NotMultipleOf(double actual,const SValue & expected)
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899190"></a>

## internal::IValidationErrorHandler::AboveMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 280 · prototype

```
void internal::IValidationErrorHandler::AboveMaximum(int64_t actual,const SValue & expected,bool exclusive)
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899191"></a>

## internal::IValidationErrorHandler::AboveMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 281 · prototype

```
void internal::IValidationErrorHandler::AboveMaximum(uint64_t actual,const SValue & expected,bool exclusive)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899192"></a>

## internal::IValidationErrorHandler::AboveMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 282 · prototype

```
void internal::IValidationErrorHandler::AboveMaximum(double actual,const SValue & expected,bool exclusive)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899193"></a>

## internal::IValidationErrorHandler::BelowMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 283 · prototype

```
void internal::IValidationErrorHandler::BelowMinimum(int64_t actual,const SValue & expected,bool exclusive)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899194"></a>

## internal::IValidationErrorHandler::BelowMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 284 · prototype

```
void internal::IValidationErrorHandler::BelowMinimum(uint64_t actual,const SValue & expected,bool exclusive)
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899195"></a>

## internal::IValidationErrorHandler::BelowMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 285 · prototype

```
void internal::IValidationErrorHandler::BelowMinimum(double actual,const SValue & expected,bool exclusive)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899196"></a>

## internal::IValidationErrorHandler::TooLong

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 287 · prototype

```
void internal::IValidationErrorHandler::TooLong(const Ch * str,SizeType length,SizeType expected)
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899197"></a>

## internal::IValidationErrorHandler::TooShort

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 288 · prototype

```
void internal::IValidationErrorHandler::TooShort(const Ch * str,SizeType length,SizeType expected)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899198"></a>

## internal::IValidationErrorHandler::DoesNotMatch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 289 · prototype

```
void internal::IValidationErrorHandler::DoesNotMatch(const Ch * str,SizeType length)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899199"></a>

## internal::IValidationErrorHandler::DisallowedItem

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 291 · prototype

```
void internal::IValidationErrorHandler::DisallowedItem(SizeType index)
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899200"></a>

## internal::IValidationErrorHandler::TooFewItems

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 292 · prototype

```
void internal::IValidationErrorHandler::TooFewItems(SizeType actualCount,SizeType expectedCount)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899201"></a>

## internal::IValidationErrorHandler::TooManyItems

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 293 · prototype

```
void internal::IValidationErrorHandler::TooManyItems(SizeType actualCount,SizeType expectedCount)
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899202"></a>

## internal::IValidationErrorHandler::DuplicateItems

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 294 · prototype

```
void internal::IValidationErrorHandler::DuplicateItems(SizeType index1,SizeType index2)
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899203"></a>

## internal::IValidationErrorHandler::TooManyProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 296 · prototype

```
void internal::IValidationErrorHandler::TooManyProperties(SizeType actualCount,SizeType expectedCount)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899204"></a>

## internal::IValidationErrorHandler::TooFewProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 297 · prototype

```
void internal::IValidationErrorHandler::TooFewProperties(SizeType actualCount,SizeType expectedCount)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899205"></a>

## internal::IValidationErrorHandler::StartMissingProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 298 · prototype

```
void internal::IValidationErrorHandler::StartMissingProperties()
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899206"></a>

## internal::IValidationErrorHandler::AddMissingProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 299 · prototype

```
void internal::IValidationErrorHandler::AddMissingProperty(const SValue & name)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899207"></a>

## internal::IValidationErrorHandler::EndMissingProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 300 · prototype

```
bool internal::IValidationErrorHandler::EndMissingProperties()
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899208"></a>

## internal::IValidationErrorHandler::PropertyViolations

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 301 · prototype

```
void internal::IValidationErrorHandler::PropertyViolations(ISchemaValidator ** subvalidators,SizeType count)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899209"></a>

## internal::IValidationErrorHandler::DisallowedProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 302 · prototype

```
void internal::IValidationErrorHandler::DisallowedProperty(const Ch * name,SizeType length)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899210"></a>

## internal::IValidationErrorHandler::StartDependencyErrors

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 304 · prototype

```
void internal::IValidationErrorHandler::StartDependencyErrors()
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899211"></a>

## internal::IValidationErrorHandler::StartMissingDependentProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 305 · prototype

```
void internal::IValidationErrorHandler::StartMissingDependentProperties()
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899212"></a>

## internal::IValidationErrorHandler::AddMissingDependentProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 306 · prototype

```
void internal::IValidationErrorHandler::AddMissingDependentProperty(const SValue & targetName)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899213"></a>

## internal::IValidationErrorHandler::EndMissingDependentProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 307 · prototype

```
void internal::IValidationErrorHandler::EndMissingDependentProperties(const SValue & sourceName)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899214"></a>

## internal::IValidationErrorHandler::AddDependencySchemaError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 308 · prototype

```
void internal::IValidationErrorHandler::AddDependencySchemaError(const SValue & souceName,ISchemaValidator * subvalidator)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899215"></a>

## internal::IValidationErrorHandler::EndDependencyErrors

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 309 · prototype

```
bool internal::IValidationErrorHandler::EndDependencyErrors()
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899216"></a>

## internal::IValidationErrorHandler::DisallowedValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 311 · prototype

```
void internal::IValidationErrorHandler::DisallowedValue(const ValidateErrorCode code)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899217"></a>

## internal::IValidationErrorHandler::StartDisallowedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 312 · prototype

```
void internal::IValidationErrorHandler::StartDisallowedType()
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899218"></a>

## internal::IValidationErrorHandler::AddExpectedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 313 · prototype

```
void internal::IValidationErrorHandler::AddExpectedType(const typename SchemaType::ValueType & expectedType)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899219"></a>

## internal::IValidationErrorHandler::EndDisallowedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 314 · prototype

```
void internal::IValidationErrorHandler::EndDisallowedType(const typename SchemaType::ValueType & actualType)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899220"></a>

## internal::IValidationErrorHandler::NotAllOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 315 · prototype

```
void internal::IValidationErrorHandler::NotAllOf(ISchemaValidator ** subvalidators,SizeType count)
```

Явное объявление · строки 315–315

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899221"></a>

## internal::IValidationErrorHandler::NoneOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 316 · prototype

```
void internal::IValidationErrorHandler::NoneOf(ISchemaValidator ** subvalidators,SizeType count)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899222"></a>

## internal::IValidationErrorHandler::NotOneOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 317 · prototype

```
void internal::IValidationErrorHandler::NotOneOf(ISchemaValidator ** subvalidators,SizeType count)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899223"></a>

## internal::IValidationErrorHandler::MultipleOneOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 318 · prototype

```
void internal::IValidationErrorHandler::MultipleOneOf(SizeType index1,SizeType index2)
```

Явное объявление · строки 318–318

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899224"></a>

## internal::IValidationErrorHandler::Disallowed

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 319 · prototype

```
void internal::IValidationErrorHandler::Disallowed()
```

Явное объявление · строки 319–319

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899225"></a>

## internal::IValidationErrorHandler::DisallowedWhenWriting

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 320 · prototype

```
void internal::IValidationErrorHandler::DisallowedWhenWriting()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899226"></a>

## internal::IValidationErrorHandler::DisallowedWhenReading

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 321 · prototype

```
void internal::IValidationErrorHandler::DisallowedWhenReading()
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899227"></a>

## internal::Hasher::Hasher

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 334 · function

```
internal::Hasher::Hasher(Allocator * allocator=0,size_t stackCapacity=kDefaultSize)
```

AST · строки 334–334

```
334 Инициализирует — : stack_(allocator, stackCapacity)
334 Пустое тело функции.
```

<a id="sym-1899228"></a>

## internal::Hasher::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 336 · function

```
bool internal::Hasher::Null()
```

Возвращает результат WriteType с аргументами kNullType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 336–336

```
336 Возвращает WriteType(kNullType)
```

<a id="sym-1899229"></a>

## internal::Hasher::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 337 · function

```
bool internal::Hasher::Bool(bool b)
```

Возвращает результат WriteType с аргументами b ? kTrueType : kFalseType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–337

```
337 Возвращает WriteType(b ? kTrueType : kFalseType)
```

<a id="sym-1899230"></a>

## internal::Hasher::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 338 · function

```
bool internal::Hasher::Int(int i)
```

AST · строки 338–338

```
338 Объявляет — Number n;
338 Записывает в n.u.i значение i
338 Записывает в n.d значение static_cast<double>(i)
338 Возвращает WriteNumber(n)
```

<a id="sym-1899231"></a>

## internal::Hasher::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 339 · function

```
bool internal::Hasher::Uint(unsigned u)
```

AST · строки 339–339

```
339 Объявляет — Number n;
339 Записывает в n.u.u значение u
339 Записывает в n.d значение static_cast<double>(u)
339 Возвращает WriteNumber(n)
```

<a id="sym-1899232"></a>

## internal::Hasher::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 340 · function

```
bool internal::Hasher::Int64(int64_t i)
```

AST · строки 340–340

```
340 Объявляет — Number n;
340 Записывает в n.u.i значение i
340 Записывает в n.d значение static_cast<double>(i)
340 Возвращает WriteNumber(n)
```

<a id="sym-1899233"></a>

## internal::Hasher::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 341 · function

```
bool internal::Hasher::Uint64(uint64_t u)
```

AST · строки 341–341

```
341 Объявляет — Number n;
341 Записывает в n.u.u значение u
341 Записывает в n.d значение static_cast<double>(u)
341 Возвращает WriteNumber(n)
```

<a id="sym-1899234"></a>

## internal::Hasher::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 342 · function

```
bool internal::Hasher::Double(double d)
```

AST · строки 342–348

```
343 Объявляет — Number n;
344 Если (d < 0)
344   Записывает в n.u.i значение static_cast<int64_t>(d)
345 Иначе
345   Записывает в n.u.u значение static_cast<uint64_t>(d)
346 Записывает в n.d значение d
347 Возвращает WriteNumber(n)
```

<a id="sym-1899235"></a>

## internal::Hasher::RawNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 350 · function

```
bool internal::Hasher::RawNumber(const Ch * str,SizeType len,bool)
```

AST · строки 350–353

```
351 Вызывает WriteBuffer(kNumberType, str, len * sizeof(Ch))
352 Возвращает true
```

<a id="sym-1899236"></a>

## internal::Hasher::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 355 · function

```
bool internal::Hasher::String(const Ch * str,SizeType len,bool)
```

AST · строки 355–358

```
356 Вызывает WriteBuffer(kStringType, str, len * sizeof(Ch))
357 Возвращает true
```

<a id="sym-1899237"></a>

## internal::Hasher::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 360 · function

```
bool internal::Hasher::StartObject()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 360–360

```
360 Возвращает true
```

<a id="sym-1899238"></a>

## internal::Hasher::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 361 · function

```
bool internal::Hasher::Key(const Ch * str,SizeType len,bool copy)
```

Возвращает результат String с аргументами str, len, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–361

```
361 Возвращает String(str, len, copy)
```

<a id="sym-1899239"></a>

## internal::Hasher::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 362 · function

```
bool internal::Hasher::EndObject(SizeType memberCount)
```

AST · строки 362–371

```
363 Объявляет — uint64_t h = Hash(0, kObjectType);
364 Объявляет — uint64_t* kv = stack_.template Pop<uint64_t>(memberCount * 2);
365 Цикл — for (SizeType i = 0; i < memberCount; i++) // Issue #2205 // Hasing the key to avoid key=value cases with bug-prone zero-value hash
368   Обновляет h операцией ^= с Hash(Hash(0, kv[i * 2]), kv[i * 2 + 1])
369 Записывает в *stack_.template Push<uint64_t>() значение h
370 Возвращает true
```

<a id="sym-1899240"></a>

## internal::Hasher::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 373 · function

```
bool internal::Hasher::StartArray()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 373–373

```
373 Возвращает true
```

<a id="sym-1899241"></a>

## internal::Hasher::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 374 · function

```
bool internal::Hasher::EndArray(SizeType elementCount)
```

AST · строки 374–381

```
375 Объявляет — uint64_t h = Hash(0, kArrayType);
376 Объявляет — uint64_t* e = stack_.template Pop<uint64_t>(elementCount);
377 Цикл — for (SizeType i = 0; i < elementCount; i++)
378   Записывает в h значение Hash(h, e[i])
379 Записывает в *stack_.template Push<uint64_t>() значение h
380 Возвращает true
```

<a id="sym-1899242"></a>

## internal::Hasher::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 383 · function

```
bool internal::Hasher::IsValid() const
```

AST · строки 383–383

```
383 Возвращает stack_.GetSize() == sizeof(uint64_t)
```

<a id="sym-1899243"></a>

## internal::Hasher::GetHashCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 385 · function

```
uint64_t internal::Hasher::GetHashCode() const
```

AST · строки 385–388

```
386 Вызывает RAPIDJSON_ASSERT(IsValid())
387 Возвращает *stack_.template Top<uint64_t>()
```

<a id="sym-1899244"></a>

## internal::Hasher::WriteType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 400 · function

```
bool internal::Hasher::WriteType(Type type)
```

Возвращает результат WriteBuffer с аргументами type, 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 400–400

```
400 Возвращает WriteBuffer(type, 0, 0)
```

<a id="sym-1899245"></a>

## internal::Hasher::WriteNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 402 · function

```
bool internal::Hasher::WriteNumber(const Number & n)
```

AST · строки 402–402

```
402 Возвращает WriteBuffer(kNumberType, &n, sizeof(n))
```

<a id="sym-1899246"></a>

## internal::Hasher::WriteBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 404 · function

```
bool internal::Hasher::WriteBuffer(Type type,const void * data,size_t len)
```

AST · строки 404–412

```
406 Объявляет — uint64_t h = Hash(RAPIDJSON_UINT64_C2(0xcbf29ce4, 0x84222325), type);
407 Объявляет — const unsigned char* d = static_cast<const unsigned char*>(data);
408 Цикл — for (size_t i = 0; i < len; i++)
409   Записывает в h значение Hash(h, d[i])
410 Записывает в *stack_.template Push<uint64_t>() значение h
411 Возвращает true
```

<a id="sym-1899247"></a>

## internal::Hasher::Hash

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 414 · function

```
uint64_t internal::Hasher::Hash(uint64_t h,uint64_t d)
```

AST · строки 414–419

```
415 Объявляет — static const uint64_t kPrime = RAPIDJSON_UINT64_C2(0x00000100, 0x000001b3);
416 Обновляет h операцией ^= с d
417 Обновляет h операцией *= с kPrime
418 Возвращает h
```

<a id="sym-1899248"></a>

## internal::SchemaValidationContext::SchemaValidationContext

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 441 · function

```
internal::SchemaValidationContext::SchemaValidationContext(SchemaValidatorFactoryType & f,ErrorHandlerType & eh,const SchemaType * s,unsigned fl=0)
```

AST · строки 441–463

```
441 Инициализирует — : factory(f), error_handler(eh), schema(s), flags(fl), valueSchema(), invalidKeyword(), invalidCode(), hasher(), arrayElementHashCodes(), validators(), validatorCount(), patternPropertiesValidators(), patternPropertiesValidatorCount(), patternPropertiesSchemas(), patternPropertiesSchemaCount(), valuePatternValidatorType(kPatternValidatorOnly), propertyExist(), inArray(false), valueUniqueness(false), arrayUniqueness(false)
462 Пустое тело функции.
```

<a id="sym-1899249"></a>

## internal::SchemaValidationContext::~SchemaValidationContext

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 465 · function

```
internal::SchemaValidationContext::~SchemaValidationContext()
```

AST · строки 465–488

```
466 Если (hasher)
467   Вызывает factory.DestroryHasher(hasher)
468 Если (validators)
469   Цикл — for (SizeType i = 0; i < validatorCount; i++)
470     Если (validators[i])
471       Вызывает factory.DestroySchemaValidator(validators[i])
474   Вызывает factory.FreeState(validators)
476 Если (patternPropertiesValidators)
477   Цикл — for (SizeType i = 0; i < patternPropertiesValidatorCount; i++)
478     Если (patternPropertiesValidators[i])
479       Вызывает factory.DestroySchemaValidator(patternPropertiesValidators[i])
482   Вызывает factory.FreeState(patternPropertiesValidators)
484 Если (patternPropertiesSchemas)
485   Вызывает factory.FreeState(patternPropertiesSchemas)
486 Если (propertyExist)
487   Вызывает factory.FreeState(propertyExist)
```

<a id="sym-1899250"></a>

## internal::Schema::Schema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 532 · function

```
internal::Schema::Schema(SchemaDocumentType * schemaDocument,const PointerType & p,const ValueType & value,const ValueType & document,AllocatorType * allocator,const UriType & id=UriType ())
```

AST · строки 532–828

```
532 Инициализирует — : allocator_(allocator), uri_(schemaDocument->GetURI(), *allocator), id_(id, allocator), spec_(schemaDocument->GetSpecification()), pointer_(p, allocator), typeless_(schemaDocument->GetTypeless()), enum_(), enumCount_(), not_(), type_((1 << kTotalSchemaType) - 1), // typeless validatorCount_(), notValidatorIndex_(), properties_(), additionalPropertiesSchema_(), patternProperties_(), patternPropertyCount_(), propertyCount_(), minProperties_(), maxProperties_(SizeType(~0)), additionalProperties_(true), hasDependencies_(), hasRequired_(), hasSchemaDependencies_(), additionalItemsSchema_(), itemsList_(), itemsTuple_(), itemsTupleCount_(), minItems_(), maxItems_(SizeType(~0)), additionalItems_(true), uniqueItems_(false), pattern_(), minLength_(0), maxLength_(~SizeType(0)), exclusiveMinimum_(false), exclusiveMaximum_(false), defaultValueLength_(0), readOnly_(false), writeOnly_(false), nullable_(false)
574 Объявляет — GenericStringBuffer<EncodingType> sb;
575 Вызывает p.StringifyUriFragment(sb)
576 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Schema", sb.GetString(), id.GetString())
578 Операция — typedef typename ValueType::ConstValueIterator ConstValueIterator;
579 Операция — typedef typename ValueType::ConstMemberIterator ConstMemberIterator;
585 Если (this != typeless_)
586   Операция — typedef typename SchemaDocumentType::SchemaEntry SchemaEntry;
587   Объявляет — SchemaEntry *entry = schemaDocument->schemaMap_.template Push<SchemaEntry>();
588   Операция — new (entry) SchemaEntry(pointer_, this, true, allocator_)
589   Вызывает schemaDocument->AddSchemaRefs(this)
592 Если (!value.IsObject())
593   Завершает вызов без значения
597 Если (spec_.oapi != kVersion20 && spec_.oapi != kVersion30)
598   Если (const ValueType* v = GetMember(value, GetIdString()))
599     Если (v->IsString())
600       Объявляет — UriType local(*v, allocator);
601       Записывает в id_ значение local.Resolve(id_, allocator)
602       Вызывает RAPIDJSON_SCHEMA_PRINT(SchemaIds, id.GetString(), v->GetString(), id_.GetString())
606 Если (const ValueType* v = GetMember(value, GetTypeString()))
607   Записывает в type_ значение 0
608   Если (v->IsString())
609     Вызывает AddType(*v)
610   Иначе
610     Если (v->IsArray())
611       Цикл — for (ConstValueIterator itr = v->Begin(); itr != v->End(); ++itr)
612         Вызывает AddType(*itr)
615 Если (const ValueType* v = GetMember(value, GetEnumString()))
616   Если (v->IsArray() && v->Size() > 0)
617     Записывает в enum_ значение static_cast<uint64_t*>(allocator_->Malloc(sizeof(uint64_t) * v->Size()))
618     Цикл — for (ConstValueIterator itr = v->Begin(); itr != v->End(); ++itr)
619       Операция — typedef Hasher<EncodingType, MemoryPoolAllocator<AllocatorType> > EnumHasherType;
620       Объявляет — char buffer[256u + 24];
621       Объявляет — MemoryPoolAllocator<AllocatorType> hasherAllocator(buffer, sizeof(buffer));
622       Объявляет — EnumHasherType h(&hasherAllocator, 256);
623       Вызывает itr->Accept(h)
624       Записывает в enum_[enumCount_++] значение h.GetHashCode()
629 Если (schemaDocument)
630   Вызывает AssignIfExist(allOf_, *schemaDocument, p, value, GetAllOfString(), document)
633 Если (schemaDocument && spec_.oapi != kVersion20)
634   Вызывает AssignIfExist(anyOf_, *schemaDocument, p, value, GetAnyOfString(), document)
635   Вызывает AssignIfExist(oneOf_, *schemaDocument, p, value, GetOneOfString(), document)
637   Если (const ValueType* v = GetMember(value, GetNotString()))
638     Вызывает schemaDocument->CreateSchema(&not_, p.Append(GetNotString(), allocator_), *v, document, id_)
639     Записывает в notValidatorIndex_ значение validatorCount_
640     Операция — validatorCount_++
646 Объявляет — const ValueType* properties = GetMember(value, GetPropertiesString());
647 Объявляет — const ValueType* required = GetMember(value, GetRequiredString());
648 Объявляет — const ValueType* dependencies = GetMember(value, GetDependenciesString());
651 Объявляет — SValue allProperties(kArrayType);
653 Если (properties && properties->IsObject())
654   Цикл — for (ConstMemberIterator itr = properties->MemberBegin(); itr != properties->MemberEnd(); ++itr)
655     Вызывает AddUniqueElement(allProperties, itr->name)
657 Если (required && required->IsArray())
658   Цикл — for (ConstValueIterator itr = required->Begin(); itr != required->End(); ++itr)
659     Если (itr->IsString())
660       Вызывает AddUniqueElement(allProperties, *itr)
663 Если (spec_.oapi != kVersion20 && spec_.oapi != kVersion30)
664   Если (dependencies && dependencies->IsObject())
665     Цикл — for (ConstMemberIterator itr = dependencies->MemberBegin(); itr != dependencies->MemberEnd(); ++itr)
666       Вызывает AddUniqueElement(allProperties, itr->name)
667       Если (itr->value.IsArray())
668         Цикл — for (ConstValueIterator i = itr->value.Begin(); i != itr->value.End(); ++i)
669           Если (i->IsString())
670             Вызывает AddUniqueElement(allProperties, *i)
673 Если (allProperties.Size() > 0)
674   Записывает в propertyCount_ значение allProperties.Size()
675   Записывает в properties_ значение static_cast<Property*>(allocator_->Malloc(sizeof(Property) * propertyCount_))
676   Цикл — for (SizeType i = 0; i < propertyCount_; i++)
677     Операция — new (&properties_[i]) Property()
678     Записывает в properties_[i].name значение allProperties[i]
679     Записывает в properties_[i].schema значение typeless_
684 Если (properties && properties->IsObject())
685   Объявляет — PointerType q = p.Append(GetPropertiesString(), allocator_);
686   Цикл — for (ConstMemberIterator itr = properties->MemberBegin(); itr != properties->MemberEnd(); ++itr)
687     Объявляет — SizeType index;
688     Если (FindPropertyIndex(itr->name, &index))
689       Вызывает schemaDocument->CreateSchema(&properties_[index].schema, q.Append(itr->name, allocator_), itr->value, document, id_)
694 Если (spec_.oapi != kVersion20 && spec_.oapi != kVersion30)
695   Если (const ValueType* v = GetMember(value, GetPatternPropertiesString()))
696     Объявляет — PointerType q = p.Append(GetPatternPropertiesString(), allocator_);
697     Записывает в patternProperties_ значение static_cast<PatternProperty*>(allocator_->Malloc(sizeof(PatternProperty) * v->MemberCount()))
698     Записывает в patternPropertyCount_ значение 0
700     Цикл — for (ConstMemberIterator itr = v->MemberBegin(); itr != v->MemberEnd(); ++itr)
701       Операция — new (&patternProperties_[patternPropertyCount_]) PatternProperty()
702       Объявляет — PointerType r = q.Append(itr->name, allocator_);
703       Записывает в patternProperties_[patternPropertyCount_].pattern значение CreatePattern(itr->name, schemaDocument, r)
704       Вызывает schemaDocument->CreateSchema(&patternProperties_[patternPropertyCount_].schema, r, itr->value, document, id_)
705       Операция — patternPropertyCount_++
709 Если (required && required->IsArray())
710   Цикл — for (ConstValueIterator itr = required->Begin(); itr != required->End(); ++itr)
711     Если (itr->IsString())
712       Объявляет — SizeType index;
713       Если (FindPropertyIndex(*itr, &index))
714         Записывает в properties_[index].required значение true
715         Записывает в hasRequired_ значение true
720 Если (spec_.oapi != kVersion20 && spec_.oapi != kVersion30)
721   Если (dependencies && dependencies->IsObject())
722     Объявляет — PointerType q = p.Append(GetDependenciesString(), allocator_);
723     Записывает в hasDependencies_ значение true
724     Цикл — for (ConstMemberIterator itr = dependencies->MemberBegin(); itr != dependencies->MemberEnd(); ++itr)
725       Объявляет — SizeType sourceIndex;
726       Если (FindPropertyIndex(itr->name, &sourceIndex))
727         Если (itr->value.IsArray())
728           Записывает в properties_[sourceIndex].dependencies значение static_cast<bool*>(allocator_->Malloc(sizeof(bool) * propertyCount_))
729           Вызывает std::memset(properties_[sourceIndex].dependencies, 0, sizeof(bool)* propertyCount_)
730           Цикл — for (ConstValueIterator targetItr = itr->value.Begin(); targetItr != itr->value.End(); ++targetItr)
731             Объявляет — SizeType targetIndex;
732             Если (FindPropertyIndex(*targetItr, &targetIndex))
733               Записывает в properties_[sourceIndex].dependencies[targetIndex] значение true
736         Иначе
736           Если (itr->value.IsObject())
737             Записывает в hasSchemaDependencies_ значение true
738             Вызывает schemaDocument->CreateSchema(&properties_[sourceIndex].dependenciesSchema, q.Append(itr->name, allocator_), itr->value, document, id_)
739             Записывает в properties_[sourceIndex].dependenciesValidatorIndex значение validatorCount_
740             Операция — validatorCount_++
746 Если (const ValueType* v = GetMember(value, GetAdditionalPropertiesString()))
747   Если (v->IsBool())
748     Записывает в additionalProperties_ значение v->GetBool()
749   Иначе
749     Если (v->IsObject())
750       Вызывает schemaDocument->CreateSchema(&additionalPropertiesSchema_, p.Append(GetAdditionalPropertiesString(), allocator_), *v, document, id_)
753 Вызывает AssignIfExist(minProperties_, value, GetMinPropertiesString())
754 Вызывает AssignIfExist(maxProperties_, value, GetMaxPropertiesString())
757 Если (const ValueType* v = GetMember(value, GetItemsString()))
758   Объявляет — PointerType q = p.Append(GetItemsString(), allocator_);
759   Если (v->IsObject())
760     Вызывает schemaDocument->CreateSchema(&itemsList_, q, *v, document, id_)
761   Иначе
761     Если (v->IsArray())
762       Записывает в itemsTuple_ значение static_cast<const Schema**>(allocator_->Malloc(sizeof(const Schema*) * v->Size()))
763       Объявляет — SizeType index = 0;
764       Цикл — for (ConstValueIterator itr = v->Begin(); itr != v->End(); ++itr, index++)
765         Вызывает schemaDocument->CreateSchema(&itemsTuple_[itemsTupleCount_++], q.Append(index, allocator_), *itr, document, id_)
769 Вызывает AssignIfExist(minItems_, value, GetMinItemsString())
770 Вызывает AssignIfExist(maxItems_, value, GetMaxItemsString())
773 Если (spec_.oapi != kVersion20 && spec_.oapi != kVersion30)
774   Если (const ValueType* v = GetMember(value, GetAdditionalItemsString()))
775     Если (v->IsBool())
776       Записывает в additionalItems_ значение v->GetBool()
777     Иначе
777       Если (v->IsObject())
778         Вызывает schemaDocument->CreateSchema(&additionalItemsSchema_, p.Append(GetAdditionalItemsString(), allocator_), *v, document, id_)
781 Вызывает AssignIfExist(uniqueItems_, value, GetUniqueItemsString())
784 Вызывает AssignIfExist(minLength_, value, GetMinLengthString())
785 Вызывает AssignIfExist(maxLength_, value, GetMaxLengthString())
787 Если (const ValueType* v = GetMember(value, GetPatternString()))
788   Записывает в pattern_ значение CreatePattern(*v, schemaDocument, p.Append(GetPatternString(), allocator_))
791 Если (const ValueType* v = GetMember(value, GetMinimumString()))
792   Если (v->IsNumber())
793     Вызывает minimum_.CopyFrom(*v, *allocator_)
795 Если (const ValueType* v = GetMember(value, GetMaximumString()))
796   Если (v->IsNumber())
797     Вызывает maximum_.CopyFrom(*v, *allocator_)
799 Вызывает AssignIfExist(exclusiveMinimum_, value, GetExclusiveMinimumString())
800 Вызывает AssignIfExist(exclusiveMaximum_, value, GetExclusiveMaximumString())
802 Если (const ValueType* v = GetMember(value, GetMultipleOfString()))
803   Если (v->IsNumber() && v->GetDouble() > 0.0)
804     Вызывает multipleOf_.CopyFrom(*v, *allocator_)
807 Если (const ValueType* v = GetMember(value, GetDefaultValueString()))
808   Если (v->IsString())
809     Записывает в defaultValueLength_ значение v->GetStringLength()
814 Если (spec_.oapi != kVersionNone)
815   Вызывает AssignIfExist(readOnly_, value, GetReadOnlyString())
816 Если (spec_.oapi >= kVersion30)
817   Вызывает AssignIfExist(writeOnly_, value, GetWriteOnlyString())
818 Если (readOnly_ && writeOnly_)
819   Вызывает schemaDocument->SchemaError(kSchemaErrorReadOnlyAndWriteOnly, p)
823 Если (spec_.oapi >= kVersion30)
824   Вызывает AssignIfExist(nullable_, value, GetNullableString())
825   Если (nullable_)
826     Вызывает AddType(GetNullString())
```

<a id="sym-1899251"></a>

## internal::Schema::~Schema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 830 · function

```
internal::Schema::~Schema()
```

AST · строки 830–849

```
831 Вызывает AllocatorType::Free(enum_)
832 Если (properties_)
833   Цикл — for (SizeType i = 0; i < propertyCount_; i++)
834     Вызывает properties_[i].~Property()
835   Вызывает AllocatorType::Free(properties_)
837 Если (patternProperties_)
838   Цикл — for (SizeType i = 0; i < patternPropertyCount_; i++)
839     Вызывает patternProperties_[i].~PatternProperty()
840   Вызывает AllocatorType::Free(patternProperties_)
842 Вызывает AllocatorType::Free(itemsTuple_)
843 Ветка препроцессора — #if RAPIDJSON_SCHEMA_HAS_REGEX
844   Если (pattern_)
845     Вызывает pattern_->~RegexType()
846     Вызывает AllocatorType::Free(pattern_)
```

<a id="sym-1899252"></a>

## internal::Schema::GetURI

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 851 · function

```
const SValue & internal::Schema::GetURI() const
```

Границы Ctags · строки 851–853

```
852 Возвращает uri_
```

<a id="sym-1899253"></a>

## internal::Schema::GetId

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 855 · function

```
const UriType & internal::Schema::GetId() const
```

Границы Ctags · строки 855–857

```
856 Возвращает id_
```

<a id="sym-1899254"></a>

## internal::Schema::GetSpecification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 859 · function

```
const Specification & internal::Schema::GetSpecification() const
```

Границы Ctags · строки 859–861

```
860 Возвращает spec_
```

<a id="sym-1899255"></a>

## internal::Schema::GetPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 863 · function

```
const PointerType & internal::Schema::GetPointer() const
```

Границы Ctags · строки 863–865

```
864 Возвращает pointer_
```

<a id="sym-1899256"></a>

## internal::Schema::BeginValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 867 · function

```
bool internal::Schema::BeginValue(Context & context) const
```

AST · строки 867–897

```
868 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::BeginValue")
869 Если (context.inArray)
870   Если (uniqueItems_)
871     Записывает в context.valueUniqueness значение true
873   Если (itemsList_)
874     Записывает в context.valueSchema значение itemsList_
875   Иначе
875     Если (itemsTuple_)
876       Если (context.arrayElementIndex < itemsTupleCount_)
877         Записывает в context.valueSchema значение itemsTuple_[context.arrayElementIndex]
878       Иначе
878         Если (additionalItemsSchema_)
879           Записывает в context.valueSchema значение additionalItemsSchema_
880         Иначе
880           Если (additionalItems_)
881             Записывает в context.valueSchema значение typeless_
882           Иначе
883             Вызывает context.error_handler.DisallowedItem(context.arrayElementIndex)
885             Записывает в context.valueSchema значение typeless_
887             Операция — context.arrayElementIndex++
888             Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorAdditionalItems)
891     Иначе
892       Записывает в context.valueSchema значение typeless_
894   Операция — context.arrayElementIndex++
896 Возвращает true
```

<a id="sym-1899257"></a>

## internal::Schema::EndValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 899 · function

```
RAPIDJSON_FORCEINLINE bool internal::Schema::EndValue(Context & context) const
```

AST · строки 899–988

```
900 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::EndValue")
902 Если (context.patternPropertiesValidatorCount > 0)
903   Объявляет — bool otherValid = false;
904   Объявляет — SizeType count = context.patternPropertiesValidatorCount;
905   Если (context.objectPatternValidatorType != Context::kPatternValidatorOnly)
906     Записывает в otherValid значение context.patternPropertiesValidators[--count]->IsValid()
908   Объявляет — bool patternValid = true;
909   Цикл — for (SizeType i = 0; i < count; i++)
910     Если (!context.patternPropertiesValidators[i]->IsValid())
911       Записывает в patternValid значение false
912       Выходит из ближайшего цикла или switch — break;
915   Если (context.objectPatternValidatorType == Context::kPatternValidatorOnly)
916     Если (!patternValid)
917       Вызывает context.error_handler.PropertyViolations(context.patternPropertiesValidators, count)
918       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorPatternProperties)
921   Иначе
921     Если (context.objectPatternValidatorType == Context::kPatternValidatorWithProperty)
922       Если (!patternValid || !otherValid)
923         Вызывает context.error_handler.PropertyViolations(context.patternPropertiesValidators, count + 1)
924         Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorPatternProperties)
927     Иначе
927       Если (!patternValid && !otherValid)
928         Вызывает context.error_handler.PropertyViolations(context.patternPropertiesValidators, count + 1)
929         Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorPatternProperties)
934 Если (enum_ && context.hasher)
935   Объявляет — const uint64_t h = context.factory.GetHashCode(context.hasher);
936   Цикл — for (SizeType i = 0; i < enumCount_; i++)
937     Если (enum_[i] == h)
938       Переходит к метке — goto foundEnum;
939   Вызывает context.error_handler.DisallowedValue(kValidateErrorEnum)
940   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorEnum)
941   Операция — foundEnum:;
945 Если (context.validatorCount > 0)
946   Если (allOf_.schemas)
947     Цикл — for (SizeType i = allOf_.begin; i < allOf_.begin + allOf_.count; i++)
948       Если (!context.validators[i]->IsValid())
949         Вызывает context.error_handler.NotAllOf(&context.validators[allOf_.begin], allOf_.count)
950         Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorAllOf)
953   Если (anyOf_.schemas)
954     Цикл — for (SizeType i = anyOf_.begin; i < anyOf_.begin + anyOf_.count; i++)
955       Если (context.validators[i]->IsValid())
956         Переходит к метке — goto foundAny;
957     Вызывает context.error_handler.NoneOf(&context.validators[anyOf_.begin], anyOf_.count)
958     Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorAnyOf)
959     Операция — foundAny:;
962   Если (oneOf_.schemas)
963     Объявляет — bool oneValid = false;
964     Объявляет — SizeType firstMatch = 0;
965     Цикл — for (SizeType i = oneOf_.begin; i < oneOf_.begin + oneOf_.count; i++)
966       Если (context.validators[i]->IsValid())
967         Если (oneValid)
968           Вызывает context.error_handler.MultipleOneOf(firstMatch, i - oneOf_.begin)
969           Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorOneOfMatch)
970         Иначе
971           Записывает в oneValid значение true
972           Записывает в firstMatch значение i - oneOf_.begin
975     Если (!oneValid)
976       Вызывает context.error_handler.NotOneOf(&context.validators[oneOf_.begin], oneOf_.count)
977       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorOneOf)
981   Если (not_ && context.validators[notValidatorIndex_]->IsValid())
982     Вызывает context.error_handler.Disallowed()
983     Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorNot)
987 Возвращает true
```

<a id="sym-1899258"></a>

## internal::Schema::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 990 · function

```
bool internal::Schema::Null(Context & context) const
```

AST · строки 990–997

```
991 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Null")
992 Если (!(type_ & (1 << kNullSchemaType)))
993   Вызывает DisallowedType(context, GetNullString())
994   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
996 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899259"></a>

## internal::Schema::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 999 · function

```
bool internal::Schema::Bool(Context & context,bool b) const
```

AST · строки 999–1004

```
1000 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Bool", b)
1001 Если (!CheckBool(context, b))
1002   Возвращает false
1003 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899260"></a>

## internal::Schema::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1006 · function

```
bool internal::Schema::Int(Context & context,int i) const
```

AST · строки 1006–1011

```
1007 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Int", (int64_t)i)
1008 Если (!CheckInt(context, i))
1009   Возвращает false
1010 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899261"></a>

## internal::Schema::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1013 · function

```
bool internal::Schema::Uint(Context & context,unsigned u) const
```

AST · строки 1013–1018

```
1014 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Uint", (uint64_t)u)
1015 Если (!CheckUint(context, u))
1016   Возвращает false
1017 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899262"></a>

## internal::Schema::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1020 · function

```
bool internal::Schema::Int64(Context & context,int64_t i) const
```

AST · строки 1020–1025

```
1021 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Int64", i)
1022 Если (!CheckInt(context, i))
1023   Возвращает false
1024 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899263"></a>

## internal::Schema::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1027 · function

```
bool internal::Schema::Uint64(Context & context,uint64_t u) const
```

AST · строки 1027–1032

```
1028 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Uint64", u)
1029 Если (!CheckUint(context, u))
1030   Возвращает false
1031 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899264"></a>

## internal::Schema::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1034 · function

```
bool internal::Schema::Double(Context & context,double d) const
```

AST · строки 1034–1051

```
1035 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Double", d)
1036 Если (!(type_ & (1 << kNumberSchemaType)))
1037   Вызывает DisallowedType(context, GetNumberString())
1038   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1041 Если (!minimum_.IsNull() && !CheckDoubleMinimum(context, d))
1042   Возвращает false
1044 Если (!maximum_.IsNull() && !CheckDoubleMaximum(context, d))
1045   Возвращает false
1047 Если (!multipleOf_.IsNull() && !CheckDoubleMultipleOf(context, d))
1048   Возвращает false
1050 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899265"></a>

## internal::Schema::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1053 · function

```
bool internal::Schema::String(Context & context,const Ch * str,SizeType length,bool) const
```

AST · строки 1053–1080

```
1054 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::String", str)
1055 Если (!(type_ & (1 << kStringSchemaType)))
1056   Вызывает DisallowedType(context, GetStringString())
1057   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1060 Если (minLength_ != 0 || maxLength_ != SizeType(~0))
1061   Объявляет — SizeType count;
1062   Если (internal::CountStringCodePoint<EncodingType>(str, length, &count))
1063     Если (count < minLength_)
1064       Вызывает context.error_handler.TooShort(str, length, minLength_)
1065       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMinLength)
1067     Если (count > maxLength_)
1068       Вызывает context.error_handler.TooLong(str, length, maxLength_)
1069       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMaxLength)
1074 Если (pattern_ && !IsPatternMatch(pattern_, str, length))
1075   Вызывает context.error_handler.DoesNotMatch(str, length)
1076   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorPattern)
1079 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899266"></a>

## internal::Schema::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1082 · function

```
bool internal::Schema::StartObject(Context & context) const
```

AST · строки 1082–1102

```
1083 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::StartObject")
1084 Если (!(type_ & (1 << kObjectSchemaType)))
1085   Вызывает DisallowedType(context, GetObjectString())
1086   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1089 Если (hasDependencies_ || hasRequired_)
1090   Записывает в context.propertyExist значение static_cast<bool*>(context.factory.MallocState(sizeof(bool) * propertyCount_))
1091   Вызывает std::memset(context.propertyExist, 0, sizeof(bool) * propertyCount_)
1094 Если (patternProperties_)
1095   Объявляет — SizeType count = patternPropertyCount_ + 1;
1096   Записывает в context.patternPropertiesSchemas значение static_cast<const SchemaType**>(context.factory.MallocState(sizeof(const SchemaType*) * count))
1097   Записывает в context.patternPropertiesSchemaCount значение 0
1098   Вызывает std::memset(context.patternPropertiesSchemas, 0, sizeof(SchemaType*) * count)
1101 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899267"></a>

## internal::Schema::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1104 · function

```
bool internal::Schema::Key(Context & context,const Ch * str,SizeType len,bool) const
```

AST · строки 1104–1155

```
1105 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::Key", str)
1107 Если (patternProperties_)
1108   Записывает в context.patternPropertiesSchemaCount значение 0
1109   Цикл — for (SizeType i = 0; i < patternPropertyCount_; i++)
1110     Если (patternProperties_[i].pattern && IsPatternMatch(patternProperties_[i].pattern, str, len))
1111       Записывает в context.patternPropertiesSchemas[context.patternPropertiesSchemaCount++] значение patternProperties_[i].schema
1112       Записывает в context.valueSchema значение typeless_
1116 Объявляет — SizeType index = 0;
1117 Если (FindPropertyIndex(ValueType(str, len).Move(), &index))
1118   Если (context.patternPropertiesSchemaCount > 0)
1119     Записывает в context.patternPropertiesSchemas[context.patternPropertiesSchemaCount++] значение properties_[index].schema
1120     Записывает в context.valueSchema значение typeless_
1121     Записывает в context.valuePatternValidatorType значение Context::kPatternValidatorWithProperty
1123   Иначе
1124     Записывает в context.valueSchema значение properties_[index].schema
1126   Если (context.propertyExist)
1127     Записывает в context.propertyExist[index] значение true
1129   Возвращает true
1132 Если (additionalPropertiesSchema_)
1133   Если (context.patternPropertiesSchemaCount > 0)
1134     Записывает в context.patternPropertiesSchemas[context.patternPropertiesSchemaCount++] значение additionalPropertiesSchema_
1135     Записывает в context.valueSchema значение typeless_
1136     Записывает в context.valuePatternValidatorType значение Context::kPatternValidatorWithAdditionalProperty
1138   Иначе
1139     Записывает в context.valueSchema значение additionalPropertiesSchema_
1140   Возвращает true
1142 Иначе
1142   Если (additionalProperties_)
1143     Записывает в context.valueSchema значение typeless_
1144     Возвращает true
1147 Если (context.patternPropertiesSchemaCount == 0)
1149   Записывает в context.valueSchema значение typeless_
1150   Вызывает context.error_handler.DisallowedProperty(str, len)
1151   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorAdditionalProperties)
1154 Возвращает true
```

<a id="sym-1899268"></a>

## internal::Schema::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1157 · function

```
bool internal::Schema::EndObject(Context & context,SizeType memberCount) const
```

AST · строки 1157–1203

```
1158 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::EndObject")
1159 Если (hasRequired_)
1160   Вызывает context.error_handler.StartMissingProperties()
1161   Цикл — for (SizeType index = 0; index < propertyCount_; index++)
1162     Если (properties_[index].required && !context.propertyExist[index])
1163       Если (properties_[index].schema->defaultValueLength_ == 0 )
1164         Вызывает context.error_handler.AddMissingProperty(properties_[index].name)
1165   Если (context.error_handler.EndMissingProperties())
1166     Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorRequired)
1169 Если (memberCount < minProperties_)
1170   Вызывает context.error_handler.TooFewProperties(memberCount, minProperties_)
1171   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMinProperties)
1174 Если (memberCount > maxProperties_)
1175   Вызывает context.error_handler.TooManyProperties(memberCount, maxProperties_)
1176   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMaxProperties)
1179 Если (hasDependencies_)
1180   Вызывает context.error_handler.StartDependencyErrors()
1181   Цикл — for (SizeType sourceIndex = 0; sourceIndex < propertyCount_; sourceIndex++)
1182     Объявляет — const Property& source = properties_[sourceIndex];
1183     Если (context.propertyExist[sourceIndex])
1184       Если (source.dependencies)
1185         Вызывает context.error_handler.StartMissingDependentProperties()
1186         Цикл — for (SizeType targetIndex = 0; targetIndex < propertyCount_; targetIndex++)
1187           Если (source.dependencies[targetIndex] && !context.propertyExist[targetIndex])
1188             Вызывает context.error_handler.AddMissingDependentProperty(properties_[targetIndex].name)
1189         Вызывает context.error_handler.EndMissingDependentProperties(source.name)
1191       Иначе
1191         Если (source.dependenciesSchema)
1192           Объявляет — ISchemaValidator* dependenciesValidator = context.validators[source.dependenciesValidatorIndex];
1193           Если (!dependenciesValidator->IsValid())
1194             Вызывает context.error_handler.AddDependencySchemaError(source.name, dependenciesValidator)
1198   Если (context.error_handler.EndDependencyErrors())
1199     Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorDependencies)
1202 Возвращает true
```

<a id="sym-1899269"></a>

## internal::Schema::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1205 · function

```
bool internal::Schema::StartArray(Context & context) const
```

AST · строки 1205–1216

```
1206 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::StartArray")
1207 Записывает в context.arrayElementIndex значение 0
1208 Записывает в context.inArray значение true
1210 Если (!(type_ & (1 << kArraySchemaType)))
1211   Вызывает DisallowedType(context, GetArrayString())
1212   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1215 Возвращает CreateParallelValidator(context)
```

<a id="sym-1899270"></a>

## internal::Schema::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1218 · function

```
bool internal::Schema::EndArray(Context & context,SizeType elementCount) const
```

AST · строки 1218–1233

```
1219 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "Schema::EndArray")
1220 Записывает в context.inArray значение false
1222 Если (elementCount < minItems_)
1223   Вызывает context.error_handler.TooFewItems(elementCount, minItems_)
1224   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMinItems)
1227 Если (elementCount > maxItems_)
1228   Вызывает context.error_handler.TooManyItems(elementCount, maxItems_)
1229   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMaxItems)
1232 Возвращает true
```

<a id="sym-1899271"></a>

## internal::Schema::GetValidateErrorKeyword

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1235 · function

```
const ValueType & internal::Schema::GetValidateErrorKeyword(ValidateErrorCode validateErrorCode)
```

Границы Ctags · строки 1235–1273

```
1236 Выбор ветви — switch (validateErrorCode)
1237   Ветка kValidateErrorMultipleOf
1237     Возвращает GetMultipleOfString()
1238   Ветка kValidateErrorMaximum
1238     Возвращает GetMaximumString()
1239   Ветка kValidateErrorExclusiveMaximum
1239     Возвращает GetMaximumString()
1240   Ветка kValidateErrorMinimum
1240     Возвращает GetMinimumString()
1241   Ветка kValidateErrorExclusiveMinimum
1241     Возвращает GetMinimumString()
1243   Ветка kValidateErrorMaxLength
1243     Возвращает GetMaxLengthString()
1244   Ветка kValidateErrorMinLength
1244     Возвращает GetMinLengthString()
1245   Ветка kValidateErrorPattern
1245     Возвращает GetPatternString()
1247   Ветка kValidateErrorMaxItems
1247     Возвращает GetMaxItemsString()
1248   Ветка kValidateErrorMinItems
1248     Возвращает GetMinItemsString()
1249   Ветка kValidateErrorUniqueItems
1249     Возвращает GetUniqueItemsString()
1250   Ветка kValidateErrorAdditionalItems
1250     Возвращает GetAdditionalItemsString()
1252   Ветка kValidateErrorMaxProperties
1252     Возвращает GetMaxPropertiesString()
1253   Ветка kValidateErrorMinProperties
1253     Возвращает GetMinPropertiesString()
1254   Ветка kValidateErrorRequired
1254     Возвращает GetRequiredString()
1255   Ветка kValidateErrorAdditionalProperties
1255     Возвращает GetAdditionalPropertiesString()
1256   Ветка kValidateErrorPatternProperties
1256     Возвращает GetPatternPropertiesString()
1257   Ветка kValidateErrorDependencies
1257     Возвращает GetDependenciesString()
1259   Ветка kValidateErrorEnum
1259     Возвращает GetEnumString()
1260   Ветка kValidateErrorType
1260     Возвращает GetTypeString()
1262   Ветка kValidateErrorOneOf
1262     Возвращает GetOneOfString()
1263   Ветка kValidateErrorOneOfMatch
1263     Возвращает GetOneOfString()
1264   Ветка kValidateErrorAllOf
1264     Возвращает GetAllOfString()
1265   Ветка kValidateErrorAnyOf
1265     Возвращает GetAnyOfString()
1266   Ветка kValidateErrorNot
1266     Возвращает GetNotString()
1268   Ветка kValidateErrorReadOnly
1268     Возвращает GetReadOnlyString()
1269   Ветка kValidateErrorWriteOnly
1269     Возвращает GetWriteOnlyString()
1271   Ветка default
1271     Возвращает GetNullString()
```

<a id="sym-1899272"></a>

## internal::Schema::SchemaArray::SchemaArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1350 · function

```
internal::Schema::SchemaArray::SchemaArray()
```

AST · строки 1350–1350

```
1350 Инициализирует — : schemas(), count()
1350 Пустое тело функции.
```

<a id="sym-1899273"></a>

## internal::Schema::SchemaArray::~SchemaArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1351 · function

```
internal::Schema::SchemaArray::~SchemaArray()
```

Передаёт управление AllocatorType::Free с аргументами schemas. Сам вызов записан как отдельная инструкция.

AST · строки 1351–1351

```
1351 Вызывает AllocatorType::Free(schemas)
```

<a id="sym-1899274"></a>

## internal::Schema::AddUniqueElement

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1358 · function

```
void internal::Schema::AddUniqueElement(V1 & a,const V2 & v)
```

AST · строки 1358–1364

```
1359 Цикл — for (typename V1::ConstValueIterator itr = a.Begin(); itr != a.End(); ++itr)
1360   Если (*itr == v)
1361     Завершает вызов без значения
1362 Объявляет — V1 c(v, *allocator_);
1363 Вызывает a.PushBack(c, *allocator_)
```

<a id="sym-1899275"></a>

## internal::Schema::GetMember

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1366 · function

```
const ValueType * internal::Schema::GetMember(const ValueType & value,const ValueType & name)
```

AST · строки 1366–1369

```
1367 Объявляет — typename ValueType::ConstMemberIterator itr = value.FindMember(name);
1368 Возвращает itr != value.MemberEnd() ? &(itr->value) : 0
```

<a id="sym-1899276"></a>

## internal::Schema::AssignIfExist

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1371 · function

```
void internal::Schema::AssignIfExist(bool & out,const ValueType & value,const ValueType & name)
```

AST · строки 1371–1375

```
1372 Если (const ValueType* v = GetMember(value, name))
1373   Если (v->IsBool())
1374     Записывает в out значение v->GetBool()
```

<a id="sym-1899277"></a>

## internal::Schema::AssignIfExist

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1377 · function

```
void internal::Schema::AssignIfExist(SizeType & out,const ValueType & value,const ValueType & name)
```

AST · строки 1377–1381

```
1378 Если (const ValueType* v = GetMember(value, name))
1379   Если (v->IsUint64() && v->GetUint64() <= SizeType(~0))
1380     Записывает в out значение static_cast<SizeType>(v->GetUint64())
```

<a id="sym-1899278"></a>

## internal::Schema::AssignIfExist

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1383 · function

```
void internal::Schema::AssignIfExist(SchemaArray & out,SchemaDocumentType & schemaDocument,const PointerType & p,const ValueType & value,const ValueType & name,const ValueType & document)
```

AST · строки 1383–1396

```
1384 Если (const ValueType* v = GetMember(value, name))
1385   Если (v->IsArray() && v->Size() > 0)
1386     Объявляет — PointerType q = p.Append(name, allocator_);
1387     Записывает в out.count значение v->Size()
1388     Записывает в out.schemas значение static_cast<const Schema**>(allocator_->Malloc(out.count * sizeof(const Schema*)))
1389     Вызывает memset(out.schemas, 0, sizeof(Schema*)* out.count)
1390     Цикл — for (SizeType i = 0; i < out.count; i++)
1391       Вызывает schemaDocument.CreateSchema(&out.schemas[i], q.Append(i, allocator_), (*v)[i], document, id_)
1392     Записывает в out.begin значение validatorCount_
1393     Обновляет validatorCount_ операцией += с out.count
```

<a id="sym-1899279"></a>

## internal::Schema::CreatePattern

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1400 · function

```
RegexType * internal::Schema::CreatePattern(const ValueType & value,SchemaDocumentType * sd,const PointerType & p)
```

AST · строки 1400–1412

```
1401 Если (value.IsString())
1402   Объявляет — RegexType* r = new (allocator_->Malloc(sizeof(RegexType))) RegexType(value.GetString(), allocator_);
1403   Если (!r->IsValid())
1404     Вызывает sd->SchemaErrorValue(kSchemaErrorRegexInvalid, p, value.GetString(), value.GetStringLength())
1405     Вызывает r->~RegexType()
1406     Вызывает AllocatorType::Free(r)
1407     Записывает в r значение 0
1409   Возвращает r
1411 Возвращает 0
```

<a id="sym-1899280"></a>

## internal::Schema::IsPatternMatch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1414 · function

```
bool internal::Schema::IsPatternMatch(const RegexType * pattern,const Ch * str,SizeType)
```

AST · строки 1414–1417

```
1415 Объявляет — GenericRegexSearch<RegexType> rs(*pattern);
1416 Возвращает rs.Search(str)
```

<a id="sym-1899281"></a>

## internal::Schema::CreatePattern

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1420 · function

```
RegexType * internal::Schema::CreatePattern(const ValueType & value,SchemaDocumentType * sd,const PointerType & p)
```

AST · строки 1420–1432

```
1421 Если (value.IsString())
1422   Объявляет — RegexType *r = static_cast<RegexType*>(allocator_->Malloc(sizeof(RegexType)));
1423   Защищённый блок — try
1424     Возвращает new (r) RegexType(value.GetString(), std::size_t(value.GetStringLength()), std::regex_constants::ECMAScript)
1426     Обработчик исключения — catch (const std::regex_error& e)
1427       Вызывает sd->SchemaErrorValue(kSchemaErrorRegexInvalid, p, value.GetString(), value.GetStringLength())
1428       Вызывает AllocatorType::Free(r)
1431 Возвращает 0
```

<a id="sym-1899282"></a>

## internal::Schema::IsPatternMatch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1434 · function

```
bool internal::Schema::IsPatternMatch(const RegexType * pattern,const Ch * str,SizeType length)
```

AST · строки 1434–1437

```
1435 Объявляет — std::match_results<const Ch*> r;
1436 Возвращает std::regex_search(str, str + length, r, *pattern)
```

<a id="sym-1899283"></a>

## internal::Schema::CreatePattern

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1440 · function

```
RegexType * internal::Schema::CreatePattern(const ValueType &)
```

AST · строки 1440–1442

```
1441 Возвращает 0
```

<a id="sym-1899284"></a>

## internal::Schema::IsPatternMatch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1444 · function

```
bool internal::Schema::IsPatternMatch(const RegexType *,const Ch *,SizeType)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1444–1444

```
1444 Возвращает true
```

<a id="sym-1899285"></a>

## internal::Schema::AddType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1447 · function

```
void internal::Schema::AddType(const ValueType & type)
```

AST · строки 1447–1455

```
1448 Если (type == GetNullString() )
1448   Обновляет type_ операцией |= с 1 << kNullSchemaType
1449 Иначе
1449   Если (type == GetBooleanString())
1449     Обновляет type_ операцией |= с 1 << kBooleanSchemaType
1450   Иначе
1450     Если (type == GetObjectString() )
1450       Обновляет type_ операцией |= с 1 << kObjectSchemaType
1451     Иначе
1451       Если (type == GetArrayString() )
1451         Обновляет type_ операцией |= с 1 << kArraySchemaType
1452       Иначе
1452         Если (type == GetStringString() )
1452           Обновляет type_ операцией |= с 1 << kStringSchemaType
1453         Иначе
1453           Если (type == GetIntegerString())
1453             Обновляет type_ операцией |= с 1 << kIntegerSchemaType
1454           Иначе
1454             Если (type == GetNumberString() )
1454               Обновляет type_ операцией |= с (1 << kNumberSchemaType) | (1 << kIntegerSchemaType)
```

<a id="sym-1899286"></a>

## internal::Schema::CreateParallelValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1460 · function

```
bool internal::Schema::CreateParallelValidator(Context & context) const
```

AST · строки 1460–1501

```
1461 Если (enum_ || context.arrayUniqueness)
1462   Записывает в context.hasher значение context.factory.CreateHasher()
1464 Если (validatorCount_)
1465   Вызывает RAPIDJSON_ASSERT(context.validators == 0)
1466   Записывает в context.validators значение static_cast<ISchemaValidator**>(context.factory.MallocState(sizeof(ISchemaValidator*) * validatorCount_))
1467   Вызывает std::memset(context.validators, 0, sizeof(ISchemaValidator*) * validatorCount_)
1468   Записывает в context.validatorCount значение validatorCount_
1471   Если (allOf_.schemas)
1472     Вызывает CreateSchemaValidators(context, allOf_, false)
1474   Если (anyOf_.schemas)
1475     Вызывает CreateSchemaValidators(context, anyOf_, false)
1477   Если (oneOf_.schemas)
1478     Вызывает CreateSchemaValidators(context, oneOf_, false)
1480   Если (not_)
1481     Записывает в context.validators[notValidatorIndex_] значение context.factory.CreateSchemaValidator(*not_, false)
1483   Если (hasSchemaDependencies_)
1484     Цикл — for (SizeType i = 0; i < propertyCount_; i++)
1485       Если (properties_[i].dependenciesSchema)
1486         Записывает в context.validators[properties_[i].dependenciesValidatorIndex] значение context.factory.CreateSchemaValidator(*properties_[i].dependenciesSchema, false)
1491 Если (readOnly_ && (context.flags & kValidateWriteFlag))
1492   Вызывает context.error_handler.DisallowedWhenWriting()
1493   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorReadOnly)
1495 Если (writeOnly_ && (context.flags & kValidateReadFlag))
1496   Вызывает context.error_handler.DisallowedWhenReading()
1497   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorWriteOnly)
1500 Возвращает true
```

<a id="sym-1899287"></a>

## internal::Schema::CreateSchemaValidators

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1503 · function

```
void internal::Schema::CreateSchemaValidators(Context & context,const SchemaArray & schemas,const bool inheritContinueOnErrors) const
```

AST · строки 1503–1506

```
1504 Цикл — for (SizeType i = 0; i < schemas.count; i++)
1505   Записывает в context.validators[schemas.begin + i] значение context.factory.CreateSchemaValidator(*schemas.schemas[i], inheritContinueOnErrors)
```

<a id="sym-1899288"></a>

## internal::Schema::FindPropertyIndex

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1509 · function

```
bool internal::Schema::FindPropertyIndex(const ValueType & name,SizeType * outIndex) const
```

AST · строки 1509–1520

```
1510 Объявляет — SizeType len = name.GetStringLength();
1511 Объявляет — const Ch* str = name.GetString();
1512 Цикл — for (SizeType index = 0; index < propertyCount_; index++)
1513   Если (properties_[index].name.GetStringLength() == len && (std::memcmp(properties_[index].name.GetString(), str, sizeof(Ch) * len) == 0))
1516     Записывает в *outIndex значение index
1517     Возвращает true
1519 Возвращает false
```

<a id="sym-1899289"></a>

## internal::Schema::CheckBool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1522 · function

```
bool internal::Schema::CheckBool(Context & context,bool) const
```

AST · строки 1522–1528

```
1523 Если (!(type_ & (1 << kBooleanSchemaType)))
1524   Вызывает DisallowedType(context, GetBooleanString())
1525   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1527 Возвращает true
```

<a id="sym-1899290"></a>

## internal::Schema::CheckInt

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1530 · function

```
bool internal::Schema::CheckInt(Context & context,int64_t i) const
```

AST · строки 1530–1576

```
1531 Если (!(type_ & ((1 << kIntegerSchemaType) | (1 << kNumberSchemaType))))
1532   Вызывает DisallowedType(context, GetIntegerString())
1533   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1536 Если (!minimum_.IsNull())
1537   Если (minimum_.IsInt64())
1538     Если (exclusiveMinimum_ ? i <= minimum_.GetInt64() : i < minimum_.GetInt64())
1539       Вызывает context.error_handler.BelowMinimum(i, minimum_, exclusiveMinimum_)
1540       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMinimum_ ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum)
1543   Иначе
1543     Если (minimum_.IsUint64())
1544       Вызывает context.error_handler.BelowMinimum(i, minimum_, exclusiveMinimum_)
1545       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMinimum_ ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum)
1547     Иначе
1547       Если (!CheckDoubleMinimum(context, static_cast<double>(i)))
1548         Возвращает false
1551 Если (!maximum_.IsNull())
1552   Если (maximum_.IsInt64())
1553     Если (exclusiveMaximum_ ? i >= maximum_.GetInt64() : i > maximum_.GetInt64())
1554       Вызывает context.error_handler.AboveMaximum(i, maximum_, exclusiveMaximum_)
1555       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMaximum_ ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum)
1558   Иначе
1558     Если (maximum_.IsUint64())
1560     Иначе
1560       Если (!CheckDoubleMaximum(context, static_cast<double>(i)))
1561         Возвращает false
1564 Если (!multipleOf_.IsNull())
1565   Если (multipleOf_.IsUint64())
1566     Если (static_cast<uint64_t>(i >= 0 ? i : -i) % multipleOf_.GetUint64() != 0)
1567       Вызывает context.error_handler.NotMultipleOf(i, multipleOf_)
1568       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMultipleOf)
1571   Иначе
1571     Если (!CheckDoubleMultipleOf(context, static_cast<double>(i)))
1572       Возвращает false
1575 Возвращает true
```

<a id="sym-1899291"></a>

## internal::Schema::CheckUint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1578 · function

```
bool internal::Schema::CheckUint(Context & context,uint64_t i) const
```

AST · строки 1578–1624

```
1579 Если (!(type_ & ((1 << kIntegerSchemaType) | (1 << kNumberSchemaType))))
1580   Вызывает DisallowedType(context, GetIntegerString())
1581   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorType)
1584 Если (!minimum_.IsNull())
1585   Если (minimum_.IsUint64())
1586     Если (exclusiveMinimum_ ? i <= minimum_.GetUint64() : i < minimum_.GetUint64())
1587       Вызывает context.error_handler.BelowMinimum(i, minimum_, exclusiveMinimum_)
1588       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMinimum_ ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum)
1591   Иначе
1591     Если (minimum_.IsInt64())
1592       Операция — ;
1593     Иначе
1593       Если (!CheckDoubleMinimum(context, static_cast<double>(i)))
1594         Возвращает false
1597 Если (!maximum_.IsNull())
1598   Если (maximum_.IsUint64())
1599     Если (exclusiveMaximum_ ? i >= maximum_.GetUint64() : i > maximum_.GetUint64())
1600       Вызывает context.error_handler.AboveMaximum(i, maximum_, exclusiveMaximum_)
1601       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMaximum_ ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum)
1604   Иначе
1604     Если (maximum_.IsInt64())
1605       Вызывает context.error_handler.AboveMaximum(i, maximum_, exclusiveMaximum_)
1606       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMaximum_ ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum)
1608     Иначе
1608       Если (!CheckDoubleMaximum(context, static_cast<double>(i)))
1609         Возвращает false
1612 Если (!multipleOf_.IsNull())
1613   Если (multipleOf_.IsUint64())
1614     Если (i % multipleOf_.GetUint64() != 0)
1615       Вызывает context.error_handler.NotMultipleOf(i, multipleOf_)
1616       Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMultipleOf)
1619   Иначе
1619     Если (!CheckDoubleMultipleOf(context, static_cast<double>(i)))
1620       Возвращает false
1623 Возвращает true
```

<a id="sym-1899292"></a>

## internal::Schema::CheckDoubleMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1626 · function

```
bool internal::Schema::CheckDoubleMinimum(Context & context,double d) const
```

AST · строки 1626–1632

```
1627 Если (exclusiveMinimum_ ? d <= minimum_.GetDouble() : d < minimum_.GetDouble())
1628   Вызывает context.error_handler.BelowMinimum(d, minimum_, exclusiveMinimum_)
1629   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMinimum_ ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum)
1631 Возвращает true
```

<a id="sym-1899293"></a>

## internal::Schema::CheckDoubleMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1634 · function

```
bool internal::Schema::CheckDoubleMaximum(Context & context,double d) const
```

AST · строки 1634–1640

```
1635 Если (exclusiveMaximum_ ? d >= maximum_.GetDouble() : d > maximum_.GetDouble())
1636   Вызывает context.error_handler.AboveMaximum(d, maximum_, exclusiveMaximum_)
1637   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(exclusiveMaximum_ ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum)
1639 Возвращает true
```

<a id="sym-1899294"></a>

## internal::Schema::CheckDoubleMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1642 · function

```
bool internal::Schema::CheckDoubleMultipleOf(Context & context,double d) const
```

AST · строки 1642–1655

```
1643 Объявляет — double a = std::abs(d), b = std::abs(multipleOf_.GetDouble());
1644 Объявляет — double q = a / b;
1645 Объявляет — double qRounded = std::floor(q + 0.5);
1646 Объявляет — double scaledEpsilon = (q + qRounded) * std::numeric_limits<double>::epsilon();
1647 Объявляет — double difference = std::abs(qRounded - q);
1648 Объявляет — bool isMultiple = (difference <= scaledEpsilon) || (difference < std::numeric_limits<double>::min());
1650 Если (!isMultiple)
1651   Вызывает context.error_handler.NotMultipleOf(d, multipleOf_)
1652   Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorMultipleOf)
1654 Возвращает true
```

<a id="sym-1899295"></a>

## internal::Schema::DisallowedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1657 · function

```
void internal::Schema::DisallowedType(Context & context,const ValueType & actualType) const
```

AST · строки 1657–1671

```
1658 Объявляет — ErrorHandler& eh = context.error_handler;
1659 Вызывает eh.StartDisallowedType()
1661 Если (type_ & (1 << kNullSchemaType))
1661   Вызывает eh.AddExpectedType(GetNullString())
1662 Если (type_ & (1 << kBooleanSchemaType))
1662   Вызывает eh.AddExpectedType(GetBooleanString())
1663 Если (type_ & (1 << kObjectSchemaType))
1663   Вызывает eh.AddExpectedType(GetObjectString())
1664 Если (type_ & (1 << kArraySchemaType))
1664   Вызывает eh.AddExpectedType(GetArrayString())
1665 Если (type_ & (1 << kStringSchemaType))
1665   Вызывает eh.AddExpectedType(GetStringString())
1667 Если (type_ & (1 << kNumberSchemaType))
1667   Вызывает eh.AddExpectedType(GetNumberString())
1668 Иначе
1668   Если (type_ & (1 << kIntegerSchemaType))
1668     Вызывает eh.AddExpectedType(GetIntegerString())
1670 Вызывает eh.EndDisallowedType(actualType)
```

<a id="sym-1899296"></a>

## internal::Schema::Property::Property

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1674 · function

```
internal::Schema::Property::Property()
```

AST · строки 1674–1674

```
1674 Инициализирует — : schema(), dependenciesSchema(), dependenciesValidatorIndex(), dependencies(), required(false)
1674 Пустое тело функции.
```

<a id="sym-1899297"></a>

## internal::Schema::Property::~Property

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1675 · function

```
internal::Schema::Property::~Property()
```

Передаёт управление AllocatorType::Free с аргументами dependencies. Сам вызов записан как отдельная инструкция.

AST · строки 1675–1675

```
1675 Вызывает AllocatorType::Free(dependencies)
```

<a id="sym-1899298"></a>

## internal::Schema::PatternProperty::PatternProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1685 · function

```
internal::Schema::PatternProperty::PatternProperty()
```

AST · строки 1685–1685

```
1685 Инициализирует — : schema(), pattern()
1685 Пустое тело функции.
```

<a id="sym-1899299"></a>

## internal::Schema::PatternProperty::~PatternProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1686 · function

```
internal::Schema::PatternProperty::~PatternProperty()
```

AST · строки 1686–1691

```
1687 Если (pattern)
1688   Вызывает pattern->~RegexType()
1689   Вызывает AllocatorType::Free(pattern)
```

<a id="sym-1899300"></a>

## internal::TokenHelper::AppendIndexToken

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1752 · function

```
RAPIDJSON_FORCEINLINE void internal::TokenHelper::AppendIndexToken(Stack & documentStack,SizeType index)
```

AST · строки 1752–1758

```
1753 Записывает в *documentStack.template Push<Ch>() значение '/'
1754 Объявляет — char buffer[21];
1755 Объявляет — size_t length = static_cast<size_t>((sizeof(SizeType) == 4 ? u32toa(index, buffer) : u64toa(index, buffer)) - buffer);
1756 Цикл — for (size_t i = 0; i < length; i++)
1757   Записывает в *documentStack.template Push<Ch>() значение static_cast<Ch>(buffer[i])
```

<a id="sym-1899301"></a>

## internal::TokenHelper::AppendIndexToken

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1764 · function

```
RAPIDJSON_FORCEINLINE void internal::TokenHelper::AppendIndexToken(Stack & documentStack,SizeType index)
```

AST · строки 1764–1777

```
1765 Если (sizeof(SizeType) == 4)
1766   Объявляет — char *buffer = documentStack.template Push<char>(1 + 10);
1767   Записывает в *buffer++ значение '/'
1768   Объявляет — const char* end = internal::u32toa(index, buffer);
1769   Вызывает documentStack.template Pop<char>(static_cast<size_t>(10 - (end - buffer)))
1771 Иначе
1772   Объявляет — char *buffer = documentStack.template Push<char>(1 + 20);
1773   Записывает в *buffer++ значение '/'
1774   Объявляет — const char* end = internal::u64toa(index, buffer);
1775   Вызывает documentStack.template Pop<char>(static_cast<size_t>(20 - (end - buffer)))
```

<a id="sym-1899302"></a>

## IGenericRemoteSchemaDocumentProvider::~IGenericRemoteSchemaDocumentProvider

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1792 · function

```
IGenericRemoteSchemaDocumentProvider::~IGenericRemoteSchemaDocumentProvider()
```

AST · строки 1792–1792

```
1792 Пустое тело функции.
```

<a id="sym-1899303"></a>

## IGenericRemoteSchemaDocumentProvider::GetRemoteDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1793 · prototype

```
const SchemaDocumentType * IGenericRemoteSchemaDocumentProvider::GetRemoteDocument(const Ch * uri,SizeType length)
```

Явное объявление · строки 1793–1793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1899304"></a>

## IGenericRemoteSchemaDocumentProvider::GetRemoteDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1794 · function

```
const SchemaDocumentType * IGenericRemoteSchemaDocumentProvider::GetRemoteDocument(const GenericUri<ValueType,AllocatorType> uri,Specification & spec)
```

AST · строки 1794–1800

```
1797 Операция — (void)spec
1799 Возвращает GetRemoteDocument(uri.GetBaseString(), uri.GetBaseStringLength())
```

<a id="sym-1899305"></a>

## GenericSchemaDocument::GenericSchemaDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1844 · function

```
GenericSchemaDocument::GenericSchemaDocument(const ValueType & document,const Ch * uri=0,SizeType uriLength=0,IRemoteSchemaDocumentProviderType * remoteProvider=0,Allocator * allocator=0,const PointerType & pointer=PointerType (),const Specification & spec=Specification (kDraft04))
```

AST · строки 1844–1893

```
1847 Инициализирует — : remoteProvider_(remoteProvider), allocator_(allocator), ownAllocator_(), root_(), typeless_(), schemaMap_(allocator, kInitialSchemaMapSize), schemaRef_(allocator, kInitialSchemaRefSize), spec_(spec), error_(kObjectType), currentError_()
1859 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaDocument::GenericSchemaDocument")
1860 Если (!allocator_)
1861   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
1863 Объявляет — Ch noUri[1] = {0};
1864 Вызывает uri_.SetString(uri ? uri : noUri, uriLength, *allocator_)
1865 Записывает в docId_ значение UriType(uri_, allocator_)
1867 Записывает в typeless_ значение static_cast<SchemaType*>(allocator_->Malloc(sizeof(SchemaType)))
1868 Операция — new (typeless_) SchemaType(this, PointerType(), ValueType(kObjectType).Move(), ValueType(kObjectType).Move(), allocator_, docId_)
1872 Вызывает SetSchemaSpecification(document)
1877 Записывает в root_ значение typeless_
1878 Если (pointer.GetTokenCount() == 0)
1879   Вызывает CreateSchemaRecursive(&root_, pointer, document, document, docId_)
1881 Иначе
1881   Если (const ValueType* v = pointer.Get(document))
1882     Вызывает CreateSchema(&root_, pointer, *v, document, docId_)
1884   Иначе
1885     Объявляет — GenericStringBuffer<EncodingType> sb;
1886     Вызывает pointer.StringifyUriFragment(sb)
1887     Вызывает SchemaErrorValue(kSchemaErrorStartUnknown, PointerType(), sb.GetString(), static_cast<SizeType>(sb.GetSize() / sizeof(Ch)))
1890 Вызывает RAPIDJSON_ASSERT(root_ != 0)
1892 Вызывает schemaRef_.ShrinkToFit()
```

<a id="sym-1899306"></a>

## GenericSchemaDocument::GenericSchemaDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1897 · function

```
GenericSchemaDocument::GenericSchemaDocument(GenericSchemaDocument && rhs)
```

AST · строки 1897–1915

```
1897 Инициализирует — : remoteProvider_(rhs.remoteProvider_), allocator_(rhs.allocator_), ownAllocator_(rhs.ownAllocator_), root_(rhs.root_), typeless_(rhs.typeless_), schemaMap_(std::move(rhs.schemaMap_)), schemaRef_(std::move(rhs.schemaRef_)), uri_(std::move(rhs.uri_)), docId_(std::move(rhs.docId_)), spec_(rhs.spec_), error_(std::move(rhs.error_)), currentError_(std::move(rhs.currentError_))
1911 Записывает в rhs.remoteProvider_ значение 0
1912 Записывает в rhs.allocator_ значение 0
1913 Записывает в rhs.ownAllocator_ значение 0
1914 Записывает в rhs.typeless_ значение 0
```

<a id="sym-1899307"></a>

## GenericSchemaDocument::~GenericSchemaDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1919 · function

```
GenericSchemaDocument::~GenericSchemaDocument()
```

AST · строки 1919–1934

```
1920 Цикл с условием — while (!schemaMap_.Empty())
1921   Вызывает schemaMap_.template Pop<SchemaEntry>(1)->~SchemaEntry()
1923 Если (typeless_)
1924   Вызывает typeless_->~SchemaType()
1925   Вызывает Allocator::Free(typeless_)
1929 Вызывает uri_.SetNull()
1930 Вызывает error_.SetNull()
1931 Вызывает currentError_.SetNull()
1933 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1899308"></a>

## GenericSchemaDocument::GetURI

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1936 · function

```
const GValue & GenericSchemaDocument::GetURI() const
```

Границы Ctags · строки 1936–1936

```
1936 Возвращает uri_
```

<a id="sym-1899309"></a>

## GenericSchemaDocument::GetSpecification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1938 · function

```
const Specification & GenericSchemaDocument::GetSpecification() const
```

Границы Ctags · строки 1938–1938

```
1938 Возвращает spec_
```

<a id="sym-1899310"></a>

## GenericSchemaDocument::IsSupportedSpecification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1939 · function

```
bool GenericSchemaDocument::IsSupportedSpecification() const
```

Возвращает результат spec_.IsSupported без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1939–1939

```
1939 Возвращает spec_.IsSupported()
```

<a id="sym-1899311"></a>

## GenericSchemaDocument::GetSpecification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1943 · function

```
const Specification GenericSchemaDocument::GetSpecification(const ValueType & document)
```

AST · строки 1943–1953

```
1944 Объявляет — SchemaDraft draft = GetSchemaDraft(document);
1945 Если (draft != kDraftNone)
1946   Возвращает Specification(draft)
1947 Иначе
1948   Объявляет — OpenApiVersion oapi = GetOpenApiVersion(document);
1949   Если (oapi != kVersionNone)
1950     Возвращает Specification(oapi)
1952 Возвращает Specification(kDraftNone)
```

<a id="sym-1899312"></a>

## GenericSchemaDocument::GetRoot

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1956 · function

```
const SchemaType & GenericSchemaDocument::GetRoot() const
```

Границы Ctags · строки 1956–1956

```
1956 Возвращает *root_
```

<a id="sym-1899313"></a>

## GenericSchemaDocument::GetError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1959 · function

```
GValue & GenericSchemaDocument::GetError()
```

Границы Ctags · строки 1959–1959

```
1959 Возвращает error_
```

<a id="sym-1899314"></a>

## GenericSchemaDocument::GetError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1960 · function

```
const GValue & GenericSchemaDocument::GetError() const
```

Границы Ctags · строки 1960–1960

```
1960 Возвращает error_
```

<a id="sym-1899315"></a>

## GenericSchemaDocument::GetSchemaErrorKeyword

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1962 · function

```
const StringRefType & GenericSchemaDocument::GetSchemaErrorKeyword(SchemaErrorCode schemaErrorCode)
```

Границы Ctags · строки 1962–1979

```
1963 Выбор ветви — switch (schemaErrorCode)
1964   Ветка kSchemaErrorStartUnknown
1964     Возвращает GetStartUnknownString()
1965   Ветка kSchemaErrorRefPlainName
1965     Возвращает GetRefPlainNameString()
1966   Ветка kSchemaErrorRefInvalid
1966     Возвращает GetRefInvalidString()
1967   Ветка kSchemaErrorRefPointerInvalid
1967     Возвращает GetRefPointerInvalidString()
1968   Ветка kSchemaErrorRefUnknown
1968     Возвращает GetRefUnknownString()
1969   Ветка kSchemaErrorRefCyclical
1969     Возвращает GetRefCyclicalString()
1970   Ветка kSchemaErrorRefNoRemoteProvider
1970     Возвращает GetRefNoRemoteProviderString()
1971   Ветка kSchemaErrorRefNoRemoteSchema
1971     Возвращает GetRefNoRemoteSchemaString()
1972   Ветка kSchemaErrorRegexInvalid
1972     Возвращает GetRegexInvalidString()
1973   Ветка kSchemaErrorSpecUnknown
1973     Возвращает GetSpecUnknownString()
1974   Ветка kSchemaErrorSpecUnsupported
1974     Возвращает GetSpecUnsupportedString()
1975   Ветка kSchemaErrorSpecIllegal
1975     Возвращает GetSpecIllegalString()
1976   Ветка kSchemaErrorReadOnlyAndWriteOnly
1976     Возвращает GetReadOnlyAndWriteOnlyString()
1977   Ветка default
1977     Возвращает GetNullString()
```

<a id="sym-1899316"></a>

## GenericSchemaDocument::SchemaError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1982 · function

```
void GenericSchemaDocument::SchemaError(const SchemaErrorCode code,const PointerType & location)
```

AST · строки 1982–1985

```
1983 Записывает в currentError_ значение GValue(kObjectType)
1984 Вызывает AddCurrentError(code, location)
```

<a id="sym-1899317"></a>

## GenericSchemaDocument::SchemaErrorValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1988 · function

```
void GenericSchemaDocument::SchemaErrorValue(const SchemaErrorCode code,const PointerType & location,const Ch * value,SizeType length)
```

AST · строки 1988–1992

```
1989 Записывает в currentError_ значение GValue(kObjectType)
1990 Вызывает currentError_.AddMember(GetValueString(), GValue(value, length, *allocator_).Move(), *allocator_)
1991 Вызывает AddCurrentError(code, location)
```

<a id="sym-1899318"></a>

## GenericSchemaDocument::SchemaErrorPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 1995 · function

```
void GenericSchemaDocument::SchemaErrorPointer(const SchemaErrorCode code,const PointerType & location,const Ch * value,SizeType length,const PointerType & pointer)
```

AST · строки 1995–2000

```
1996 Записывает в currentError_ значение GValue(kObjectType)
1997 Вызывает currentError_.AddMember(GetValueString(), GValue(value, length, *allocator_).Move(), *allocator_)
1998 Вызывает currentError_.AddMember(GetOffsetString(), static_cast<SizeType>(pointer.GetParseErrorOffset() / sizeof(Ch)), *allocator_)
1999 Вызывает AddCurrentError(code, location)
```

<a id="sym-1899319"></a>

## GenericSchemaDocument::GenericSchemaDocument

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2004 · prototype

```
GenericSchemaDocument::GenericSchemaDocument(const GenericSchemaDocument &)
```

Комментарий исходника

```
! Prohibit copying
```

<a id="sym-1899320"></a>

## GenericSchemaDocument::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2006 · prototype

```
GenericSchemaDocument & GenericSchemaDocument::operator =(const GenericSchemaDocument &)
```

Комментарий исходника

```
! Prohibit assignment
```

<a id="sym-1899321"></a>

## GenericSchemaDocument::SchemaEntry::SchemaEntry

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2011 · function

```
GenericSchemaDocument::SchemaEntry::SchemaEntry(const PointerType & p,SchemaType * s,bool o,Allocator * allocator)
```

AST · строки 2011–2011

```
2011 Инициализирует — : pointer(p, allocator), schema(s), owned(o)
2011 Пустое тело функции.
```

<a id="sym-1899322"></a>

## GenericSchemaDocument::SchemaEntry::~SchemaEntry

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2012 · function

```
GenericSchemaDocument::SchemaEntry::~SchemaEntry()
```

AST · строки 2012–2017

```
2013 Если (owned)
2014   Вызывает schema->~SchemaType()
2015   Вызывает Allocator::Free(schema)
```

<a id="sym-1899323"></a>

## GenericSchemaDocument::AddErrorInstanceLocation

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2023 · function

```
void GenericSchemaDocument::AddErrorInstanceLocation(GValue & result,const PointerType & location)
```

AST · строки 2023–2028

```
2024 Объявляет — GenericStringBuffer<EncodingType> sb;
2025 Вызывает location.StringifyUriFragment(sb)
2026 Объявляет — GValue instanceRef(sb.GetString(), static_cast<SizeType>(sb.GetSize() / sizeof(Ch)), *allocator_);
2027 Вызывает result.AddMember(GetInstanceRefString(), instanceRef, *allocator_)
```

<a id="sym-1899324"></a>

## GenericSchemaDocument::AddError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2030 · function

```
void GenericSchemaDocument::AddError(GValue & keyword,GValue & error)
```

AST · строки 2030–2042

```
2031 Объявляет — typename GValue::MemberIterator member = error_.FindMember(keyword);
2032 Если (member == error_.MemberEnd())
2033   Вызывает error_.AddMember(keyword, error, *allocator_)
2034 Иначе
2035   Если (member->value.IsObject())
2036     Объявляет — GValue errors(kArrayType);
2037     Вызывает errors.PushBack(member->value, *allocator_)
2038     Записывает в member->value значение errors
2040   Вызывает member->value.PushBack(error, *allocator_)
```

<a id="sym-1899325"></a>

## GenericSchemaDocument::AddCurrentError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2044 · function

```
void GenericSchemaDocument::AddCurrentError(const SchemaErrorCode code,const PointerType & location)
```

AST · строки 2044–2049

```
2045 Вызывает RAPIDJSON_SCHEMA_PRINT(InvalidKeyword, GetSchemaErrorKeyword(code))
2046 Вызывает currentError_.AddMember(GetErrorCodeString(), code, *allocator_)
2047 Вызывает AddErrorInstanceLocation(currentError_, location)
2048 Вызывает AddError(GValue(GetSchemaErrorKeyword(code)).Move(), currentError_)
```

<a id="sym-1899326"></a>

## GenericSchemaDocument::GetSchemaDraft

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2081 · function

```
GenericSchemaDocument::GetSchemaDraft(const ValueType & document)
```

AST · строки 2081–2111

```
2082 Объявляет — static const Ch kDraft03String[] = { 'h', 't', 't', 'p', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '-', '0', '3', '/', 's', 'c', 'h', 'e', 'm', 'a', '#', '\0' };
2083 Объявляет — static const Ch kDraft04String[] = { 'h', 't', 't', 'p', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '-', '0', '4', '/', 's', 'c', 'h', 'e', 'm', 'a', '#', '\0' };
2084 Объявляет — static const Ch kDraft05String[] = { 'h', 't', 't', 'p', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '-', '0', '5', '/', 's', 'c', 'h', 'e', 'm', 'a', '#', '\0' };
2085 Объявляет — static const Ch kDraft06String[] = { 'h', 't', 't', 'p', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '-', '0', '6', '/', 's', 'c', 'h', 'e', 'm', 'a', '#', '\0' };
2086 Объявляет — static const Ch kDraft07String[] = { 'h', 't', 't', 'p', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '-', '0', '7', '/', 's', 'c', 'h', 'e', 'm', 'a', '#', '\0' };
2087 Объявляет — static const Ch kDraft2019_09String[] = { 'h', 't', 't', 'p', 's', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '/', '2', '0', '1', '9', '-', '0', '9', '/', 's', 'c', 'h', 'e', 'm', 'a', '\0' };
2088 Объявляет — static const Ch kDraft2020_12String[] = { 'h', 't', 't', 'p', 's', ':', '/', '/', 'j', 's', 'o', 'n', '-', 's', 'c', 'h', 'e', 'm', 'a', '.', 'o', 'r', 'g', '/', 'd', 'r', 'a', 'f', 't', '/', '2', '0', '2', '0', '-', '1', '2', '/', 's', 'c', 'h', 'e', 'm', 'a', '\0' };
2090 Если (!document.IsObject())
2091   Возвращает kDraftNone
2095 Объявляет — typename ValueType::ConstMemberIterator itr = document.FindMember(SchemaType::GetSchemaString());
2096 Если (itr != document.MemberEnd())
2097   Если (!itr->value.IsString())
2097     Возвращает kDraftUnknown
2098   Объявляет — const UriType draftUri(itr->value);
2100   Если (draftUri.Match(UriType(kDraft04String), false))
2100     Возвращает kDraft04
2101   Если (draftUri.Match(UriType(kDraft05String), false))
2101     Возвращает kDraft05
2102   Если (draftUri.Match(UriType(kDraft06String), false))
2102     Возвращает kDraft06
2103   Если (draftUri.Match(UriType(kDraft07String), false))
2103     Возвращает kDraft07
2104   Если (draftUri.Match(UriType(kDraft03String), false))
2104     Возвращает kDraft03
2105   Если (draftUri.Match(UriType(kDraft2019_09String), false))
2105     Возвращает kDraft2019_09
2106   Если (draftUri.Match(UriType(kDraft2020_12String), false))
2106     Возвращает kDraft2020_12
2107   Возвращает kDraftUnknown
2110 Возвращает kDraftNone
```

<a id="sym-1899327"></a>

## GenericSchemaDocument::GetOpenApiVersion

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2115 · function

```
OpenApiVersion GenericSchemaDocument::GetOpenApiVersion(const ValueType & document)
```

AST · строки 2115–2140

```
2116 Объявляет — static const Ch kVersion20String[] = { '2', '.', '0', '\0' };
2117 Объявляет — static const Ch kVersion30String[] = { '3', '.', '0', '.', '\0' };
2118 Объявляет — static const Ch kVersion31String[] = { '3', '.', '1', '.', '\0' };
2119 Объявляет — static SizeType len = internal::StrLen<Ch>(kVersion30String);
2121 Если (!document.IsObject())
2122   Возвращает kVersionNone
2126 Объявляет — typename ValueType::ConstMemberIterator itr = document.FindMember(SchemaType::GetSwaggerString());
2127 Если (itr == document.MemberEnd())
2127   Записывает в itr значение document.FindMember(SchemaType::GetOpenApiString())
2128 Если (itr != document.MemberEnd())
2129   Если (!itr->value.IsString())
2129     Возвращает kVersionUnknown
2130   Объявляет — const ValueType kVersion20Value(kVersion20String);
2131   Если (kVersion20Value == itr->value)
2131     Возвращает kVersion20
2132   Объявляет — const ValueType kVersion30Value(kVersion30String);
2133   Если (itr->value.GetStringLength() > len && kVersion30Value == ValueType(itr->value.GetString(), len))
2133     Возвращает kVersion30
2134   Объявляет — const ValueType kVersion31Value(kVersion31String);
2135   Если (itr->value.GetStringLength() > len && kVersion31Value == ValueType(itr->value.GetString(), len))
2135     Возвращает kVersion31
2136   Возвращает kVersionUnknown
2139 Возвращает kVersionNone
```

<a id="sym-1899328"></a>

## GenericSchemaDocument::SetSchemaSpecification

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2144 · function

```
void GenericSchemaDocument::SetSchemaSpecification(const ValueType & document)
```

AST · строки 2144–2161

```
2146 Объявляет — SchemaDraft docDraft = GetSchemaDraft(document);
2147 Объявляет — OpenApiVersion docOapi = GetOpenApiVersion(document);
2149 Если (docDraft != kDraftNone && docOapi != kVersionNone)
2150   Вызывает SchemaError(kSchemaErrorSpecIllegal, PointerType())
2152 Если (docDraft != kDraftNone)
2153   Записывает в spec_ значение Specification(docDraft)
2154 Иначе
2154   Если (docOapi != kVersionNone)
2155     Записывает в spec_ значение Specification(docOapi)
2157 Если (spec_.draft == kDraftUnknown || spec_.oapi == kVersionUnknown)
2158   Вызывает SchemaError(kSchemaErrorSpecUnknown, PointerType())
2159 Иначе
2159   Если (!spec_.IsSupported())
2160     Вызывает SchemaError(kSchemaErrorSpecUnsupported, PointerType())
```

<a id="sym-1899329"></a>

## GenericSchemaDocument::CreateSchemaRecursive

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2164 · function

```
void GenericSchemaDocument::CreateSchemaRecursive(const SchemaType ** schema,const PointerType & pointer,const ValueType & v,const ValueType & document,const UriType & id)
```

AST · строки 2164–2174

```
2165 Если (v.GetType() == kObjectType)
2166   Объявляет — UriType newid = UriType(CreateSchema(schema, pointer, v, document, id), allocator_);
2168   Цикл — for (typename ValueType::ConstMemberIterator itr = v.MemberBegin(); itr != v.MemberEnd(); ++itr)
2169     Вызывает CreateSchemaRecursive(0, pointer.Append(itr->name, allocator_), itr->value, document, newid)
2171 Иначе
2171   Если (v.GetType() == kArrayType)
2172     Цикл — for (SizeType i = 0; i < v.Size(); i++)
2173       Вызывает CreateSchemaRecursive(0, pointer.Append(i, allocator_), v[i], document, id)
```

<a id="sym-1899330"></a>

## GenericSchemaDocument::CreateSchema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2177 · function

```
const UriType & GenericSchemaDocument::CreateSchema(const SchemaType ** schema,const PointerType & pointer,const ValueType & v,const ValueType & document,const UriType & id)
```

Границы Ctags · строки 2177–2202

```
2178 Вызывает RAPIDJSON_ASSERT(pointer.IsValid())
2179 Объявляет — GenericStringBuffer<EncodingType> sb;
2180 Вызывает pointer.StringifyUriFragment(sb)
2181 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaDocument::CreateSchema", sb.GetString(), id.GetString())
2182 Если (v.IsObject())
2183   Если (const SchemaType* sc = GetSchema(pointer))
2184     Если (schema)
2185       Записывает в *schema значение sc
2186     Вызывает AddSchemaRefs(const_cast<SchemaType*>(sc))
2188   Иначе
2188     Если (!HandleRefSchema(pointer, schema, v, document, id))
2190       Объявляет — SchemaType* s = new (allocator_->Malloc(sizeof(SchemaType))) SchemaType(this, pointer, v, document, allocator_, id);
2191       Если (schema)
2192         Записывает в *schema значение s
2193       Возвращает s->GetId()
2196 Иначе
2197   Если (schema)
2198     Записывает в *schema значение typeless_
2199   Вызывает AddSchemaRefs(typeless_)
2201 Возвращает id
```

<a id="sym-1899331"></a>

## GenericSchemaDocument::HandleRefSchema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2206 · function

```
bool GenericSchemaDocument::HandleRefSchema(const PointerType & source,const SchemaType ** schema,const ValueType & v,const ValueType & document,const UriType & id)
```

AST · строки 2206–2319

```
2207 Объявляет — typename ValueType::ConstMemberIterator itr = v.FindMember(SchemaType::GetRefString());
2208 Если (itr == v.MemberEnd())
2209   Возвращает false
2211 Объявляет — GenericStringBuffer<EncodingType> sb;
2212 Вызывает source.StringifyUriFragment(sb)
2213 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaDocument::HandleRefSchema", sb.GetString(), id.GetString())
2215 Операция — new (schemaRef_.template Push<SchemaRefPtr>()) SchemaRefPtr(&source)
2217 Если (itr->value.IsString())
2218   Объявляет — SizeType len = itr->value.GetStringLength();
2219   Если (len == 0)
2220     Вызывает SchemaError(kSchemaErrorRefInvalid, source)
2221   Иначе
2223     Объявляет — UriType scopeId = UriType(id, allocator_);
2224     Объявляет — UriType ref = UriType(itr->value, allocator_).Resolve(scopeId, allocator_);
2225     Вызывает RAPIDJSON_SCHEMA_PRINT(SchemaIds, id.GetString(), itr->value.GetString(), ref.GetString())
2228     Объявляет — PointerType basePointer = PointerType();
2229     Объявляет — const ValueType *base = FindId(document, ref, basePointer, docId_, false);
2230     Если (!base)
2232       Если (!remoteProvider_)
2233         Вызывает SchemaError(kSchemaErrorRefNoRemoteProvider, source)
2234       Иначе
2235         Если (const GenericSchemaDocument* remoteDocument = remoteProvider_->GetRemoteDocument(ref, spec_))
2236           Объявляет — const Ch* s = ref.GetFragString();
2237           Записывает в len значение ref.GetFragStringLength()
2238           Если (len <= 1 || s[1] == '/')
2240             Объявляет — const PointerType pointer(s, len, allocator_);
2241             Если (!pointer.IsValid())
2242               Вызывает SchemaErrorPointer(kSchemaErrorRefPointerInvalid, source, s, len, pointer)
2243             Иначе
2245               Если (const SchemaType *sc = remoteDocument->GetSchema(pointer))
2246                 Если (schema)
2247                   Записывает в *schema значение sc
2248                 Вызывает AddSchemaRefs(const_cast<SchemaType *>(sc))
2249                 Возвращает true
2250               Иначе
2251                 Вызывает SchemaErrorValue(kSchemaErrorRefUnknown, source, ref.GetString(), ref.GetStringLength())
2253           Иначе
2255             Вызывает SchemaErrorValue(kSchemaErrorRefPlainName, source, s, len)
2256         Иначе
2257           Вызывает SchemaErrorValue(kSchemaErrorRefNoRemoteSchema, source, ref.GetString(), ref.GetStringLength())
2260     Иначе
2261       Объявляет — const Ch* s = ref.GetFragString();
2262       Записывает в len значение ref.GetFragStringLength()
2263       Если (len <= 1 || s[1] == '/')
2265         Объявляет — const PointerType relPointer(s, len, allocator_);
2266         Если (!relPointer.IsValid())
2267           Вызывает SchemaErrorPointer(kSchemaErrorRefPointerInvalid, source, s, len, relPointer)
2268         Иначе
2270           Если (const ValueType *pv = relPointer.Get(*base))
2272             Объявляет — PointerType pointer(basePointer, allocator_);
2273             Цикл — for (SizeType i = 0; i < relPointer.GetTokenCount(); i++)
2274               Записывает в pointer значение pointer.Append(relPointer.GetTokens()[i], allocator_)
2275             Если (IsCyclicRef(pointer))
2276               Вызывает SchemaErrorValue(kSchemaErrorRefCyclical, source, ref.GetString(), ref.GetStringLength())
2277             Иначе
2280               Объявляет — size_t unresolvedTokenIndex;
2281               Записывает в scopeId значение pointer.GetUri(document, docId_, &unresolvedTokenIndex, allocator_)
2282               Вызывает CreateSchema(schema, pointer, *pv, document, scopeId)
2283               Возвращает true
2285           Иначе
2286             Вызывает SchemaErrorValue(kSchemaErrorRefUnknown, source, ref.GetString(), ref.GetStringLength())
2288       Иначе
2291         Объявляет — PointerType pointer(allocator_);
2292         Если (spec_.oapi == kVersion20 || spec_.oapi == kVersion30)
2293           Вызывает SchemaErrorValue(kSchemaErrorRefPlainName, source, s, len)
2296         Иначе
2296           Если (const ValueType *pv = FindId(*base, ref, pointer, UriType(ref.GetBaseString(), ref.GetBaseStringLength(), allocator_), true, basePointer))
2297             Если (IsCyclicRef(pointer))
2298               Вызывает SchemaErrorValue(kSchemaErrorRefCyclical, source, ref.GetString(), ref.GetStringLength())
2299             Иначе
2302               Объявляет — size_t unresolvedTokenIndex;
2303               Записывает в scopeId значение pointer.GetUri(document, docId_, &unresolvedTokenIndex, allocator_)
2304               Вызывает CreateSchema(schema, pointer, *pv, document, scopeId)
2305               Возвращает true
2307           Иначе
2308             Вызывает SchemaErrorValue(kSchemaErrorRefUnknown, source, ref.GetString(), ref.GetStringLength())
2315 Если (schema)
2316   Записывает в *schema значение typeless_
2317 Вызывает AddSchemaRefs(typeless_)
2318 Возвращает true
```

<a id="sym-1899332"></a>

## GenericSchemaDocument::FindId

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2325 · function

```
ValueType * GenericSchemaDocument::FindId(const ValueType & doc,const UriType & finduri,PointerType & resptr,const UriType & baseuri,bool full,const PointerType & here=PointerType ()) const
```

AST · строки 2325–2361

```
2326 Объявляет — SizeType i = 0;
2327 Объявляет — ValueType* resval = 0;
2328 Объявляет — UriType tempuri = UriType(finduri, allocator_);
2329 Объявляет — UriType localuri = UriType(baseuri, allocator_);
2330 Если (doc.GetType() == kObjectType)
2332   Объявляет — typename ValueType::ConstMemberIterator m = doc.FindMember(SchemaType::GetIdString());
2333   Если (m != doc.MemberEnd() && m->value.GetType() == kStringType)
2334     Записывает в localuri значение UriType(m->value, allocator_).Resolve(baseuri, allocator_)
2337   Если (localuri.Match(finduri, full))
2338     Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaDocument::FindId (match)", full ? localuri.GetString() : localuri.GetBaseString())
2339     Записывает в resval значение const_cast<ValueType *>(&doc)
2340     Записывает в resptr значение here
2341     Возвращает resval
2344   Цикл — for (m = doc.MemberBegin(); m != doc.MemberEnd(); ++m)
2345     Если (m->value.GetType() == kObjectType || m->value.GetType() == kArrayType)
2346       Записывает в resval значение FindId(m->value, finduri, resptr, localuri, full, here.Append(m->name.GetString(), m->name.GetStringLength(), allocator_))
2348     Если (resval)
2348       Выходит из ближайшего цикла или switch — break;
2350 Иначе
2350   Если (doc.GetType() == kArrayType)
2352     Цикл — for (typename ValueType::ConstValueIterator v = doc.Begin(); v != doc.End(); ++v)
2353       Если (v->GetType() == kObjectType || v->GetType() == kArrayType)
2354         Записывает в resval значение FindId(*v, finduri, resptr, localuri, full, here.Append(i, allocator_))
2356       Если (resval)
2356         Выходит из ближайшего цикла или switch — break;
2357       Операция — i++
2360 Возвращает resval
```

<a id="sym-1899333"></a>

## GenericSchemaDocument::AddSchemaRefs

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2364 · function

```
void GenericSchemaDocument::AddSchemaRefs(SchemaType * schema)
```

AST · строки 2364–2371

```
2365 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaDocument::AddSchemaRefs")
2366 Цикл с условием — while (!schemaRef_.Empty())
2367   Объявляет — SchemaRefPtr *ref = schemaRef_.template Pop<SchemaRefPtr>(1);
2368   Объявляет — SchemaEntry *entry = schemaMap_.template Push<SchemaEntry>();
2369   Операция — new (entry) SchemaEntry(**ref, schema, false, allocator_)
```

<a id="sym-1899334"></a>

## GenericSchemaDocument::IsCyclicRef

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2374 · function

```
bool GenericSchemaDocument::IsCyclicRef(const PointerType & pointer) const
```

AST · строки 2374–2379

```
2375 Цикл — for (const SchemaRefPtr* ref = schemaRef_.template Bottom<SchemaRefPtr>(); ref != schemaRef_.template End<SchemaRefPtr>(); ++ref)
2376   Если (pointer == **ref)
2377     Возвращает true
2378 Возвращает false
```

<a id="sym-1899335"></a>

## GenericSchemaDocument::GetSchema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2381 · function

```
const SchemaType * GenericSchemaDocument::GetSchema(const PointerType & pointer) const
```

AST · строки 2381–2386

```
2382 Цикл — for (const SchemaEntry* target = schemaMap_.template Bottom<SchemaEntry>(); target != schemaMap_.template End<SchemaEntry>(); ++target)
2383   Если (pointer == target->pointer)
2384     Возвращает target->schema
2385 Возвращает 0
```

<a id="sym-1899336"></a>

## GenericSchemaDocument::GetPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2388 · function

```
PointerType GenericSchemaDocument::GetPointer(const SchemaType * schema) const
```

AST · строки 2388–2393

```
2389 Цикл — for (const SchemaEntry* target = schemaMap_.template Bottom<SchemaEntry>(); target != schemaMap_.template End<SchemaEntry>(); ++target)
2390   Если (schema == target->schema)
2391     Возвращает target->pointer
2392 Возвращает PointerType()
```

<a id="sym-1899337"></a>

## GenericSchemaDocument::GetTypeless

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2395 · function

```
const SchemaType * GenericSchemaDocument::GetTypeless() const
```

AST · строки 2395–2395

```
2395 Возвращает typeless_
```

<a id="sym-1899338"></a>

## GenericSchemaValidator::GenericSchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2458 · function

```
GenericSchemaValidator::GenericSchemaValidator(const SchemaDocumentType & schemaDocument,StateAllocator * allocator=0,size_t schemaStackCapacity=kDefaultSchemaStackCapacity,size_t documentStackCapacity=kDefaultDocumentStackCapacity)
```

AST · строки 2458–2479

```
2463 Инициализирует — : schemaDocument_(&schemaDocument), root_(schemaDocument.GetRoot()), stateAllocator_(allocator), ownStateAllocator_(0), schemaStack_(allocator, schemaStackCapacity), documentStack_(allocator, documentStackCapacity), outputHandler_(0), error_(kObjectType), currentError_(), missingDependents_(), valid_(true), flags_(kValidateDefaultFlags), depth_(0)
2478 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::GenericSchemaValidator")
```

<a id="sym-1899339"></a>

## GenericSchemaValidator::GenericSchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2488 · function

```
GenericSchemaValidator::GenericSchemaValidator(const SchemaDocumentType & schemaDocument,OutputHandler & outputHandler,StateAllocator * allocator=0,size_t schemaStackCapacity=kDefaultSchemaStackCapacity,size_t documentStackCapacity=kDefaultDocumentStackCapacity)
```

AST · строки 2488–2510

```
2494 Инициализирует — : schemaDocument_(&schemaDocument), root_(schemaDocument.GetRoot()), stateAllocator_(allocator), ownStateAllocator_(0), schemaStack_(allocator, schemaStackCapacity), documentStack_(allocator, documentStackCapacity), outputHandler_(&outputHandler), error_(kObjectType), currentError_(), missingDependents_(), valid_(true), flags_(kValidateDefaultFlags), depth_(0)
2509 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::GenericSchemaValidator (output handler)")
```

<a id="sym-1899340"></a>

## GenericSchemaValidator::~GenericSchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2513 · function

```
GenericSchemaValidator::~GenericSchemaValidator()
```

AST · строки 2513–2516

```
2514 Вызывает Reset()
2515 Вызывает RAPIDJSON_DELETE(ownStateAllocator_)
```

<a id="sym-1899341"></a>

## GenericSchemaValidator::Reset

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2519 · function

```
void GenericSchemaValidator::Reset()
```

AST · строки 2519–2524

```
2520 Цикл с условием — while (!schemaStack_.Empty())
2521   Вызывает PopSchema()
2522 Вызывает documentStack_.Clear()
2523 Вызывает ResetError()
```

<a id="sym-1899342"></a>

## GenericSchemaValidator::ResetError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2527 · function

```
void GenericSchemaValidator::ResetError()
```

AST · строки 2527–2532

```
2528 Вызывает error_.SetObject()
2529 Вызывает currentError_.SetNull()
2530 Вызывает missingDependents_.SetNull()
2531 Записывает в valid_ значение true
```

<a id="sym-1899343"></a>

## GenericSchemaValidator::SetValidateFlags

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2535 · function

```
void GenericSchemaValidator::SetValidateFlags(unsigned flags)
```

Выполняет присваивание flags_ из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2535–2537

```
2536 Записывает в flags_ значение flags
```

<a id="sym-1899344"></a>

## GenericSchemaValidator::GetValidateFlags

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2538 · function

```
unsigned GenericSchemaValidator::GetValidateFlags() const
```

AST · строки 2538–2540

```
2539 Возвращает flags_
```

<a id="sym-1899345"></a>

## GenericSchemaValidator::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2542 · function

```
bool GenericSchemaValidator::IsValid() const
```

AST · строки 2542–2546

```
2543 Если (!valid_)
2543   Возвращает false
2544 Если (GetContinueOnErrors() && !error_.ObjectEmpty())
2544   Возвращает false
2545 Возвращает true
```

<a id="sym-1899346"></a>

## GenericSchemaValidator::GetError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2550 · function

```
ValueType & GenericSchemaValidator::GetError()
```

Границы Ctags · строки 2550–2550

```
2550 Возвращает error_
```

<a id="sym-1899347"></a>

## GenericSchemaValidator::GetError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2551 · function

```
const ValueType & GenericSchemaValidator::GetError() const
```

Границы Ctags · строки 2551–2551

```
2551 Возвращает error_
```

<a id="sym-1899348"></a>

## GenericSchemaValidator::GetInvalidSchemaPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2555 · function

```
PointerType GenericSchemaValidator::GetInvalidSchemaPointer() const
```

AST · строки 2555–2557

```
2556 Возвращает schemaStack_.Empty() ? PointerType() : CurrentSchema().GetPointer()
```

<a id="sym-1899349"></a>

## GenericSchemaValidator::GetInvalidSchemaKeyword

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2561 · function

```
const Ch * GenericSchemaValidator::GetInvalidSchemaKeyword() const
```

AST · строки 2561–2565

```
2562 Если (!schemaStack_.Empty())
2562   Возвращает CurrentContext().invalidKeyword
2563 Если (GetContinueOnErrors() && !error_.ObjectEmpty())
2563   Возвращает static_cast<const Ch*>(GetErrorsString())
2564 Возвращает 0
```

<a id="sym-1899350"></a>

## GenericSchemaValidator::GetInvalidSchemaCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2569 · function

```
ValidateErrorCode GenericSchemaValidator::GetInvalidSchemaCode() const
```

AST · строки 2569–2573

```
2570 Если (!schemaStack_.Empty())
2570   Возвращает CurrentContext().invalidCode
2571 Если (GetContinueOnErrors() && !error_.ObjectEmpty())
2571   Возвращает kValidateErrors
2572 Возвращает kValidateErrorNone
```

<a id="sym-1899351"></a>

## GenericSchemaValidator::GetInvalidDocumentPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2577 · function

```
PointerType GenericSchemaValidator::GetInvalidDocumentPointer() const
```

AST · строки 2577–2584

```
2578 Если (documentStack_.Empty())
2579   Возвращает PointerType()
2581 Иначе
2582   Возвращает PointerType(documentStack_.template Bottom<Ch>(), documentStack_.GetSize() / sizeof(Ch))
```

<a id="sym-1899352"></a>

## GenericSchemaValidator::NotMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2586 · function

```
void GenericSchemaValidator::NotMultipleOf(int64_t actual,const SValue & expected)
```

AST · строки 2586–2588

```
2587 Вызывает AddNumberError(kValidateErrorMultipleOf, ValueType(actual).Move(), expected)
```

<a id="sym-1899353"></a>

## GenericSchemaValidator::NotMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2589 · function

```
void GenericSchemaValidator::NotMultipleOf(uint64_t actual,const SValue & expected)
```

AST · строки 2589–2591

```
2590 Вызывает AddNumberError(kValidateErrorMultipleOf, ValueType(actual).Move(), expected)
```

<a id="sym-1899354"></a>

## GenericSchemaValidator::NotMultipleOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2592 · function

```
void GenericSchemaValidator::NotMultipleOf(double actual,const SValue & expected)
```

AST · строки 2592–2594

```
2593 Вызывает AddNumberError(kValidateErrorMultipleOf, ValueType(actual).Move(), expected)
```

<a id="sym-1899355"></a>

## GenericSchemaValidator::AboveMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2595 · function

```
void GenericSchemaValidator::AboveMaximum(int64_t actual,const SValue & expected,bool exclusive)
```

AST · строки 2595–2598

```
2596 Вызывает AddNumberError(exclusive ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum, ValueType(actual).Move(), expected, exclusive ? &SchemaType::GetExclusiveMaximumString : 0)
```

<a id="sym-1899356"></a>

## GenericSchemaValidator::AboveMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2599 · function

```
void GenericSchemaValidator::AboveMaximum(uint64_t actual,const SValue & expected,bool exclusive)
```

AST · строки 2599–2602

```
2600 Вызывает AddNumberError(exclusive ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum, ValueType(actual).Move(), expected, exclusive ? &SchemaType::GetExclusiveMaximumString : 0)
```

<a id="sym-1899357"></a>

## GenericSchemaValidator::AboveMaximum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2603 · function

```
void GenericSchemaValidator::AboveMaximum(double actual,const SValue & expected,bool exclusive)
```

AST · строки 2603–2606

```
2604 Вызывает AddNumberError(exclusive ? kValidateErrorExclusiveMaximum : kValidateErrorMaximum, ValueType(actual).Move(), expected, exclusive ? &SchemaType::GetExclusiveMaximumString : 0)
```

<a id="sym-1899358"></a>

## GenericSchemaValidator::BelowMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2607 · function

```
void GenericSchemaValidator::BelowMinimum(int64_t actual,const SValue & expected,bool exclusive)
```

AST · строки 2607–2610

```
2608 Вызывает AddNumberError(exclusive ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum, ValueType(actual).Move(), expected, exclusive ? &SchemaType::GetExclusiveMinimumString : 0)
```

<a id="sym-1899359"></a>

## GenericSchemaValidator::BelowMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2611 · function

```
void GenericSchemaValidator::BelowMinimum(uint64_t actual,const SValue & expected,bool exclusive)
```

AST · строки 2611–2614

```
2612 Вызывает AddNumberError(exclusive ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum, ValueType(actual).Move(), expected, exclusive ? &SchemaType::GetExclusiveMinimumString : 0)
```

<a id="sym-1899360"></a>

## GenericSchemaValidator::BelowMinimum

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2615 · function

```
void GenericSchemaValidator::BelowMinimum(double actual,const SValue & expected,bool exclusive)
```

AST · строки 2615–2618

```
2616 Вызывает AddNumberError(exclusive ? kValidateErrorExclusiveMinimum : kValidateErrorMinimum, ValueType(actual).Move(), expected, exclusive ? &SchemaType::GetExclusiveMinimumString : 0)
```

<a id="sym-1899361"></a>

## GenericSchemaValidator::TooLong

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2620 · function

```
void GenericSchemaValidator::TooLong(const Ch * str,SizeType length,SizeType expected)
```

AST · строки 2620–2623

```
2621 Вызывает AddNumberError(kValidateErrorMaxLength, ValueType(str, length, GetStateAllocator()).Move(), SValue(expected).Move())
```

<a id="sym-1899362"></a>

## GenericSchemaValidator::TooShort

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2624 · function

```
void GenericSchemaValidator::TooShort(const Ch * str,SizeType length,SizeType expected)
```

AST · строки 2624–2627

```
2625 Вызывает AddNumberError(kValidateErrorMinLength, ValueType(str, length, GetStateAllocator()).Move(), SValue(expected).Move())
```

<a id="sym-1899363"></a>

## GenericSchemaValidator::DoesNotMatch

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2628 · function

```
void GenericSchemaValidator::DoesNotMatch(const Ch * str,SizeType length)
```

AST · строки 2628–2632

```
2629 Вызывает currentError_.SetObject()
2630 Вызывает currentError_.AddMember(GetActualString(), ValueType(str, length, GetStateAllocator()).Move(), GetStateAllocator())
2631 Вызывает AddCurrentError(kValidateErrorPattern)
```

<a id="sym-1899364"></a>

## GenericSchemaValidator::DisallowedItem

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2634 · function

```
void GenericSchemaValidator::DisallowedItem(SizeType index)
```

AST · строки 2634–2638

```
2635 Вызывает currentError_.SetObject()
2636 Вызывает currentError_.AddMember(GetDisallowedString(), ValueType(index).Move(), GetStateAllocator())
2637 Вызывает AddCurrentError(kValidateErrorAdditionalItems, true)
```

<a id="sym-1899365"></a>

## GenericSchemaValidator::TooFewItems

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2639 · function

```
void GenericSchemaValidator::TooFewItems(SizeType actualCount,SizeType expectedCount)
```

AST · строки 2639–2642

```
2640 Вызывает AddNumberError(kValidateErrorMinItems, ValueType(actualCount).Move(), SValue(expectedCount).Move())
```

<a id="sym-1899366"></a>

## GenericSchemaValidator::TooManyItems

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2643 · function

```
void GenericSchemaValidator::TooManyItems(SizeType actualCount,SizeType expectedCount)
```

AST · строки 2643–2646

```
2644 Вызывает AddNumberError(kValidateErrorMaxItems, ValueType(actualCount).Move(), SValue(expectedCount).Move())
```

<a id="sym-1899367"></a>

## GenericSchemaValidator::DuplicateItems

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2647 · function

```
void GenericSchemaValidator::DuplicateItems(SizeType index1,SizeType index2)
```

AST · строки 2647–2654

```
2648 Объявляет — ValueType duplicates(kArrayType);
2649 Вызывает duplicates.PushBack(index1, GetStateAllocator())
2650 Вызывает duplicates.PushBack(index2, GetStateAllocator())
2651 Вызывает currentError_.SetObject()
2652 Вызывает currentError_.AddMember(GetDuplicatesString(), duplicates, GetStateAllocator())
2653 Вызывает AddCurrentError(kValidateErrorUniqueItems, true)
```

<a id="sym-1899368"></a>

## GenericSchemaValidator::TooManyProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2656 · function

```
void GenericSchemaValidator::TooManyProperties(SizeType actualCount,SizeType expectedCount)
```

AST · строки 2656–2659

```
2657 Вызывает AddNumberError(kValidateErrorMaxProperties, ValueType(actualCount).Move(), SValue(expectedCount).Move())
```

<a id="sym-1899369"></a>

## GenericSchemaValidator::TooFewProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2660 · function

```
void GenericSchemaValidator::TooFewProperties(SizeType actualCount,SizeType expectedCount)
```

AST · строки 2660–2663

```
2661 Вызывает AddNumberError(kValidateErrorMinProperties, ValueType(actualCount).Move(), SValue(expectedCount).Move())
```

<a id="sym-1899370"></a>

## GenericSchemaValidator::StartMissingProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2664 · function

```
void GenericSchemaValidator::StartMissingProperties()
```

Передаёт управление currentError_.SetArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2664–2666

```
2665 Вызывает currentError_.SetArray()
```

<a id="sym-1899371"></a>

## GenericSchemaValidator::AddMissingProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2667 · function

```
void GenericSchemaValidator::AddMissingProperty(const SValue & name)
```

AST · строки 2667–2669

```
2668 Вызывает currentError_.PushBack(ValueType(name, GetStateAllocator()).Move(), GetStateAllocator())
```

<a id="sym-1899372"></a>

## GenericSchemaValidator::EndMissingProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2670 · function

```
bool GenericSchemaValidator::EndMissingProperties()
```

AST · строки 2670–2678

```
2671 Если (currentError_.Empty())
2672   Возвращает false
2673 Объявляет — ValueType error(kObjectType);
2674 Вызывает error.AddMember(GetMissingString(), currentError_, GetStateAllocator())
2675 Записывает в currentError_ значение error
2676 Вызывает AddCurrentError(kValidateErrorRequired)
2677 Возвращает true
```

<a id="sym-1899373"></a>

## GenericSchemaValidator::PropertyViolations

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2679 · function

```
void GenericSchemaValidator::PropertyViolations(ISchemaValidator ** subvalidators,SizeType count)
```

AST · строки 2679–2682

```
2680 Цикл — for (SizeType i = 0; i < count; ++i)
2681   Вызывает MergeError(static_cast<GenericSchemaValidator*>(subvalidators[i])->GetError())
```

<a id="sym-1899374"></a>

## GenericSchemaValidator::DisallowedProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2683 · function

```
void GenericSchemaValidator::DisallowedProperty(const Ch * name,SizeType length)
```

AST · строки 2683–2687

```
2684 Вызывает currentError_.SetObject()
2685 Вызывает currentError_.AddMember(GetDisallowedString(), ValueType(name, length, GetStateAllocator()).Move(), GetStateAllocator())
2686 Вызывает AddCurrentError(kValidateErrorAdditionalProperties, true)
```

<a id="sym-1899375"></a>

## GenericSchemaValidator::StartDependencyErrors

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2689 · function

```
void GenericSchemaValidator::StartDependencyErrors()
```

Передаёт управление currentError_.SetObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2689–2691

```
2690 Вызывает currentError_.SetObject()
```

<a id="sym-1899376"></a>

## GenericSchemaValidator::StartMissingDependentProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2692 · function

```
void GenericSchemaValidator::StartMissingDependentProperties()
```

Передаёт управление missingDependents_.SetArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2692–2694

```
2693 Вызывает missingDependents_.SetArray()
```

<a id="sym-1899377"></a>

## GenericSchemaValidator::AddMissingDependentProperty

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2695 · function

```
void GenericSchemaValidator::AddMissingDependentProperty(const SValue & targetName)
```

AST · строки 2695–2697

```
2696 Вызывает missingDependents_.PushBack(ValueType(targetName, GetStateAllocator()).Move(), GetStateAllocator())
```

<a id="sym-1899378"></a>

## GenericSchemaValidator::EndMissingDependentProperties

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2698 · function

```
void GenericSchemaValidator::EndMissingDependentProperties(const SValue & sourceName)
```

AST · строки 2698–2713

```
2699 Если (!missingDependents_.Empty())
2701   Объявляет — ValueType error(kObjectType);
2702   Объявляет — ValidateErrorCode code = kValidateErrorRequired;
2703   Вызывает error.AddMember(GetMissingString(), missingDependents_.Move(), GetStateAllocator())
2704   Вызывает AddErrorCode(error, code)
2705   Вызывает AddErrorInstanceLocation(error, false)
2707   Объявляет — PointerType schemaRef = GetInvalidSchemaPointer().Append(SchemaType::GetValidateErrorKeyword(kValidateErrorDependencies), &GetInvalidSchemaPointer().GetAllocator());
2708   Вызывает AddErrorSchemaLocation(error, schemaRef.Append(sourceName.GetString(), sourceName.GetStringLength(), &GetInvalidSchemaPointer().GetAllocator()))
2709   Объявляет — ValueType wrapper(kObjectType);
2710   Вызывает wrapper.AddMember(ValueType(SchemaType::GetValidateErrorKeyword(code), GetStateAllocator()).Move(), error, GetStateAllocator())
2711   Вызывает currentError_.AddMember(ValueType(sourceName, GetStateAllocator()).Move(), wrapper, GetStateAllocator())
```

<a id="sym-1899379"></a>

## GenericSchemaValidator::AddDependencySchemaError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2714 · function

```
void GenericSchemaValidator::AddDependencySchemaError(const SValue & sourceName,ISchemaValidator * subvalidator)
```

AST · строки 2714–2717

```
2715 Вызывает currentError_.AddMember(ValueType(sourceName, GetStateAllocator()).Move(), static_cast<GenericSchemaValidator*>(subvalidator)->GetError(), GetStateAllocator())
```

<a id="sym-1899380"></a>

## GenericSchemaValidator::EndDependencyErrors

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2718 · function

```
bool GenericSchemaValidator::EndDependencyErrors()
```

AST · строки 2718–2726

```
2719 Если (currentError_.ObjectEmpty())
2720   Возвращает false
2721 Объявляет — ValueType error(kObjectType);
2722 Вызывает error.AddMember(GetErrorsString(), currentError_, GetStateAllocator())
2723 Записывает в currentError_ значение error
2724 Вызывает AddCurrentError(kValidateErrorDependencies)
2725 Возвращает true
```

<a id="sym-1899381"></a>

## GenericSchemaValidator::DisallowedValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2728 · function

```
void GenericSchemaValidator::DisallowedValue(const ValidateErrorCode code=kValidateErrorEnum)
```

AST · строки 2728–2731

```
2729 Вызывает currentError_.SetObject()
2730 Вызывает AddCurrentError(code)
```

<a id="sym-1899382"></a>

## GenericSchemaValidator::StartDisallowedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2732 · function

```
void GenericSchemaValidator::StartDisallowedType()
```

Передаёт управление currentError_.SetArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2732–2734

```
2733 Вызывает currentError_.SetArray()
```

<a id="sym-1899383"></a>

## GenericSchemaValidator::AddExpectedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2735 · function

```
void GenericSchemaValidator::AddExpectedType(const typename SchemaType::ValueType & expectedType)
```

AST · строки 2735–2737

```
2736 Вызывает currentError_.PushBack(ValueType(expectedType, GetStateAllocator()).Move(), GetStateAllocator())
```

<a id="sym-1899384"></a>

## GenericSchemaValidator::EndDisallowedType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2738 · function

```
void GenericSchemaValidator::EndDisallowedType(const typename SchemaType::ValueType & actualType)
```

AST · строки 2738–2744

```
2739 Объявляет — ValueType error(kObjectType);
2740 Вызывает error.AddMember(GetExpectedString(), currentError_, GetStateAllocator())
2741 Вызывает error.AddMember(GetActualString(), ValueType(actualType, GetStateAllocator()).Move(), GetStateAllocator())
2742 Записывает в currentError_ значение error
2743 Вызывает AddCurrentError(kValidateErrorType)
```

<a id="sym-1899385"></a>

## GenericSchemaValidator::NotAllOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2745 · function

```
void GenericSchemaValidator::NotAllOf(ISchemaValidator ** subvalidators,SizeType count)
```

Передаёт управление AddErrorArray с аргументами kValidateErrorAllOf, subvalidators, count. Сам вызов записан как отдельная инструкция.

AST · строки 2745–2751

```
2747 Вызывает AddErrorArray(kValidateErrorAllOf, subvalidators, count)
```

<a id="sym-1899386"></a>

## GenericSchemaValidator::NoneOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2752 · function

```
void GenericSchemaValidator::NoneOf(ISchemaValidator ** subvalidators,SizeType count)
```

Передаёт управление AddErrorArray с аргументами kValidateErrorAnyOf, subvalidators, count. Сам вызов записан как отдельная инструкция.

AST · строки 2752–2754

```
2753 Вызывает AddErrorArray(kValidateErrorAnyOf, subvalidators, count)
```

<a id="sym-1899387"></a>

## GenericSchemaValidator::NotOneOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2755 · function

```
void GenericSchemaValidator::NotOneOf(ISchemaValidator ** subvalidators,SizeType count)
```

Передаёт управление AddErrorArray с аргументами kValidateErrorOneOf, subvalidators, count. Сам вызов записан как отдельная инструкция.

AST · строки 2755–2757

```
2756 Вызывает AddErrorArray(kValidateErrorOneOf, subvalidators, count)
```

<a id="sym-1899388"></a>

## GenericSchemaValidator::MultipleOneOf

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2758 · function

```
void GenericSchemaValidator::MultipleOneOf(SizeType index1,SizeType index2)
```

AST · строки 2758–2765

```
2759 Объявляет — ValueType matches(kArrayType);
2760 Вызывает matches.PushBack(index1, GetStateAllocator())
2761 Вызывает matches.PushBack(index2, GetStateAllocator())
2762 Вызывает currentError_.SetObject()
2763 Вызывает currentError_.AddMember(GetMatchesString(), matches, GetStateAllocator())
2764 Вызывает AddCurrentError(kValidateErrorOneOfMatch)
```

<a id="sym-1899389"></a>

## GenericSchemaValidator::Disallowed

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2766 · function

```
void GenericSchemaValidator::Disallowed()
```

AST · строки 2766–2769

```
2767 Вызывает currentError_.SetObject()
2768 Вызывает AddCurrentError(kValidateErrorNot)
```

<a id="sym-1899390"></a>

## GenericSchemaValidator::DisallowedWhenWriting

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2770 · function

```
void GenericSchemaValidator::DisallowedWhenWriting()
```

AST · строки 2770–2773

```
2771 Вызывает currentError_.SetObject()
2772 Вызывает AddCurrentError(kValidateErrorReadOnly)
```

<a id="sym-1899391"></a>

## GenericSchemaValidator::DisallowedWhenReading

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2774 · function

```
void GenericSchemaValidator::DisallowedWhenReading()
```

AST · строки 2774–2777

```
2775 Вызывает currentError_.SetObject()
2776 Вызывает AddCurrentError(kValidateErrorWriteOnly)
```

<a id="sym-1899392"></a>

## GenericSchemaValidator::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2831 · function

```
GenericSchemaValidator::Null()
```

AST с фрагментами · строки 2831–2831

```
2831 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Null, (CurrentContext()), ( ))
```

<a id="sym-1899393"></a>

## GenericSchemaValidator::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2832 · function

```
bool GenericSchemaValidator::Bool(bool b)
```

AST · строки 2832–2832

```
2832 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Bool, (CurrentContext(), b), (b))
```

<a id="sym-1899394"></a>

## GenericSchemaValidator::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2833 · function

```
bool GenericSchemaValidator::Int(int i)
```

AST · строки 2833–2833

```
2833 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Int, (CurrentContext(), i), (i))
```

<a id="sym-1899395"></a>

## GenericSchemaValidator::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2834 · function

```
bool GenericSchemaValidator::Uint(unsigned u)
```

AST · строки 2834–2834

```
2834 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Uint, (CurrentContext(), u), (u))
```

<a id="sym-1899396"></a>

## GenericSchemaValidator::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2835 · function

```
bool GenericSchemaValidator::Int64(int64_t i)
```

AST · строки 2835–2835

```
2835 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Int64, (CurrentContext(), i), (i))
```

<a id="sym-1899397"></a>

## GenericSchemaValidator::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2836 · function

```
bool GenericSchemaValidator::Uint64(uint64_t u)
```

AST · строки 2836–2836

```
2836 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Uint64, (CurrentContext(), u), (u))
```

<a id="sym-1899398"></a>

## GenericSchemaValidator::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2837 · function

```
bool GenericSchemaValidator::Double(double d)
```

AST · строки 2837–2837

```
2837 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(Double, (CurrentContext(), d), (d))
```

<a id="sym-1899399"></a>

## GenericSchemaValidator::RawNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2838 · function

```
bool GenericSchemaValidator::RawNumber(const Ch * str,SizeType length,bool copy)
```

AST · строки 2838–2839

```
2839 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(String, (CurrentContext(), str, length, copy), (str, length, copy))
```

<a id="sym-1899400"></a>

## GenericSchemaValidator::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2840 · function

```
bool GenericSchemaValidator::String(const Ch * str,SizeType length,bool copy)
```

AST · строки 2840–2841

```
2841 Вызывает RAPIDJSON_SCHEMA_HANDLE_VALUE_(String, (CurrentContext(), str, length, copy), (str, length, copy))
```

<a id="sym-1899401"></a>

## GenericSchemaValidator::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2843 · function

```
bool GenericSchemaValidator::StartObject()
```

AST с фрагментами · строки 2843–2849

```
2844 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::StartObject")
2845 Вызывает RAPIDJSON_SCHEMA_HANDLE_BEGIN_(StartObject, (CurrentContext()))
2846 Вызывает RAPIDJSON_SCHEMA_HANDLE_PARALLEL_(StartObject, ())
2847 Записывает в valid_ значение !outputHandler_ || outputHandler_->StartObject()
2848 Возвращает valid_
```

<a id="sym-1899402"></a>

## GenericSchemaValidator::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2851 · function

```
bool GenericSchemaValidator::Key(const Ch * str,SizeType len,bool copy)
```

AST · строки 2851–2862

```
2852 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::Key", str)
2853 Если (!valid_)
2853   Возвращает false
2854 Вызывает AppendToken(str, len)
2855 Если (!CurrentSchema().Key(CurrentContext(), str, len, copy) && !GetContinueOnErrors())
2856   Записывает в valid_ значение false
2857   Возвращает valid_
2859 Вызывает RAPIDJSON_SCHEMA_HANDLE_PARALLEL_(Key, (str, len, copy))
2860 Записывает в valid_ значение !outputHandler_ || outputHandler_->Key(str, len, copy)
2861 Возвращает valid_
```

<a id="sym-1899403"></a>

## GenericSchemaValidator::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2864 · function

```
bool GenericSchemaValidator::EndObject(SizeType memberCount)
```

AST · строки 2864–2873

```
2865 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::EndObject")
2866 Если (!valid_)
2866   Возвращает false
2867 Вызывает RAPIDJSON_SCHEMA_HANDLE_PARALLEL_(EndObject, (memberCount))
2868 Если (!CurrentSchema().EndObject(CurrentContext(), memberCount) && !GetContinueOnErrors())
2869   Записывает в valid_ значение false
2870   Возвращает valid_
2872 Вызывает RAPIDJSON_SCHEMA_HANDLE_END_(EndObject, (memberCount))
```

<a id="sym-1899404"></a>

## GenericSchemaValidator::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2875 · function

```
bool GenericSchemaValidator::StartArray()
```

AST с фрагментами · строки 2875–2881

```
2876 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::StartArray")
2877 Вызывает RAPIDJSON_SCHEMA_HANDLE_BEGIN_(StartArray, (CurrentContext()))
2878 Вызывает RAPIDJSON_SCHEMA_HANDLE_PARALLEL_(StartArray, ())
2879 Записывает в valid_ значение !outputHandler_ || outputHandler_->StartArray()
2880 Возвращает valid_
```

<a id="sym-1899405"></a>

## GenericSchemaValidator::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2883 · function

```
bool GenericSchemaValidator::EndArray(SizeType elementCount)
```

AST · строки 2883–2892

```
2884 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::EndArray")
2885 Если (!valid_)
2885   Возвращает false
2886 Вызывает RAPIDJSON_SCHEMA_HANDLE_PARALLEL_(EndArray, (elementCount))
2887 Если (!CurrentSchema().EndArray(CurrentContext(), elementCount) && !GetContinueOnErrors())
2888   Записывает в valid_ значение false
2889   Возвращает valid_
2891 Вызывает RAPIDJSON_SCHEMA_HANDLE_END_(EndArray, (elementCount))
```

<a id="sym-1899406"></a>

## GenericSchemaValidator::CreateSchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2899 · function

```
ISchemaValidator * GenericSchemaValidator::CreateSchemaValidator(const SchemaType & root,const bool inheritContinueOnErrors)
```

AST · строки 2899–2907

```
2900 Записывает в *documentStack_.template Push<Ch>() значение '\0'
2901 Вызывает documentStack_.template Pop<Ch>(1)
2902 Объявляет — ISchemaValidator* sv = new (GetStateAllocator().Malloc(sizeof(GenericSchemaValidator))) GenericSchemaValidator(*schemaDocument_, root, documentStack_.template Bottom<char>(), documentStack_.GetSize(), depth_ + 1, &GetStateAllocator());
2905 Вызывает sv->SetValidateFlags(inheritContinueOnErrors ? GetValidateFlags() : GetValidateFlags() & ~static_cast<unsigned>(kValidateContinueOnErrorFlag))
2906 Возвращает sv
```

<a id="sym-1899407"></a>

## GenericSchemaValidator::DestroySchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2909 · function

```
void GenericSchemaValidator::DestroySchemaValidator(ISchemaValidator * validator)
```

AST · строки 2909–2913

```
2910 Объявляет — GenericSchemaValidator* v = static_cast<GenericSchemaValidator*>(validator);
2911 Вызывает v->~GenericSchemaValidator()
2912 Вызывает StateAllocator::Free(v)
```

<a id="sym-1899408"></a>

## GenericSchemaValidator::CreateHasher

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2915 · function

```
void * GenericSchemaValidator::CreateHasher()
```

AST · строки 2915–2917

```
2916 Возвращает new (GetStateAllocator().Malloc(sizeof(HasherType))) HasherType(&GetStateAllocator())
```

<a id="sym-1899409"></a>

## GenericSchemaValidator::GetHashCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2919 · function

```
uint64_t GenericSchemaValidator::GetHashCode(void * hasher)
```

AST · строки 2919–2921

```
2920 Возвращает static_cast<HasherType*>(hasher)->GetHashCode()
```

<a id="sym-1899410"></a>

## GenericSchemaValidator::DestroryHasher

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2923 · function

```
void GenericSchemaValidator::DestroryHasher(void * hasher)
```

AST · строки 2923–2927

```
2924 Объявляет — HasherType* h = static_cast<HasherType*>(hasher);
2925 Вызывает h->~HasherType()
2926 Вызывает StateAllocator::Free(h)
```

<a id="sym-1899411"></a>

## GenericSchemaValidator::MallocState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2929 · function

```
void * GenericSchemaValidator::MallocState(size_t size)
```

AST · строки 2929–2931

```
2930 Возвращает GetStateAllocator().Malloc(size)
```

<a id="sym-1899412"></a>

## GenericSchemaValidator::FreeState

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2933 · function

```
void GenericSchemaValidator::FreeState(void * p)
```

Передаёт управление StateAllocator::Free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 2933–2935

```
2934 Вызывает StateAllocator::Free(p)
```

<a id="sym-1899413"></a>

## GenericSchemaValidator::GenericSchemaValidator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2943 · function

```
GenericSchemaValidator::GenericSchemaValidator(const SchemaDocumentType & schemaDocument,const SchemaType & root,const char * basePath,size_t basePathSize,unsigned depth,StateAllocator * allocator=0,size_t schemaStackCapacity=kDefaultSchemaStackCapacity,size_t documentStackCapacity=kDefaultDocumentStackCapacity)
```

AST · строки 2943–2969

```
2951 Инициализирует — : schemaDocument_(&schemaDocument), root_(root), stateAllocator_(allocator), ownStateAllocator_(0), schemaStack_(allocator, schemaStackCapacity), documentStack_(allocator, documentStackCapacity), outputHandler_(0), error_(kObjectType), currentError_(), missingDependents_(), valid_(true), flags_(kValidateDefaultFlags), depth_(depth)
2966 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::GenericSchemaValidator (internal)", basePath && basePathSize ? basePath : "")
2967 Если (basePath && basePathSize)
2968   Вызывает memcpy(documentStack_.template Push<char>(basePathSize), basePath, basePathSize)
```

<a id="sym-1899414"></a>

## GenericSchemaValidator::GetStateAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2971 · function

```
StateAllocator & GenericSchemaValidator::GetStateAllocator()
```

Границы Ctags · строки 2971–2975

```
2972 Если (!stateAllocator_)
2973   Записывает в stateAllocator_ значение ownStateAllocator_ = RAPIDJSON_NEW(StateAllocator)()
2974 Возвращает *stateAllocator_
```

<a id="sym-1899415"></a>

## GenericSchemaValidator::GetContinueOnErrors

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2977 · function

```
bool GenericSchemaValidator::GetContinueOnErrors() const
```

AST · строки 2977–2979

```
2978 Возвращает flags_ & kValidateContinueOnErrorFlag
```

<a id="sym-1899416"></a>

## GenericSchemaValidator::BeginValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 2981 · function

```
bool GenericSchemaValidator::BeginValue()
```

AST · строки 2981–3012

```
2982 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::BeginValue")
2983 Если (schemaStack_.Empty())
2984   Вызывает PushSchema(root_)
2985 Иначе
2986   Если (CurrentContext().inArray)
2987     Вызывает internal::TokenHelper<internal::Stack<StateAllocator>, Ch>::AppendIndexToken(documentStack_, CurrentContext().arrayElementIndex)
2989   Если (!CurrentSchema().BeginValue(CurrentContext()) && !GetContinueOnErrors())
2990     Возвращает false
2992   Объявляет — SizeType count = CurrentContext().patternPropertiesSchemaCount;
2993   Объявляет — const SchemaType** sa = CurrentContext().patternPropertiesSchemas;
2994   Объявляет — typename Context::PatternValidatorType patternValidatorType = CurrentContext().valuePatternValidatorType;
2995   Объявляет — bool valueUniqueness = CurrentContext().valueUniqueness;
2996   Вызывает RAPIDJSON_ASSERT(CurrentContext().valueSchema)
2997   Вызывает PushSchema(*CurrentContext().valueSchema)
2999   Если (count > 0)
3000     Записывает в CurrentContext().objectPatternValidatorType значение patternValidatorType
3001     Объявляет — ISchemaValidator**& va = CurrentContext().patternPropertiesValidators;
3002     Объявляет — SizeType& validatorCount = CurrentContext().patternPropertiesValidatorCount;
3003     Записывает в va значение static_cast<ISchemaValidator**>(MallocState(sizeof(ISchemaValidator*) * count))
3004     Вызывает std::memset(va, 0, sizeof(ISchemaValidator*) * count)
3005     Цикл — for (SizeType i = 0; i < count; i++)
3006       Записывает в va[validatorCount++] значение CreateSchemaValidator(*sa[i], true)
3009   Записывает в CurrentContext().arrayUniqueness значение valueUniqueness
3011 Возвращает true
```

<a id="sym-1899417"></a>

## GenericSchemaValidator::EndValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3014 · function

```
bool GenericSchemaValidator::EndValue()
```

AST · строки 3014–3055

```
3015 Вызывает RAPIDJSON_SCHEMA_PRINT(Method, "GenericSchemaValidator::EndValue")
3016 Если (!CurrentSchema().EndValue(CurrentContext()) && !GetContinueOnErrors())
3017   Возвращает false
3019 Объявляет — GenericStringBuffer<EncodingType> sb;
3020 Вызывает schemaDocument_->GetPointer(&CurrentSchema()).StringifyUriFragment(sb)
3021 Записывает в *documentStack_.template Push<Ch>() значение '\0'
3022 Вызывает documentStack_.template Pop<Ch>(1)
3023 Вызывает RAPIDJSON_SCHEMA_PRINT(ValidatorPointers, sb.GetString(), documentStack_.template Bottom<Ch>(), depth_)
3024 Объявляет — void* hasher = CurrentContext().hasher;
3025 Объявляет — uint64_t h = hasher && CurrentContext().arrayUniqueness ? static_cast<HasherType*>(hasher)->GetHashCode() : 0;
3027 Вызывает PopSchema()
3029 Если (!schemaStack_.Empty())
3030   Объявляет — Context& context = CurrentContext();
3032   Если (hasher && context.valueUniqueness)
3033     Объявляет — HashCodeArray* a = static_cast<HashCodeArray*>(context.arrayElementHashCodes);
3034     Если (!a)
3035       Записывает в CurrentContext().arrayElementHashCodes значение a = new (GetStateAllocator().Malloc(sizeof(HashCodeArray))) HashCodeArray(kArrayType)
3036     Цикл — for (typename HashCodeArray::ConstValueIterator itr = a->Begin(); itr != a->End(); ++itr)
3037       Если (itr->GetUint64() == h)
3038         Вызывает DuplicateItems(static_cast<SizeType>(itr - a->Begin()), a->Size())
3040         Если (GetContinueOnErrors())
3041           Вызывает a->PushBack(h, GetStateAllocator())
3042           Цикл с условием — while (!documentStack_.Empty() && *documentStack_.template Pop<Ch>(1) != '/')
3042             Операция — ;
3044         Вызывает RAPIDJSON_INVALID_KEYWORD_RETURN(kValidateErrorUniqueItems)
3046     Вызывает a->PushBack(h, GetStateAllocator())
3051 Цикл с условием — while (!documentStack_.Empty() && *documentStack_.template Pop<Ch>(1) != '/')
3052   Операция — ;
3054 Возвращает true
```

<a id="sym-1899418"></a>

## GenericSchemaValidator::AppendToken

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3057 · function

```
void GenericSchemaValidator::AppendToken(const Ch * str,SizeType len)
```

AST · строки 3057–3072

```
3058 Вызывает documentStack_.template Reserve<Ch>(1 + len * 2)
3059 Записывает в *documentStack_.template PushUnsafe<Ch>() значение '/'
3060 Цикл — for (SizeType i = 0; i < len; i++)
3061   Если (str[i] == '~')
3062     Записывает в *documentStack_.template PushUnsafe<Ch>() значение '~'
3063     Записывает в *documentStack_.template PushUnsafe<Ch>() значение '0'
3065   Иначе
3065     Если (str[i] == '/')
3066       Записывает в *documentStack_.template PushUnsafe<Ch>() значение '~'
3067       Записывает в *documentStack_.template PushUnsafe<Ch>() значение '1'
3069     Иначе
3070       Записывает в *documentStack_.template PushUnsafe<Ch>() значение str[i]
```

<a id="sym-1899419"></a>

## GenericSchemaValidator::PushSchema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3074 · function

```
RAPIDJSON_FORCEINLINE void GenericSchemaValidator::PushSchema(const SchemaType & schema)
```

AST · строки 3074–3074

```
3074 Операция — new (schemaStack_.template Push<Context>()) Context(*this, *this, &schema, flags_)
```

<a id="sym-1899420"></a>

## GenericSchemaValidator::PopSchema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3076 · function

```
RAPIDJSON_FORCEINLINE void GenericSchemaValidator::PopSchema()
```

AST · строки 3076–3083

```
3077 Объявляет — Context* c = schemaStack_.template Pop<Context>(1);
3078 Если (HashCodeArray* a = static_cast<HashCodeArray*>(c->arrayElementHashCodes))
3079   Вызывает a->~HashCodeArray()
3080   Вызывает StateAllocator::Free(a)
3082 Вызывает c->~Context()
```

<a id="sym-1899421"></a>

## GenericSchemaValidator::AddErrorInstanceLocation

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3085 · function

```
void GenericSchemaValidator::AddErrorInstanceLocation(ValueType & result,bool parent)
```

AST · строки 3085–3094

```
3086 Объявляет — GenericStringBuffer<EncodingType> sb;
3087 Объявляет — PointerType instancePointer = GetInvalidDocumentPointer();
3088 Вызывает ((parent && instancePointer.GetTokenCount() > 0) ? PointerType(instancePointer.GetTokens(), instancePointer.GetTokenCount() - 1) : instancePointer).StringifyUriFragment(sb)
3091 Объявляет — ValueType instanceRef(sb.GetString(), static_cast<SizeType>(sb.GetSize() / sizeof(Ch)), GetStateAllocator());
3093 Вызывает result.AddMember(GetInstanceRefString(), instanceRef, GetStateAllocator())
```

<a id="sym-1899422"></a>

## GenericSchemaValidator::AddErrorSchemaLocation

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3096 · function

```
void GenericSchemaValidator::AddErrorSchemaLocation(ValueType & result,PointerType schema=PointerType ())
```

AST · строки 3096–3105

```
3097 Объявляет — GenericStringBuffer<EncodingType> sb;
3098 Объявляет — SizeType len = CurrentSchema().GetURI().GetStringLength();
3099 Если (len)
3099   Вызывает memcpy(sb.Push(len), CurrentSchema().GetURI().GetString(), len * sizeof(Ch))
3100 Если (schema.GetTokenCount())
3100   Вызывает schema.StringifyUriFragment(sb)
3101 Иначе
3101   Вызывает GetInvalidSchemaPointer().StringifyUriFragment(sb)
3102 Объявляет — ValueType schemaRef(sb.GetString(), static_cast<SizeType>(sb.GetSize() / sizeof(Ch)), GetStateAllocator());
3104 Вызывает result.AddMember(GetSchemaRefString(), schemaRef, GetStateAllocator())
```

<a id="sym-1899423"></a>

## GenericSchemaValidator::AddErrorCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3107 · function

```
void GenericSchemaValidator::AddErrorCode(ValueType & result,const ValidateErrorCode code)
```

AST · строки 3107–3109

```
3108 Вызывает result.AddMember(GetErrorCodeString(), code, GetStateAllocator())
```

<a id="sym-1899424"></a>

## GenericSchemaValidator::AddError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3111 · function

```
void GenericSchemaValidator::AddError(ValueType & keyword,ValueType & error)
```

AST · строки 3111–3123

```
3112 Объявляет — typename ValueType::MemberIterator member = error_.FindMember(keyword);
3113 Если (member == error_.MemberEnd())
3114   Вызывает error_.AddMember(keyword, error, GetStateAllocator())
3115 Иначе
3116   Если (member->value.IsObject())
3117     Объявляет — ValueType errors(kArrayType);
3118     Вызывает errors.PushBack(member->value, GetStateAllocator())
3119     Записывает в member->value значение errors
3121   Вызывает member->value.PushBack(error, GetStateAllocator())
```

<a id="sym-1899425"></a>

## GenericSchemaValidator::AddCurrentError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3125 · function

```
void GenericSchemaValidator::AddCurrentError(const ValidateErrorCode code,bool parent=false)
```

AST · строки 3125–3130

```
3126 Вызывает AddErrorCode(currentError_, code)
3127 Вызывает AddErrorInstanceLocation(currentError_, parent)
3128 Вызывает AddErrorSchemaLocation(currentError_)
3129 Вызывает AddError(ValueType(SchemaType::GetValidateErrorKeyword(code), GetStateAllocator(), false).Move(), currentError_)
```

<a id="sym-1899426"></a>

## GenericSchemaValidator::MergeError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3132 · function

```
void GenericSchemaValidator::MergeError(ValueType & other)
```

AST · строки 3132–3136

```
3133 Цикл — for (typename ValueType::MemberIterator it = other.MemberBegin(), end = other.MemberEnd(); it != end; ++it)
3134   Вызывает AddError(it->name, it->value)
```

<a id="sym-1899427"></a>

## GenericSchemaValidator::AddNumberError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3138 · function

```
void GenericSchemaValidator::AddNumberError(const ValidateErrorCode code,ValueType & actual,const SValue & expected,const typename SchemaType::ValueType & (* exclusive)()=0)
```

AST · строки 3138–3146

```
3140 Вызывает currentError_.SetObject()
3141 Вызывает currentError_.AddMember(GetActualString(), actual, GetStateAllocator())
3142 Вызывает currentError_.AddMember(GetExpectedString(), ValueType(expected, GetStateAllocator()).Move(), GetStateAllocator())
3143 Если (exclusive)
3144   Вызывает currentError_.AddMember(ValueType(exclusive(), GetStateAllocator()).Move(), true, GetStateAllocator())
3145 Вызывает AddCurrentError(code)
```

<a id="sym-1899428"></a>

## GenericSchemaValidator::AddErrorArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3148 · function

```
void GenericSchemaValidator::AddErrorArray(const ValidateErrorCode code,ISchemaValidator ** subvalidators,SizeType count)
```

AST · строки 3148–3156

```
3150 Объявляет — ValueType errors(kArrayType);
3151 Цикл — for (SizeType i = 0; i < count; ++i)
3152   Вызывает errors.PushBack(static_cast<GenericSchemaValidator*>(subvalidators[i])->GetError(), GetStateAllocator())
3153 Вызывает currentError_.SetObject()
3154 Вызывает currentError_.AddMember(GetErrorsString(), errors, GetStateAllocator())
3155 Вызывает AddCurrentError(code)
```

<a id="sym-1899429"></a>

## GenericSchemaValidator::CurrentSchema

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3158 · function

```
const SchemaType & GenericSchemaValidator::CurrentSchema() const
```

Границы Ctags · строки 3158–3158

```
3158 Возвращает *schemaStack_.template Top<Context>()->schema
```

<a id="sym-1899430"></a>

## GenericSchemaValidator::CurrentContext

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3159 · function

```
Context & GenericSchemaValidator::CurrentContext()
```

Границы Ctags · строки 3159–3159

```
3159 Возвращает *schemaStack_.template Top<Context>()
```

<a id="sym-1899431"></a>

## GenericSchemaValidator::CurrentContext

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3160 · function

```
const Context & GenericSchemaValidator::CurrentContext() const
```

Границы Ctags · строки 3160–3160

```
3160 Возвращает *schemaStack_.template Top<Context>()
```

<a id="sym-1899432"></a>

## SchemaValidatingReader::SchemaValidatingReader

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3211 · function

```
SchemaValidatingReader::SchemaValidatingReader(InputStream & is,const SchemaDocumentType & sd)
```

AST · строки 3211–3211

```
3211 Инициализирует — : is_(is), sd_(sd), invalidSchemaKeyword_(), invalidSchemaCode_(kValidateErrorNone), error_(kObjectType), isValid_(true)
3211 Пустое тело функции.
```

<a id="sym-1899433"></a>

## SchemaValidatingReader::operator ()

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3214 · function

```
bool SchemaValidatingReader::operator ()(Handler & handler)
```

AST · строки 3214–3235

```
3215 Объявляет — GenericReader<SourceEncoding, typename SchemaDocumentType::EncodingType, StackAllocator> reader;
3216 Объявляет — GenericSchemaValidator<SchemaDocumentType, Handler> validator(sd_, handler);
3217 Записывает в parseResult_ значение reader.template Parse<parseFlags>(is_, validator)
3219 Записывает в isValid_ значение validator.IsValid()
3220 Если (isValid_)
3221   Записывает в invalidSchemaPointer_ значение PointerType()
3222   Записывает в invalidSchemaKeyword_ значение 0
3223   Записывает в invalidDocumentPointer_ значение PointerType()
3224   Вызывает error_.SetObject()
3226 Иначе
3227   Записывает в invalidSchemaPointer_ значение validator.GetInvalidSchemaPointer()
3228   Записывает в invalidSchemaKeyword_ значение validator.GetInvalidSchemaKeyword()
3229   Записывает в invalidSchemaCode_ значение validator.GetInvalidSchemaCode()
3230   Записывает в invalidDocumentPointer_ значение validator.GetInvalidDocumentPointer()
3231   Вызывает error_.CopyFrom(validator.GetError(), allocator_)
3234 Возвращает parseResult_
```

<a id="sym-1899434"></a>

## SchemaValidatingReader::GetParseResult

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3237 · function

```
const ParseResult & SchemaValidatingReader::GetParseResult() const
```

Границы Ctags · строки 3237–3237

```
3237 Возвращает parseResult_
```

<a id="sym-1899435"></a>

## SchemaValidatingReader::IsValid

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3238 · function

```
bool SchemaValidatingReader::IsValid() const
```

AST · строки 3238–3238

```
3238 Возвращает isValid_
```

<a id="sym-1899436"></a>

## SchemaValidatingReader::GetInvalidSchemaPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3239 · function

```
const PointerType & SchemaValidatingReader::GetInvalidSchemaPointer() const
```

Границы Ctags · строки 3239–3239

```
3239 Возвращает invalidSchemaPointer_
```

<a id="sym-1899437"></a>

## SchemaValidatingReader::GetInvalidSchemaKeyword

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3240 · function

```
const Ch * SchemaValidatingReader::GetInvalidSchemaKeyword() const
```

AST · строки 3240–3240

```
3240 Возвращает invalidSchemaKeyword_
```

<a id="sym-1899438"></a>

## SchemaValidatingReader::GetInvalidDocumentPointer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3241 · function

```
const PointerType & SchemaValidatingReader::GetInvalidDocumentPointer() const
```

Границы Ctags · строки 3241–3241

```
3241 Возвращает invalidDocumentPointer_
```

<a id="sym-1899439"></a>

## SchemaValidatingReader::GetError

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3242 · function

```
const ValueType & SchemaValidatingReader::GetError() const
```

Границы Ctags · строки 3242–3242

```
3242 Возвращает error_
```

<a id="sym-1899440"></a>

## SchemaValidatingReader::GetInvalidSchemaCode

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/schema.h, строка 3243 · function

```
ValidateErrorCode SchemaValidatingReader::GetInvalidSchemaCode() const
```

AST · строки 3243–3243

```
3243 Возвращает invalidSchemaCode_
```

<a id="sym-1899441"></a>

## PutReserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 84 · function

```
void PutReserve(Stream & stream,size_t count)
```

AST · строки 84–87

```
85 Операция — (void)stream
86 Операция — (void)count
```

<a id="sym-1899442"></a>

## PutUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 91 · function

```
void PutUnsafe(Stream & stream,typename Stream::Ch c)
```

Передаёт управление stream.Put с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 91–93

```
92 Вызывает stream.Put(c)
```

<a id="sym-1899443"></a>

## PutN

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 97 · function

```
void PutN(Stream & stream,Ch c,size_t n)
```

AST · строки 97–101

```
98 Вызывает PutReserve(stream, n)
99 Цикл — for (size_t i = 0; i < n; i++)
100   Вызывает PutUnsafe(stream, c)
```

<a id="sym-1899444"></a>

## GenericStreamWrapper::GenericStreamWrapper

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 122 · function

```
GenericStreamWrapper::GenericStreamWrapper(InputStream & is)
```

AST · строки 122–122

```
122 Инициализирует — : is_(is)
122 Пустое тело функции.
```

<a id="sym-1899445"></a>

## GenericStreamWrapper::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 124 · function

```
Ch GenericStreamWrapper::Peek() const
```

Возвращает результат is_.Peek без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает is_.Peek()
```

<a id="sym-1899446"></a>

## GenericStreamWrapper::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 125 · function

```
Ch GenericStreamWrapper::Take()
```

Возвращает результат is_.Take без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает is_.Take()
```

<a id="sym-1899447"></a>

## GenericStreamWrapper::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 126 · function

```
size_t GenericStreamWrapper::Tell()
```

Возвращает результат is_.Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает is_.Tell()
```

<a id="sym-1899448"></a>

## GenericStreamWrapper::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 127 · function

```
Ch * GenericStreamWrapper::PutBegin()
```

Возвращает результат is_.PutBegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает is_.PutBegin()
```

<a id="sym-1899449"></a>

## GenericStreamWrapper::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 128 · function

```
void GenericStreamWrapper::Put(Ch ch)
```

Передаёт управление is_.Put с аргументами ch. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает is_.Put(ch)
```

<a id="sym-1899450"></a>

## GenericStreamWrapper::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 129 · function

```
void GenericStreamWrapper::Flush()
```

Передаёт управление is_.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–129

```
129 Вызывает is_.Flush()
```

<a id="sym-1899451"></a>

## GenericStreamWrapper::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 130 · function

```
size_t GenericStreamWrapper::PutEnd(Ch * ch)
```

Возвращает результат is_.PutEnd с аргументами ch. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает is_.PutEnd(ch)
```

<a id="sym-1899452"></a>

## GenericStreamWrapper::Peek4

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 133 · function

```
const Ch * GenericStreamWrapper::Peek4() const
```

Возвращает результат is_.Peek4 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает is_.Peek4()
```

<a id="sym-1899453"></a>

## GenericStreamWrapper::GetType

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 136 · function

```
UTFType GenericStreamWrapper::GetType() const
```

Возвращает результат is_.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает is_.GetType()
```

<a id="sym-1899454"></a>

## GenericStreamWrapper::HasBOM

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 137 · function

```
bool GenericStreamWrapper::HasBOM() const
```

Возвращает результат is_.HasBOM без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает is_.HasBOM()
```

<a id="sym-1899455"></a>

## GenericStringStream::GenericStringStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 157 · function

```
GenericStringStream::GenericStringStream(const Ch * src)
```

AST · строки 157–157

```
157 Инициализирует — : src_(src), head_(src)
157 Пустое тело функции.
```

<a id="sym-1899456"></a>

## GenericStringStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 159 · function

```
Ch GenericStringStream::Peek() const
```

AST · строки 159–159

```
159 Возвращает *src_
```

<a id="sym-1899457"></a>

## GenericStringStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 160 · function

```
Ch GenericStringStream::Take()
```

AST · строки 160–160

```
160 Возвращает *src_++
```

<a id="sym-1899458"></a>

## GenericStringStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 161 · function

```
size_t GenericStringStream::Tell() const
```

AST · строки 161–161

```
161 Возвращает static_cast<size_t>(src_ - head_)
```

<a id="sym-1899459"></a>

## GenericStringStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 163 · function

```
Ch * GenericStringStream::PutBegin()
```

AST · строки 163–163

```
163 Вызывает RAPIDJSON_ASSERT(false)
163 Возвращает 0
```

<a id="sym-1899460"></a>

## GenericStringStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 164 · function

```
void GenericStringStream::Put(Ch)
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1899461"></a>

## GenericStringStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 165 · function

```
void GenericStringStream::Flush()
```

Передаёт управление RAPIDJSON_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает RAPIDJSON_ASSERT(false)
```

<a id="sym-1899462"></a>

## GenericStringStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 166 · function

```
size_t GenericStringStream::PutEnd(Ch *)
```

AST · строки 166–166

```
166 Вызывает RAPIDJSON_ASSERT(false)
166 Возвращает 0
```

<a id="sym-1899463"></a>

## GenericInsituStringStream::GenericInsituStringStream

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 191 · function

```
GenericInsituStringStream::GenericInsituStringStream(Ch * src)
```

AST · строки 191–191

```
191 Инициализирует — : src_(src), dst_(0), head_(src)
191 Пустое тело функции.
```

<a id="sym-1899464"></a>

## GenericInsituStringStream::Peek

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 194 · function

```
Ch GenericInsituStringStream::Peek()
```

AST · строки 194–194

```
194 Возвращает *src_
```

<a id="sym-1899465"></a>

## GenericInsituStringStream::Take

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 195 · function

```
Ch GenericInsituStringStream::Take()
```

AST · строки 195–195

```
195 Возвращает *src_++
```

<a id="sym-1899466"></a>

## GenericInsituStringStream::Tell

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 196 · function

```
size_t GenericInsituStringStream::Tell()
```

AST · строки 196–196

```
196 Возвращает static_cast<size_t>(src_ - head_)
```

<a id="sym-1899467"></a>

## GenericInsituStringStream::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 199 · function

```
void GenericInsituStringStream::Put(Ch c)
```

AST · строки 199–199

```
199 Вызывает RAPIDJSON_ASSERT(dst_ != 0)
199 Записывает в *dst_++ значение c
```

<a id="sym-1899468"></a>

## GenericInsituStringStream::PutBegin

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 201 · function

```
Ch * GenericInsituStringStream::PutBegin()
```

AST · строки 201–201

```
201 Возвращает dst_ = src_
```

<a id="sym-1899469"></a>

## GenericInsituStringStream::PutEnd

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 202 · function

```
size_t GenericInsituStringStream::PutEnd(Ch * begin)
```

AST · строки 202–202

```
202 Возвращает static_cast<size_t>(dst_ - begin)
```

<a id="sym-1899470"></a>

## GenericInsituStringStream::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 203 · function

```
void GenericInsituStringStream::Flush()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1899471"></a>

## GenericInsituStringStream::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 205 · function

```
Ch * GenericInsituStringStream::Push(size_t count)
```

AST · строки 205–205

```
205 Объявляет — Ch* begin = dst_;
205 Обновляет dst_ операцией += с count
205 Возвращает begin
```

<a id="sym-1899472"></a>

## GenericInsituStringStream::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stream.h, строка 206 · function

```
void GenericInsituStringStream::Pop(size_t count)
```

AST · строки 206–206

```
206 Обновляет dst_ операцией -= с count
```

<a id="sym-1899473"></a>

## GenericStringBuffer::GenericStringBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 45 · function

```
GenericStringBuffer::GenericStringBuffer(Allocator * allocator=0,size_t capacity=kDefaultCapacity)
```

AST · строки 45–45

```
45 Инициализирует — : stack_(allocator, capacity)
45 Пустое тело функции.
```

<a id="sym-1899474"></a>

## GenericStringBuffer::GenericStringBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 48 · function

```
GenericStringBuffer::GenericStringBuffer(GenericStringBuffer && rhs)
```

AST · строки 48–48

```
48 Инициализирует — : stack_(std::move(rhs.stack_))
48 Пустое тело функции.
```

<a id="sym-1899475"></a>

## GenericStringBuffer::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 49 · function

```
GenericStringBuffer & GenericStringBuffer::operator =(GenericStringBuffer && rhs)
```

Границы Ctags · строки 49–53

```
50 Если (&rhs != this)
51   Записывает в stack_ значение std::move(rhs.stack_)
52 Возвращает *this
```

<a id="sym-1899476"></a>

## GenericStringBuffer::Put

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 56 · function

```
void GenericStringBuffer::Put(Ch c)
```

AST · строки 56–56

```
56 Записывает в *stack_.template Push<Ch>() значение c
```

<a id="sym-1899477"></a>

## GenericStringBuffer::PutUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 57 · function

```
void GenericStringBuffer::PutUnsafe(Ch c)
```

AST · строки 57–57

```
57 Записывает в *stack_.template PushUnsafe<Ch>() значение c
```

<a id="sym-1899478"></a>

## GenericStringBuffer::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 58 · function

```
void GenericStringBuffer::Flush()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1899479"></a>

## GenericStringBuffer::Clear

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 60 · function

```
void GenericStringBuffer::Clear()
```

Передаёт управление stack_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает stack_.Clear()
```

<a id="sym-1899480"></a>

## GenericStringBuffer::ShrinkToFit

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 61 · function

```
void GenericStringBuffer::ShrinkToFit()
```

AST · строки 61–66

```
63 Записывает в *stack_.template Push<Ch>() значение '\0'
64 Вызывает stack_.ShrinkToFit()
65 Вызывает stack_.template Pop<Ch>(1)
```

<a id="sym-1899481"></a>

## GenericStringBuffer::Reserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 68 · function

```
void GenericStringBuffer::Reserve(size_t count)
```

AST · строки 68–68

```
68 Вызывает stack_.template Reserve<Ch>(count)
```

<a id="sym-1899482"></a>

## GenericStringBuffer::Push

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 69 · function

```
Ch * GenericStringBuffer::Push(size_t count)
```

AST · строки 69–69

```
69 Возвращает stack_.template Push<Ch>(count)
```

<a id="sym-1899483"></a>

## GenericStringBuffer::PushUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 70 · function

```
Ch * GenericStringBuffer::PushUnsafe(size_t count)
```

AST · строки 70–70

```
70 Возвращает stack_.template PushUnsafe<Ch>(count)
```

<a id="sym-1899484"></a>

## GenericStringBuffer::Pop

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 71 · function

```
void GenericStringBuffer::Pop(size_t count)
```

AST · строки 71–71

```
71 Вызывает stack_.template Pop<Ch>(count)
```

<a id="sym-1899485"></a>

## GenericStringBuffer::GetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 73 · function

```
const Ch * GenericStringBuffer::GetString() const
```

AST · строки 73–79

```
75 Записывает в *stack_.template Push<Ch>() значение '\0'
76 Вызывает stack_.template Pop<Ch>(1)
78 Возвращает stack_.template Bottom<Ch>()
```

<a id="sym-1899486"></a>

## GenericStringBuffer::GetSize

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 82 · function

```
size_t GenericStringBuffer::GetSize() const
```

Возвращает результат stack_.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает stack_.GetSize()
```

<a id="sym-1899487"></a>

## GenericStringBuffer::GetLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 85 · function

```
size_t GenericStringBuffer::GetLength() const
```

AST · строки 85–85

```
85 Возвращает stack_.GetSize() / sizeof(Ch)
```

<a id="sym-1899488"></a>

## GenericStringBuffer::GenericStringBuffer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 92 · prototype

```
GenericStringBuffer::GenericStringBuffer(const GenericStringBuffer &)
```

Комментарий исходника

```
Prohibit copy constructor & assignment operator.
```

<a id="sym-1899489"></a>

## GenericStringBuffer::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 93 · prototype

```
GenericStringBuffer & GenericStringBuffer::operator =(const GenericStringBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899490"></a>

## PutReserve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 100 · function

```
void PutReserve(GenericStringBuffer<Encoding,Allocator> & stream,size_t count)
```

Передаёт управление stream.Reserve с аргументами count. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
101 Вызывает stream.Reserve(count)
```

<a id="sym-1899491"></a>

## PutUnsafe

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 105 · function

```
void PutUnsafe(GenericStringBuffer<Encoding,Allocator> & stream,typename Encoding::Ch c)
```

Передаёт управление stream.PutUnsafe с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 105–107

```
106 Вызывает stream.PutUnsafe(c)
```

<a id="sym-1899492"></a>

## PutN

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/stringbuffer.h, строка 111 · function

```
void PutN(GenericStringBuffer<UTF8<>> & stream,char c,size_t n)
```

AST · строки 111–113

```
112 Вызывает std::memset(stream.stack_.Push<char>(n), c, n * sizeof(c))
```

<a id="sym-1899493"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 41 · function

```
GenericUri::GenericUri(Allocator * allocator=0)
```

AST · строки 41–42

```
41 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(allocator), ownAllocator_()
41 Пустое тело функции.
```

<a id="sym-1899494"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 44 · function

```
GenericUri::GenericUri(const Ch * uri,SizeType len,Allocator * allocator=0)
```

AST · строки 44–46

```
44 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(allocator), ownAllocator_()
45 Вызывает Parse(uri, len)
```

<a id="sym-1899495"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 48 · function

```
GenericUri::GenericUri(const Ch * uri,Allocator * allocator=0)
```

AST · строки 48–50

```
48 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(allocator), ownAllocator_()
49 Вызывает Parse(uri, internal::StrLen<Ch>(uri))
```

<a id="sym-1899496"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 53 · function

```
GenericUri::GenericUri(const T & uri,Allocator * allocator=0)
```

AST · строки 53–56

```
53 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(allocator), ownAllocator_()
54 Объявляет — const Ch* u = uri.template Get<const Ch*>();
55 Вызывает Parse(u, internal::StrLen<Ch>(u))
```

<a id="sym-1899497"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 59 · function

```
GenericUri::GenericUri(const String & uri,Allocator * allocator=0)
```

AST · строки 59–61

```
59 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(allocator), ownAllocator_()
60 Вызывает Parse(uri.c_str(), internal::StrLen<Ch>(uri.c_str()))
```

<a id="sym-1899498"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 65 · function

```
GenericUri::GenericUri(const GenericUri & rhs)
```

AST · строки 65–67

```
65 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(), ownAllocator_()
66 Записывает в *this значение rhs
```

<a id="sym-1899499"></a>

## GenericUri::GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 70 · function

```
GenericUri::GenericUri(const GenericUri & rhs,Allocator * allocator)
```

AST · строки 70–72

```
70 Инициализирует — : uri_(), base_(), scheme_(), auth_(), path_(), query_(), frag_(), allocator_(allocator), ownAllocator_()
71 Записывает в *this значение rhs
```

<a id="sym-1899500"></a>

## GenericUri::~GenericUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 75 · function

```
GenericUri::~GenericUri()
```

AST · строки 75–78

```
76 Вызывает Free()
77 Вызывает RAPIDJSON_DELETE(ownAllocator_)
```

<a id="sym-1899501"></a>

## GenericUri::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 81 · function

```
GenericUri & GenericUri::operator =(const GenericUri & rhs)
```

Границы Ctags · строки 81–95

```
82 Если (this != &rhs)
84   Вызывает Free()
85   Вызывает Allocate(rhs.GetStringLength())
86   Записывает в auth_ значение CopyPart(scheme_, rhs.scheme_, rhs.GetSchemeStringLength())
87   Записывает в path_ значение CopyPart(auth_, rhs.auth_, rhs.GetAuthStringLength())
88   Записывает в query_ значение CopyPart(path_, rhs.path_, rhs.GetPathStringLength())
89   Записывает в frag_ значение CopyPart(query_, rhs.query_, rhs.GetQueryStringLength())
90   Записывает в base_ значение CopyPart(frag_, rhs.frag_, rhs.GetFragStringLength())
91   Записывает в uri_ значение CopyPart(base_, rhs.base_, rhs.GetBaseStringLength())
92   Вызывает CopyPart(uri_, rhs.uri_, rhs.GetStringLength())
94 Возвращает *this
```

<a id="sym-1899502"></a>

## GenericUri::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 99 · function

```
void GenericUri::Get(T & uri,Allocator & allocator)
```

AST · строки 99–101

```
100 Вызывает uri.template Set<const Ch*>(this->GetString(), allocator)
```

<a id="sym-1899503"></a>

## GenericUri::GetString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 103 · function

```
const Ch * GenericUri::GetString() const
```

AST · строки 103–103

```
103 Возвращает uri_
```

<a id="sym-1899504"></a>

## GenericUri::GetStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 104 · function

```
SizeType GenericUri::GetStringLength() const
```

AST · строки 104–104

```
104 Возвращает uri_ == 0 ? 0 : internal::StrLen<Ch>(uri_)
```

<a id="sym-1899505"></a>

## GenericUri::GetBaseString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 105 · function

```
const Ch * GenericUri::GetBaseString() const
```

AST · строки 105–105

```
105 Возвращает base_
```

<a id="sym-1899506"></a>

## GenericUri::GetBaseStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 106 · function

```
SizeType GenericUri::GetBaseStringLength() const
```

AST · строки 106–106

```
106 Возвращает base_ == 0 ? 0 : internal::StrLen<Ch>(base_)
```

<a id="sym-1899507"></a>

## GenericUri::GetSchemeString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 107 · function

```
const Ch * GenericUri::GetSchemeString() const
```

AST · строки 107–107

```
107 Возвращает scheme_
```

<a id="sym-1899508"></a>

## GenericUri::GetSchemeStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 108 · function

```
SizeType GenericUri::GetSchemeStringLength() const
```

AST · строки 108–108

```
108 Возвращает scheme_ == 0 ? 0 : internal::StrLen<Ch>(scheme_)
```

<a id="sym-1899509"></a>

## GenericUri::GetAuthString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 109 · function

```
const Ch * GenericUri::GetAuthString() const
```

AST · строки 109–109

```
109 Возвращает auth_
```

<a id="sym-1899510"></a>

## GenericUri::GetAuthStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 110 · function

```
SizeType GenericUri::GetAuthStringLength() const
```

AST · строки 110–110

```
110 Возвращает auth_ == 0 ? 0 : internal::StrLen<Ch>(auth_)
```

<a id="sym-1899511"></a>

## GenericUri::GetPathString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 111 · function

```
const Ch * GenericUri::GetPathString() const
```

AST · строки 111–111

```
111 Возвращает path_
```

<a id="sym-1899512"></a>

## GenericUri::GetPathStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 112 · function

```
SizeType GenericUri::GetPathStringLength() const
```

AST · строки 112–112

```
112 Возвращает path_ == 0 ? 0 : internal::StrLen<Ch>(path_)
```

<a id="sym-1899513"></a>

## GenericUri::GetQueryString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 113 · function

```
const Ch * GenericUri::GetQueryString() const
```

AST · строки 113–113

```
113 Возвращает query_
```

<a id="sym-1899514"></a>

## GenericUri::GetQueryStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 114 · function

```
SizeType GenericUri::GetQueryStringLength() const
```

AST · строки 114–114

```
114 Возвращает query_ == 0 ? 0 : internal::StrLen<Ch>(query_)
```

<a id="sym-1899515"></a>

## GenericUri::GetFragString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 115 · function

```
const Ch * GenericUri::GetFragString() const
```

AST · строки 115–115

```
115 Возвращает frag_
```

<a id="sym-1899516"></a>

## GenericUri::GetFragStringLength

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 116 · function

```
SizeType GenericUri::GetFragStringLength() const
```

AST · строки 116–116

```
116 Возвращает frag_ == 0 ? 0 : internal::StrLen<Ch>(frag_)
```

<a id="sym-1899517"></a>

## GenericUri::Get

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 119 · function

```
String GenericUri::Get(const GenericUri & uri)
```

AST · строки 119–119

```
119 Возвращает String(uri.GetString(), uri.GetStringLength())
```

<a id="sym-1899518"></a>

## GenericUri::GetBase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 120 · function

```
String GenericUri::GetBase(const GenericUri & uri)
```

AST · строки 120–120

```
120 Возвращает String(uri.GetBaseString(), uri.GetBaseStringLength())
```

<a id="sym-1899519"></a>

## GenericUri::GetScheme

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 121 · function

```
String GenericUri::GetScheme(const GenericUri & uri)
```

AST · строки 121–121

```
121 Возвращает String(uri.GetSchemeString(), uri.GetSchemeStringLength())
```

<a id="sym-1899520"></a>

## GenericUri::GetAuth

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 122 · function

```
String GenericUri::GetAuth(const GenericUri & uri)
```

AST · строки 122–122

```
122 Возвращает String(uri.GetAuthString(), uri.GetAuthStringLength())
```

<a id="sym-1899521"></a>

## GenericUri::GetPath

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 123 · function

```
String GenericUri::GetPath(const GenericUri & uri)
```

AST · строки 123–123

```
123 Возвращает String(uri.GetPathString(), uri.GetPathStringLength())
```

<a id="sym-1899522"></a>

## GenericUri::GetQuery

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 124 · function

```
String GenericUri::GetQuery(const GenericUri & uri)
```

AST · строки 124–124

```
124 Возвращает String(uri.GetQueryString(), uri.GetQueryStringLength())
```

<a id="sym-1899523"></a>

## GenericUri::GetFrag

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 125 · function

```
String GenericUri::GetFrag(const GenericUri & uri)
```

AST · строки 125–125

```
125 Возвращает String(uri.GetFragString(), uri.GetFragStringLength())
```

<a id="sym-1899524"></a>

## GenericUri::operator ==

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 129 · function

```
bool GenericUri::operator ==(const GenericUri & rhs) const
```

Возвращает результат Match с аргументами rhs, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает Match(rhs, true)
```

<a id="sym-1899525"></a>

## GenericUri::operator !=

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 133 · function

```
bool GenericUri::operator !=(const GenericUri & rhs) const
```

AST · строки 133–135

```
134 Возвращает !Match(rhs, true)
```

<a id="sym-1899526"></a>

## GenericUri::Match

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 137 · function

```
bool GenericUri::Match(const GenericUri & uri,bool full=true) const
```

AST · строки 137–150

```
138 Объявляет — Ch* s1;
139 Объявляет — Ch* s2;
140 Если (full)
141   Записывает в s1 значение uri_
142   Записывает в s2 значение uri.uri_
143 Иначе
144   Записывает в s1 значение base_
145   Записывает в s2 значение uri.base_
147 Если (s1 == s2)
147   Возвращает true
148 Если (s1 == 0 || s2 == 0)
148   Возвращает false
149 Возвращает internal::StrCmp<Ch>(s1, s2) == 0
```

<a id="sym-1899527"></a>

## GenericUri::Resolve

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 156 · function

```
GenericUri GenericUri::Resolve(const GenericUri & baseuri,Allocator * allocator=0)
```

AST · строки 156–226

```
157 Объявляет — GenericUri resuri;
158 Записывает в resuri.allocator_ значение allocator
160 Вызывает resuri.Allocate(GetStringLength() + baseuri.GetStringLength() + 1)
162 Если (!(GetSchemeStringLength() == 0))
164   Записывает в resuri.auth_ значение CopyPart(resuri.scheme_, scheme_, GetSchemeStringLength())
165   Записывает в resuri.path_ значение CopyPart(resuri.auth_, auth_, GetAuthStringLength())
166   Записывает в resuri.query_ значение CopyPart(resuri.path_, path_, GetPathStringLength())
167   Записывает в resuri.frag_ значение CopyPart(resuri.query_, query_, GetQueryStringLength())
168   Вызывает resuri.RemoveDotSegments()
169 Иначе
171   Записывает в resuri.auth_ значение CopyPart(resuri.scheme_, baseuri.scheme_, baseuri.GetSchemeStringLength())
172   Если (!(GetAuthStringLength() == 0))
174     Записывает в resuri.path_ значение CopyPart(resuri.auth_, auth_, GetAuthStringLength())
175     Записывает в resuri.query_ значение CopyPart(resuri.path_, path_, GetPathStringLength())
176     Записывает в resuri.frag_ значение CopyPart(resuri.query_, query_, GetQueryStringLength())
177     Вызывает resuri.RemoveDotSegments()
178   Иначе
180     Записывает в resuri.path_ значение CopyPart(resuri.auth_, baseuri.auth_, baseuri.GetAuthStringLength())
181     Если (GetPathStringLength() == 0)
183       Записывает в resuri.query_ значение CopyPart(resuri.path_, baseuri.path_, baseuri.GetPathStringLength())
184       Если (GetQueryStringLength() == 0)
186         Записывает в resuri.frag_ значение CopyPart(resuri.query_, baseuri.query_, baseuri.GetQueryStringLength())
187       Иначе
189         Записывает в resuri.frag_ значение CopyPart(resuri.query_, query_, GetQueryStringLength())
191     Иначе
192       Если (path_[0] == '/')
194         Записывает в resuri.query_ значение CopyPart(resuri.path_, path_, GetPathStringLength())
195         Вызывает resuri.RemoveDotSegments()
196       Иначе
198         Объявляет — size_t pos = 0;
199         Если (!(baseuri.GetAuthStringLength() == 0) && baseuri.GetPathStringLength() == 0)
200           Записывает в resuri.path_[pos] значение '/'
201           Операция — pos++
203         Объявляет — size_t lastslashpos = baseuri.GetPathStringLength();
204         Цикл с условием — while (lastslashpos > 0)
205           Если (baseuri.path_[lastslashpos - 1] == '/')
205             Выходит из ближайшего цикла или switch — break;
206           Операция — lastslashpos--
208         Вызывает std::memcpy(&resuri.path_[pos], baseuri.path_, lastslashpos * sizeof(Ch))
209         Обновляет pos операцией += с lastslashpos
210         Записывает в resuri.query_ значение CopyPart(&resuri.path_[pos], path_, GetPathStringLength())
211         Вызывает resuri.RemoveDotSegments()
214       Записывает в resuri.frag_ значение CopyPart(resuri.query_, query_, GetQueryStringLength())
219 Записывает в resuri.base_ значение CopyPart(resuri.frag_, frag_, GetFragStringLength())
222 Вызывает resuri.SetBase()
223 Записывает в resuri.uri_ значение resuri.base_ + resuri.GetBaseStringLength() + 1
224 Вызывает resuri.SetUri()
225 Возвращает resuri
```

<a id="sym-1899528"></a>

## GenericUri::GetAllocator

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 229 · function

```
Allocator & GenericUri::GetAllocator()
```

Границы Ctags · строки 229–229

```
229 Возвращает *allocator_
```

<a id="sym-1899529"></a>

## GenericUri::Allocate

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 234 · function

```
std::size_t GenericUri::Allocate(std::size_t len)
```

AST · строки 234–264

```
236 Если (!allocator_)
237   Записывает в ownAllocator_ значение allocator_ = RAPIDJSON_NEW(Allocator)()
242 Объявляет — size_t total = (3 * len + 7) * sizeof(Ch);
243 Записывает в scheme_ значение static_cast<Ch*>(allocator_->Malloc(total))
244 Записывает в *scheme_ значение '\0'
245 Записывает в auth_ значение scheme_
246 Операция — auth_++
247 Записывает в *auth_ значение '\0'
248 Записывает в path_ значение auth_
249 Операция — path_++
250 Записывает в *path_ значение '\0'
251 Записывает в query_ значение path_
252 Операция — query_++
253 Записывает в *query_ значение '\0'
254 Записывает в frag_ значение query_
255 Операция — frag_++
256 Записывает в *frag_ значение '\0'
257 Записывает в base_ значение frag_
258 Операция — base_++
259 Записывает в *base_ значение '\0'
260 Записывает в uri_ значение base_
261 Операция — uri_++
262 Записывает в *uri_ значение '\0'
263 Возвращает total
```

<a id="sym-1899530"></a>

## GenericUri::Free

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 267 · function

```
void GenericUri::Free()
```

AST · строки 267–272

```
268 Если (scheme_)
269   Вызывает Allocator::Free(scheme_)
270   Записывает в scheme_ значение 0
```

<a id="sym-1899531"></a>

## GenericUri::Parse

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 277 · function

```
void GenericUri::Parse(const Ch * uri,std::size_t len)
```

AST · строки 277–371

```
278 Объявляет — std::size_t start = 0, pos1 = 0, pos2 = 0;
279 Вызывает Allocate(len)
282 Если (start < len)
283   Цикл с условием — while (pos1 < len)
284     Если (uri[pos1] == ':')
284       Выходит из ближайшего цикла или switch — break;
285     Операция — pos1++
287   Если (pos1 != len)
288     Цикл с условием — while (pos2 < len)
289       Если (uri[pos2] == '/')
289         Выходит из ближайшего цикла или switch — break;
290       Если (uri[pos2] == '?')
290         Выходит из ближайшего цикла или switch — break;
291       Если (uri[pos2] == '#')
291         Выходит из ближайшего цикла или switch — break;
292       Операция — pos2++
294     Если (pos1 < pos2)
295       Операция — pos1++
296       Вызывает std::memcpy(scheme_, &uri[start], pos1 * sizeof(Ch))
297       Записывает в scheme_[pos1] значение '\0'
298       Записывает в start значение pos1
304 Записывает в auth_ значение scheme_ + GetSchemeStringLength()
305 Операция — auth_++
306 Записывает в *auth_ значение '\0'
307 Если (start < len - 1 && uri[start] == '/' && uri[start + 1] == '/')
308   Записывает в pos2 значение start + 2
309   Цикл с условием — while (pos2 < len)
310     Если (uri[pos2] == '/')
310       Выходит из ближайшего цикла или switch — break;
311     Если (uri[pos2] == '?')
311       Выходит из ближайшего цикла или switch — break;
312     Если (uri[pos2] == '#')
312       Выходит из ближайшего цикла или switch — break;
313     Операция — pos2++
315   Вызывает std::memcpy(auth_, &uri[start], (pos2 - start) * sizeof(Ch))
316   Записывает в auth_[pos2 - start] значение '\0'
317   Записывает в start значение pos2
321 Записывает в path_ значение auth_ + GetAuthStringLength()
322 Операция — path_++
323 Записывает в *path_ значение '\0'
324 Если (start < len)
325   Записывает в pos2 значение start
326   Цикл с условием — while (pos2 < len)
327     Если (uri[pos2] == '?')
327       Выходит из ближайшего цикла или switch — break;
328     Если (uri[pos2] == '#')
328       Выходит из ближайшего цикла или switch — break;
329     Операция — pos2++
331   Если (start != pos2)
332     Вызывает std::memcpy(path_, &uri[start], (pos2 - start) * sizeof(Ch))
333     Записывает в path_[pos2 - start] значение '\0'
334     Если (path_[0] == '/')
335       Вызывает RemoveDotSegments()
336     Записывает в start значение pos2
341 Записывает в query_ значение path_ + GetPathStringLength()
342 Операция — query_++
343 Записывает в *query_ значение '\0'
344 Если (start < len && uri[start] == '?')
345   Записывает в pos2 значение start + 1
346   Цикл с условием — while (pos2 < len)
347     Если (uri[pos2] == '#')
347       Выходит из ближайшего цикла или switch — break;
348     Операция — pos2++
350   Если (start != pos2)
351     Вызывает std::memcpy(query_, &uri[start], (pos2 - start) * sizeof(Ch))
352     Записывает в query_[pos2 - start] значение '\0'
353     Записывает в start значение pos2
358 Записывает в frag_ значение query_ + GetQueryStringLength()
359 Операция — frag_++
360 Записывает в *frag_ значение '\0'
361 Если (start < len && uri[start] == '#')
362   Вызывает std::memcpy(frag_, &uri[start], (len - start) * sizeof(Ch))
363   Записывает в frag_[len - start] значение '\0'
367 Записывает в base_ значение frag_ + GetFragStringLength() + 1
368 Вызывает SetBase()
369 Записывает в uri_ значение base_ + GetBaseStringLength() + 1
370 Вызывает SetUri()
```

<a id="sym-1899532"></a>

## GenericUri::SetBase

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 374 · function

```
void GenericUri::SetBase()
```

AST · строки 374–385

```
375 Объявляет — Ch* next = base_;
376 Вызывает std::memcpy(next, scheme_, GetSchemeStringLength() * sizeof(Ch))
377 Обновляет next операцией += с GetSchemeStringLength()
378 Вызывает std::memcpy(next, auth_, GetAuthStringLength() * sizeof(Ch))
379 Обновляет next операцией += с GetAuthStringLength()
380 Вызывает std::memcpy(next, path_, GetPathStringLength() * sizeof(Ch))
381 Обновляет next операцией += с GetPathStringLength()
382 Вызывает std::memcpy(next, query_, GetQueryStringLength() * sizeof(Ch))
383 Обновляет next операцией += с GetQueryStringLength()
384 Записывает в *next значение '\0'
```

<a id="sym-1899533"></a>

## GenericUri::SetUri

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 388 · function

```
void GenericUri::SetUri()
```

AST · строки 388–395

```
389 Объявляет — Ch* next = uri_;
390 Вызывает std::memcpy(next, base_, GetBaseStringLength() * sizeof(Ch))
391 Обновляет next операцией += с GetBaseStringLength()
392 Вызывает std::memcpy(next, frag_, GetFragStringLength() * sizeof(Ch))
393 Обновляет next операцией += с GetFragStringLength()
394 Записывает в *next значение '\0'
```

<a id="sym-1899534"></a>

## GenericUri::CopyPart

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 399 · function

```
Ch * GenericUri::CopyPart(Ch * to,Ch * from,std::size_t len)
```

AST · строки 399–406

```
400 Вызывает RAPIDJSON_ASSERT(to != 0)
401 Вызывает RAPIDJSON_ASSERT(from != 0)
402 Вызывает std::memcpy(to, from, len * sizeof(Ch))
403 Записывает в to[len] значение '\0'
404 Объявляет — Ch* next = to + len + 1;
405 Возвращает next
```

<a id="sym-1899535"></a>

## GenericUri::RemoveDotSegments

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/uri.h, строка 411 · function

```
void GenericUri::RemoveDotSegments()
```

AST · строки 411–458

```
412 Объявляет — std::size_t pathlen = GetPathStringLength();
413 Объявляет — std::size_t pathpos = 0;
414 Объявляет — std::size_t newpos = 0;
417 Цикл с условием — while (pathpos < pathlen)
419   Объявляет — size_t slashpos = 0;
420   Цикл с условием — while ((pathpos + slashpos) < pathlen)
421     Если (path_[pathpos + slashpos] == '/')
421       Выходит из ближайшего цикла или switch — break;
422     Операция — slashpos++
425   Если (slashpos == 2 && path_[pathpos] == '.' && path_[pathpos + 1] == '.')
428     Вызывает RAPIDJSON_ASSERT(newpos == 0 || path_[newpos - 1] == '/')
429     Объявляет — size_t lastslashpos = newpos;
431     Если (lastslashpos > 1)
433       Операция — lastslashpos--
434       Цикл с условием — while (lastslashpos > 0)
435         Если (path_[lastslashpos - 1] == '/')
435           Выходит из ближайшего цикла или switch — break;
436         Операция — lastslashpos--
439       Записывает в newpos значение lastslashpos
441   Иначе
441     Если (slashpos == 1 && path_[pathpos] == '.')
443     Иначе
445       Вызывает RAPIDJSON_ASSERT(newpos <= pathpos)
446       Вызывает std::memmove(&path_[newpos], &path_[pathpos], slashpos * sizeof(Ch))
447       Обновляет newpos операцией += с slashpos
449       Если ((pathpos + slashpos) < pathlen)
450         Записывает в path_[newpos] значение '/'
451         Операция — newpos++
455   Обновляет pathpos операцией += с slashpos + 1
457 Записывает в path_[newpos] значение '\0'
```

<a id="sym-1899536"></a>

## Writer::Writer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 103 · function

```
Writer::Writer(OutputStream & os,StackAllocator * stackAllocator=0,size_t levelDepth=kDefaultLevelDepth)
```

AST · строки 103–104

```
103 Инициализирует — : os_(&os), level_stack_(stackAllocator, levelDepth * sizeof(Level)), maxDecimalPlaces_(kDefaultMaxDecimalPlaces), hasRoot_(false)
104 Пустое тело функции.
```

<a id="sym-1899537"></a>

## Writer::Writer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 107 · function

```
Writer::Writer(StackAllocator * allocator=0,size_t levelDepth=kDefaultLevelDepth)
```

AST · строки 107–108

```
107 Инициализирует — : os_(0), level_stack_(allocator, levelDepth * sizeof(Level)), maxDecimalPlaces_(kDefaultMaxDecimalPlaces), hasRoot_(false)
108 Пустое тело функции.
```

<a id="sym-1899538"></a>

## Writer::Writer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 111 · function

```
Writer::Writer(Writer && rhs)
```

AST · строки 111–114

```
111 Инициализирует — : os_(rhs.os_), level_stack_(std::move(rhs.level_stack_)), maxDecimalPlaces_(rhs.maxDecimalPlaces_), hasRoot_(rhs.hasRoot_)
113 Записывает в rhs.os_ значение 0
```

<a id="sym-1899539"></a>

## Writer::Reset

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 135 · function

```
void Writer::Reset(OutputStream & os)
```

AST · строки 135–139

```
136 Записывает в os_ значение &os
137 Записывает в hasRoot_ значение false
138 Вызывает level_stack_.Clear()
```

<a id="sym-1899540"></a>

## Writer::IsComplete

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 145 · function

```
bool Writer::IsComplete() const
```

AST · строки 145–147

```
146 Возвращает hasRoot_ && level_stack_.Empty()
```

<a id="sym-1899541"></a>

## Writer::GetMaxDecimalPlaces

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 149 · function

```
int Writer::GetMaxDecimalPlaces() const
```

AST · строки 149–151

```
150 Возвращает maxDecimalPlaces_
```

<a id="sym-1899542"></a>

## Writer::SetMaxDecimalPlaces

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 174 · function

```
void Writer::SetMaxDecimalPlaces(int maxDecimalPlaces)
```

Выполняет присваивание maxDecimalPlaces_ из maxDecimalPlaces. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 174–176

```
175 Записывает в maxDecimalPlaces_ значение maxDecimalPlaces
```

<a id="sym-1899543"></a>

## Writer::Null

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 183 · function

```
bool Writer::Null()
```

AST · строки 183–183

```
183 Вызывает Prefix(kNullType)
183 Возвращает EndValue(WriteNull())
```

<a id="sym-1899544"></a>

## Writer::Bool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 184 · function

```
bool Writer::Bool(bool b)
```

AST · строки 184–184

```
184 Вызывает Prefix(b ? kTrueType : kFalseType)
184 Возвращает EndValue(WriteBool(b))
```

<a id="sym-1899545"></a>

## Writer::Int

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 185 · function

```
bool Writer::Int(int i)
```

AST · строки 185–185

```
185 Вызывает Prefix(kNumberType)
185 Возвращает EndValue(WriteInt(i))
```

<a id="sym-1899546"></a>

## Writer::Uint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 186 · function

```
bool Writer::Uint(unsigned u)
```

AST · строки 186–186

```
186 Вызывает Prefix(kNumberType)
186 Возвращает EndValue(WriteUint(u))
```

<a id="sym-1899547"></a>

## Writer::Int64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 187 · function

```
bool Writer::Int64(int64_t i64)
```

AST · строки 187–187

```
187 Вызывает Prefix(kNumberType)
187 Возвращает EndValue(WriteInt64(i64))
```

<a id="sym-1899548"></a>

## Writer::Uint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 188 · function

```
bool Writer::Uint64(uint64_t u64)
```

AST · строки 188–188

```
188 Вызывает Prefix(kNumberType)
188 Возвращает EndValue(WriteUint64(u64))
```

<a id="sym-1899549"></a>

## Writer::Double

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 195 · function

```
bool Writer::Double(double d)
```

AST · строки 195–195

```
195 Вызывает Prefix(kNumberType)
195 Возвращает EndValue(WriteDouble(d))
```

<a id="sym-1899550"></a>

## Writer::RawNumber

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 197 · function

```
bool Writer::RawNumber(const Ch * str,SizeType length,bool copy=false)
```

AST · строки 197–202

```
198 Вызывает RAPIDJSON_ASSERT(str != 0)
199 Операция — (void)copy
200 Вызывает Prefix(kNumberType)
201 Возвращает EndValue(WriteString(str, length))
```

<a id="sym-1899551"></a>

## Writer::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 204 · function

```
bool Writer::String(const Ch * str,SizeType length,bool copy=false)
```

AST · строки 204–209

```
205 Вызывает RAPIDJSON_ASSERT(str != 0)
206 Операция — (void)copy
207 Вызывает Prefix(kStringType)
208 Возвращает EndValue(WriteString(str, length))
```

<a id="sym-1899552"></a>

## Writer::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 212 · function

```
bool Writer::String(const std::basic_string<Ch> & str)
```

AST · строки 212–214

```
213 Возвращает String(str.data(), SizeType(str.size()))
```

<a id="sym-1899553"></a>

## Writer::StartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 217 · function

```
bool Writer::StartObject()
```

AST · строки 217–221

```
218 Вызывает Prefix(kObjectType)
219 Операция — new (level_stack_.template Push<Level>()) Level(false)
220 Возвращает WriteStartObject()
```

<a id="sym-1899554"></a>

## Writer::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 223 · function

```
bool Writer::Key(const Ch * str,SizeType length,bool copy=false)
```

Возвращает результат String с аргументами str, length, copy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает String(str, length, copy)
```

<a id="sym-1899555"></a>

## Writer::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 226 · function

```
bool Writer::Key(const std::basic_string<Ch> & str)
```

AST · строки 226–229

```
228 Возвращает Key(str.data(), SizeType(str.size()))
```

<a id="sym-1899556"></a>

## Writer::EndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 232 · function

```
bool Writer::EndObject(SizeType memberCount=0)
```

AST · строки 232–239

```
233 Операция — (void)memberCount
234 Вызывает RAPIDJSON_ASSERT(level_stack_.GetSize() >= sizeof(Level))
235 Вызывает RAPIDJSON_ASSERT(!level_stack_.template Top<Level>()->inArray)
236 Вызывает RAPIDJSON_ASSERT(0 == level_stack_.template Top<Level>()->valueCount % 2)
237 Вызывает level_stack_.template Pop<Level>(1)
238 Возвращает EndValue(WriteEndObject())
```

<a id="sym-1899557"></a>

## Writer::StartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 241 · function

```
bool Writer::StartArray()
```

AST · строки 241–245

```
242 Вызывает Prefix(kArrayType)
243 Операция — new (level_stack_.template Push<Level>()) Level(true)
244 Возвращает WriteStartArray()
```

<a id="sym-1899558"></a>

## Writer::EndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 247 · function

```
bool Writer::EndArray(SizeType elementCount=0)
```

AST · строки 247–253

```
248 Операция — (void)elementCount
249 Вызывает RAPIDJSON_ASSERT(level_stack_.GetSize() >= sizeof(Level))
250 Вызывает RAPIDJSON_ASSERT(level_stack_.template Top<Level>()->inArray)
251 Вызывает level_stack_.template Pop<Level>(1)
252 Возвращает EndValue(WriteEndArray())
```

<a id="sym-1899559"></a>

## Writer::String

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 260 · function

```
bool Writer::String(const Ch * const & str)
```

AST · строки 260–260

```
260 Возвращает String(str, internal::StrLen(str))
```

<a id="sym-1899560"></a>

## Writer::Key

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 261 · function

```
bool Writer::Key(const Ch * const & str)
```

AST · строки 261–261

```
261 Возвращает Key(str, internal::StrLen(str))
```

<a id="sym-1899561"></a>

## Writer::RawValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 273 · function

```
bool Writer::RawValue(const Ch * json,size_t length,Type type)
```

AST · строки 273–277

```
274 Вызывает RAPIDJSON_ASSERT(json != 0)
275 Вызывает Prefix(type)
276 Возвращает EndValue(WriteRawValue(json, length))
```

<a id="sym-1899562"></a>

## Writer::Flush

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 283 · function

```
void Writer::Flush()
```

Передаёт управление os_->Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 283–285

```
284 Вызывает os_->Flush()
```

<a id="sym-1899563"></a>

## Writer::Level::Level

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 292 · function

```
Writer::Level::Level(bool inArray_)
```

AST · строки 292–292

```
292 Инициализирует — : valueCount(0), inArray(inArray_)
292 Пустое тело функции.
```

<a id="sym-1899564"></a>

## Writer::WriteNull

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 297 · function

```
bool Writer::WriteNull()
```

AST · строки 297–300

```
298 Вызывает PutReserve(*os_, 4)
299 Вызывает PutUnsafe(*os_, 'n')
299 Вызывает PutUnsafe(*os_, 'u')
299 Вызывает PutUnsafe(*os_, 'l')
299 Вызывает PutUnsafe(*os_, 'l')
299 Возвращает true
```

<a id="sym-1899565"></a>

## Writer::WriteBool

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 302 · function

```
bool Writer::WriteBool(bool b)
```

AST · строки 302–312

```
303 Если (b)
304   Вызывает PutReserve(*os_, 4)
305   Вызывает PutUnsafe(*os_, 't')
305   Вызывает PutUnsafe(*os_, 'r')
305   Вызывает PutUnsafe(*os_, 'u')
305   Вызывает PutUnsafe(*os_, 'e')
307 Иначе
308   Вызывает PutReserve(*os_, 5)
309   Вызывает PutUnsafe(*os_, 'f')
309   Вызывает PutUnsafe(*os_, 'a')
309   Вызывает PutUnsafe(*os_, 'l')
309   Вызывает PutUnsafe(*os_, 's')
309   Вызывает PutUnsafe(*os_, 'e')
311 Возвращает true
```

<a id="sym-1899566"></a>

## Writer::WriteInt

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 314 · function

```
bool Writer::WriteInt(int i)
```

AST · строки 314–321

```
315 Объявляет — char buffer[11];
316 Объявляет — const char* end = internal::i32toa(i, buffer);
317 Вызывает PutReserve(*os_, static_cast<size_t>(end - buffer))
318 Цикл — for (const char* p = buffer; p != end; ++p)
319   Вызывает PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p))
320 Возвращает true
```

<a id="sym-1899567"></a>

## Writer::WriteUint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 323 · function

```
bool Writer::WriteUint(unsigned u)
```

AST · строки 323–330

```
324 Объявляет — char buffer[10];
325 Объявляет — const char* end = internal::u32toa(u, buffer);
326 Вызывает PutReserve(*os_, static_cast<size_t>(end - buffer))
327 Цикл — for (const char* p = buffer; p != end; ++p)
328   Вызывает PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p))
329 Возвращает true
```

<a id="sym-1899568"></a>

## Writer::WriteInt64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 332 · function

```
bool Writer::WriteInt64(int64_t i64)
```

AST · строки 332–339

```
333 Объявляет — char buffer[21];
334 Объявляет — const char* end = internal::i64toa(i64, buffer);
335 Вызывает PutReserve(*os_, static_cast<size_t>(end - buffer))
336 Цикл — for (const char* p = buffer; p != end; ++p)
337   Вызывает PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p))
338 Возвращает true
```

<a id="sym-1899569"></a>

## Writer::WriteUint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 341 · function

```
bool Writer::WriteUint64(uint64_t u64)
```

AST · строки 341–348

```
342 Объявляет — char buffer[20];
343 Объявляет — char* end = internal::u64toa(u64, buffer);
344 Вызывает PutReserve(*os_, static_cast<size_t>(end - buffer))
345 Цикл — for (char* p = buffer; p != end; ++p)
346   Вызывает PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p))
347 Возвращает true
```

<a id="sym-1899570"></a>

## Writer::WriteDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 350 · function

```
bool Writer::WriteDouble(double d)
```

AST · строки 350–381

```
351 Если (internal::Double(d).IsNanOrInf())
352   Если (!(writeFlags & kWriteNanAndInfFlag) && !(writeFlags & kWriteNanAndInfNullFlag))
353     Возвращает false
354   Если (writeFlags & kWriteNanAndInfNullFlag)
355     Вызывает PutReserve(*os_, 4)
356     Вызывает PutUnsafe(*os_, 'n')
356     Вызывает PutUnsafe(*os_, 'u')
356     Вызывает PutUnsafe(*os_, 'l')
356     Вызывает PutUnsafe(*os_, 'l')
357     Возвращает true
359   Если (internal::Double(d).IsNan())
360     Вызывает PutReserve(*os_, 3)
361     Вызывает PutUnsafe(*os_, 'N')
361     Вызывает PutUnsafe(*os_, 'a')
361     Вызывает PutUnsafe(*os_, 'N')
362     Возвращает true
364   Если (internal::Double(d).Sign())
365     Вызывает PutReserve(*os_, 9)
366     Вызывает PutUnsafe(*os_, '-')
368   Иначе
369     Вызывает PutReserve(*os_, 8)
370   Вызывает PutUnsafe(*os_, 'I')
370   Вызывает PutUnsafe(*os_, 'n')
370   Вызывает PutUnsafe(*os_, 'f')
371   Вызывает PutUnsafe(*os_, 'i')
371   Вызывает PutUnsafe(*os_, 'n')
371   Вызывает PutUnsafe(*os_, 'i')
371   Вызывает PutUnsafe(*os_, 't')
371   Вызывает PutUnsafe(*os_, 'y')
372   Возвращает true
375 Объявляет — char buffer[25];
376 Объявляет — char* end = internal::dtoa(d, buffer, maxDecimalPlaces_);
377 Вызывает PutReserve(*os_, static_cast<size_t>(end - buffer))
378 Цикл — for (char* p = buffer; p != end; ++p)
379   Вызывает PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p))
380 Возвращает true
```

<a id="sym-1899571"></a>

## Writer::WriteString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 383 · function

```
bool Writer::WriteString(const Ch * str,SizeType length)
```

AST с фрагментами · строки 383–455

```
384 Объявляет — static const typename OutputStream::Ch hexDigits[16] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
385 Объявляет — static const char escape[256] = { #define Z16 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0 //0 1 2 3 4 5 6 7 8 9 A B C D E F 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'b', 't', 'n', 'u', 'f', 'r', 'u', 'u', // 00 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', // 10 0, 0, '"', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 20 Z16, Z16, // 30~4F 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,'\\', 0, 0, 0, // 50 Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16 // 60~FF #undef Z16 };
397 Если (TargetEncoding::supportUnicode)
398   Вызывает PutReserve(*os_, 2 + length * 6)
399 Иначе
400   Вызывает PutReserve(*os_, 2 + length * 12)
402 Вызывает PutUnsafe(*os_, '\"')
403 Объявляет — GenericStringStream<SourceEncoding> is(str);
404 Цикл с условием — while (ScanWriteUnescapedString(is, length))
405   Объявляет — const Ch c = is.Peek();
406   Если (!TargetEncoding::supportUnicode && static_cast<unsigned>(c) >= 0x80)
408     Объявляет — unsigned codepoint;
409     Если (RAPIDJSON_UNLIKELY(!SourceEncoding::Decode(is, &codepoint)))
410       Возвращает false
411     Вызывает PutUnsafe(*os_, '\\')
412     Вызывает PutUnsafe(*os_, 'u')
413     Если (codepoint <= 0xD7FF || (codepoint >= 0xE000 && codepoint <= 0xFFFF))
414       Вызывает PutUnsafe(*os_, hexDigits[(codepoint >> 12) & 15])
415       Вызывает PutUnsafe(*os_, hexDigits[(codepoint >> 8) & 15])
416       Вызывает PutUnsafe(*os_, hexDigits[(codepoint >> 4) & 15])
417       Вызывает PutUnsafe(*os_, hexDigits[(codepoint ) & 15])
419     Иначе
420       Вызывает RAPIDJSON_ASSERT(codepoint >= 0x010000 && codepoint <= 0x10FFFF)
422       Объявляет — unsigned s = codepoint - 0x010000;
423       Объявляет — unsigned lead = (s >> 10) + 0xD800;
424       Объявляет — unsigned trail = (s & 0x3FF) + 0xDC00;
425       Вызывает PutUnsafe(*os_, hexDigits[(lead >> 12) & 15])
426       Вызывает PutUnsafe(*os_, hexDigits[(lead >> 8) & 15])
427       Вызывает PutUnsafe(*os_, hexDigits[(lead >> 4) & 15])
428       Вызывает PutUnsafe(*os_, hexDigits[(lead ) & 15])
429       Вызывает PutUnsafe(*os_, '\\')
430       Вызывает PutUnsafe(*os_, 'u')
431       Вызывает PutUnsafe(*os_, hexDigits[(trail >> 12) & 15])
432       Вызывает PutUnsafe(*os_, hexDigits[(trail >> 8) & 15])
433       Вызывает PutUnsafe(*os_, hexDigits[(trail >> 4) & 15])
434       Вызывает PutUnsafe(*os_, hexDigits[(trail ) & 15])
437   Иначе
437     Если ((sizeof(Ch) == 1 || static_cast<unsigned>(c) < 256) && RAPIDJSON_UNLIKELY(escape[static_cast<unsigned char>(c)]))
438       Вызывает is.Take()
439       Вызывает PutUnsafe(*os_, '\\')
440       Вызывает PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(escape[static_cast<unsigned char>(c)]))
441       Если (escape[static_cast<unsigned char>(c)] == 'u')
442         Вызывает PutUnsafe(*os_, '0')
443         Вызывает PutUnsafe(*os_, '0')
444         Вызывает PutUnsafe(*os_, hexDigits[static_cast<unsigned char>(c) >> 4])
445         Вызывает PutUnsafe(*os_, hexDigits[static_cast<unsigned char>(c) & 0xF])
448     Иначе
448       Если (RAPIDJSON_UNLIKELY(!(writeFlags & kWriteValidateEncodingFlag ? Transcoder<SourceEncoding, TargetEncoding>::Validate(is, *os_) : Transcoder<SourceEncoding, TargetEncoding>::TranscodeUnsafe(is, *os_))))
451         Возвращает false
453 Вызывает PutUnsafe(*os_, '\"')
454 Возвращает true
```

<a id="sym-1899572"></a>

## Writer::ScanWriteUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 457 · function

```
bool Writer::ScanWriteUnescapedString(GenericStringStream<SourceEncoding> & is,size_t length)
```

AST · строки 457–459

```
458 Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
```

<a id="sym-1899573"></a>

## Writer::WriteStartObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 461 · function

```
bool Writer::WriteStartObject()
```

AST · строки 461–461

```
461 Вызывает os_->Put('{')
461 Возвращает true
```

<a id="sym-1899574"></a>

## Writer::WriteEndObject

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 462 · function

```
bool Writer::WriteEndObject()
```

AST · строки 462–462

```
462 Вызывает os_->Put('}')
462 Возвращает true
```

<a id="sym-1899575"></a>

## Writer::WriteStartArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 463 · function

```
bool Writer::WriteStartArray()
```

AST · строки 463–463

```
463 Вызывает os_->Put('[')
463 Возвращает true
```

<a id="sym-1899576"></a>

## Writer::WriteEndArray

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 464 · function

```
bool Writer::WriteEndArray()
```

AST · строки 464–464

```
464 Вызывает os_->Put(']')
464 Возвращает true
```

<a id="sym-1899577"></a>

## Writer::WriteRawValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 466 · function

```
bool Writer::WriteRawValue(const Ch * json,size_t length)
```

AST · строки 466–477

```
467 Вызывает PutReserve(*os_, length)
468 Объявляет — GenericStringStream<SourceEncoding> is(json);
469 Цикл с условием — while (RAPIDJSON_LIKELY(is.Tell() < length))
470   Вызывает RAPIDJSON_ASSERT(is.Peek() != '\0')
471   Если (RAPIDJSON_UNLIKELY(!(writeFlags & kWriteValidateEncodingFlag ? Transcoder<SourceEncoding, TargetEncoding>::Validate(is, *os_) : Transcoder<SourceEncoding, TargetEncoding>::TranscodeUnsafe(is, *os_))))
474     Возвращает false
476 Возвращает true
```

<a id="sym-1899578"></a>

## Writer::Prefix

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 479 · function

```
void Writer::Prefix(Type type)
```

AST · строки 479–497

```
480 Операция — (void)type
481 Если (RAPIDJSON_LIKELY(level_stack_.GetSize() != 0))
482   Объявляет — Level* level = level_stack_.template Top<Level>();
483   Если (level->valueCount > 0)
484     Если (level->inArray)
485       Вызывает os_->Put(',')
486     Иначе
487       Вызывает os_->Put((level->valueCount % 2 == 0) ? ',' : ':')
489   Если (!level->inArray && level->valueCount % 2 == 0)
490     Вызывает RAPIDJSON_ASSERT(type == kStringType)
491   Операция — level->valueCount++
493 Иначе
494   Вызывает RAPIDJSON_ASSERT(!hasRoot_)
495   Записывает в hasRoot_ значение true
```

<a id="sym-1899579"></a>

## Writer::EndValue

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 500 · function

```
bool Writer::EndValue(bool ret)
```

AST · строки 500–504

```
501 Если (RAPIDJSON_UNLIKELY(level_stack_.Empty()))
502   Вызывает Flush()
503 Возвращает ret
```

<a id="sym-1899580"></a>

## Writer::Writer

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 513 · prototype

```
Writer::Writer(const Writer &)
```

Комментарий исходника

```
Prohibit copy constructor & assignment operator.
```

<a id="sym-1899581"></a>

## Writer::operator =

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 514 · prototype

```
Writer & Writer::operator =(const Writer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899582"></a>

## Writer::WriteInt

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 520 · function

```
bool Writer::WriteInt(int i)
```

AST · строки 520–525

```
521 Объявляет — char *buffer = os_->Push(11);
522 Объявляет — const char* end = internal::i32toa(i, buffer);
523 Вызывает os_->Pop(static_cast<size_t>(11 - (end - buffer)))
524 Возвращает true
```

<a id="sym-1899583"></a>

## Writer::WriteUint

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 528 · function

```
bool Writer::WriteUint(unsigned u)
```

AST · строки 528–533

```
529 Объявляет — char *buffer = os_->Push(10);
530 Объявляет — const char* end = internal::u32toa(u, buffer);
531 Вызывает os_->Pop(static_cast<size_t>(10 - (end - buffer)))
532 Возвращает true
```

<a id="sym-1899584"></a>

## Writer::WriteInt64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 536 · function

```
bool Writer::WriteInt64(int64_t i64)
```

AST · строки 536–541

```
537 Объявляет — char *buffer = os_->Push(21);
538 Объявляет — const char* end = internal::i64toa(i64, buffer);
539 Вызывает os_->Pop(static_cast<size_t>(21 - (end - buffer)))
540 Возвращает true
```

<a id="sym-1899585"></a>

## Writer::WriteUint64

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 544 · function

```
bool Writer::WriteUint64(uint64_t u)
```

AST · строки 544–549

```
545 Объявляет — char *buffer = os_->Push(20);
546 Объявляет — const char* end = internal::u64toa(u, buffer);
547 Вызывает os_->Pop(static_cast<size_t>(20 - (end - buffer)))
548 Возвращает true
```

<a id="sym-1899586"></a>

## Writer::WriteDouble

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 552 · function

```
bool Writer::WriteDouble(double d)
```

AST · строки 552–582

```
553 Если (internal::Double(d).IsNanOrInf())
555   Если (!(kWriteDefaultFlags & kWriteNanAndInfFlag))
556     Возвращает false
557   Если (kWriteDefaultFlags & kWriteNanAndInfNullFlag)
558     Вызывает PutReserve(*os_, 4)
559     Вызывает PutUnsafe(*os_, 'n')
559     Вызывает PutUnsafe(*os_, 'u')
559     Вызывает PutUnsafe(*os_, 'l')
559     Вызывает PutUnsafe(*os_, 'l')
560     Возвращает true
562   Если (internal::Double(d).IsNan())
563     Вызывает PutReserve(*os_, 3)
564     Вызывает PutUnsafe(*os_, 'N')
564     Вызывает PutUnsafe(*os_, 'a')
564     Вызывает PutUnsafe(*os_, 'N')
565     Возвращает true
567   Если (internal::Double(d).Sign())
568     Вызывает PutReserve(*os_, 9)
569     Вызывает PutUnsafe(*os_, '-')
571   Иначе
572     Вызывает PutReserve(*os_, 8)
573   Вызывает PutUnsafe(*os_, 'I')
573   Вызывает PutUnsafe(*os_, 'n')
573   Вызывает PutUnsafe(*os_, 'f')
574   Вызывает PutUnsafe(*os_, 'i')
574   Вызывает PutUnsafe(*os_, 'n')
574   Вызывает PutUnsafe(*os_, 'i')
574   Вызывает PutUnsafe(*os_, 't')
574   Вызывает PutUnsafe(*os_, 'y')
575   Возвращает true
578 Объявляет — char *buffer = os_->Push(25);
579 Объявляет — char* end = internal::dtoa(d, buffer, maxDecimalPlaces_);
580 Вызывает os_->Pop(static_cast<size_t>(25 - (end - buffer)))
581 Возвращает true
```

<a id="sym-1899587"></a>

## Writer::ScanWriteUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 586 · function

```
bool Writer::ScanWriteUnescapedString(StringStream & is,size_t length)
```

AST · строки 586–644

```
587 Если (length < 16)
588   Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
590 Если (!RAPIDJSON_LIKELY(is.Tell() < length))
591   Возвращает false
593 Объявляет — const char* p = is.src_;
594 Объявляет — const char* end = is.head_ + length;
595 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
596 Объявляет — const char* endAligned = reinterpret_cast<const char*>(reinterpret_cast<size_t>(end) & static_cast<size_t>(~15));
597 Если (nextAligned > end)
598   Возвращает true
600 Цикл с условием — while (p != nextAligned)
601   Если (*p < 0x20 || *p == '\"' || *p == '\\')
602     Записывает в is.src_ значение p
603     Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
605   Иначе
606     Вызывает os_->PutUnsafe(*p++)
609 Объявляет — static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
610 Объявляет — static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
611 Объявляет — static const char space[16] = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
612 Объявляет — const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
613 Объявляет — const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
614 Объявляет — const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
616 Цикл — for (; p != endAligned; p += 16)
617   Объявляет — const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
618   Объявляет — const __m128i t1 = _mm_cmpeq_epi8(s, dq);
619   Объявляет — const __m128i t2 = _mm_cmpeq_epi8(s, bs);
620   Объявляет — const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp);
621   Объявляет — const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
622   Объявляет — unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
623   Если (RAPIDJSON_UNLIKELY(r != 0))
624     Объявляет — SizeType len;
625     Ветка препроцессора — #ifdef _MSC_VER // Find the index of first escaped
626       Объявляет — unsigned long offset;
627       Вызывает _BitScanForward(&offset, r)
628       Записывает в len значение offset
629       Ветка препроцессора — #else
630         Записывает в len значение static_cast<SizeType>(__builtin_ffs(r) - 1)
632     Объявляет — char* q = reinterpret_cast<char*>(os_->PushUnsafe(len));
633     Цикл — for (size_t i = 0; i < len; i++)
634       Записывает в q[i] значение p[i]
636     Обновляет p операцией += с len
637     Выходит из ближайшего цикла или switch — break;
639   Вызывает _mm_storeu_si128(reinterpret_cast<__m128i *>(os_->PushUnsafe(16)), s)
642 Записывает в is.src_ значение p
643 Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
```

<a id="sym-1899588"></a>

## Writer::ScanWriteUnescapedString

Source/ThirdParty/RapidJSON/1.1.0/rapidjson/writer.h, строка 647 · function

```
bool Writer::ScanWriteUnescapedString(StringStream & is,size_t length)
```

AST · строки 647–712

```
648 Если (length < 16)
649   Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
651 Если (!RAPIDJSON_LIKELY(is.Tell() < length))
652   Возвращает false
654 Объявляет — const char* p = is.src_;
655 Объявляет — const char* end = is.head_ + length;
656 Объявляет — const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
657 Объявляет — const char* endAligned = reinterpret_cast<const char*>(reinterpret_cast<size_t>(end) & static_cast<size_t>(~15));
658 Если (nextAligned > end)
659   Возвращает true
661 Цикл с условием — while (p != nextAligned)
662   Если (*p < 0x20 || *p == '\"' || *p == '\\')
663     Записывает в is.src_ значение p
664     Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
666   Иначе
667     Вызывает os_->PutUnsafe(*p++)
670 Объявляет — const uint8x16_t s0 = vmovq_n_u8('"');
671 Объявляет — const uint8x16_t s1 = vmovq_n_u8('\\');
672 Объявляет — const uint8x16_t s2 = vmovq_n_u8('\b');
673 Объявляет — const uint8x16_t s3 = vmovq_n_u8(32);
675 Цикл — for (; p != endAligned; p += 16)
676   Объявляет — const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
677   Объявляет — uint8x16_t x = vceqq_u8(s, s0);
678   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s1))
679   Записывает в x значение vorrq_u8(x, vceqq_u8(s, s2))
680   Записывает в x значение vorrq_u8(x, vcltq_u8(s, s3))
682   Записывает в x значение vrev64q_u8(x)
683   Объявляет — uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);
684   Объявляет — uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);
686   Объявляет — SizeType len = 0;
687   Объявляет — bool escaped = false;
688   Если (low == 0)
689     Если (high != 0)
690       Объявляет — uint32_t lz = internal::clzll(high);
691       Записывает в len значение 8 + (lz >> 3)
692       Записывает в escaped значение true
694   Иначе
695     Объявляет — uint32_t lz = internal::clzll(low);
696     Записывает в len значение lz >> 3
697     Записывает в escaped значение true
699   Если (RAPIDJSON_UNLIKELY(escaped))
700     Объявляет — char* q = reinterpret_cast<char*>(os_->PushUnsafe(len));
701     Цикл — for (size_t i = 0; i < len; i++)
702       Записывает в q[i] значение p[i]
704     Обновляет p операцией += с len
705     Выходит из ближайшего цикла или switch — break;
707   Вызывает vst1q_u8(reinterpret_cast<uint8_t *>(os_->PushUnsafe(16)), s)
710 Записывает в is.src_ значение p
711 Возвращает RAPIDJSON_LIKELY(is.Tell() < length)
```

<a id="sym-1899589"></a>

## SDL_ReportAssertion

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_assert.h, строка 350 · prototype

```
SDL_DECLSPEC SDL_AssertState SDLCALL SDL_ReportAssertion(SDL_AssertData * data,const char * func,const char * file,int line)
```

Комментарий исходника

```
Never call this directly.

Use the SDL_assert macros instead.

\param data assert data structure.
\param func function name.
\param file file name.
\param line line number.
\returns assert state.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899590"></a>

## SDL_SetAssertionHandler

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_assert.h, строка 591 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetAssertionHandler(SDL_AssertionHandler handler,void * userdata)
```

Комментарий исходника

```
Set an application-defined assertion handler.

This function allows an application to show its own assertion UI and/or
force the response to an assertion failure. If the application doesn't
provide this, SDL will try to do the right thing, popping up a
system-specific GUI dialog, and probably minimizing any fullscreen windows.

This callback may fire from any thread, but it runs wrapped in a mutex, so
it will only fire from one thread at a time.

This callback is NOT reset to SDL's internal handler upon SDL_Quit()!

\param handler the SDL_AssertionHandler function to call when an assertion
               fails or NULL for the default handler.
\param userdata a pointer that is passed to `handler`.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAssertionHandler
```

<a id="sym-1899591"></a>

## SDL_GetDefaultAssertionHandler

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_assert.h, строка 612 · prototype

```
SDL_DECLSPEC SDL_AssertionHandler SDLCALL SDL_GetDefaultAssertionHandler(void)
```

Комментарий исходника

```
Get the default assertion handler.

This returns the function pointer that is called by default when an
assertion is triggered. This is an internal function provided by SDL, that
is used for assertions when SDL_SetAssertionHandler() hasn't been used to
provide a different function.

\returns the default SDL_AssertionHandler that is called when an assert
         triggers.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAssertionHandler
```

<a id="sym-1899592"></a>

## SDL_GetAssertionHandler

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_assert.h, строка 637 · prototype

```
SDL_DECLSPEC SDL_AssertionHandler SDLCALL SDL_GetAssertionHandler(void ** puserdata)
```

Комментарий исходника

```
Get the current assertion handler.

This returns the function pointer that is called when an assertion is
triggered. This is either the value last passed to
SDL_SetAssertionHandler(), or if no application-specified function is set,
is equivalent to calling SDL_GetDefaultAssertionHandler().

The parameter `puserdata` is a pointer to a void*, which will store the
"userdata" pointer that was passed to SDL_SetAssertionHandler(). This value
will always be NULL for the default handler. If you don't care about this
data, it is safe to pass a NULL pointer to this function to ignore it.

\param puserdata pointer which is filled with the "userdata" pointer that
                 was passed to SDL_SetAssertionHandler().
\returns the SDL_AssertionHandler that is called when an assert triggers.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAssertionHandler
```

<a id="sym-1899593"></a>

## SDL_GetAssertionReport

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_assert.h, строка 671 · prototype

```
SDL_DECLSPEC const SDL_AssertData * SDLCALL SDL_GetAssertionReport(void)
```

Комментарий исходника

````
Get a list of all assertion failures.

This function gets all assertions triggered since the last call to
SDL_ResetAssertionReport(), or the start of the program.

The proper way to examine this data looks something like this:

```c
const SDL_AssertData *item = SDL_GetAssertionReport();
while (item) {
   printf("'%s', %s (%s:%d), triggered %u times, always ignore: %s.\\n",
          item->condition, item->function, item->filename,
          item->linenum, item->trigger_count,
          item->always_ignore ? "yes" : "no");
   item = item->next;
}
```

\returns a list of all failed assertions or NULL if the list is empty. This
         memory should not be modified or freed by the application. This
         pointer remains valid until the next call to SDL_Quit() or
         SDL_ResetAssertionReport().

\threadsafety This function is not thread safe. Other threads calling
              SDL_ResetAssertionReport() simultaneously, may render the
              returned pointer invalid.

\since This function is available since SDL 3.2.0.

\sa SDL_ResetAssertionReport
````

<a id="sym-1899594"></a>

## SDL_ResetAssertionReport

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_assert.h, строка 689 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ResetAssertionReport(void)
```

Комментарий исходника

```
Clear the list of all assertion failures.

This function will clear the list of all assertions triggered up to that
point. Immediately following this call, SDL_GetAssertionReport will return
no items. In addition, any previously-triggered assertions will be reset to
a trigger_count of zero, and their always_ignore state will be false.

\threadsafety This function is not thread safe. Other threads triggering an
              assertion, or simultaneously calling this function may cause
              memory leaks or crashes.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAssertionReport
```

<a id="sym-1899595"></a>

## SDL_AsyncIOFromFile

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 224 · prototype

```
SDL_DECLSPEC SDL_AsyncIO * SDLCALL SDL_AsyncIOFromFile(const char * file,const char * mode)
```

Комментарий исходника

```
Use this function to create a new SDL_AsyncIO object for reading from
and/or writing to a named file.

The `mode` string understands the following values:

- "r": Open a file for reading only. It must exist.
- "w": Open a file for writing only. It will create missing files or
  truncate existing ones.
- "r+": Open a file for update both reading and writing. The file must
  exist.
- "w+": Create an empty file for both reading and writing. If a file with
  the same name already exists its content is erased and the file is
  treated as a new empty file.

There is no "b" mode, as there is only "binary" style I/O, and no "a" mode
for appending, since you specify the position when starting a task.

This function supports Unicode filenames, but they must be encoded in UTF-8
format, regardless of the underlying operating system.

This call is _not_ asynchronous; it will open the file before returning,
under the assumption that doing so is generally a fast operation. Future
reads and writes to the opened file will be async, however.

\param file a UTF-8 string representing the filename to open.
\param mode an ASCII string representing the mode to be used for opening
            the file.
\returns a pointer to the SDL_AsyncIO structure that is created or NULL on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseAsyncIO
\sa SDL_ReadAsyncIO
\sa SDL_WriteAsyncIO
```

<a id="sym-1899596"></a>

## SDL_GetAsyncIOSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 241 · prototype

```
SDL_DECLSPEC Sint64 SDLCALL SDL_GetAsyncIOSize(SDL_AsyncIO * asyncio)
```

Комментарий исходника

```
Use this function to get the size of the data stream in an SDL_AsyncIO.

This call is _not_ asynchronous; it assumes that obtaining this info is a
non-blocking operation in most reasonable cases.

\param asyncio the SDL_AsyncIO to get the size of the data stream from.
\returns the size of the data stream in the SDL_IOStream on success or a
         negative error code on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899597"></a>

## SDL_ReadAsyncIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 279 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadAsyncIO(SDL_AsyncIO * asyncio,void * ptr,Uint64 offset,Uint64 size,SDL_AsyncIOQueue * queue,void * userdata)
```

Комментарий исходника

```
Start an async read.

This function reads up to `size` bytes from `offset` position in the data
source to the area pointed at by `ptr`. This function may read less bytes
than requested.

This function returns as quickly as possible; it does not wait for the read
to complete. On a successful return, this work will continue in the
background. If the work begins, even failure is asynchronous: a failing
return value from this function only means the work couldn't start at all.

`ptr` must remain available until the work is done, and may be accessed by
the system at any time until then. Do not allocate it on the stack, as this
might take longer than the life of the calling function to complete!

An SDL_AsyncIOQueue must be specified. The newly-created task will be added
to it when it completes its work.

\param asyncio a pointer to an SDL_AsyncIO structure.
\param ptr a pointer to a buffer to read data into.
\param offset the position to start reading in the data source.
\param size the number of bytes to read from the data source.
\param queue a queue to add the new SDL_AsyncIO to.
\param userdata an app-defined pointer that will be provided with the task
                results.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_WriteAsyncIO
\sa SDL_CreateAsyncIOQueue
```

<a id="sym-1899598"></a>

## SDL_WriteAsyncIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 316 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteAsyncIO(SDL_AsyncIO * asyncio,void * ptr,Uint64 offset,Uint64 size,SDL_AsyncIOQueue * queue,void * userdata)
```

Комментарий исходника

```
Start an async write.

This function writes `size` bytes from `offset` position in the data source
to the area pointed at by `ptr`.

This function returns as quickly as possible; it does not wait for the
write to complete. On a successful return, this work will continue in the
background. If the work begins, even failure is asynchronous: a failing
return value from this function only means the work couldn't start at all.

`ptr` must remain available until the work is done, and may be accessed by
the system at any time until then. Do not allocate it on the stack, as this
might take longer than the life of the calling function to complete!

An SDL_AsyncIOQueue must be specified. The newly-created task will be added
to it when it completes its work.

\param asyncio a pointer to an SDL_AsyncIO structure.
\param ptr a pointer to a buffer to write data from.
\param offset the position to start writing to the data source.
\param size the number of bytes to write to the data source.
\param queue a queue to add the new SDL_AsyncIO to.
\param userdata an app-defined pointer that will be provided with the task
                results.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ReadAsyncIO
\sa SDL_CreateAsyncIOQueue
```

<a id="sym-1899599"></a>

## SDL_CloseAsyncIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 365 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CloseAsyncIO(SDL_AsyncIO * asyncio,bool flush,SDL_AsyncIOQueue * queue,void * userdata)
```

Комментарий исходника

```
Close and free any allocated resources for an async I/O object.

Closing a file is _also_ an asynchronous task! If a write failure were to
happen during the closing process, for example, the task results will
report it as usual.

Closing a file that has been written to does not guarantee the data has
made it to physical media; it may remain in the operating system's file
cache, for later writing to disk. This means that a successfully-closed
file can be lost if the system crashes or loses power in this small window.
To prevent this, call this function with the `flush` parameter set to true.
This will make the operation take longer, and perhaps increase system load
in general, but a successful result guarantees that the data has made it to
physical storage. Don't use this for temporary files, caches, and
unimportant data, and definitely use it for crucial irreplaceable files,
like game saves.

This function guarantees that the close will happen after any other pending
tasks to `asyncio`, so it's safe to open a file, start several operations,
close the file immediately, then check for all results later. This function
will not block until the tasks have completed.

Once this function returns true, `asyncio` is no longer valid, regardless
of any future outcomes. Any completed tasks might still contain this
pointer in their SDL_AsyncIOOutcome data, in case the app was using this
value to track information, but it should not be used again.

If this function returns false, the close wasn't started at all, and it's
safe to attempt to close again later.

An SDL_AsyncIOQueue must be specified. The newly-created task will be added
to it when it completes its work.

\param asyncio a pointer to an SDL_AsyncIO structure to close.
\param flush true if data should sync to disk before the task completes.
\param queue a queue to add the new SDL_AsyncIO to.
\param userdata an app-defined pointer that will be provided with the task
                results.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, but two
              threads should not attempt to close the same object.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899600"></a>

## SDL_CreateAsyncIOQueue

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 384 · prototype

```
SDL_DECLSPEC SDL_AsyncIOQueue * SDLCALL SDL_CreateAsyncIOQueue(void)
```

Комментарий исходника

```
Create a task queue for tracking multiple I/O operations.

Async I/O operations are assigned to a queue when started. The queue can be
checked for completed tasks thereafter.

\returns a new task queue object or NULL if there was an error; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_DestroyAsyncIOQueue
\sa SDL_GetAsyncIOResult
\sa SDL_WaitAsyncIOResult
```

<a id="sym-1899601"></a>

## SDL_DestroyAsyncIOQueue

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 414 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyAsyncIOQueue(SDL_AsyncIOQueue * queue)
```

Комментарий исходника

```
Destroy a previously-created async I/O task queue.

If there are still tasks pending for this queue, this call will block until
those tasks are finished. All those tasks will be deallocated. Their
results will be lost to the app.

Any pending reads from SDL_LoadFileAsync() that are still in this queue
will have their buffers deallocated by this function, to prevent a memory
leak.

Once this function is called, the queue is no longer valid and should not
be used, including by other threads that might access it while destruction
is blocking on pending tasks.

Do not destroy a queue that still has threads waiting on it through
SDL_WaitAsyncIOResult(). You can call SDL_SignalAsyncIOQueue() first to
unblock those threads, and take measures (such as SDL_WaitThread()) to make
sure they have finished their wait and won't wait on the queue again.

\param queue the task queue to destroy.

\threadsafety It is safe to call this function from any thread, so long as
              no other thread is waiting on the queue with
              SDL_WaitAsyncIOResult.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899602"></a>

## SDL_GetAsyncIOResult

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 440 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetAsyncIOResult(SDL_AsyncIOQueue * queue,SDL_AsyncIOOutcome * outcome)
```

Комментарий исходника

```
Query an async I/O task queue for completed tasks.

If a task assigned to this queue has finished, this will return true and
fill in `outcome` with the details of the task. If no task in the queue has
finished, this function will return false. This function does not block.

If a task has completed, this function will free its resources and the task
pointer will no longer be valid. The task will be removed from the queue.

It is safe for multiple threads to call this function on the same queue at
once; a completed task will only go to one of the threads.

\param queue the async I/O task queue to query.
\param outcome details of a finished task will be written here. May not be
               NULL.
\returns true if a task has completed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_WaitAsyncIOResult
```

<a id="sym-1899603"></a>

## SDL_WaitAsyncIOResult

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 484 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitAsyncIOResult(SDL_AsyncIOQueue * queue,SDL_AsyncIOOutcome * outcome,Sint32 timeoutMS)
```

Комментарий исходника

```
Block until an async I/O task queue has a completed task.

This function puts the calling thread to sleep until there a task assigned
to the queue that has finished.

If a task assigned to the queue has finished, this will return true and
fill in `outcome` with the details of the task. If no task in the queue has
finished, this function will return false.

If a task has completed, this function will free its resources and the task
pointer will no longer be valid. The task will be removed from the queue.

It is safe for multiple threads to call this function on the same queue at
once; a completed task will only go to one of the threads.

Note that by the nature of various platforms, more than one waiting thread
may wake to handle a single task, but only one will obtain it, so
`timeoutMS` is a _maximum_ wait time, and this function may return false
sooner.

This function may return false if there was a system error, the OS
inadvertently awoke multiple threads, or if SDL_SignalAsyncIOQueue() was
called to wake up all waiting threads without a finished task.

A timeout can be used to specify a maximum wait time, but rather than
polling, it is possible to have a timeout of -1 to wait forever, and use
SDL_SignalAsyncIOQueue() to wake up the waiting threads later.

\param queue the async I/O task queue to wait on.
\param outcome details of a finished task will be written here. May not be
               NULL.
\param timeoutMS the maximum time to wait, in milliseconds, or -1 to wait
                 indefinitely.
\returns true if task has completed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SignalAsyncIOQueue
```

<a id="sym-1899604"></a>

## SDL_SignalAsyncIOQueue

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 508 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SignalAsyncIOQueue(SDL_AsyncIOQueue * queue)
```

Комментарий исходника

```
Wake up any threads that are blocking in SDL_WaitAsyncIOResult().

This will unblock any threads that are sleeping in a call to
SDL_WaitAsyncIOResult for the specified queue, and cause them to return
from that function.

This can be useful when destroying a queue to make sure nothing is touching
it indefinitely. In this case, once this call completes, the caller should
take measures to make sure any previously-blocked threads have returned
from their wait and will not touch the queue again (perhaps by setting a
flag to tell the threads to terminate and then using SDL_WaitThread() to
make sure they've done so).

\param queue the async I/O task queue to signal.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_WaitAsyncIOResult
```

<a id="sym-1899605"></a>

## SDL_LoadFileAsync

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_asyncio.h, строка 542 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_LoadFileAsync(const char * file,SDL_AsyncIOQueue * queue,void * userdata)
```

Комментарий исходника

```
Load all the data from a file path, asynchronously.

This function returns as quickly as possible; it does not wait for the read
to complete. On a successful return, this work will continue in the
background. If the work begins, even failure is asynchronous: a failing
return value from this function only means the work couldn't start at all.

The data is allocated with a zero byte at the end (null terminated) for
convenience. This extra byte is not included in SDL_AsyncIOOutcome's
bytes_transferred value.

This function will allocate the buffer to contain the file. It must be
deallocated by calling SDL_free() on SDL_AsyncIOOutcome's buffer field
after completion.

An SDL_AsyncIOQueue must be specified. The newly-created task will be added
to it when it completes its work.

\param file the path to read all available data from.
\param queue a queue to add the new SDL_AsyncIO to.
\param userdata an app-defined pointer that will be provided with the task
                results.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LoadFile_IO
```

<a id="sym-1899606"></a>

## SDL_TryLockSpinlock

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 100 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_TryLockSpinlock(SDL_SpinLock * lock)
```

Комментарий исходника

```
Try to lock a spin lock by setting it to a non-zero value.

***Please note that spinlocks are dangerous if you don't know what you're
doing. Please be careful using any sort of spinlock!***

\param lock a pointer to a lock variable.
\returns true if the lock succeeded, false if the lock is already held.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockSpinlock
\sa SDL_UnlockSpinlock
```

<a id="sym-1899607"></a>

## SDL_LockSpinlock

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 117 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LockSpinlock(SDL_SpinLock * lock)
```

Комментарий исходника

```
Lock a spin lock by setting it to a non-zero value.

***Please note that spinlocks are dangerous if you don't know what you're
doing. Please be careful using any sort of spinlock!***

\param lock a pointer to a lock variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_TryLockSpinlock
\sa SDL_UnlockSpinlock
```

<a id="sym-1899608"></a>

## SDL_UnlockSpinlock

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 136 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnlockSpinlock(SDL_SpinLock * lock)
```

Комментарий исходника

```
Unlock a spin lock by setting it to 0.

Always returns immediately.

***Please note that spinlocks are dangerous if you don't know what you're
doing. Please be careful using any sort of spinlock!***

\param lock a pointer to a lock variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockSpinlock
\sa SDL_TryLockSpinlock
```

<a id="sym-1899609"></a>

## _ReadWriteBarrier

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 160 · prototype

```
void _ReadWriteBarrier(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899610"></a>

## SDL_CompilerBarrier

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 167 · prototype

```
void SDL_CompilerBarrier(void)
```

[Одноимённые определения макроса](macros.md#macro-1772)

<a id="sym-1899611"></a>

## SDL_MemoryBarrierReleaseFunction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 192 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_MemoryBarrierReleaseFunction(void)
```

Комментарий исходника

```
Insert a memory release barrier (function version).

Please refer to SDL_MemoryBarrierRelease for details. This is a function
version, which might be useful if you need to use this functionality from a
scripting language, etc. Also, some of the macro versions call this
function behind the scenes, where more heavy lifting can happen inside of
SDL. Generally, though, an app written in C/C++/etc should use the macro
version, as it will be more efficient.

\threadsafety Obviously this function is safe to use from any thread at any
              time, but if you find yourself needing this, you are probably
              dealing with some very sensitive code; be careful!

\since This function is available since SDL 3.2.0.

\sa SDL_MemoryBarrierRelease
```

<a id="sym-1899612"></a>

## SDL_MemoryBarrierAcquireFunction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 212 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_MemoryBarrierAcquireFunction(void)
```

Комментарий исходника

```
Insert a memory acquire barrier (function version).

Please refer to SDL_MemoryBarrierRelease for details. This is a function
version, which might be useful if you need to use this functionality from a
scripting language, etc. Also, some of the macro versions call this
function behind the scenes, where more heavy lifting can happen inside of
SDL. Generally, though, an app written in C/C++/etc should use the macro
version, as it will be more efficient.

\threadsafety Obviously this function is safe to use from any thread at any
              time, but if you find yourself needing this, you are probably
              dealing with some very sensitive code; be careful!

\since This function is available since SDL 3.2.0.

\sa SDL_MemoryBarrierAcquire
```

<a id="sym-1899613"></a>

## SDL_CPUPauseInstruction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 361 · prototype

```
void SDL_CPUPauseInstruction(void)
```

[Одноимённые определения макроса](macros.md#macro-1771)

<a id="sym-1899614"></a>

## SDL_CompareAndSwapAtomicInt

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 415 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CompareAndSwapAtomicInt(SDL_AtomicInt * a,int oldval,int newval)
```

Комментарий исходника

```
Set an atomic variable to a new value if it is currently an old value.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicInt variable to be modified.
\param oldval the old value.
\param newval the new value.
\returns true if the atomic variable was set, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAtomicInt
\sa SDL_SetAtomicInt
```

<a id="sym-1899615"></a>

## SDL_SetAtomicInt

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 435 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_SetAtomicInt(SDL_AtomicInt * a,int v)
```

Комментарий исходника

```
Set an atomic variable to a value.

This function also acts as a full memory barrier.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicInt variable to be modified.
\param v the desired value.
\returns the previous value of the atomic variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAtomicInt
```

<a id="sym-1899616"></a>

## SDL_GetAtomicInt

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 452 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetAtomicInt(SDL_AtomicInt * a)
```

Комментарий исходника

```
Get the value of an atomic variable.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicInt variable.
\returns the current value of an atomic variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAtomicInt
```

<a id="sym-1899617"></a>

## SDL_AddAtomicInt

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 473 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_AddAtomicInt(SDL_AtomicInt * a,int v)
```

Комментарий исходника

```
Add to an atomic variable.

This function also acts as a full memory barrier.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicInt variable to be modified.
\param v the desired value to add.
\returns the previous value of the atomic variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AtomicDecRef
\sa SDL_AtomicIncRef
```

<a id="sym-1899618"></a>

## SDL_CompareAndSwapAtomicU32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 560 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CompareAndSwapAtomicU32(SDL_AtomicU32 * a,Uint32 oldval,Uint32 newval)
```

Комментарий исходника

```
Set an atomic variable to a new value if it is currently an old value.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicU32 variable to be modified.
\param oldval the old value.
\param newval the new value.
\returns true if the atomic variable was set, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAtomicU32
\sa SDL_SetAtomicU32
```

<a id="sym-1899619"></a>

## SDL_SetAtomicU32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 580 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_SetAtomicU32(SDL_AtomicU32 * a,Uint32 v)
```

Комментарий исходника

```
Set an atomic variable to a value.

This function also acts as a full memory barrier.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicU32 variable to be modified.
\param v the desired value.
\returns the previous value of the atomic variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAtomicU32
```

<a id="sym-1899620"></a>

## SDL_GetAtomicU32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 597 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_GetAtomicU32(SDL_AtomicU32 * a)
```

Комментарий исходника

```
Get the value of an atomic variable.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicU32 variable.
\returns the current value of an atomic variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAtomicU32
```

<a id="sym-1899621"></a>

## SDL_AddAtomicU32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 615 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_AddAtomicU32(SDL_AtomicU32 * a,int v)
```

Комментарий исходника

```
Add to an atomic variable.

This function also acts as a full memory barrier.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to an SDL_AtomicU32 variable to be modified.
\param v the desired value to add or subtract.
\returns the previous value of the atomic variable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.4.0.
```

<a id="sym-1899622"></a>

## SDL_CompareAndSwapAtomicPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 636 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CompareAndSwapAtomicPointer(void ** a,void * oldval,void * newval)
```

Комментарий исходника

```
Set a pointer to a new value if it is currently an old value.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to a pointer.
\param oldval the old pointer value.
\param newval the new pointer value.
\returns true if the pointer was set, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CompareAndSwapAtomicInt
\sa SDL_GetAtomicPointer
\sa SDL_SetAtomicPointer
```

<a id="sym-1899623"></a>

## SDL_SetAtomicPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 655 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_SetAtomicPointer(void ** a,void * v)
```

Комментарий исходника

```
Set a pointer to a value atomically.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to a pointer.
\param v the desired pointer value.
\returns the previous value of the pointer.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CompareAndSwapAtomicPointer
\sa SDL_GetAtomicPointer
```

<a id="sym-1899624"></a>

## SDL_GetAtomicPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_atomic.h, строка 673 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_GetAtomicPointer(void ** a)
```

Комментарий исходника

```
Get the value of a pointer atomically.

***Note: If you don't know what this function is for, you shouldn't use
it!***

\param a a pointer to a pointer.
\returns the current value of a pointer.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CompareAndSwapAtomicPointer
\sa SDL_SetAtomicPointer
```

<a id="sym-1899625"></a>

## SDL_GetNumAudioDrivers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 477 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumAudioDrivers(void)
```

Комментарий исходника

```
Use this function to get the number of built-in audio drivers.

This function returns a hardcoded number. This never returns a negative
value; if there are no drivers compiled into this build of SDL, this
function returns zero. The presence of a driver in this list does not mean
it will function, it just means SDL is capable of interacting with that
interface. For example, a build of SDL might have esound support, but if
there's no esound server available, SDL's esound driver would fail if used.

By default, SDL tries all drivers, in its preferred order, until one is
found to be usable.

\returns the number of built-in audio drivers.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioDriver
```

<a id="sym-1899626"></a>

## SDL_GetAudioDriver

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 501 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetAudioDriver(int index)
```

Комментарий исходника

```
Use this function to get the name of a built in audio driver.

The list of audio drivers is given in the order that they are normally
initialized by default; the drivers that seem more reasonable to choose
first (as far as the SDL developers believe) are earlier in the list.

The names of drivers are all simple, low-ASCII identifiers, like "alsa",
"coreaudio" or "wasapi". These never have Unicode characters, and are not
meant to be proper names.

\param index the index of the audio driver; the value ranges from 0 to
             SDL_GetNumAudioDrivers() - 1.
\returns the name of the audio driver at the requested index, or NULL if an
         invalid index was specified.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumAudioDrivers
```

<a id="sym-1899627"></a>

## SDL_GetCurrentAudioDriver

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 517 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetCurrentAudioDriver(void)
```

Комментарий исходника

```
Get the name of the current audio driver.

The names of drivers are all simple, low-ASCII identifiers, like "alsa",
"coreaudio" or "wasapi". These never have Unicode characters, and are not
meant to be proper names.

\returns the name of the current audio driver or NULL if no driver has been
         initialized.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899628"></a>

## SDL_GetAudioPlaybackDevices

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 546 · prototype

```
SDL_DECLSPEC SDL_AudioDeviceID * SDLCALL SDL_GetAudioPlaybackDevices(int * count)
```

Комментарий исходника

```
Get a list of currently-connected audio playback devices.

This returns of list of available devices that play sound, perhaps to
speakers or headphones ("playback" devices). If you want devices that
record audio, like a microphone ("recording" devices), use
SDL_GetAudioRecordingDevices() instead.

This only returns a list of physical devices; it will not have any device
IDs returned by SDL_OpenAudioDevice().

If this function returns NULL, to signify an error, `*count` will be set to
zero.

\param count a pointer filled in with the number of devices returned, may
             be NULL.
\returns a 0 terminated array of device instance IDs or NULL on error; call
         SDL_GetError() for more information. This should be freed with
         SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenAudioDevice
\sa SDL_GetAudioRecordingDevices
```

<a id="sym-1899629"></a>

## SDL_GetAudioRecordingDevices

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 575 · prototype

```
SDL_DECLSPEC SDL_AudioDeviceID * SDLCALL SDL_GetAudioRecordingDevices(int * count)
```

Комментарий исходника

```
Get a list of currently-connected audio recording devices.

This returns of list of available devices that record audio, like a
microphone ("recording" devices). If you want devices that play sound,
perhaps to speakers or headphones ("playback" devices), use
SDL_GetAudioPlaybackDevices() instead.

This only returns a list of physical devices; it will not have any device
IDs returned by SDL_OpenAudioDevice().

If this function returns NULL, to signify an error, `*count` will be set to
zero.

\param count a pointer filled in with the number of devices returned, may
             be NULL.
\returns a 0 terminated array of device instance IDs, or NULL on failure;
         call SDL_GetError() for more information. This should be freed
         with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenAudioDevice
\sa SDL_GetAudioPlaybackDevices
```

<a id="sym-1899630"></a>

## SDL_GetAudioDeviceName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 600 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetAudioDeviceName(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Get the human-readable name of a specific audio device.

**WARNING**: this function will work with SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK
and SDL_AUDIO_DEVICE_DEFAULT_RECORDING, returning the current default
physical devices' names. However, as the default device may change at any
time, it is likely better to show a generic name to the user, like "System
default audio device" or perhaps "default [currently %s]". Do not store
this name to disk to reidentify the device in a later run of the program,
as the default might change in general, and the string will be the name of
a specific device and not the abstract system default.

\param devid the instance ID of the device to query.
\returns the name of the audio device, or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioPlaybackDevices
\sa SDL_GetAudioRecordingDevices
```

<a id="sym-1899631"></a>

## SDL_GetAudioDeviceFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 635 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetAudioDeviceFormat(SDL_AudioDeviceID devid,SDL_AudioSpec * spec,int * sample_frames)
```

Комментарий исходника

```
Get the current audio format of a specific audio device.

For an opened device, this will report the format the device is currently
using. If the device isn't yet opened, this will report the device's
preferred format (or a reasonable default if this can't be determined).

You may also specify SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK or
SDL_AUDIO_DEVICE_DEFAULT_RECORDING here, which is useful for getting a
reasonable recommendation before opening the system-recommended default
device.

You can also use this to request the current device buffer size. This is
specified in sample frames and represents the amount of data SDL will feed
to the physical hardware in each chunk. This can be converted to
milliseconds of audio with the following equation:

`ms = (int) ((((Sint64) frames) * 1000) / spec.freq);`

Buffer size is only important if you need low-level control over the audio
playback timing. Most apps do not need this.

\param devid the instance ID of the device to query.
\param spec on return, will be filled with device details.
\param sample_frames pointer to store device buffer size, in sample frames.
                     Can be NULL.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899632"></a>

## SDL_GetAudioDeviceChannelMap

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 658 · prototype

```
SDL_DECLSPEC int * SDLCALL SDL_GetAudioDeviceChannelMap(SDL_AudioDeviceID devid,int * count)
```

Комментарий исходника

```
Get the current channel map of an audio device.

Channel maps are optional; most things do not need them, instead passing
data in the [order that SDL expects](CategoryAudio#channel-layouts).

Audio devices usually have no remapping applied. This is represented by
returning NULL, and does not signify an error.

\param devid the instance ID of the device to query.
\param count On output, set to number of channels in the map. Can be NULL.
\returns an array of the current channel mapping, with as many elements as
         the current output spec's channels, or NULL if default. This
         should be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamInputChannelMap
```

<a id="sym-1899633"></a>

## SDL_OpenAudioDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 734 · prototype

```
SDL_DECLSPEC SDL_AudioDeviceID SDLCALL SDL_OpenAudioDevice(SDL_AudioDeviceID devid,const SDL_AudioSpec * spec)
```

Комментарий исходника

```
Open a specific audio device.

You can open both playback and recording devices through this function.
Playback devices will take data from bound audio streams, mix it, and send
it to the hardware. Recording devices will feed any bound audio streams
with a copy of any incoming data.

An opened audio device starts out with no audio streams bound. To start
audio playing, bind a stream and supply audio data to it. Unlike SDL2,
there is no audio callback; you only bind audio streams and make sure they
have data flowing into them (however, you can simulate SDL2's semantics
fairly closely by using SDL_OpenAudioDeviceStream instead of this
function).

If you don't care about opening a specific device, pass a `devid` of either
`SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK` or
`SDL_AUDIO_DEVICE_DEFAULT_RECORDING`. In this case, SDL will try to pick
the most reasonable default, and may also switch between physical devices
seamlessly later, if the most reasonable default changes during the
lifetime of this opened device (user changed the default in the OS's system
preferences, the default got unplugged so the system jumped to a new
default, the user plugged in headphones on a mobile device, etc). Unless
you have a good reason to choose a specific device, this is probably what
you want.

You may request a specific format for the audio device, but there is no
promise the device will honor that request for several reasons. As such,
it's only meant to be a hint as to what data your app will provide. Audio
streams will accept data in whatever format you specify and manage
conversion for you as appropriate. SDL_GetAudioDeviceFormat can tell you
the preferred format for the device before opening and the actual format
the device is using after opening.

It's legal to open the same device ID more than once; each successful open
will generate a new logical SDL_AudioDeviceID that is managed separately
from others on the same physical device. This allows libraries to open a
device separately from the main app and bind its own streams without
conflicting.

It is also legal to open a device ID returned by a previous call to this
function; doing so just creates another logical device on the same physical
device. This may be useful for making logical groupings of audio streams.

This function returns the opened device ID on success. This is a new,
unique SDL_AudioDeviceID that represents a logical device.

Some backends might offer arbitrary devices (for example, a networked audio
protocol that can connect to an arbitrary server). For these, as a change
from SDL2, you should open a default device ID and use an SDL hint to
specify the target if you care, or otherwise let the backend figure out a
reasonable default. Most backends don't offer anything like this, and often
this would be an end user setting an environment variable for their custom
need, and not something an application should specifically manage.

When done with an audio device, possibly at the end of the app's life, one
should call SDL_CloseAudioDevice() on the returned device id.

\param devid the device instance id to open, or
             SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK or
             SDL_AUDIO_DEVICE_DEFAULT_RECORDING for the most reasonable
             default device.
\param spec the requested device configuration. Can be NULL to use
            reasonable defaults.
\returns the device ID on success or 0 on failure; call SDL_GetError() for
         more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseAudioDevice
\sa SDL_GetAudioDeviceFormat
```

<a id="sym-1899634"></a>

## SDL_IsAudioDevicePhysical

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 759 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsAudioDevicePhysical(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Determine if an audio device is physical (instead of logical).

An SDL_AudioDeviceID that represents physical hardware is a physical
device; there is one for each piece of hardware that SDL can see. Logical
devices are created by calling SDL_OpenAudioDevice or
SDL_OpenAudioDeviceStream, and while each is associated with a physical
device, there can be any number of logical devices on one physical device.

For the most part, logical and physical IDs are interchangeable--if you try
to open a logical device, SDL understands to assign that effort to the
underlying physical device, etc. However, it might be useful to know if an
arbitrary device ID is physical or logical. This function reports which.

This function may return either true or false for invalid device IDs.

\param devid the device ID to query.
\returns true if devid is a physical device, false if it is logical.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899635"></a>

## SDL_IsAudioDevicePlayback

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 773 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsAudioDevicePlayback(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Determine if an audio device is a playback device (instead of recording).

This function may return either true or false for invalid device IDs.

\param devid the device ID to query.
\returns true if devid is a playback device, false if it is recording.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899636"></a>

## SDL_PauseAudioDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 804 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PauseAudioDevice(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Use this function to pause audio playback on a specified device.

This function pauses audio processing for a given device. Any bound audio
streams will not progress, and no audio will be generated. Pausing one
device does not prevent other unpaused devices from running.

Unlike in SDL2, audio devices start in an _unpaused_ state, since an app
has to bind a stream before any audio will flow. Pausing a paused device is
a legal no-op.

Pausing a device can be useful to halt all audio without unbinding all the
audio streams. This might be useful while a game is paused, or a level is
loading, etc.

Physical devices can not be paused or unpaused, only logical devices
created through SDL_OpenAudioDevice() can be.

\param devid a device opened by SDL_OpenAudioDevice().
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ResumeAudioDevice
\sa SDL_AudioDevicePaused
```

<a id="sym-1899637"></a>

## SDL_ResumeAudioDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 832 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ResumeAudioDevice(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Use this function to unpause audio playback on a specified device.

This function unpauses audio processing for a given device that has
previously been paused with SDL_PauseAudioDevice(). Once unpaused, any
bound audio streams will begin to progress again, and audio can be
generated.

Unlike in SDL2, audio devices start in an _unpaused_ state, since an app
has to bind a stream before any audio will flow. Unpausing an unpaused
device is a legal no-op.

Physical devices can not be paused or unpaused, only logical devices
created through SDL_OpenAudioDevice() can be.

\param devid a device opened by SDL_OpenAudioDevice().
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AudioDevicePaused
\sa SDL_PauseAudioDevice
```

<a id="sym-1899638"></a>

## SDL_AudioDevicePaused

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 854 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_AudioDevicePaused(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Use this function to query if an audio device is paused.

Unlike in SDL2, audio devices start in an _unpaused_ state, since an app
has to bind a stream before any audio will flow.

Physical devices can not be paused or unpaused, only logical devices
created through SDL_OpenAudioDevice() can be. Physical and invalid device
IDs will report themselves as unpaused here.

\param devid a device opened by SDL_OpenAudioDevice().
\returns true if device is valid and paused, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PauseAudioDevice
\sa SDL_ResumeAudioDevice
```

<a id="sym-1899639"></a>

## SDL_GetAudioDeviceGain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 877 · prototype

```
SDL_DECLSPEC float SDLCALL SDL_GetAudioDeviceGain(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Get the gain of an audio device.

The gain of a device is its volume; a larger gain means a louder output,
with a gain of zero being silence.

Audio devices default to a gain of 1.0f (no change in output).

Physical devices may not have their gain changed, only logical devices, and
this function will always return -1.0f when used on physical devices.

\param devid the audio device to query.
\returns the gain of the device or -1.0f on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioDeviceGain
```

<a id="sym-1899640"></a>

## SDL_SetAudioDeviceGain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 912 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioDeviceGain(SDL_AudioDeviceID devid,float gain)
```

Комментарий исходника

```
Change the gain of an audio device.

The gain of a device is its volume; a larger gain means a louder output,
with a gain of zero being silence.

Audio devices default to a gain of 1.0f (no change in output).

Physical devices may not have their gain changed, only logical devices, and
this function will always return false when used on physical devices. While
it might seem attractive to adjust several logical devices at once in this
way, it would allow an app or library to interfere with another portion of
the program's otherwise-isolated devices.

This is applied, along with any per-audiostream gain, during playback to
the hardware, and can be continuously changed to create various effects. On
recording devices, this will adjust the gain before passing the data into
an audiostream; that recording audiostream can then adjust its gain further
when outputting the data elsewhere, if it likes, but that second gain is
not applied until the data leaves the audiostream again.

\param devid the audio device on which to change gain.
\param gain the gain. 1.0f is no change, 0.0f is silence.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioDeviceGain
```

<a id="sym-1899641"></a>

## SDL_CloseAudioDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 933 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CloseAudioDevice(SDL_AudioDeviceID devid)
```

Комментарий исходника

```
Close a previously-opened audio device.

The application should close open audio devices once they are no longer
needed.

This function may block briefly while pending audio data is played by the
hardware, so that applications don't drop the last buffer of data they
supplied if terminating immediately afterwards.

\param devid an audio device id previously returned by
             SDL_OpenAudioDevice().

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenAudioDevice
```

<a id="sym-1899642"></a>

## SDL_BindAudioStreams

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 973 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_BindAudioStreams(SDL_AudioDeviceID devid,SDL_AudioStream * const * streams,int num_streams)
```

Комментарий исходника

```
Bind a list of audio streams to an audio device.

Audio data will flow through any bound streams. For a playback device, data
for all bound streams will be mixed together and fed to the device. For a
recording device, a copy of recorded data will be provided to each bound
stream.

Audio streams can only be bound to an open device. This operation is
atomic--all streams bound in the same call will start processing at the
same time, so they can stay in sync. Also: either all streams will be bound
or none of them will be.

It is an error to bind an already-bound stream; it must be explicitly
unbound first.

Binding a stream to a device will set its output format for playback
devices, and its input format for recording devices, so they match the
device's settings. The caller is welcome to change the other end of the
stream's format at any time with SDL_SetAudioStreamFormat(). If the other
end of the stream's format has never been set (the audio stream was created
with a NULL audio spec), this function will set it to match the device
end's format.

\param devid an audio device to bind a stream to.
\param streams an array of audio streams to bind.
\param num_streams number streams listed in the `streams` array.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BindAudioStreams
\sa SDL_UnbindAudioStream
\sa SDL_GetAudioStreamDevice
```

<a id="sym-1899643"></a>

## SDL_BindAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 994 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_BindAudioStream(SDL_AudioDeviceID devid,SDL_AudioStream * stream)
```

Комментарий исходника

```
Bind a single audio stream to an audio device.

This is a convenience function, equivalent to calling
`SDL_BindAudioStreams(devid, &stream, 1)`.

\param devid an audio device to bind a stream to.
\param stream an audio stream to bind to a device.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BindAudioStreams
\sa SDL_UnbindAudioStream
\sa SDL_GetAudioStreamDevice
```

<a id="sym-1899644"></a>

## SDL_UnbindAudioStreams

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1015 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnbindAudioStreams(SDL_AudioStream * const * streams,int num_streams)
```

Комментарий исходника

```
Unbind a list of audio streams from their audio devices.

The streams being unbound do not all have to be on the same device. All
streams on the same device will be unbound atomically (data will stop
flowing through all unbound streams on the same device at the same time).

Unbinding a stream that isn't bound to a device is a legal no-op.

\param streams an array of audio streams to unbind. Can be NULL or contain
               NULL.
\param num_streams number streams listed in the `streams` array.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BindAudioStreams
```

<a id="sym-1899645"></a>

## SDL_UnbindAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1031 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnbindAudioStream(SDL_AudioStream * stream)
```

Комментарий исходника

```
Unbind a single audio stream from its audio device.

This is a convenience function, equivalent to calling
`SDL_UnbindAudioStreams(&stream, 1)`.

\param stream an audio stream to unbind from a device. Can be NULL.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BindAudioStream
```

<a id="sym-1899646"></a>

## SDL_GetAudioStreamDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1052 · prototype

```
SDL_DECLSPEC SDL_AudioDeviceID SDLCALL SDL_GetAudioStreamDevice(SDL_AudioStream * stream)
```

Комментарий исходника

```
Query an audio stream for its currently-bound device.

This reports the logical audio device that an audio stream is currently
bound to.

If not bound, or invalid, this returns zero, which is not a valid device
ID.

\param stream the audio stream to query.
\returns the bound audio device, or 0 if not bound or invalid.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BindAudioStream
\sa SDL_BindAudioStreams
```

<a id="sym-1899647"></a>

## SDL_CreateAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1074 · prototype

```
SDL_DECLSPEC SDL_AudioStream * SDLCALL SDL_CreateAudioStream(const SDL_AudioSpec * src_spec,const SDL_AudioSpec * dst_spec)
```

Комментарий исходника

```
Create a new audio stream.

\param src_spec the format details of the input audio.
\param dst_spec the format details of the output audio.
\returns a new audio stream on success or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PutAudioStreamData
\sa SDL_GetAudioStreamData
\sa SDL_GetAudioStreamAvailable
\sa SDL_FlushAudioStream
\sa SDL_ClearAudioStream
\sa SDL_SetAudioStreamFormat
\sa SDL_DestroyAudioStream
```

<a id="sym-1899648"></a>

## SDL_GetAudioStreamProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1098 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_GetAudioStreamProperties(SDL_AudioStream * stream)
```

Комментарий исходника

```
Get the properties associated with an audio stream.

The application can hang any data it wants here, but the following
properties are understood by SDL:

- `SDL_PROP_AUDIOSTREAM_AUTO_CLEANUP_BOOLEAN`: if true (the default), the
  stream be automatically cleaned up when the audio subsystem quits. If set
  to false, the streams will persist beyond that. This property is ignored
  for streams created through SDL_OpenAudioDeviceStream(), and will always
  be cleaned up. Streams that are not cleaned up will still be unbound from
  devices when the audio subsystem quits. This property was added in SDL
  3.4.0.

\param stream the SDL_AudioStream to query.
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899649"></a>

## SDL_GetAudioStreamFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1119 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetAudioStreamFormat(SDL_AudioStream * stream,SDL_AudioSpec * src_spec,SDL_AudioSpec * dst_spec)
```

Комментарий исходника

```
Query the current format of an audio stream.

\param stream the SDL_AudioStream to query.
\param src_spec where to store the input audio format; ignored if NULL.
\param dst_spec where to store the output audio format; ignored if NULL.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamFormat
```

<a id="sym-1899650"></a>

## SDL_SetAudioStreamFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1156 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamFormat(SDL_AudioStream * stream,const SDL_AudioSpec * src_spec,const SDL_AudioSpec * dst_spec)
```

Комментарий исходника

```
Change the input and output formats of an audio stream.

Future calls to and SDL_GetAudioStreamAvailable and SDL_GetAudioStreamData
will reflect the new format, and future calls to SDL_PutAudioStreamData
must provide data in the new input formats.

Data that was previously queued in the stream will still be operated on in
the format that was current when it was added, which is to say you can put
the end of a sound file in one format to a stream, change formats for the
next sound file, and start putting that new data while the previous sound
file is still queued, and everything will still play back correctly.

If a stream is bound to a device, then the format of the side of the stream
bound to a device cannot be changed (src_spec for recording devices,
dst_spec for playback devices). Attempts to make a change to this side will
be ignored, but this will not report an error. The other side's format can
be changed.

\param stream the stream the format is being changed.
\param src_spec the new format of the audio input; if NULL, it is not
                changed.
\param dst_spec the new format of the audio output; if NULL, it is not
                changed.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioStreamFormat
\sa SDL_SetAudioStreamFrequencyRatio
```

<a id="sym-1899651"></a>

## SDL_GetAudioStreamFrequencyRatio

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1172 · prototype

```
SDL_DECLSPEC float SDLCALL SDL_GetAudioStreamFrequencyRatio(SDL_AudioStream * stream)
```

Комментарий исходника

```
Get the frequency ratio of an audio stream.

\param stream the SDL_AudioStream to query.
\returns the frequency ratio of the stream or 0.0 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamFrequencyRatio
```

<a id="sym-1899652"></a>

## SDL_SetAudioStreamFrequencyRatio

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1200 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamFrequencyRatio(SDL_AudioStream * stream,float ratio)
```

Комментарий исходника

```
Change the frequency ratio of an audio stream.

The frequency ratio is used to adjust the rate at which input data is
consumed. Changing this effectively modifies the speed and pitch of the
audio. A value greater than 1.0f will play the audio faster, and at a
higher pitch. A value less than 1.0f will play the audio slower, and at a
lower pitch. 1.0f means play at normal speed.

This is applied during SDL_GetAudioStreamData, and can be continuously
changed to create various effects.

\param stream the stream on which the frequency ratio is being changed.
\param ratio the frequency ratio. 1.0 is normal speed. Must be between 0.01
             and 100.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioStreamFrequencyRatio
\sa SDL_SetAudioStreamFormat
```

<a id="sym-1899653"></a>

## SDL_GetAudioStreamGain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1221 · prototype

```
SDL_DECLSPEC float SDLCALL SDL_GetAudioStreamGain(SDL_AudioStream * stream)
```

Комментарий исходника

```
Get the gain of an audio stream.

The gain of a stream is its volume; a larger gain means a louder output,
with a gain of zero being silence.

Audio streams default to a gain of 1.0f (no change in output).

\param stream the SDL_AudioStream to query.
\returns the gain of the stream or -1.0f on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamGain
```

<a id="sym-1899654"></a>

## SDL_SetAudioStreamGain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1246 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamGain(SDL_AudioStream * stream,float gain)
```

Комментарий исходника

```
Change the gain of an audio stream.

The gain of a stream is its volume; a larger gain means a louder output,
with a gain of zero being silence.

Audio streams default to a gain of 1.0f (no change in output).

This is applied during SDL_GetAudioStreamData, and can be continuously
changed to create various effects.

\param stream the stream on which the gain is being changed.
\param gain the gain. 1.0f is no change, 0.0f is silence.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioStreamGain
```

<a id="sym-1899655"></a>

## SDL_GetAudioStreamInputChannelMap

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1270 · prototype

```
SDL_DECLSPEC int * SDLCALL SDL_GetAudioStreamInputChannelMap(SDL_AudioStream * stream,int * count)
```

Комментарий исходника

```
Get the current input channel map of an audio stream.

Channel maps are optional; most things do not need them, instead passing
data in the [order that SDL expects](CategoryAudio#channel-layouts).

Audio streams default to no remapping applied. This is represented by
returning NULL, and does not signify an error.

\param stream the SDL_AudioStream to query.
\param count On output, set to number of channels in the map. Can be NULL.
\returns an array of the current channel mapping, with as many elements as
         the current output spec's channels, or NULL if default. This
         should be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamInputChannelMap
```

<a id="sym-1899656"></a>

## SDL_GetAudioStreamOutputChannelMap

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1294 · prototype

```
SDL_DECLSPEC int * SDLCALL SDL_GetAudioStreamOutputChannelMap(SDL_AudioStream * stream,int * count)
```

Комментарий исходника

```
Get the current output channel map of an audio stream.

Channel maps are optional; most things do not need them, instead passing
data in the [order that SDL expects](CategoryAudio#channel-layouts).

Audio streams default to no remapping applied. This is represented by
returning NULL, and does not signify an error.

\param stream the SDL_AudioStream to query.
\param count On output, set to number of channels in the map. Can be NULL.
\returns an array of the current channel mapping, with as many elements as
         the current output spec's channels, or NULL if default. This
         should be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamInputChannelMap
```

<a id="sym-1899657"></a>

## SDL_SetAudioStreamInputChannelMap

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1354 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamInputChannelMap(SDL_AudioStream * stream,const int * chmap,int count)
```

Комментарий исходника

```
Set the current input channel map of an audio stream.

Channel maps are optional; most things do not need them, instead passing
data in the [order that SDL expects](CategoryAudio#channel-layouts).

The input channel map reorders data that is added to a stream via
SDL_PutAudioStreamData. Future calls to SDL_PutAudioStreamData must provide
data in the new channel order.

Each item in the array represents an input channel, and its value is the
channel that it should be remapped to. To reverse a stereo signal's left
and right values, you'd have an array of `{ 1, 0 }`. It is legal to remap
multiple channels to the same thing, so `{ 1, 1 }` would duplicate the
right channel to both channels of a stereo signal. An element in the
channel map set to -1 instead of a valid channel will mute that channel,
setting it to a silence value.

You cannot change the number of channels through a channel map, just
reorder/mute them.

Data that was previously queued in the stream will still be operated on in
the order that was current when it was added, which is to say you can put
the end of a sound file in one order to a stream, change orders for the
next sound file, and start putting that new data while the previous sound
file is still queued, and everything will still play back correctly.

Audio streams default to no remapping applied. Passing a NULL channel map
is legal, and turns off remapping.

SDL will copy the channel map; the caller does not have to save this array
after this call.

If `count` is not equal to the current number of channels in the audio
stream's format, this will fail. This is a safety measure to make sure a
race condition hasn't changed the format while this call is setting the
channel map.

Unlike attempting to change the stream's format, the input channel map on a
stream bound to a recording device is permitted to change at any time; any
data added to the stream from the device after this call will have the new
mapping, but previously-added data will still have the prior mapping.

\param stream the SDL_AudioStream to change.
\param chmap the new channel map, NULL to reset to default.
\param count The number of channels in the map.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running. Don't change the
              stream's format to have a different number of channels from a
              different thread at the same time, though!

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamOutputChannelMap
```

<a id="sym-1899658"></a>

## SDL_SetAudioStreamOutputChannelMap

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1412 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamOutputChannelMap(SDL_AudioStream * stream,const int * chmap,int count)
```

Комментарий исходника

```
Set the current output channel map of an audio stream.

Channel maps are optional; most things do not need them, instead passing
data in the [order that SDL expects](CategoryAudio#channel-layouts).

The output channel map reorders data that is leaving a stream via
SDL_GetAudioStreamData.

Each item in the array represents an input channel, and its value is the
channel that it should be remapped to. To reverse a stereo signal's left
and right values, you'd have an array of `{ 1, 0 }`. It is legal to remap
multiple channels to the same thing, so `{ 1, 1 }` would duplicate the
right channel to both channels of a stereo signal. An element in the
channel map set to -1 instead of a valid channel will mute that channel,
setting it to a silence value.

You cannot change the number of channels through a channel map, just
reorder/mute them.

The output channel map can be changed at any time, as output remapping is
applied during SDL_GetAudioStreamData.

Audio streams default to no remapping applied. Passing a NULL channel map
is legal, and turns off remapping.

SDL will copy the channel map; the caller does not have to save this array
after this call.

If `count` is not equal to the current number of channels in the audio
stream's format, this will fail. This is a safety measure to make sure a
race condition hasn't changed the format while this call is setting the
channel map.

Unlike attempting to change the stream's format, the output channel map on
a stream bound to a recording device is permitted to change at any time;
any data added to the stream after this call will have the new mapping, but
previously-added data will still have the prior mapping. When the channel
map doesn't match the hardware's channel layout, SDL will convert the data
before feeding it to the device for playback.

\param stream the SDL_AudioStream to change.
\param chmap the new channel map, NULL to reset to default.
\param count The number of channels in the map.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, as it holds
              a stream-specific mutex while running. Don't change the
              stream's format to have a different number of channels from a
              a different thread at the same time, though!

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamInputChannelMap
```

<a id="sym-1899659"></a>

## SDL_PutAudioStreamData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1442 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PutAudioStreamData(SDL_AudioStream * stream,const void * buf,int len)
```

Комментарий исходника

```
Add data to the stream.

This data must match the format/channels/samplerate specified in the latest
call to SDL_SetAudioStreamFormat, or the format specified when creating the
stream if it hasn't been changed.

Note that this call simply copies the unconverted data for later. This is
different than SDL2, where data was converted during the Put call and the
Get call would just dequeue the previously-converted data.

\param stream the stream the audio data is being added to.
\param buf a pointer to the audio data to add.
\param len the number of bytes to write to the stream.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, but if the
              stream has a callback set, the caller might need to manage
              extra locking.

\since This function is available since SDL 3.2.0.

\sa SDL_ClearAudioStream
\sa SDL_FlushAudioStream
\sa SDL_GetAudioStreamData
\sa SDL_GetAudioStreamQueued
```

<a id="sym-1899660"></a>

## SDL_PutAudioStreamDataNoCopy

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1519 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PutAudioStreamDataNoCopy(SDL_AudioStream * stream,const void * buf,int len,SDL_AudioStreamDataCompleteCallback callback,void * userdata)
```

Комментарий исходника

```
Add external data to an audio stream without copying it.

Unlike SDL_PutAudioStreamData(), this function does not make a copy of the
provided data, instead storing the provided pointer. This means that the
put operation does not need to allocate and copy the data, but the original
data must remain available until the stream is done with it, either by
being read from the stream in its entirety, or a call to
SDL_ClearAudioStream() or SDL_DestroyAudioStream().

The data must match the format/channels/samplerate specified in the latest
call to SDL_SetAudioStreamFormat, or the format specified when creating the
stream if it hasn't been changed.

An optional callback may be provided, which is called when the stream no
longer needs the data. Once this callback fires, the stream will not access
the data again. This callback will fire for any reason the data is no
longer needed, including clearing or destroying the stream.

Note that there is still an allocation to store tracking information, so
this function is more efficient for larger blocks of data. If you're
planning to put a few samples at a time, it will be more efficient to use
SDL_PutAudioStreamData(), which allocates and buffers in blocks.

\param stream the stream the audio data is being added to.
\param buf a pointer to the audio data to add.
\param len the number of bytes to add to the stream.
\param callback the callback function to call when the data is no longer
                needed by the stream. May be NULL.
\param userdata an opaque pointer provided to the callback for its own
                personal use.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, but if the
              stream has a callback set, the caller might need to manage
              extra locking.

\since This function is available since SDL 3.4.0.

\sa SDL_ClearAudioStream
\sa SDL_FlushAudioStream
\sa SDL_GetAudioStreamData
\sa SDL_GetAudioStreamQueued
```

<a id="sym-1899661"></a>

## SDL_PutAudioStreamPlanarData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1572 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PutAudioStreamPlanarData(SDL_AudioStream * stream,const void * const * channel_buffers,int num_channels,int num_samples)
```

Комментарий исходника

```
Add data to the stream with each channel in a separate array.

This data must match the format/channels/samplerate specified in the latest
call to SDL_SetAudioStreamFormat, or the format specified when creating the
stream if it hasn't been changed.

The data will be interleaved and queued. Note that SDL_AudioStream only
operates on interleaved data, so this is simply a convenience function for
easily queueing data from sources that provide separate arrays. There is no
equivalent function to retrieve planar data.

The arrays in `channel_buffers` are ordered as they are to be interleaved;
the first array will be the first sample in the interleaved data. Any
individual array may be NULL; in this case, silence will be interleaved for
that channel.

`num_channels` specifies how many arrays are in `channel_buffers`. This can
be used as a safety to prevent overflow, in case the stream format has
changed elsewhere. If more channels are specified than the current input
spec, they are ignored. If less channels are specified, the missing arrays
are treated as if they are NULL (silence is written to those channels). If
the count is -1, SDL will assume the array count matches the current input
spec.

Note that `num_samples` is the number of _samples per array_. This can also
be thought of as the number of _sample frames_ to be queued. A value of 1
with stereo arrays will queue two samples to the stream. This is different
than SDL_PutAudioStreamData, which wants the size of a single array in
bytes.

\param stream the stream the audio data is being added to.
\param channel_buffers a pointer to an array of arrays, one array per
                       channel.
\param num_channels the number of arrays in `channel_buffers` or -1.
\param num_samples the number of _samples_ per array to write to the
                   stream.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, but if the
              stream has a callback set, the caller might need to manage
              extra locking.

\since This function is available since SDL 3.4.0.

\sa SDL_ClearAudioStream
\sa SDL_FlushAudioStream
\sa SDL_GetAudioStreamData
\sa SDL_GetAudioStreamQueued
```

<a id="sym-1899662"></a>

## SDL_GetAudioStreamData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1602 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetAudioStreamData(SDL_AudioStream * stream,void * buf,int len)
```

Комментарий исходника

```
Get converted/resampled data from the stream.

The input/output data format/channels/samplerate is specified when creating
the stream, and can be changed after creation by calling
SDL_SetAudioStreamFormat.

Note that any conversion and resampling necessary is done during this call,
and SDL_PutAudioStreamData simply queues unconverted data for later. This
is different than SDL2, where that work was done while inputting new data
to the stream and requesting the output just copied the converted data.

\param stream the stream the audio is being requested from.
\param buf a buffer to fill with audio data.
\param len the maximum number of bytes to fill.
\returns the number of bytes read from the stream or -1 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread, but if the
              stream has a callback set, the caller might need to manage
              extra locking.

\since This function is available since SDL 3.2.0.

\sa SDL_ClearAudioStream
\sa SDL_GetAudioStreamAvailable
\sa SDL_PutAudioStreamData
```

<a id="sym-1899663"></a>

## SDL_GetAudioStreamAvailable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1628 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetAudioStreamAvailable(SDL_AudioStream * stream)
```

Комментарий исходника

```
Get the number of converted/resampled bytes available.

The stream may be buffering data behind the scenes until it has enough to
resample correctly, so this number might be lower than what you expect, or
even be zero. Add more data or flush the stream if you need the data now.

If the stream has so much data that it would overflow an int, the return
value is clamped to a maximum value, but no queued data is lost; if there
are gigabytes of data queued, the app might need to read some of it with
SDL_GetAudioStreamData before this function's return value is no longer
clamped.

\param stream the audio stream to query.
\returns the number of converted/resampled bytes available or -1 on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioStreamData
\sa SDL_PutAudioStreamData
```

<a id="sym-1899664"></a>

## SDL_GetAudioStreamQueued

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1667 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetAudioStreamQueued(SDL_AudioStream * stream)
```

Комментарий исходника

```
Get the number of bytes currently queued.

This is the number of bytes put into a stream as input, not the number that
can be retrieved as output. Because of several details, it's not possible
to calculate one number directly from the other. If you need to know how
much usable data can be retrieved right now, you should use
SDL_GetAudioStreamAvailable() and not this function.

Note that audio streams can change their input format at any time, even if
there is still data queued in a different format, so the returned byte
count will not necessarily match the number of _sample frames_ available.
Users of this API should be aware of format changes they make when feeding
a stream and plan accordingly.

Queued data is not converted until it is consumed by
SDL_GetAudioStreamData, so this value should be representative of the exact
data that was put into the stream.

If the stream has so much data that it would overflow an int, the return
value is clamped to a maximum value, but no queued data is lost; if there
are gigabytes of data queued, the app might need to read some of it with
SDL_GetAudioStreamData before this function's return value is no longer
clamped.

\param stream the audio stream to query.
\returns the number of bytes queued or -1 on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PutAudioStreamData
\sa SDL_ClearAudioStream
```

<a id="sym-1899665"></a>

## SDL_FlushAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1688 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_FlushAudioStream(SDL_AudioStream * stream)
```

Комментарий исходника

```
Tell the stream that you're done sending data, and anything being buffered
should be converted/resampled and made available immediately.

It is legal to add more data to a stream after flushing, but there may be
audio gaps in the output. Generally this is intended to signal the end of
input, so the complete output becomes available.

\param stream the audio stream to flush.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PutAudioStreamData
```

<a id="sym-1899666"></a>

## SDL_ClearAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1709 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ClearAudioStream(SDL_AudioStream * stream)
```

Комментарий исходника

```
Clear any pending data in the stream.

This drops any queued data, so there will be nothing to read from the
stream until more is added.

\param stream the audio stream to clear.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioStreamAvailable
\sa SDL_GetAudioStreamData
\sa SDL_GetAudioStreamQueued
\sa SDL_PutAudioStreamData
```

<a id="sym-1899667"></a>

## SDL_PauseAudioStreamDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1733 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PauseAudioStreamDevice(SDL_AudioStream * stream)
```

Комментарий исходника

```
Use this function to pause audio playback on the audio device associated
with an audio stream.

This function pauses audio processing for a given device. Any bound audio
streams will not progress, and no audio will be generated. Pausing one
device does not prevent other unpaused devices from running.

Pausing a device can be useful to halt all audio without unbinding all the
audio streams. This might be useful while a game is paused, or a level is
loading, etc.

\param stream the audio stream associated with the audio device to pause.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ResumeAudioStreamDevice
```

<a id="sym-1899668"></a>

## SDL_ResumeAudioStreamDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1756 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ResumeAudioStreamDevice(SDL_AudioStream * stream)
```

Комментарий исходника

```
Use this function to unpause audio playback on the audio device associated
with an audio stream.

This function unpauses audio processing for a given device that has
previously been paused. Once unpaused, any bound audio streams will begin
to progress again, and audio can be generated.

SDL_OpenAudioDeviceStream opens audio devices in a paused state, so this
function call is required for audio playback to begin on such devices.

\param stream the audio stream associated with the audio device to resume.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PauseAudioStreamDevice
```

<a id="sym-1899669"></a>

## SDL_AudioStreamDevicePaused

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1775 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_AudioStreamDevicePaused(SDL_AudioStream * stream)
```

Комментарий исходника

```
Use this function to query if an audio device associated with a stream is
paused.

Unlike in SDL2, audio devices start in an _unpaused_ state, since an app
has to bind a stream before any audio will flow.

\param stream the audio stream associated with the audio device to query.
\returns true if device is valid and paused, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PauseAudioStreamDevice
\sa SDL_ResumeAudioStreamDevice
```

<a id="sym-1899670"></a>

## SDL_LockAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1804 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_LockAudioStream(SDL_AudioStream * stream)
```

Комментарий исходника

```
Lock an audio stream for serialized access.

Each SDL_AudioStream has an internal mutex it uses to protect its data
structures from threading conflicts. This function allows an app to lock
that mutex, which could be useful if registering callbacks on this stream.

One does not need to lock a stream to use in it most cases, as the stream
manages this lock internally. However, this lock is held during callbacks,
which may run from arbitrary threads at any time, so if an app needs to
protect shared data during those callbacks, locking the stream guarantees
that the callback is not running while the lock is held.

As this is just a wrapper over SDL_LockMutex for an internal lock; it has
all the same attributes (recursive locks are allowed, etc).

\param stream the audio stream to lock.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_UnlockAudioStream
```

<a id="sym-1899671"></a>

## SDL_UnlockAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1823 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_UnlockAudioStream(SDL_AudioStream * stream)
```

Комментарий исходника

```
Unlock an audio stream for serialized access.

This unlocks an audio stream after a call to SDL_LockAudioStream.

\param stream the audio stream to unlock.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety You should only call this from the same thread that
              previously called SDL_LockAudioStream.

\since This function is available since SDL 3.2.0.

\sa SDL_LockAudioStream
```

<a id="sym-1899672"></a>

## SDL_SetAudioStreamGetCallback

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1911 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamGetCallback(SDL_AudioStream * stream,SDL_AudioStreamCallback callback,void * userdata)
```

Комментарий исходника

```
Set a callback that runs when data is requested from an audio stream.

This callback is called _before_ data is obtained from the stream, giving
the callback the chance to add more on-demand.

The callback can (optionally) call SDL_PutAudioStreamData() to add more
audio to the stream during this call; if needed, the request that triggered
this callback will obtain the new data immediately.

The callback's `additional_amount` argument is roughly how many bytes of
_unconverted_ data (in the stream's input format) is needed by the caller,
although this may overestimate a little for safety. This takes into account
how much is already in the stream and only asks for any extra necessary to
resolve the request, which means the callback may be asked for zero bytes,
and a different amount on each call.

The callback is not required to supply exact amounts; it is allowed to
supply too much or too little or none at all. The caller will get what's
available, up to the amount they requested, regardless of this callback's
outcome.

Clearing or flushing an audio stream does not call this callback.

This function obtains the stream's lock, which means any existing callback
(get or put) in progress will finish running before setting the new
callback.

Setting a NULL function turns off the callback.

\param stream the audio stream to set the new callback on.
\param callback the new callback function to call when data is requested
                from the stream.
\param userdata an opaque pointer provided to the callback for its own
                personal use.
\returns true on success or false on failure; call SDL_GetError() for more
         information. This only fails if `stream` is NULL.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamPutCallback
```

<a id="sym-1899673"></a>

## SDL_SetAudioStreamPutCallback

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1960 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioStreamPutCallback(SDL_AudioStream * stream,SDL_AudioStreamCallback callback,void * userdata)
```

Комментарий исходника

```
Set a callback that runs when data is added to an audio stream.

This callback is called _after_ the data is added to the stream, giving the
callback the chance to obtain it immediately.

The callback can (optionally) call SDL_GetAudioStreamData() to obtain audio
from the stream during this call.

The callback's `additional_amount` argument is how many bytes of
_converted_ data (in the stream's output format) was provided by the
caller, although this may underestimate a little for safety. This value
might be less than what is currently available in the stream, if data was
already there, and might be less than the caller provided if the stream
needs to keep a buffer to aid in resampling. Which means the callback may
be provided with zero bytes, and a different amount on each call.

The callback may call SDL_GetAudioStreamAvailable to see the total amount
currently available to read from the stream, instead of the total provided
by the current call.

The callback is not required to obtain all data. It is allowed to read less
or none at all. Anything not read now simply remains in the stream for
later access.

Clearing or flushing an audio stream does not call this callback.

This function obtains the stream's lock, which means any existing callback
(get or put) in progress will finish running before setting the new
callback.

Setting a NULL function turns off the callback.

\param stream the audio stream to set the new callback on.
\param callback the new callback function to call when data is added to the
                stream.
\param userdata an opaque pointer provided to the callback for its own
                personal use.
\returns true on success or false on failure; call SDL_GetError() for more
         information. This only fails if `stream` is NULL.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAudioStreamGetCallback
```

<a id="sym-1899674"></a>

## SDL_DestroyAudioStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 1982 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyAudioStream(SDL_AudioStream * stream)
```

Комментарий исходника

```
Free an audio stream.

This will release all allocated data, including any audio that is still
queued. You do not need to manually clear the stream first.

If this stream was bound to an audio device, it is unbound during this
call. If this stream was created with SDL_OpenAudioDeviceStream, the audio
device that was opened alongside this stream's creation will be closed,
too.

\param stream the audio stream to destroy.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateAudioStream
```

<a id="sym-1899675"></a>

## SDL_OpenAudioDeviceStream

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2045 · prototype

```
SDL_DECLSPEC SDL_AudioStream * SDLCALL SDL_OpenAudioDeviceStream(SDL_AudioDeviceID devid,const SDL_AudioSpec * spec,SDL_AudioStreamCallback callback,void * userdata)
```

Комментарий исходника

```
Convenience function for straightforward audio init for the common case.

If all your app intends to do is provide a single source of PCM audio, this
function allows you to do all your audio setup in a single call.

This is also intended to be a clean means to migrate apps from SDL2.

This function will open an audio device, create a stream and bind it.
Unlike other methods of setup, the audio device will be closed when this
stream is destroyed, so the app can treat the returned SDL_AudioStream as
the only object needed to manage audio playback.

Also unlike other functions, the audio device begins paused. This is to map
more closely to SDL2-style behavior, since there is no extra step here to
bind a stream to begin audio flowing. The audio device should be resumed
with SDL_ResumeAudioStreamDevice().

This function works with both playback and recording devices.

The `spec` parameter represents the app's side of the audio stream. That
is, for recording audio, this will be the output format, and for playing
audio, this will be the input format. If spec is NULL, the system will
choose the format, and the app can use SDL_GetAudioStreamFormat() to obtain
this information later.

If you don't care about opening a specific audio device, you can (and
probably _should_), use SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK for playback and
SDL_AUDIO_DEVICE_DEFAULT_RECORDING for recording.

One can optionally provide a callback function; if NULL, the app is
expected to queue audio data for playback (or unqueue audio data if
capturing). Otherwise, the callback will begin to fire once the device is
unpaused.

Destroying the returned stream with SDL_DestroyAudioStream will also close
the audio device associated with this stream.

\param devid an audio device to open, or SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK
             or SDL_AUDIO_DEVICE_DEFAULT_RECORDING.
\param spec the audio stream's data format. Can be NULL.
\param callback a callback where the app will provide new data for
                playback, or receive new data for recording. Can be NULL,
                in which case the app will need to call
                SDL_PutAudioStreamData or SDL_GetAudioStreamData as
                necessary.
\param userdata app-controlled pointer passed to callback. Can be NULL.
                Ignored if callback is NULL.
\returns an audio stream on success, ready to use, or NULL on failure; call
         SDL_GetError() for more information. When done with this stream,
         call SDL_DestroyAudioStream to free resources and close the
         device.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAudioStreamDevice
\sa SDL_ResumeAudioStreamDevice
```

<a id="sym-1899676"></a>

## SDL_SetAudioPostmixCallback

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2136 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAudioPostmixCallback(SDL_AudioDeviceID devid,SDL_AudioPostmixCallback callback,void * userdata)
```

Комментарий исходника

```
Set a callback that fires when data is about to be fed to an audio device.

This is useful for accessing the final mix, perhaps for writing a
visualizer or applying a final effect to the audio data before playback.

The buffer is the final mix of all bound audio streams on an opened device;
this callback will fire regularly for any device that is both opened and
unpaused. If there is no new data to mix, either because no streams are
bound to the device or all the streams are empty, this callback will still
fire with the entire buffer set to silence.

This callback is allowed to make changes to the data; the contents of the
buffer after this call is what is ultimately passed along to the hardware.

The callback is always provided the data in float format (values from -1.0f
to 1.0f), but the number of channels or sample rate may be different than
the format the app requested when opening the device; SDL might have had to
manage a conversion behind the scenes, or the playback might have jumped to
new physical hardware when a system default changed, etc. These details may
change between calls. Accordingly, the size of the buffer might change
between calls as well.

This callback can run at any time, and from any thread; if you need to
serialize access to your app's data, you should provide and use a mutex or
other synchronization device.

All of this to say: there are specific needs this callback can fulfill, but
it is not the simplest interface. Apps should generally provide audio in
their preferred format through an SDL_AudioStream and let SDL handle the
difference.

This function is extremely time-sensitive; the callback should do the least
amount of work possible and return as quickly as it can. The longer the
callback runs, the higher the risk of audio dropouts or other problems.

This function will block until the audio device is in between iterations,
so any existing callback that might be running will finish before this
function sets the new callback and returns.

Setting a NULL callback function disables any previously-set callback.

\param devid the ID of an opened audio device.
\param callback a callback function to be called. Can be NULL.
\param userdata app-controlled pointer passed to callback. Can be NULL.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899677"></a>

## SDL_LoadWAV_IO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2217 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_LoadWAV_IO(SDL_IOStream * src,bool closeio,SDL_AudioSpec * spec,Uint8 ** audio_buf,Uint32 * audio_len)
```

Комментарий исходника

````
Load the audio data of a WAVE file into memory.

Loading a WAVE file requires `src`, `spec`, `audio_buf` and `audio_len` to
be valid pointers. The entire data portion of the file is then loaded into
memory and decoded if necessary.

Supported formats are RIFF WAVE files with the formats PCM (8, 16, 24, and
32 bits), IEEE Float (32 bits), Microsoft ADPCM and IMA ADPCM (4 bits), and
A-law and mu-law (8 bits). Other formats are currently unsupported and
cause an error.

If this function succeeds, the return value is zero and the pointer to the
audio data allocated by the function is written to `audio_buf` and its
length in bytes to `audio_len`. The SDL_AudioSpec members `freq`,
`channels`, and `format` are set to the values of the audio data in the
buffer.

It's necessary to use SDL_free() to free the audio data returned in
`audio_buf` when it is no longer used.

Because of the underspecification of the .WAV format, there are many
problematic files in the wild that cause issues with strict decoders. To
provide compatibility with these files, this decoder is lenient in regards
to the truncation of the file, the fact chunk, and the size of the RIFF
chunk. The hints `SDL_HINT_WAVE_RIFF_CHUNK_SIZE`,
`SDL_HINT_WAVE_TRUNCATION`, and `SDL_HINT_WAVE_FACT_CHUNK` can be used to
tune the behavior of the loading process.

Any file that is invalid (due to truncation, corruption, or wrong values in
the headers), too big, or unsupported causes an error. Additionally, any
critical I/O error from the data source will terminate the loading process
with an error. The function returns NULL on error and in all cases (with
the exception of `src` being NULL), an appropriate error message will be
set.

It is required that the data source supports seeking.

Example:

```c
SDL_LoadWAV_IO(SDL_IOFromFile("sample.wav", "rb"), true, &spec, &buf, &len);
```

Note that the SDL_LoadWAV function does this same thing for you, but in a
less messy way:

```c
SDL_LoadWAV("sample.wav", &spec, &buf, &len);
```

\param src the data source for the WAVE data.
\param closeio if true, calls SDL_CloseIO() on `src` before returning, even
               in the case of an error.
\param spec a pointer to an SDL_AudioSpec that will be set to the WAVE
            data's format details on successful return.
\param audio_buf a pointer filled with the audio data, allocated by the
                 function.
\param audio_len a pointer filled with the length of the audio data buffer
                 in bytes.
\returns true on success. `audio_buf` will be filled with a pointer to an
         allocated buffer containing the audio data, and `audio_len` is
         filled with the length of that audio buffer in bytes.

         This function returns false if the .WAV file cannot be opened,
         uses an unknown data format, or is corrupt; call SDL_GetError()
         for more information.

         When the application is done with the data returned in
         `audio_buf`, it should call SDL_free() to dispose of it.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_free
\sa SDL_LoadWAV
````

<a id="sym-1899678"></a>

## SDL_LoadWAV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2253 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_LoadWAV(const char * path,SDL_AudioSpec * spec,Uint8 ** audio_buf,Uint32 * audio_len)
```

Комментарий исходника

````
Loads a WAV from a file path.

This is a convenience function that is effectively the same as:

```c
SDL_LoadWAV_IO(SDL_IOFromFile(path, "rb"), true, spec, audio_buf, audio_len);
```

\param path the file path of the WAV file to open.
\param spec a pointer to an SDL_AudioSpec that will be set to the WAVE
            data's format details on successful return.
\param audio_buf a pointer filled with the audio data, allocated by the
                 function.
\param audio_len a pointer filled with the length of the audio data buffer
                 in bytes.
\returns true on success. `audio_buf` will be filled with a pointer to an
         allocated buffer containing the audio data, and `audio_len` is
         filled with the length of that audio buffer in bytes.

         This function returns false if the .WAV file cannot be opened,
         uses an unknown data format, or is corrupt; call SDL_GetError()
         for more information.

         When the application is done with the data returned in
         `audio_buf`, it should call SDL_free() to dispose of it.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_free
\sa SDL_LoadWAV_IO
````

<a id="sym-1899679"></a>

## SDL_MixAudio

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2289 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_MixAudio(Uint8 * dst,const Uint8 * src,SDL_AudioFormat format,Uint32 len,float volume)
```

Комментарий исходника

```
Mix audio data in a specified format.

This takes an audio buffer `src` of `len` bytes of `format` data and mixes
it into `dst`, performing addition, volume adjustment, and overflow
clipping. The buffer pointed to by `dst` must also be `len` bytes of
`format` data.

This is provided for convenience -- you can mix your own audio data.

Do not use this function for mixing together more than two streams of
sample data. The output from repeated application of this function may be
distorted by clipping, because there is no accumulator with greater range
than the input (not to mention this being an inefficient way of doing it).

It is a common misconception that this function is required to write audio
data to an output stream in an audio callback. While you can do that,
SDL_MixAudio() is really only needed when you're mixing a single audio
stream with a volume adjustment.

\param dst the destination for the mixed audio.
\param src the source audio buffer to be mixed.
\param format the SDL_AudioFormat structure representing the desired audio
              format.
\param len the length of the audio buffer in bytes.
\param volume ranges from 0.0 - 1.0, and should be set to 1.0 for full
              audio volume.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899680"></a>

## SDL_ConvertAudioSamples

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2319 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ConvertAudioSamples(const SDL_AudioSpec * src_spec,const Uint8 * src_data,int src_len,const SDL_AudioSpec * dst_spec,Uint8 ** dst_data,int * dst_len)
```

Комментарий исходника

```
Convert some audio data of one format to another format.

Please note that this function is for convenience, but should not be used
to resample audio in blocks, as it will introduce audio artifacts on the
boundaries. You should only use this function if you are converting audio
data in its entirety in one call. If you want to convert audio in smaller
chunks, use an SDL_AudioStream, which is designed for this situation.

Internally, this function creates and destroys an SDL_AudioStream on each
use, so it's also less efficient than using one directly, if you need to
convert multiple times.

\param src_spec the format details of the input audio.
\param src_data the audio data to be converted.
\param src_len the len of src_data.
\param dst_spec the format details of the output audio.
\param dst_data will be filled with a pointer to converted audio data,
                which should be freed with SDL_free(). On error, it will be
                NULL.
\param dst_len will be filled with the len of dst_data.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899681"></a>

## SDL_GetAudioFormatName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2332 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetAudioFormatName(SDL_AudioFormat format)
```

Комментарий исходника

```
Get the human readable name of an audio format.

\param format the audio format to query.
\returns the human readable name of the specified audio format or
         "SDL_AUDIO_UNKNOWN" if the format isn't recognized.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899682"></a>

## SDL_GetSilenceValueForFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_audio.h, строка 2348 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetSilenceValueForFormat(SDL_AudioFormat format)
```

Комментарий исходника

```
Get the appropriate memset value for silencing an audio format.

The value returned by this function can be used as the second argument to
memset (or SDL_memset) to set an audio buffer in a specific format to
silence.

\param format the audio data format to query.
\returns a byte value that can be passed to memset.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899683"></a>

## _SDL_bsr_watcom

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_bits.h, строка 40 · prototype

```
int _SDL_bsr_watcom(Uint32)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 79](symbols-1900.md#sym-1899684)

<a id="sym-1899684"></a>

## SDL_MostSignificantBitIndex32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_bits.h, строка 65 · function

```
SDL_FORCE_INLINE int SDL_MostSignificantBitIndex32(Uint32 x)
```

AST · строки 65–112

```
67 Ветка препроцессора — #if defined(__GNUC__) && (__GNUC__ >= 4 || (__GNUC__ == 3 && __GNUC_MINOR__ >= 4))
71   Если (x == 0)
72     Возвращает -1
74   Возвращает 31 - __builtin_clz(x)
75   Ветка препроцессора — #elif defined(__WATCOMC__) && defined(__386__)
76     Если (x == 0)
77       Возвращает -1
79     Возвращает _SDL_bsr_watcom(x)
80     Ветка препроцессора — #elif defined(_MSC_VER) && _MSC_VER >= 1400
81       Объявляет — unsigned long index;
82       Если (_BitScanReverse(&index, x))
83         Возвращает (int)index
85       Возвращает -1
86       Ветка препроцессора — #else
91         Объявляет — const Uint32 b[] = {0x2, 0xC, 0xF0, 0xFF00, 0xFFFF0000};
92         Объявляет — const int S[] = {1, 2, 4, 8, 16};
94         Объявляет — int msbIndex = 0;
95         Объявляет — int i;
97         Если (x == 0)
98           Возвращает -1
101         Цикл — for (i = 4; i >= 0; i--)
103           Если (x & b[i])
105             Обновляет x операцией >>= с S[i]
106             Обновляет msbIndex операцией |= с S[i]
110         Возвращает msbIndex
```

<a id="sym-1899685"></a>

## SDL_HasExactlyOneBitSet32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_bits.h, строка 132 · function

```
SDL_FORCE_INLINE bool SDL_HasExactlyOneBitSet32(Uint32 x)
```

AST · строки 132–138

```
134 Если (x && !(x & (x - 1)))
135   Возвращает true
137 Возвращает false
```

<a id="sym-1899686"></a>

## SDL_ComposeCustomBlendMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_blendmode.h, строка 189 · prototype

```
SDL_DECLSPEC SDL_BlendMode SDLCALL SDL_ComposeCustomBlendMode(SDL_BlendFactor srcColorFactor,SDL_BlendFactor dstColorFactor,SDL_BlendOperation colorOperation,SDL_BlendFactor srcAlphaFactor,SDL_BlendFactor dstAlphaFactor,SDL_BlendOperation alphaOperation)
```

Комментарий исходника

````
Compose a custom blend mode for renderers.

The functions SDL_SetRenderDrawBlendMode and SDL_SetTextureBlendMode accept
the SDL_BlendMode returned by this function if the renderer supports it.

A blend mode controls how the pixels from a drawing operation (source) get
combined with the pixels from the render target (destination). First, the
components of the source and destination pixels get multiplied with their
blend factors. Then, the blend operation takes the two products and
calculates the result that will get stored in the render target.

Expressed in pseudocode, it would look like this:

```c
dstRGB = colorOperation(srcRGB * srcColorFactor, dstRGB * dstColorFactor);
dstA = alphaOperation(srcA * srcAlphaFactor, dstA * dstAlphaFactor);
```

Where the functions `colorOperation(src, dst)` and `alphaOperation(src,
dst)` can return one of the following:

- `src + dst`
- `src - dst`
- `dst - src`
- `min(src, dst)`
- `max(src, dst)`

The red, green, and blue components are always multiplied with the first,
second, and third components of the SDL_BlendFactor, respectively. The
fourth component is not used.

The alpha component is always multiplied with the fourth component of the
SDL_BlendFactor. The other components are not used in the alpha
calculation.

Support for these blend modes varies for each renderer. To check if a
specific SDL_BlendMode is supported, create a renderer and pass it to
either SDL_SetRenderDrawBlendMode or SDL_SetTextureBlendMode. They will
return with an error if the blend mode is not supported.

This list describes the support of custom blend modes for each renderer.
All renderers support the four blend modes listed in the SDL_BlendMode
enumeration.

- **direct3d**: Supports all operations with all factors. However, some
  factors produce unexpected results with `SDL_BLENDOPERATION_MINIMUM` and
  `SDL_BLENDOPERATION_MAXIMUM`.
- **direct3d11**: Same as Direct3D 9.
- **opengl**: Supports the `SDL_BLENDOPERATION_ADD` operation with all
  factors. OpenGL versions 1.1, 1.2, and 1.3 do not work correctly here.
- **opengles2**: Supports the `SDL_BLENDOPERATION_ADD`,
  `SDL_BLENDOPERATION_SUBTRACT`, `SDL_BLENDOPERATION_REV_SUBTRACT`
  operations with all factors.
- **psp**: No custom blend mode support.
- **software**: No custom blend mode support.

Some renderers do not provide an alpha component for the default render
target. The `SDL_BLENDFACTOR_DST_ALPHA` and
`SDL_BLENDFACTOR_ONE_MINUS_DST_ALPHA` factors do not have an effect in this
case.

\param srcColorFactor the SDL_BlendFactor applied to the red, green, and
                      blue components of the source pixels.
\param dstColorFactor the SDL_BlendFactor applied to the red, green, and
                      blue components of the destination pixels.
\param colorOperation the SDL_BlendOperation used to combine the red,
                      green, and blue components of the source and
                      destination pixels.
\param srcAlphaFactor the SDL_BlendFactor applied to the alpha component of
                      the source pixels.
\param dstAlphaFactor the SDL_BlendFactor applied to the alpha component of
                      the destination pixels.
\param alphaOperation the SDL_BlendOperation used to combine the alpha
                      component of the source and destination pixels.
\returns an SDL_BlendMode that represents the chosen factors and
         operations.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetRenderDrawBlendMode
\sa SDL_GetRenderDrawBlendMode
\sa SDL_SetTextureBlendMode
\sa SDL_GetTextureBlendMode
````

<a id="sym-1899687"></a>

## SDL_GetNumCameraDrivers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 175 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumCameraDrivers(void)
```

Комментарий исходника

```
Use this function to get the number of built-in camera drivers.

This function returns a hardcoded number. This never returns a negative
value; if there are no drivers compiled into this build of SDL, this
function returns zero. The presence of a driver in this list does not mean
it will function, it just means SDL is capable of interacting with that
interface. For example, a build of SDL might have v4l2 support, but if
there's no kernel support available, SDL's v4l2 driver would fail if used.

By default, SDL tries all drivers, in its preferred order, until one is
found to be usable.

\returns the number of built-in camera drivers.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetCameraDriver
```

<a id="sym-1899688"></a>

## SDL_GetCameraDriver

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 199 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetCameraDriver(int index)
```

Комментарий исходника

```
Use this function to get the name of a built in camera driver.

The list of camera drivers is given in the order that they are normally
initialized by default; the drivers that seem more reasonable to choose
first (as far as the SDL developers believe) are earlier in the list.

The names of drivers are all simple, low-ASCII identifiers, like "v4l2",
"coremedia" or "android". These never have Unicode characters, and are not
meant to be proper names.

\param index the index of the camera driver; the value ranges from 0 to
             SDL_GetNumCameraDrivers() - 1.
\returns the name of the camera driver at the requested index, or NULL if
         an invalid index was specified.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumCameraDrivers
```

<a id="sym-1899689"></a>

## SDL_GetCurrentCameraDriver

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 215 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetCurrentCameraDriver(void)
```

Комментарий исходника

```
Get the name of the current camera driver.

The names of drivers are all simple, low-ASCII identifiers, like "v4l2",
"coremedia" or "android". These never have Unicode characters, and are not
meant to be proper names.

\returns the name of the current camera driver or NULL if no driver has
         been initialized.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899690"></a>

## SDL_GetCameras

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 232 · prototype

```
SDL_DECLSPEC SDL_CameraID * SDLCALL SDL_GetCameras(int * count)
```

Комментарий исходника

```
Get a list of currently connected camera devices.

\param count a pointer filled in with the number of cameras returned, may
             be NULL.
\returns a 0 terminated array of camera instance IDs or NULL on failure;
         call SDL_GetError() for more information. This should be freed
         with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenCamera
```

<a id="sym-1899691"></a>

## SDL_GetCameraSupportedFormats

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 271 · prototype

```
SDL_DECLSPEC SDL_CameraSpec ** SDLCALL SDL_GetCameraSupportedFormats(SDL_CameraID instance_id,int * count)
```

Комментарий исходника

```
Get the list of native formats/sizes a camera supports.

This returns a list of all formats and frame sizes that a specific camera
can offer. This is useful if your app can accept a variety of image formats
and sizes and so want to find the optimal spec that doesn't require
conversion.

This function isn't strictly required; if you call SDL_OpenCamera with a
NULL spec, SDL will choose a native format for you, and if you instead
specify a desired format, it will transparently convert to the requested
format on your behalf.

If `count` is not NULL, it will be filled with the number of elements in
the returned array.

Note that it's legal for a camera to supply an empty list. This is what
will happen on Emscripten builds, since that platform won't tell _anything_
about available cameras until you've opened one, and won't even tell if
there _is_ a camera until the user has given you permission to check
through a scary warning popup.

\param instance_id the camera device instance ID.
\param count a pointer filled in with the number of elements in the list,
             may be NULL.
\returns a NULL terminated array of pointers to SDL_CameraSpec or NULL on
         failure; call SDL_GetError() for more information. This is a
         single allocation that should be freed with SDL_free() when it is
         no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetCameras
\sa SDL_OpenCamera
```

<a id="sym-1899692"></a>

## SDL_GetCameraName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 286 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetCameraName(SDL_CameraID instance_id)
```

Комментарий исходника

```
Get the human-readable device name for a camera.

\param instance_id the camera device instance ID.
\returns a human-readable device name or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetCameras
```

<a id="sym-1899693"></a>

## SDL_GetCameraPosition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 305 · prototype

```
SDL_DECLSPEC SDL_CameraPosition SDLCALL SDL_GetCameraPosition(SDL_CameraID instance_id)
```

Комментарий исходника

```
Get the position of the camera in relation to the system.

Most platforms will report UNKNOWN, but mobile devices, like phones, can
often make a distinction between cameras on the front of the device (that
points towards the user, for taking "selfies") and cameras on the back (for
filming in the direction the user is facing).

\param instance_id the camera device instance ID.
\returns the position of the camera on the system hardware.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetCameras
```

<a id="sym-1899694"></a>

## SDL_OpenCamera

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 352 · prototype

```
SDL_DECLSPEC SDL_Camera * SDLCALL SDL_OpenCamera(SDL_CameraID instance_id,const SDL_CameraSpec * spec)
```

Комментарий исходника

```
Open a video recording device (a "camera").

You can open the device with any reasonable spec, and if the hardware can't
directly support it, it will convert data seamlessly to the requested
format. This might incur overhead, including scaling of image data.

If you would rather accept whatever format the device offers, you can pass
a NULL spec here and it will choose one for you (and you can use
SDL_Surface's conversion/scaling functions directly if necessary).

You can call SDL_GetCameraFormat() to get the actual data format if passing
a NULL spec here. You can see the exact specs a device can support without
conversion with SDL_GetCameraSupportedFormats().

SDL will not attempt to emulate framerate; it will try to set the hardware
to the rate closest to the requested speed, but it won't attempt to limit
or duplicate frames artificially; call SDL_GetCameraFormat() to see the
actual framerate of the opened the device, and check your timestamps if
this is crucial to your app!

Note that the camera is not usable until the user approves its use! On some
platforms, the operating system will prompt the user to permit access to
the camera, and they can choose Yes or No at that point. Until they do, the
camera will not be usable. The app should either wait for an
SDL_EVENT_CAMERA_DEVICE_APPROVED (or SDL_EVENT_CAMERA_DEVICE_DENIED) event,
or poll SDL_GetCameraPermissionState() occasionally until it returns
non-zero. On platforms that don't require explicit user approval (and
perhaps in places where the user previously permitted access), the approval
event might come immediately, but it might come seconds, minutes, or hours
later!

\param instance_id the camera device instance ID.
\param spec the desired format for data the device will provide. Can be
            NULL.
\returns an SDL_Camera object or NULL on failure; call SDL_GetError() for
         more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetCameras
\sa SDL_GetCameraFormat
```

<a id="sym-1899695"></a>

## SDL_GetCameraPermissionState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 387 · prototype

```
SDL_DECLSPEC SDL_CameraPermissionState SDLCALL SDL_GetCameraPermissionState(SDL_Camera * camera)
```

Комментарий исходника

```
Query if camera access has been approved by the user.

Cameras will not function between when the device is opened by the app and
when the user permits access to the hardware. On some platforms, this
presents as a popup dialog where the user has to explicitly approve access;
on others the approval might be implicit and not alert the user at all.

This function can be used to check the status of that approval. It will
return SDL_CAMERA_PERMISSION_STATE_PENDING if waiting for user response,
SDL_CAMERA_PERMISSION_STATE_APPROVED if the camera is approved for use, and
SDL_CAMERA_PERMISSION_STATE_DENIED if the user denied access.

Instead of polling with this function, you can wait for a
SDL_EVENT_CAMERA_DEVICE_APPROVED (or SDL_EVENT_CAMERA_DEVICE_DENIED) event
in the standard SDL event loop, which is guaranteed to be sent once when
permission to use the camera is decided.

If a camera is declined, there's nothing to be done but call
SDL_CloseCamera() to dispose of it.

\param camera the opened camera device to query.
\returns an SDL_CameraPermissionState value indicating if access is
         granted, or `SDL_CAMERA_PERMISSION_STATE_PENDING` if the decision
         is still pending.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenCamera
\sa SDL_CloseCamera
```

<a id="sym-1899696"></a>

## SDL_GetCameraID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 402 · prototype

```
SDL_DECLSPEC SDL_CameraID SDLCALL SDL_GetCameraID(SDL_Camera * camera)
```

Комментарий исходника

```
Get the instance ID of an opened camera.

\param camera an SDL_Camera to query.
\returns the instance ID of the specified camera on success or 0 on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenCamera
```

<a id="sym-1899697"></a>

## SDL_GetCameraProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 415 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_GetCameraProperties(SDL_Camera * camera)
```

Комментарий исходника

```
Get the properties associated with an opened camera.

\param camera the SDL_Camera obtained from SDL_OpenCamera().
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899698"></a>

## SDL_GetCameraFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 441 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetCameraFormat(SDL_Camera * camera,SDL_CameraSpec * spec)
```

Комментарий исходника

```
Get the spec that a camera is using when generating images.

Note that this might not be the native format of the hardware, as SDL might
be converting to this format behind the scenes.

If the system is waiting for the user to approve access to the camera, as
some platforms require, this will return false, but this isn't necessarily
a fatal error; you should either wait for an
SDL_EVENT_CAMERA_DEVICE_APPROVED (or SDL_EVENT_CAMERA_DEVICE_DENIED) event,
or poll SDL_GetCameraPermissionState() occasionally until it returns
non-zero.

\param camera opened camera device.
\param spec the SDL_CameraSpec to be initialized by this function.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenCamera
```

<a id="sym-1899699"></a>

## SDL_AcquireCameraFrame

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 484 · prototype

```
SDL_DECLSPEC SDL_Surface * SDLCALL SDL_AcquireCameraFrame(SDL_Camera * camera,Uint64 * timestampNS)
```

Комментарий исходника

```
Acquire a frame.

The frame is a memory pointer to the image data, whose size and format are
given by the spec requested when opening the device.

This is a non blocking API. If there is a frame available, a non-NULL
surface is returned, and timestampNS will be filled with a non-zero value.

Note that an error case can also return NULL, but a NULL by itself is
normal and just signifies that a new frame is not yet available. Note that
even if a camera device fails outright (a USB camera is unplugged while in
use, etc), SDL will send an event separately to notify the app, but
continue to provide blank frames at ongoing intervals until
SDL_CloseCamera() is called, so real failure here is almost always an out
of memory condition.

After use, the frame should be released with SDL_ReleaseCameraFrame(). If
you don't do this, the system may stop providing more video!

Do not call SDL_DestroySurface() on the returned surface! It must be given
back to the camera subsystem with SDL_ReleaseCameraFrame!

If the system is waiting for the user to approve access to the camera, as
some platforms require, this will return NULL (no frames available); you
should either wait for an SDL_EVENT_CAMERA_DEVICE_APPROVED (or
SDL_EVENT_CAMERA_DEVICE_DENIED) event, or poll
SDL_GetCameraPermissionState() occasionally until it returns non-zero.

\param camera opened camera device.
\param timestampNS a pointer filled in with the frame's timestamp, or 0 on
                   error. Can be NULL.
\returns a new frame of video on success, NULL if none is currently
         available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ReleaseCameraFrame
```

<a id="sym-1899700"></a>

## SDL_ReleaseCameraFrame

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 512 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseCameraFrame(SDL_Camera * camera,SDL_Surface * frame)
```

Комментарий исходника

```
Release a frame of video acquired from a camera.

Let the back-end re-use the internal buffer for camera.

This function _must_ be called only on surface objects returned by
SDL_AcquireCameraFrame(). This function should be called as quickly as
possible after acquisition, as SDL keeps a small FIFO queue of surfaces for
video frames; if surfaces aren't released in a timely manner, SDL may drop
upcoming video frames from the camera.

If the app needs to keep the surface for a significant time, they should
make a copy of it and release the original.

The app should not use the surface again after calling this function;
assume the surface is freed and the pointer is invalid.

\param camera opened camera device.
\param frame the video frame surface to release.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AcquireCameraFrame
```

<a id="sym-1899701"></a>

## SDL_CloseCamera

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_camera.h, строка 527 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CloseCamera(SDL_Camera * camera)
```

Комментарий исходника

```
Use this function to shut down camera processing and close the camera
device.

\param camera opened camera device.

\threadsafety It is safe to call this function from any thread, but no
              thread may reference `device` once this function is called.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenCamera
```

<a id="sym-1899702"></a>

## SDL_SetClipboardText

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 104 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetClipboardText(const char * text)
```

Комментарий исходника

```
Put UTF-8 text into the clipboard.

\param text the text to store in the clipboard.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetClipboardText
\sa SDL_HasClipboardText
```

<a id="sym-1899703"></a>

## SDL_GetClipboardText

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 123 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetClipboardText(void)
```

Комментарий исходника

```
Get UTF-8 text from the clipboard.

This function returns an empty string if there is not enough memory left
for a copy of the clipboard's content.

\returns the clipboard text on success or an empty string on failure; call
         SDL_GetError() for more information. This should be freed with
         SDL_free() when it is no longer needed.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasClipboardText
\sa SDL_SetClipboardText
```

<a id="sym-1899704"></a>

## SDL_HasClipboardText

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 137 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasClipboardText(void)
```

Комментарий исходника

```
Query whether the clipboard exists and contains a non-empty text string.

\returns true if the clipboard has text, or false if it does not.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetClipboardText
\sa SDL_SetClipboardText
```

<a id="sym-1899705"></a>

## SDL_SetPrimarySelectionText

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 153 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetPrimarySelectionText(const char * text)
```

Комментарий исходника

```
Put UTF-8 text into the primary selection.

\param text the text to store in the primary selection.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetPrimarySelectionText
\sa SDL_HasPrimarySelectionText
```

<a id="sym-1899706"></a>

## SDL_GetPrimarySelectionText

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 172 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetPrimarySelectionText(void)
```

Комментарий исходника

```
Get UTF-8 text from the primary selection.

This function returns an empty string if there is not enough memory left
for a copy of the primary selection's content.

\returns the primary selection text on success or an empty string on
         failure; call SDL_GetError() for more information. This should be
         freed with SDL_free() when it is no longer needed.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasPrimarySelectionText
\sa SDL_SetPrimarySelectionText
```

<a id="sym-1899707"></a>

## SDL_HasPrimarySelectionText

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 187 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasPrimarySelectionText(void)
```

Комментарий исходника

```
Query whether the primary selection exists and contains a non-empty text
string.

\returns true if the primary selection has text, or false if it does not.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetPrimarySelectionText
\sa SDL_SetPrimarySelectionText
```

<a id="sym-1899708"></a>

## SDL_SetClipboardData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 255 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetClipboardData(SDL_ClipboardDataCallback callback,SDL_ClipboardCleanupCallback cleanup,void * userdata,const char ** mime_types,size_t num_mime_types)
```

Комментарий исходника

```
Offer clipboard data to the OS.

Tell the operating system that the application is offering clipboard data
for each of the provided mime-types. Once another application requests the
data the callback function will be called, allowing it to generate and
respond with the data for the requested mime-type.

The size of text data does not include any terminator, and the text does
not need to be null-terminated (e.g., you can directly copy a portion of a
document).

\param callback a function pointer to the function that provides the
                clipboard data.
\param cleanup a function pointer to the function that cleans up the
               clipboard data.
\param userdata an opaque pointer that will be forwarded to the callbacks.
\param mime_types a list of mime-types that are being offered. SDL copies
                  the given list.
\param num_mime_types the number of mime-types in the mime_types list.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ClearClipboardData
\sa SDL_GetClipboardData
\sa SDL_HasClipboardData
```

<a id="sym-1899709"></a>

## SDL_ClearClipboardData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 269 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ClearClipboardData(void)
```

Комментарий исходника

```
Clear the clipboard data.

\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetClipboardData
```

<a id="sym-1899710"></a>

## SDL_GetClipboardData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 290 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_GetClipboardData(const char * mime_type,size_t * size)
```

Комментарий исходника

```
Get the data from the clipboard for a given mime type.

The size of text data does not include the terminator, but the text is
guaranteed to be null-terminated.

\param mime_type the mime type to read from the clipboard.
\param size a pointer filled in with the length of the returned data.
\returns the retrieved data buffer or NULL on failure; call SDL_GetError()
         for more information. This should be freed with SDL_free() when it
         is no longer needed.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasClipboardData
\sa SDL_SetClipboardData
```

<a id="sym-1899711"></a>

## SDL_HasClipboardData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 306 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasClipboardData(const char * mime_type)
```

Комментарий исходника

```
Query whether there is data in the clipboard for the provided mime type.

\param mime_type the mime type to check for data.
\returns true if data exists in the clipboard for the provided mime type,
         false if it does not.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetClipboardData
\sa SDL_GetClipboardData
```

<a id="sym-1899712"></a>

## SDL_GetClipboardMimeTypes

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_clipboard.h, строка 323 · prototype

```
SDL_DECLSPEC char ** SDLCALL SDL_GetClipboardMimeTypes(size_t * num_mime_types)
```

Комментарий исходника

```
Retrieve the list of mime types available in the clipboard.

\param num_mime_types a pointer filled with the number of mime types, may
                      be NULL.
\returns a null-terminated array of strings with mime types, or NULL on
         failure; call SDL_GetError() for more information. This should be
         freed with SDL_free() when it is no longer needed.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetClipboardData
```

<a id="sym-1899713"></a>

## SDL_GetNumLogicalCPUCores

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 73 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumLogicalCPUCores(void)
```

Комментарий исходника

```
Get the number of logical CPU cores available.

\returns the total number of logical CPU cores. On CPUs that include
         technologies such as hyperthreading, the number of logical cores
         may be more than the number of physical cores.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899714"></a>

## SDL_GetCPUCacheLineSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 87 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetCPUCacheLineSize(void)
```

Комментарий исходника

```
Determine the L1 cache line size of the CPU.

This is useful for determining multi-threaded structure padding or SIMD
prefetch sizes.

\returns the L1 cache line size of the CPU, in bytes.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899715"></a>

## SDL_HasAltiVec

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 101 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasAltiVec(void)
```

Комментарий исходника

```
Determine whether the CPU has AltiVec features.

This always returns false on CPUs that aren't using PowerPC instruction
sets.

\returns true if the CPU has AltiVec features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899716"></a>

## SDL_HasMMX

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 114 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasMMX(void)
```

Комментарий исходника

```
Determine whether the CPU has MMX features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has MMX features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899717"></a>

## SDL_HasSSE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 132 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasSSE(void)
```

Комментарий исходника

```
Determine whether the CPU has SSE features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has SSE features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasSSE2
\sa SDL_HasSSE3
\sa SDL_HasSSE41
\sa SDL_HasSSE42
```

<a id="sym-1899718"></a>

## SDL_HasSSE2

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 150 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasSSE2(void)
```

Комментарий исходника

```
Determine whether the CPU has SSE2 features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has SSE2 features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasSSE
\sa SDL_HasSSE3
\sa SDL_HasSSE41
\sa SDL_HasSSE42
```

<a id="sym-1899719"></a>

## SDL_HasSSE3

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 168 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasSSE3(void)
```

Комментарий исходника

```
Determine whether the CPU has SSE3 features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has SSE3 features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasSSE
\sa SDL_HasSSE2
\sa SDL_HasSSE41
\sa SDL_HasSSE42
```

<a id="sym-1899720"></a>

## SDL_HasSSE41

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 186 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasSSE41(void)
```

Комментарий исходника

```
Determine whether the CPU has SSE4.1 features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has SSE4.1 features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasSSE
\sa SDL_HasSSE2
\sa SDL_HasSSE3
\sa SDL_HasSSE42
```

<a id="sym-1899721"></a>

## SDL_HasSSE42

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 204 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasSSE42(void)
```

Комментарий исходника

```
Determine whether the CPU has SSE4.2 features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has SSE4.2 features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasSSE
\sa SDL_HasSSE2
\sa SDL_HasSSE3
\sa SDL_HasSSE41
```

<a id="sym-1899722"></a>

## SDL_HasAVX

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 220 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasAVX(void)
```

Комментарий исходника

```
Determine whether the CPU has AVX features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has AVX features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasAVX2
\sa SDL_HasAVX512F
```

<a id="sym-1899723"></a>

## SDL_HasAVX2

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 236 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasAVX2(void)
```

Комментарий исходника

```
Determine whether the CPU has AVX2 features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has AVX2 features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasAVX
\sa SDL_HasAVX512F
```

<a id="sym-1899724"></a>

## SDL_HasAVX512F

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 252 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasAVX512F(void)
```

Комментарий исходника

```
Determine whether the CPU has AVX-512F (foundation) features.

This always returns false on CPUs that aren't using Intel instruction sets.

\returns true if the CPU has AVX-512F features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasAVX
\sa SDL_HasAVX2
```

<a id="sym-1899725"></a>

## SDL_HasARMSIMD

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 269 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasARMSIMD(void)
```

Комментарий исходника

```
Determine whether the CPU has ARM SIMD (ARMv6) features.

This is different from ARM NEON, which is a different instruction set.

This always returns false on CPUs that aren't using ARM instruction sets.

\returns true if the CPU has ARM SIMD features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasNEON
```

<a id="sym-1899726"></a>

## SDL_HasNEON

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 282 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasNEON(void)
```

Комментарий исходника

```
Determine whether the CPU has NEON (ARM SIMD) features.

This always returns false on CPUs that aren't using ARM instruction sets.

\returns true if the CPU has ARM NEON features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899727"></a>

## SDL_HasLSX

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 296 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasLSX(void)
```

Комментарий исходника

```
Determine whether the CPU has LSX (LOONGARCH SIMD) features.

This always returns false on CPUs that aren't using LOONGARCH instruction
sets.

\returns true if the CPU has LOONGARCH LSX features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899728"></a>

## SDL_HasLASX

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 310 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasLASX(void)
```

Комментарий исходника

```
Determine whether the CPU has LASX (LOONGARCH SIMD) features.

This always returns false on CPUs that aren't using LOONGARCH instruction
sets.

\returns true if the CPU has LOONGARCH LASX features or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899729"></a>

## SDL_GetSystemRAM

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 321 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetSystemRAM(void)
```

Комментарий исходника

```
Get the amount of RAM configured in the system.

\returns the amount of RAM configured in the system in MiB.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899730"></a>

## SDL_GetSIMDAlignment

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 345 · prototype

```
SDL_DECLSPEC size_t SDLCALL SDL_GetSIMDAlignment(void)
```

Комментарий исходника

```
Report the alignment this system needs for SIMD allocations.

This will return the minimum number of bytes to which a pointer must be
aligned to be compatible with SIMD instructions on the current machine. For
example, if the machine supports SSE only, it will return 16, but if it
supports AVX-512F, it'll return 64 (etc). This only reports values for
instruction sets SDL knows about, so if your SDL build doesn't have
SDL_HasAVX512F(), then it might return 16 for the SSE support it sees and
not 64 for the AVX-512 instructions that exist but SDL doesn't know about.
Plan accordingly.

\returns the alignment in bytes needed for available, known SIMD
         instructions.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_aligned_alloc
\sa SDL_aligned_free
```

<a id="sym-1899731"></a>

## SDL_GetSystemPageSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_cpuinfo.h, строка 366 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetSystemPageSize(void)
```

Комментарий исходника

```
Report the size of a page of memory.

Different platforms might have different memory page sizes. In current
times, 4 kilobytes is not unusual, but newer systems are moving to larger
page sizes, and esoteric platforms might have any unexpected size.

Note that this function can return 0, which means SDL can't determine the
page size on this platform. It will _not_ set an error string to be
retrieved with SDL_GetError() in this case! In this case, defaulting to
4096 is often a reasonable option.

\returns the size of a single page of memory, in bytes, or 0 if SDL can't
         determine this information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.4.0.
```

<a id="sym-1899732"></a>

## SDL_ShowOpenFileDialog

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_dialog.h, строка 166 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ShowOpenFileDialog(SDL_DialogFileCallback callback,void * userdata,SDL_Window * window,const SDL_DialogFileFilter * filters,int nfilters,const char * default_location,bool allow_many)
```

Комментарий исходника

```
Displays a dialog that lets the user select a file on their filesystem.

This is an asynchronous function; it will return immediately, and the
result will be passed to the callback.

The callback will be invoked with a null-terminated list of files the user
chose. The list will be empty if the user canceled the dialog, and it will
be NULL if an error occurred.

Note that the callback may be called from a different thread than the one
the function was invoked on.

Depending on the platform, the user may be allowed to input paths that
don't yet exist.

On Linux, dialogs may require XDG Portals, which requires DBus, which
requires an event-handling loop. Apps that do not use SDL to handle events
should add a call to SDL_PumpEvents in their main loop.

\param callback a function pointer to be invoked when the user selects a
                file and accepts, or cancels the dialog, or an error
                occurs.
\param userdata an optional pointer to pass extra data to the callback when
                it will be invoked.
\param window the window that the dialog should be modal for, may be NULL.
              Not all platforms support this option.
\param filters a list of filters, may be NULL. See the
               [`SDL_DialogFileFilter`](SDL_DialogFileFilter#code-examples)
               documentation for examples]. Not all platforms support this
               option, and platforms that do support it may allow the user
               to ignore the filters. If non-NULL, it must remain valid at
               least until the callback is invoked.
\param nfilters the number of filters. Ignored if filters is NULL.
\param default_location the default folder or file to start the dialog at,
                        may be NULL. Not all platforms support this option.
\param allow_many if non-zero, the user will be allowed to select multiple
                  entries. Not all platforms support this option.

\threadsafety This function should be called only from the main thread. The
              callback may be invoked from the same thread or from a
              different one, depending on the OS's constraints.

\since This function is available since SDL 3.2.0.

\sa SDL_DialogFileCallback
\sa SDL_DialogFileFilter
\sa SDL_ShowSaveFileDialog
\sa SDL_ShowOpenFolderDialog
\sa SDL_ShowFileDialogWithProperties
```

<a id="sym-1899733"></a>

## SDL_ShowSaveFileDialog

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_dialog.h, строка 215 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ShowSaveFileDialog(SDL_DialogFileCallback callback,void * userdata,SDL_Window * window,const SDL_DialogFileFilter * filters,int nfilters,const char * default_location)
```

Комментарий исходника

```
Displays a dialog that lets the user choose a new or existing file on their
filesystem.

This is an asynchronous function; it will return immediately, and the
result will be passed to the callback.

The callback will be invoked with a null-terminated list of files the user
chose. The list will be empty if the user canceled the dialog, and it will
be NULL if an error occurred.

Note that the callback may be called from a different thread than the one
the function was invoked on.

The chosen file may or may not already exist.

On Linux, dialogs may require XDG Portals, which requires DBus, which
requires an event-handling loop. Apps that do not use SDL to handle events
should add a call to SDL_PumpEvents in their main loop.

\param callback a function pointer to be invoked when the user selects a
                file and accepts, or cancels the dialog, or an error
                occurs.
\param userdata an optional pointer to pass extra data to the callback when
                it will be invoked.
\param window the window that the dialog should be modal for, may be NULL.
              Not all platforms support this option.
\param filters a list of filters, may be NULL. Not all platforms support
               this option, and platforms that do support it may allow the
               user to ignore the filters. If non-NULL, it must remain
               valid at least until the callback is invoked.
\param nfilters the number of filters. Ignored if filters is NULL.
\param default_location the default folder or file to start the dialog at,
                        may be NULL. Not all platforms support this option.

\threadsafety This function should be called only from the main thread. The
              callback may be invoked from the same thread or from a
              different one, depending on the OS's constraints.

\since This function is available since SDL 3.2.0.

\sa SDL_DialogFileCallback
\sa SDL_DialogFileFilter
\sa SDL_ShowOpenFileDialog
\sa SDL_ShowOpenFolderDialog
\sa SDL_ShowFileDialogWithProperties
```

<a id="sym-1899734"></a>

## SDL_ShowOpenFolderDialog

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_dialog.h, строка 260 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ShowOpenFolderDialog(SDL_DialogFileCallback callback,void * userdata,SDL_Window * window,const char * default_location,bool allow_many)
```

Комментарий исходника

```
Displays a dialog that lets the user select a folder on their filesystem.

This is an asynchronous function; it will return immediately, and the
result will be passed to the callback.

The callback will be invoked with a null-terminated list of files the user
chose. The list will be empty if the user canceled the dialog, and it will
be NULL if an error occurred.

Note that the callback may be called from a different thread than the one
the function was invoked on.

Depending on the platform, the user may be allowed to input paths that
don't yet exist.

On Linux, dialogs may require XDG Portals, which requires DBus, which
requires an event-handling loop. Apps that do not use SDL to handle events
should add a call to SDL_PumpEvents in their main loop.

\param callback a function pointer to be invoked when the user selects a
                file and accepts, or cancels the dialog, or an error
                occurs.
\param userdata an optional pointer to pass extra data to the callback when
                it will be invoked.
\param window the window that the dialog should be modal for, may be NULL.
              Not all platforms support this option.
\param default_location the default folder or file to start the dialog at,
                        may be NULL. Not all platforms support this option.
\param allow_many if non-zero, the user will be allowed to select multiple
                  entries. Not all platforms support this option.

\threadsafety This function should be called only from the main thread. The
              callback may be invoked from the same thread or from a
              different one, depending on the OS's constraints.

\since This function is available since SDL 3.2.0.

\sa SDL_DialogFileCallback
\sa SDL_ShowOpenFileDialog
\sa SDL_ShowSaveFileDialog
\sa SDL_ShowFileDialogWithProperties
```

<a id="sym-1899735"></a>

## SDL_ShowFileDialogWithProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_dialog.h, строка 326 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ShowFileDialogWithProperties(SDL_FileDialogType type,SDL_DialogFileCallback callback,void * userdata,SDL_PropertiesID props)
```

Комментарий исходника

```
Create and launch a file dialog with the specified properties.

These are the supported properties:

- `SDL_PROP_FILE_DIALOG_FILTERS_POINTER`: a pointer to a list of
  SDL_DialogFileFilter structs, which will be used as filters for
  file-based selections. Ignored if the dialog is an "Open Folder" dialog.
  If non-NULL, the array of filters must remain valid at least until the
  callback is invoked.
- `SDL_PROP_FILE_DIALOG_NFILTERS_NUMBER`: the number of filters in the
  array of filters, if it exists.
- `SDL_PROP_FILE_DIALOG_WINDOW_POINTER`: the window that the dialog should
  be modal for.
- `SDL_PROP_FILE_DIALOG_LOCATION_STRING`: the default folder or file to
  start the dialog at.
- `SDL_PROP_FILE_DIALOG_MANY_BOOLEAN`: true to allow the user to select
  more than one entry.
- `SDL_PROP_FILE_DIALOG_TITLE_STRING`: the title for the dialog.
- `SDL_PROP_FILE_DIALOG_ACCEPT_STRING`: the label that the accept button
  should have.
- `SDL_PROP_FILE_DIALOG_CANCEL_STRING`: the label that the cancel button
  should have.

Note that each platform may or may not support any of the properties.

\param type the type of file dialog.
\param callback a function pointer to be invoked when the user selects a
                file and accepts, or cancels the dialog, or an error
                occurs.
\param userdata an optional pointer to pass extra data to the callback when
                it will be invoked.
\param props the properties to use.

\threadsafety This function should be called only from the main thread. The
              callback may be invoked from the same thread or from a
              different one, depending on the OS's constraints.

\since This function is available since SDL 3.2.0.

\sa SDL_FileDialogType
\sa SDL_DialogFileCallback
\sa SDL_DialogFileFilter
\sa SDL_ShowOpenFileDialog
\sa SDL_ShowSaveFileDialog
\sa SDL_ShowOpenFolderDialog
```

<a id="sym-1899736"></a>

## eglChooseConfig

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 657 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglChooseConfig(EGLDisplay dpy,const EGLint * attrib_list,EGLConfig * configs,EGLint config_size,EGLint * num_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899737"></a>

## eglCopyBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 658 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCopyBuffers(EGLDisplay dpy,EGLSurface surface,EGLNativePixmapType target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899738"></a>

## eglCreateContext

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 659 · prototype

```
EGLAPI EGLContext EGLAPIENTRY eglCreateContext(EGLDisplay dpy,EGLConfig config,EGLContext share_context,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899739"></a>

## eglCreatePbufferSurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 660 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePbufferSurface(EGLDisplay dpy,EGLConfig config,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899740"></a>

## eglCreatePixmapSurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 661 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePixmapSurface(EGLDisplay dpy,EGLConfig config,EGLNativePixmapType pixmap,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899741"></a>

## eglCreateWindowSurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 662 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreateWindowSurface(EGLDisplay dpy,EGLConfig config,EGLNativeWindowType win,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899742"></a>

## eglDestroyContext

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 663 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroyContext(EGLDisplay dpy,EGLContext ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899743"></a>

## eglDestroySurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 664 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroySurface(EGLDisplay dpy,EGLSurface surface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899744"></a>

## eglGetConfigAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 665 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetConfigAttrib(EGLDisplay dpy,EGLConfig config,EGLint attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899745"></a>

## eglGetConfigs

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 666 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetConfigs(EGLDisplay dpy,EGLConfig * configs,EGLint config_size,EGLint * num_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899746"></a>

## eglGetCurrentDisplay

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 667 · prototype

```
EGLAPI EGLDisplay EGLAPIENTRY eglGetCurrentDisplay(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899747"></a>

## eglGetCurrentSurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 668 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglGetCurrentSurface(EGLint readdraw)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899748"></a>

## eglGetDisplay

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 669 · prototype

```
EGLAPI EGLDisplay EGLAPIENTRY eglGetDisplay(EGLNativeDisplayType display_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899749"></a>

## eglGetError

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 670 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglGetError(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899750"></a>

## eglGetProcAddress

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 671 · prototype

```
EGLAPI __eglMustCastToProperFunctionPointerType EGLAPIENTRY eglGetProcAddress(const char * procname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899751"></a>

## eglInitialize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 672 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglInitialize(EGLDisplay dpy,EGLint * major,EGLint * minor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899752"></a>

## eglMakeCurrent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 673 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglMakeCurrent(EGLDisplay dpy,EGLSurface draw,EGLSurface read,EGLContext ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899753"></a>

## eglQueryContext

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 674 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryContext(EGLDisplay dpy,EGLContext ctx,EGLint attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899754"></a>

## eglQueryString

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 675 · prototype

```
EGLAPI const char * EGLAPIENTRY eglQueryString(EGLDisplay dpy,EGLint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899755"></a>

## eglQuerySurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 676 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQuerySurface(EGLDisplay dpy,EGLSurface surface,EGLint attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899756"></a>

## eglSwapBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 677 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSwapBuffers(EGLDisplay dpy,EGLSurface surface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899757"></a>

## eglTerminate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 678 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglTerminate(EGLDisplay dpy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899758"></a>

## eglWaitGL

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 679 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglWaitGL(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899759"></a>

## eglWaitNative

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 680 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglWaitNative(EGLint engine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899760"></a>

## eglBindTexImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 705 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglBindTexImage(EGLDisplay dpy,EGLSurface surface,EGLint buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899761"></a>

## eglReleaseTexImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 706 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglReleaseTexImage(EGLDisplay dpy,EGLSurface surface,EGLint buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899762"></a>

## eglSurfaceAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 707 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSurfaceAttrib(EGLDisplay dpy,EGLSurface surface,EGLint attribute,EGLint value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899763"></a>

## eglSwapInterval

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 708 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSwapInterval(EGLDisplay dpy,EGLint interval)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899764"></a>

## eglBindAPI

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 751 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglBindAPI(EGLenum api)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899765"></a>

## eglQueryAPI

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 752 · prototype

```
EGLAPI EGLenum EGLAPIENTRY eglQueryAPI(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899766"></a>

## eglCreatePbufferFromClientBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 753 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePbufferFromClientBuffer(EGLDisplay dpy,EGLenum buftype,EGLClientBuffer buffer,EGLConfig config,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899767"></a>

## eglReleaseThread

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 754 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglReleaseThread(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899768"></a>

## eglWaitClient

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 755 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglWaitClient(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899769"></a>

## eglGetCurrentContext

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 787 · prototype

```
EGLAPI EGLContext EGLAPIENTRY eglGetCurrentContext(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899770"></a>

## eglCreateSync

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 851 · prototype

```
EGLAPI EGLSync EGLAPIENTRY eglCreateSync(EGLDisplay dpy,EGLenum type,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899771"></a>

## eglDestroySync

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 852 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroySync(EGLDisplay dpy,EGLSync sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899772"></a>

## eglClientWaitSync

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 853 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglClientWaitSync(EGLDisplay dpy,EGLSync sync,EGLint flags,EGLTime timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899773"></a>

## eglGetSyncAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 854 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetSyncAttrib(EGLDisplay dpy,EGLSync sync,EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899774"></a>

## eglCreateImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 855 · prototype

```
EGLAPI EGLImage EGLAPIENTRY eglCreateImage(EGLDisplay dpy,EGLContext ctx,EGLenum target,EGLClientBuffer buffer,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899775"></a>

## eglDestroyImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 856 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroyImage(EGLDisplay dpy,EGLImage image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899776"></a>

## eglGetPlatformDisplay

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 857 · prototype

```
EGLAPI EGLDisplay EGLAPIENTRY eglGetPlatformDisplay(EGLenum platform,void * native_display,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899777"></a>

## eglCreatePlatformWindowSurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 858 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePlatformWindowSurface(EGLDisplay dpy,EGLConfig config,void * native_window,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899778"></a>

## eglCreatePlatformPixmapSurface

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 859 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePlatformPixmapSurface(EGLDisplay dpy,EGLConfig config,void * native_pixmap,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899779"></a>

## eglWaitSync

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 860 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglWaitSync(EGLDisplay dpy,EGLSync sync,EGLint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899780"></a>

## eglCreateSync64KHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 916 · prototype

```
EGLAPI EGLSyncKHR EGLAPIENTRY eglCreateSync64KHR(EGLDisplay dpy,EGLenum type,const EGLAttribKHR * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899781"></a>

## eglDebugMessageControlKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 981 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglDebugMessageControlKHR(EGLDEBUGPROCKHR callback,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899782"></a>

## eglQueryDebugKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 982 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDebugKHR(EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899783"></a>

## eglLabelObjectKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 983 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglLabelObjectKHR(EGLDisplay display,EGLenum objectType,EGLObjectKHR object,EGLLabelKHR label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899784"></a>

## eglQueryDisplayAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 992 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDisplayAttribKHR(EGLDisplay dpy,EGLint name,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899785"></a>

## eglCreateSyncKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1008 · prototype

```
EGLAPI EGLSyncKHR EGLAPIENTRY eglCreateSyncKHR(EGLDisplay dpy,EGLenum type,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899786"></a>

## eglDestroySyncKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1009 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroySyncKHR(EGLDisplay dpy,EGLSyncKHR sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899787"></a>

## eglClientWaitSyncKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1010 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglClientWaitSyncKHR(EGLDisplay dpy,EGLSyncKHR sync,EGLint flags,EGLTimeKHR timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899788"></a>

## eglGetSyncAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1011 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetSyncAttribKHR(EGLDisplay dpy,EGLSyncKHR sync,EGLint attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899789"></a>

## eglCreateImageKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1062 · prototype

```
EGLAPI EGLImageKHR EGLAPIENTRY eglCreateImageKHR(EGLDisplay dpy,EGLContext ctx,EGLenum target,EGLClientBuffer buffer,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899790"></a>

## eglDestroyImageKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1063 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroyImageKHR(EGLDisplay dpy,EGLImageKHR image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899791"></a>

## eglLockSurfaceKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1102 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglLockSurfaceKHR(EGLDisplay dpy,EGLSurface surface,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899792"></a>

## eglUnlockSurfaceKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1103 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglUnlockSurfaceKHR(EGLDisplay dpy,EGLSurface surface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899793"></a>

## eglQuerySurface64KHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1116 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQuerySurface64KHR(EGLDisplay dpy,EGLSurface surface,EGLint attribute,EGLAttribKHR * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899794"></a>

## eglSetDamageRegionKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1135 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSetDamageRegionKHR(EGLDisplay dpy,EGLSurface surface,EGLint * rects,EGLint n_rects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899795"></a>

## eglSignalSyncKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1175 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSignalSyncKHR(EGLDisplay dpy,EGLSyncKHR sync,EGLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899796"></a>

## eglCreateStreamKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1204 · prototype

```
EGLAPI EGLStreamKHR EGLAPIENTRY eglCreateStreamKHR(EGLDisplay dpy,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899797"></a>

## eglDestroyStreamKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1205 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroyStreamKHR(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899798"></a>

## eglStreamAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1206 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamAttribKHR(EGLDisplay dpy,EGLStreamKHR stream,EGLenum attribute,EGLint value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899799"></a>

## eglQueryStreamKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1207 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryStreamKHR(EGLDisplay dpy,EGLStreamKHR stream,EGLenum attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899800"></a>

## eglQueryStreamu64KHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1208 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryStreamu64KHR(EGLDisplay dpy,EGLStreamKHR stream,EGLenum attribute,EGLuint64KHR * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899801"></a>

## eglCreateStreamAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1222 · prototype

```
EGLAPI EGLStreamKHR EGLAPIENTRY eglCreateStreamAttribKHR(EGLDisplay dpy,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899802"></a>

## eglSetStreamAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1223 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSetStreamAttribKHR(EGLDisplay dpy,EGLStreamKHR stream,EGLenum attribute,EGLAttrib value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899803"></a>

## eglQueryStreamAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1224 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryStreamAttribKHR(EGLDisplay dpy,EGLStreamKHR stream,EGLenum attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899804"></a>

## eglStreamConsumerAcquireAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1225 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerAcquireAttribKHR(EGLDisplay dpy,EGLStreamKHR stream,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899805"></a>

## eglStreamConsumerReleaseAttribKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1226 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerReleaseAttribKHR(EGLDisplay dpy,EGLStreamKHR stream,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899806"></a>

## eglStreamConsumerGLTextureExternalKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1239 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerGLTextureExternalKHR(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899807"></a>

## eglStreamConsumerAcquireKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1240 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerAcquireKHR(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899808"></a>

## eglStreamConsumerReleaseKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1241 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerReleaseKHR(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899809"></a>

## eglGetStreamFileDescriptorKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1254 · prototype

```
EGLAPI EGLNativeFileDescriptorKHR EGLAPIENTRY eglGetStreamFileDescriptorKHR(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899810"></a>

## eglCreateStreamFromFileDescriptorKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1255 · prototype

```
EGLAPI EGLStreamKHR EGLAPIENTRY eglCreateStreamFromFileDescriptorKHR(EGLDisplay dpy,EGLNativeFileDescriptorKHR file_descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899811"></a>

## eglQueryStreamTimeKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1269 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryStreamTimeKHR(EGLDisplay dpy,EGLStreamKHR stream,EGLenum attribute,EGLTimeKHR * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899812"></a>

## eglCreateStreamProducerSurfaceKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1286 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreateStreamProducerSurfaceKHR(EGLDisplay dpy,EGLConfig config,EGLStreamKHR stream,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899813"></a>

## eglSwapBuffersWithDamageKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1299 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSwapBuffersWithDamageKHR(EGLDisplay dpy,EGLSurface surface,const EGLint * rects,EGLint n_rects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899814"></a>

## eglWaitSyncKHR

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1312 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglWaitSyncKHR(EGLDisplay dpy,EGLSyncKHR sync,EGLint flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899815"></a>

## eglSetBlobCacheFuncsANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1327 · prototype

```
EGLAPI void EGLAPIENTRY eglSetBlobCacheFuncsANDROID(EGLDisplay dpy,EGLSetBlobFuncANDROID set,EGLGetBlobFuncANDROID get)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899816"></a>

## eglCreateNativeClientBufferANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1339 · prototype

```
EGLAPI EGLClientBuffer EGLAPIENTRY eglCreateNativeClientBufferANDROID(const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899817"></a>

## eglGetCompositorTimingSupportedANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1377 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetCompositorTimingSupportedANDROID(EGLDisplay dpy,EGLSurface surface,EGLint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899818"></a>

## eglGetCompositorTimingANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1378 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetCompositorTimingANDROID(EGLDisplay dpy,EGLSurface surface,EGLint numTimestamps,const EGLint * names,EGLnsecsANDROID * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899819"></a>

## eglGetNextFrameIdANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1379 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetNextFrameIdANDROID(EGLDisplay dpy,EGLSurface surface,EGLuint64KHR * frameId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899820"></a>

## eglGetFrameTimestampSupportedANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1380 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetFrameTimestampSupportedANDROID(EGLDisplay dpy,EGLSurface surface,EGLint timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899821"></a>

## eglGetFrameTimestampsANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1381 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetFrameTimestampsANDROID(EGLDisplay dpy,EGLSurface surface,EGLuint64KHR frameId,EGLint numTimestamps,const EGLint * timestamps,EGLnsecsANDROID * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899822"></a>

## eglGetNativeClientBufferANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1390 · prototype

```
EGLAPI EGLClientBuffer EGLAPIENTRY eglGetNativeClientBufferANDROID(const struct AHardwareBuffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899823"></a>

## eglDupNativeFenceFDANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1407 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglDupNativeFenceFDANDROID(EGLDisplay dpy,EGLSyncKHR sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899824"></a>

## eglPresentationTimeANDROID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1415 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglPresentationTimeANDROID(EGLDisplay dpy,EGLSurface surface,EGLnsecsANDROID time)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899825"></a>

## eglQuerySurfacePointerANGLE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1439 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQuerySurfacePointerANGLE(EGLDisplay dpy,EGLSurface surface,EGLint attribute,void ** value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899826"></a>

## eglGetMscRateANGLE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1451 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetMscRateANGLE(EGLDisplay dpy,EGLSurface surface,EGLint * numerator,EGLint * denominator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899827"></a>

## eglClientSignalSyncEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1496 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglClientSignalSyncEXT(EGLDisplay dpy,EGLSync sync,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899828"></a>

## eglCompositorSetContextListEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1514 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorSetContextListEXT(const EGLint * external_ref_ids,EGLint num_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899829"></a>

## eglCompositorSetContextAttributesEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1515 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorSetContextAttributesEXT(EGLint external_ref_id,const EGLint * context_attributes,EGLint num_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899830"></a>

## eglCompositorSetWindowListEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1516 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorSetWindowListEXT(EGLint external_ref_id,const EGLint * external_win_ids,EGLint num_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899831"></a>

## eglCompositorSetWindowAttributesEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1517 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorSetWindowAttributesEXT(EGLint external_win_id,const EGLint * window_attributes,EGLint num_entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899832"></a>

## eglCompositorBindTexWindowEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1518 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorBindTexWindowEXT(EGLint external_win_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899833"></a>

## eglCompositorSetSizeEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1519 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorSetSizeEXT(EGLint external_win_id,EGLint width,EGLint height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899834"></a>

## eglCompositorSwapPolicyEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1520 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglCompositorSwapPolicyEXT(EGLint external_win_id,EGLint policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899835"></a>

## eglQueryDeviceAttribEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1548 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDeviceAttribEXT(EGLDeviceEXT device,EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899836"></a>

## eglQueryDeviceStringEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1549 · prototype

```
EGLAPI const char * EGLAPIENTRY eglQueryDeviceStringEXT(EGLDeviceEXT device,EGLint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899837"></a>

## eglQueryDevicesEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1550 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDevicesEXT(EGLint max_devices,EGLDeviceEXT * devices,EGLint * num_devices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899838"></a>

## eglQueryDisplayAttribEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1551 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDisplayAttribEXT(EGLDisplay dpy,EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899839"></a>

## eglQueryDeviceBinaryEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1583 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDeviceBinaryEXT(EGLDeviceEXT device,EGLint name,EGLint max_size,void * value,EGLint * size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899840"></a>

## eglQueryDmaBufFormatsEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1677 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDmaBufFormatsEXT(EGLDisplay dpy,EGLint max_formats,EGLint * formats,EGLint * num_formats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899841"></a>

## eglQueryDmaBufModifiersEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1678 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDmaBufModifiersEXT(EGLDisplay dpy,EGLint format,EGLint max_modifiers,EGLuint64KHR * modifiers,EGLBoolean * external_only,EGLint * num_modifiers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899842"></a>

## eglGetOutputLayersEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1717 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetOutputLayersEXT(EGLDisplay dpy,const EGLAttrib * attrib_list,EGLOutputLayerEXT * layers,EGLint max_layers,EGLint * num_layers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899843"></a>

## eglGetOutputPortsEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1718 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetOutputPortsEXT(EGLDisplay dpy,const EGLAttrib * attrib_list,EGLOutputPortEXT * ports,EGLint max_ports,EGLint * num_ports)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899844"></a>

## eglOutputLayerAttribEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1719 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglOutputLayerAttribEXT(EGLDisplay dpy,EGLOutputLayerEXT layer,EGLint attribute,EGLAttrib value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899845"></a>

## eglQueryOutputLayerAttribEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1720 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryOutputLayerAttribEXT(EGLDisplay dpy,EGLOutputLayerEXT layer,EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899846"></a>

## eglQueryOutputLayerStringEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1721 · prototype

```
EGLAPI const char * EGLAPIENTRY eglQueryOutputLayerStringEXT(EGLDisplay dpy,EGLOutputLayerEXT layer,EGLint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899847"></a>

## eglOutputPortAttribEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1722 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglOutputPortAttribEXT(EGLDisplay dpy,EGLOutputPortEXT port,EGLint attribute,EGLAttrib value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899848"></a>

## eglQueryOutputPortAttribEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1723 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryOutputPortAttribEXT(EGLDisplay dpy,EGLOutputPortEXT port,EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899849"></a>

## eglQueryOutputPortStringEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1724 · prototype

```
EGLAPI const char * EGLAPIENTRY eglQueryOutputPortStringEXT(EGLDisplay dpy,EGLOutputPortEXT port,EGLint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899850"></a>

## eglGetPlatformDisplayEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1754 · prototype

```
EGLAPI EGLDisplay EGLAPIENTRY eglGetPlatformDisplayEXT(EGLenum platform,void * native_display,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899851"></a>

## eglCreatePlatformWindowSurfaceEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1755 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePlatformWindowSurfaceEXT(EGLDisplay dpy,EGLConfig config,void * native_window,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899852"></a>

## eglCreatePlatformPixmapSurfaceEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1756 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePlatformPixmapSurfaceEXT(EGLDisplay dpy,EGLConfig config,void * native_pixmap,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899853"></a>

## eglStreamConsumerOutputEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1800 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerOutputEXT(EGLDisplay dpy,EGLStreamKHR stream,EGLOutputLayerEXT layer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899854"></a>

## eglQuerySupportedCompressionRatesEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1846 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQuerySupportedCompressionRatesEXT(EGLDisplay dpy,EGLConfig config,const EGLAttrib * attrib_list,EGLint * rates,EGLint rate_size,EGLint * num_rates)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899855"></a>

## eglSwapBuffersWithDamageEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1854 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSwapBuffersWithDamageEXT(EGLDisplay dpy,EGLSurface surface,const EGLint * rects,EGLint n_rects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899856"></a>

## eglUnsignalSyncEXT

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1862 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglUnsignalSyncEXT(EGLDisplay dpy,EGLSync sync,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899857"></a>

## eglCreatePixmapSurfaceHI

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1906 · prototype

```
EGLAPI EGLSurface EGLAPIENTRY eglCreatePixmapSurfaceHI(EGLDisplay dpy,EGLConfig config,struct EGLClientPixmapHI * pixmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899858"></a>

## eglCreateDRMImageMESA

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1945 · prototype

```
EGLAPI EGLImageKHR EGLAPIENTRY eglCreateDRMImageMESA(EGLDisplay dpy,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899859"></a>

## eglExportDRMImageMESA

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1946 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglExportDRMImageMESA(EGLDisplay dpy,EGLImageKHR image,EGLint * name,EGLint * handle,EGLint * stride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899860"></a>

## eglExportDMABUFImageQueryMESA

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1955 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglExportDMABUFImageQueryMESA(EGLDisplay dpy,EGLImageKHR image,int * fourcc,int * num_planes,EGLuint64KHR * modifiers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899861"></a>

## eglExportDMABUFImageMESA

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1956 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglExportDMABUFImageMESA(EGLDisplay dpy,EGLImageKHR image,int * fds,EGLint * strides,EGLint * offsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899862"></a>

## eglGetDisplayDriverConfig

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1975 · prototype

```
EGLAPI char * EGLAPIENTRY eglGetDisplayDriverConfig(EGLDisplay dpy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899863"></a>

## eglGetDisplayDriverName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1976 · prototype

```
EGLAPI const char * EGLAPIENTRY eglGetDisplayDriverName(EGLDisplay dpy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899864"></a>

## eglSwapBuffersRegionNOK

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1984 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSwapBuffersRegionNOK(EGLDisplay dpy,EGLSurface surface,EGLint numRects,const EGLint * rects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899865"></a>

## eglSwapBuffersRegion2NOK

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 1992 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSwapBuffersRegion2NOK(EGLDisplay dpy,EGLSurface surface,EGLint numRects,const EGLint * rects)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899866"></a>

## eglQueryNativeDisplayNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2049 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryNativeDisplayNV(EGLDisplay dpy,EGLNativeDisplayType * display_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899867"></a>

## eglQueryNativeWindowNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2050 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryNativeWindowNV(EGLDisplay dpy,EGLSurface surf,EGLNativeWindowType * window)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899868"></a>

## eglQueryNativePixmapNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2051 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryNativePixmapNV(EGLDisplay dpy,EGLSurface surf,EGLNativePixmapType * pixmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899869"></a>

## eglPostSubBufferNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2064 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglPostSubBufferNV(EGLDisplay dpy,EGLSurface surface,EGLint x,EGLint y,EGLint width,EGLint height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899870"></a>

## eglStreamImageConsumerConnectNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2089 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamImageConsumerConnectNV(EGLDisplay dpy,EGLStreamKHR stream,EGLint num_modifiers,const EGLuint64KHR * modifiers,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899871"></a>

## eglQueryStreamConsumerEventNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2090 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglQueryStreamConsumerEventNV(EGLDisplay dpy,EGLStreamKHR stream,EGLTime timeout,EGLenum * event,EGLAttrib * aux)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899872"></a>

## eglStreamAcquireImageNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2091 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamAcquireImageNV(EGLDisplay dpy,EGLStreamKHR stream,EGLImage * pImage,EGLSync sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899873"></a>

## eglStreamReleaseImageNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2092 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamReleaseImageNV(EGLDisplay dpy,EGLStreamKHR stream,EGLImage image,EGLSync sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899874"></a>

## eglStreamConsumerGLTextureExternalAttribsNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2103 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamConsumerGLTextureExternalAttribsNV(EGLDisplay dpy,EGLStreamKHR stream,const EGLAttrib * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899875"></a>

## eglStreamFlushNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2153 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglStreamFlushNV(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899876"></a>

## eglQueryDisplayAttribNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2183 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryDisplayAttribNV(EGLDisplay dpy,EGLint attribute,EGLAttrib * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899877"></a>

## eglSetStreamMetadataNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2184 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSetStreamMetadataNV(EGLDisplay dpy,EGLStreamKHR stream,EGLint n,EGLint offset,EGLint size,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899878"></a>

## eglQueryStreamMetadataNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2185 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryStreamMetadataNV(EGLDisplay dpy,EGLStreamKHR stream,EGLenum name,EGLint n,EGLint offset,EGLint size,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899879"></a>

## eglResetStreamNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2222 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglResetStreamNV(EGLDisplay dpy,EGLStreamKHR stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899880"></a>

## eglCreateStreamSyncNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2248 · prototype

```
EGLAPI EGLSyncKHR EGLAPIENTRY eglCreateStreamSyncNV(EGLDisplay dpy,EGLStreamKHR stream,EGLenum type,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899881"></a>

## eglCreateFenceSyncNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2277 · prototype

```
EGLAPI EGLSyncNV EGLAPIENTRY eglCreateFenceSyncNV(EGLDisplay dpy,EGLenum condition,const EGLint * attrib_list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899882"></a>

## eglDestroySyncNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2278 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglDestroySyncNV(EGLSyncNV sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899883"></a>

## eglFenceNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2279 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglFenceNV(EGLSyncNV sync)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899884"></a>

## eglClientWaitSyncNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2280 · prototype

```
EGLAPI EGLint EGLAPIENTRY eglClientWaitSyncNV(EGLSyncNV sync,EGLint flags,EGLTimeNV timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899885"></a>

## eglSignalSyncNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2281 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglSignalSyncNV(EGLSyncNV sync,EGLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899886"></a>

## eglGetSyncAttribNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2282 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglGetSyncAttribNV(EGLSyncNV sync,EGLint attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899887"></a>

## eglGetSystemTimeFrequencyNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2294 · prototype

```
EGLAPI EGLuint64NV EGLAPIENTRY eglGetSystemTimeFrequencyNV(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899888"></a>

## eglGetSystemTimeNV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2295 · prototype

```
EGLAPI EGLuint64NV EGLAPIENTRY eglGetSystemTimeNV(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899889"></a>

## eglBindWaylandDisplayWL

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2333 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglBindWaylandDisplayWL(EGLDisplay dpy,struct wl_display * display)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899890"></a>

## eglUnbindWaylandDisplayWL

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2334 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglUnbindWaylandDisplayWL(EGLDisplay dpy,struct wl_display * display)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899891"></a>

## eglQueryWaylandBufferWL

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2335 · prototype

```
EGLAPI EGLBoolean EGLAPIENTRY eglQueryWaylandBufferWL(EGLDisplay dpy,struct wl_resource * buffer,EGLint attribute,EGLint * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899892"></a>

## eglCreateWaylandBufferFromImageWL

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_egl.h, строка 2345 · prototype

```
EGLAPI struct wl_buffer * EGLAPIENTRY eglCreateWaylandBufferFromImageWL(EGLDisplay dpy,EGLImageKHR image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1899893"></a>

## _m_prefetch

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_endian.h, строка 53 · function

```
void _m_prefetch(void * __P)
```

Передаёт управление __builtin_prefetch с аргументами __P, 0, 3 /* _MM_HINT_T0 */. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает __builtin_prefetch(__P, 0, 3 /* _MM_HINT_T0 */)
```

<a id="sym-1899894"></a>

## SDL_SwapFloat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_endian.h, строка 408 · function

```
SDL_FORCE_INLINE float SDL_SwapFloat(float x)
```

AST · строки 408–417

```
410 Объявляет — union { float f; Uint32 ui32; } swapper;
414 Записывает в swapper.f значение x
415 Записывает в swapper.ui32 значение SDL_Swap32(swapper.ui32)
416 Возвращает swapper.f
```

<a id="sym-1899895"></a>

## SDL_Swap16

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_endian.h, строка 447 · function

```
SDL_FORCE_INLINE Uint16 SDL_Swap16(Uint16 x)
```

AST · строки 447–447

```
447 Возвращает x_but_byteswapped
```

<a id="sym-1899896"></a>

## SDL_Swap32

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_endian.h, строка 468 · function

```
SDL_FORCE_INLINE Uint32 SDL_Swap32(Uint32 x)
```

AST · строки 468–468

```
468 Возвращает x_but_byteswapped
```

<a id="sym-1899897"></a>

## SDL_Swap64

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_endian.h, строка 489 · function

```
SDL_FORCE_INLINE Uint64 SDL_Swap64(Uint64 x)
```

AST · строки 489–489

```
489 Возвращает x_but_byteswapped
```

<a id="sym-1899898"></a>

## SDL_SetError

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_error.h, строка 89 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetError(SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

````
Set the SDL error message for the current thread.

Calling this function will replace any previous error message that was set.

This function always returns false, since SDL frequently uses false to
signify a failing result, leading to this idiom:

```c
if (error_code) {
    return SDL_SetError("This operation has failed: %d", error_code);
}
```

\param fmt a printf()-style message format string.
\param ... additional parameters matching % tokens in the `fmt` string, if
           any.
\returns false.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ClearError
\sa SDL_GetError
\sa SDL_SetErrorV
````

<a id="sym-1899899"></a>

## SDL_SetErrorV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_error.h, строка 108 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetErrorV(SDL_PRINTF_FORMAT_STRING const char * fmt,va_list ap)
```

Комментарий исходника

```
Set the SDL error message for the current thread.

Calling this function will replace any previous error message that was set.

\param fmt a printf()-style message format string.
\param ap a variable argument list.
\returns false.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ClearError
\sa SDL_GetError
\sa SDL_SetError
```

<a id="sym-1899900"></a>

## SDL_OutOfMemory

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_error.h, строка 121 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_OutOfMemory(void)
```

Комментарий исходника

```
Set an error indicating that memory allocation failed.

This function does not do any memory allocation.

\returns false.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899901"></a>

## SDL_GetError

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_error.h, строка 158 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetError(void)
```

Комментарий исходника

```
Retrieve a message about the last error that occurred on the current
thread.

It is possible for multiple errors to occur before calling SDL_GetError().
Only the last error is returned.

The message is only applicable when an SDL function has signaled an error.
You must check the return values of SDL function calls to determine when to
appropriately call SDL_GetError(). You should *not* use the results of
SDL_GetError() to decide if an error has occurred! Sometimes SDL will set
an error string even when reporting success.

SDL will *not* clear the error string for successful API calls. You *must*
check return values for failure cases before you can assume the error
string applies.

Error strings are set per-thread, so an error set in a different thread
will not interfere with the current thread's operation.

The returned value is a thread-local string which will remain valid until
the current thread's error string is changed. The caller should make a copy
if the value is needed after the next SDL API call.

\returns a message with information about the specific error that occurred,
         or an empty string if there hasn't been an error message set since
         the last call to SDL_ClearError().

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ClearError
\sa SDL_SetError
```

<a id="sym-1899902"></a>

## SDL_ClearError

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_error.h, строка 172 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ClearError(void)
```

Комментарий исходника

```
Clear any previous error message for this thread.

\returns true.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetError
\sa SDL_SetError
```

<a id="sym-1899903"></a>

## SDL_PumpEvents

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1100 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_PumpEvents(void)
```

Комментарий исходника

```
Pump the event loop, gathering events from the input devices.

This function updates the event queue and internal input device state.

SDL_PumpEvents() gathers all the pending input information from devices and
places it in the event queue. Without calls to SDL_PumpEvents() no events
would ever be placed on the queue. Often the need for calls to
SDL_PumpEvents() is hidden from the user since SDL_PollEvent() and
SDL_WaitEvent() implicitly call SDL_PumpEvents(). However, if you are not
polling or waiting for events (e.g. you are filtering them), then you must
call SDL_PumpEvents() to force an event queue update.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PollEvent
\sa SDL_WaitEvent
```

<a id="sym-1899904"></a>

## SDL_PeepEvents

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1158 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_PeepEvents(SDL_Event * events,int numevents,SDL_EventAction action,Uint32 minType,Uint32 maxType)
```

Комментарий исходника

```
Check the event queue for messages and optionally return them.

`action` may be any of the following:

- `SDL_ADDEVENT`: up to `numevents` events will be added to the back of the
  event queue.
- `SDL_PEEKEVENT`: `numevents` events at the front of the event queue,
  within the specified minimum and maximum type, will be returned to the
  caller and will _not_ be removed from the queue. If you pass NULL for
  `events`, then `numevents` is ignored and the total number of matching
  events will be returned.
- `SDL_GETEVENT`: up to `numevents` events at the front of the event queue,
  within the specified minimum and maximum type, will be returned to the
  caller and will be removed from the queue.

You may have to call SDL_PumpEvents() before calling this function.
Otherwise, the events may not be ready to be filtered when you call
SDL_PeepEvents().

\param events destination buffer for the retrieved events, may be NULL to
              leave the events in the queue and return the number of events
              that would have been stored.
\param numevents if action is SDL_ADDEVENT, the number of events to add
                 back to the event queue; if action is SDL_PEEKEVENT or
                 SDL_GETEVENT, the maximum number of events to retrieve.
\param action action to take; see [Remarks](#remarks) for details.
\param minType minimum value of the event type to be considered;
               SDL_EVENT_FIRST is a safe choice.
\param maxType maximum value of the event type to be considered;
               SDL_EVENT_LAST is a safe choice.
\returns the number of events actually stored or -1 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PollEvent
\sa SDL_PumpEvents
\sa SDL_PushEvent
```

<a id="sym-1899905"></a>

## SDL_HasEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1177 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasEvent(Uint32 type)
```

Комментарий исходника

```
Check for the existence of a certain event type in the event queue.

If you need to check for a range of event types, use SDL_HasEvents()
instead.

\param type the type of event to be queried; see SDL_EventType for details.
\returns true if events matching `type` are present, or false if events
         matching `type` are not present.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasEvents
```

<a id="sym-1899906"></a>

## SDL_HasEvents

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1198 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasEvents(Uint32 minType,Uint32 maxType)
```

Комментарий исходника

```
Check for the existence of certain event types in the event queue.

If you need to check for a single event type, use SDL_HasEvent() instead.

\param minType the low end of event type to be queried, inclusive; see
               SDL_EventType for details.
\param maxType the high end of event type to be queried, inclusive; see
               SDL_EventType for details.
\returns true if events with type >= `minType` and <= `maxType` are
         present, or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasEvents
```

<a id="sym-1899907"></a>

## SDL_FlushEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1226 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_FlushEvent(Uint32 type)
```

Комментарий исходника

```
Clear events of a specific type from the event queue.

This will unconditionally remove any events from the queue that match
`type`. If you need to remove a range of event types, use SDL_FlushEvents()
instead.

It's also normal to just ignore events you don't care about in your event
loop without calling this function.

This function only affects currently queued events. If you want to make
sure that all pending OS events are flushed, you can call SDL_PumpEvents()
on the main thread immediately before the flush call.

If you have user events with custom data that needs to be freed, you should
use SDL_PeepEvents() to remove and clean up those events before calling
this function.

\param type the type of event to be cleared; see SDL_EventType for details.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_FlushEvents
```

<a id="sym-1899908"></a>

## SDL_FlushEvents

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1253 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_FlushEvents(Uint32 minType,Uint32 maxType)
```

Комментарий исходника

```
Clear events of a range of types from the event queue.

This will unconditionally remove any events from the queue that are in the
range of `minType` to `maxType`, inclusive. If you need to remove a single
event type, use SDL_FlushEvent() instead.

It's also normal to just ignore events you don't care about in your event
loop without calling this function.

This function only affects currently queued events. If you want to make
sure that all pending OS events are flushed, you can call SDL_PumpEvents()
on the main thread immediately before the flush call.

\param minType the low end of event type to be cleared, inclusive; see
               SDL_EventType for details.
\param maxType the high end of event type to be cleared, inclusive; see
               SDL_EventType for details.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_FlushEvent
```

<a id="sym-1899909"></a>

## SDL_PollEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1304 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PollEvent(SDL_Event * event)
```

Комментарий исходника

````
Poll for currently pending events.

If `event` is not NULL, the next event is removed from the queue and stored
in the SDL_Event structure pointed to by `event`.

If `event` is NULL, it simply returns true if there is an event in the
queue, but will not remove it from the queue.

As this function may implicitly call SDL_PumpEvents(), you can only call
this function in the thread that initialized the video subsystem.

SDL_PollEvent() is the favored way of receiving system events since it can
be done from the main loop and does not suspend the main loop while waiting
on an event to be posted.

The common practice is to fully process the event queue once every frame,
usually as a first step before updating the game's state:

```c
while (game_is_still_running) {
    SDL_Event event;
    while (SDL_PollEvent(&event)) {  // poll until all events are handled!
        // decide what to do with this event.
    }

    // update game state, draw the current frame
}
```

Note that Windows (and possibly other platforms) has a quirk about how it
handles events while dragging/resizing a window, which can cause this
function to block for significant amounts of time. Technical explanations
and solutions are discussed on the wiki:

https://wiki.libsdl.org/SDL3/AppFreezeDuringDrag

\param event the SDL_Event structure to be filled with the next event from
             the queue, or NULL.
\returns true if this got an event or false if there are none available.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PushEvent
\sa SDL_WaitEvent
\sa SDL_WaitEventTimeout
````

<a id="sym-1899910"></a>

## SDL_WaitEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1328 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitEvent(SDL_Event * event)
```

Комментарий исходника

```
Wait indefinitely for the next available event.

If `event` is not NULL, the next event is removed from the queue and stored
in the SDL_Event structure pointed to by `event`.

As this function may implicitly call SDL_PumpEvents(), you can only call
this function in the thread that initialized the video subsystem.

\param event the SDL_Event structure to be filled in with the next event
             from the queue, or NULL.
\returns true on success or false if there was an error while waiting for
         events; call SDL_GetError() for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PollEvent
\sa SDL_PushEvent
\sa SDL_WaitEventTimeout
```

<a id="sym-1899911"></a>

## SDL_WaitEventTimeout

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1358 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitEventTimeout(SDL_Event * event,Sint32 timeoutMS)
```

Комментарий исходника

```
Wait until the specified timeout (in milliseconds) for the next available
event.

If `event` is not NULL, the next event is removed from the queue and stored
in the SDL_Event structure pointed to by `event`.

As this function may implicitly call SDL_PumpEvents(), you can only call
this function in the thread that initialized the video subsystem.

The timeout is not guaranteed, the actual wait time could be longer due to
system scheduling.

\param event the SDL_Event structure to be filled in with the next event
             from the queue, or NULL.
\param timeoutMS the maximum number of milliseconds to wait for the next
                 available event.
\returns true if this got an event or false if the timeout elapsed without
         any events available.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PollEvent
\sa SDL_PushEvent
\sa SDL_WaitEvent
```

<a id="sym-1899912"></a>

## SDL_PushEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1392 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PushEvent(SDL_Event * event)
```

Комментарий исходника

```
Add an event to the event queue.

The event queue can actually be used as a two way communication channel.
Not only can events be read from the queue, but the user can also push
their own events onto it. `event` is a pointer to the event structure you
wish to push onto the queue. The event is copied into the queue, and the
caller may dispose of the memory pointed to after SDL_PushEvent() returns.

Note: Pushing device input events onto the queue doesn't modify the state
of the device within SDL.

Note: Events pushed onto the queue with SDL_PushEvent() get passed through
the event filter but events added with SDL_PeepEvents() do not.

For pushing application-specific events, please use SDL_RegisterEvents() to
get an event type that does not conflict with other code that also wants
its own custom event types.

\param event the SDL_Event to be added to the queue.
\returns true on success, false if the event was filtered or on failure;
         call SDL_GetError() for more information. A common reason for
         error is the event queue being full.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PeepEvents
\sa SDL_PollEvent
\sa SDL_RegisterEvents
```

<a id="sym-1899913"></a>

## SDL_SetEventFilter

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1457 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetEventFilter(SDL_EventFilter filter,void * userdata)
```

Комментарий исходника

```
Set up a filter to process all events before they are added to the internal
event queue.

If you just want to see events without modifying them or preventing them
from being queued, you should use SDL_AddEventWatch() instead.

If the filter function returns true when called, then the event will be
added to the internal queue. If it returns false, then the event will be
dropped from the queue, but the internal state will still be updated. This
allows selective filtering of dynamically arriving events.

**WARNING**: Be very careful of what you do in the event filter function,
as it may run in a different thread! The exception is handling of
SDL_EVENT_WINDOW_EXPOSED, which is guaranteed to be sent from the OS on the
main thread and you are expected to redraw your window in response to this
event.

On platforms that support it, if the quit event is generated by an
interrupt signal (e.g. pressing Ctrl-C), it will be delivered to the
application at the next event poll.

Note: Disabled events never make it to the event filter function; see
SDL_SetEventEnabled().

Note: Events pushed onto the queue with SDL_PushEvent() get passed through
the event filter, but events pushed onto the queue with SDL_PeepEvents() do
not.

\param filter a function to call when an event happens.
\param userdata a pointer that is passed to `filter`.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddEventWatch
\sa SDL_SetEventEnabled
\sa SDL_GetEventFilter
\sa SDL_PeepEvents
\sa SDL_PushEvent
```

<a id="sym-1899914"></a>

## SDL_GetEventFilter

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1476 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetEventFilter(SDL_EventFilter * filter,void ** userdata)
```

Комментарий исходника

```
Query the current event filter.

This function can be used to "chain" filters, by saving the existing filter
before replacing it with a function that will call that saved filter.

\param filter the current callback function will be stored here.
\param userdata the pointer that is passed to the current event filter will
                be stored here.
\returns true on success or false if there is no event filter set.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetEventFilter
```

<a id="sym-1899915"></a>

## SDL_AddEventWatch

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1508 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_AddEventWatch(SDL_EventFilter filter,void * userdata)
```

Комментарий исходника

```
Add a callback to be triggered when an event is added to the event queue.

`filter` will be called when an event happens, and its return value is
ignored.

**WARNING**: Be very careful of what you do in the event filter function,
as it may run in a different thread!

If the quit event is generated by a signal (e.g. SIGINT), it will bypass
the internal queue and be delivered to the watch callback immediately, and
arrive at the next event poll.

Note: the callback is called for events posted by the user through
SDL_PushEvent(), but not for disabled events, nor for events by a filter
callback set with SDL_SetEventFilter(), nor for events posted by the user
through SDL_PeepEvents().

\param filter an SDL_EventFilter function to call when an event happens.
\param userdata a pointer that is passed to `filter`.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_RemoveEventWatch
\sa SDL_SetEventFilter
```

<a id="sym-1899916"></a>

## SDL_RemoveEventWatch

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1525 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_RemoveEventWatch(SDL_EventFilter filter,void * userdata)
```

Комментарий исходника

```
Remove an event watch callback added with SDL_AddEventWatch().

This function takes the same input as SDL_AddEventWatch() to identify and
delete the corresponding callback.

\param filter the function originally passed to SDL_AddEventWatch().
\param userdata the pointer originally passed to SDL_AddEventWatch().

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddEventWatch
```

<a id="sym-1899917"></a>

## SDL_FilterEvents

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1545 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_FilterEvents(SDL_EventFilter filter,void * userdata)
```

Комментарий исходника

```
Run a specific filter function on the current event queue, removing any
events for which the filter returns false.

See SDL_SetEventFilter() for more information. Unlike SDL_SetEventFilter(),
this function does not change the filter permanently, it only uses the
supplied filter until this function returns.

\param filter the SDL_EventFilter function to call when an event happens.
\param userdata a pointer that is passed to `filter`.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetEventFilter
\sa SDL_SetEventFilter
```

<a id="sym-1899918"></a>

## SDL_SetEventEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1559 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetEventEnabled(Uint32 type,bool enabled)
```

Комментарий исходника

```
Set the state of processing events by type.

\param type the type of event; see SDL_EventType for details.
\param enabled whether to process the event or not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_EventEnabled
```

<a id="sym-1899919"></a>

## SDL_EventEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1573 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_EventEnabled(Uint32 type)
```

Комментарий исходника

```
Query the state of processing events by type.

\param type the type of event; see SDL_EventType for details.
\returns true if the event is being processed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetEventEnabled
```

<a id="sym-1899920"></a>

## SDL_RegisterEvents

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1589 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_RegisterEvents(int numevents)
```

Комментарий исходника

```
Allocate a set of user-defined events, and return the beginning event
number for that set of events.

\param numevents the number of events to be allocated.
\returns the beginning event number, or 0 if numevents is invalid or if
         there are not enough user-defined events left.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PushEvent
```

<a id="sym-1899921"></a>

## SDL_GetWindowFromEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1605 · prototype

```
SDL_DECLSPEC SDL_Window * SDLCALL SDL_GetWindowFromEvent(const SDL_Event * event)
```

Комментарий исходника

```
Get window associated with an event.

\param event an event containing a `windowID`.
\returns the associated window on success or NULL if there is none.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PollEvent
\sa SDL_WaitEvent
\sa SDL_WaitEventTimeout
```

<a id="sym-1899922"></a>

## SDL_GetEventDescription

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_events.h, строка 1637 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetEventDescription(const SDL_Event * event,char * buf,int buflen)
```

Комментарий исходника

````
Generate an English description of an event.

This will fill `buf` with a null-terminated string that might look
something like this:

```
SDL_EVENT_MOUSE_MOTION (timestamp=1140256324 windowid=2 which=0 state=0 x=492.99 y=139.09 xrel=52 yrel=6)
```

The exact format of the string is not guaranteed; it is intended for
logging purposes, to be read by a human, and not parsed by a computer.

The returned value follows the same rules as SDL_snprintf(): `buf` will
always be NULL-terminated (unless `buflen` is zero), and will be truncated
if `buflen` is too small. The return code is the number of bytes needed for
the complete string, not counting the NULL-terminator, whether the string
was truncated or not. Unlike SDL_snprintf(), though, this function never
returns -1.

\param event an event to describe. May be NULL.
\param buf the buffer to fill with the description string. May be NULL.
\param buflen the maximum bytes that can be written to `buf`.
\returns number of bytes needed for the full string, not counting the
         null-terminator byte.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.4.0.
````

<a id="sym-1899923"></a>

## SDL_GetBasePath

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 101 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetBasePath(void)
```

Комментарий исходника

```
Get the directory where the application was run from.

SDL caches the result of this call internally, but the first call to this
function is not necessarily fast, so plan accordingly.

**macOS and iOS Specific Functionality**: If the application is in a ".app"
bundle, this function returns the Resource directory (e.g.
MyApp.app/Contents/Resources/). This behaviour can be overridden by adding
a property to the Info.plist file. Adding a string key with the name
SDL_FILESYSTEM_BASE_DIR_TYPE with a supported value will change the
behaviour.

Supported values for the SDL_FILESYSTEM_BASE_DIR_TYPE property (Given an
application in /Applications/SDLApp/MyApp.app):

- `resource`: bundle resource directory (the default). For example:
  `/Applications/SDLApp/MyApp.app/Contents/Resources`
- `bundle`: the Bundle directory. For example:
  `/Applications/SDLApp/MyApp.app/`
- `parent`: the containing directory of the bundle. For example:
  `/Applications/SDLApp/`

**Android Specific Functionality**: This function returns "./", which
allows filesystem operations to use internal storage and the asset system.

**Nintendo 3DS Specific Functionality**: This function returns "romfs"
directory of the application as it is uncommon to store resources outside
the executable. As such it is not a writable directory.

The returned path is guaranteed to end with a path separator ('\\' on
Windows, '/' on most other platforms).

\returns an absolute path in UTF-8 encoding to the application data
         directory. NULL will be returned on error or when the platform
         doesn't implement this functionality, call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetPrefPath
```

<a id="sym-1899924"></a>

## SDL_GetPrefPath

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 164 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetPrefPath(const char * org,const char * app)
```

Комментарий исходника

```
Get the user-and-app-specific path where files can be written.

Get the "pref dir". This is meant to be where users can write personal
files (preferences and save games, etc) that are specific to your
application. This directory is unique per user, per application.

This function will decide the appropriate location in the native
filesystem, create the directory if necessary, and return a string of the
absolute path to the directory in UTF-8 encoding.

On Windows, the string might look like:

`C:\\Users\\bob\\AppData\\Roaming\\My Company\\My Program Name\\`

On Linux, the string might look like:

`/home/bob/.local/share/My Program Name/`

On macOS, the string might look like:

`/Users/bob/Library/Application Support/My Program Name/`

You should assume the path returned by this function is the only safe place
to write files (and that SDL_GetBasePath(), while it might be writable, or
even the parent of the returned path, isn't where you should be writing
things).

Both the org and app strings may become part of a directory name, so please
follow these rules:

- Try to use the same org string (_including case-sensitivity_) for all
  your applications that use this function.
- Always use a unique app string for each one, and make sure it never
  changes for an app once you've decided on it.
- Unicode characters are legal, as long as they are UTF-8 encoded, but...
- ...only use letters, numbers, and spaces. Avoid punctuation like "Game
  Name 2: Bad Guy's Revenge!" ... "Game Name 2" is sufficient.

Due to historical mistakes, `org` is allowed to be NULL or "". In such
cases, SDL will omit the org subdirectory, including on platforms where it
shouldn't, and including on platforms where this would make your app fail
certification for an app store. New apps should definitely specify a real
string for `org`.

The returned path is guaranteed to end with a path separator ('\\' on
Windows, '/' on most other platforms).

\param org the name of your organization.
\param app the name of your application.
\returns a UTF-8 string of the user directory in platform-dependent
         notation. NULL if there's a problem (creating directory failed,
         etc.). This should be freed with SDL_free() when it is no longer
         needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetBasePath
```

<a id="sym-1899925"></a>

## SDL_GetUserFolder

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 236 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetUserFolder(SDL_Folder folder)
```

Комментарий исходника

```
Finds the most suitable user folder for a specific purpose.

Many OSes provide certain standard folders for certain purposes, such as
storing pictures, music or videos for a certain user. This function gives
the path for many of those special locations.

This function is specifically for _user_ folders, which are meant for the
user to access and manage. For application-specific folders, meant to hold
data for the application to manage, see SDL_GetBasePath() and
SDL_GetPrefPath().

The returned path is guaranteed to end with a path separator ('\\' on
Windows, '/' on most other platforms).

If NULL is returned, the error may be obtained with SDL_GetError().

\param folder the type of folder to find.
\returns either a null-terminated C string containing the full path to the
         folder, or NULL if an error happened.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899926"></a>

## SDL_CreateDirectory

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 304 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CreateDirectory(const char * path)
```

Комментарий исходника

```
Create a directory, and any missing parent directories.

This reports success if `path` already exists as a directory.

If parent directories are missing, it will also create them. Note that if
this fails, it will not remove any parent directories it already made.

\param path the path of the directory to create.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899927"></a>

## SDL_EnumerateDirectory

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 369 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_EnumerateDirectory(const char * path,SDL_EnumerateDirectoryCallback callback,void * userdata)
```

Комментарий исходника

```
Enumerate a directory through a callback function.

This function provides every directory entry through an app-provided
callback, called once for each directory entry, until all results have been
provided or the callback returns either SDL_ENUM_SUCCESS or
SDL_ENUM_FAILURE.

This will return false if there was a system problem in general, or if a
callback returns SDL_ENUM_FAILURE. A successful return means a callback
returned SDL_ENUM_SUCCESS to halt enumeration, or all directory entries
were enumerated.

\param path the path of the directory to enumerate.
\param callback a function that is called for each entry in the directory.
\param userdata a pointer that is passed to `callback`.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899928"></a>

## SDL_RemovePath

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 385 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RemovePath(const char * path)
```

Комментарий исходника

```
Remove a file or an empty directory.

Directories that are not empty will fail; this function will not recursely
delete directory trees.

\param path the path to remove from the filesystem.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899929"></a>

## SDL_RenamePath

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 410 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RenamePath(const char * oldpath,const char * newpath)
```

Комментарий исходника

```
Rename a file or directory.

If the file at `newpath` already exists, it will be replaced.

Note that this will not copy files across filesystems/drives/volumes, as
that is a much more complicated (and possibly time-consuming) operation.

Which is to say, if this function fails, SDL_CopyFile() to a temporary file
in the same directory as `newpath`, then SDL_RenamePath() from the
temporary file to `newpath` and SDL_RemovePath() on `oldpath` might work
for files. Renaming a non-empty directory across filesystems is
dramatically more complex, however.

\param oldpath the old path.
\param newpath the new path.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899930"></a>

## SDL_CopyFile

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 454 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CopyFile(const char * oldpath,const char * newpath)
```

Комментарий исходника

```
Copy a file.

If the file at `newpath` already exists, it will be overwritten with the
contents of the file at `oldpath`.

This function will block until the copy is complete, which might be a
significant time for large files on slow disks. On some platforms, the copy
can be handed off to the OS itself, but on others SDL might just open both
paths, and read from one and write to the other.

Note that this is not an atomic operation! If something tries to read from
`newpath` while the copy is in progress, it will see an incomplete copy of
the data, and if the calling thread terminates (or the power goes out)
during the copy, `newpath`'s previous contents will be gone, replaced with
an incomplete copy of the data. To avoid this risk, it is recommended that
the app copy to a temporary file in the same directory as `newpath`, and if
the copy is successful, use SDL_RenamePath() to replace `newpath` with the
temporary file. This will ensure that reads of `newpath` will either see a
complete copy of the data, or it will see the pre-copy state of `newpath`.

This function attempts to synchronize the newly-copied data to disk before
returning, if the platform allows it, so that the renaming trick will not
have a problem in a system crash or power failure, where the file could be
renamed but the contents never made it from the system file cache to the
physical disk.

If the copy fails for any reason, the state of `newpath` is undefined. It
might be half a copy, it might be the untouched data of what was already
there, or it might be a zero-byte file, etc.

\param oldpath the old path.
\param newpath the new path.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread, but this
              operation is not atomic, so the app might need to protect
              access to specific paths from other threads if appropriate.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899931"></a>

## SDL_GetPathInfo

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 473 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetPathInfo(const char * path,SDL_PathInfo * info)
```

Комментарий исходника

```
Get information about a filesystem path.

Symlinks, on filesystems that support them, are always followed, so you
will always get information on what the symlink eventually points to, and
not the symlink itself.

\param path the path to query.
\param info a pointer filled in with information about the path, or NULL to
            check for the existence of a file.
\returns true on success or false if the file doesn't exist, or another
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899932"></a>

## SDL_GlobDirectory

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 506 · prototype

```
SDL_DECLSPEC char ** SDLCALL SDL_GlobDirectory(const char * path,const char * pattern,SDL_GlobFlags flags,int * count)
```

Комментарий исходника

```
Enumerate a directory tree, filtered by pattern, and return a list.

Files are filtered out if they don't match the string in `pattern`, which
may contain wildcard characters `*` (match everything) and `?` (match one
character). If pattern is NULL, no filtering is done and all results are
returned. Subdirectories are permitted, and are specified with a path
separator of `/`. Wildcard characters `*` and `?` never match a path
separator.

`flags` may be set to SDL_GLOB_CASEINSENSITIVE to make the pattern matching
case-insensitive.

The returned array is always NULL-terminated, for your iterating
convenience, but if `count` is non-NULL, on return it will contain the
number of items in the array, not counting the NULL terminator.

\param path the path of the directory to enumerate.
\param pattern the pattern that files in the directory must match. Can be
               NULL.
\param flags `SDL_GLOB_*` bitflags that affect this search.
\param count on return, will be set to the number of items in the returned
             array. Can be NULL.
\returns an array of strings on success or NULL on failure; call
         SDL_GetError() for more information. This is a single allocation
         that should be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899933"></a>

## SDL_GetCurrentDirectory

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_filesystem.h, строка 529 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetCurrentDirectory(void)
```

Комментарий исходника

```
Get what the system believes is the "current working directory."

For systems without a concept of a current working directory, this will
still attempt to provide something reasonable.

SDL does not provide a means to _change_ the current working directory; for
platforms without this concept, this would cause surprises with file access
outside of SDL.

The returned path is guaranteed to end with a path separator ('\\' on
Windows, '/' on most other platforms).

\returns a UTF-8 string of the current working directory in
         platform-dependent notation. NULL if there's a problem. This
         should be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899934"></a>

## SDL_AddGamepadMapping

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 346 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_AddGamepadMapping(const char * mapping)
```

Комментарий исходника

````
Add support for gamepads that SDL is unaware of or change the binding of an
existing gamepad.

The mapping string has the format "GUID,name,mapping", where GUID is the
string value from SDL_GUIDToString(), name is the human readable string for
the device and mappings are gamepad mappings to joystick ones. Under
Windows there is a reserved GUID of "xinput" that covers all XInput
devices. The mapping format for joystick is:

- `bX`: a joystick button, index X
- `hX.Y`: hat X with value Y
- `aX`: axis X of the joystick

Buttons can be used as a gamepad axes and vice versa.

If a device with this GUID is already plugged in, SDL will generate an
SDL_EVENT_GAMEPAD_ADDED event.

This string shows an example of a valid mapping for a gamepad:

```c
"341a3608000000000000504944564944,Afterglow PS3 Controller,a:b1,b:b2,y:b3,x:b0,start:b9,guide:b12,back:b8,dpup:h0.1,dpleft:h0.8,dpdown:h0.4,dpright:h0.2,leftshoulder:b4,rightshoulder:b5,leftstick:b10,rightstick:b11,leftx:a0,lefty:a1,rightx:a2,righty:a3,lefttrigger:b6,righttrigger:b7"
```

\param mapping the mapping string.
\returns 1 if a new mapping is added, 0 if an existing mapping is updated,
         -1 on failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddGamepadMappingsFromFile
\sa SDL_AddGamepadMappingsFromIO
\sa SDL_GetGamepadMapping
\sa SDL_GetGamepadMappingForGUID
\sa SDL_HINT_GAMECONTROLLERCONFIG
\sa SDL_HINT_GAMECONTROLLERCONFIG_FILE
\sa SDL_EVENT_GAMEPAD_ADDED
````

<a id="sym-1899935"></a>

## SDL_AddGamepadMappingsFromIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 386 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_AddGamepadMappingsFromIO(SDL_IOStream * src,bool closeio)
```

Комментарий исходника

```
Load a set of gamepad mappings from an SDL_IOStream.

You can call this function several times, if needed, to load different
database files.

If a new mapping is loaded for an already known gamepad GUID, the later
version will overwrite the one currently loaded.

Any new mappings for already plugged in controllers will generate
SDL_EVENT_GAMEPAD_ADDED events.

Mappings not belonging to the current platform or with no platform field
specified will be ignored (i.e. mappings for Linux will be ignored in
Windows, etc).

This function will load the text database entirely in memory before
processing it, so take this into consideration if you are in a memory
constrained environment.

\param src the data stream for the mappings to be added.
\param closeio if true, calls SDL_CloseIO() on `src` before returning, even
               in the case of an error.
\returns the number of mappings added or -1 on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddGamepadMapping
\sa SDL_AddGamepadMappingsFromFile
\sa SDL_GetGamepadMapping
\sa SDL_GetGamepadMappingForGUID
\sa SDL_HINT_GAMECONTROLLERCONFIG
\sa SDL_HINT_GAMECONTROLLERCONFIG_FILE
\sa SDL_EVENT_GAMEPAD_ADDED
```

<a id="sym-1899936"></a>

## SDL_AddGamepadMappingsFromFile

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 420 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_AddGamepadMappingsFromFile(const char * file)
```

Комментарий исходника

```
Load a set of gamepad mappings from a file.

You can call this function several times, if needed, to load different
database files.

If a new mapping is loaded for an already known gamepad GUID, the later
version will overwrite the one currently loaded.

Any new mappings for already plugged in controllers will generate
SDL_EVENT_GAMEPAD_ADDED events.

Mappings not belonging to the current platform or with no platform field
specified will be ignored (i.e. mappings for Linux will be ignored in
Windows, etc).

\param file the mappings file to load.
\returns the number of mappings added or -1 on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddGamepadMapping
\sa SDL_AddGamepadMappingsFromIO
\sa SDL_GetGamepadMapping
\sa SDL_GetGamepadMappingForGUID
\sa SDL_HINT_GAMECONTROLLERCONFIG
\sa SDL_HINT_GAMECONTROLLERCONFIG_FILE
\sa SDL_EVENT_GAMEPAD_ADDED
```

<a id="sym-1899937"></a>

## SDL_ReloadGamepadMappings

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 434 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReloadGamepadMappings(void)
```

Комментарий исходника

```
Reinitialize the SDL mapping database to its initial state.

This will generate gamepad events as needed if device mappings change.

\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899938"></a>

## SDL_GetGamepadMappings

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 450 · prototype

```
SDL_DECLSPEC char ** SDLCALL SDL_GetGamepadMappings(int * count)
```

Комментарий исходника

```
Get the current gamepad mappings.

\param count a pointer filled in with the number of mappings returned, can
             be NULL.
\returns an array of the mapping strings, NULL-terminated, or NULL on
         failure; call SDL_GetError() for more information. This is a
         single allocation that should be freed with SDL_free() when it is
         no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899939"></a>

## SDL_GetGamepadMappingForGUID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 467 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetGamepadMappingForGUID(SDL_GUID guid)
```

Комментарий исходника

```
Get the gamepad mapping string for a given GUID.

\param guid a structure containing the GUID for which a mapping is desired.
\returns a mapping string or NULL on failure; call SDL_GetError() for more
         information. This should be freed with SDL_free() when it is no
         longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickGUIDForID
\sa SDL_GetJoystickGUID
```

<a id="sym-1899940"></a>

## SDL_GetGamepadMapping

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 488 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetGamepadMapping(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the current mapping of a gamepad.

Details about mappings are discussed with SDL_AddGamepadMapping().

\param gamepad the gamepad you want to get the current mapping for.
\returns a string that has the gamepad's mapping or NULL if no mapping is
         available; call SDL_GetError() for more information. This should
         be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddGamepadMapping
\sa SDL_GetGamepadMappingForID
\sa SDL_GetGamepadMappingForGUID
\sa SDL_SetGamepadMapping
```

<a id="sym-1899941"></a>

## SDL_SetGamepadMapping

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 508 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetGamepadMapping(SDL_JoystickID instance_id,const char * mapping)
```

Комментарий исходника

```
Set the current mapping of a joystick or gamepad.

Details about mappings are discussed with SDL_AddGamepadMapping().

\param instance_id the joystick instance ID.
\param mapping the mapping to use for this device, or NULL to clear the
               mapping.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddGamepadMapping
\sa SDL_GetGamepadMapping
```

<a id="sym-1899942"></a>

## SDL_HasGamepad

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 521 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasGamepad(void)
```

Комментарий исходника

```
Return whether a gamepad is currently connected.

\returns true if a gamepad is connected, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepads
```

<a id="sym-1899943"></a>

## SDL_GetGamepads

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 539 · prototype

```
SDL_DECLSPEC SDL_JoystickID * SDLCALL SDL_GetGamepads(int * count)
```

Комментарий исходника

```
Get a list of currently connected gamepads.

\param count a pointer filled in with the number of gamepads returned, may
             be NULL.
\returns a 0 terminated array of joystick instance IDs or NULL on failure;
         call SDL_GetError() for more information. This should be freed
         with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasGamepad
\sa SDL_OpenGamepad
```

<a id="sym-1899944"></a>

## SDL_IsGamepad

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 555 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsGamepad(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Check if the given joystick is supported by the gamepad interface.

\param instance_id the joystick instance ID.
\returns true if the given joystick is supported by the gamepad interface,
         false if it isn't or it's an invalid index.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoysticks
\sa SDL_OpenGamepad
```

<a id="sym-1899945"></a>

## SDL_GetGamepadNameForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 573 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadNameForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the implementation dependent name of a gamepad.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the name of the selected gamepad. If no name can be found, this
         function returns NULL; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadName
\sa SDL_GetGamepads
```

<a id="sym-1899946"></a>

## SDL_GetGamepadPathForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 591 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadPathForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the implementation dependent path of a gamepad.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the path of the selected gamepad. If no path can be found, this
         function returns NULL; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadPath
\sa SDL_GetGamepads
```

<a id="sym-1899947"></a>

## SDL_GetGamepadPlayerIndexForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 608 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetGamepadPlayerIndexForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the player index of a gamepad.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the player index of a gamepad, or -1 if it's not available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadPlayerIndex
\sa SDL_GetGamepads
```

<a id="sym-1899948"></a>

## SDL_GetGamepadGUIDForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 626 · prototype

```
SDL_DECLSPEC SDL_GUID SDLCALL SDL_GetGamepadGUIDForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the implementation-dependent GUID of a gamepad.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the GUID of the selected gamepad. If called on an invalid index,
         this function returns a zero GUID.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GUIDToString
\sa SDL_GetGamepads
```

<a id="sym-1899949"></a>

## SDL_GetGamepadVendorForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 645 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadVendorForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the USB vendor ID of a gamepad, if available.

This can be called before any gamepads are opened. If the vendor ID isn't
available this function returns 0.

\param instance_id the joystick instance ID.
\returns the USB vendor ID of the selected gamepad. If called on an invalid
         index, this function returns zero.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadVendor
\sa SDL_GetGamepads
```

<a id="sym-1899950"></a>

## SDL_GetGamepadProductForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 664 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadProductForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the USB product ID of a gamepad, if available.

This can be called before any gamepads are opened. If the product ID isn't
available this function returns 0.

\param instance_id the joystick instance ID.
\returns the USB product ID of the selected gamepad. If called on an
         invalid index, this function returns zero.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadProduct
\sa SDL_GetGamepads
```

<a id="sym-1899951"></a>

## SDL_GetGamepadProductVersionForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 683 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadProductVersionForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the product version of a gamepad, if available.

This can be called before any gamepads are opened. If the product version
isn't available this function returns 0.

\param instance_id the joystick instance ID.
\returns the product version of the selected gamepad. If called on an
         invalid index, this function returns zero.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadProductVersion
\sa SDL_GetGamepads
```

<a id="sym-1899952"></a>

## SDL_GetGamepadTypeForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 701 · prototype

```
SDL_DECLSPEC SDL_GamepadType SDLCALL SDL_GetGamepadTypeForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the type of a gamepad.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the gamepad type.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadType
\sa SDL_GetGamepads
\sa SDL_GetRealGamepadTypeForID
```

<a id="sym-1899953"></a>

## SDL_GetRealGamepadTypeForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 719 · prototype

```
SDL_DECLSPEC SDL_GamepadType SDLCALL SDL_GetRealGamepadTypeForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the type of a gamepad, ignoring any mapping override.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the gamepad type.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadTypeForID
\sa SDL_GetGamepads
\sa SDL_GetRealGamepadType
```

<a id="sym-1899954"></a>

## SDL_GetGamepadMappingForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 737 · prototype

```
SDL_DECLSPEC char * SDLCALL SDL_GetGamepadMappingForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the mapping of a gamepad.

This can be called before any gamepads are opened.

\param instance_id the joystick instance ID.
\returns the mapping string. Returns NULL if no mapping is available. This
         should be freed with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepads
\sa SDL_GetGamepadMapping
```

<a id="sym-1899955"></a>

## SDL_OpenGamepad

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 753 · prototype

```
SDL_DECLSPEC SDL_Gamepad * SDLCALL SDL_OpenGamepad(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Open a gamepad for use.

\param instance_id the joystick instance ID.
\returns a gamepad identifier or NULL if an error occurred; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseGamepad
\sa SDL_IsGamepad
```

<a id="sym-1899956"></a>

## SDL_GetGamepadFromID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 767 · prototype

```
SDL_DECLSPEC SDL_Gamepad * SDLCALL SDL_GetGamepadFromID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the SDL_Gamepad associated with a joystick instance ID, if it has been
opened.

\param instance_id the joystick instance ID of the gamepad.
\returns an SDL_Gamepad on success or NULL on failure or if it hasn't been
         opened yet; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899957"></a>

## SDL_GetGamepadFromPlayerIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 782 · prototype

```
SDL_DECLSPEC SDL_Gamepad * SDLCALL SDL_GetGamepadFromPlayerIndex(int player_index)
```

Комментарий исходника

```
Get the SDL_Gamepad associated with a player index.

\param player_index the player index, which different from the instance ID.
\returns the SDL_Gamepad associated with a player index.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadPlayerIndex
\sa SDL_SetGamepadPlayerIndex
```

<a id="sym-1899958"></a>

## SDL_GetGamepadProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 811 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_GetGamepadProperties(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the properties associated with an opened gamepad.

These properties are shared with the underlying joystick object.

The following read-only properties are provided by SDL:

- `SDL_PROP_GAMEPAD_CAP_MONO_LED_BOOLEAN`: true if this gamepad has an LED
  that has adjustable brightness
- `SDL_PROP_GAMEPAD_CAP_RGB_LED_BOOLEAN`: true if this gamepad has an LED
  that has adjustable color
- `SDL_PROP_GAMEPAD_CAP_PLAYER_LED_BOOLEAN`: true if this gamepad has a
  player LED
- `SDL_PROP_GAMEPAD_CAP_RUMBLE_BOOLEAN`: true if this gamepad has
  left/right rumble
- `SDL_PROP_GAMEPAD_CAP_TRIGGER_RUMBLE_BOOLEAN`: true if this gamepad has
  simple trigger rumble

\param gamepad a gamepad identifier previously returned by
               SDL_OpenGamepad().
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899959"></a>

## SDL_GetGamepadID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 831 · prototype

```
SDL_DECLSPEC SDL_JoystickID SDLCALL SDL_GetGamepadID(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the instance ID of an opened gamepad.

\param gamepad a gamepad identifier previously returned by
               SDL_OpenGamepad().
\returns the instance ID of the specified gamepad on success or 0 on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899960"></a>

## SDL_GetGamepadName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 847 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadName(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the implementation-dependent name for an opened gamepad.

\param gamepad a gamepad identifier previously returned by
               SDL_OpenGamepad().
\returns the implementation dependent name for the gamepad, or NULL if
         there is no name or the identifier passed is invalid.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadNameForID
```

<a id="sym-1899961"></a>

## SDL_GetGamepadPath

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 863 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadPath(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the implementation-dependent path for an opened gamepad.

\param gamepad a gamepad identifier previously returned by
               SDL_OpenGamepad().
\returns the implementation dependent path for the gamepad, or NULL if
         there is no path or the identifier passed is invalid.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadPathForID
```

<a id="sym-1899962"></a>

## SDL_GetGamepadType

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 878 · prototype

```
SDL_DECLSPEC SDL_GamepadType SDLCALL SDL_GetGamepadType(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the type of an opened gamepad.

\param gamepad the gamepad object to query.
\returns the gamepad type, or SDL_GAMEPAD_TYPE_UNKNOWN if it's not
         available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadTypeForID
```

<a id="sym-1899963"></a>

## SDL_GetRealGamepadType

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 893 · prototype

```
SDL_DECLSPEC SDL_GamepadType SDLCALL SDL_GetRealGamepadType(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the type of an opened gamepad, ignoring any mapping override.

\param gamepad the gamepad object to query.
\returns the gamepad type, or SDL_GAMEPAD_TYPE_UNKNOWN if it's not
         available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetRealGamepadTypeForID
```

<a id="sym-1899964"></a>

## SDL_GetGamepadPlayerIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 909 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetGamepadPlayerIndex(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the player index of an opened gamepad.

For XInput gamepads this returns the XInput user index.

\param gamepad the gamepad object to query.
\returns the player index for gamepad, or -1 if it's not available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetGamepadPlayerIndex
```

<a id="sym-1899965"></a>

## SDL_SetGamepadPlayerIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 926 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetGamepadPlayerIndex(SDL_Gamepad * gamepad,int player_index)
```

Комментарий исходника

```
Set the player index of an opened gamepad.

\param gamepad the gamepad object to adjust.
\param player_index player index to assign to this gamepad, or -1 to clear
                    the player index and turn off player LEDs.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadPlayerIndex
```

<a id="sym-1899966"></a>

## SDL_GetGamepadVendor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 942 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadVendor(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the USB vendor ID of an opened gamepad, if available.

If the vendor ID isn't available this function returns 0.

\param gamepad the gamepad object to query.
\returns the USB vendor ID, or zero if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadVendorForID
```

<a id="sym-1899967"></a>

## SDL_GetGamepadProduct

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 958 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadProduct(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the USB product ID of an opened gamepad, if available.

If the product ID isn't available this function returns 0.

\param gamepad the gamepad object to query.
\returns the USB product ID, or zero if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadProductForID
```

<a id="sym-1899968"></a>

## SDL_GetGamepadProductVersion

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 974 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadProductVersion(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the product version of an opened gamepad, if available.

If the product version isn't available this function returns 0.

\param gamepad the gamepad object to query.
\returns the USB product version, or zero if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadProductVersionForID
```

<a id="sym-1899969"></a>

## SDL_GetGamepadFirmwareVersion

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 988 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetGamepadFirmwareVersion(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the firmware version of an opened gamepad, if available.

If the firmware version isn't available this function returns 0.

\param gamepad the gamepad object to query.
\returns the gamepad firmware version, or zero if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899970"></a>

## SDL_GetGamepadSerial

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1002 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadSerial(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the serial number of an opened gamepad, if available.

Returns the serial number of the gamepad, or NULL if it is not available.

\param gamepad the gamepad object to query.
\returns the serial number, or NULL if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899971"></a>

## SDL_GetGamepadSteamHandle

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1017 · prototype

```
SDL_DECLSPEC Uint64 SDLCALL SDL_GetGamepadSteamHandle(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the Steam Input handle of an opened gamepad, if available.

Returns an InputHandle_t for the gamepad that can be used with Steam Input
API: https://partner.steamgames.com/doc/api/ISteamInput

\param gamepad the gamepad object to query.
\returns the gamepad handle, or 0 if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899972"></a>

## SDL_GetGamepadConnectionState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1031 · prototype

```
SDL_DECLSPEC SDL_JoystickConnectionState SDLCALL SDL_GetGamepadConnectionState(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the connection state of a gamepad.

\param gamepad the gamepad object to query.
\returns the connection state on success or
         `SDL_JOYSTICK_CONNECTION_INVALID` on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899973"></a>

## SDL_GetGamepadPowerInfo

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1053 · prototype

```
SDL_DECLSPEC SDL_PowerState SDLCALL SDL_GetGamepadPowerInfo(SDL_Gamepad * gamepad,int * percent)
```

Комментарий исходника

```
Get the battery state of a gamepad.

You should never take a battery status as absolute truth. Batteries
(especially failing batteries) are delicate hardware, and the values
reported here are best estimates based on what that hardware reports. It's
not uncommon for older batteries to lose stored power much faster than it
reports, or completely drain when reporting it has 20 percent left, etc.

\param gamepad the gamepad object to query.
\param percent a pointer filled in with the percentage of battery life
               left, between 0 and 100, or NULL to ignore. This will be
               filled in with -1 we can't determine a value or there is no
               battery.
\returns the current battery state.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899974"></a>

## SDL_GamepadConnected

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1067 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GamepadConnected(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Check if a gamepad has been opened and is currently connected.

\param gamepad a gamepad identifier previously returned by
               SDL_OpenGamepad().
\returns true if the gamepad has been opened and is currently connected, or
         false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899975"></a>

## SDL_GetGamepadJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1089 · prototype

```
SDL_DECLSPEC SDL_Joystick * SDLCALL SDL_GetGamepadJoystick(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the underlying joystick from a gamepad.

This function will give you a SDL_Joystick object, which allows you to use
the SDL_Joystick functions with a SDL_Gamepad object. This would be useful
for getting a joystick's position at any given time, even if it hasn't
moved (moving it would produce an event, which would have the axis' value).

The pointer returned is owned by the SDL_Gamepad. You should not call
SDL_CloseJoystick() on it, for example, since doing so will likely cause
SDL to crash.

\param gamepad the gamepad object that you want to get a joystick from.
\returns an SDL_Joystick object, or NULL on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899976"></a>

## SDL_SetGamepadEventsEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1106 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGamepadEventsEnabled(bool enabled)
```

Комментарий исходника

```
Set the state of gamepad event processing.

If gamepad events are disabled, you must call SDL_UpdateGamepads() yourself
and check the state of the gamepad when you want gamepad information.

\param enabled whether to process gamepad events or not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GamepadEventsEnabled
\sa SDL_UpdateGamepads
```

<a id="sym-1899977"></a>

## SDL_GamepadEventsEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1122 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GamepadEventsEnabled(void)
```

Комментарий исходника

```
Query the state of gamepad event processing.

If gamepad events are disabled, you must call SDL_UpdateGamepads() yourself
and check the state of the gamepad when you want gamepad information.

\returns true if gamepad events are being processed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetGamepadEventsEnabled
```

<a id="sym-1899978"></a>

## SDL_GetGamepadBindings

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1138 · prototype

```
SDL_DECLSPEC SDL_GamepadBinding ** SDLCALL SDL_GetGamepadBindings(SDL_Gamepad * gamepad,int * count)
```

Комментарий исходника

```
Get the SDL joystick layer bindings for a gamepad.

\param gamepad a gamepad.
\param count a pointer filled in with the number of bindings returned.
\returns a NULL terminated array of pointers to bindings or NULL on
         failure; call SDL_GetError() for more information. This is a
         single allocation that should be freed with SDL_free() when it is
         no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899979"></a>

## SDL_UpdateGamepads

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1151 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UpdateGamepads(void)
```

Комментарий исходника

```
Manually pump gamepad updates if not using the loop.

This function is called automatically by the event loop if events are
enabled. Under such circumstances, it will not be necessary to call this
function.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899980"></a>

## SDL_GetGamepadTypeFromString

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1171 · prototype

```
SDL_DECLSPEC SDL_GamepadType SDLCALL SDL_GetGamepadTypeFromString(const char * str)
```

Комментарий исходника

```
Convert a string into SDL_GamepadType enum.

This function is called internally to translate SDL_Gamepad mapping strings
for the underlying joystick device into the consistent SDL_Gamepad mapping.
You do not normally need to call this function unless you are parsing
SDL_Gamepad mappings in your own code.

\param str string representing a SDL_GamepadType type.
\returns the SDL_GamepadType enum corresponding to the input string, or
         `SDL_GAMEPAD_TYPE_UNKNOWN` if no match was found.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadStringForType
```

<a id="sym-1899981"></a>

## SDL_GetGamepadStringForType

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1187 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadStringForType(SDL_GamepadType type)
```

Комментарий исходника

```
Convert from an SDL_GamepadType enum to a string.

\param type an enum value for a given SDL_GamepadType.
\returns a string for the given type, or NULL if an invalid type is
         specified. The string returned is of the format used by
         SDL_Gamepad mapping strings.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadTypeFromString
```

<a id="sym-1899982"></a>

## SDL_GetGamepadAxisFromString

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1211 · prototype

```
SDL_DECLSPEC SDL_GamepadAxis SDLCALL SDL_GetGamepadAxisFromString(const char * str)
```

Комментарий исходника

```
Convert a string into SDL_GamepadAxis enum.

This function is called internally to translate SDL_Gamepad mapping strings
for the underlying joystick device into the consistent SDL_Gamepad mapping.
You do not normally need to call this function unless you are parsing
SDL_Gamepad mappings in your own code.

Note specially that "righttrigger" and "lefttrigger" map to
`SDL_GAMEPAD_AXIS_RIGHT_TRIGGER` and `SDL_GAMEPAD_AXIS_LEFT_TRIGGER`,
respectively.

\param str string representing a SDL_Gamepad axis.
\returns the SDL_GamepadAxis enum corresponding to the input string, or
         `SDL_GAMEPAD_AXIS_INVALID` if no match was found.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadStringForAxis
```

<a id="sym-1899983"></a>

## SDL_GetGamepadStringForAxis

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1227 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadStringForAxis(SDL_GamepadAxis axis)
```

Комментарий исходника

```
Convert from an SDL_GamepadAxis enum to a string.

\param axis an enum value for a given SDL_GamepadAxis.
\returns a string for the given axis, or NULL if an invalid axis is
         specified. The string returned is of the format used by
         SDL_Gamepad mapping strings.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadAxisFromString
```

<a id="sym-1899984"></a>

## SDL_GamepadHasAxis

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1246 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GamepadHasAxis(SDL_Gamepad * gamepad,SDL_GamepadAxis axis)
```

Комментарий исходника

```
Query whether a gamepad has a given axis.

This merely reports whether the gamepad's mapping defined this axis, as
that is all the information SDL has about the physical device.

\param gamepad a gamepad.
\param axis an axis enum value (an SDL_GamepadAxis value).
\returns true if the gamepad has this axis, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GamepadHasButton
\sa SDL_GetGamepadAxis
```

<a id="sym-1899985"></a>

## SDL_GetGamepadAxis

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1274 · prototype

```
SDL_DECLSPEC Sint16 SDLCALL SDL_GetGamepadAxis(SDL_Gamepad * gamepad,SDL_GamepadAxis axis)
```

Комментарий исходника

```
Get the current state of an axis control on a gamepad.

The axis indices start at index 0.

For thumbsticks, the state is a value ranging from -32768 (up/left) to
32767 (down/right).

Triggers range from 0 when released to 32767 when fully pressed, and never
return a negative value. Note that this differs from the value reported by
the lower-level SDL_GetJoystickAxis(), which normally uses the full range.

Note that for invalid gamepads or axes, this will return 0. Zero is also a
valid value in normal operation; usually it means a centered axis.

\param gamepad a gamepad.
\param axis an axis index (one of the SDL_GamepadAxis values).
\returns axis state.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GamepadHasAxis
\sa SDL_GetGamepadButton
```

<a id="sym-1899986"></a>

## SDL_GetGamepadButtonFromString

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1294 · prototype

```
SDL_DECLSPEC SDL_GamepadButton SDLCALL SDL_GetGamepadButtonFromString(const char * str)
```

Комментарий исходника

```
Convert a string into an SDL_GamepadButton enum.

This function is called internally to translate SDL_Gamepad mapping strings
for the underlying joystick device into the consistent SDL_Gamepad mapping.
You do not normally need to call this function unless you are parsing
SDL_Gamepad mappings in your own code.

\param str string representing a SDL_Gamepad button.
\returns the SDL_GamepadButton enum corresponding to the input string, or
         `SDL_GAMEPAD_BUTTON_INVALID` if no match was found.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadStringForButton
```

<a id="sym-1899987"></a>

## SDL_GetGamepadStringForButton

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1310 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadStringForButton(SDL_GamepadButton button)
```

Комментарий исходника

```
Convert from an SDL_GamepadButton enum to a string.

\param button an enum value for a given SDL_GamepadButton.
\returns a string for the given button, or NULL if an invalid button is
         specified. The string returned is of the format used by
         SDL_Gamepad mapping strings.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadButtonFromString
```

<a id="sym-1899988"></a>

## SDL_GamepadHasButton

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1328 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GamepadHasButton(SDL_Gamepad * gamepad,SDL_GamepadButton button)
```

Комментарий исходника

```
Query whether a gamepad has a given button.

This merely reports whether the gamepad's mapping defined this button, as
that is all the information SDL has about the physical device.

\param gamepad a gamepad.
\param button a button enum value (an SDL_GamepadButton value).
\returns true if the gamepad has this button, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GamepadHasAxis
```

<a id="sym-1899989"></a>

## SDL_GetGamepadButton

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1344 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetGamepadButton(SDL_Gamepad * gamepad,SDL_GamepadButton button)
```

Комментарий исходника

```
Get the current state of a button on a gamepad.

\param gamepad a gamepad.
\param button a button index (one of the SDL_GamepadButton values).
\returns true if the button is pressed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GamepadHasButton
\sa SDL_GetGamepadAxis
```

<a id="sym-1899990"></a>

## SDL_GetGamepadButtonLabelForType

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1359 · prototype

```
SDL_DECLSPEC SDL_GamepadButtonLabel SDLCALL SDL_GetGamepadButtonLabelForType(SDL_GamepadType type,SDL_GamepadButton button)
```

Комментарий исходника

```
Get the label of a button on a gamepad.

\param type the type of gamepad to check.
\param button a button index (one of the SDL_GamepadButton values).
\returns the SDL_GamepadButtonLabel enum corresponding to the button label.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadButtonLabel
```

<a id="sym-1899991"></a>

## SDL_GetGamepadButtonLabel

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1374 · prototype

```
SDL_DECLSPEC SDL_GamepadButtonLabel SDLCALL SDL_GetGamepadButtonLabel(SDL_Gamepad * gamepad,SDL_GamepadButton button)
```

Комментарий исходника

```
Get the label of a button on a gamepad.

\param gamepad a gamepad.
\param button a button index (one of the SDL_GamepadButton values).
\returns the SDL_GamepadButtonLabel enum corresponding to the button label.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadButtonLabelForType
```

<a id="sym-1899992"></a>

## SDL_GetNumGamepadTouchpads

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1388 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumGamepadTouchpads(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Get the number of touchpads on a gamepad.

\param gamepad a gamepad.
\returns number of touchpads.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumGamepadTouchpadFingers
```

<a id="sym-1899993"></a>

## SDL_GetNumGamepadTouchpadFingers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1405 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumGamepadTouchpadFingers(SDL_Gamepad * gamepad,int touchpad)
```

Комментарий исходника

```
Get the number of supported simultaneous fingers on a touchpad on a game
gamepad.

\param gamepad a gamepad.
\param touchpad a touchpad.
\returns number of supported simultaneous fingers.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadTouchpadFinger
\sa SDL_GetNumGamepadTouchpads
```

<a id="sym-1899994"></a>

## SDL_GetGamepadTouchpadFinger

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1429 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetGamepadTouchpadFinger(SDL_Gamepad * gamepad,int touchpad,int finger,bool * down,float * x,float * y,float * pressure)
```

Комментарий исходника

```
Get the current state of a finger on a touchpad on a gamepad.

\param gamepad a gamepad.
\param touchpad a touchpad.
\param finger a finger.
\param down a pointer filled with true if the finger is down, false
            otherwise, may be NULL.
\param x a pointer filled with the x position, normalized 0 to 1, with the
         origin in the upper left, may be NULL.
\param y a pointer filled with the y position, normalized 0 to 1, with the
         origin in the upper left, may be NULL.
\param pressure a pointer filled with pressure value, may be NULL.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumGamepadTouchpadFingers
```

<a id="sym-1899995"></a>

## SDL_GamepadHasSensor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1446 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GamepadHasSensor(SDL_Gamepad * gamepad,SDL_SensorType type)
```

Комментарий исходника

```
Return whether a gamepad has a particular sensor.

\param gamepad the gamepad to query.
\param type the type of sensor to query.
\returns true if the sensor exists, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadSensorData
\sa SDL_GetGamepadSensorDataRate
\sa SDL_SetGamepadSensorEnabled
```

<a id="sym-1899996"></a>

## SDL_SetGamepadSensorEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1464 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetGamepadSensorEnabled(SDL_Gamepad * gamepad,SDL_SensorType type,bool enabled)
```

Комментарий исходника

```
Set whether data reporting for a gamepad sensor is enabled.

\param gamepad the gamepad to update.
\param type the type of sensor to enable/disable.
\param enabled whether data reporting should be enabled.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GamepadHasSensor
\sa SDL_GamepadSensorEnabled
```

<a id="sym-1899997"></a>

## SDL_GamepadSensorEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1479 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GamepadSensorEnabled(SDL_Gamepad * gamepad,SDL_SensorType type)
```

Комментарий исходника

```
Query whether sensor data reporting is enabled for a gamepad.

\param gamepad the gamepad to query.
\param type the type of sensor to query.
\returns true if the sensor is enabled, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetGamepadSensorEnabled
```

<a id="sym-1899998"></a>

## SDL_GetGamepadSensorDataRate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1492 · prototype

```
SDL_DECLSPEC float SDLCALL SDL_GetGamepadSensorDataRate(SDL_Gamepad * gamepad,SDL_SensorType type)
```

Комментарий исходника

```
Get the data rate (number of events per second) of a gamepad sensor.

\param gamepad the gamepad to query.
\param type the type of sensor to query.
\returns the data rate, or 0.0f if the data rate is not available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1899999"></a>

## SDL_GetGamepadSensorData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1511 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetGamepadSensorData(SDL_Gamepad * gamepad,SDL_SensorType type,float * data,int num_values)
```

Комментарий исходника

```
Get the current state of a gamepad sensor.

The number of values and interpretation of the data is sensor dependent.
See the remarks in SDL_SensorType for details for each type of sensor.

\param gamepad the gamepad to query.
\param type the type of sensor to query.
\param data a pointer filled with the current sensor state.
\param num_values the number of values to write to data.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900000"></a>

## SDL_RumbleGamepad

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1535 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RumbleGamepad(SDL_Gamepad * gamepad,Uint16 low_frequency_rumble,Uint16 high_frequency_rumble,Uint32 duration_ms)
```

Комментарий исходника

```
Start a rumble effect on a gamepad.

Each call to this function cancels any previous rumble effect, and calling
it with 0 intensity stops any rumbling.

This function requires you to process SDL events or call
SDL_UpdateJoysticks() to update rumble state.

\param gamepad the gamepad to vibrate.
\param low_frequency_rumble the intensity of the low frequency (left)
                            rumble motor, from 0 to 0xFFFF.
\param high_frequency_rumble the intensity of the high frequency (right)
                             rumble motor, from 0 to 0xFFFF.
\param duration_ms the duration of the rumble effect, in milliseconds.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

