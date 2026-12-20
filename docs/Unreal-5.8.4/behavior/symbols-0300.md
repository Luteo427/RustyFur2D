# Записи 299001–300000

[По модулям](README.md) · [Предыдущий том](symbols-0299.md) · [Следующий том](symbols-0301.md)

<a id="sym-299001"></a>

## google::protobuf::RepeatedPtrField::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1096 · prototype

```
Arena * google::protobuf::RepeatedPtrField::GetArena() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299039)

Комментарий исходника

```
Gets the arena on which this RepeatedPtrField stores its elements.
```

<a id="sym-299002"></a>

## google::protobuf::RepeatedPtrField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1101 · function

```
void google::protobuf::RepeatedPtrField::InternalSwap(RepeatedPtrField * other)
```

Передаёт управление internal::RepeatedPtrFieldBase::InternalSwap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1101–1103

```
1102 Вызывает internal::RepeatedPtrFieldBase::InternalSwap(other)
```

<a id="sym-299003"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrangeInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1113 · prototype

```
void google::protobuf::RepeatedPtrField::ExtractSubrangeInternal(int start,int num,Element ** elements,std::true_type)
```

[Разбор связанной реализации](symbols-0300.md#sym-299025)

Комментарий исходника

```
Implementations for ExtractSubrange(). The copying behavior must be
included only if the type supports the necessary operations (e.g.,
MergeFrom()), so we must resolve this at compile time. ExtractSubrange()
uses SFINAE to choose one of the below implementations.
```

<a id="sym-299004"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrangeInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1115 · prototype

```
void google::protobuf::RepeatedPtrField::ExtractSubrangeInternal(int start,int num,Element ** elements,std::false_type)
```

[Разбор связанной реализации](symbols-0300.md#sym-299026)

<a id="sym-299005"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1138 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField()
```

AST · строки 1138–1139

```
1139 Инициализирует — : RepeatedPtrFieldBase()
1139 Пустое тело функции.
```

<a id="sym-299006"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1142 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena)
```

AST · строки 1142–1143

```
1143 Инициализирует — : RepeatedPtrFieldBase(arena)
1143 Пустое тело функции.
```

<a id="sym-299007"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1146 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(const RepeatedPtrField & other)
```

AST · строки 1146–1150

```
1148 Инициализирует — : RepeatedPtrFieldBase()
1149 Вызывает MergeFrom(other)
```

<a id="sym-299008"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1154 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Iter begin,Iter end)
```

Передаёт управление Add с аргументами begin, end. Сам вызов записан как отдельная инструкция.

AST · строки 1154–1156

```
1155 Вызывает Add(begin, end)
```

<a id="sym-299009"></a>

## google::protobuf::RepeatedPtrField::~RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1159 · function

```
google::protobuf::RepeatedPtrField::~RepeatedPtrField()
```

Текст тела в диапазоне Ctags · строки 1159–1169

```
1160 Директива препроцессора — #ifdef __cpp_if_constexpr
1161 Условие в исходнике — if constexpr (std::is_base_of<MessageLite, Element>::value) {
1162 Директива препроцессора — #else
1163 Условие в исходнике — if (std::is_base_of<MessageLite, Element>::value) {
1164 Директива препроцессора — #endif
1165 Условие в исходнике — if (NeedsDestroy()) DestroyProtos();
1166 Строка реализации — } else {
1167 Строка реализации — Destroy<TypeHandler>();
```

<a id="sym-299010"></a>

## google::protobuf::RepeatedPtrField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1172 · function

```
RepeatedPtrField<Element> & google::protobuf::RepeatedPtrField::operator =(const RepeatedPtrField & other)
```

Границы Ctags · строки 1172–1176

```
1174 Если (this != &other)
1174   Вызывает CopyFrom(other)
1175 Возвращает *this
```

<a id="sym-299011"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1179 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(RepeatedPtrField && other)
```

AST · строки 1179–1194

```
1181 Инициализирует — : RepeatedPtrField()
1182 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_MOVE
1183   Вызывает CopyFrom(other)
1184   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_MOVE
1188     Если (other.GetArena())
1189       Вызывает CopyFrom(other)
1190     Иначе
1191       Вызывает InternalSwap(&other)
```

<a id="sym-299012"></a>

## google::protobuf::RepeatedPtrField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1197 · function

```
RepeatedPtrField<Element> & google::protobuf::RepeatedPtrField::operator =(RepeatedPtrField && other)
```

Границы Ctags с фрагментами · строки 1197–1213

```
1201 Если (this != &other)
1202   Если (GetArena() != other.GetArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE || GetArena() == nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
1207     Вызывает CopyFrom(other)
1208   Иначе
1209     Вызывает InternalSwap(&other)
1212 Возвращает *this
```

<a id="sym-299013"></a>

## google::protobuf::RepeatedPtrField::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1216 · function

```
bool google::protobuf::RepeatedPtrField::empty() const
```

Возвращает результат RepeatedPtrFieldBase::empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1216–1218

```
1217 Возвращает RepeatedPtrFieldBase::empty()
```

<a id="sym-299014"></a>

## google::protobuf::RepeatedPtrField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1221 · function

```
int google::protobuf::RepeatedPtrField::size() const
```

Возвращает результат RepeatedPtrFieldBase::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1221–1223

```
1222 Возвращает RepeatedPtrFieldBase::size()
```

<a id="sym-299015"></a>

## google::protobuf::RepeatedPtrField::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1226 · function

```
const Element & google::protobuf::RepeatedPtrField::Get(int index) const
```

Границы Ctags · строки 1226–1228

```
1227 Возвращает RepeatedPtrFieldBase::Get<TypeHandler>(index)
```

<a id="sym-299016"></a>

## google::protobuf::RepeatedPtrField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1231 · function

```
const Element & google::protobuf::RepeatedPtrField::at(int index) const
```

Границы Ctags · строки 1231–1233

```
1232 Возвращает RepeatedPtrFieldBase::at<TypeHandler>(index)
```

<a id="sym-299017"></a>

## google::protobuf::RepeatedPtrField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1236 · function

```
Element & google::protobuf::RepeatedPtrField::at(int index)
```

Границы Ctags · строки 1236–1238

```
1237 Возвращает RepeatedPtrFieldBase::at<TypeHandler>(index)
```

<a id="sym-299018"></a>

## google::protobuf::RepeatedPtrField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1242 · function

```
Element * google::protobuf::RepeatedPtrField::Mutable(int index)
```

AST · строки 1242–1244

```
1243 Возвращает RepeatedPtrFieldBase::Mutable<TypeHandler>(index)
```

<a id="sym-299019"></a>

## google::protobuf::RepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1247 · function

```
Element * google::protobuf::RepeatedPtrField::Add()
```

AST · строки 1247–1249

```
1248 Возвращает RepeatedPtrFieldBase::Add<TypeHandler>()
```

<a id="sym-299020"></a>

## google::protobuf::RepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1252 · function

```
void google::protobuf::RepeatedPtrField::Add(Element && value)
```

AST · строки 1252–1254

```
1253 Вызывает RepeatedPtrFieldBase::Add<TypeHandler>(std::move(value))
```

<a id="sym-299021"></a>

## google::protobuf::RepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1258 · function

```
void google::protobuf::RepeatedPtrField::Add(Iter begin,Iter end)
```

AST · строки 1258–1268

```
1259 Если (std::is_base_of< std::forward_iterator_tag, typename std::iterator_traits<Iter>::iterator_category>::value)
1262   Объявляет — int reserve = std::distance(begin, end);
1263   Вызывает Reserve(size() + reserve)
1265 Цикл — for (; begin != end; ++begin)
1266   Записывает в *Add() значение *begin
```

<a id="sym-299022"></a>

## google::protobuf::RepeatedPtrField::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1271 · function

```
void google::protobuf::RepeatedPtrField::RemoveLast()
```

AST · строки 1271–1273

```
1272 Вызывает RepeatedPtrFieldBase::RemoveLast<TypeHandler>()
```

<a id="sym-299023"></a>

## google::protobuf::RepeatedPtrField::DeleteSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1276 · function

```
void google::protobuf::RepeatedPtrField::DeleteSubrange(int start,int num)
```

AST · строки 1276–1284

```
1277 Вызывает GOOGLE_DCHECK_GE(start, 0)
1278 Вызывает GOOGLE_DCHECK_GE(num, 0)
1279 Вызывает GOOGLE_DCHECK_LE(start + num, size())
1280 Цикл — for (int i = 0; i < num; ++i)
1281   Вызывает RepeatedPtrFieldBase::Delete<TypeHandler>(start + i)
1283 Вызывает UnsafeArenaExtractSubrange(start, num, nullptr)
```

<a id="sym-299024"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1287 · function

```
void google::protobuf::RepeatedPtrField::ExtractSubrange(int start,int num,Element ** elements)
```

AST · строки 1287–1292

```
1289 Объявляет — typename internal::TypeImplementsMergeBehavior< typename TypeHandler::Type>::type t;
1291 Вызывает ExtractSubrangeInternal(start, num, elements, t)
```

<a id="sym-299025"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrangeInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1297 · function

```
void google::protobuf::RepeatedPtrField::ExtractSubrangeInternal(int start,int num,Element ** elements,std::true_type)
```

AST · строки 1297–1340

```
1299 Вызывает GOOGLE_DCHECK_GE(start, 0)
1300 Вызывает GOOGLE_DCHECK_GE(num, 0)
1301 Вызывает GOOGLE_DCHECK_LE(start + num, size())
1303 Если (num == 0)
1303   Завершает вызов без значения
1305 Операция — GOOGLE_DCHECK_NE(elements, nullptr) << "Releasing elements without transferring ownership is an unsafe " "operation.  Use UnsafeArenaExtractSubrange."
1308 Если (elements == nullptr)
1309   Вызывает CloseGap(start, num)
1310   Завершает вызов без значения
1313 Объявляет — Arena* arena = GetArena();
1314 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
1316   Цикл — for (int i = 0; i < num; ++i)
1317     Записывает в elements[i] значение copy<TypeHandler>( RepeatedPtrFieldBase::Mutable<TypeHandler>(i + start))
1320   Если (arena == nullptr)
1321     Цикл — for (int i = 0; i < num; ++i)
1322       Операция — delete RepeatedPtrFieldBase::Mutable<TypeHandler>(i + start)
1325   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
1328     Если (arena != nullptr)
1329       Цикл — for (int i = 0; i < num; ++i)
1330         Записывает в elements[i] значение copy<TypeHandler>( RepeatedPtrFieldBase::Mutable<TypeHandler>(i + start))
1333     Иначе
1334       Цикл — for (int i = 0; i < num; ++i)
1335         Записывает в elements[i] значение RepeatedPtrFieldBase::Mutable<TypeHandler>(i + start)
1339 Вызывает CloseGap(start, num)
```

<a id="sym-299026"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrangeInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1345 · function

```
void google::protobuf::RepeatedPtrField::ExtractSubrangeInternal(int start,int num,Element ** elements,std::false_type)
```

AST · строки 1345–1355

```
1351 Операция — GOOGLE_DCHECK(GetArena() == nullptr) << "ExtractSubrange() when arena is non-nullptr is only supported when " << "the Element type supplies a MergeFrom() operation to make copies."
1354 Вызывает UnsafeArenaExtractSubrange(start, num, elements)
```

<a id="sym-299027"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1358 · function

```
void google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange(int start,int num,Element ** elements)
```

AST · строки 1358–1373

```
1360 Вызывает GOOGLE_DCHECK_GE(start, 0)
1361 Вызывает GOOGLE_DCHECK_GE(num, 0)
1362 Вызывает GOOGLE_DCHECK_LE(start + num, size())
1364 Если (num > 0)
1366   Если (elements != nullptr)
1367     Цикл — for (int i = 0; i < num; ++i)
1368       Записывает в elements[i] значение RepeatedPtrFieldBase::Mutable<TypeHandler>(i + start)
1371   Вызывает CloseGap(start, num)
```

<a id="sym-299028"></a>

## google::protobuf::RepeatedPtrField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1376 · function

```
void google::protobuf::RepeatedPtrField::Clear()
```

AST · строки 1376–1378

```
1377 Вызывает RepeatedPtrFieldBase::Clear<TypeHandler>()
```

<a id="sym-299029"></a>

## google::protobuf::RepeatedPtrField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1381 · function

```
void google::protobuf::RepeatedPtrField::MergeFrom(const RepeatedPtrField & other)
```

AST · строки 1381–1384

```
1383 Вызывает RepeatedPtrFieldBase::MergeFrom<TypeHandler>(other)
```

<a id="sym-299030"></a>

## google::protobuf::RepeatedPtrField::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1387 · function

```
void google::protobuf::RepeatedPtrField::CopyFrom(const RepeatedPtrField & other)
```

AST · строки 1387–1389

```
1388 Вызывает RepeatedPtrFieldBase::CopyFrom<TypeHandler>(other)
```

<a id="sym-299031"></a>

## google::protobuf::RepeatedPtrField::Assign

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1393 · function

```
void google::protobuf::RepeatedPtrField::Assign(Iter begin,Iter end)
```

AST · строки 1393–1396

```
1394 Вызывает Clear()
1395 Вызывает Add(begin, end)
```

<a id="sym-299032"></a>

## google::protobuf::RepeatedPtrField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1400 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::erase(const_iterator position)
```

Возвращает результат erase с аргументами position, position + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1400–1402

```
1401 Возвращает erase(position, position + 1)
```

<a id="sym-299033"></a>

## google::protobuf::RepeatedPtrField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1406 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::erase(const_iterator first,const_iterator last)
```

AST · строки 1406–1411

```
1407 Объявляет — size_type pos_offset = std::distance(cbegin(), first);
1408 Объявляет — size_type last_offset = std::distance(cbegin(), last);
1409 Вызывает DeleteSubrange(pos_offset, last_offset - pos_offset)
1410 Возвращает begin() + pos_offset
```

<a id="sym-299034"></a>

## google::protobuf::RepeatedPtrField::mutable_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1414 · function

```
Element ** google::protobuf::RepeatedPtrField::mutable_data()
```

AST · строки 1414–1416

```
1415 Возвращает RepeatedPtrFieldBase::mutable_data<TypeHandler>()
```

<a id="sym-299035"></a>

## google::protobuf::RepeatedPtrField::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1419 · function

```
const Element * const * google::protobuf::RepeatedPtrField::data() const
```

AST · строки 1419–1421

```
1420 Возвращает RepeatedPtrFieldBase::data<TypeHandler>()
```

<a id="sym-299036"></a>

## google::protobuf::RepeatedPtrField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1424 · function

```
void google::protobuf::RepeatedPtrField::Swap(RepeatedPtrField * other)
```

AST · строки 1424–1427

```
1425 Если (this == other)
1425   Завершает вызов без значения
1426 Вызывает RepeatedPtrFieldBase::Swap<TypeHandler>(other)
```

<a id="sym-299037"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1430 · function

```
void google::protobuf::RepeatedPtrField::UnsafeArenaSwap(RepeatedPtrField * other)
```

AST · строки 1430–1435

```
1432 Если (this == other)
1432   Завершает вызов без значения
1433 Вызывает GOOGLE_DCHECK_EQ(GetArena(), other->GetArena())
1434 Вызывает RepeatedPtrFieldBase::InternalSwap(other)
```

<a id="sym-299038"></a>

## google::protobuf::RepeatedPtrField::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1438 · function

```
void google::protobuf::RepeatedPtrField::SwapElements(int index1,int index2)
```

Передаёт управление RepeatedPtrFieldBase::SwapElements с аргументами index1, index2. Сам вызов записан как отдельная инструкция.

AST · строки 1438–1440

```
1439 Вызывает RepeatedPtrFieldBase::SwapElements(index1, index2)
```

<a id="sym-299039"></a>

## google::protobuf::RepeatedPtrField::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1443 · function

```
Arena * google::protobuf::RepeatedPtrField::GetArena() const
```

Возвращает результат RepeatedPtrFieldBase::GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1443–1445

```
1444 Возвращает RepeatedPtrFieldBase::GetArena()
```

<a id="sym-299040"></a>

## google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1448 · function

```
size_t google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong() const
```

AST · строки 1448–1450

```
1449 Возвращает RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong<TypeHandler>()
```

<a id="sym-299041"></a>

## google::protobuf::RepeatedPtrField::AddAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1453 · function

```
void google::protobuf::RepeatedPtrField::AddAllocated(Element * value)
```

AST · строки 1453–1455

```
1454 Вызывает RepeatedPtrFieldBase::AddAllocated<TypeHandler>(value)
```

<a id="sym-299042"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1458 · function

```
void google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated(Element * value)
```

AST · строки 1458–1460

```
1459 Вызывает RepeatedPtrFieldBase::UnsafeArenaAddAllocated<TypeHandler>(value)
```

<a id="sym-299043"></a>

## google::protobuf::RepeatedPtrField::ReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1463 · function

```
Element * google::protobuf::RepeatedPtrField::ReleaseLast()
```

AST · строки 1463–1465

```
1464 Возвращает RepeatedPtrFieldBase::ReleaseLast<TypeHandler>()
```

<a id="sym-299044"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1468 · function

```
Element * google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast()
```

AST · строки 1468–1470

```
1469 Возвращает RepeatedPtrFieldBase::UnsafeArenaReleaseLast<TypeHandler>()
```

<a id="sym-299045"></a>

## google::protobuf::RepeatedPtrField::ClearedCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1473 · function

```
int google::protobuf::RepeatedPtrField::ClearedCount() const
```

Возвращает результат RepeatedPtrFieldBase::ClearedCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1473–1475

```
1474 Возвращает RepeatedPtrFieldBase::ClearedCount()
```

<a id="sym-299046"></a>

## google::protobuf::RepeatedPtrField::AddCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1479 · function

```
void google::protobuf::RepeatedPtrField::AddCleared(Element * value)
```

AST · строки 1479–1481

```
1480 Возвращает RepeatedPtrFieldBase::AddCleared<TypeHandler>(value)
```

<a id="sym-299047"></a>

## google::protobuf::RepeatedPtrField::ReleaseCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1484 · function

```
Element * google::protobuf::RepeatedPtrField::ReleaseCleared()
```

AST · строки 1484–1486

```
1485 Возвращает RepeatedPtrFieldBase::ReleaseCleared<TypeHandler>()
```

<a id="sym-299048"></a>

## google::protobuf::RepeatedPtrField::Reserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1490 · function

```
void google::protobuf::RepeatedPtrField::Reserve(int new_size)
```

Возвращает результат RepeatedPtrFieldBase::Reserve с аргументами new_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1490–1492

```
1491 Возвращает RepeatedPtrFieldBase::Reserve(new_size)
```

<a id="sym-299049"></a>

## google::protobuf::RepeatedPtrField::Capacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1495 · function

```
int google::protobuf::RepeatedPtrField::Capacity() const
```

Возвращает результат RepeatedPtrFieldBase::Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1495–1497

```
1496 Возвращает RepeatedPtrFieldBase::Capacity()
```

<a id="sym-299050"></a>

## google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1524 · function

```
google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator()
```

AST · строки 1524–1524

```
1524 Инициализирует — : it_(nullptr)
1524 Пустое тело функции.
```

<a id="sym-299051"></a>

## google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1525 · function

```
google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator(void * const * it)
```

AST · строки 1525–1525

```
1525 Инициализирует — : it_(it)
1525 Пустое тело функции.
```

<a id="sym-299052"></a>

## google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1532 · function

```
google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator(const RepeatedPtrIterator<OtherElement> & other)
```

AST · строки 1532–1533

```
1533 Инициализирует — : it_(other.it_)
1533 Пустое тело функции.
```

<a id="sym-299053"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1536 · function

```
reference google::protobuf::internal::RepeatedPtrIterator::operator *() const
```

AST · строки 1536–1536

```
1536 Возвращает *reinterpret_cast<Element*>(*it_)
```

<a id="sym-299054"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1537 · function

```
pointer google::protobuf::internal::RepeatedPtrIterator::operator ->() const
```

AST с фрагментами · строки 1537–1537

```
1537 Возвращает &(operator*())
```

<a id="sym-299055"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1540 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator ++()
```

Границы Ctags · строки 1540–1543

```
1541 Операция — ++it_
1542 Возвращает *this
```

<a id="sym-299056"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1544 · function

```
iterator google::protobuf::internal::RepeatedPtrIterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1544–1544

```
1544 Возвращает iterator(it_++)
```

<a id="sym-299057"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1545 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator --()
```

Границы Ctags · строки 1545–1548

```
1546 Операция — --it_
1547 Возвращает *this
```

<a id="sym-299058"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1549 · function

```
iterator google::protobuf::internal::RepeatedPtrIterator::operator --(int)
```

Возвращает результат iterator с аргументами it_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1549–1549

```
1549 Возвращает iterator(it_--)
```

<a id="sym-299059"></a>

## google::protobuf::internal::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1552 · function

```
bool google::protobuf::internal::operator ==(const iterator & x,const iterator & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1552–1554

```
1553 Возвращает x.it_ == y.it_
```

<a id="sym-299060"></a>

## google::protobuf::internal::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1555 · function

```
bool google::protobuf::internal::operator !=(const iterator & x,const iterator & y)
```

Результат определяет оператор != для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1555–1557

```
1556 Возвращает x.it_ != y.it_
```

<a id="sym-299061"></a>

## google::protobuf::internal::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1560 · function

```
bool google::protobuf::internal::operator <(const iterator & x,const iterator & y)
```

Результат определяет оператор < для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1560–1562

```
1561 Возвращает x.it_ < y.it_
```

<a id="sym-299062"></a>

## google::protobuf::internal::operator <=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1563 · function

```
bool google::protobuf::internal::operator <=(const iterator & x,const iterator & y)
```

Результат определяет оператор <= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1563–1565

```
1564 Возвращает x.it_ <= y.it_
```

<a id="sym-299063"></a>

## google::protobuf::internal::operator >

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1566 · function

```
bool google::protobuf::internal::operator >(const iterator & x,const iterator & y)
```

Результат определяет оператор > для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1566–1568

```
1567 Возвращает x.it_ > y.it_
```

<a id="sym-299064"></a>

## google::protobuf::internal::operator >=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1569 · function

```
bool google::protobuf::internal::operator >=(const iterator & x,const iterator & y)
```

Результат определяет оператор >= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1569–1571

```
1570 Возвращает x.it_ >= y.it_
```

<a id="sym-299065"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator +=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1574 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator +=(difference_type d)
```

Границы Ctags · строки 1574–1577

```
1575 Обновляет it_ операцией += с d
1576 Возвращает *this
```

<a id="sym-299066"></a>

## google::protobuf::internal::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1578 · function

```
iterator google::protobuf::internal::operator +(iterator it,const difference_type d)
```

AST · строки 1578–1581

```
1579 Обновляет it операцией += с d
1580 Возвращает it
```

<a id="sym-299067"></a>

## google::protobuf::internal::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1582 · function

```
iterator google::protobuf::internal::operator +(const difference_type d,iterator it)
```

AST · строки 1582–1585

```
1583 Обновляет it операцией += с d
1584 Возвращает it
```

<a id="sym-299068"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator -=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1586 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator -=(difference_type d)
```

Границы Ctags · строки 1586–1589

```
1587 Обновляет it_ операцией -= с d
1588 Возвращает *this
```

<a id="sym-299069"></a>

## google::protobuf::internal::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1590 · function

```
iterator google::protobuf::internal::operator -(iterator it,difference_type d)
```

AST · строки 1590–1593

```
1591 Обновляет it операцией -= с d
1592 Возвращает it
```

<a id="sym-299070"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1596 · function

```
reference google::protobuf::internal::RepeatedPtrIterator::operator [](difference_type d) const
```

AST · строки 1596–1596

```
1596 Возвращает *(*this + d)
```

<a id="sym-299071"></a>

## google::protobuf::internal::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1599 · function

```
difference_type google::protobuf::internal::operator -(iterator it1,iterator it2)
```

AST · строки 1599–1601

```
1600 Возвращает it1.it_ - it2.it_
```

<a id="sym-299072"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1628 · function

```
google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator()
```

AST · строки 1628–1628

```
1628 Инициализирует — : it_(nullptr)
1628 Пустое тело функции.
```

<a id="sym-299073"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1629 · function

```
google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator(VoidPtr * it)
```

AST · строки 1629–1629

```
1629 Инициализирует — : it_(it)
1629 Пустое тело функции.
```

<a id="sym-299074"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1638 · function

```
google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator(const RepeatedPtrOverPtrsIterator<OtherElement,OtherVoidPtr> & other)
```

AST · строки 1638–1640

```
1640 Инициализирует — : it_(other.it_)
1640 Пустое тело функции.
```

<a id="sym-299075"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1643 · function

```
reference google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator *() const
```

AST · строки 1643–1643

```
1643 Возвращает *reinterpret_cast<Element*>(it_)
```

<a id="sym-299076"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1644 · function

```
pointer google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ->() const
```

AST с фрагментами · строки 1644–1644

```
1644 Возвращает &(operator*())
```

<a id="sym-299077"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1647 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++()
```

Границы Ctags · строки 1647–1650

```
1648 Операция — ++it_
1649 Возвращает *this
```

<a id="sym-299078"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1651 · function

```
iterator google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1651–1651

```
1651 Возвращает iterator(it_++)
```

<a id="sym-299079"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1652 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --()
```

Границы Ctags · строки 1652–1655

```
1653 Операция — --it_
1654 Возвращает *this
```

<a id="sym-299080"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1656 · function

```
iterator google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --(int)
```

Возвращает результат iterator с аргументами it_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1656–1656

```
1656 Возвращает iterator(it_--)
```

<a id="sym-299081"></a>

## google::protobuf::internal::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1659 · function

```
bool google::protobuf::internal::operator ==(const iterator & x,const iterator & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1659–1661

```
1660 Возвращает x.it_ == y.it_
```

<a id="sym-299082"></a>

## google::protobuf::internal::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1662 · function

```
bool google::protobuf::internal::operator !=(const iterator & x,const iterator & y)
```

Результат определяет оператор != для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1662–1664

```
1663 Возвращает x.it_ != y.it_
```

<a id="sym-299083"></a>

## google::protobuf::internal::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1667 · function

```
bool google::protobuf::internal::operator <(const iterator & x,const iterator & y)
```

Результат определяет оператор < для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1667–1669

```
1668 Возвращает x.it_ < y.it_
```

<a id="sym-299084"></a>

## google::protobuf::internal::operator <=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1670 · function

```
bool google::protobuf::internal::operator <=(const iterator & x,const iterator & y)
```

Результат определяет оператор <= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1670–1672

```
1671 Возвращает x.it_ <= y.it_
```

<a id="sym-299085"></a>

## google::protobuf::internal::operator >

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1673 · function

```
bool google::protobuf::internal::operator >(const iterator & x,const iterator & y)
```

Результат определяет оператор > для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1673–1675

```
1674 Возвращает x.it_ > y.it_
```

<a id="sym-299086"></a>

## google::protobuf::internal::operator >=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1676 · function

```
bool google::protobuf::internal::operator >=(const iterator & x,const iterator & y)
```

Результат определяет оператор >= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1676–1678

```
1677 Возвращает x.it_ >= y.it_
```

<a id="sym-299087"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator +=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1681 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator +=(difference_type d)
```

Границы Ctags · строки 1681–1684

```
1682 Обновляет it_ операцией += с d
1683 Возвращает *this
```

<a id="sym-299088"></a>

## google::protobuf::internal::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1685 · function

```
iterator google::protobuf::internal::operator +(iterator it,difference_type d)
```

AST · строки 1685–1688

```
1686 Обновляет it операцией += с d
1687 Возвращает it
```

<a id="sym-299089"></a>

## google::protobuf::internal::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1689 · function

```
iterator google::protobuf::internal::operator +(difference_type d,iterator it)
```

AST · строки 1689–1692

```
1690 Обновляет it операцией += с d
1691 Возвращает it
```

<a id="sym-299090"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator -=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1693 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator -=(difference_type d)
```

Границы Ctags · строки 1693–1696

```
1694 Обновляет it_ операцией -= с d
1695 Возвращает *this
```

<a id="sym-299091"></a>

## google::protobuf::internal::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1697 · function

```
iterator google::protobuf::internal::operator -(iterator it,difference_type d)
```

AST · строки 1697–1700

```
1698 Обновляет it операцией -= с d
1699 Возвращает it
```

<a id="sym-299092"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1703 · function

```
reference google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator [](difference_type d) const
```

AST · строки 1703–1703

```
1703 Возвращает *(*this + d)
```

<a id="sym-299093"></a>

## google::protobuf::internal::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1706 · function

```
difference_type google::protobuf::internal::operator -(iterator it1,iterator it2)
```

AST · строки 1706–1708

```
1707 Возвращает it1.it_ - it2.it_
```

<a id="sym-299094"></a>

## google::protobuf::RepeatedPtrField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1722 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::begin()
```

AST · строки 1722–1724

```
1723 Возвращает iterator(raw_data())
```

<a id="sym-299095"></a>

## google::protobuf::RepeatedPtrField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1727 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::begin() const
```

AST · строки 1727–1729

```
1728 Возвращает iterator(raw_data())
```

<a id="sym-299096"></a>

## google::protobuf::RepeatedPtrField::cbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1732 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1732–1734

```
1733 Возвращает begin()
```

<a id="sym-299097"></a>

## google::protobuf::RepeatedPtrField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1737 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::end()
```

AST · строки 1737–1739

```
1738 Возвращает iterator(raw_data() + size())
```

<a id="sym-299098"></a>

## google::protobuf::RepeatedPtrField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1742 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::end() const
```

AST · строки 1742–1744

```
1743 Возвращает iterator(raw_data() + size())
```

<a id="sym-299099"></a>

## google::protobuf::RepeatedPtrField::cend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1747 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1747–1749

```
1748 Возвращает end()
```

<a id="sym-299100"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1753 · function

```
RepeatedPtrField<Element>::pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin()
```

AST · строки 1753–1755

```
1754 Возвращает pointer_iterator(raw_mutable_data())
```

<a id="sym-299101"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1758 · function

```
RepeatedPtrField<Element>::const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin() const
```

AST · строки 1758–1760

```
1759 Возвращает const_pointer_iterator(const_cast<const void* const*>(raw_data()))
```

<a id="sym-299102"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1763 · function

```
RepeatedPtrField<Element>::pointer_iterator google::protobuf::RepeatedPtrField::pointer_end()
```

AST · строки 1763–1765

```
1764 Возвращает pointer_iterator(raw_mutable_data() + size())
```

<a id="sym-299103"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1768 · function

```
RepeatedPtrField<Element>::const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_end() const
```

AST · строки 1768–1771

```
1769 Возвращает const_pointer_iterator( const_cast<const void* const*>(raw_data() + size()))
```

<a id="sym-299104"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::RepeatedPtrFieldBackInsertIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1794 · function

```
google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::RepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1794–1795

```
1795 Инициализирует — : field_(mutable_field)
1795 Пустое тело функции.
```

<a id="sym-299105"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1796 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =(const T & value)
```

Границы Ctags · строки 1796–1799

```
1797 Записывает в *field_->Add() значение value
1798 Возвращает *this
```

<a id="sym-299106"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1800 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =(const T * const ptr_to_value)
```

Границы Ctags · строки 1800–1804

```
1802 Записывает в *field_->Add() значение *ptr_to_value
1803 Возвращает *this
```

<a id="sym-299107"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1805 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =(T && value)
```

Границы Ctags · строки 1805–1808

```
1806 Записывает в *field_->Add() значение std::move(value)
1807 Возвращает *this
```

<a id="sym-299108"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1809 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1809–1809

```
1809 Возвращает *this
```

<a id="sym-299109"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1810 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1810–1810

```
1810 Возвращает *this
```

<a id="sym-299110"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1811 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1811–1813

```
1812 Возвращает *this
```

<a id="sym-299111"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::AllocatedRepeatedPtrFieldBackInsertIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1830 · function

```
google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::AllocatedRepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1830–1832

```
1832 Инициализирует — : field_(mutable_field)
1832 Пустое тело функции.
```

<a id="sym-299112"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1833 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator =(T * const ptr_to_value)
```

Границы Ctags · строки 1833–1837

```
1835 Вызывает field_->AddAllocated(ptr_to_value)
1836 Возвращает *this
```

<a id="sym-299113"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1838 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1838–1838

```
1838 Возвращает *this
```

<a id="sym-299114"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1839 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1839–1839

```
1839 Возвращает *this
```

<a id="sym-299115"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1840 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1840–1842

```
1841 Возвращает *this
```

<a id="sym-299116"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1859 · function

```
google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1859–1861

```
1861 Инициализирует — : field_(mutable_field)
1861 Пустое тело функции.
```

<a id="sym-299117"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1862 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator =(T const * const ptr_to_value)
```

Границы Ctags · строки 1862–1866

```
1864 Вызывает field_->UnsafeArenaAddAllocated(const_cast<T*>(ptr_to_value))
1865 Возвращает *this
```

<a id="sym-299118"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1867 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1867–1869

```
1868 Возвращает *this
```

<a id="sym-299119"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1870 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1870–1872

```
1871 Возвращает *this
```

<a id="sym-299120"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1873 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1873–1876

```
1875 Возвращает *this
```

<a id="sym-299121"></a>

## google::protobuf::RepeatedPtrFieldBackInserter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1887 · function

```
internal::RepeatedPtrFieldBackInsertIterator<T> google::protobuf::RepeatedPtrFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1887–1890

```
1889 Возвращает internal::RepeatedPtrFieldBackInsertIterator<T>(mutable_field)
```

<a id="sym-299122"></a>

## google::protobuf::RepeatedFieldBackInserter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1896 · function

```
internal::RepeatedPtrFieldBackInsertIterator<T> google::protobuf::RepeatedFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1896–1899

```
1898 Возвращает internal::RepeatedPtrFieldBackInsertIterator<T>(mutable_field)
```

<a id="sym-299123"></a>

## google::protobuf::AllocatedRepeatedPtrFieldBackInserter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1906 · function

```
internal::AllocatedRepeatedPtrFieldBackInsertIterator<T> google::protobuf::AllocatedRepeatedPtrFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1906–1910

```
1908 Возвращает internal::AllocatedRepeatedPtrFieldBackInsertIterator<T>( mutable_field)
```

<a id="sym-299124"></a>

## google::protobuf::UnsafeArenaAllocatedRepeatedPtrFieldBackInserter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1925 · function

```
internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> google::protobuf::UnsafeArenaAllocatedRepeatedPtrFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1925–1929

```
1927 Возвращает internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>( mutable_field)
```

<a id="sym-299125"></a>

## google::protobuf::Service::Service

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 136 · function

```
google::protobuf::Service::Service()
```

AST · строки 136–136

```
136 Пустое тело функции.
```

<a id="sym-299126"></a>

## google::protobuf::Service::~Service

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 137 · prototype

```
google::protobuf::Service::~Service()
```

Реализация для этой записи пока не установлена.

<a id="sym-299127"></a>

## google::protobuf::Service::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 145 · prototype

```
const ServiceDescriptor * google::protobuf::Service::GetDescriptor()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299128"></a>

## google::protobuf::Service::CallMethod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 172 · prototype

```
void google::protobuf::Service::CallMethod(const MethodDescriptor * method,RpcController * controller,const Message * request,Message * response,Closure * done)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299129"></a>

## google::protobuf::Service::GetRequestPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 189 · prototype

```
const Message & google::protobuf::Service::GetRequestPrototype(const MethodDescriptor * method) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299130"></a>

## google::protobuf::Service::GetResponsePrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 191 · prototype

```
const Message & google::protobuf::Service::GetResponsePrototype(const MethodDescriptor * method) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299131"></a>

## google::protobuf::Service::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 195 · prototype

```
google::protobuf::Service::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Service)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299132"></a>

## google::protobuf::RpcController::RpcController

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 208 · function

```
google::protobuf::RpcController::RpcController()
```

AST · строки 208–208

```
208 Пустое тело функции.
```

<a id="sym-299133"></a>

## google::protobuf::RpcController::~RpcController

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 209 · prototype

```
google::protobuf::RpcController::~RpcController()
```

Реализация для этой записи пока не установлена.

<a id="sym-299134"></a>

## google::protobuf::RpcController::Reset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 217 · prototype

```
void google::protobuf::RpcController::Reset()
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299135"></a>

## google::protobuf::RpcController::Failed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 223 · prototype

```
bool google::protobuf::RpcController::Failed() const
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299136"></a>

## google::protobuf::RpcController::ErrorText

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 226 · prototype

```
std::string google::protobuf::RpcController::ErrorText() const
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299137"></a>

## google::protobuf::RpcController::StartCancel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 233 · prototype

```
void google::protobuf::RpcController::StartCancel()
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299138"></a>

## google::protobuf::RpcController::SetFailed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 244 · prototype

```
void google::protobuf::RpcController::SetFailed(const std::string & reason)
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299139"></a>

## google::protobuf::RpcController::IsCanceled

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 249 · prototype

```
bool google::protobuf::RpcController::IsCanceled() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299140"></a>

## google::protobuf::RpcController::NotifyOnCancel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 258 · prototype

```
void google::protobuf::RpcController::NotifyOnCancel(Closure * callback)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299141"></a>

## google::protobuf::RpcController::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 261 · prototype

```
google::protobuf::RpcController::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(RpcController)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299142"></a>

## google::protobuf::RpcChannel::RpcChannel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 274 · function

```
google::protobuf::RpcChannel::RpcChannel()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-299143"></a>

## google::protobuf::RpcChannel::~RpcChannel

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 275 · prototype

```
google::protobuf::RpcChannel::~RpcChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-299144"></a>

## google::protobuf::RpcChannel::CallMethod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 282 · prototype

```
void google::protobuf::RpcChannel::CallMethod(const MethodDescriptor * method,RpcController * controller,const Message * request,Message * response,Closure * done)
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299145"></a>

## google::protobuf::RpcChannel::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/service.h, строка 287 · prototype

```
google::protobuf::RpcChannel::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(RpcChannel)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299146"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 53 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::SourceContext * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-299147"></a>

## SourceContext::SourceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 62 · function

```
SourceContext::SourceContext()
```

AST · строки 62–62

```
62 Инициализирует — : SourceContext(nullptr)
62 Пустое тело функции.
```

<a id="sym-299148"></a>

## SourceContext::SourceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 64 · prototype

```
PROTOBUF_CONSTEXPR SourceContext::SourceContext(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-299149"></a>

## SourceContext::SourceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 66 · prototype

```
SourceContext::SourceContext(const SourceContext & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299150"></a>

## SourceContext::SourceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 67 · function

```
SourceContext::SourceContext(SourceContext && from)
```

AST · строки 67–70

```
68 Инициализирует — : SourceContext()
69 Записывает в *this значение ::std::move(from)
```

<a id="sym-299151"></a>

## SourceContext::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 72 · function

```
SourceContext & SourceContext::operator =(const SourceContext & from)
```

Границы Ctags · строки 72–75

```
73 Вызывает CopyFrom(from)
74 Возвращает *this
```

<a id="sym-299152"></a>

## SourceContext::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 76 · function

```
SourceContext & SourceContext::operator =(SourceContext && from)
```

Границы Ctags с фрагментами · строки 76–88

```
77 Если (this == &from)
77   Возвращает *this
78 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
83   Вызывает InternalSwap(&from)
84 Иначе
85   Вызывает CopyFrom(from)
87 Возвращает *this
```

<a id="sym-299153"></a>

## SourceContext::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 90 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * SourceContext::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–92

```
91 Возвращает GetDescriptor()
```

<a id="sym-299154"></a>

## SourceContext::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 93 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * SourceContext::GetDescriptor()
```

AST · строки 93–95

```
94 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-299155"></a>

## SourceContext::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 96 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * SourceContext::GetReflection()
```

AST · строки 96–98

```
97 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-299156"></a>

## SourceContext::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 99 · function

```
const SourceContext & SourceContext::default_instance()
```

Границы Ctags · строки 99–101

```
100 Возвращает *internal_default_instance()
```

<a id="sym-299157"></a>

## SourceContext::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 102 · function

```
const SourceContext * SourceContext::internal_default_instance()
```

AST · строки 102–105

```
103 Возвращает reinterpret_cast<const SourceContext*>( &_SourceContext_default_instance_)
```

<a id="sym-299158"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 109 · function

```
void swap(SourceContext & a,SourceContext & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 109–111

```
110 Вызывает a.Swap(&b)
```

<a id="sym-299159"></a>

## SourceContext::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 112 · function

```
void SourceContext::Swap(SourceContext * other)
```

Текст тела в диапазоне Ctags · строки 112–124

```
113 Условие в исходнике — if (other == this) return;
114 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
115 Условие в исходнике — if (GetOwningArena() != nullptr &&
116 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
117 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
118 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
119 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
120 Строка реализации — InternalSwap(other);
121 Строка реализации — } else {
122 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-299160"></a>

## SourceContext::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 125 · function

```
void SourceContext::UnsafeArenaSwap(SourceContext * other)
```

AST · строки 125–129

```
126 Если (other == this)
126   Завершает вызов без значения
127 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
128 Вызывает InternalSwap(other)
```

<a id="sym-299161"></a>

## SourceContext::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 133 · function

```
SourceContext * SourceContext::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 133–135

```
134 Возвращает CreateMaybeMessage<SourceContext>(arena)
```

<a id="sym-299162"></a>

## SourceContext::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 137 · prototype

```
void SourceContext::CopyFrom(const SourceContext & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 73](symbols-0300.md#sym-299151) · [строка 85](symbols-0300.md#sym-299152)

<a id="sym-299163"></a>

## SourceContext::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 139 · prototype

```
void SourceContext::MergeFrom(const SourceContext & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299164"></a>

## SourceContext::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 141 · prototype

```
void SourceContext::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299165"></a>

## SourceContext::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 143 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void SourceContext::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-299166"></a>

## SourceContext::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 144 · prototype

```
bool SourceContext::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299167"></a>

## SourceContext::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 146 · prototype

```
size_t SourceContext::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299168"></a>

## SourceContext::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 147 · prototype

```
const char * SourceContext::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-299169"></a>

## SourceContext::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 148 · prototype

```
uint8_t * SourceContext::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299170"></a>

## SourceContext::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 150 · function

```
int SourceContext::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает _cached_size_.Get()
```

<a id="sym-299171"></a>

## SourceContext::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 153 · prototype

```
void SourceContext::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299172"></a>

## SourceContext::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 154 · prototype

```
void SourceContext::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299173"></a>

## SourceContext::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 155 · prototype

```
void SourceContext::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299174"></a>

## SourceContext::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 156 · prototype

```
void SourceContext::InternalSwap(SourceContext * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 83](symbols-0300.md#sym-299152) · [строка 128](symbols-0300.md#sym-299160)

<a id="sym-299175"></a>

## SourceContext::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 160 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece SourceContext::FullMessageName()
```

AST · строки 160–162

```
161 Возвращает "google.protobuf.SourceContext"
```

<a id="sym-299176"></a>

## SourceContext::SourceContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 164 · prototype

```
SourceContext::SourceContext(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-299177"></a>

## SourceContext::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 169 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * SourceContext::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299178"></a>

## SourceContext::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 171 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata SourceContext::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299179"></a>

## SourceContext::clear_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 181 · prototype

```
void SourceContext::clear_file_name()
```

[Разбор связанной реализации](symbols-0300.md#sym-299188)

Комментарий исходника

```
string file_name = 1;
```

<a id="sym-299180"></a>

## SourceContext::file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 182 · prototype

```
const std::string & SourceContext::file_name() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299189)

<a id="sym-299181"></a>

## SourceContext::set_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 184 · prototype

```
void SourceContext::set_file_name(ArgT0 && arg0,ArgT...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-299182"></a>

## SourceContext::mutable_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 185 · prototype

```
std::string * SourceContext::mutable_file_name()
```

[Разбор связанной реализации](symbols-0300.md#sym-299191)

<a id="sym-299183"></a>

## SourceContext::release_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 186 · prototype

```
PROTOBUF_NODISCARD std::string * SourceContext::release_file_name()
```

Реализация для этой записи пока не установлена.

<a id="sym-299184"></a>

## SourceContext::set_allocated_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 187 · prototype

```
void SourceContext::set_allocated_file_name(std::string * file_name)
```

[Разбор связанной реализации](symbols-0300.md#sym-299196)

<a id="sym-299185"></a>

## SourceContext::_internal_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 189 · prototype

```
const std::string & SourceContext::_internal_file_name() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299192)

<a id="sym-299186"></a>

## SourceContext::_internal_set_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 190 · prototype

```
PROTOBUF_ALWAYS_INLINE void SourceContext::_internal_set_file_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299187"></a>

## SourceContext::_internal_mutable_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 191 · prototype

```
std::string * SourceContext::_internal_mutable_file_name()
```

[Разбор связанной реализации](symbols-0300.md#sym-299194)

<a id="sym-299188"></a>

## SourceContext::clear_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 217 · function

```
void SourceContext::clear_file_name()
```

Передаёт управление file_name_.ClearToEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–219

```
218 Вызывает file_name_.ClearToEmpty()
```

<a id="sym-299189"></a>

## SourceContext::file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 220 · function

```
const std::string & SourceContext::file_name() const
```

Возвращает результат _internal_file_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 220–223

```
222 Возвращает _internal_file_name()
```

<a id="sym-299190"></a>

## SourceContext::set_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 226 · function

```
PROTOBUF_ALWAYS_INLINE void SourceContext::set_file_name(ArgT0 && arg0,ArgT...args)
```

AST · строки 226–230

```
228 Вызывает file_name_.Set(static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-299191"></a>

## SourceContext::mutable_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 231 · function

```
std::string * SourceContext::mutable_file_name()
```

AST · строки 231–235

```
232 Объявляет — std::string* _s = _internal_mutable_file_name();
234 Возвращает _s
```

<a id="sym-299192"></a>

## SourceContext::_internal_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 236 · function

```
const std::string & SourceContext::_internal_file_name() const
```

Возвращает результат file_name_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 236–238

```
237 Возвращает file_name_.Get()
```

<a id="sym-299193"></a>

## SourceContext::_internal_set_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 239 · function

```
void SourceContext::_internal_set_file_name(const std::string & value)
```

AST · строки 239–242

```
241 Вызывает file_name_.Set(value, GetArenaForAllocation())
```

<a id="sym-299194"></a>

## SourceContext::_internal_mutable_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 243 · function

```
std::string * SourceContext::_internal_mutable_file_name()
```

AST · строки 243–246

```
245 Возвращает file_name_.Mutable(GetArenaForAllocation())
```

<a id="sym-299195"></a>

## SourceContext::release_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 247 · function

```
std::string * SourceContext::release_file_name()
```

Возвращает результат file_name_.Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает file_name_.Release()
```

<a id="sym-299196"></a>

## SourceContext::set_allocated_file_name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/source_context.pb.h, строка 251 · function

```
void SourceContext::set_allocated_file_name(std::string * file_name)
```

AST · строки 251–264

```
252 Если (file_name != nullptr)
254 Иначе
257 Вызывает file_name_.SetAllocated(file_name, GetArenaForAllocation())
258 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_DEFAULT_STRING
259   Если (file_name_.IsDefault())
260     Вызывает file_name_.Set("", GetArenaForAllocation())
```

<a id="sym-299197"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 66 · prototype

```
PROTOBUF_NAMESPACE_CLOSE PROTOBUF_NAMESPACE_OPEN PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::ListValue * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-299198"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 67 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Struct * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-299199"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 68 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Struct_FieldsEntry_DoNotUse * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-299200"></a>

## Arena::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 69 · prototype

```
PROTOBUF_EXPORT::PROTOBUF_NAMESPACE_ID::Value * Arena::CreateMaybeMessage(Arena *)
```

Реализация для этой записи пока не установлена.

<a id="sym-299201"></a>

## NullValue_IsValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 78 · prototype

```
PROTOBUF_EXPORT bool NullValue_IsValid(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299202"></a>

## NullValue_descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 83 · prototype

```
PROTOBUF_EXPORT const::PROTOBUF_NAMESPACE_ID::EnumDescriptor * NullValue_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299203"></a>

## NullValue_Name

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 85 · function

```
const std::string & NullValue_Name(T enum_t_value)
```

Границы Ctags · строки 85–91

```
86 Операция — static_assert(::std::is_same<T, NullValue>::value || ::std::is_integral<T>::value, "Incorrect type passed to function NullValue_Name.");
89 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::NameOfEnum( NullValue_descriptor(), enum_t_value)
```

<a id="sym-299204"></a>

## NullValue_Parse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 92 · function

```
bool NullValue_Parse(::PROTOBUF_NAMESPACE_ID::ConstStringParam name,NullValue * value)
```

AST · строки 92–96

```
94 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::ParseNamedEnum<NullValue>( NullValue_descriptor(), name, value)
```

<a id="sym-299205"></a>

## Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 108 · prototype

```
Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse()
```

Реализация для этой записи пока не установлена.

<a id="sym-299206"></a>

## Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 109 · prototype

```
PROTOBUF_CONSTEXPR Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-299207"></a>

## Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 111 · prototype

```
Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse(::PROTOBUF_NAMESPACE_ID::Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-299208"></a>

## Struct_FieldsEntry_DoNotUse::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 112 · prototype

```
void Struct_FieldsEntry_DoNotUse::MergeFrom(const Struct_FieldsEntry_DoNotUse & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-299209"></a>

## Struct_FieldsEntry_DoNotUse::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 113 · function

```
const Struct_FieldsEntry_DoNotUse * Struct_FieldsEntry_DoNotUse::internal_default_instance()
```

AST · строки 113–113

```
113 Возвращает reinterpret_cast<const Struct_FieldsEntry_DoNotUse*>(&_Struct_FieldsEntry_DoNotUse_default_instance_)
```

<a id="sym-299210"></a>

## Struct_FieldsEntry_DoNotUse::ValidateKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 114 · function

```
bool Struct_FieldsEntry_DoNotUse::ValidateKey(std::string * s)
```

AST · строки 114–116

```
115 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::WireFormatLite::VerifyUtf8String(s->data(), static_cast<int>(s->size()), ::PROTOBUF_NAMESPACE_ID::internal::WireFormatLite::PARSE, "google.protobuf.Struct.FieldsEntry.key")
```

<a id="sym-299211"></a>

## Struct_FieldsEntry_DoNotUse::ValidateValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 117 · function

```
bool Struct_FieldsEntry_DoNotUse::ValidateValue(void *)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-299212"></a>

## Struct_FieldsEntry_DoNotUse::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 119 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Struct_FieldsEntry_DoNotUse::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299213"></a>

## Struct::Struct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 128 · function

```
Struct::Struct()
```

AST · строки 128–128

```
128 Инициализирует — : Struct(nullptr)
128 Пустое тело функции.
```

<a id="sym-299214"></a>

## Struct::Struct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 130 · prototype

```
PROTOBUF_CONSTEXPR Struct::Struct(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-299215"></a>

## Struct::Struct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 132 · prototype

```
Struct::Struct(const Struct & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299216"></a>

## Struct::Struct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 133 · function

```
Struct::Struct(Struct && from)
```

AST · строки 133–136

```
134 Инициализирует — : Struct()
135 Записывает в *this значение ::std::move(from)
```

<a id="sym-299217"></a>

## Struct::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 138 · function

```
Struct & Struct::operator =(const Struct & from)
```

Границы Ctags · строки 138–141

```
139 Вызывает CopyFrom(from)
140 Возвращает *this
```

<a id="sym-299218"></a>

## Struct::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 142 · function

```
Struct & Struct::operator =(Struct && from)
```

Границы Ctags с фрагментами · строки 142–154

```
143 Если (this == &from)
143   Возвращает *this
144 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
149   Вызывает InternalSwap(&from)
150 Иначе
151   Вызывает CopyFrom(from)
153 Возвращает *this
```

<a id="sym-299219"></a>

## Struct::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 156 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Struct::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–158

```
157 Возвращает GetDescriptor()
```

<a id="sym-299220"></a>

## Struct::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 159 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Struct::GetDescriptor()
```

AST · строки 159–161

```
160 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-299221"></a>

## Struct::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 162 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Struct::GetReflection()
```

AST · строки 162–164

```
163 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-299222"></a>

## Struct::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 165 · function

```
const Struct & Struct::default_instance()
```

Границы Ctags · строки 165–167

```
166 Возвращает *internal_default_instance()
```

<a id="sym-299223"></a>

## Struct::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 168 · function

```
const Struct * Struct::internal_default_instance()
```

AST · строки 168–171

```
169 Возвращает reinterpret_cast<const Struct*>( &_Struct_default_instance_)
```

<a id="sym-299224"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 175 · function

```
void swap(Struct & a,Struct & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 175–177

```
176 Вызывает a.Swap(&b)
```

<a id="sym-299225"></a>

## Struct::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 178 · function

```
void Struct::Swap(Struct * other)
```

Текст тела в диапазоне Ctags · строки 178–190

```
179 Условие в исходнике — if (other == this) return;
180 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
181 Условие в исходнике — if (GetOwningArena() != nullptr &&
182 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
183 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
184 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
185 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
186 Строка реализации — InternalSwap(other);
187 Строка реализации — } else {
188 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-299226"></a>

## Struct::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 191 · function

```
void Struct::UnsafeArenaSwap(Struct * other)
```

AST · строки 191–195

```
192 Если (other == this)
192   Завершает вызов без значения
193 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
194 Вызывает InternalSwap(other)
```

<a id="sym-299227"></a>

## Struct::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 199 · function

```
Struct * Struct::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 199–201

```
200 Возвращает CreateMaybeMessage<Struct>(arena)
```

<a id="sym-299228"></a>

## Struct::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 203 · prototype

```
void Struct::CopyFrom(const Struct & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 139](symbols-0300.md#sym-299217) · [строка 151](symbols-0300.md#sym-299218)

<a id="sym-299229"></a>

## Struct::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 205 · prototype

```
void Struct::MergeFrom(const Struct & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299230"></a>

## Struct::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 207 · prototype

```
void Struct::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299231"></a>

## Struct::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 209 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Struct::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-299232"></a>

## Struct::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 210 · prototype

```
bool Struct::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299233"></a>

## Struct::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 212 · prototype

```
size_t Struct::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299234"></a>

## Struct::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 213 · prototype

```
const char * Struct::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-299235"></a>

## Struct::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 214 · prototype

```
uint8_t * Struct::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299236"></a>

## Struct::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 216 · function

```
int Struct::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает _cached_size_.Get()
```

<a id="sym-299237"></a>

## Struct::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 219 · prototype

```
void Struct::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299238"></a>

## Struct::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 220 · prototype

```
void Struct::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299239"></a>

## Struct::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 221 · prototype

```
void Struct::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299240"></a>

## Struct::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 222 · prototype

```
void Struct::InternalSwap(Struct * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 149](symbols-0300.md#sym-299218) · [строка 194](symbols-0300.md#sym-299226)

<a id="sym-299241"></a>

## Struct::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 226 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Struct::FullMessageName()
```

AST · строки 226–228

```
227 Возвращает "google.protobuf.Struct"
```

<a id="sym-299242"></a>

## Struct::Struct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 230 · prototype

```
Struct::Struct(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-299243"></a>

## Struct::ArenaDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 233 · prototype

```
void Struct::ArenaDtor(void * object)
```

Реализация для этой записи пока не установлена.

<a id="sym-299244"></a>

## Struct::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 237 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Struct::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299245"></a>

## Struct::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 239 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Struct::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299246"></a>

## Struct::fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 250 · prototype

```
int Struct::fields_size() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299393)

Комментарий исходника

```
map<string, .google.protobuf.Value> fields = 1;
```

<a id="sym-299247"></a>

## Struct::_internal_fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 252 · prototype

```
int Struct::_internal_fields_size() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299392)

<a id="sym-299248"></a>

## Struct::clear_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 254 · prototype

```
void Struct::clear_fields()
```

[Разбор связанной реализации](symbols-0300.md#sym-299394)

<a id="sym-299249"></a>

## Struct::_internal_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 257 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> & Struct::_internal_fields() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299395)

<a id="sym-299250"></a>

## Struct::_internal_mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 259 · prototype

```
::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> * Struct::_internal_mutable_fields()
```

[Разбор связанной реализации](symbols-0300.md#sym-299397)

<a id="sym-299251"></a>

## Struct::fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 262 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> & Struct::fields() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299396)

<a id="sym-299252"></a>

## Struct::mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 264 · prototype

```
::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> * Struct::mutable_fields()
```

[Разбор связанной реализации](symbols-0300.md#sym-299398)

<a id="sym-299253"></a>

## Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 286 · function

```
Value::Value()
```

AST · строки 286–286

```
286 Инициализирует — : Value(nullptr)
286 Пустое тело функции.
```

<a id="sym-299254"></a>

## Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 288 · prototype

```
PROTOBUF_CONSTEXPR Value::Value(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-299255"></a>

## Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 290 · prototype

```
Value::Value(const Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299256"></a>

## Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 291 · function

```
Value::Value(Value && from)
```

AST · строки 291–294

```
292 Инициализирует — : Value()
293 Записывает в *this значение ::std::move(from)
```

<a id="sym-299257"></a>

## Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 296 · function

```
Value & Value::operator =(const Value & from)
```

Границы Ctags · строки 296–299

```
297 Вызывает CopyFrom(from)
298 Возвращает *this
```

<a id="sym-299258"></a>

## Value::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 300 · function

```
Value & Value::operator =(Value && from)
```

Границы Ctags с фрагментами · строки 300–312

```
301 Если (this == &from)
301   Возвращает *this
302 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
307   Вызывает InternalSwap(&from)
308 Иначе
309   Вызывает CopyFrom(from)
311 Возвращает *this
```

<a id="sym-299259"></a>

## Value::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 314 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–316

```
315 Возвращает GetDescriptor()
```

<a id="sym-299260"></a>

## Value::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 317 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * Value::GetDescriptor()
```

AST · строки 317–319

```
318 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-299261"></a>

## Value::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 320 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * Value::GetReflection()
```

AST · строки 320–322

```
321 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-299262"></a>

## Value::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 323 · function

```
const Value & Value::default_instance()
```

Границы Ctags · строки 323–325

```
324 Возвращает *internal_default_instance()
```

<a id="sym-299263"></a>

## Value::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 336 · function

```
const Value * Value::internal_default_instance()
```

AST · строки 336–339

```
337 Возвращает reinterpret_cast<const Value*>( &_Value_default_instance_)
```

<a id="sym-299264"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 343 · function

```
void swap(Value & a,Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 343–345

```
344 Вызывает a.Swap(&b)
```

<a id="sym-299265"></a>

## Value::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 346 · function

```
void Value::Swap(Value * other)
```

Текст тела в диапазоне Ctags · строки 346–358

```
347 Условие в исходнике — if (other == this) return;
348 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
349 Условие в исходнике — if (GetOwningArena() != nullptr &&
350 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
351 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
352 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
353 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
354 Строка реализации — InternalSwap(other);
355 Строка реализации — } else {
356 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-299266"></a>

## Value::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 359 · function

```
void Value::UnsafeArenaSwap(Value * other)
```

AST · строки 359–363

```
360 Если (other == this)
360   Завершает вызов без значения
361 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
362 Вызывает InternalSwap(other)
```

<a id="sym-299267"></a>

## Value::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 367 · function

```
Value * Value::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 367–369

```
368 Возвращает CreateMaybeMessage<Value>(arena)
```

<a id="sym-299268"></a>

## Value::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 371 · prototype

```
void Value::CopyFrom(const Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 297](symbols-0300.md#sym-299257) · [строка 309](symbols-0300.md#sym-299258)

<a id="sym-299269"></a>

## Value::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 373 · prototype

```
void Value::MergeFrom(const Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299270"></a>

## Value::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 375 · prototype

```
void Value::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299271"></a>

## Value::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 377 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-299272"></a>

## Value::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 378 · prototype

```
bool Value::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299273"></a>

## Value::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 380 · prototype

```
size_t Value::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299274"></a>

## Value::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 381 · prototype

```
const char * Value::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-299275"></a>

## Value::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 382 · prototype

```
uint8_t * Value::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299276"></a>

## Value::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 384 · function

```
int Value::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–384

```
384 Возвращает _cached_size_.Get()
```

<a id="sym-299277"></a>

## Value::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 387 · prototype

```
void Value::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299278"></a>

## Value::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 388 · prototype

```
void Value::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299279"></a>

## Value::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 389 · prototype

```
void Value::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299280"></a>

## Value::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 390 · prototype

```
void Value::InternalSwap(Value * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 307](symbols-0300.md#sym-299258) · [строка 362](symbols-0300.md#sym-299266)

<a id="sym-299281"></a>

## Value::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 394 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece Value::FullMessageName()
```

AST · строки 394–396

```
395 Возвращает "google.protobuf.Value"
```

<a id="sym-299282"></a>

## Value::Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 398 · prototype

```
Value::Value(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-299283"></a>

## Value::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 403 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299284"></a>

## Value::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 405 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299285"></a>

## Value::has_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 420 · prototype

```
bool Value::has_null_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299400)

Комментарий исходника

```
.google.protobuf.NullValue null_value = 1;
```

<a id="sym-299286"></a>

## Value::_internal_has_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 422 · prototype

```
bool Value::_internal_has_null_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299399)

<a id="sym-299287"></a>

## Value::clear_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 424 · prototype

```
void Value::clear_null_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299402)

<a id="sym-299288"></a>

## Value::null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 425 · prototype

```
::PROTOBUF_NAMESPACE_ID::NullValue Value::null_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299404)

<a id="sym-299289"></a>

## Value::set_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 426 · prototype

```
void Value::set_null_value(::PROTOBUF_NAMESPACE_ID::NullValue value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299406)

<a id="sym-299290"></a>

## Value::_internal_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 428 · prototype

```
::PROTOBUF_NAMESPACE_ID::NullValue Value::_internal_null_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299403)

<a id="sym-299291"></a>

## Value::_internal_set_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 429 · prototype

```
void Value::_internal_set_null_value(::PROTOBUF_NAMESPACE_ID::NullValue value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299405)

<a id="sym-299292"></a>

## Value::has_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 433 · prototype

```
bool Value::has_number_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299408)

Комментарий исходника

```
double number_value = 2;
```

<a id="sym-299293"></a>

## Value::_internal_has_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 435 · prototype

```
bool Value::_internal_has_number_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299407)

<a id="sym-299294"></a>

## Value::clear_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 437 · prototype

```
void Value::clear_number_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299410)

<a id="sym-299295"></a>

## Value::number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 438 · prototype

```
double Value::number_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299413)

<a id="sym-299296"></a>

## Value::set_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 439 · prototype

```
void Value::set_number_value(double value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299414)

<a id="sym-299297"></a>

## Value::_internal_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 441 · prototype

```
double Value::_internal_number_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299411)

<a id="sym-299298"></a>

## Value::_internal_set_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 442 · prototype

```
void Value::_internal_set_number_value(double value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299412)

<a id="sym-299299"></a>

## Value::has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 446 · prototype

```
bool Value::has_string_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299416)

Комментарий исходника

```
string string_value = 3;
```

<a id="sym-299300"></a>

## Value::_internal_has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 448 · prototype

```
bool Value::_internal_has_string_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299415)

<a id="sym-299301"></a>

## Value::clear_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 450 · prototype

```
void Value::clear_string_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299418)

<a id="sym-299302"></a>

## Value::string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 451 · prototype

```
const std::string & Value::string_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299419)

<a id="sym-299303"></a>

## Value::set_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 453 · prototype

```
void Value::set_string_value(ArgT0 && arg0,ArgT...args)
```

[Разбор связанной реализации](symbols-0300.md#sym-299420)

<a id="sym-299304"></a>

## Value::mutable_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 454 · prototype

```
std::string * Value::mutable_string_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299421)

<a id="sym-299305"></a>

## Value::release_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 455 · prototype

```
PROTOBUF_NODISCARD std::string * Value::release_string_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-299306"></a>

## Value::set_allocated_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 456 · prototype

```
void Value::set_allocated_string_value(std::string * string_value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299426)

<a id="sym-299307"></a>

## Value::_internal_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 458 · prototype

```
const std::string & Value::_internal_string_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299422)

<a id="sym-299308"></a>

## Value::_internal_set_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 459 · prototype

```
PROTOBUF_ALWAYS_INLINE void Value::_internal_set_string_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299309"></a>

## Value::_internal_mutable_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 460 · prototype

```
std::string * Value::_internal_mutable_string_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299424)

<a id="sym-299310"></a>

## Value::has_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 464 · prototype

```
bool Value::has_bool_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299428)

Комментарий исходника

```
bool bool_value = 4;
```

<a id="sym-299311"></a>

## Value::_internal_has_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 466 · prototype

```
bool Value::_internal_has_bool_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299427)

<a id="sym-299312"></a>

## Value::clear_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 468 · prototype

```
void Value::clear_bool_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299430)

<a id="sym-299313"></a>

## Value::bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 469 · prototype

```
bool Value::bool_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299433)

<a id="sym-299314"></a>

## Value::set_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 470 · prototype

```
void Value::set_bool_value(bool value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299434)

<a id="sym-299315"></a>

## Value::_internal_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 472 · prototype

```
bool Value::_internal_bool_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299431)

<a id="sym-299316"></a>

## Value::_internal_set_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 473 · prototype

```
void Value::_internal_set_bool_value(bool value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299432)

<a id="sym-299317"></a>

## Value::has_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 477 · prototype

```
bool Value::has_struct_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299436)

Комментарий исходника

```
.google.protobuf.Struct struct_value = 5;
```

<a id="sym-299318"></a>

## Value::_internal_has_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 479 · prototype

```
bool Value::_internal_has_struct_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299435)

<a id="sym-299319"></a>

## Value::clear_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 481 · prototype

```
void Value::clear_struct_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299438)

<a id="sym-299320"></a>

## Value::struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 482 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Struct & Value::struct_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299441)

<a id="sym-299321"></a>

## Value::release_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 483 · prototype

```
PROTOBUF_NODISCARD::PROTOBUF_NAMESPACE_ID::Struct * Value::release_struct_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-299322"></a>

## Value::mutable_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 484 · prototype

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::mutable_struct_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299445)

<a id="sym-299323"></a>

## Value::set_allocated_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 485 · prototype

```
void Value::set_allocated_struct_value(::PROTOBUF_NAMESPACE_ID::Struct * struct_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299324"></a>

## Value::_internal_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 487 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Struct & Value::_internal_struct_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299440)

<a id="sym-299325"></a>

## Value::_internal_mutable_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 488 · prototype

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::_internal_mutable_struct_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299444)

<a id="sym-299326"></a>

## Value::unsafe_arena_set_allocated_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 490 · prototype

```
void Value::unsafe_arena_set_allocated_struct_value(::PROTOBUF_NAMESPACE_ID::Struct * struct_value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299443)

<a id="sym-299327"></a>

## Value::unsafe_arena_release_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 492 · prototype

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::unsafe_arena_release_struct_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299442)

<a id="sym-299328"></a>

## Value::has_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 495 · prototype

```
bool Value::has_list_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299447)

Комментарий исходника

```
.google.protobuf.ListValue list_value = 6;
```

<a id="sym-299329"></a>

## Value::_internal_has_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 497 · prototype

```
bool Value::_internal_has_list_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299446)

<a id="sym-299330"></a>

## Value::clear_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 499 · prototype

```
void Value::clear_list_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299449)

<a id="sym-299331"></a>

## Value::list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 500 · prototype

```
const::PROTOBUF_NAMESPACE_ID::ListValue & Value::list_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299452)

<a id="sym-299332"></a>

## Value::release_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 501 · prototype

```
PROTOBUF_NODISCARD::PROTOBUF_NAMESPACE_ID::ListValue * Value::release_list_value()
```

Реализация для этой записи пока не установлена.

<a id="sym-299333"></a>

## Value::mutable_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 502 · prototype

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::mutable_list_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299456)

<a id="sym-299334"></a>

## Value::set_allocated_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 503 · prototype

```
void Value::set_allocated_list_value(::PROTOBUF_NAMESPACE_ID::ListValue * list_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299335"></a>

## Value::_internal_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 505 · prototype

```
const::PROTOBUF_NAMESPACE_ID::ListValue & Value::_internal_list_value() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299451)

<a id="sym-299336"></a>

## Value::_internal_mutable_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 506 · prototype

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::_internal_mutable_list_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299455)

<a id="sym-299337"></a>

## Value::unsafe_arena_set_allocated_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 508 · prototype

```
void Value::unsafe_arena_set_allocated_list_value(::PROTOBUF_NAMESPACE_ID::ListValue * list_value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299454)

<a id="sym-299338"></a>

## Value::unsafe_arena_release_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 510 · prototype

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::unsafe_arena_release_list_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299453)

<a id="sym-299339"></a>

## Value::clear_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 512 · prototype

```
void Value::clear_kind()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 771](symbols-0300.md#sym-299405) · [строка 805](symbols-0300.md#sym-299412) · [строка 842](symbols-0300.md#sym-299420) · [строка 862](symbols-0300.md#sym-299423)

<a id="sym-299340"></a>

## Value::kind_case

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 513 · prototype

```
KindCase Value::kind_case() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299459)

<a id="sym-299341"></a>

## Value::set_has_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 517 · prototype

```
void Value::set_has_null_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299401)

<a id="sym-299342"></a>

## Value::set_has_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 518 · prototype

```
void Value::set_has_number_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299409)

<a id="sym-299343"></a>

## Value::set_has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 519 · prototype

```
void Value::set_has_string_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299417)

<a id="sym-299344"></a>

## Value::set_has_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 520 · prototype

```
void Value::set_has_bool_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299429)

<a id="sym-299345"></a>

## Value::set_has_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 521 · prototype

```
void Value::set_has_struct_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299437)

<a id="sym-299346"></a>

## Value::set_has_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 522 · prototype

```
void Value::set_has_list_value()
```

[Разбор связанной реализации](symbols-0300.md#sym-299448)

<a id="sym-299347"></a>

## Value::has_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 524 · prototype

```
bool Value::has_kind() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299457)

<a id="sym-299348"></a>

## Value::clear_has_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 525 · prototype

```
void Value::clear_has_kind()
```

[Разбор связанной реализации](symbols-0300.md#sym-299458)

<a id="sym-299349"></a>

## Value::KindUnion::KindUnion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 531 · function

```
Value::KindUnion::KindUnion()
```

AST · строки 531–531

```
531 Инициализирует — : _constinit_{}
531 Пустое тело функции.
```

<a id="sym-299350"></a>

## ListValue::ListValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 550 · function

```
ListValue::ListValue()
```

AST · строки 550–550

```
550 Инициализирует — : ListValue(nullptr)
550 Пустое тело функции.
```

<a id="sym-299351"></a>

## ListValue::ListValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 552 · prototype

```
PROTOBUF_CONSTEXPR ListValue::ListValue(::PROTOBUF_NAMESPACE_ID::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-299352"></a>

## ListValue::ListValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 554 · prototype

```
ListValue::ListValue(const ListValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299353"></a>

## ListValue::ListValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 555 · function

```
ListValue::ListValue(ListValue && from)
```

AST · строки 555–558

```
556 Инициализирует — : ListValue()
557 Записывает в *this значение ::std::move(from)
```

<a id="sym-299354"></a>

## ListValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 560 · function

```
ListValue & ListValue::operator =(const ListValue & from)
```

Границы Ctags · строки 560–563

```
561 Вызывает CopyFrom(from)
562 Возвращает *this
```

<a id="sym-299355"></a>

## ListValue::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 564 · function

```
ListValue & ListValue::operator =(ListValue && from)
```

Границы Ctags с фрагментами · строки 564–576

```
565 Если (this == &from)
565   Возвращает *this
566 Если (GetOwningArena() == from.GetOwningArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE && GetOwningArena() != nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
571   Вызывает InternalSwap(&from)
572 Иначе
573   Вызывает CopyFrom(from)
575 Возвращает *this
```

<a id="sym-299356"></a>

## ListValue::descriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 578 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * ListValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–580

```
579 Возвращает GetDescriptor()
```

<a id="sym-299357"></a>

## ListValue::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 581 · function

```
const::PROTOBUF_NAMESPACE_ID::Descriptor * ListValue::GetDescriptor()
```

AST · строки 581–583

```
582 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-299358"></a>

## ListValue::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 584 · function

```
const::PROTOBUF_NAMESPACE_ID::Reflection * ListValue::GetReflection()
```

AST · строки 584–586

```
585 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-299359"></a>

## ListValue::default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 587 · function

```
const ListValue & ListValue::default_instance()
```

Границы Ctags · строки 587–589

```
588 Возвращает *internal_default_instance()
```

<a id="sym-299360"></a>

## ListValue::internal_default_instance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 590 · function

```
const ListValue * ListValue::internal_default_instance()
```

AST · строки 590–593

```
591 Возвращает reinterpret_cast<const ListValue*>( &_ListValue_default_instance_)
```

<a id="sym-299361"></a>

## swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 597 · function

```
void swap(ListValue & a,ListValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 597–599

```
598 Вызывает a.Swap(&b)
```

<a id="sym-299362"></a>

## ListValue::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 600 · function

```
void ListValue::Swap(ListValue * other)
```

Текст тела в диапазоне Ctags · строки 600–612

```
601 Условие в исходнике — if (other == this) return;
602 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
603 Условие в исходнике — if (GetOwningArena() != nullptr &&
604 Строка реализации — GetOwningArena() == other->GetOwningArena()) {
605 Директива препроцессора — #else  // PROTOBUF_FORCE_COPY_IN_SWAP
606 Условие в исходнике — if (GetOwningArena() == other->GetOwningArena()) {
607 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
608 Строка реализации — InternalSwap(other);
609 Строка реализации — } else {
610 Строка реализации — ::PROTOBUF_NAMESPACE_ID::internal::GenericSwap(this, other);
```

<a id="sym-299363"></a>

## ListValue::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 613 · function

```
void ListValue::UnsafeArenaSwap(ListValue * other)
```

AST · строки 613–617

```
614 Если (other == this)
614   Завершает вызов без значения
615 Вызывает GOOGLE_DCHECK(GetOwningArena() == other->GetOwningArena())
616 Вызывает InternalSwap(other)
```

<a id="sym-299364"></a>

## ListValue::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 621 · function

```
ListValue * ListValue::New(::PROTOBUF_NAMESPACE_ID::Arena * arena=nullptr) const
```

AST · строки 621–623

```
622 Возвращает CreateMaybeMessage<ListValue>(arena)
```

<a id="sym-299365"></a>

## ListValue::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 625 · prototype

```
void ListValue::CopyFrom(const ListValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 561](symbols-0300.md#sym-299354) · [строка 573](symbols-0300.md#sym-299355)

<a id="sym-299366"></a>

## ListValue::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 627 · prototype

```
void ListValue::MergeFrom(const ListValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299367"></a>

## ListValue::MergeImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 629 · prototype

```
void ListValue::MergeImpl(::PROTOBUF_NAMESPACE_ID::Message * to,const::PROTOBUF_NAMESPACE_ID::Message & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-299368"></a>

## ListValue::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 631 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void ListValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-299369"></a>

## ListValue::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 632 · prototype

```
bool ListValue::IsInitialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299370"></a>

## ListValue::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 634 · prototype

```
size_t ListValue::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299371"></a>

## ListValue::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 635 · prototype

```
const char * ListValue::_InternalParse(const char * ptr,::PROTOBUF_NAMESPACE_ID::internal::ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-299372"></a>

## ListValue::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 636 · prototype

```
uint8_t * ListValue::_InternalSerialize(uint8_t * target,::PROTOBUF_NAMESPACE_ID::io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299373"></a>

## ListValue::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 638 · function

```
int ListValue::GetCachedSize() const
```

Возвращает результат _cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–638

```
638 Возвращает _cached_size_.Get()
```

<a id="sym-299374"></a>

## ListValue::SharedCtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 641 · prototype

```
void ListValue::SharedCtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299375"></a>

## ListValue::SharedDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 642 · prototype

```
void ListValue::SharedDtor()
```

Реализация для этой записи пока не установлена.

<a id="sym-299376"></a>

## ListValue::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 643 · prototype

```
void ListValue::SetCachedSize(int size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299377"></a>

## ListValue::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 644 · prototype

```
void ListValue::InternalSwap(ListValue * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 571](symbols-0300.md#sym-299355) · [строка 616](symbols-0300.md#sym-299363)

<a id="sym-299378"></a>

## ListValue::FullMessageName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 648 · function

```
::PROTOBUF_NAMESPACE_ID::StringPiece ListValue::FullMessageName()
```

AST · строки 648–650

```
649 Возвращает "google.protobuf.ListValue"
```

<a id="sym-299379"></a>

## ListValue::ListValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 652 · prototype

```
ListValue::ListValue(::PROTOBUF_NAMESPACE_ID::Arena * arena,bool is_message_owned=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-299380"></a>

## ListValue::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 657 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Message::ClassData * ListValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299381"></a>

## ListValue::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 659 · prototype

```
::PROTOBUF_NAMESPACE_ID::Metadata ListValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299382"></a>

## ListValue::values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 669 · prototype

```
int ListValue::values_size() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299461)

Комментарий исходника

```
repeated .google.protobuf.Value values = 1;
```

<a id="sym-299383"></a>

## ListValue::_internal_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 671 · prototype

```
int ListValue::_internal_values_size() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299460)

<a id="sym-299384"></a>

## ListValue::clear_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 673 · prototype

```
void ListValue::clear_values()
```

[Разбор связанной реализации](symbols-0300.md#sym-299462)

<a id="sym-299385"></a>

## ListValue::mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 674 · prototype

```
::PROTOBUF_NAMESPACE_ID::Value * ListValue::mutable_values(int index)
```

[Разбор связанной реализации](symbols-0300.md#sym-299463)

<a id="sym-299386"></a>

## ListValue::mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 676 · prototype

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Value> * ListValue::mutable_values()
```

[Разбор связанной реализации](symbols-0300.md#sym-299464)

<a id="sym-299387"></a>

## ListValue::_internal_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 678 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Value & ListValue::_internal_values(int index) const
```

[Разбор связанной реализации](symbols-0300.md#sym-299465)

<a id="sym-299388"></a>

## ListValue::_internal_add_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 679 · prototype

```
::PROTOBUF_NAMESPACE_ID::Value * ListValue::_internal_add_values()
```

[Разбор связанной реализации](symbols-0300.md#sym-299467)

<a id="sym-299389"></a>

## ListValue::values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 681 · prototype

```
const::PROTOBUF_NAMESPACE_ID::Value & ListValue::values(int index) const
```

[Разбор связанной реализации](symbols-0300.md#sym-299466)

<a id="sym-299390"></a>

## ListValue::add_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 682 · prototype

```
::PROTOBUF_NAMESPACE_ID::Value * ListValue::add_values()
```

[Разбор связанной реализации](symbols-0300.md#sym-299468)

<a id="sym-299391"></a>

## ListValue::values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 684 · prototype

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Value> & ListValue::values() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299469)

<a id="sym-299392"></a>

## Struct::_internal_fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 711 · function

```
int Struct::_internal_fields_size() const
```

Возвращает результат fields_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–713

```
712 Возвращает fields_.size()
```

<a id="sym-299393"></a>

## Struct::fields_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 714 · function

```
int Struct::fields_size() const
```

Возвращает результат _internal_fields_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–716

```
715 Возвращает _internal_fields_size()
```

<a id="sym-299394"></a>

## Struct::clear_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 717 · function

```
void Struct::clear_fields()
```

Передаёт управление fields_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 717–719

```
718 Вызывает fields_.Clear()
```

<a id="sym-299395"></a>

## Struct::_internal_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 721 · function

```
const::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> & Struct::_internal_fields() const
```

Возвращает результат fields_.GetMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 721–723

```
722 Возвращает fields_.GetMap()
```

<a id="sym-299396"></a>

## Struct::fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 725 · function

```
const::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> & Struct::fields() const
```

Возвращает результат _internal_fields без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает _internal_fields()
```

<a id="sym-299397"></a>

## Struct::_internal_mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 730 · function

```
::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> * Struct::_internal_mutable_fields()
```

Возвращает результат fields_.MutableMap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 730–732

```
731 Возвращает fields_.MutableMap()
```

<a id="sym-299398"></a>

## Struct::mutable_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 734 · function

```
::PROTOBUF_NAMESPACE_ID::Map<std::string,::PROTOBUF_NAMESPACE_ID::Value> * Struct::mutable_fields()
```

Возвращает результат _internal_mutable_fields без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает _internal_mutable_fields()
```

<a id="sym-299399"></a>

## Value::_internal_has_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 744 · function

```
bool Value::_internal_has_null_value() const
```

AST · строки 744–746

```
745 Возвращает kind_case() == kNullValue
```

<a id="sym-299400"></a>

## Value::has_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 747 · function

```
bool Value::has_null_value() const
```

Возвращает результат _internal_has_null_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–749

```
748 Возвращает _internal_has_null_value()
```

<a id="sym-299401"></a>

## Value::set_has_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 750 · function

```
void Value::set_has_null_value()
```

AST · строки 750–752

```
751 Записывает в _oneof_case_[0] значение kNullValue
```

<a id="sym-299402"></a>

## Value::clear_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 753 · function

```
void Value::clear_null_value()
```

AST · строки 753–758

```
754 Если (_internal_has_null_value())
755   Записывает в kind_.null_value_ значение 0
756   Вызывает clear_has_kind()
```

<a id="sym-299403"></a>

## Value::_internal_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 759 · function

```
::PROTOBUF_NAMESPACE_ID::NullValue Value::_internal_null_value() const
```

AST · строки 759–764

```
760 Если (_internal_has_null_value())
761   Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::NullValue >(kind_.null_value_)
763 Возвращает static_cast< ::PROTOBUF_NAMESPACE_ID::NullValue >(0)
```

<a id="sym-299404"></a>

## Value::null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 765 · function

```
::PROTOBUF_NAMESPACE_ID::NullValue Value::null_value() const
```

Возвращает результат _internal_null_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 765–768

```
767 Возвращает _internal_null_value()
```

<a id="sym-299405"></a>

## Value::_internal_set_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 769 · function

```
void Value::_internal_set_null_value(::PROTOBUF_NAMESPACE_ID::NullValue value)
```

AST · строки 769–775

```
770 Если (!_internal_has_null_value())
771   Вызывает clear_kind()
772   Вызывает set_has_null_value()
774 Записывает в kind_.null_value_ значение value
```

<a id="sym-299406"></a>

## Value::set_null_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 776 · function

```
void Value::set_null_value(::PROTOBUF_NAMESPACE_ID::NullValue value)
```

Передаёт управление _internal_set_null_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 776–779

```
777 Вызывает _internal_set_null_value(value)
```

<a id="sym-299407"></a>

## Value::_internal_has_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 782 · function

```
bool Value::_internal_has_number_value() const
```

AST · строки 782–784

```
783 Возвращает kind_case() == kNumberValue
```

<a id="sym-299408"></a>

## Value::has_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 785 · function

```
bool Value::has_number_value() const
```

Возвращает результат _internal_has_number_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–787

```
786 Возвращает _internal_has_number_value()
```

<a id="sym-299409"></a>

## Value::set_has_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 788 · function

```
void Value::set_has_number_value()
```

AST · строки 788–790

```
789 Записывает в _oneof_case_[0] значение kNumberValue
```

<a id="sym-299410"></a>

## Value::clear_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 791 · function

```
void Value::clear_number_value()
```

AST · строки 791–796

```
792 Если (_internal_has_number_value())
793   Записывает в kind_.number_value_ значение 0
794   Вызывает clear_has_kind()
```

<a id="sym-299411"></a>

## Value::_internal_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 797 · function

```
double Value::_internal_number_value() const
```

AST · строки 797–802

```
798 Если (_internal_has_number_value())
799   Возвращает kind_.number_value_
801 Возвращает 0
```

<a id="sym-299412"></a>

## Value::_internal_set_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 803 · function

```
void Value::_internal_set_number_value(double value)
```

AST · строки 803–809

```
804 Если (!_internal_has_number_value())
805   Вызывает clear_kind()
806   Вызывает set_has_number_value()
808 Записывает в kind_.number_value_ значение value
```

<a id="sym-299413"></a>

## Value::number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 810 · function

```
double Value::number_value() const
```

Возвращает результат _internal_number_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 810–813

```
812 Возвращает _internal_number_value()
```

<a id="sym-299414"></a>

## Value::set_number_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 814 · function

```
void Value::set_number_value(double value)
```

Передаёт управление _internal_set_number_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 814–817

```
815 Вызывает _internal_set_number_value(value)
```

<a id="sym-299415"></a>

## Value::_internal_has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 820 · function

```
bool Value::_internal_has_string_value() const
```

AST · строки 820–822

```
821 Возвращает kind_case() == kStringValue
```

<a id="sym-299416"></a>

## Value::has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 823 · function

```
bool Value::has_string_value() const
```

Возвращает результат _internal_has_string_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–825

```
824 Возвращает _internal_has_string_value()
```

<a id="sym-299417"></a>

## Value::set_has_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 826 · function

```
void Value::set_has_string_value()
```

AST · строки 826–828

```
827 Записывает в _oneof_case_[0] значение kStringValue
```

<a id="sym-299418"></a>

## Value::clear_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 829 · function

```
void Value::clear_string_value()
```

AST · строки 829–834

```
830 Если (_internal_has_string_value())
831   Вызывает kind_.string_value_.Destroy()
832   Вызывает clear_has_kind()
```

<a id="sym-299419"></a>

## Value::string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 835 · function

```
const std::string & Value::string_value() const
```

Возвращает результат _internal_string_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 835–838

```
837 Возвращает _internal_string_value()
```

<a id="sym-299420"></a>

## Value::set_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 840 · function

```
void Value::set_string_value(ArgT0 && arg0,ArgT...args)
```

AST · строки 840–848

```
841 Если (!_internal_has_string_value())
842   Вызывает clear_kind()
843   Вызывает set_has_string_value()
844   Вызывает kind_.string_value_.InitDefault()
846 Вызывает kind_.string_value_.Set( static_cast<ArgT0 &&>(arg0), args..., GetArenaForAllocation())
```

<a id="sym-299421"></a>

## Value::mutable_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 849 · function

```
std::string * Value::mutable_string_value()
```

AST · строки 849–853

```
850 Объявляет — std::string* _s = _internal_mutable_string_value();
852 Возвращает _s
```

<a id="sym-299422"></a>

## Value::_internal_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 854 · function

```
const std::string & Value::_internal_string_value() const
```

Границы Ctags · строки 854–859

```
855 Если (_internal_has_string_value())
856   Возвращает kind_.string_value_.Get()
858 Возвращает ::PROTOBUF_NAMESPACE_ID::internal::GetEmptyStringAlreadyInited()
```

<a id="sym-299423"></a>

## Value::_internal_set_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 860 · function

```
void Value::_internal_set_string_value(const std::string & value)
```

AST · строки 860–867

```
861 Если (!_internal_has_string_value())
862   Вызывает clear_kind()
863   Вызывает set_has_string_value()
864   Вызывает kind_.string_value_.InitDefault()
866 Вызывает kind_.string_value_.Set(value, GetArenaForAllocation())
```

<a id="sym-299424"></a>

## Value::_internal_mutable_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 868 · function

```
std::string * Value::_internal_mutable_string_value()
```

AST · строки 868–875

```
869 Если (!_internal_has_string_value())
870   Вызывает clear_kind()
871   Вызывает set_has_string_value()
872   Вызывает kind_.string_value_.InitDefault()
874 Возвращает kind_.string_value_.Mutable( GetArenaForAllocation())
```

<a id="sym-299425"></a>

## Value::release_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 876 · function

```
std::string * Value::release_string_value()
```

AST · строки 876–884

```
878 Если (_internal_has_string_value())
879   Вызывает clear_has_kind()
880   Возвращает kind_.string_value_.Release()
881 Иначе
882   Возвращает nullptr
```

<a id="sym-299426"></a>

## Value::set_allocated_string_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 885 · function

```
void Value::set_allocated_string_value(std::string * string_value)
```

AST · строки 885–894

```
886 Если (has_kind())
887   Вызывает clear_kind()
889 Если (string_value != nullptr)
890   Вызывает set_has_string_value()
891   Вызывает kind_.string_value_.InitAllocated(string_value, GetArenaForAllocation())
```

<a id="sym-299427"></a>

## Value::_internal_has_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 897 · function

```
bool Value::_internal_has_bool_value() const
```

AST · строки 897–899

```
898 Возвращает kind_case() == kBoolValue
```

<a id="sym-299428"></a>

## Value::has_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 900 · function

```
bool Value::has_bool_value() const
```

Возвращает результат _internal_has_bool_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 900–902

```
901 Возвращает _internal_has_bool_value()
```

<a id="sym-299429"></a>

## Value::set_has_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 903 · function

```
void Value::set_has_bool_value()
```

AST · строки 903–905

```
904 Записывает в _oneof_case_[0] значение kBoolValue
```

<a id="sym-299430"></a>

## Value::clear_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 906 · function

```
void Value::clear_bool_value()
```

AST · строки 906–911

```
907 Если (_internal_has_bool_value())
908   Записывает в kind_.bool_value_ значение false
909   Вызывает clear_has_kind()
```

<a id="sym-299431"></a>

## Value::_internal_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 912 · function

```
bool Value::_internal_bool_value() const
```

AST · строки 912–917

```
913 Если (_internal_has_bool_value())
914   Возвращает kind_.bool_value_
916 Возвращает false
```

<a id="sym-299432"></a>

## Value::_internal_set_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 918 · function

```
void Value::_internal_set_bool_value(bool value)
```

AST · строки 918–924

```
919 Если (!_internal_has_bool_value())
920   Вызывает clear_kind()
921   Вызывает set_has_bool_value()
923 Записывает в kind_.bool_value_ значение value
```

<a id="sym-299433"></a>

## Value::bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 925 · function

```
bool Value::bool_value() const
```

Возвращает результат _internal_bool_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 925–928

```
927 Возвращает _internal_bool_value()
```

<a id="sym-299434"></a>

## Value::set_bool_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 929 · function

```
void Value::set_bool_value(bool value)
```

Передаёт управление _internal_set_bool_value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 929–932

```
930 Вызывает _internal_set_bool_value(value)
```

<a id="sym-299435"></a>

## Value::_internal_has_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 935 · function

```
bool Value::_internal_has_struct_value() const
```

AST · строки 935–937

```
936 Возвращает kind_case() == kStructValue
```

<a id="sym-299436"></a>

## Value::has_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 938 · function

```
bool Value::has_struct_value() const
```

Возвращает результат _internal_has_struct_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 938–940

```
939 Возвращает _internal_has_struct_value()
```

<a id="sym-299437"></a>

## Value::set_has_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 941 · function

```
void Value::set_has_struct_value()
```

AST · строки 941–943

```
942 Записывает в _oneof_case_[0] значение kStructValue
```

<a id="sym-299438"></a>

## Value::clear_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 944 · function

```
void Value::clear_struct_value()
```

AST · строки 944–951

```
945 Если (_internal_has_struct_value())
946   Если (GetArenaForAllocation() == nullptr)
947     Операция — delete kind_.struct_value_
949   Вызывает clear_has_kind()
```

<a id="sym-299439"></a>

## Value::release_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 952 · function

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::release_struct_value()
```

AST · строки 952–965

```
954 Если (_internal_has_struct_value())
955   Вызывает clear_has_kind()
956   Объявляет — ::PROTOBUF_NAMESPACE_ID::Struct* temp = kind_.struct_value_;
957   Если (GetArenaForAllocation() != nullptr)
958     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
960   Записывает в kind_.struct_value_ значение nullptr
961   Возвращает temp
962 Иначе
963   Возвращает nullptr
```

<a id="sym-299440"></a>

## Value::_internal_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 966 · function

```
const::PROTOBUF_NAMESPACE_ID::Struct & Value::_internal_struct_value() const
```

Границы Ctags · строки 966–970

```
967 Возвращает _internal_has_struct_value() ? *kind_.struct_value_ : reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::Struct&>(::PROTOBUF_NAMESPACE_ID::_Struct_default_instance_)
```

<a id="sym-299441"></a>

## Value::struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 971 · function

```
const::PROTOBUF_NAMESPACE_ID::Struct & Value::struct_value() const
```

Возвращает результат _internal_struct_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 971–974

```
973 Возвращает _internal_struct_value()
```

<a id="sym-299442"></a>

## Value::unsafe_arena_release_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 975 · function

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::unsafe_arena_release_struct_value()
```

AST · строки 975–985

```
977 Если (_internal_has_struct_value())
978   Вызывает clear_has_kind()
979   Объявляет — ::PROTOBUF_NAMESPACE_ID::Struct* temp = kind_.struct_value_;
980   Записывает в kind_.struct_value_ значение nullptr
981   Возвращает temp
982 Иначе
983   Возвращает nullptr
```

<a id="sym-299443"></a>

## Value::unsafe_arena_set_allocated_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 986 · function

```
void Value::unsafe_arena_set_allocated_struct_value(::PROTOBUF_NAMESPACE_ID::Struct * struct_value)
```

AST · строки 986–993

```
987 Вызывает clear_kind()
988 Если (struct_value)
989   Вызывает set_has_struct_value()
990   Записывает в kind_.struct_value_ значение struct_value
```

<a id="sym-299444"></a>

## Value::_internal_mutable_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 994 · function

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::_internal_mutable_struct_value()
```

AST · строки 994–1001

```
995 Если (!_internal_has_struct_value())
996   Вызывает clear_kind()
997   Вызывает set_has_struct_value()
998   Записывает в kind_.struct_value_ значение CreateMaybeMessage< ::PROTOBUF_NAMESPACE_ID::Struct >(GetArenaForAllocation())
1000 Возвращает kind_.struct_value_
```

<a id="sym-299445"></a>

## Value::mutable_struct_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1002 · function

```
::PROTOBUF_NAMESPACE_ID::Struct * Value::mutable_struct_value()
```

AST · строки 1002–1006

```
1003 Объявляет — ::PROTOBUF_NAMESPACE_ID::Struct* _msg = _internal_mutable_struct_value();
1005 Возвращает _msg
```

<a id="sym-299446"></a>

## Value::_internal_has_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1009 · function

```
bool Value::_internal_has_list_value() const
```

AST · строки 1009–1011

```
1010 Возвращает kind_case() == kListValue
```

<a id="sym-299447"></a>

## Value::has_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1012 · function

```
bool Value::has_list_value() const
```

Возвращает результат _internal_has_list_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1014

```
1013 Возвращает _internal_has_list_value()
```

<a id="sym-299448"></a>

## Value::set_has_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1015 · function

```
void Value::set_has_list_value()
```

AST · строки 1015–1017

```
1016 Записывает в _oneof_case_[0] значение kListValue
```

<a id="sym-299449"></a>

## Value::clear_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1018 · function

```
void Value::clear_list_value()
```

AST · строки 1018–1025

```
1019 Если (_internal_has_list_value())
1020   Если (GetArenaForAllocation() == nullptr)
1021     Операция — delete kind_.list_value_
1023   Вызывает clear_has_kind()
```

<a id="sym-299450"></a>

## Value::release_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1026 · function

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::release_list_value()
```

AST · строки 1026–1039

```
1028 Если (_internal_has_list_value())
1029   Вызывает clear_has_kind()
1030   Объявляет — ::PROTOBUF_NAMESPACE_ID::ListValue* temp = kind_.list_value_;
1031   Если (GetArenaForAllocation() != nullptr)
1032     Записывает в temp значение ::PROTOBUF_NAMESPACE_ID::internal::DuplicateIfNonNull(temp)
1034   Записывает в kind_.list_value_ значение nullptr
1035   Возвращает temp
1036 Иначе
1037   Возвращает nullptr
```

<a id="sym-299451"></a>

## Value::_internal_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1040 · function

```
const::PROTOBUF_NAMESPACE_ID::ListValue & Value::_internal_list_value() const
```

Границы Ctags · строки 1040–1044

```
1041 Возвращает _internal_has_list_value() ? *kind_.list_value_ : reinterpret_cast< ::PROTOBUF_NAMESPACE_ID::ListValue&>(::PROTOBUF_NAMESPACE_ID::_ListValue_default_instance_)
```

<a id="sym-299452"></a>

## Value::list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1045 · function

```
const::PROTOBUF_NAMESPACE_ID::ListValue & Value::list_value() const
```

Возвращает результат _internal_list_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1045–1048

```
1047 Возвращает _internal_list_value()
```

<a id="sym-299453"></a>

## Value::unsafe_arena_release_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1049 · function

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::unsafe_arena_release_list_value()
```

AST · строки 1049–1059

```
1051 Если (_internal_has_list_value())
1052   Вызывает clear_has_kind()
1053   Объявляет — ::PROTOBUF_NAMESPACE_ID::ListValue* temp = kind_.list_value_;
1054   Записывает в kind_.list_value_ значение nullptr
1055   Возвращает temp
1056 Иначе
1057   Возвращает nullptr
```

<a id="sym-299454"></a>

## Value::unsafe_arena_set_allocated_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1060 · function

```
void Value::unsafe_arena_set_allocated_list_value(::PROTOBUF_NAMESPACE_ID::ListValue * list_value)
```

AST · строки 1060–1067

```
1061 Вызывает clear_kind()
1062 Если (list_value)
1063   Вызывает set_has_list_value()
1064   Записывает в kind_.list_value_ значение list_value
```

<a id="sym-299455"></a>

## Value::_internal_mutable_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1068 · function

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::_internal_mutable_list_value()
```

AST · строки 1068–1075

```
1069 Если (!_internal_has_list_value())
1070   Вызывает clear_kind()
1071   Вызывает set_has_list_value()
1072   Записывает в kind_.list_value_ значение CreateMaybeMessage< ::PROTOBUF_NAMESPACE_ID::ListValue >(GetArenaForAllocation())
1074 Возвращает kind_.list_value_
```

<a id="sym-299456"></a>

## Value::mutable_list_value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1076 · function

```
::PROTOBUF_NAMESPACE_ID::ListValue * Value::mutable_list_value()
```

AST · строки 1076–1080

```
1077 Объявляет — ::PROTOBUF_NAMESPACE_ID::ListValue* _msg = _internal_mutable_list_value();
1079 Возвращает _msg
```

<a id="sym-299457"></a>

## Value::has_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1082 · function

```
bool Value::has_kind() const
```

AST · строки 1082–1084

```
1083 Возвращает kind_case() != KIND_NOT_SET
```

<a id="sym-299458"></a>

## Value::clear_has_kind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1085 · function

```
void Value::clear_has_kind()
```

AST · строки 1085–1087

```
1086 Записывает в _oneof_case_[0] значение KIND_NOT_SET
```

<a id="sym-299459"></a>

## Value::kind_case

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1088 · function

```
Value::KindCase Value::kind_case() const
```

Возвращает результат Value::KindCase с аргументами _oneof_case_[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1090

```
1089 Возвращает Value::KindCase(_oneof_case_[0])
```

<a id="sym-299460"></a>

## ListValue::_internal_values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1096 · function

```
int ListValue::_internal_values_size() const
```

Возвращает результат values_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1096–1098

```
1097 Возвращает values_.size()
```

<a id="sym-299461"></a>

## ListValue::values_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1099 · function

```
int ListValue::values_size() const
```

Возвращает результат _internal_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1099–1101

```
1100 Возвращает _internal_values_size()
```

<a id="sym-299462"></a>

## ListValue::clear_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1102 · function

```
void ListValue::clear_values()
```

Передаёт управление values_.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1102–1104

```
1103 Вызывает values_.Clear()
```

<a id="sym-299463"></a>

## ListValue::mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1105 · function

```
::PROTOBUF_NAMESPACE_ID::Value * ListValue::mutable_values(int index)
```

Возвращает результат values_.Mutable с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1105–1108

```
1107 Возвращает values_.Mutable(index)
```

<a id="sym-299464"></a>

## ListValue::mutable_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1110 · function

```
::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Value> * ListValue::mutable_values()
```

Применяет унарный оператор & к values_ и возвращает результат.

AST · строки 1110–1113

```
1112 Возвращает &values_
```

<a id="sym-299465"></a>

## ListValue::_internal_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1114 · function

```
const::PROTOBUF_NAMESPACE_ID::Value & ListValue::_internal_values(int index) const
```

Возвращает результат values_.Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1114–1116

```
1115 Возвращает values_.Get(index)
```

<a id="sym-299466"></a>

## ListValue::values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1117 · function

```
const::PROTOBUF_NAMESPACE_ID::Value & ListValue::values(int index) const
```

Возвращает результат _internal_values с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1117–1120

```
1119 Возвращает _internal_values(index)
```

<a id="sym-299467"></a>

## ListValue::_internal_add_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1121 · function

```
::PROTOBUF_NAMESPACE_ID::Value * ListValue::_internal_add_values()
```

Возвращает результат values_.Add без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1123

```
1122 Возвращает values_.Add()
```

<a id="sym-299468"></a>

## ListValue::add_values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1124 · function

```
::PROTOBUF_NAMESPACE_ID::Value * ListValue::add_values()
```

AST · строки 1124–1128

```
1125 Объявляет — ::PROTOBUF_NAMESPACE_ID::Value* _add = _internal_add_values();
1127 Возвращает _add
```

<a id="sym-299469"></a>

## ListValue::values

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1130 · function

```
const::PROTOBUF_NAMESPACE_ID::RepeatedPtrField<::PROTOBUF_NAMESPACE_ID::Value> & ListValue::values() const
```

AST · строки 1130–1133

```
1132 Возвращает values_
```

<a id="sym-299470"></a>

## GetEnumDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/struct.pb.h, строка 1153 · function

```
const EnumDescriptor * GetEnumDescriptor()
```

AST · строки 1153–1155

```
1154 Возвращает ::PROTOBUF_NAMESPACE_ID::NullValue_descriptor()
```

<a id="sym-299471"></a>

## google::protobuf::strings::ByteSink::ByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 80 · function

```
google::protobuf::strings::ByteSink::ByteSink()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-299472"></a>

## google::protobuf::strings::ByteSink::~ByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 81 · function

```
google::protobuf::strings::ByteSink::~ByteSink()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-299473"></a>

## google::protobuf::strings::ByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 84 · prototype

```
void google::protobuf::strings::ByteSink::Append(const char * bytes,size_t n)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299474"></a>

## google::protobuf::strings::ByteSink::Flush

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 89 · prototype

```
void google::protobuf::strings::ByteSink::Flush()
```

Комментарий исходника

```
Flushes internal buffers. The default implementation does nothing. ByteSink
subclasses may use internal buffers that require calling Flush() at the end
of the stream.
```

<a id="sym-299475"></a>

## google::protobuf::strings::ByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 92 · prototype

```
google::protobuf::strings::ByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299476"></a>

## google::protobuf::strings::ByteSource::ByteSource

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 109 · function

```
google::protobuf::strings::ByteSource::ByteSource()
```

AST · строки 109–109

```
109 Пустое тело функции.
```

<a id="sym-299477"></a>

## google::protobuf::strings::ByteSource::~ByteSource

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 110 · function

```
google::protobuf::strings::ByteSource::~ByteSource()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-299478"></a>

## google::protobuf::strings::ByteSource::Available

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 119 · prototype

```
size_t google::protobuf::strings::ByteSource::Available() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299479"></a>

## google::protobuf::strings::ByteSource::Peek

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 128 · prototype

```
StringPiece google::protobuf::strings::ByteSource::Peek()
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299480"></a>

## google::protobuf::strings::ByteSource::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 134 · prototype

```
void google::protobuf::strings::ByteSource::Skip(size_t n)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299481"></a>

## google::protobuf::strings::ByteSource::CopyTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 142 · prototype

```
void google::protobuf::strings::ByteSource::CopyTo(ByteSink * sink,size_t n)
```

Комментарий исходника

```
Writes the next n bytes in this ByteSource to the given ByteSink, and
advances this ByteSource past the copied bytes. The default implementation
of this method just copies the bytes normally, but subclasses might
override CopyTo to optimize certain cases.

REQUIRES: Available() >= n
```

<a id="sym-299482"></a>

## google::protobuf::strings::ByteSource::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 145 · prototype

```
google::protobuf::strings::ByteSource::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ByteSource)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299483"></a>

## google::protobuf::strings::UncheckedArrayByteSink::UncheckedArrayByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 165 · function

```
google::protobuf::strings::UncheckedArrayByteSink::UncheckedArrayByteSink(char * dest)
```

AST · строки 165–165

```
165 Инициализирует — : dest_(dest)
165 Пустое тело функции.
```

<a id="sym-299484"></a>

## google::protobuf::strings::UncheckedArrayByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 166 · prototype

```
void google::protobuf::strings::UncheckedArrayByteSink::Append(const char * data,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-299485"></a>

## google::protobuf::strings::UncheckedArrayByteSink::CurrentDestination

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 172 · function

```
char * google::protobuf::strings::UncheckedArrayByteSink::CurrentDestination() const
```

AST · строки 172–172

```
172 Возвращает dest_
```

<a id="sym-299486"></a>

## google::protobuf::strings::UncheckedArrayByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 176 · prototype

```
google::protobuf::strings::UncheckedArrayByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(UncheckedArrayByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299487"></a>

## google::protobuf::strings::CheckedArrayByteSink::CheckedArrayByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 193 · prototype

```
google::protobuf::strings::CheckedArrayByteSink::CheckedArrayByteSink(char * outbuf,size_t capacity)
```

Вхождение вызова · строки 193–193

```
193 В теле другой функции вызывается CheckedArrayByteSink(char* outbuf, size_t capacity). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-299488"></a>

## google::protobuf::strings::CheckedArrayByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 194 · prototype

```
void google::protobuf::strings::CheckedArrayByteSink::Append(const char * bytes,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-299489"></a>

## google::protobuf::strings::CheckedArrayByteSink::NumberOfBytesWritten

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 197 · function

```
size_t google::protobuf::strings::CheckedArrayByteSink::NumberOfBytesWritten() const
```

AST · строки 197–197

```
197 Возвращает size_
```

<a id="sym-299490"></a>

## google::protobuf::strings::CheckedArrayByteSink::Overflowed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 201 · function

```
bool google::protobuf::strings::CheckedArrayByteSink::Overflowed() const
```

AST · строки 201–201

```
201 Возвращает overflowed_
```

<a id="sym-299491"></a>

## google::protobuf::strings::CheckedArrayByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 208 · prototype

```
google::protobuf::strings::CheckedArrayByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CheckedArrayByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299492"></a>

## google::protobuf::strings::GrowingArrayByteSink::GrowingArrayByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 229 · prototype

```
google::protobuf::strings::GrowingArrayByteSink::GrowingArrayByteSink(size_t estimated_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-299493"></a>

## google::protobuf::strings::GrowingArrayByteSink::~GrowingArrayByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 230 · prototype

```
google::protobuf::strings::GrowingArrayByteSink::~GrowingArrayByteSink()
```

Реализация для этой записи пока не установлена.

<a id="sym-299494"></a>

## google::protobuf::strings::GrowingArrayByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 231 · prototype

```
void google::protobuf::strings::GrowingArrayByteSink::Append(const char * bytes,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-299495"></a>

## google::protobuf::strings::GrowingArrayByteSink::GetBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 235 · prototype

```
char * google::protobuf::strings::GrowingArrayByteSink::GetBuffer(size_t * nbytes)
```

Комментарий исходника

```
Returns the allocated buffer, and sets nbytes to its size. The caller takes
ownership of the buffer and must delete it with delete[].
```

<a id="sym-299496"></a>

## google::protobuf::strings::GrowingArrayByteSink::Expand

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 238 · prototype

```
void google::protobuf::strings::GrowingArrayByteSink::Expand(size_t amount)
```

Реализация для этой записи пока не установлена.

<a id="sym-299497"></a>

## google::protobuf::strings::GrowingArrayByteSink::ShrinkToFit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 239 · prototype

```
void google::protobuf::strings::GrowingArrayByteSink::ShrinkToFit()
```

Реализация для этой записи пока не установлена.

<a id="sym-299498"></a>

## google::protobuf::strings::GrowingArrayByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 244 · prototype

```
google::protobuf::strings::GrowingArrayByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(GrowingArrayByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299499"></a>

## google::protobuf::strings::StringByteSink::StringByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 259 · function

```
google::protobuf::strings::StringByteSink::StringByteSink(std::string * dest)
```

AST · строки 259–259

```
259 Инициализирует — : dest_(dest)
259 Пустое тело функции.
```

<a id="sym-299500"></a>

## google::protobuf::strings::StringByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 260 · prototype

```
void google::protobuf::strings::StringByteSink::Append(const char * data,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-299501"></a>

## google::protobuf::strings::StringByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 264 · prototype

```
google::protobuf::strings::StringByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(StringByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299502"></a>

## google::protobuf::strings::NullByteSink::NullByteSink

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 276 · function

```
google::protobuf::strings::NullByteSink::NullByteSink()
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-299503"></a>

## google::protobuf::strings::NullByteSink::Append

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 277 · function

```
void google::protobuf::strings::NullByteSink::Append(const char *,size_t)
```

AST · строки 277–277

```
277 Пустое тело функции.
```

<a id="sym-299504"></a>

## google::protobuf::strings::NullByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 280 · prototype

```
google::protobuf::strings::NullByteSink::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(NullByteSink)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299505"></a>

## google::protobuf::strings::ArrayByteSource::ArrayByteSource

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 298 · function

```
google::protobuf::strings::ArrayByteSource::ArrayByteSource(StringPiece s)
```

AST · строки 298–298

```
298 Инициализирует — : input_(s)
298 Пустое тело функции.
```

<a id="sym-299506"></a>

## google::protobuf::strings::ArrayByteSource::Available

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 300 · prototype

```
size_t google::protobuf::strings::ArrayByteSource::Available() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299507"></a>

## google::protobuf::strings::ArrayByteSource::Peek

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 301 · prototype

```
StringPiece google::protobuf::strings::ArrayByteSource::Peek()
```

Реализация для этой записи пока не установлена.

<a id="sym-299508"></a>

## google::protobuf::strings::ArrayByteSource::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 302 · prototype

```
void google::protobuf::strings::ArrayByteSource::Skip(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-299509"></a>

## google::protobuf::strings::ArrayByteSource::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 306 · prototype

```
google::protobuf::strings::ArrayByteSource::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ArrayByteSource)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299510"></a>

## google::protobuf::strings::LimitByteSource::LimitByteSource

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 330 · prototype

```
google::protobuf::strings::LimitByteSource::LimitByteSource(ByteSource * source,size_t limit)
```

Комментарий исходника

```
Returns at most "limit" bytes from "source".
```

<a id="sym-299511"></a>

## google::protobuf::strings::LimitByteSource::Available

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 332 · prototype

```
size_t google::protobuf::strings::LimitByteSource::Available() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299512"></a>

## google::protobuf::strings::LimitByteSource::Peek

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 333 · prototype

```
StringPiece google::protobuf::strings::LimitByteSource::Peek()
```

Реализация для этой записи пока не установлена.

<a id="sym-299513"></a>

## google::protobuf::strings::LimitByteSource::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 334 · prototype

```
void google::protobuf::strings::LimitByteSource::Skip(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-299514"></a>

## google::protobuf::strings::LimitByteSource::CopyTo

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/bytestream.h, строка 338 · prototype

```
void google::protobuf::strings::LimitByteSource::CopyTo(ByteSink * sink,size_t n)
```

Комментарий исходника

```
We override CopyTo so that we can forward to the underlying source, in
case it has an efficient implementation of CopyTo.
```

<a id="sym-299515"></a>

## google::protobuf::Closure::Closure

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 75 · function

```
google::protobuf::Closure::Closure()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-299516"></a>

## google::protobuf::Closure::~Closure

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 76 · prototype

```
google::protobuf::Closure::~Closure()
```

Реализация для этой записи пока не установлена.

<a id="sym-299517"></a>

## google::protobuf::Closure::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 78 · prototype

```
void google::protobuf::Closure::Run()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299518"></a>

## google::protobuf::Closure::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 81 · prototype

```
google::protobuf::Closure::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Closure)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299519"></a>

## google::protobuf::ResultCallback::ResultCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 87 · function

```
google::protobuf::ResultCallback::ResultCallback()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-299520"></a>

## google::protobuf::ResultCallback::~ResultCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 88 · function

```
google::protobuf::ResultCallback::~ResultCallback()
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-299521"></a>

## google::protobuf::ResultCallback::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 90 · prototype

```
R google::protobuf::ResultCallback::Run()
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299522"></a>

## google::protobuf::ResultCallback::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 93 · prototype

```
google::protobuf::ResultCallback::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ResultCallback)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299523"></a>

## google::protobuf::ResultCallback1::ResultCallback1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 99 · function

```
google::protobuf::ResultCallback1::ResultCallback1()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-299524"></a>

## google::protobuf::ResultCallback1::~ResultCallback1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 100 · function

```
google::protobuf::ResultCallback1::~ResultCallback1()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-299525"></a>

## google::protobuf::ResultCallback1::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 102 · prototype

```
R google::protobuf::ResultCallback1::Run(A1)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299526"></a>

## google::protobuf::ResultCallback1::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 105 · prototype

```
google::protobuf::ResultCallback1::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ResultCallback1)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299527"></a>

## google::protobuf::ResultCallback2::ResultCallback2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 111 · function

```
google::protobuf::ResultCallback2::ResultCallback2()
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-299528"></a>

## google::protobuf::ResultCallback2::~ResultCallback2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 112 · function

```
google::protobuf::ResultCallback2::~ResultCallback2()
```

AST · строки 112–112

```
112 Пустое тело функции.
```

<a id="sym-299529"></a>

## google::protobuf::ResultCallback2::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 114 · prototype

```
R google::protobuf::ResultCallback2::Run(A1,A2)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-299530"></a>

## google::protobuf::ResultCallback2::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 117 · prototype

```
google::protobuf::ResultCallback2::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ResultCallback2)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299531"></a>

## google::protobuf::internal::FunctionClosure0::FunctionClosure0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 126 · function

```
google::protobuf::internal::FunctionClosure0::FunctionClosure0(FunctionType function,bool self_deleting)
```

AST · строки 126–127

```
127 Инициализирует — : function_(function), self_deleting_(self_deleting)
127 Пустое тело функции.
```

<a id="sym-299532"></a>

## google::protobuf::internal::FunctionClosure0::~FunctionClosure0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 128 · prototype

```
google::protobuf::internal::FunctionClosure0::~FunctionClosure0()
```

Реализация для этой записи пока не установлена.

<a id="sym-299533"></a>

## google::protobuf::internal::FunctionClosure0::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 130 · function

```
void google::protobuf::internal::FunctionClosure0::Run()
```

AST · строки 130–134

```
131 Объявляет — bool needs_delete = self_deleting_;
132 Вызывает function_()
133 Если (needs_delete)
133   Операция — delete this
```

<a id="sym-299534"></a>

## google::protobuf::internal::MethodClosure0::MethodClosure0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 146 · function

```
google::protobuf::internal::MethodClosure0::MethodClosure0(Class * object,MethodType method,bool self_deleting)
```

AST · строки 146–147

```
147 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting)
147 Пустое тело функции.
```

<a id="sym-299535"></a>

## google::protobuf::internal::MethodClosure0::~MethodClosure0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 148 · function

```
google::protobuf::internal::MethodClosure0::~MethodClosure0()
```

AST · строки 148–148

```
148 Пустое тело функции.
```

<a id="sym-299536"></a>

## google::protobuf::internal::MethodClosure0::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 150 · function

```
void google::protobuf::internal::MethodClosure0::Run()
```

AST с фрагментами · строки 150–154

```
151 Объявляет — bool needs_delete = self_deleting_;
152 Вызывает (object_->*method_)()
153 Если (needs_delete)
153   Операция — delete this
```

<a id="sym-299537"></a>

## google::protobuf::internal::FunctionClosure1::FunctionClosure1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 167 · function

```
google::protobuf::internal::FunctionClosure1::FunctionClosure1(FunctionType function,bool self_deleting,Arg1 arg1)
```

AST · строки 167–170

```
169 Инициализирует — : function_(function), self_deleting_(self_deleting), arg1_(arg1)
170 Пустое тело функции.
```

<a id="sym-299538"></a>

## google::protobuf::internal::FunctionClosure1::~FunctionClosure1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 171 · function

```
google::protobuf::internal::FunctionClosure1::~FunctionClosure1()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-299539"></a>

## google::protobuf::internal::FunctionClosure1::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 173 · function

```
void google::protobuf::internal::FunctionClosure1::Run()
```

AST · строки 173–177

```
174 Объявляет — bool needs_delete = self_deleting_;
175 Вызывает function_(arg1_)
176 Если (needs_delete)
176   Операция — delete this
```

<a id="sym-299540"></a>

## google::protobuf::internal::MethodClosure1::MethodClosure1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 190 · function

```
google::protobuf::internal::MethodClosure1::MethodClosure1(Class * object,MethodType method,bool self_deleting,Arg1 arg1)
```

AST · строки 190–193

```
192 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting), arg1_(arg1)
193 Пустое тело функции.
```

<a id="sym-299541"></a>

## google::protobuf::internal::MethodClosure1::~MethodClosure1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 194 · function

```
google::protobuf::internal::MethodClosure1::~MethodClosure1()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-299542"></a>

## google::protobuf::internal::MethodClosure1::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 196 · function

```
void google::protobuf::internal::MethodClosure1::Run()
```

AST с фрагментами · строки 196–200

```
197 Объявляет — bool needs_delete = self_deleting_;
198 Операция — (object_->*method_)(arg1_)
199 Если (needs_delete)
199   Операция — delete this
```

<a id="sym-299543"></a>

## google::protobuf::internal::FunctionClosure2::FunctionClosure2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 214 · function

```
google::protobuf::internal::FunctionClosure2::FunctionClosure2(FunctionType function,bool self_deleting,Arg1 arg1,Arg2 arg2)
```

AST · строки 214–217

```
216 Инициализирует — : function_(function), self_deleting_(self_deleting), arg1_(arg1), arg2_(arg2)
217 Пустое тело функции.
```

<a id="sym-299544"></a>

## google::protobuf::internal::FunctionClosure2::~FunctionClosure2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 218 · function

```
google::protobuf::internal::FunctionClosure2::~FunctionClosure2()
```

AST · строки 218–218

```
218 Пустое тело функции.
```

<a id="sym-299545"></a>

## google::protobuf::internal::FunctionClosure2::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 220 · function

```
void google::protobuf::internal::FunctionClosure2::Run()
```

AST · строки 220–224

```
221 Объявляет — bool needs_delete = self_deleting_;
222 Вызывает function_(arg1_, arg2_)
223 Если (needs_delete)
223   Операция — delete this
```

<a id="sym-299546"></a>

## google::protobuf::internal::MethodClosure2::MethodClosure2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 238 · function

```
google::protobuf::internal::MethodClosure2::MethodClosure2(Class * object,MethodType method,bool self_deleting,Arg1 arg1,Arg2 arg2)
```

AST · строки 238–241

```
240 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting), arg1_(arg1), arg2_(arg2)
241 Пустое тело функции.
```

<a id="sym-299547"></a>

## google::protobuf::internal::MethodClosure2::~MethodClosure2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 242 · function

```
google::protobuf::internal::MethodClosure2::~MethodClosure2()
```

AST · строки 242–242

```
242 Пустое тело функции.
```

<a id="sym-299548"></a>

## google::protobuf::internal::MethodClosure2::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 244 · function

```
void google::protobuf::internal::MethodClosure2::Run()
```

AST с фрагментами · строки 244–248

```
245 Объявляет — bool needs_delete = self_deleting_;
246 Операция — (object_->*method_)(arg1_, arg2_)
247 Если (needs_delete)
247   Операция — delete this
```

<a id="sym-299549"></a>

## google::protobuf::internal::FunctionResultCallback_0_0::FunctionResultCallback_0_0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 263 · function

```
google::protobuf::internal::FunctionResultCallback_0_0::FunctionResultCallback_0_0(FunctionType function,bool self_deleting)
```

AST · строки 263–264

```
264 Инициализирует — : function_(function), self_deleting_(self_deleting)
264 Пустое тело функции.
```

<a id="sym-299550"></a>

## google::protobuf::internal::FunctionResultCallback_0_0::~FunctionResultCallback_0_0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 265 · function

```
google::protobuf::internal::FunctionResultCallback_0_0::~FunctionResultCallback_0_0()
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-299551"></a>

## google::protobuf::internal::FunctionResultCallback_0_0::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 267 · function

```
R google::protobuf::internal::FunctionResultCallback_0_0::Run()
```

AST · строки 267–272

```
268 Объявляет — bool needs_delete = self_deleting_;
269 Объявляет — R result = function_();
270 Если (needs_delete)
270   Операция — delete this
271 Возвращает result
```

<a id="sym-299552"></a>

## google::protobuf::internal::FunctionResultCallback_1_0::FunctionResultCallback_1_0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 284 · function

```
google::protobuf::internal::FunctionResultCallback_1_0::FunctionResultCallback_1_0(FunctionType function,bool self_deleting,P1 p1)
```

AST · строки 284–286

```
286 Инициализирует — : function_(function), self_deleting_(self_deleting), p1_(p1)
286 Пустое тело функции.
```

<a id="sym-299553"></a>

## google::protobuf::internal::FunctionResultCallback_1_0::~FunctionResultCallback_1_0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 287 · function

```
google::protobuf::internal::FunctionResultCallback_1_0::~FunctionResultCallback_1_0()
```

AST · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-299554"></a>

## google::protobuf::internal::FunctionResultCallback_1_0::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 289 · function

```
R google::protobuf::internal::FunctionResultCallback_1_0::Run()
```

AST · строки 289–294

```
290 Объявляет — bool needs_delete = self_deleting_;
291 Объявляет — R result = function_(p1_);
292 Если (needs_delete)
292   Операция — delete this
293 Возвращает result
```

<a id="sym-299555"></a>

## google::protobuf::internal::FunctionResultCallback_0_1::FunctionResultCallback_0_1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 307 · function

```
google::protobuf::internal::FunctionResultCallback_0_1::FunctionResultCallback_0_1(FunctionType function,bool self_deleting)
```

AST · строки 307–308

```
308 Инициализирует — : function_(function), self_deleting_(self_deleting)
308 Пустое тело функции.
```

<a id="sym-299556"></a>

## google::protobuf::internal::FunctionResultCallback_0_1::~FunctionResultCallback_0_1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 309 · function

```
google::protobuf::internal::FunctionResultCallback_0_1::~FunctionResultCallback_0_1()
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-299557"></a>

## google::protobuf::internal::FunctionResultCallback_0_1::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 311 · function

```
R google::protobuf::internal::FunctionResultCallback_0_1::Run(Arg1 a1)
```

AST · строки 311–316

```
312 Объявляет — bool needs_delete = self_deleting_;
313 Объявляет — R result = function_(a1);
314 Если (needs_delete)
314   Операция — delete this
315 Возвращает result
```

<a id="sym-299558"></a>

## google::protobuf::internal::FunctionResultCallback_1_1::FunctionResultCallback_1_1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 328 · function

```
google::protobuf::internal::FunctionResultCallback_1_1::FunctionResultCallback_1_1(FunctionType function,bool self_deleting,P1 p1)
```

AST · строки 328–330

```
330 Инициализирует — : function_(function), self_deleting_(self_deleting), p1_(p1)
330 Пустое тело функции.
```

<a id="sym-299559"></a>

## google::protobuf::internal::FunctionResultCallback_1_1::~FunctionResultCallback_1_1

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 331 · function

```
google::protobuf::internal::FunctionResultCallback_1_1::~FunctionResultCallback_1_1()
```

AST · строки 331–331

```
331 Пустое тело функции.
```

<a id="sym-299560"></a>

## google::protobuf::internal::FunctionResultCallback_1_1::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 333 · function

```
R google::protobuf::internal::FunctionResultCallback_1_1::Run(A1 a1)
```

AST · строки 333–338

```
334 Объявляет — bool needs_delete = self_deleting_;
335 Объявляет — R result = function_(p1_, a1);
336 Если (needs_delete)
336   Операция — delete this
337 Возвращает result
```

<a id="sym-299561"></a>

## google::protobuf::internal::MethodResultCallback_0_0::MethodResultCallback_0_0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 356 · function

```
google::protobuf::internal::MethodResultCallback_0_0::MethodResultCallback_0_0(T * object,MethodType method,bool self_deleting)
```

AST · строки 356–359

```
357 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting)
359 Пустое тело функции.
```

<a id="sym-299562"></a>

## google::protobuf::internal::MethodResultCallback_0_0::~MethodResultCallback_0_0

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 360 · function

```
google::protobuf::internal::MethodResultCallback_0_0::~MethodResultCallback_0_0()
```

AST · строки 360–360

```
360 Пустое тело функции.
```

<a id="sym-299563"></a>

## google::protobuf::internal::MethodResultCallback_0_0::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 362 · function

```
R google::protobuf::internal::MethodResultCallback_0_0::Run()
```

AST с фрагментами · строки 362–367

```
363 Объявляет — bool needs_delete = self_deleting_;
364 Объявляет — R result = (object_->*method_)();
365 Если (needs_delete)
365   Операция — delete this
366 Возвращает result
```

<a id="sym-299564"></a>

## google::protobuf::internal::MethodResultCallback_6_2::MethodResultCallback_6_2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 380 · function

```
google::protobuf::internal::MethodResultCallback_6_2::MethodResultCallback_6_2(T * object,MethodType method,bool self_deleting,P1 p1,P2 p2,P3 p3,P4 p4,P5 p5,P6 p6)
```

AST · строки 380–390

```
382 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting), p1_(p1), p2_(p2), p3_(p3), p4_(p4), p5_(p5), p6_(p6)
390 Пустое тело функции.
```

<a id="sym-299565"></a>

## google::protobuf::internal::MethodResultCallback_6_2::~MethodResultCallback_6_2

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 391 · function

```
google::protobuf::internal::MethodResultCallback_6_2::~MethodResultCallback_6_2()
```

AST · строки 391–391

```
391 Пустое тело функции.
```

<a id="sym-299566"></a>

## google::protobuf::internal::MethodResultCallback_6_2::Run

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 393 · function

```
R google::protobuf::internal::MethodResultCallback_6_2::Run(A1 a1,A2 a2)
```

AST с фрагментами · строки 393–398

```
394 Объявляет — bool needs_delete = self_deleting_;
395 Объявляет — R result = (object_->*method_)(p1_, p2_, p3_, p4_, p5_, p6_, a1, a2);
396 Если (needs_delete)
396   Операция — delete this
397 Возвращает result
```

<a id="sym-299567"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 415 · function

```
Closure * google::protobuf::NewCallback(void (* function)())
```

AST · строки 415–417

```
416 Возвращает new internal::FunctionClosure0(function, true)
```

<a id="sym-299568"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 420 · function

```
Closure * google::protobuf::NewPermanentCallback(void (* function)())
```

AST · строки 420–422

```
421 Возвращает new internal::FunctionClosure0(function, false)
```

<a id="sym-299569"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 426 · function

```
Closure * google::protobuf::NewCallback(Class * object,void (Class::* method)())
```

AST · строки 426–428

```
427 Возвращает new internal::MethodClosure0<Class>(object, method, true)
```

<a id="sym-299570"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 432 · function

```
Closure * google::protobuf::NewPermanentCallback(Class * object,void (Class::* method)())
```

AST · строки 432–434

```
433 Возвращает new internal::MethodClosure0<Class>(object, method, false)
```

<a id="sym-299571"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 438 · function

```
Closure * google::protobuf::NewCallback(void (* function)(Arg1),Arg1 arg1)
```

AST · строки 438–441

```
440 Возвращает new internal::FunctionClosure1<Arg1>(function, true, arg1)
```

<a id="sym-299572"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 445 · function

```
Closure * google::protobuf::NewPermanentCallback(void (* function)(Arg1),Arg1 arg1)
```

AST · строки 445–448

```
447 Возвращает new internal::FunctionClosure1<Arg1>(function, false, arg1)
```

<a id="sym-299573"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 452 · function

```
Closure * google::protobuf::NewCallback(Class * object,void (Class::* method)(Arg1),Arg1 arg1)
```

AST · строки 452–455

```
454 Возвращает new internal::MethodClosure1<Class, Arg1>(object, method, true, arg1)
```

<a id="sym-299574"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 459 · function

```
Closure * google::protobuf::NewPermanentCallback(Class * object,void (Class::* method)(Arg1),Arg1 arg1)
```

AST · строки 459–462

```
461 Возвращает new internal::MethodClosure1<Class, Arg1>(object, method, false, arg1)
```

<a id="sym-299575"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 466 · function

```
Closure * google::protobuf::NewCallback(void (* function)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 466–470

```
468 Возвращает new internal::FunctionClosure2<Arg1, Arg2>( function, true, arg1, arg2)
```

<a id="sym-299576"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 474 · function

```
Closure * google::protobuf::NewPermanentCallback(void (* function)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 474–478

```
476 Возвращает new internal::FunctionClosure2<Arg1, Arg2>( function, false, arg1, arg2)
```

<a id="sym-299577"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 482 · function

```
Closure * google::protobuf::NewCallback(Class * object,void (Class::* method)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 482–486

```
484 Возвращает new internal::MethodClosure2<Class, Arg1, Arg2>( object, method, true, arg1, arg2)
```

<a id="sym-299578"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 490 · function

```
Closure * google::protobuf::NewPermanentCallback(Class * object,void (Class::* method)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 490–495

```
493 Возвращает new internal::MethodClosure2<Class, Arg1, Arg2>( object, method, false, arg1, arg2)
```

<a id="sym-299579"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 499 · function

```
ResultCallback<R> * google::protobuf::NewCallback(R (* function)())
```

AST · строки 499–501

```
500 Возвращает new internal::FunctionResultCallback_0_0<R>(function, true)
```

<a id="sym-299580"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 505 · function

```
ResultCallback<R> * google::protobuf::NewPermanentCallback(R (* function)())
```

AST · строки 505–507

```
506 Возвращает new internal::FunctionResultCallback_0_0<R>(function, false)
```

<a id="sym-299581"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 511 · function

```
ResultCallback<R> * google::protobuf::NewCallback(R (* function)(P1),P1 p1)
```

AST · строки 511–514

```
512 Возвращает new internal::FunctionResultCallback_1_0<R, P1>( function, true, p1)
```

<a id="sym-299582"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 518 · function

```
ResultCallback<R> * google::protobuf::NewPermanentCallback(R (* function)(P1),P1 p1)
```

AST · строки 518–522

```
520 Возвращает new internal::FunctionResultCallback_1_0<R, P1>( function, false, p1)
```

<a id="sym-299583"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 526 · function

```
ResultCallback1<R,A1> * google::protobuf::NewCallback(R (* function)(A1))
```

AST · строки 526–528

```
527 Возвращает new internal::FunctionResultCallback_0_1<R, A1>(function, true)
```

<a id="sym-299584"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 532 · function

```
ResultCallback1<R,A1> * google::protobuf::NewPermanentCallback(R (* function)(A1))
```

AST · строки 532–534

```
533 Возвращает new internal::FunctionResultCallback_0_1<R, A1>(function, false)
```

<a id="sym-299585"></a>

## google::protobuf::NewCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 538 · function

```
ResultCallback1<R,A1> * google::protobuf::NewCallback(R (* function)(P1,A1),P1 p1)
```

AST · строки 538–541

```
539 Возвращает new internal::FunctionResultCallback_1_1<R, P1, A1>( function, true, p1)
```

<a id="sym-299586"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 545 · function

```
ResultCallback1<R,A1> * google::protobuf::NewPermanentCallback(R (* function)(P1,A1),P1 p1)
```

AST · строки 545–549

```
547 Возвращает new internal::FunctionResultCallback_1_1<R, P1, A1>( function, false, p1)
```

<a id="sym-299587"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 553 · function

```
ResultCallback<R> * google::protobuf::NewPermanentCallback(T1 * object,R (T2::* function)())
```

AST · строки 553–556

```
555 Возвращает new internal::MethodResultCallback_0_0<R, T1>(object, function, false)
```

<a id="sym-299588"></a>

## google::protobuf::NewPermanentCallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 561 · function

```
ResultCallback2<R,A1,A2> * google::protobuf::NewPermanentCallback(T * object,R (T::* function)(P1,P2,P3,P4,P5,P6,A1,A2),typename internal::InternalConstRef<P1>::type p1,typename internal::InternalConstRef<P2>::type p2,typename internal::InternalConstRef<P3>::type p3,typename internal::InternalConstRef<P4>::type p4,typename internal::InternalConstRef<P5>::type p5,typename internal::InternalConstRef<P6>::type p6)
```

AST · строки 561–572

```
569 Возвращает new internal::MethodResultCallback_6_2<R, T, P1, P2, P3, P4, P5, P6, A1, A2>(object, function, false, p1, p2, p3, p4, p5, p6)
```

<a id="sym-299589"></a>

## google::protobuf::DoNothing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/callback.h, строка 576 · prototype

```
void PROTOBUF_EXPORT google::protobuf::DoNothing()
```

Комментарий исходника

```
A function which does nothing.  Useful for creating no-op callbacks, e.g.:
Closure* nothing = NewCallback(&DoNothing);
```

<a id="sym-299590"></a>

## google::protobuf::internal::implicit_cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/casts.h, строка 61 · function

```
To google::protobuf::internal::implicit_cast(From const & f)
```

AST · строки 61–63

```
62 Возвращает f
```

<a id="sym-299591"></a>

## google::protobuf::internal::down_cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/casts.h, строка 84 · function

```
To google::protobuf::internal::down_cast(From * f)
```

AST · строки 84–97

```
89 Если (false)
90   Вызывает implicit_cast<From*, To>(0)
93 Ветка препроцессора — #if !defined(NDEBUG) && PROTOBUF_RTTI
94   Вызывает assert(f == nullptr || dynamic_cast<To>(f) != nullptr)
96 Возвращает static_cast<To>(f)
```

<a id="sym-299592"></a>

## google::protobuf::internal::down_cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/casts.h, строка 100 · function

```
To google::protobuf::internal::down_cast(From & f)
```

AST · строки 100–115

```
101 Операция — typedef typename std::remove_reference<To>::type* ToAsPointer;
106 Если (false)
107   Вызывает implicit_cast<From*, ToAsPointer>(0)
110 Ветка препроцессора — #if !defined(NDEBUG) && PROTOBUF_RTTI
112   Вызывает assert(dynamic_cast<ToAsPointer>(&f) != nullptr)
114 Возвращает *static_cast<ToAsPointer>(&f)
```

<a id="sym-299593"></a>

## google::protobuf::internal::bit_cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/casts.h, строка 118 · function

```
To google::protobuf::internal::bit_cast(const From & from)
```

AST · строки 118–123

```
119 Операция — static_assert(sizeof(From) == sizeof(To), "bit_cast_with_different_sizes");
120 Объявляет — To dest;
121 Вызывает memcpy(&dest, &from, sizeof(dest))
122 Возвращает dest
```

<a id="sym-299594"></a>

## google::protobuf::internal::VerifyVersion

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 105 · prototype

```
void PROTOBUF_EXPORT google::protobuf::internal::VerifyVersion(int headerVersion,int minLibraryVersion,const char * filename)
```

Комментарий исходника

```
Verifies that the headers and libraries are compatible.  Use the macro
below to call this.
```

<a id="sym-299595"></a>

## google::protobuf::internal::VersionString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 109 · prototype

```
std::string PROTOBUF_EXPORT google::protobuf::internal::VersionString(int version)
```

Комментарий исходника

```
Converts a numeric version number to a string.
```

<a id="sym-299596"></a>

## google::protobuf::internal::IsStructurallyValidUTF8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 130 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::IsStructurallyValidUTF8(const char * buf,int len)
```

Комментарий исходника

```
Checks if the buffer contains structurally-valid UTF-8.  Implemented in
structurally_valid.cc.
```

<a id="sym-299597"></a>

## google::protobuf::internal::IsStructurallyValidUTF8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 132 · function

```
bool google::protobuf::internal::IsStructurallyValidUTF8(StringPiece str)
```

AST · строки 132–134

```
133 Возвращает IsStructurallyValidUTF8(str.data(), static_cast<int>(str.length()))
```

<a id="sym-299598"></a>

## google::protobuf::internal::UTF8SpnStructurallyValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 137 · prototype

```
PROTOBUF_EXPORT int google::protobuf::internal::UTF8SpnStructurallyValid(StringPiece str)
```

Комментарий исходника

```
Returns initial number of bytes of structurally valid UTF-8.
```

<a id="sym-299599"></a>

## google::protobuf::internal::UTF8CoerceToStructurallyValid

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 151 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::internal::UTF8CoerceToStructurallyValid(StringPiece str,char * dst,char replace_char)
```

Комментарий исходника

```
Coerce UTF-8 byte string in src_str to be
a structurally-valid equal-length string by selectively
overwriting illegal bytes with replace_char (typically ' ' or '?').
replace_char must be legal printable 7-bit Ascii 0x20..0x7e.
src_str is read-only.

Returns pointer to output buffer, src_str.data() if no changes were made,
or idst if some bytes were changed. idst is allocated by the caller
and must be at least as big as src_str

Optimized for: all structurally valid and no byte copying is done.
```

<a id="sym-299600"></a>

## google::protobuf::ShutdownProtobufLibrary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 158 · prototype

```
PROTOBUF_EXPORT void google::protobuf::ShutdownProtobufLibrary()
```

Комментарий исходника

```
This lives in message_lite.h now, but we leave this here for any users that
#include common.h and not message_lite.h.
```

<a id="sym-299601"></a>

## google::protobuf::internal::StrongReference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 165 · function

```
void google::protobuf::internal::StrongReference(const T & var)
```

AST · строки 165–168

```
166 Объявляет — auto volatile unused = &var;
167 Операция — (void)&unused
```

<a id="sym-299602"></a>

## google::protobuf::FatalException::FatalException

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 175 · function

```
google::protobuf::FatalException::FatalException(const char * filename,int line,const std::string & message)
```

AST · строки 175–176

```
176 Инициализирует — : filename_(filename), line_(line), message_(message)
176 Пустое тело функции.
```

<a id="sym-299603"></a>

## google::protobuf::FatalException::~FatalException

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 177 · prototype

```
google::protobuf::FatalException::~FatalException()
```

Реализация для этой записи пока не установлена.

<a id="sym-299604"></a>

## google::protobuf::FatalException::what

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 179 · prototype

```
const char * google::protobuf::FatalException::what() const
```

Реализация для этой записи пока не установлена.

<a id="sym-299605"></a>

## google::protobuf::FatalException::filename

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 181 · function

```
const char * google::protobuf::FatalException::filename() const
```

AST · строки 181–181

```
181 Возвращает filename_
```

<a id="sym-299606"></a>

## google::protobuf::FatalException::line

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 182 · function

```
int google::protobuf::FatalException::line() const
```

AST · строки 182–182

```
182 Возвращает line_
```

<a id="sym-299607"></a>

## google::protobuf::FatalException::message

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/common.h, строка 183 · function

```
const std::string & google::protobuf::FatalException::message() const
```

Границы Ctags · строки 183–183

```
183 Возвращает message_
```

<a id="sym-299608"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 54 · function

```
size_t google::protobuf::hash::operator ()(const Key * key) const
```

AST · строки 54–56

```
55 Возвращает reinterpret_cast<size_t>(key)
```

<a id="sym-299609"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 63 · function

```
size_t google::protobuf::hash::operator ()(const char * str) const
```

AST · строки 63–69

```
64 Объявляет — size_t result = 0;
65 Цикл — for (; *str != '\0'; str++)
66   Записывает в result значение 5 * result + static_cast<size_t>(*str)
68 Возвращает result
```

<a id="sym-299610"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 74 · function

```
size_t google::protobuf::hash::operator ()(bool x) const
```

AST · строки 74–76

```
75 Возвращает static_cast<size_t>(x)
```

<a id="sym-299611"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 81 · function

```
size_t google::protobuf::hash::operator ()(const std::string & key) const
```

AST · строки 81–83

```
82 Возвращает hash<const char*>()(key.c_str())
```

<a id="sym-299612"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 87 · function

```
bool google::protobuf::hash::operator ()(const std::string & a,const std::string & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 87–89

```
88 Возвращает a < b
```

<a id="sym-299613"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 94 · function

```
size_t google::protobuf::hash::operator ()(const std::pair<First,Second> & key) const
```

AST · строки 94–101

```
95 Объявляет — size_t first_hash = hash<First>()(key.first);
96 Объявляет — size_t second_hash = hash<Second>()(key.second);
100 Возвращает first_hash * ((1 << 16) - 1) + second_hash
```

<a id="sym-299614"></a>

## google::protobuf::hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/hash.h, строка 105 · function

```
bool google::protobuf::hash::operator ()(const std::pair<First,Second> & a,const std::pair<First,Second> & b) const
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 105–108

```
107 Возвращает a < b
```

<a id="sym-299615"></a>

## google::protobuf::internal::LogMessage::LogMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 75 · prototype

```
google::protobuf::internal::LogMessage::LogMessage(LogLevel level,const char * filename,int line)
```

Вхождение вызова · строки 75–75

```
75 В теле другой функции вызывается LogMessage(LogLevel level, const char* filename, int line). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-299616"></a>

## google::protobuf::internal::LogMessage::~LogMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 76 · prototype

```
google::protobuf::internal::LogMessage::~LogMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-299617"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 78 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299618"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 79 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(const char * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299619"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 80 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(char value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299620"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 81 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299621"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 82 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(uint value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299622"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 83 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299623"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 84 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(unsigned long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299624"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 85 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299625"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 86 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(unsigned long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299626"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 87 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299627"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 88 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299628"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 89 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(const StringPiece & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299629"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 90 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(const util::Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299630"></a>

## google::protobuf::internal::LogMessage::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 91 · prototype

```
LogMessage & google::protobuf::internal::LogMessage::operator <<(const uint128 & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299631"></a>

## google::protobuf::internal::LogMessage::Finish

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 95 · prototype

```
void google::protobuf::internal::LogMessage::Finish()
```

Реализация для этой записи пока не установлена.

<a id="sym-299632"></a>

## google::protobuf::internal::LogFinisher::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 107 · prototype

```
void google::protobuf::internal::LogFinisher::operator =(LogMessage & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-299633"></a>

## google::protobuf::internal::IsOk

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 111 · function

```
bool google::protobuf::internal::IsOk(T status)
```

Возвращает результат status.ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–111

```
111 Возвращает status.ok()
```

<a id="sym-299634"></a>

## google::protobuf::internal::IsOk

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 113 · function

```
bool google::protobuf::internal::IsOk(bool status)
```

AST · строки 113–113

```
113 Возвращает status
```

<a id="sym-299635"></a>

## google::protobuf::internal::CheckNotNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 163 · function

```
T * google::protobuf::internal::CheckNotNull(const char *,int,const char * name,T * val)
```

AST · строки 163–169

```
165 Если (val == nullptr)
166   Операция — GOOGLE_LOG(FATAL) << name
168 Возвращает val
```

<a id="sym-299636"></a>

## google::protobuf::SetLogHandler

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 219 · prototype

```
PROTOBUF_EXPORT LogHandler * google::protobuf::SetLogHandler(LogHandler * new_func)
```

Комментарий исходника

```
The protobuf library sometimes writes warning and error messages to
stderr.  These messages are primarily useful for developers, but may
also help end users figure out a problem.  If you would prefer that
these messages be sent somewhere other than stderr, call SetLogHandler()
to set your own handler.  This returns the old handler.  Set the handler
to nullptr to ignore log messages (but see also LogSilencer, below).

Obviously, SetLogHandler is not thread-safe.  You should only call it
at initialization time, and probably not from library code.  If you
simply want to suppress log messages temporarily (e.g. because you
have some code that tends to trigger them frequently and you know
the warnings are not important to you), use the LogSilencer class
below.
```

<a id="sym-299637"></a>

## google::protobuf::LogSilencer::LogSilencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 230 · prototype

```
google::protobuf::LogSilencer::LogSilencer()
```

Вхождение вызова · строки 230–230

```
230 В теле другой функции вызывается LogSilencer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-299638"></a>

## google::protobuf::LogSilencer::~LogSilencer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/logging.h, строка 231 · prototype

```
google::protobuf::LogSilencer::~LogSilencer()
```

Реализация для этой записи пока не установлена.

<a id="sym-299639"></a>

## google::protobuf::FindOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 74 · function

```
const typename Collection::value_type::second_type & google::protobuf::FindOrDie(const Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 74–79

```
76 Объявляет — typename Collection::const_iterator it = collection.find(key);
77 Операция — GOOGLE_CHECK(it != collection.end()) << "Map key not found: " << key
78 Возвращает it->second
```

<a id="sym-299640"></a>

## google::protobuf::FindOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 84 · function

```
Collection::value_type::second_type & google::protobuf::FindOrDie(Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 84–89

```
86 Объявляет — typename Collection::iterator it = collection.find(key);
87 Операция — GOOGLE_CHECK(it != collection.end()) << "Map key not found: " << key
88 Возвращает it->second
```

<a id="sym-299641"></a>

## google::protobuf::FindOrDieNoPrint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 94 · function

```
const typename Collection::value_type::second_type & google::protobuf::FindOrDieNoPrint(const Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 94–99

```
96 Объявляет — typename Collection::const_iterator it = collection.find(key);
97 Операция — GOOGLE_CHECK(it != collection.end()) << "Map key not found"
98 Возвращает it->second
```

<a id="sym-299642"></a>

## google::protobuf::FindOrDieNoPrint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 104 · function

```
Collection::value_type::second_type & google::protobuf::FindOrDieNoPrint(Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 104–109

```
106 Объявляет — typename Collection::iterator it = collection.find(key);
107 Операция — GOOGLE_CHECK(it != collection.end()) << "Map key not found"
108 Возвращает it->second
```

<a id="sym-299643"></a>

## google::protobuf::FindWithDefault

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 123 · function

```
const typename Collection::value_type::second_type & google::protobuf::FindWithDefault(const Collection & collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & value)
```

AST · строки 123–131

```
126 Объявляет — typename Collection::const_iterator it = collection.find(key);
127 Если (it == collection.end())
128   Возвращает value
130 Возвращает it->second
```

<a id="sym-299644"></a>

## google::protobuf::FindOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 137 · function

```
const typename Collection::value_type::second_type * google::protobuf::FindOrNull(const Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 137–144

```
139 Объявляет — typename Collection::const_iterator it = collection.find(key);
140 Если (it == collection.end())
141   Возвращает 0
143 Возвращает &it->second
```

<a id="sym-299645"></a>

## google::protobuf::FindOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 149 · function

```
Collection::value_type::second_type * google::protobuf::FindOrNull(Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 149–156

```
151 Объявляет — typename Collection::iterator it = collection.find(key);
152 Если (it == collection.end())
153   Возвращает 0
155 Возвращает &it->second
```

<a id="sym-299646"></a>

## google::protobuf::FindPtrOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 166 · function

```
Collection::value_type::second_type google::protobuf::FindPtrOrNull(const Collection & collection,const typename Collection::value_type::first_type & key)
```

AST с фрагментами · строки 166–173

```
168 Объявляет — typename Collection::const_iterator it = collection.find(key);
169 Если (it == collection.end())
170   Возвращает typename Collection::value_type::second_type()
172 Возвращает it->second
```

<a id="sym-299647"></a>

## google::protobuf::FindPtrOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 181 · function

```
Collection::value_type::second_type google::protobuf::FindPtrOrNull(Collection & collection,const typename Collection::value_type::first_type & key)
```

AST с фрагментами · строки 181–188

```
183 Объявляет — typename Collection::iterator it = collection.find(key);
184 Если (it == collection.end())
185   Возвращает typename Collection::value_type::second_type()
187 Возвращает it->second
```

<a id="sym-299648"></a>

## google::protobuf::FindLinkedPtrOrNull

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 194 · function

```
Collection::value_type::second_type::element_type * google::protobuf::FindLinkedPtrOrNull(const Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 194–203

```
196 Объявляет — typename Collection::const_iterator it = collection.find(key);
197 Если (it == collection.end())
198   Возвращает 0
202 Возвращает it->second.get()
```

<a id="sym-299649"></a>

## google::protobuf::FindLinkedPtrOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 208 · function

```
Collection::value_type::second_type::element_type & google::protobuf::FindLinkedPtrOrDie(const Collection & collection,const typename Collection::value_type::first_type & key)
```

AST · строки 208–215

```
210 Объявляет — typename Collection::const_iterator it = collection.find(key);
211 Операция — GOOGLE_CHECK(it != collection.end()) << "key not found: " << key
214 Возвращает *it->second
```

<a id="sym-299650"></a>

## google::protobuf::FindCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 220 · function

```
bool google::protobuf::FindCopy(const Collection & collection,const Key & key,Value * const value)
```

AST · строки 220–231

```
223 Объявляет — typename Collection::const_iterator it = collection.find(key);
224 Если (it == collection.end())
225   Возвращает false
227 Если (value)
228   Записывает в *value значение it->second
230 Возвращает true
```

<a id="sym-299651"></a>

## google::protobuf::ContainsKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 239 · function

```
bool google::protobuf::ContainsKey(const Collection & collection,const Key & key)
```

AST · строки 239–241

```
240 Возвращает collection.find(key) != collection.end()
```

<a id="sym-299652"></a>

## google::protobuf::ContainsKeyValuePair

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 246 · function

```
bool google::protobuf::ContainsKeyValuePair(const Collection & collection,const Key & key,const Value & value)
```

AST · строки 246–257

```
249 Операция — typedef typename Collection::const_iterator const_iterator;
250 Объявляет — std::pair<const_iterator, const_iterator> range = collection.equal_range(key);
251 Цикл — for (const_iterator it = range.first; it != range.second; ++it)
252   Если (it->second == value)
253     Возвращает true
256 Возвращает false
```

<a id="sym-299653"></a>

## google::protobuf::InsertOrUpdate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 267 · function

```
bool google::protobuf::InsertOrUpdate(Collection * const collection,const typename Collection::value_type & vt)
```

AST · строки 267–276

```
269 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(vt);
270 Если (!ret.second)
272   Записывает в ret.first->second значение vt.second
273   Возвращает false
275 Возвращает true
```

<a id="sym-299654"></a>

## google::protobuf::InsertOrUpdate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 280 · function

```
bool google::protobuf::InsertOrUpdate(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & value)
```

AST с фрагментами · строки 280–285

```
283 Возвращает InsertOrUpdate( collection, typename Collection::value_type(key, value))
```

<a id="sym-299655"></a>

## google::protobuf::InsertOrUpdateMany

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 290 · function

```
void google::protobuf::InsertOrUpdateMany(Collection * const collection,InputIterator first,InputIterator last)
```

AST · строки 290–295

```
292 Цикл — for (; first != last; ++first)
293   Вызывает InsertOrUpdate(collection, *first)
```

<a id="sym-299656"></a>

## google::protobuf::InsertAndDeleteExisting

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 302 · function

```
bool google::protobuf::InsertAndDeleteExisting(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & value)
```

AST с фрагментами · строки 302–314

```
306 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type(key, value));
308 Если (!ret.second)
309   Операция — delete ret.first->second
310   Записывает в ret.first->second значение value
311   Возвращает false
313 Возвращает true
```

<a id="sym-299657"></a>

## google::protobuf::InsertIfNotPresent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 321 · function

```
bool google::protobuf::InsertIfNotPresent(Collection * const collection,const typename Collection::value_type & vt)
```

AST · строки 321–324

```
323 Возвращает collection->insert(vt).second
```

<a id="sym-299658"></a>

## google::protobuf::InsertIfNotPresent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 328 · function

```
bool google::protobuf::InsertIfNotPresent(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & value)
```

AST с фрагментами · строки 328–334

```
332 Возвращает InsertIfNotPresent( collection, typename Collection::value_type(key, value))
```

<a id="sym-299659"></a>

## google::protobuf::InsertOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 338 · function

```
void google::protobuf::InsertOrDie(Collection * const collection,const typename Collection::value_type & value)
```

AST · строки 338–342

```
340 Операция — GOOGLE_CHECK(InsertIfNotPresent(collection, value)) << "duplicate value: " << value
```

<a id="sym-299660"></a>

## google::protobuf::InsertOrDieNoPrint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 346 · function

```
void google::protobuf::InsertOrDieNoPrint(Collection * const collection,const typename Collection::value_type & value)
```

AST · строки 346–349

```
348 Операция — GOOGLE_CHECK(InsertIfNotPresent(collection, value)) << "duplicate value."
```

<a id="sym-299661"></a>

## google::protobuf::InsertOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 354 · function

```
void google::protobuf::InsertOrDie(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & data)
```

AST · строки 354–359

```
357 Операция — GOOGLE_CHECK(InsertIfNotPresent(collection, key, data)) << "duplicate key: " << key
```

<a id="sym-299662"></a>

## google::protobuf::InsertOrDieNoPrint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 363 · function

```
void google::protobuf::InsertOrDieNoPrint(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & data)
```

AST · строки 363–368

```
367 Операция — GOOGLE_CHECK(InsertIfNotPresent(collection, key, data)) << "duplicate key."
```

<a id="sym-299663"></a>

## google::protobuf::InsertKeyOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 377 · function

```
Collection::value_type::second_type & google::protobuf::InsertKeyOrDie(Collection * const collection,const typename Collection::value_type::first_type & key)
```

Границы Ctags с фрагментами · строки 377–385

```
380 Операция — typedef typename Collection::value_type value_type;
381 Объявляет — std::pair<typename Collection::iterator, bool> res = collection->insert(value_type(key, typename value_type::second_type()));
383 Операция — GOOGLE_CHECK(res.second) << "duplicate key: " << key
384 Возвращает res.first->second
```

<a id="sym-299664"></a>

## google::protobuf::LookupOrInsert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 396 · function

```
Collection::value_type::second_type & google::protobuf::LookupOrInsert(Collection * const collection,const typename Collection::value_type & vt)
```

AST · строки 396–399

```
398 Возвращает collection->insert(vt).first->second
```

<a id="sym-299665"></a>

## google::protobuf::LookupOrInsert

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 404 · function

```
Collection::value_type::second_type & google::protobuf::LookupOrInsert(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & value)
```

AST с фрагментами · строки 404–409

```
407 Возвращает LookupOrInsert( collection, typename Collection::value_type(key, value))
```

<a id="sym-299666"></a>

## google::protobuf::AddTokenCounts

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 422 · function

```
void google::protobuf::AddTokenCounts(const Sequence & sequence,const typename Collection::value_type::second_type & increment,Collection * const count_map)
```

AST с фрагментами · строки 422–433

```
426 Цикл — for (typename Sequence::const_iterator it = sequence.begin(); it != sequence.end(); ++it)
428   Объявляет — typename Collection::value_type::second_type& value = LookupOrInsert(count_map, *it, typename Collection::value_type::second_type());
431   Обновляет value операцией += с increment
```

<a id="sym-299667"></a>

## google::protobuf::LookupOrInsertNew

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 443 · function

```
Collection::value_type::second_type & google::protobuf::LookupOrInsertNew(Collection * const collection,const typename Collection::value_type::first_type & key)
```

AST с фрагментами · строки 443–455

```
445 Операция — typedef typename std::iterator_traits< typename Collection::value_type::second_type>::value_type Element;
447 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type( key, static_cast<typename Collection::value_type::second_type>(nullptr)));
451 Если (ret.second)
452   Записывает в ret.first->second значение new Element()
454 Возвращает ret.first->second
```

<a id="sym-299668"></a>

## google::protobuf::LookupOrInsertNew

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 461 · function

```
Collection::value_type::second_type & google::protobuf::LookupOrInsertNew(Collection * const collection,const typename Collection::value_type::first_type & key,const Arg & arg)
```

AST с фрагментами · строки 461–474

```
464 Операция — typedef typename std::iterator_traits< typename Collection::value_type::second_type>::value_type Element;
466 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type( key, static_cast<typename Collection::value_type::second_type>(nullptr)));
470 Если (ret.second)
471   Записывает в ret.first->second значение new Element(arg)
473 Возвращает ret.first->second
```

<a id="sym-299669"></a>

## google::protobuf::LookupOrInsertNewLinkedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 497 · function

```
Collection::value_type::second_type::element_type * google::protobuf::LookupOrInsertNewLinkedPtr(Collection * const collection,const typename Collection::value_type::first_type & key)
```

AST с фрагментами · строки 497–507

```
500 Операция — typedef typename Collection::value_type::second_type Value;
501 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type(key, Value()));
503 Если (ret.second)
504   Вызывает ret.first->second.reset(new typename Value::element_type)
506 Возвращает ret.first->second.get()
```

<a id="sym-299670"></a>

## google::protobuf::LookupOrInsertNewLinkedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 516 · function

```
Collection::value_type::second_type::element_type * google::protobuf::LookupOrInsertNewLinkedPtr(Collection * const collection,const typename Collection::value_type::first_type & key,const Arg & arg)
```

AST с фрагментами · строки 516–527

```
520 Операция — typedef typename Collection::value_type::second_type Value;
521 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type(key, Value()));
523 Если (ret.second)
524   Вызывает ret.first->second.reset(new typename Value::element_type(arg))
526 Возвращает ret.first->second.get()
```

<a id="sym-299671"></a>

## google::protobuf::LookupOrInsertNewSharedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 535 · function

```
Collection::value_type::second_type & google::protobuf::LookupOrInsertNewSharedPtr(Collection * const collection,const typename Collection::value_type::first_type & key)
```

AST с фрагментами · строки 535–546

```
538 Операция — typedef typename Collection::value_type::second_type SharedPtr;
539 Операция — typedef typename Collection::value_type::second_type::element_type Element;
540 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type(key, SharedPtr()));
542 Если (ret.second)
543   Вызывает ret.first->second.reset(new Element())
545 Возвращает ret.first->second
```

<a id="sym-299672"></a>

## google::protobuf::LookupOrInsertNewSharedPtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 555 · function

```
Collection::value_type::second_type & google::protobuf::LookupOrInsertNewSharedPtr(Collection * const collection,const typename Collection::value_type::first_type & key,const Arg & arg)
```

AST с фрагментами · строки 555–567

```
559 Операция — typedef typename Collection::value_type::second_type SharedPtr;
560 Операция — typedef typename Collection::value_type::second_type::element_type Element;
561 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type(key, SharedPtr()));
563 Если (ret.second)
564   Вызывает ret.first->second.reset(new Element(arg))
566 Возвращает ret.first->second
```

<a id="sym-299673"></a>

## google::protobuf::UpdateReturnCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 581 · function

```
bool google::protobuf::UpdateReturnCopy(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & value,typename Collection::value_type::second_type * previous)
```

AST с фрагментами · строки 581–596

```
585 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(typename Collection::value_type(key, value));
587 Если (!ret.second)
589   Если (previous)
590     Записывает в *previous значение ret.first->second
592   Записывает в ret.first->second значение value
593   Возвращает true
595 Возвращает false
```

<a id="sym-299674"></a>

## google::protobuf::UpdateReturnCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 600 · function

```
bool google::protobuf::UpdateReturnCopy(Collection * const collection,const typename Collection::value_type & vt,typename Collection::value_type::second_type * previous)
```

AST · строки 600–613

```
603 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(vt);
604 Если (!ret.second)
606   Если (previous)
607     Записывает в *previous значение ret.first->second
609   Записывает в ret.first->second значение vt.second
610   Возвращает true
612 Возвращает false
```

<a id="sym-299675"></a>

## google::protobuf::InsertOrReturnExisting

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 623 · function

```
Collection::value_type::second_type * google::protobuf::InsertOrReturnExisting(Collection * const collection,const typename Collection::value_type & vt)
```

AST · строки 623–631

```
625 Объявляет — std::pair<typename Collection::iterator, bool> ret = collection->insert(vt);
626 Если (ret.second)
627   Возвращает nullptr
628 Иначе
629   Возвращает &ret.first->second
```

<a id="sym-299676"></a>

## google::protobuf::InsertOrReturnExisting

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 635 · function

```
Collection::value_type::second_type * google::protobuf::InsertOrReturnExisting(Collection * const collection,const typename Collection::value_type::first_type & key,const typename Collection::value_type::second_type & data)
```

AST с фрагментами · строки 635–641

```
639 Возвращает InsertOrReturnExisting(collection, typename Collection::value_type(key, data))
```

<a id="sym-299677"></a>

## google::protobuf::EraseKeyReturnValuePtr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 661 · function

```
Collection::value_type::second_type google::protobuf::EraseKeyReturnValuePtr(Collection * const collection,const typename Collection::value_type::first_type & key)
```

AST · строки 661–671

```
664 Объявляет — typename Collection::iterator it = collection->find(key);
665 Если (it == collection->end())
666   Возвращает nullptr
668 Объявляет — typename Collection::value_type::second_type v = it->second;
669 Вызывает collection->erase(it)
670 Возвращает v
```

<a id="sym-299678"></a>

## google::protobuf::InsertKeysFromMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 678 · function

```
void google::protobuf::InsertKeysFromMap(const MapContainer & map_container,KeyContainer * key_container)
```

AST · строки 678–685

```
680 Вызывает GOOGLE_CHECK(key_container != nullptr)
681 Цикл — for (typename MapContainer::const_iterator it = map_container.begin(); it != map_container.end(); ++it)
683   Вызывает key_container->insert(it->first)
```

<a id="sym-299679"></a>

## google::protobuf::AppendKeysFromMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 692 · function

```
void google::protobuf::AppendKeysFromMap(const MapContainer & map_container,KeyContainer * key_container)
```

AST · строки 692–699

```
694 Вызывает GOOGLE_CHECK(key_container != nullptr)
695 Цикл — for (typename MapContainer::const_iterator it = map_container.begin(); it != map_container.end(); ++it)
697   Вызывает key_container->push_back(it->first)
```

<a id="sym-299680"></a>

## google::protobuf::AppendKeysFromMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 709 · function

```
void google::protobuf::AppendKeysFromMap(const MapContainer & map_container,std::vector<KeyType> * key_container)
```

AST · строки 709–729

```
711 Вызывает GOOGLE_CHECK(key_container != nullptr)
722 Если (key_container->empty())
723   Вызывает key_container->reserve(map_container.size())
725 Цикл — for (typename MapContainer::const_iterator it = map_container.begin(); it != map_container.end(); ++it)
727   Вызывает key_container->push_back(it->first)
```

<a id="sym-299681"></a>

## google::protobuf::AppendValuesFromMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 736 · function

```
void google::protobuf::AppendValuesFromMap(const MapContainer & map_container,ValueContainer * value_container)
```

AST · строки 736–743

```
738 Вызывает GOOGLE_CHECK(value_container != nullptr)
739 Цикл — for (typename MapContainer::const_iterator it = map_container.begin(); it != map_container.end(); ++it)
741   Вызывает value_container->push_back(it->second)
```

<a id="sym-299682"></a>

## google::protobuf::AppendValuesFromMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/map_util.h, строка 753 · function

```
void google::protobuf::AppendValuesFromMap(const MapContainer & map_container,std::vector<ValueType> * value_container)
```

AST · строки 753–764

```
755 Вызывает GOOGLE_CHECK(value_container != nullptr)
757 Если (value_container->empty())
758   Вызывает value_container->reserve(map_container.size())
760 Цикл — for (typename MapContainer::const_iterator it = map_container.begin(); it != map_container.end(); ++it)
762   Вызывает value_container->push_back(it->second)
```

<a id="sym-299683"></a>

## google::protobuf::internal::CriticalSectionLock::CriticalSectionLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 82 · function

```
google::protobuf::internal::CriticalSectionLock::CriticalSectionLock()
```

Передаёт управление InitializeCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает InitializeCriticalSection(&critical_section_)
```

<a id="sym-299684"></a>

## google::protobuf::internal::CriticalSectionLock::~CriticalSectionLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 83 · function

```
google::protobuf::internal::CriticalSectionLock::~CriticalSectionLock()
```

Передаёт управление DeleteCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает DeleteCriticalSection(&critical_section_)
```

<a id="sym-299685"></a>

## google::protobuf::internal::CriticalSectionLock::lock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 84 · function

```
void google::protobuf::internal::CriticalSectionLock::lock()
```

Передаёт управление EnterCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает EnterCriticalSection(&critical_section_)
```

<a id="sym-299686"></a>

## google::protobuf::internal::CriticalSectionLock::unlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 85 · function

```
void google::protobuf::internal::CriticalSectionLock::unlock()
```

Передаёт управление LeaveCriticalSection с аргументами &critical_section_. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает LeaveCriticalSection(&critical_section_)
```

<a id="sym-299687"></a>

## google::protobuf::internal::CriticalSectionLock::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 90 · prototype

```
google::protobuf::internal::CriticalSectionLock::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(CriticalSectionLock)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299688"></a>

## google::protobuf::internal::CallOnceInitializedMutex::CallOnceInitializedMutex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 100 · function

```
google::protobuf::internal::CallOnceInitializedMutex::CallOnceInitializedMutex()
```

AST · строки 100–100

```
100 Инициализирует — : flag_{}, buf_{}
100 Пустое тело функции.
```

<a id="sym-299689"></a>

## google::protobuf::internal::CallOnceInitializedMutex::~CallOnceInitializedMutex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 101 · function

```
google::protobuf::internal::CallOnceInitializedMutex::~CallOnceInitializedMutex()
```

AST · строки 101–101

```
101 Вызывает get().~T()
```

<a id="sym-299690"></a>

## google::protobuf::internal::CallOnceInitializedMutex::lock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 103 · function

```
void google::protobuf::internal::CallOnceInitializedMutex::lock()
```

AST · строки 103–103

```
103 Вызывает get().lock()
```

<a id="sym-299691"></a>

## google::protobuf::internal::CallOnceInitializedMutex::unlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 104 · function

```
void google::protobuf::internal::CallOnceInitializedMutex::unlock()
```

AST · строки 104–104

```
104 Вызывает get().unlock()
```

<a id="sym-299692"></a>

## google::protobuf::internal::CallOnceInitializedMutex::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 107 · function

```
T & google::protobuf::internal::CallOnceInitializedMutex::get()
```

Границы Ctags · строки 107–110

```
108 Вызывает std::call_once(flag_, [&] { ::new (static_cast<void*>(&buf_)) T(); })
109 Возвращает reinterpret_cast<T&>(buf_)
```

<a id="sym-299693"></a>

## google::protobuf::internal::CallOnceInitializedMutex::get::__anon084a82ed0102

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 108 · function

```
google::protobuf::internal::CallOnceInitializedMutex::get::__anon084a82ed0102
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&]
108 Операция — ::new (static_cast<void*>(&buf_)) T()
```

<a id="sym-299694"></a>

## google::protobuf::internal::WrappedMutex::WrappedMutex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 122 · prototype

```
google::protobuf::internal::WrappedMutex::WrappedMutex()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-299695"></a>

## google::protobuf::internal::WrappedMutex::Lock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 126 · function

```
void google::protobuf::internal::WrappedMutex::Lock()
```

Передаёт управление mu_.lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 126–126

```
126 Вызывает mu_.lock()
```

<a id="sym-299696"></a>

## google::protobuf::internal::WrappedMutex::Unlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 127 · function

```
void google::protobuf::internal::WrappedMutex::Unlock()
```

Передаёт управление mu_.unlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 127–127

```
127 Вызывает mu_.unlock()
```

<a id="sym-299697"></a>

## google::protobuf::internal::WrappedMutex::AssertHeld

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 130 · function

```
void google::protobuf::internal::WrappedMutex::AssertHeld() const
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-299698"></a>

## google::protobuf::internal::MutexLock::GOOGLE_PROTOBUF_ACQUIRE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 147 · function

```
Mutex * mu google::protobuf::internal::MutexLock::GOOGLE_PROTOBUF_ACQUIRE(mu)
```

AST · строки 147–149

```
147 Инициализирует — : mu_(mu)
148 Вызывает this->mu_->Lock()
```

<a id="sym-299699"></a>

## google::protobuf::internal::MutexLock::GOOGLE_PROTOBUF_RELEASE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 150 · function

```
~MutexLock () google::protobuf::internal::MutexLock::GOOGLE_PROTOBUF_RELEASE()
```

Передаёт управление this->mu_->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает this->mu_->Unlock()
```

<a id="sym-299700"></a>

## google::protobuf::internal::MutexLock::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 154 · prototype

```
google::protobuf::internal::MutexLock::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MutexLock)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299701"></a>

## google::protobuf::internal::MutexLockMaybe::MutexLockMaybe

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 164 · function

```
google::protobuf::internal::MutexLockMaybe::MutexLockMaybe(Mutex * mu)
```

AST · строки 164–165

```
164 Инициализирует — : mu_(mu)
165 Если (this->mu_ != nullptr)
165   Вызывает this->mu_->Lock()
```

<a id="sym-299702"></a>

## google::protobuf::internal::MutexLockMaybe::~MutexLockMaybe

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 166 · function

```
google::protobuf::internal::MutexLockMaybe::~MutexLockMaybe()
```

AST · строки 166–166

```
166 Если (this->mu_ != nullptr)
166   Вызывает this->mu_->Unlock()
```

<a id="sym-299703"></a>

## google::protobuf::internal::MutexLockMaybe::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 169 · prototype

```
google::protobuf::internal::MutexLockMaybe::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MutexLockMaybe)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299704"></a>

## google::protobuf::internal::ThreadLocalStorage::ThreadLocalStorage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 176 · function

```
google::protobuf::internal::ThreadLocalStorage::ThreadLocalStorage()
```

Передаёт управление pthread_key_create с аргументами &key_, &ThreadLocalStorage::Delete. Сам вызов записан как отдельная инструкция.

AST · строки 176–178

```
177 Вызывает pthread_key_create(&key_, &ThreadLocalStorage::Delete)
```

<a id="sym-299705"></a>

## google::protobuf::internal::ThreadLocalStorage::~ThreadLocalStorage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 179 · function

```
google::protobuf::internal::ThreadLocalStorage::~ThreadLocalStorage()
```

Передаёт управление pthread_key_delete с аргументами key_. Сам вызов записан как отдельная инструкция.

AST · строки 179–181

```
180 Вызывает pthread_key_delete(key_)
```

<a id="sym-299706"></a>

## google::protobuf::internal::ThreadLocalStorage::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 182 · function

```
T * google::protobuf::internal::ThreadLocalStorage::Get()
```

AST · строки 182–189

```
183 Объявляет — T* result = static_cast<T*>(pthread_getspecific(key_));
184 Если (result == nullptr)
185   Записывает в result значение new T()
186   Вызывает pthread_setspecific(key_, result)
188 Возвращает result
```

<a id="sym-299707"></a>

## google::protobuf::internal::ThreadLocalStorage::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 191 · function

```
void google::protobuf::internal::ThreadLocalStorage::Delete(void * value)
```

AST · строки 191–193

```
192 Операция — delete static_cast<T*>(value)
```

<a id="sym-299708"></a>

## google::protobuf::internal::ThreadLocalStorage::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/mutex.h, строка 196 · prototype

```
google::protobuf::internal::ThreadLocalStorage::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ThreadLocalStorage)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-299709"></a>

## google::protobuf::internal::call_once

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/once.h, строка 45 · function

```
void google::protobuf::internal::call_once(Args &&...args)
```

AST · строки 45–47

```
46 Вызывает std::call_once(std::forward<Args>(args)...)
```

<a id="sym-299710"></a>

## google::protobuf::__sanitizer_unaligned_load16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 156 · prototype

```
uint16_t google::protobuf::__sanitizer_unaligned_load16(const void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 167](symbols-0300.md#sym-299716)

<a id="sym-299711"></a>

## google::protobuf::__sanitizer_unaligned_load32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 157 · prototype

```
uint32_t google::protobuf::__sanitizer_unaligned_load32(const void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-0300.md#sym-299717)

<a id="sym-299712"></a>

## google::protobuf::__sanitizer_unaligned_load64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 158 · prototype

```
uint64_t google::protobuf::__sanitizer_unaligned_load64(const void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 175](symbols-0300.md#sym-299718)

<a id="sym-299713"></a>

## google::protobuf::__sanitizer_unaligned_store16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 159 · prototype

```
void google::protobuf::__sanitizer_unaligned_store16(void * p,uint16_t v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-0300.md#sym-299719)

<a id="sym-299714"></a>

## google::protobuf::__sanitizer_unaligned_store32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 160 · prototype

```
void google::protobuf::__sanitizer_unaligned_store32(void * p,uint32_t v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-0300.md#sym-299720)

<a id="sym-299715"></a>

## google::protobuf::__sanitizer_unaligned_store64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 161 · prototype

```
void google::protobuf::__sanitizer_unaligned_store64(void * p,uint64_t v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 187](symbols-0300.md#sym-299721)

<a id="sym-299716"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 166 · function

```
uint16 google::protobuf::GOOGLE_UNALIGNED_LOAD16(const void * p)
```

Возвращает результат __sanitizer_unaligned_load16 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–168

```
167 Возвращает __sanitizer_unaligned_load16(p)
```

<a id="sym-299717"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 170 · function

```
uint32 google::protobuf::GOOGLE_UNALIGNED_LOAD32(const void * p)
```

Возвращает результат __sanitizer_unaligned_load32 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–172

```
171 Возвращает __sanitizer_unaligned_load32(p)
```

<a id="sym-299718"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 174 · function

```
uint64 google::protobuf::GOOGLE_UNALIGNED_LOAD64(const void * p)
```

Возвращает результат __sanitizer_unaligned_load64 с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает __sanitizer_unaligned_load64(p)
```

<a id="sym-299719"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 178 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE16(void * p,uint16 v)
```

Передаёт управление __sanitizer_unaligned_store16 с аргументами p, v. Сам вызов записан как отдельная инструкция.

AST · строки 178–180

```
179 Вызывает __sanitizer_unaligned_store16(p, v)
```

<a id="sym-299720"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 182 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE32(void * p,uint32 v)
```

Передаёт управление __sanitizer_unaligned_store32 с аргументами p, v. Сам вызов записан как отдельная инструкция.

AST · строки 182–184

```
183 Вызывает __sanitizer_unaligned_store32(p, v)
```

<a id="sym-299721"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 186 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE64(void * p,uint64 v)
```

Передаёт управление __sanitizer_unaligned_store64 с аргументами p, v. Сам вызов записан как отдельная инструкция.

AST · строки 186–188

```
187 Вызывает __sanitizer_unaligned_store64(p, v)
```

<a id="sym-299722"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 201 · function

```
uint16 google::protobuf::GOOGLE_UNALIGNED_LOAD16(const void * p)
```

AST · строки 201–205

```
202 Объявляет — uint16 t;
203 Вызывает memcpy(&t, p, sizeof t)
204 Возвращает t
```

<a id="sym-299723"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 207 · function

```
uint32 google::protobuf::GOOGLE_UNALIGNED_LOAD32(const void * p)
```

AST · строки 207–211

```
208 Объявляет — uint32 t;
209 Вызывает memcpy(&t, p, sizeof t)
210 Возвращает t
```

<a id="sym-299724"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 213 · function

```
uint64 google::protobuf::GOOGLE_UNALIGNED_LOAD64(const void * p)
```

AST · строки 213–217

```
214 Объявляет — uint64 t;
215 Вызывает memcpy(&t, p, sizeof t)
216 Возвращает t
```

<a id="sym-299725"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 219 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE16(void * p,uint16 v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 219–221

```
220 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-299726"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 223 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE32(void * p,uint32 v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 223–225

```
224 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-299727"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 227 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE64(void * p,uint64 v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 227–229

```
228 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-299728"></a>

## google::protobuf::bswap_16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 254 · function

```
uint16 google::protobuf::bswap_16(uint16 x)
```

AST · строки 254–256

```
255 Возвращает static_cast<uint16>(((x & 0xFF) << 8) | ((x & 0xFF00) >> 8))
```

<a id="sym-299729"></a>

## google::protobuf::bswap_32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 261 · function

```
uint32 google::protobuf::bswap_32(uint32 x)
```

AST · строки 261–266

```
262 Возвращает (((x & 0xFF) << 24) | ((x & 0xFF00) << 8) | ((x & 0xFF0000) >> 8) | ((x & 0xFF000000) >> 24))
```

<a id="sym-299730"></a>

## google::protobuf::bswap_64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 271 · function

```
uint64 google::protobuf::bswap_64(uint64 x)
```

AST · строки 271–279

```
272 Возвращает (((x & uint64_t{0xFFu}) << 56) | ((x & uint64_t{0xFF00u}) << 40) | ((x & uint64_t{0xFF0000u}) << 24) | ((x & uint64_t{0xFF000000u}) << 8) | ((x & uint64_t{0xFF00000000u}) >> 8) | ((x & uint64_t{0xFF0000000000u}) >> 24) | ((x & uint64_t{0xFF000000000000u}) >> 40) | ((x & uint64_t{0xFF00000000000000u}) >> 56))
```

<a id="sym-299731"></a>

## google::protobuf::Bits::Log2FloorNonZero

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 290 · function

```
uint32 google::protobuf::Bits::Log2FloorNonZero(uint32 n)
```

AST · строки 290–300

```
291 Ветка препроцессора — #if defined(__GNUC__)
292   Возвращает 31 ^ static_cast<uint32>(__builtin_clz(n))
293   Ветка препроцессора — #elif defined(_MSC_VER)
294     Объявляет — unsigned long where;
295     Вызывает _BitScanReverse(&where, n)
296     Возвращает where
297     Ветка препроцессора — #else
298       Возвращает Log2FloorNonZero_Portable(n)
```

<a id="sym-299732"></a>

## google::protobuf::Bits::Log2FloorNonZero64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 302 · function

```
uint32 google::protobuf::Bits::Log2FloorNonZero64(uint64 n)
```

AST · строки 302–318

```
309 Ветка препроцессора — #if defined(__GNUC__) && !defined(GOOGLE_PROTOBUF_USE_PORTABLE_LOG2)
310   Возвращает 63 ^ static_cast<uint32>(__builtin_clzll(n))
311   Ветка препроцессора — #elif defined(_MSC_VER) && defined(_M_X64)
312     Объявляет — unsigned long where;
313     Вызывает _BitScanReverse64(&where, n)
314     Возвращает where
315     Ветка препроцессора — #else
316       Возвращает Log2FloorNonZero64_Portable(n)
```

<a id="sym-299733"></a>

## google::protobuf::Bits::Log2FloorNonZero_Portable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 320 · function

```
int google::protobuf::Bits::Log2FloorNonZero_Portable(uint32 n)
```

AST · строки 320–335

```
321 Если (n == 0)
322   Возвращает -1
323 Объявляет — int log = 0;
324 Объявляет — uint32 value = n;
325 Цикл — for (int i = 4; i >= 0; --i)
326   Объявляет — int shift = (1 << i);
327   Объявляет — uint32 x = value >> shift;
328   Если (x != 0)
329     Записывает в value значение x
330     Обновляет log операцией += с shift
333 Вызывает assert(value == 1)
334 Возвращает log
```

<a id="sym-299734"></a>

## google::protobuf::Bits::Log2FloorNonZero64_Portable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 337 · function

```
int google::protobuf::Bits::Log2FloorNonZero64_Portable(uint64 n)
```

AST · строки 337–345

```
338 Объявляет — const uint32 topbits = static_cast<uint32>(n >> 32);
339 Если (topbits == 0)
341   Возвращает static_cast<int>(Log2FloorNonZero(static_cast<uint32>(n)))
342 Иначе
343   Возвращает 32 + static_cast<int>(Log2FloorNonZero(topbits))
```

<a id="sym-299735"></a>

## google::protobuf::ghtonl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 350 · prototype

```
PROTOBUF_EXPORT uint32 google::protobuf::ghtonl(uint32 x)
```

Комментарий исходника

```
===================================================================
from google3/util/endian/endian.h
```

<a id="sym-299736"></a>

## google::protobuf::BigEndian::FromHost16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 356 · function

```
uint16 google::protobuf::BigEndian::FromHost16(uint16 x)
```

Возвращает результат bswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает bswap_16(x)
```

<a id="sym-299737"></a>

## google::protobuf::BigEndian::ToHost16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 357 · function

```
uint16 google::protobuf::BigEndian::ToHost16(uint16 x)
```

Возвращает результат bswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает bswap_16(x)
```

<a id="sym-299738"></a>

## google::protobuf::BigEndian::FromHost32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 359 · function

```
uint32 google::protobuf::BigEndian::FromHost32(uint32 x)
```

Возвращает результат bswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–359

```
359 Возвращает bswap_32(x)
```

<a id="sym-299739"></a>

## google::protobuf::BigEndian::ToHost32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 360 · function

```
uint32 google::protobuf::BigEndian::ToHost32(uint32 x)
```

Возвращает результат bswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает bswap_32(x)
```

<a id="sym-299740"></a>

## google::protobuf::BigEndian::FromHost64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 362 · function

```
uint64 google::protobuf::BigEndian::FromHost64(uint64 x)
```

Возвращает результат bswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–362

```
362 Возвращает bswap_64(x)
```

<a id="sym-299741"></a>

## google::protobuf::BigEndian::ToHost64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 363 · function

```
uint64 google::protobuf::BigEndian::ToHost64(uint64 x)
```

Возвращает результат bswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–363

```
363 Возвращает bswap_64(x)
```

<a id="sym-299742"></a>

## google::protobuf::BigEndian::IsLittleEndian

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 365 · function

```
bool google::protobuf::BigEndian::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 365–365

```
365 Возвращает true
```

<a id="sym-299743"></a>

## google::protobuf::BigEndian::Load16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 383 · function

```
uint16 google::protobuf::BigEndian::Load16(const void * p)
```

AST · строки 383–385

```
384 Возвращает ToHost16(GOOGLE_UNALIGNED_LOAD16(p))
```

<a id="sym-299744"></a>

## google::protobuf::BigEndian::Store16

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 387 · function

```
void google::protobuf::BigEndian::Store16(void * p,uint16 v)
```

AST · строки 387–389

```
388 Вызывает GOOGLE_UNALIGNED_STORE16(p, FromHost16(v))
```

<a id="sym-299745"></a>

## google::protobuf::BigEndian::Load32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 391 · function

```
uint32 google::protobuf::BigEndian::Load32(const void * p)
```

AST · строки 391–393

```
392 Возвращает ToHost32(GOOGLE_UNALIGNED_LOAD32(p))
```

<a id="sym-299746"></a>

## google::protobuf::BigEndian::Store32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 395 · function

```
void google::protobuf::BigEndian::Store32(void * p,uint32 v)
```

AST · строки 395–397

```
396 Вызывает GOOGLE_UNALIGNED_STORE32(p, FromHost32(v))
```

<a id="sym-299747"></a>

## google::protobuf::BigEndian::Load64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 399 · function

```
uint64 google::protobuf::BigEndian::Load64(const void * p)
```

AST · строки 399–401

```
400 Возвращает ToHost64(GOOGLE_UNALIGNED_LOAD64(p))
```

<a id="sym-299748"></a>

## google::protobuf::BigEndian::Store64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/port.h, строка 403 · function

```
void google::protobuf::BigEndian::Store64(void * p,uint64 v)
```

AST · строки 403–405

```
404 Вызывает GOOGLE_UNALIGNED_STORE64(p, FromHost64(v))
```

<a id="sym-299749"></a>

## google::protobuf::util::status_internal::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 69 · prototype

```
google::protobuf::util::status_internal::Status::Status()
```

Комментарий исходника

```
Creates a "successful" status.
```

<a id="sym-299750"></a>

## google::protobuf::util::status_internal::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 75 · prototype

```
google::protobuf::util::status_internal::Status::Status(StatusCode error_code,StringPiece error_message)
```

Комментарий исходника

```
Create a status in the canonical error space with the specified
code, and error message.  If "code == 0", error_message is
ignored and a Status object identical to Status::kOk is
constructed.
```

<a id="sym-299751"></a>

## google::protobuf::util::status_internal::Status::Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 76 · prototype

```
google::protobuf::util::status_internal::Status::Status(const Status &)
```

Реализация для этой записи пока не установлена.

<a id="sym-299752"></a>

## google::protobuf::util::status_internal::Status::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 77 · prototype

```
Status & google::protobuf::util::status_internal::Status::operator =(const Status & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-299753"></a>

## google::protobuf::util::status_internal::Status::~Status

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 78 · function

```
google::protobuf::util::status_internal::Status::~Status()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-299754"></a>

## google::protobuf::util::status_internal::Status::ok

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 81 · function

```
bool google::protobuf::util::status_internal::Status::ok() const
```

Результат определяет оператор == для левого операнда error_code_ и правого операнда StatusCode::kOk.

AST · строки 81–81

```
81 Возвращает error_code_ == StatusCode::kOk
```

<a id="sym-299755"></a>

## google::protobuf::util::status_internal::Status::code

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 82 · function

```
StatusCode google::protobuf::util::status_internal::Status::code() const
```

AST · строки 82–82

```
82 Возвращает error_code_
```

<a id="sym-299756"></a>

## google::protobuf::util::status_internal::Status::message

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 83 · function

```
StringPiece google::protobuf::util::status_internal::Status::message() const
```

AST · строки 83–85

```
84 Возвращает error_message_
```

<a id="sym-299757"></a>

## google::protobuf::util::status_internal::Status::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 87 · prototype

```
bool google::protobuf::util::status_internal::Status::operator ==(const Status & x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299758"></a>

## google::protobuf::util::status_internal::Status::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 88 · function

```
bool google::protobuf::util::status_internal::Status::operator !=(const Status & x) const
```

AST · строки 88–90

```
89 Возвращает !operator==(x)
```

<a id="sym-299759"></a>

## google::protobuf::util::status_internal::Status::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 93 · prototype

```
std::string google::protobuf::util::status_internal::Status::ToString() const
```

Комментарий исходника

```
Return a combination of the error code name and message.
```

<a id="sym-299760"></a>

## google::protobuf::util::status_internal::OkStatus

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 102 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::OkStatus()
```

Комментарий исходника

```
Returns an OK status, equivalent to a default constructed instance. Prefer
usage of `OkStatus()` when constructing such an OK status.
```

<a id="sym-299761"></a>

## google::protobuf::util::status_internal::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 105 · prototype

```
PROTOBUF_EXPORT std::ostream & google::protobuf::util::status_internal::operator <<(std::ostream & os,const Status & x)
```

Комментарий исходника

```
Prints a human-readable representation of 'x' to 'os'.
```

<a id="sym-299762"></a>

## google::protobuf::util::status_internal::IsAborted

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 109 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsAborted(const Status & status)
```

Комментарий исходника

```
These convenience functions return `true` if a given status matches the
`StatusCode` error code of its associated function.
```

<a id="sym-299763"></a>

## google::protobuf::util::status_internal::IsAlreadyExists

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 110 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsAlreadyExists(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299764"></a>

## google::protobuf::util::status_internal::IsCancelled

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 111 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsCancelled(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299765"></a>

## google::protobuf::util::status_internal::IsDataLoss

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 112 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsDataLoss(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299766"></a>

## google::protobuf::util::status_internal::IsDeadlineExceeded

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 113 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsDeadlineExceeded(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299767"></a>

## google::protobuf::util::status_internal::IsFailedPrecondition

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 114 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsFailedPrecondition(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299768"></a>

## google::protobuf::util::status_internal::IsInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 115 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsInternal(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299769"></a>

## google::protobuf::util::status_internal::IsInvalidArgument

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 116 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsInvalidArgument(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299770"></a>

## google::protobuf::util::status_internal::IsNotFound

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 117 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsNotFound(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299771"></a>

## google::protobuf::util::status_internal::IsOutOfRange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 118 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsOutOfRange(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299772"></a>

## google::protobuf::util::status_internal::IsPermissionDenied

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 119 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsPermissionDenied(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299773"></a>

## google::protobuf::util::status_internal::IsResourceExhausted

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 120 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsResourceExhausted(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299774"></a>

## google::protobuf::util::status_internal::IsUnauthenticated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 121 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsUnauthenticated(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299775"></a>

## google::protobuf::util::status_internal::IsUnavailable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 122 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsUnavailable(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299776"></a>

## google::protobuf::util::status_internal::IsUnimplemented

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 123 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsUnimplemented(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299777"></a>

## google::protobuf::util::status_internal::IsUnknown

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 124 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::util::status_internal::IsUnknown(const Status & status)
```

Реализация для этой записи пока не установлена.

<a id="sym-299778"></a>

## google::protobuf::util::status_internal::AbortedError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 133 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::AbortedError(StringPiece message)
```

Комментарий исходника

```
These convenience functions create an `Status` object with an error code as
indicated by the associated function name, using the error message passed in
`message`.

These functions are intentionally named `*Error` rather than `*Status` to
match the names from Abseil:
https://github.com/abseil/abseil-cpp/blob/2e9532cc6c701a8323d0cffb468999ab804095ab/absl/status/status.h#L716
```

<a id="sym-299779"></a>

## google::protobuf::util::status_internal::AlreadyExistsError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 134 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::AlreadyExistsError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299780"></a>

## google::protobuf::util::status_internal::CancelledError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 135 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::CancelledError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299781"></a>

## google::protobuf::util::status_internal::DataLossError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 136 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::DataLossError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299782"></a>

## google::protobuf::util::status_internal::DeadlineExceededError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 137 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::DeadlineExceededError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299783"></a>

## google::protobuf::util::status_internal::FailedPreconditionError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 138 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::FailedPreconditionError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299784"></a>

## google::protobuf::util::status_internal::InternalError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 139 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::InternalError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299785"></a>

## google::protobuf::util::status_internal::InvalidArgumentError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 140 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::InvalidArgumentError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299786"></a>

## google::protobuf::util::status_internal::NotFoundError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 141 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::NotFoundError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299787"></a>

## google::protobuf::util::status_internal::OutOfRangeError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 142 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::OutOfRangeError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299788"></a>

## google::protobuf::util::status_internal::PermissionDeniedError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 143 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::PermissionDeniedError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299789"></a>

## google::protobuf::util::status_internal::ResourceExhaustedError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 144 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::ResourceExhaustedError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299790"></a>

## google::protobuf::util::status_internal::UnauthenticatedError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 145 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::UnauthenticatedError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299791"></a>

## google::protobuf::util::status_internal::UnavailableError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 146 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::UnavailableError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299792"></a>

## google::protobuf::util::status_internal::UnimplementedError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 147 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::UnimplementedError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299793"></a>

## google::protobuf::util::status_internal::UnknownError

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/status.h, строка 148 · prototype

```
PROTOBUF_EXPORT Status google::protobuf::util::status_internal::UnknownError(StringPiece message)
```

Реализация для этой записи пока не установлена.

<a id="sym-299794"></a>

## google::protobuf::STLStringResizeUninitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stl_util.h, строка 52 · function

```
void google::protobuf::STLStringResizeUninitialized(std::string * s,size_t new_size)
```

Передаёт управление s->resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 52–54

```
53 Вызывает s->resize(new_size)
```

<a id="sym-299795"></a>

## google::protobuf::STLStringResizeUninitializedAmortized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stl_util.h, строка 58 · function

```
void google::protobuf::STLStringResizeUninitializedAmortized(std::string * s,size_t new_size)
```

AST · строки 58–66

```
60 Объявляет — const size_t cap = s->capacity();
61 Если (new_size > cap)
63   Вызывает s->reserve(std::max<size_t>(new_size, 2 * cap))
65 Вызывает STLStringResizeUninitialized(s, new_size)
```

<a id="sym-299796"></a>

## google::protobuf::string_as_array

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stl_util.h, строка 80 · function

```
char * google::protobuf::string_as_array(std::string * str)
```

AST · строки 80–83

```
82 Возвращает str->empty() ? nullptr : &*str->begin()
```

<a id="sym-299797"></a>

## google::protobuf::stringpiece_internal::StringPiece::CheckSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 185 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::CheckSize(size_type size)
```

AST · строки 185–194

```
186 Ветка препроцессора — #if !defined(NDEBUG) || defined(_FORTIFY_SOURCE) && _FORTIFY_SOURCE > 0
187   Если (PROTOBUF_PREDICT_FALSE(size > kMaxSize))
190     Вызывает LogFatalSizeTooBig(size, "string length exceeds max size")
193 Возвращает size
```

<a id="sym-299798"></a>

## google::protobuf::stringpiece_internal::StringPiece::LogFatalSizeTooBig

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 197 · prototype

```
void google::protobuf::stringpiece_internal::StringPiece::LogFatalSizeTooBig(size_type size,const char * details)
```

Комментарий исходника

```
Out-of-line error path.
```

<a id="sym-299799"></a>

## google::protobuf::stringpiece_internal::StringPiece::StringPiece

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 206 · function

```
google::protobuf::stringpiece_internal::StringPiece::StringPiece()
```

AST · строки 206–206

```
206 Инициализирует — : ptr_(nullptr), length_(0)
206 Пустое тело функции.
```

<a id="sym-299800"></a>

## google::protobuf::stringpiece_internal::StringPiece::StringPiece

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 208 · function

```
google::protobuf::stringpiece_internal::StringPiece::StringPiece(const char * str)
```

AST · строки 208–213

```
209 Инициализирует — : ptr_(str), length_(0)
210 Если (str != nullptr)
211   Записывает в length_ значение CheckSize(strlen(str))
```

<a id="sym-299801"></a>

## google::protobuf::stringpiece_internal::StringPiece::StringPiece

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 216 · function

```
google::protobuf::stringpiece_internal::StringPiece::StringPiece(const std::basic_string<char,std::char_traits<char>,Allocator> & str)
```

AST · строки 216–220

```
218 Инициализирует — : ptr_(str.data()), length_(0)
219 Записывает в length_ значение CheckSize(str.size())
```

<a id="sym-299802"></a>

## google::protobuf::stringpiece_internal::StringPiece::StringPiece

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 223 · function

```
google::protobuf::stringpiece_internal::StringPiece::StringPiece(std::string_view str)
```

AST · строки 223–227

```
225 Инициализирует — : ptr_(str.data()), length_(0)
226 Записывает в length_ значение CheckSize(str.size())
```

<a id="sym-299803"></a>

## google::protobuf::stringpiece_internal::StringPiece::StringPiece

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 230 · function

```
google::protobuf::stringpiece_internal::StringPiece::StringPiece(const char * offset,size_type len)
```

AST · строки 230–231

```
231 Инициализирует — : ptr_(offset), length_(CheckSize(len))
231 Пустое тело функции.
```

<a id="sym-299804"></a>

## google::protobuf::stringpiece_internal::StringPiece::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 237 · function

```
const_pointer google::protobuf::stringpiece_internal::StringPiece::data() const
```

AST · строки 237–237

```
237 Возвращает ptr_
```

<a id="sym-299805"></a>

## google::protobuf::stringpiece_internal::StringPiece::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 238 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::size() const
```

AST · строки 238–238

```
238 Возвращает length_
```

<a id="sym-299806"></a>

## google::protobuf::stringpiece_internal::StringPiece::length

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 239 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::length() const
```

AST · строки 239–239

```
239 Возвращает length_
```

<a id="sym-299807"></a>

## google::protobuf::stringpiece_internal::StringPiece::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 240 · function

```
bool google::protobuf::stringpiece_internal::StringPiece::empty() const
```

Результат определяет оператор == для левого операнда length_ и правого операнда 0.

AST · строки 240–240

```
240 Возвращает length_ == 0
```

<a id="sym-299808"></a>

## google::protobuf::stringpiece_internal::StringPiece::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 242 · function

```
char google::protobuf::stringpiece_internal::StringPiece::operator [](size_type i) const
```

AST · строки 242–245

```
243 Вызывает assert(i < length_)
244 Возвращает ptr_[i]
```

<a id="sym-299809"></a>

## google::protobuf::stringpiece_internal::StringPiece::remove_prefix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 247 · function

```
void google::protobuf::stringpiece_internal::StringPiece::remove_prefix(size_type n)
```

AST · строки 247–251

```
248 Вызывает assert(length_ >= n)
249 Обновляет ptr_ операцией += с n
250 Обновляет length_ операцией -= с n
```

<a id="sym-299810"></a>

## google::protobuf::stringpiece_internal::StringPiece::remove_suffix

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 253 · function

```
void google::protobuf::stringpiece_internal::StringPiece::remove_suffix(size_type n)
```

AST · строки 253–256

```
254 Вызывает assert(length_ >= n)
255 Обновляет length_ операцией -= с n
```

<a id="sym-299811"></a>

## google::protobuf::stringpiece_internal::StringPiece::compare

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 259 · function

```
int google::protobuf::stringpiece_internal::StringPiece::compare(StringPiece x) const
```

AST · строки 259–267

```
260 Объявляет — size_type min_size = length_ < x.length_ ? length_ : x.length_;
261 Объявляет — int r = memcmp(ptr_, x.ptr_, static_cast<size_t>(min_size));
262 Если (r < 0)
262   Возвращает -1
263 Если (r > 0)
263   Возвращает 1
264 Если (length_ < x.length_)
264   Возвращает -1
265 Если (length_ > x.length_)
265   Возвращает 1
266 Возвращает 0
```

<a id="sym-299812"></a>

## google::protobuf::stringpiece_internal::StringPiece::as_string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 269 · function

```
std::string google::protobuf::stringpiece_internal::StringPiece::as_string() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–269

```
269 Возвращает ToString()
```

<a id="sym-299813"></a>

## google::protobuf::stringpiece_internal::StringPiece::ToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 275 · function

```
std::string google::protobuf::stringpiece_internal::StringPiece::ToString() const
```

AST · строки 275–278

```
276 Если (ptr_ == nullptr)
276   Возвращает ""
277 Возвращает std::string(data(), static_cast<size_type>(size()))
```

<a id="sym-299814"></a>

## google::protobuf::stringpiece_internal::StringPiece::operator std::string

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 280 · function

```
google::protobuf::stringpiece_internal::StringPiece::operator std::string() const
```

Возвращает результат ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 280–280

```
280 Возвращает ToString()
```

<a id="sym-299815"></a>

## google::protobuf::stringpiece_internal::StringPiece::CopyToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 282 · prototype

```
void google::protobuf::stringpiece_internal::StringPiece::CopyToString(std::string * target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299816"></a>

## google::protobuf::stringpiece_internal::StringPiece::AppendToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 283 · prototype

```
void google::protobuf::stringpiece_internal::StringPiece::AppendToString(std::string * target) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299817"></a>

## google::protobuf::stringpiece_internal::StringPiece::starts_with

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 285 · function

```
bool google::protobuf::stringpiece_internal::StringPiece::starts_with(StringPiece x) const
```

AST · строки 285–288

```
286 Возвращает (length_ >= x.length_) && (memcmp(ptr_, x.ptr_, static_cast<size_t>(x.length_)) == 0)
```

<a id="sym-299818"></a>

## google::protobuf::stringpiece_internal::StringPiece::ends_with

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 290 · function

```
bool google::protobuf::stringpiece_internal::StringPiece::ends_with(StringPiece x) const
```

AST · строки 290–294

```
291 Возвращает ((length_ >= x.length_) && (memcmp(ptr_ + (length_-x.length_), x.ptr_, static_cast<size_t>(x.length_)) == 0))
```

<a id="sym-299819"></a>

## google::protobuf::stringpiece_internal::StringPiece::Consume

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 299 · prototype

```
bool google::protobuf::stringpiece_internal::StringPiece::Consume(StringPiece x)
```

Комментарий исходника

```
Checks whether StringPiece starts with x and if so advances the beginning
of it to past the match.  It's basically a shortcut for starts_with
followed by remove_prefix.
```

<a id="sym-299820"></a>

## google::protobuf::stringpiece_internal::StringPiece::ConsumeFromEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 301 · prototype

```
bool google::protobuf::stringpiece_internal::StringPiece::ConsumeFromEnd(StringPiece x)
```

Комментарий исходника

```
Like above but for the end of the string.
```

<a id="sym-299821"></a>

## google::protobuf::stringpiece_internal::StringPiece::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 305 · function

```
const_iterator google::protobuf::stringpiece_internal::StringPiece::begin() const
```

AST · строки 305–305

```
305 Возвращает ptr_
```

<a id="sym-299822"></a>

## google::protobuf::stringpiece_internal::StringPiece::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 306 · function

```
const_iterator google::protobuf::stringpiece_internal::StringPiece::end() const
```

AST · строки 306–306

```
306 Возвращает ptr_ + length_
```

<a id="sym-299823"></a>

## google::protobuf::stringpiece_internal::StringPiece::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 307 · function

```
const_reverse_iterator google::protobuf::stringpiece_internal::StringPiece::rbegin() const
```

Возвращает результат const_reverse_iterator с аргументами ptr_ + length_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–309

```
308 Возвращает const_reverse_iterator(ptr_ + length_)
```

<a id="sym-299824"></a>

## google::protobuf::stringpiece_internal::StringPiece::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 310 · function

```
const_reverse_iterator google::protobuf::stringpiece_internal::StringPiece::rend() const
```

Возвращает результат const_reverse_iterator с аргументами ptr_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–312

```
311 Возвращает const_reverse_iterator(ptr_)
```

<a id="sym-299825"></a>

## google::protobuf::stringpiece_internal::StringPiece::max_size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 313 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::max_size() const
```

AST · строки 313–313

```
313 Возвращает length_
```

<a id="sym-299826"></a>

## google::protobuf::stringpiece_internal::StringPiece::capacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 314 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::capacity() const
```

AST · строки 314–314

```
314 Возвращает length_
```

<a id="sym-299827"></a>

## google::protobuf::stringpiece_internal::StringPiece::copy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 317 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::copy(char * buf,size_type n,size_type pos=0) const
```

Комментарий исходника

```
cpplint.py emits a false positive [build/include_what_you_use]
```

<a id="sym-299828"></a>

## google::protobuf::stringpiece_internal::StringPiece::contains

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 319 · prototype

```
bool google::protobuf::stringpiece_internal::StringPiece::contains(StringPiece s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299829"></a>

## google::protobuf::stringpiece_internal::StringPiece::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 321 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find(StringPiece s,size_type pos=0) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 328](symbols-0300.md#sym-299834)

<a id="sym-299830"></a>

## google::protobuf::stringpiece_internal::StringPiece::find

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 322 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find(char c,size_type pos=0) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 328](symbols-0300.md#sym-299834)

<a id="sym-299831"></a>

## google::protobuf::stringpiece_internal::StringPiece::rfind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 323 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::rfind(StringPiece s,size_type pos=npos) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 334](symbols-0300.md#sym-299838)

<a id="sym-299832"></a>

## google::protobuf::stringpiece_internal::StringPiece::rfind

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 324 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::rfind(char c,size_type pos=npos) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 334](symbols-0300.md#sym-299838)

<a id="sym-299833"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_first_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 326 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_first_of(StringPiece s,size_type pos=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299834"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_first_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 327 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_first_of(char c,size_type pos=0) const
```

Возвращает результат find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–329

```
328 Возвращает find(c, pos)
```

<a id="sym-299835"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_first_not_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 330 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_first_not_of(StringPiece s,size_type pos=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299836"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_first_not_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 331 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_first_not_of(char c,size_type pos=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299837"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_last_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 332 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_last_of(StringPiece s,size_type pos=npos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299838"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_last_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 333 · function

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_last_of(char c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–335

```
334 Возвращает rfind(c, pos)
```

<a id="sym-299839"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_last_not_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 336 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_last_not_of(StringPiece s,size_type pos=npos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299840"></a>

## google::protobuf::stringpiece_internal::StringPiece::find_last_not_of

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 337 · prototype

```
size_type google::protobuf::stringpiece_internal::StringPiece::find_last_not_of(char c,size_type pos=npos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299841"></a>

## google::protobuf::stringpiece_internal::StringPiece::substr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 339 · prototype

```
StringPiece google::protobuf::stringpiece_internal::StringPiece::substr(size_type pos,size_type n=npos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-299842"></a>

## google::protobuf::stringpiece_internal::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 345 · function

```
bool google::protobuf::stringpiece_internal::operator ==(StringPiece x,StringPiece y)
```

AST · строки 345–353

```
346 Объявляет — StringPiece::size_type len = x.size();
347 Если (len != y.size())
348   Возвращает false
351 Возвращает x.data() == y.data() || len <= 0 || memcmp(x.data(), y.data(), static_cast<size_t>(len)) == 0
```

<a id="sym-299843"></a>

## google::protobuf::stringpiece_internal::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 355 · function

```
bool google::protobuf::stringpiece_internal::operator !=(StringPiece x,StringPiece y)
```

AST · строки 355–357

```
356 Возвращает !(x == y)
```

<a id="sym-299844"></a>

## google::protobuf::stringpiece_internal::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 359 · function

```
bool google::protobuf::stringpiece_internal::operator <(StringPiece x,StringPiece y)
```

AST · строки 359–364

```
360 Объявляет — const StringPiece::size_type min_size = x.size() < y.size() ? x.size() : y.size();
362 Объявляет — const int r = memcmp(x.data(), y.data(), static_cast<size_t>(min_size));
363 Возвращает (r < 0) || (r == 0 && x.size() < y.size())
```

<a id="sym-299845"></a>

## google::protobuf::stringpiece_internal::operator >

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 366 · function

```
bool google::protobuf::stringpiece_internal::operator >(StringPiece x,StringPiece y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 366–368

```
367 Возвращает y < x
```

<a id="sym-299846"></a>

## google::protobuf::stringpiece_internal::operator <=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 370 · function

```
bool google::protobuf::stringpiece_internal::operator <=(StringPiece x,StringPiece y)
```

AST · строки 370–372

```
371 Возвращает !(x > y)
```

<a id="sym-299847"></a>

## google::protobuf::stringpiece_internal::operator >=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 374 · function

```
bool google::protobuf::stringpiece_internal::operator >=(StringPiece x,StringPiece y)
```

AST · строки 374–376

```
375 Возвращает !(x < y)
```

<a id="sym-299848"></a>

## google::protobuf::stringpiece_internal::operator <<

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 379 · prototype

```
std::ostream & google::protobuf::stringpiece_internal::operator <<(std::ostream & o,StringPiece piece)
```

Комментарий исходника

```
allow StringPiece to be logged
```

<a id="sym-299849"></a>

## hash::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/stringpiece.h, строка 390 · function

```
size_t hash::operator ()(const StringPiece & s) const
```

AST · строки 390–396

```
391 Объявляет — size_t result = 0;
392 Цикл — for (const char *str = s.data(), *end = str + s.size(); str < end; str++)
393   Записывает в result значение 5 * result + static_cast<size_t>(*str)
395 Возвращает result
```

<a id="sym-299850"></a>

## google::protobuf::ascii_isalnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 68 · function

```
bool google::protobuf::ascii_isalnum(char c)
```

AST · строки 68–72

```
69 Возвращает ('a' <= c && c <= 'z') || ('A' <= c && c <= 'Z') || ('0' <= c && c <= '9')
```

<a id="sym-299851"></a>

## google::protobuf::ascii_isdigit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 74 · function

```
bool google::protobuf::ascii_isdigit(char c)
```

AST · строки 74–76

```
75 Возвращает ('0' <= c && c <= '9')
```

<a id="sym-299852"></a>

## google::protobuf::ascii_isspace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 78 · function

```
bool google::protobuf::ascii_isspace(char c)
```

AST · строки 78–81

```
79 Возвращает c == ' ' || c == '\t' || c == '\n' || c == '\v' || c == '\f' || c == '\r'
```

<a id="sym-299853"></a>

## google::protobuf::ascii_isupper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 83 · function

```
bool google::protobuf::ascii_isupper(char c)
```

AST · строки 83–85

```
84 Возвращает c >= 'A' && c <= 'Z'
```

<a id="sym-299854"></a>

## google::protobuf::ascii_islower

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 87 · function

```
bool google::protobuf::ascii_islower(char c)
```

AST · строки 87–89

```
88 Возвращает c >= 'a' && c <= 'z'
```

<a id="sym-299855"></a>

## google::protobuf::ascii_toupper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 91 · function

```
char google::protobuf::ascii_toupper(char c)
```

AST · строки 91–93

```
92 Возвращает ascii_islower(c) ? c - ('a' - 'A') : c
```

<a id="sym-299856"></a>

## google::protobuf::ascii_tolower

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 95 · function

```
char google::protobuf::ascii_tolower(char c)
```

AST · строки 95–97

```
96 Возвращает ascii_isupper(c) ? c + ('a' - 'A') : c
```

<a id="sym-299857"></a>

## google::protobuf::hex_digit_to_int

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 99 · function

```
int google::protobuf::hex_digit_to_int(char c)
```

AST · строки 99–106

```
101 Объявляет — int x = static_cast<unsigned char>(c);
102 Если (x > '9')
103   Обновляет x операцией += с 9
105 Возвращает x & 0xf
```

<a id="sym-299858"></a>

## google::protobuf::HasPrefixString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 116 · function

```
bool google::protobuf::HasPrefixString(StringPiece str,StringPiece prefix)
```

AST · строки 116–119

```
117 Возвращает str.size() >= prefix.size() && memcmp(str.data(), prefix.data(), prefix.size()) == 0
```

<a id="sym-299859"></a>

## google::protobuf::StripPrefixString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 121 · function

```
std::string google::protobuf::StripPrefixString(const std::string & str,const std::string & prefix)
```

AST · строки 121–128

```
123 Если (HasPrefixString(str, prefix))
124   Возвращает str.substr(prefix.size())
125 Иначе
126   Возвращает str
```

<a id="sym-299860"></a>

## google::protobuf::HasSuffixString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 138 · function

```
bool google::protobuf::HasSuffixString(StringPiece str,StringPiece suffix)
```

AST · строки 138–142

```
139 Возвращает str.size() >= suffix.size() && memcmp(str.data() + str.size() - suffix.size(), suffix.data(), suffix.size()) == 0
```

<a id="sym-299861"></a>

## google::protobuf::StripSuffixString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 144 · function

```
std::string google::protobuf::StripSuffixString(const std::string & str,const std::string & suffix)
```

AST · строки 144–151

```
146 Если (HasSuffixString(str, suffix))
147   Возвращает str.substr(0, str.size() - suffix.size())
148 Иначе
149   Возвращает str
```

<a id="sym-299862"></a>

## google::protobuf::ReplaceCharacters

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 162 · prototype

```
PROTOBUF_EXPORT void google::protobuf::ReplaceCharacters(std::string * s,const char * remove,char replacewith)
```

Комментарий исходника

```
----------------------------------------------------------------------
ReplaceCharacters
Replaces any occurrence of the character 'remove' (or the characters
in 'remove') with the character 'replacewith'.
Good for keeping html characters or protocol characters (\t) out
of places where they might cause a problem.
StripWhitespace
Removes whitespaces from both ends of the given string.
----------------------------------------------------------------------
```

<a id="sym-299863"></a>

## google::protobuf::StripWhitespace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 165 · prototype

```
PROTOBUF_EXPORT void google::protobuf::StripWhitespace(std::string * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-299864"></a>

## google::protobuf::LowerString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 177 · function

```
void google::protobuf::LowerString(std::string * s)
```

AST · строки 177–183

```
178 Объявляет — std::string::iterator end = s->end();
179 Цикл — for (std::string::iterator i = s->begin(); i != end; ++i)
181   Если ('A' <= *i && *i <= 'Z')
181     Обновляет *i операцией += с 'a' - 'A'
```

<a id="sym-299865"></a>

## google::protobuf::UpperString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 185 · function

```
void google::protobuf::UpperString(std::string * s)
```

AST · строки 185–191

```
186 Объявляет — std::string::iterator end = s->end();
187 Цикл — for (std::string::iterator i = s->begin(); i != end; ++i)
189   Если ('a' <= *i && *i <= 'z')
189     Обновляет *i операцией += с 'A' - 'a'
```

<a id="sym-299866"></a>

## google::protobuf::ToUpper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 193 · function

```
void google::protobuf::ToUpper(std::string * s)
```

Передаёт управление UpperString с аргументами s. Сам вызов записан как отдельная инструкция.

AST · строки 193–193

```
193 Вызывает UpperString(s)
```

<a id="sym-299867"></a>

## google::protobuf::ToUpper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 195 · function

```
std::string google::protobuf::ToUpper(const std::string & s)
```

AST · строки 195–199

```
196 Объявляет — std::string out = s;
197 Вызывает UpperString(&out)
198 Возвращает out
```

<a id="sym-299868"></a>

## google::protobuf::StringReplace

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 209 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StringReplace(const std::string & s,const std::string & oldsub,const std::string & newsub,bool replace_all)
```

Реализация для этой записи пока не установлена.

<a id="sym-299869"></a>

## google::protobuf::SplitStringUsing

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 220 · prototype

```
PROTOBUF_EXPORT void google::protobuf::SplitStringUsing(StringPiece full,const char * delim,std::vector<std::string> * res)
```

Комментарий исходника

```
----------------------------------------------------------------------
SplitStringUsing()
Split a string using a character delimiter. Append the components
to 'result'.  If there are consecutive delimiters, this function skips
over all of them.
----------------------------------------------------------------------
```

<a id="sym-299870"></a>

## google::protobuf::SplitStringAllowEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 231 · prototype

```
PROTOBUF_EXPORT void google::protobuf::SplitStringAllowEmpty(StringPiece full,const char * delim,std::vector<std::string> * result)
```

Комментарий исходника

```
Split a string using one or more byte delimiters, presented
as a nul-terminated c string. Append the components to 'result'.
If there are consecutive delimiters, this function will return
corresponding empty strings.  If you want to drop the empty
strings, try SplitStringUsing().

If "full" is the empty string, yields an empty string as the only value.
----------------------------------------------------------------------
```

<a id="sym-299871"></a>

## google::protobuf::Split

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 238 · function

```
std::vector<std::string> google::protobuf::Split(StringPiece full,const char * delim,bool skip_empty=true)
```

AST · строки 238–247

```
240 Объявляет — std::vector<std::string> result;
241 Если (skip_empty)
242   Вызывает SplitStringUsing(full, delim, &result)
243 Иначе
244   Вызывает SplitStringAllowEmpty(full, delim, &result)
246 Возвращает result
```

<a id="sym-299872"></a>

## google::protobuf::JoinStrings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 257 · prototype

```
PROTOBUF_EXPORT void google::protobuf::JoinStrings(const std::vector<std::string> & components,const char * delim,std::string * result)
```

Комментарий исходника

```
----------------------------------------------------------------------
JoinStrings()
These methods concatenate a vector of strings into a C++ string, using
the C-string "delim" as a separator between components. There are two
flavors of the function, one flavor returns the concatenated string,
another takes a pointer to the target string. In the latter case the
target string is cleared and overwritten.
----------------------------------------------------------------------
```

<a id="sym-299873"></a>

## google::protobuf::JoinStrings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 260 · function

```
std::string google::protobuf::JoinStrings(const std::vector<std::string> & components,const char * delim)
```

AST · строки 260–265

```
262 Объявляет — std::string result;
263 Вызывает JoinStrings(components, delim, &result)
264 Возвращает result
```

<a id="sym-299874"></a>

## google::protobuf::UnescapeCEscapeSequences

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 298 · prototype

```
PROTOBUF_EXPORT int google::protobuf::UnescapeCEscapeSequences(const char * source,char * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-299875"></a>

## google::protobuf::UnescapeCEscapeSequences

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 299 · prototype

```
PROTOBUF_EXPORT int google::protobuf::UnescapeCEscapeSequences(const char * source,char * dest,std::vector<std::string> * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-299876"></a>

## google::protobuf::UnescapeCEscapeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 317 · prototype

```
PROTOBUF_EXPORT int google::protobuf::UnescapeCEscapeString(const std::string & src,std::string * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-299877"></a>

## google::protobuf::UnescapeCEscapeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 319 · prototype

```
PROTOBUF_EXPORT int google::protobuf::UnescapeCEscapeString(const std::string & src,std::string * dest,std::vector<std::string> * errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-299878"></a>

## google::protobuf::UnescapeCEscapeString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 322 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::UnescapeCEscapeString(const std::string & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-299879"></a>

## google::protobuf::CEscape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 331 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::CEscape(const std::string & src)
```

Комментарий исходника

```
----------------------------------------------------------------------
CEscape()
Escapes 'src' using C-style escape sequences and returns the resulting
string.

Escaped chars: \n, \r, \t, ", ', \, and !isprint().
----------------------------------------------------------------------
```

<a id="sym-299880"></a>

## google::protobuf::CEscapeAndAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 338 · prototype

```
PROTOBUF_EXPORT void google::protobuf::CEscapeAndAppend(StringPiece src,std::string * dest)
```

Комментарий исходника

```
----------------------------------------------------------------------
CEscapeAndAppend()
Escapes 'src' using C-style escape sequences, and appends the escaped
string to 'dest'.
----------------------------------------------------------------------
```

<a id="sym-299881"></a>

## google::protobuf::strings::Utf8SafeCEscape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 342 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::strings::Utf8SafeCEscape(const std::string & src)
```

Комментарий исходника

```
Like CEscape() but does not escape bytes with the upper bit set.
```

<a id="sym-299882"></a>

## google::protobuf::strings::CHexEscape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 345 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::strings::CHexEscape(const std::string & src)
```

Комментарий исходника

```
Like CEscape() but uses hex (\x) escapes instead of octals.
```

<a id="sym-299883"></a>

## google::protobuf::strto32_adaptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 358 · prototype

```
PROTOBUF_EXPORT int32 google::protobuf::strto32_adaptor(const char * nptr,char ** endptr,int base)
```

Комментарий исходника

```
----------------------------------------------------------------------
strto32()
strtou32()
strto64()
strtou64()
Architecture-neutral plug compatible replacements for strtol() and
strtoul().  Long's have different lengths on ILP-32 and LP-64
platforms, so using these is safer, from the point of view of
overflow behavior, than using the standard libc functions.
----------------------------------------------------------------------
```

<a id="sym-299884"></a>

## google::protobuf::strtou32_adaptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 360 · prototype

```
PROTOBUF_EXPORT uint32 google::protobuf::strtou32_adaptor(const char * nptr,char ** endptr,int base)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 374](symbols-0300.md#sym-299886)

<a id="sym-299885"></a>

## google::protobuf::strto32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 363 · function

```
int32 google::protobuf::strto32(const char * nptr,char ** endptr,int base)
```

AST · строки 363–368

```
364 Если (sizeof(int32) == sizeof(long))
365   Возвращает strtol(nptr, endptr, base)
366 Иначе
367   Возвращает strto32_adaptor(nptr, endptr, base)
```

<a id="sym-299886"></a>

## google::protobuf::strtou32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 370 · function

```
uint32 google::protobuf::strtou32(const char * nptr,char ** endptr,int base)
```

AST · строки 370–375

```
371 Если (sizeof(uint32) == sizeof(unsigned long))
372   Возвращает strtoul(nptr, endptr, base)
373 Иначе
374   Возвращает strtou32_adaptor(nptr, endptr, base)
```

<a id="sym-299887"></a>

## google::protobuf::strto64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 379 · function

```
int64 google::protobuf::strto64(const char * nptr,char ** endptr,int base)
```

AST · строки 379–383

```
380 Операция — static_assert(sizeof(int64) == sizeof(long long), "sizeof_int64_is_not_sizeof_long_long");
382 Возвращает strtoll(nptr, endptr, base)
```

<a id="sym-299888"></a>

## google::protobuf::strtou64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 385 · function

```
uint64 google::protobuf::strtou64(const char * nptr,char ** endptr,int base)
```

AST · строки 385–389

```
386 Операция — static_assert(sizeof(uint64) == sizeof(unsigned long long), "sizeof_uint64_is_not_sizeof_long_long");
388 Возвращает strtoull(nptr, endptr, base)
```

<a id="sym-299889"></a>

## google::protobuf::safe_strtob

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 400 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strtob(StringPiece str,bool * value)
```

Комментарий исходника

```
----------------------------------------------------------------------
safe_strtob()
safe_strto32()
safe_strtou32()
safe_strto64()
safe_strtou64()
safe_strtof()
safe_strtod()
----------------------------------------------------------------------
```

<a id="sym-299890"></a>

## google::protobuf::safe_strto32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 402 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strto32(const std::string & str,int32 * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299891"></a>

## google::protobuf::safe_strtou32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 403 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strtou32(const std::string & str,uint32 * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299892"></a>

## google::protobuf::safe_strto32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 404 · function

```
bool google::protobuf::safe_strto32(const char * str,int32 * value)
```

AST · строки 404–406

```
405 Возвращает safe_strto32(std::string(str), value)
```

<a id="sym-299893"></a>

## google::protobuf::safe_strto32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 407 · function

```
bool google::protobuf::safe_strto32(StringPiece str,int32 * value)
```

AST · строки 407–409

```
408 Возвращает safe_strto32(str.ToString(), value)
```

<a id="sym-299894"></a>

## google::protobuf::safe_strtou32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 410 · function

```
bool google::protobuf::safe_strtou32(const char * str,uint32 * value)
```

AST · строки 410–412

```
411 Возвращает safe_strtou32(std::string(str), value)
```

<a id="sym-299895"></a>

## google::protobuf::safe_strtou32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 413 · function

```
bool google::protobuf::safe_strtou32(StringPiece str,uint32 * value)
```

AST · строки 413–415

```
414 Возвращает safe_strtou32(str.ToString(), value)
```

<a id="sym-299896"></a>

## google::protobuf::safe_strto64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 417 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strto64(const std::string & str,int64 * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299897"></a>

## google::protobuf::safe_strtou64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 418 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strtou64(const std::string & str,uint64 * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299898"></a>

## google::protobuf::safe_strto64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 419 · function

```
bool google::protobuf::safe_strto64(const char * str,int64 * value)
```

AST · строки 419–421

```
420 Возвращает safe_strto64(std::string(str), value)
```

<a id="sym-299899"></a>

## google::protobuf::safe_strto64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 422 · function

```
bool google::protobuf::safe_strto64(StringPiece str,int64 * value)
```

AST · строки 422–424

```
423 Возвращает safe_strto64(str.ToString(), value)
```

<a id="sym-299900"></a>

## google::protobuf::safe_strtou64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 425 · function

```
bool google::protobuf::safe_strtou64(const char * str,uint64 * value)
```

AST · строки 425–427

```
426 Возвращает safe_strtou64(std::string(str), value)
```

<a id="sym-299901"></a>

## google::protobuf::safe_strtou64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 428 · function

```
bool google::protobuf::safe_strtou64(StringPiece str,uint64 * value)
```

AST · строки 428–430

```
429 Возвращает safe_strtou64(str.ToString(), value)
```

<a id="sym-299902"></a>

## google::protobuf::safe_strtof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 432 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strtof(const char * str,float * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299903"></a>

## google::protobuf::safe_strtod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 433 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::safe_strtod(const char * str,double * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299904"></a>

## google::protobuf::safe_strtof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 434 · function

```
bool google::protobuf::safe_strtof(const std::string & str,float * value)
```

AST · строки 434–436

```
435 Возвращает safe_strtof(str.c_str(), value)
```

<a id="sym-299905"></a>

## google::protobuf::safe_strtod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 437 · function

```
bool google::protobuf::safe_strtod(const std::string & str,double * value)
```

AST · строки 437–439

```
438 Возвращает safe_strtod(str.c_str(), value)
```

<a id="sym-299906"></a>

## google::protobuf::safe_strtof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 440 · function

```
bool google::protobuf::safe_strtof(StringPiece str,float * value)
```

AST · строки 440–442

```
441 Возвращает safe_strtof(str.ToString(), value)
```

<a id="sym-299907"></a>

## google::protobuf::safe_strtod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 443 · function

```
bool google::protobuf::safe_strtod(StringPiece str,double * value)
```

AST · строки 443–445

```
444 Возвращает safe_strtod(str.ToString(), value)
```

<a id="sym-299908"></a>

## google::protobuf::FastInt32ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 473 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastInt32ToBuffer(int32 i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299909"></a>

## google::protobuf::FastInt64ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 474 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastInt64ToBuffer(int64 i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299910"></a>

## google::protobuf::FastUInt32ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 475 · prototype

```
char * google::protobuf::FastUInt32ToBuffer(uint32 i,char * buffer)
```

[Разбор связанной реализации](symbols-0300.md#sym-299923)

<a id="sym-299911"></a>

## google::protobuf::FastUInt64ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 476 · prototype

```
char * google::protobuf::FastUInt64ToBuffer(uint64 i,char * buffer)
```

[Разбор связанной реализации](symbols-0300.md#sym-299924)

<a id="sym-299912"></a>

## google::protobuf::FastHexToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 477 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastHexToBuffer(int i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299913"></a>

## google::protobuf::FastHex64ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 478 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastHex64ToBuffer(uint64 i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299914"></a>

## google::protobuf::FastHex32ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 479 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastHex32ToBuffer(uint32 i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299915"></a>

## google::protobuf::FastIntToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 482 · function

```
char * google::protobuf::FastIntToBuffer(int i,char * buffer)
```

AST · строки 482–485

```
483 Возвращает (sizeof(i) == 4 ? FastInt32ToBuffer(i, buffer) : FastInt64ToBuffer(i, buffer))
```

<a id="sym-299916"></a>

## google::protobuf::FastUIntToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 486 · function

```
char * google::protobuf::FastUIntToBuffer(unsigned int i,char * buffer)
```

AST · строки 486–489

```
487 Возвращает (sizeof(i) == 4 ? FastUInt32ToBuffer(i, buffer) : FastUInt64ToBuffer(i, buffer))
```

<a id="sym-299917"></a>

## google::protobuf::FastLongToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 490 · function

```
char * google::protobuf::FastLongToBuffer(long i,char * buffer)
```

AST · строки 490–493

```
491 Возвращает (sizeof(i) == 4 ? FastInt32ToBuffer(i, buffer) : FastInt64ToBuffer(i, buffer))
```

<a id="sym-299918"></a>

## google::protobuf::FastULongToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 494 · function

```
char * google::protobuf::FastULongToBuffer(unsigned long i,char * buffer)
```

AST · строки 494–497

```
495 Возвращает (sizeof(i) == 4 ? FastUInt32ToBuffer(i, buffer) : FastUInt64ToBuffer(i, buffer))
```

<a id="sym-299919"></a>

## google::protobuf::FastInt32ToBufferLeft

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 515 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastInt32ToBufferLeft(int32 i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299920"></a>

## google::protobuf::FastUInt32ToBufferLeft

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 516 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastUInt32ToBufferLeft(uint32 i,char * buffer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 522](symbols-0300.md#sym-299923)

<a id="sym-299921"></a>

## google::protobuf::FastInt64ToBufferLeft

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 517 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastInt64ToBufferLeft(int64 i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299922"></a>

## google::protobuf::FastUInt64ToBufferLeft

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 518 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FastUInt64ToBufferLeft(uint64 i,char * buffer)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 526](symbols-0300.md#sym-299924)

<a id="sym-299923"></a>

## google::protobuf::FastUInt32ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 521 · function

```
char * google::protobuf::FastUInt32ToBuffer(uint32 i,char * buffer)
```

AST · строки 521–524

```
522 Вызывает FastUInt32ToBufferLeft(i, buffer)
523 Возвращает buffer
```

<a id="sym-299924"></a>

## google::protobuf::FastUInt64ToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 525 · function

```
char * google::protobuf::FastUInt64ToBuffer(uint64 i,char * buffer)
```

AST · строки 525–528

```
526 Вызывает FastUInt64ToBufferLeft(i, buffer)
527 Возвращает buffer
```

<a id="sym-299925"></a>

## google::protobuf::SimpleBtoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 530 · function

```
std::string google::protobuf::SimpleBtoa(bool value)
```

AST · строки 530–530

```
530 Возвращает value ? "true" : "false"
```

<a id="sym-299926"></a>

## google::protobuf::SimpleItoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 538 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleItoa(int i)
```

Комментарий исходника

```
----------------------------------------------------------------------
SimpleItoa()
Description: converts an integer to a string.

Return value: string
----------------------------------------------------------------------
```

<a id="sym-299927"></a>

## google::protobuf::SimpleItoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 539 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleItoa(unsigned int i)
```

Реализация для этой записи пока не установлена.

<a id="sym-299928"></a>

## google::protobuf::SimpleItoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 540 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleItoa(long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-299929"></a>

## google::protobuf::SimpleItoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 541 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleItoa(unsigned long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-299930"></a>

## google::protobuf::SimpleItoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 542 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleItoa(long long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-299931"></a>

## google::protobuf::SimpleItoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 543 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleItoa(unsigned long long i)
```

Реализация для этой записи пока не установлена.

<a id="sym-299932"></a>

## google::protobuf::SimpleDtoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 564 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleDtoa(double value)
```

Комментарий исходника

```
----------------------------------------------------------------------
SimpleDtoa()
SimpleFtoa()
DoubleToBuffer()
FloatToBuffer()
Description: converts a double or float to a string which, if
passed to NoLocaleStrtod(), will produce the exact same original double
(except in case of NaN; all NaNs are considered the same value).
We try to keep the string short but it's not guaranteed to be as
short as possible.

DoubleToBuffer() and FloatToBuffer() write the text to the given
buffer and return it.  The buffer must be at least
kDoubleToBufferSize bytes for doubles and kFloatToBufferSize
bytes for floats.  kFastToBufferSize is also guaranteed to be large
enough to hold either.

Return value: string
----------------------------------------------------------------------
```

<a id="sym-299933"></a>

## google::protobuf::SimpleFtoa

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 565 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::SimpleFtoa(float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-299934"></a>

## google::protobuf::DoubleToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 567 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::DoubleToBuffer(double i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299935"></a>

## google::protobuf::FloatToBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 568 · prototype

```
PROTOBUF_EXPORT char * google::protobuf::FloatToBuffer(float i,char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-299936"></a>

## google::protobuf::strings::Hex::Hex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 601 · function

```
google::protobuf::strings::Hex::Hex(Int v,PadSpec s=NO_PAD)
```

AST · строки 601–614

```
602 Инициализирует — : spec(s)
605 Ветка препроцессора — #ifdef LANG_CXX11
606   Операция — static_assert( sizeof(v) == 1 || sizeof(v) == 2 || sizeof(v) == 4 || sizeof(v) == 8, "Unknown integer type");
610 Записывает в value значение sizeof(v) == 1 ? static_cast<uint8>(v) : sizeof(v) == 2 ? static_cast<uint16>(v) : sizeof(v) == 4 ? static_cast<uint32>(v) : static_cast<uint64>(v)
```

<a id="sym-299937"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 626 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(int i32)
```

AST · строки 626–628

```
627 Инициализирует — : piece_data_(digits), piece_size_(FastInt32ToBufferLeft(i32, digits) - &digits[0])
628 Пустое тело функции.
```

<a id="sym-299938"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 629 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(unsigned int u32)
```

AST · строки 629–631

```
630 Инициализирует — : piece_data_(digits), piece_size_(FastUInt32ToBufferLeft(u32, digits) - &digits[0])
631 Пустое тело функции.
```

<a id="sym-299939"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 632 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(long long i64)
```

AST · строки 632–634

```
633 Инициализирует — : piece_data_(digits), piece_size_(FastInt64ToBufferLeft(i64, digits) - &digits[0])
634 Пустое тело функции.
```

<a id="sym-299940"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 635 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(unsigned long long u64)
```

AST · строки 635–637

```
636 Инициализирует — : piece_data_(digits), piece_size_(FastUInt64ToBufferLeft(u64, digits) - &digits[0])
637 Пустое тело функции.
```

<a id="sym-299941"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 642 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(long i64)
```

AST · строки 642–644

```
643 Инициализирует — : piece_data_(digits), piece_size_(FastInt64ToBufferLeft(i64, digits) - &digits[0])
644 Пустое тело функции.
```

<a id="sym-299942"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 645 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(unsigned long u64)
```

AST · строки 645–647

```
646 Инициализирует — : piece_data_(digits), piece_size_(FastUInt64ToBufferLeft(u64, digits) - &digits[0])
647 Пустое тело функции.
```

<a id="sym-299943"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 649 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(float f)
```

AST · строки 649–650

```
650 Инициализирует — : piece_data_(digits), piece_size_(strlen(FloatToBuffer(f, digits)))
650 Пустое тело функции.
```

<a id="sym-299944"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 651 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(double f)
```

AST · строки 651–652

```
652 Инициализирует — : piece_data_(digits), piece_size_(strlen(DoubleToBuffer(f, digits)))
652 Пустое тело функции.
```

<a id="sym-299945"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 654 · prototype

```
google::protobuf::strings::AlphaNum::AlphaNum(Hex hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-299946"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 656 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(const char * c_str)
```

AST · строки 656–657

```
657 Инициализирует — : piece_data_(c_str), piece_size_(strlen(c_str))
657 Пустое тело функции.
```

<a id="sym-299947"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 661 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(const std::string & str)
```

AST · строки 661–662

```
662 Инициализирует — : piece_data_(str.data()), piece_size_(str.size())
662 Пустое тело функции.
```

<a id="sym-299948"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 664 · function

```
google::protobuf::strings::AlphaNum::AlphaNum(StringPiece str)
```

AST · строки 664–665

```
665 Инициализирует — : piece_data_(str.data()), piece_size_(str.size())
665 Пустое тело функции.
```

<a id="sym-299949"></a>

## google::protobuf::strings::AlphaNum::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 667 · function

```
size_t google::protobuf::strings::AlphaNum::size() const
```

AST · строки 667–667

```
667 Возвращает piece_size_
```

<a id="sym-299950"></a>

## google::protobuf::strings::AlphaNum::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 668 · function

```
const char * google::protobuf::strings::AlphaNum::data() const
```

AST · строки 668–668

```
668 Возвращает piece_data_
```

<a id="sym-299951"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 672 · prototype

```
google::protobuf::strings::AlphaNum::AlphaNum(char c)
```

Комментарий исходника

```
Use ":" not ':'
```

<a id="sym-299952"></a>

## google::protobuf::strings::AlphaNum::AlphaNum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 675 · prototype

```
google::protobuf::strings::AlphaNum::AlphaNum(const AlphaNum &)
```

Комментарий исходника

```
Disallow copy and assign.
```

<a id="sym-299953"></a>

## google::protobuf::strings::AlphaNum::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 676 · prototype

```
void google::protobuf::strings::AlphaNum::operator =(const AlphaNum &)
```

Реализация для этой записи пока не установлена.

<a id="sym-299954"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 706 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-299955"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 707 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c)
```

Реализация для этой записи пока не установлена.

<a id="sym-299956"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 709 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d)
```

Реализация для этой записи пока не установлена.

<a id="sym-299957"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 711 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e)
```

Реализация для этой записи пока не установлена.

<a id="sym-299958"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 714 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AlphaNum & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-299959"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 717 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AlphaNum & f,const AlphaNum & g)
```

Реализация для этой записи пока не установлена.

<a id="sym-299960"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 721 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AlphaNum & f,const AlphaNum & g,const AlphaNum & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-299961"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 725 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AlphaNum & f,const AlphaNum & g,const AlphaNum & h,const AlphaNum & i)
```

Реализация для этой записи пока не установлена.

<a id="sym-299962"></a>

## google::protobuf::StrCat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 731 · function

```
std::string google::protobuf::StrCat(const AlphaNum & a)
```

AST · строки 731–733

```
732 Возвращает std::string(a.data(), a.size())
```

<a id="sym-299963"></a>

## google::protobuf::StrAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 756 · prototype

```
PROTOBUF_EXPORT void google::protobuf::StrAppend(std::string * dest,const AlphaNum & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 777](symbols-0300.md#sym-299967)

<a id="sym-299964"></a>

## google::protobuf::StrAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 757 · prototype

```
PROTOBUF_EXPORT void google::protobuf::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 777](symbols-0300.md#sym-299967)

<a id="sym-299965"></a>

## google::protobuf::StrAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 759 · prototype

```
PROTOBUF_EXPORT void google::protobuf::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 777](symbols-0300.md#sym-299967)

<a id="sym-299966"></a>

## google::protobuf::StrAppend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 761 · prototype

```
PROTOBUF_EXPORT void google::protobuf::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 777](symbols-0300.md#sym-299967)

<a id="sym-299967"></a>

## google::protobuf::Join

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 771 · function

```
void google::protobuf::Join(Iterator start,Iterator end,const char * delim,std::string * result)
```

AST · строки 771–779

```
773 Цикл — for (Iterator it = start; it != end; ++it)
774   Если (it != start)
775     Вызывает result->append(delim)
777   Вызывает StrAppend(result, *it)
```

<a id="sym-299968"></a>

## google::protobuf::Join

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 782 · function

```
std::string google::protobuf::Join(const Range & components,const char * delim)
```

AST · строки 782–786

```
783 Объявляет — std::string result;
784 Вызывает Join(components.begin(), components.end(), delim, &result)
785 Возвращает result
```

<a id="sym-299969"></a>

## google::protobuf::ToHex

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 792 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::ToHex(uint64 num)
```

Комментарий исходника

```
----------------------------------------------------------------------
ToHex()
Return a lower-case hex string representation of the given integer.
----------------------------------------------------------------------
```

<a id="sym-299970"></a>

## google::protobuf::GlobalReplaceSubstring

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 801 · prototype

```
PROTOBUF_EXPORT int google::protobuf::GlobalReplaceSubstring(const std::string & substring,const std::string & replacement,std::string * s)
```

Комментарий исходника

```
----------------------------------------------------------------------
GlobalReplaceSubstring()
Replaces all instances of a substring in a string.  Does nothing
if 'substring' is empty.  Returns the number of replacements.

NOTE: The string pieces must not overlap s.
----------------------------------------------------------------------
```

<a id="sym-299971"></a>

## google::protobuf::Base64Unescape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 811 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::Base64Unescape(StringPiece src,std::string * dest)
```

Комментарий исходника

```
----------------------------------------------------------------------
Base64Unescape()
Converts "src" which is encoded in Base64 to its binary equivalent and
writes it to "dest". If src contains invalid characters, dest is cleared
and the function returns false. Returns true on success.
----------------------------------------------------------------------
```

<a id="sym-299972"></a>

## google::protobuf::WebSafeBase64Unescape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 824 · prototype

```
PROTOBUF_EXPORT int google::protobuf::WebSafeBase64Unescape(const char * src,int slen,char * dest,int szdest)
```

Комментарий исходника

```
The variation that stores into a string clears the string first, and
returns false (with dest empty) if src contains invalid chars; for
this version src and dest must be different strings.
----------------------------------------------------------------------
```

<a id="sym-299973"></a>

## google::protobuf::WebSafeBase64Unescape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 826 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::WebSafeBase64Unescape(StringPiece src,std::string * dest)
```

Реализация для этой записи пока не установлена.

<a id="sym-299974"></a>

## google::protobuf::CalculateBase64EscapedLen

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 832 · prototype

```
PROTOBUF_EXPORT int google::protobuf::CalculateBase64EscapedLen(int input_len,bool do_padding)
```

Комментарий исходника

```
Return the length to use for the output buffer given to the base64 escape
routines. Make sure to use the same value for do_padding in both.
This function may return incorrect results if given input_len values that
are extremely high, which should happen rarely.
```

<a id="sym-299975"></a>

## google::protobuf::CalculateBase64EscapedLen

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 834 · prototype

```
PROTOBUF_EXPORT int google::protobuf::CalculateBase64EscapedLen(int input_len)
```

Комментарий исходника

```
Use this version when calling Base64Escape without a do_padding arg.
```

<a id="sym-299976"></a>

## google::protobuf::Base64Escape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 848 · prototype

```
PROTOBUF_EXPORT int google::protobuf::Base64Escape(const unsigned char * src,int slen,char * dest,int szdest)
```

Комментарий исходника

```
----------------------------------------------------------------------
Base64Escape()
WebSafeBase64Escape()
Encode "src" to "dest" using base64 encoding.
src is not null terminated, instead specify len.
'dest' should have at least CalculateBase64EscapedLen() length.
RETURNS the length of dest.
The WebSafe variation use '-' instead of '+' and '_' instead of '/'
so that we can place the out in the URL or cookies without having
to escape them.  It also has an extra parameter "do_padding",
which when set to false will prevent padding with "=".
----------------------------------------------------------------------
```

<a id="sym-299977"></a>

## google::protobuf::WebSafeBase64Escape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 850 · prototype

```
PROTOBUF_EXPORT int google::protobuf::WebSafeBase64Escape(const unsigned char * src,int slen,char * dest,int szdest,bool do_padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-299978"></a>

## google::protobuf::Base64Escape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 854 · prototype

```
PROTOBUF_EXPORT void google::protobuf::Base64Escape(StringPiece src,std::string * dest)
```

Комментарий исходника

```
Encode src into dest with padding.
```

<a id="sym-299979"></a>

## google::protobuf::WebSafeBase64Escape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 856 · prototype

```
PROTOBUF_EXPORT void google::protobuf::WebSafeBase64Escape(StringPiece src,std::string * dest)
```

Комментарий исходника

```
Encode src into dest web-safely without padding.
```

<a id="sym-299980"></a>

## google::protobuf::WebSafeBase64EscapeWithPadding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 858 · prototype

```
PROTOBUF_EXPORT void google::protobuf::WebSafeBase64EscapeWithPadding(StringPiece src,std::string * dest)
```

Комментарий исходника

```
Encode src into dest web-safely with padding.
```

<a id="sym-299981"></a>

## google::protobuf::Base64Escape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 861 · prototype

```
PROTOBUF_EXPORT void google::protobuf::Base64Escape(const unsigned char * src,int szsrc,std::string * dest,bool do_padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-299982"></a>

## google::protobuf::WebSafeBase64Escape

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 863 · prototype

```
PROTOBUF_EXPORT void google::protobuf::WebSafeBase64Escape(const unsigned char * src,int szsrc,std::string * dest,bool do_padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-299983"></a>

## google::protobuf::IsValidCodePoint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 866 · function

```
bool google::protobuf::IsValidCodePoint(uint32 code_point)
```

AST · строки 866–869

```
867 Возвращает code_point < 0xD800 || (code_point >= 0xE000 && code_point <= 0x10FFFF)
```

<a id="sym-299984"></a>

## google::protobuf::EncodeAsUTF8Char

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 878 · prototype

```
PROTOBUF_EXPORT int google::protobuf::EncodeAsUTF8Char(uint32 code_point,char * output)
```

Комментарий исходника

```
----------------------------------------------------------------------
EncodeAsUTF8Char()
Helper to append a Unicode code point to a string as UTF8, without bringing
in any external dependencies. The output buffer must be as least 4 bytes
large.
----------------------------------------------------------------------
```

<a id="sym-299985"></a>

## google::protobuf::UTF8FirstLetterNumBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 884 · prototype

```
PROTOBUF_EXPORT int google::protobuf::UTF8FirstLetterNumBytes(const char * src,int len)
```

Комментарий исходника

```
----------------------------------------------------------------------
UTF8FirstLetterNumBytes()
Length of the first UTF-8 character.
----------------------------------------------------------------------
```

<a id="sym-299986"></a>

## google::protobuf::CleanStringLineEndings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 920 · prototype

```
PROTOBUF_EXPORT void google::protobuf::CleanStringLineEndings(const std::string & src,std::string * dst,bool auto_end_last_line)
```

Комментарий исходника

```
----------------------------------------------------------------------
CleanStringLineEndings()
Clean up a multi-line string to conform to Unix line endings.
Reads from src and appends to dst, so usually dst should be empty.

If there is no line ending at the end of a non-empty string, it can
be added automatically.

Four different types of input are correctly handled:

- Unix/Linux files: line ending is LF: pass through unchanged

- DOS/Windows files: line ending is CRLF: convert to LF

- Legacy Mac files: line ending is CR: convert to LF

- Garbled files: random line endings: convert gracefully
lonely CR, lonely LF, CRLF: convert to LF

@param src The multi-line string to convert
@param dst The converted string is appended to this string
@param auto_end_last_line Automatically terminate the last line

Limitations:

This does not do the right thing for CRCRLF files created by
broken programs that do another Unix->DOS conversion on files
that are already in CRLF format.  For this, a two-pass approach
brute-force would be needed that

(1) determines the presence of LF (first one is ok)
(2) if yes, removes any CR, else convert every CR to LF
```

<a id="sym-299987"></a>

## google::protobuf::CleanStringLineEndings

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 925 · prototype

```
PROTOBUF_EXPORT void google::protobuf::CleanStringLineEndings(std::string * str,bool auto_end_last_line)
```

Комментарий исходника

```
Same as above, but transforms the argument in place.
```

<a id="sym-299988"></a>

## google::protobuf::strings::EndsWith

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 929 · function

```
bool google::protobuf::strings::EndsWith(StringPiece text,StringPiece suffix)
```

AST · строки 929–934

```
930 Возвращает suffix.empty() || (text.size() >= suffix.size() && memcmp(text.data() + (text.size() - suffix.size()), suffix.data(), suffix.size()) == 0)
```

<a id="sym-299989"></a>

## google::protobuf::internal::NoLocaleStrtod

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/stubs/strutil.h, строка 941 · prototype

```
double google::protobuf::internal::NoLocaleStrtod(const char * str,char ** endptr)
```

Комментарий исходника

```
A locale-independent version of the standard strtod(), which always
uses a dot as the decimal separator.
```

<a id="sym-299990"></a>

## google::protobuf::TextFormat::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 76 · prototype

```
bool google::protobuf::TextFormat::Print(const Message & message,io::ZeroCopyOutputStream * output)
```

Комментарий исходника

```
Outputs a textual representation of the given message to the given
output stream. Returns false if printing fails.
```

<a id="sym-299991"></a>

## google::protobuf::TextFormat::PrintUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 81 · prototype

```
bool google::protobuf::TextFormat::PrintUnknownFields(const UnknownFieldSet & unknown_fields,io::ZeroCopyOutputStream * output)
```

Комментарий исходника

```
Print the fields in an UnknownFieldSet.  They are printed by tag number
only.  Embedded messages are heuristically identified by attempting to
parse them. Returns false if printing fails.
```

<a id="sym-299992"></a>

## google::protobuf::TextFormat::PrintToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 87 · prototype

```
bool google::protobuf::TextFormat::PrintToString(const Message & message,std::string * output)
```

Комментарий исходника

```
Like Print(), but outputs directly to a string.
Note: output will be cleared prior to printing, and will be left empty
even if printing fails. Returns false if printing fails.
```

<a id="sym-299993"></a>

## google::protobuf::TextFormat::PrintUnknownFieldsToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 91 · prototype

```
bool google::protobuf::TextFormat::PrintUnknownFieldsToString(const UnknownFieldSet & unknown_fields,std::string * output)
```

Комментарий исходника

```
Like PrintUnknownFields(), but outputs directly to a string. Returns
false if printing fails.
```

<a id="sym-299994"></a>

## google::protobuf::TextFormat::PrintFieldValueToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 98 · prototype

```
void google::protobuf::TextFormat::PrintFieldValueToString(const Message & message,const FieldDescriptor * field,int index,std::string * output)
```

Комментарий исходника

```
Outputs a textual representation of the value of the field supplied on
the message supplied. For non-repeated fields, an index of -1 must
be supplied. Note that this method will print the default value for a
field if it is not set.
```

<a id="sym-299995"></a>

## google::protobuf::TextFormat::BaseTextGenerator::~BaseTextGenerator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 104 · prototype

```
google::protobuf::TextFormat::BaseTextGenerator::~BaseTextGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-299996"></a>

## google::protobuf::TextFormat::BaseTextGenerator::Indent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 106 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::Indent()
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-299997"></a>

## google::protobuf::TextFormat::BaseTextGenerator::Outdent

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 107 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::Outdent()
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-299998"></a>

## google::protobuf::TextFormat::BaseTextGenerator::GetCurrentIndentationSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 109 · function

```
size_t google::protobuf::TextFormat::BaseTextGenerator::GetCurrentIndentationSize() const
```

AST · строки 109–109

```
109 Возвращает 0
```

<a id="sym-299999"></a>

## google::protobuf::TextFormat::BaseTextGenerator::Print

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 112 · prototype

```
void google::protobuf::TextFormat::BaseTextGenerator::Print(const char * text,size_t size)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-300000"></a>

## google::protobuf::TextFormat::BaseTextGenerator::PrintString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/text_format.h, строка 114 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::PrintString(const std::string & str)
```

AST · строки 114–114

```
114 Вызывает Print(str.data(), str.size())
```

