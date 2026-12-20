# Записи 632001–633000

[По модулям](README.md) · [Предыдущий том](symbols-0632.md) · [Следующий том](symbols-0634.md)

<a id="sym-632001"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1007 · function

```
basic_json::basic_json(size_type cnt,const basic_json & val)
```

AST · строки 1007–1013

```
1008 Инициализирует — : m_type(value_t::array)
1010 Записывает в m_value.array значение create<array_t>(cnt, val)
1011 Вызывает set_parents()
1012 Вызывает assert_invariant()
```

<a id="sym-632002"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1020 · function

```
basic_json::basic_json(InputIT first,InputIT last)
```

AST · строки 1020–1120

```
1022 Вызывает JSON_ASSERT(first.m_object != nullptr)
1023 Вызывает JSON_ASSERT(last.m_object != nullptr)
1026 Если (JSON_HEDLEY_UNLIKELY(first.m_object != last.m_object))
1028   Вызывает JSON_THROW(invalid_iterator::create(201, "iterators are not compatible", nullptr))
1032 Записывает в m_type значение first.m_object->m_type
1035 Выбор ветви — switch (m_type)
1037   Ветка value_t::boolean
1038   Ветка value_t::number_float
1039   Ветка value_t::number_integer
1040   Ветка value_t::number_unsigned
1041   Ветка value_t::string
1043     Если (JSON_HEDLEY_UNLIKELY(!first.m_it.primitive_iterator.is_begin() || !last.m_it.primitive_iterator.is_end()))
1046       Вызывает JSON_THROW(invalid_iterator::create(204, "iterators out of range", first.m_object))
1048     Выходит из ближайшего цикла или switch — break;
1051   Ветка value_t::null
1052   Ветка value_t::object
1053   Ветка value_t::array
1054   Ветка value_t::binary
1055   Ветка value_t::discarded
1056   Ветка default
1057     Выходит из ближайшего цикла или switch — break;
1060 Выбор ветви — switch (m_type)
1062   Ветка value_t::number_integer
1064     Записывает в m_value.number_integer значение first.m_object->m_value.number_integer
1065     Выходит из ближайшего цикла или switch — break;
1068   Ветка value_t::number_unsigned
1070     Записывает в m_value.number_unsigned значение first.m_object->m_value.number_unsigned
1071     Выходит из ближайшего цикла или switch — break;
1074   Ветка value_t::number_float
1076     Записывает в m_value.number_float значение first.m_object->m_value.number_float
1077     Выходит из ближайшего цикла или switch — break;
1080   Ветка value_t::boolean
1082     Записывает в m_value.boolean значение first.m_object->m_value.boolean
1083     Выходит из ближайшего цикла или switch — break;
1086   Ветка value_t::string
1088     Записывает в m_value значение *first.m_object->m_value.string
1089     Выходит из ближайшего цикла или switch — break;
1092   Ветка value_t::object
1094     Записывает в m_value.object значение create<object_t>(first.m_it.object_iterator, last.m_it.object_iterator)
1096     Выходит из ближайшего цикла или switch — break;
1099   Ветка value_t::array
1101     Записывает в m_value.array значение create<array_t>(first.m_it.array_iterator, last.m_it.array_iterator)
1103     Выходит из ближайшего цикла или switch — break;
1106   Ветка value_t::binary
1108     Записывает в m_value значение *first.m_object->m_value.binary
1109     Выходит из ближайшего цикла или switch — break;
1112   Ветка value_t::null
1113   Ветка value_t::discarded
1114   Ветка default
1115     Вызывает JSON_THROW(invalid_iterator::create(206, detail::concat("cannot construct with iterators from ", first.m_object->type_name()), first.m_object))
1118 Вызывает set_parents()
1119 Вызывает assert_invariant()
```

<a id="sym-632003"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1130 · function

```
basic_json::basic_json(const JsonRef & ref)
```

AST · строки 1130–1130

```
1130 Инициализирует — : basic_json(ref.moved_or_copied())
1130 Пустое тело функции.
```

<a id="sym-632004"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1134 · function

```
basic_json::basic_json(const basic_json & other)
```

AST · строки 1134–1198

```
1135 Инициализирует — : m_type(other.m_type)
1138 Вызывает other.assert_invariant()
1140 Выбор ветви — switch (m_type)
1142   Ветка value_t::object
1144     Записывает в m_value значение *other.m_value.object
1145     Выходит из ближайшего цикла или switch — break;
1148   Ветка value_t::array
1150     Записывает в m_value значение *other.m_value.array
1151     Выходит из ближайшего цикла или switch — break;
1154   Ветка value_t::string
1156     Записывает в m_value значение *other.m_value.string
1157     Выходит из ближайшего цикла или switch — break;
1160   Ветка value_t::boolean
1162     Записывает в m_value значение other.m_value.boolean
1163     Выходит из ближайшего цикла или switch — break;
1166   Ветка value_t::number_integer
1168     Записывает в m_value значение other.m_value.number_integer
1169     Выходит из ближайшего цикла или switch — break;
1172   Ветка value_t::number_unsigned
1174     Записывает в m_value значение other.m_value.number_unsigned
1175     Выходит из ближайшего цикла или switch — break;
1178   Ветка value_t::number_float
1180     Записывает в m_value значение other.m_value.number_float
1181     Выходит из ближайшего цикла или switch — break;
1184   Ветка value_t::binary
1186     Записывает в m_value значение *other.m_value.binary
1187     Выходит из ближайшего цикла или switch — break;
1190   Ветка value_t::null
1191   Ветка value_t::discarded
1192   Ветка default
1193     Выходит из ближайшего цикла или switch — break;
1196 Вызывает set_parents()
1197 Вызывает assert_invariant()
```

<a id="sym-632005"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1202 · function

```
basic_json::basic_json(basic_json && other)
```

AST · строки 1202–1215

```
1203 Инициализирует — : m_type(std::move(other.m_type)), m_value(std::move(other.m_value))
1207 Вызывает other.assert_invariant(false)
1210 Записывает в other.m_type значение value_t::null
1211 Записывает в other.m_value значение {}
1213 Вызывает set_parents()
1214 Вызывает assert_invariant()
```

<a id="sym-632006"></a>

## basic_json::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1219 · function

```
basic_json & basic_json::operator =(basic_json other)
```

Границы Ctags · строки 1219–1236

```
1227 Вызывает other.assert_invariant()
1229 Объявляет — using std::swap;
1230 Вызывает swap(m_type, other.m_type)
1231 Вызывает swap(m_value, other.m_value)
1233 Вызывает set_parents()
1234 Вызывает assert_invariant()
1235 Возвращает *this
```

<a id="sym-632007"></a>

## basic_json::~basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1240 · function

```
basic_json::~basic_json()
```

AST · строки 1240–1244

```
1242 Вызывает assert_invariant(false)
1243 Вызывает m_value.destroy(m_type)
```

<a id="sym-632008"></a>

## basic_json::dump

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1259 · function

```
string_t basic_json::dump(const int indent=-1,const char indent_char=' ',const bool ensure_ascii=false,const error_handler_t error_handler=error_handler_t::strict) const
```

AST · строки 1259–1277

```
1264 Объявляет — string_t result;
1265 Объявляет — serializer s(detail::output_adapter<char, string_t>(result), indent_char, error_handler);
1267 Если (indent >= 0)
1269   Вызывает s.dump(*this, true, ensure_ascii, static_cast<unsigned int>(indent))
1271 Иначе
1273   Вызывает s.dump(*this, false, ensure_ascii, 0)
1276 Возвращает result
```

<a id="sym-632009"></a>

## basic_json::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1281 · function

```
value_t basic_json::type() const
```

AST · строки 1281–1284

```
1283 Возвращает m_type
```

<a id="sym-632010"></a>

## basic_json::is_primitive

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1288 · function

```
bool basic_json::is_primitive() const
```

AST · строки 1288–1291

```
1290 Возвращает is_null() || is_string() || is_boolean() || is_number() || is_binary()
```

<a id="sym-632011"></a>

## basic_json::is_structured

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1295 · function

```
bool basic_json::is_structured() const
```

AST · строки 1295–1298

```
1297 Возвращает is_array() || is_object()
```

<a id="sym-632012"></a>

## basic_json::is_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1302 · function

```
bool basic_json::is_null() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::null.

AST · строки 1302–1305

```
1304 Возвращает m_type == value_t::null
```

<a id="sym-632013"></a>

## basic_json::is_boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1309 · function

```
bool basic_json::is_boolean() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::boolean.

AST · строки 1309–1312

```
1311 Возвращает m_type == value_t::boolean
```

<a id="sym-632014"></a>

## basic_json::is_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1316 · function

```
bool basic_json::is_number() const
```

AST · строки 1316–1319

```
1318 Возвращает is_number_integer() || is_number_float()
```

<a id="sym-632015"></a>

## basic_json::is_number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1323 · function

```
bool basic_json::is_number_integer() const
```

AST · строки 1323–1326

```
1325 Возвращает m_type == value_t::number_integer || m_type == value_t::number_unsigned
```

<a id="sym-632016"></a>

## basic_json::is_number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1330 · function

```
bool basic_json::is_number_unsigned() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::number_unsigned.

AST · строки 1330–1333

```
1332 Возвращает m_type == value_t::number_unsigned
```

<a id="sym-632017"></a>

## basic_json::is_number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1337 · function

```
bool basic_json::is_number_float() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::number_float.

AST · строки 1337–1340

```
1339 Возвращает m_type == value_t::number_float
```

<a id="sym-632018"></a>

## basic_json::is_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1344 · function

```
bool basic_json::is_object() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::object.

AST · строки 1344–1347

```
1346 Возвращает m_type == value_t::object
```

<a id="sym-632019"></a>

## basic_json::is_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1351 · function

```
bool basic_json::is_array() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::array.

AST · строки 1351–1354

```
1353 Возвращает m_type == value_t::array
```

<a id="sym-632020"></a>

## basic_json::is_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1358 · function

```
bool basic_json::is_string() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::string.

AST · строки 1358–1361

```
1360 Возвращает m_type == value_t::string
```

<a id="sym-632021"></a>

## basic_json::is_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1365 · function

```
bool basic_json::is_binary() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::binary.

AST · строки 1365–1368

```
1367 Возвращает m_type == value_t::binary
```

<a id="sym-632022"></a>

## basic_json::is_discarded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1372 · function

```
bool basic_json::is_discarded() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::discarded.

AST · строки 1372–1375

```
1374 Возвращает m_type == value_t::discarded
```

<a id="sym-632023"></a>

## basic_json::operator value_t

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1379 · function

```
basic_json::operator value_t() const
```

Границы Ctags · строки 1379–1382

```
1381 Возвращает m_type
```

<a id="sym-632024"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1392 · function

```
boolean_t basic_json::get_impl(boolean_t *) const
```

AST · строки 1392–1400

```
1394 Если (JSON_HEDLEY_LIKELY(is_boolean()))
1396   Возвращает m_value.boolean
1399 Вызывает JSON_THROW(type_error::create(302, detail::concat("type must be boolean, but is ", type_name()), this))
```

<a id="sym-632025"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1403 · function

```
object_t * basic_json::get_impl_ptr(object_t *)
```

AST · строки 1403–1406

```
1405 Возвращает is_object() ? m_value.object : nullptr
```

<a id="sym-632026"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1409 · function

```
const object_t * basic_json::get_impl_ptr(const object_t *) const
```

AST · строки 1409–1412

```
1411 Возвращает is_object() ? m_value.object : nullptr
```

<a id="sym-632027"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1415 · function

```
array_t * basic_json::get_impl_ptr(array_t *)
```

AST · строки 1415–1418

```
1417 Возвращает is_array() ? m_value.array : nullptr
```

<a id="sym-632028"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1421 · function

```
const array_t * basic_json::get_impl_ptr(const array_t *) const
```

AST · строки 1421–1424

```
1423 Возвращает is_array() ? m_value.array : nullptr
```

<a id="sym-632029"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1427 · function

```
string_t * basic_json::get_impl_ptr(string_t *)
```

AST · строки 1427–1430

```
1429 Возвращает is_string() ? m_value.string : nullptr
```

<a id="sym-632030"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1433 · function

```
const string_t * basic_json::get_impl_ptr(const string_t *) const
```

AST · строки 1433–1436

```
1435 Возвращает is_string() ? m_value.string : nullptr
```

<a id="sym-632031"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1439 · function

```
boolean_t * basic_json::get_impl_ptr(boolean_t *)
```

AST · строки 1439–1442

```
1441 Возвращает is_boolean() ? &m_value.boolean : nullptr
```

<a id="sym-632032"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1445 · function

```
const boolean_t * basic_json::get_impl_ptr(const boolean_t *) const
```

AST · строки 1445–1448

```
1447 Возвращает is_boolean() ? &m_value.boolean : nullptr
```

<a id="sym-632033"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1451 · function

```
number_integer_t * basic_json::get_impl_ptr(number_integer_t *)
```

AST · строки 1451–1454

```
1453 Возвращает is_number_integer() ? &m_value.number_integer : nullptr
```

<a id="sym-632034"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1457 · function

```
const number_integer_t * basic_json::get_impl_ptr(const number_integer_t *) const
```

AST · строки 1457–1460

```
1459 Возвращает is_number_integer() ? &m_value.number_integer : nullptr
```

<a id="sym-632035"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1463 · function

```
number_unsigned_t * basic_json::get_impl_ptr(number_unsigned_t *)
```

AST · строки 1463–1466

```
1465 Возвращает is_number_unsigned() ? &m_value.number_unsigned : nullptr
```

<a id="sym-632036"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1469 · function

```
const number_unsigned_t * basic_json::get_impl_ptr(const number_unsigned_t *) const
```

AST · строки 1469–1472

```
1471 Возвращает is_number_unsigned() ? &m_value.number_unsigned : nullptr
```

<a id="sym-632037"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1475 · function

```
number_float_t * basic_json::get_impl_ptr(number_float_t *)
```

AST · строки 1475–1478

```
1477 Возвращает is_number_float() ? &m_value.number_float : nullptr
```

<a id="sym-632038"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1481 · function

```
const number_float_t * basic_json::get_impl_ptr(const number_float_t *) const
```

AST · строки 1481–1484

```
1483 Возвращает is_number_float() ? &m_value.number_float : nullptr
```

<a id="sym-632039"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1487 · function

```
binary_t * basic_json::get_impl_ptr(binary_t *)
```

AST · строки 1487–1490

```
1489 Возвращает is_binary() ? m_value.binary : nullptr
```

<a id="sym-632040"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1493 · function

```
const binary_t * basic_json::get_impl_ptr(const binary_t *) const
```

AST · строки 1493–1496

```
1495 Возвращает is_binary() ? m_value.binary : nullptr
```

<a id="sym-632041"></a>

## basic_json::get_ref_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1510 · function

```
ReferenceType basic_json::get_ref_impl(ThisType & obj)
```

AST · строки 1510–1521

```
1513 Объявляет — auto* ptr = obj.template get_ptr<typename std::add_pointer<ReferenceType>::type>();
1515 Если (JSON_HEDLEY_LIKELY(ptr != nullptr))
1517   Возвращает *ptr
1520 Вызывает JSON_THROW(type_error::create(303, detail::concat("incompatible ReferenceType for get_ref, actual type is ", obj.type_name()), &obj))
```

<a id="sym-632042"></a>

## basic_json::get_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1532 · function

```
auto basic_json::get_ptr()
```

AST · строки 1532–1536

```
1535 Возвращает get_impl_ptr(static_cast<PointerType>(nullptr))
```

<a id="sym-632043"></a>

## basic_json::get_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1543 · function

```
auto basic_json::get_ptr() const
```

AST · строки 1543–1547

```
1546 Возвращает get_impl_ptr(static_cast<PointerType>(nullptr))
```

<a id="sym-632044"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1593 · function

```
ValueType basic_json::get_impl(detail::priority_tag<0>) const
```

AST · строки 1593–1599

```
1596 Объявляет — auto ret = ValueType();
1597 Вызывает JSONSerializer<ValueType>::from_json(*this, ret)
1598 Возвращает ret
```

<a id="sym-632045"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1635 · function

```
ValueType basic_json::get_impl(detail::priority_tag<1>) const
```

AST · строки 1635–1639

```
1638 Возвращает JSONSerializer<ValueType>::from_json(*this)
```

<a id="sym-632046"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1660 · function

```
BasicJsonType basic_json::get_impl(detail::priority_tag<2>) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 1660–1663

```
1662 Возвращает *this
```

<a id="sym-632047"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1683 · function

```
basic_json basic_json::get_impl(detail::priority_tag<3>) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 1683–1686

```
1685 Возвращает *this
```

<a id="sym-632048"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1696 · function

```
auto basic_json::get_impl(detail::priority_tag<4>) const
```

AST · строки 1696–1701

```
1700 Возвращает get_ptr<PointerType>()
```

<a id="sym-632049"></a>

## basic_json::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1731 · function

```
auto basic_json::get() const
```

AST · строки 1731–1741

```
1738 Операция — static_assert(!std::is_reference<ValueTypeCV>::value, "get() cannot be used with reference types, you might want to use get_ref()");
1740 Возвращает get_impl<ValueType>(detail::priority_tag<4> {})
```

<a id="sym-632050"></a>

## basic_json::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1772 · function

```
auto basic_json::get()
```

AST · строки 1772–1776

```
1775 Возвращает get_ptr<PointerType>()
```

<a id="sym-632051"></a>

## basic_json::get_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1785 · function

```
ValueType & basic_json::get_to(ValueType & v) const
```

Границы Ctags · строки 1785–1790

```
1788 Вызывает JSONSerializer<ValueType>::from_json(*this, v)
1789 Возвращает v
```

<a id="sym-632052"></a>

## basic_json::get_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1798 · function

```
ValueType & basic_json::get_to(ValueType & v) const
```

Границы Ctags · строки 1798–1802

```
1800 Записывает в v значение *this
1801 Возвращает v
```

<a id="sym-632053"></a>

## basic_json::get_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1809 · function

```
Array basic_json::get_to(T (& v)[N]) const
```

AST · строки 1809–1815

```
1813 Вызывает JSONSerializer<Array>::from_json(*this, v)
1814 Возвращает v
```

<a id="sym-632054"></a>

## basic_json::get_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1821 · function

```
ReferenceType basic_json::get_ref()
```

AST · строки 1821–1825

```
1824 Возвращает get_ref_impl<ReferenceType>(*this)
```

<a id="sym-632055"></a>

## basic_json::get_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1832 · function

```
ReferenceType basic_json::get_ref() const
```

AST · строки 1832–1836

```
1835 Возвращает get_ref_impl<ReferenceType>(*this)
```

<a id="sym-632056"></a>

## basic_json::operator ValueType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1883 · function

```
JSON_EXPLICIT basic_json::operator ValueType() const
```

Границы Ctags · строки 1883–1887

```
1886 Возвращает get<ValueType>()
```

<a id="sym-632057"></a>

## basic_json::get_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1891 · function

```
binary_t & basic_json::get_binary()
```

Границы Ctags · строки 1891–1899

```
1893 Если (!is_binary())
1895   Вызывает JSON_THROW(type_error::create(302, detail::concat("type must be binary, but is ", type_name()), this))
1898 Возвращает *get_ptr<binary_t*>()
```

<a id="sym-632058"></a>

## basic_json::get_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1903 · function

```
const binary_t & basic_json::get_binary() const
```

Границы Ctags · строки 1903–1911

```
1905 Если (!is_binary())
1907   Вызывает JSON_THROW(type_error::create(302, detail::concat("type must be binary, but is ", type_name()), this))
1910 Возвращает *get_ptr<const binary_t*>()
```

<a id="sym-632059"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1926 · function

```
reference basic_json::at(size_type idx)
```

AST с фрагментами · строки 1926–1945

```
1929 Если (JSON_HEDLEY_LIKELY(is_array()))
1931   Операция — JSON_TRY { return set_parent(m_value.array->at(idx))
1935 Вложенное определение — JSON_CATCH (std::out_of_range&)
```

<a id="sym-632060"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1949 · function

```
const_reference basic_json::at(size_type idx) const
```

AST с фрагментами · строки 1949–1968

```
1952 Если (JSON_HEDLEY_LIKELY(is_array()))
1954   Операция — JSON_TRY { return m_value.array->at(idx)
1958 Вложенное определение — JSON_CATCH (std::out_of_range&)
```

<a id="sym-632061"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1972 · function

```
reference basic_json::at(const typename object_t::key_type & key)
```

AST · строки 1972–1986

```
1975 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
1977   Вызывает JSON_THROW(type_error::create(304, detail::concat("cannot use at() with ", type_name()), this))
1980 Объявляет — auto it = m_value.object->find(key);
1981 Если (it == m_value.object->end())
1983   Вызывает JSON_THROW(out_of_range::create(403, detail::concat("key '", key, "' not found"), this))
1985 Возвращает set_parent(it->second)
```

<a id="sym-632062"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 1992 · function

```
reference basic_json::at(KeyType && key)
```

AST · строки 1992–2006

```
1995 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
1997   Вызывает JSON_THROW(type_error::create(304, detail::concat("cannot use at() with ", type_name()), this))
2000 Объявляет — auto it = m_value.object->find(std::forward<KeyType>(key));
2001 Если (it == m_value.object->end())
2003   Вызывает JSON_THROW(out_of_range::create(403, detail::concat("key '", string_t(std::forward<KeyType>(key)), "' not found"), this))
2005 Возвращает set_parent(it->second)
```

<a id="sym-632063"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2010 · function

```
const_reference basic_json::at(const typename object_t::key_type & key) const
```

AST · строки 2010–2024

```
2013 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
2015   Вызывает JSON_THROW(type_error::create(304, detail::concat("cannot use at() with ", type_name()), this))
2018 Объявляет — auto it = m_value.object->find(key);
2019 Если (it == m_value.object->end())
2021   Вызывает JSON_THROW(out_of_range::create(403, detail::concat("key '", key, "' not found"), this))
2023 Возвращает it->second
```

<a id="sym-632064"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2030 · function

```
const_reference basic_json::at(KeyType && key) const
```

AST · строки 2030–2044

```
2033 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
2035   Вызывает JSON_THROW(type_error::create(304, detail::concat("cannot use at() with ", type_name()), this))
2038 Объявляет — auto it = m_value.object->find(std::forward<KeyType>(key));
2039 Если (it == m_value.object->end())
2041   Вызывает JSON_THROW(out_of_range::create(403, detail::concat("key '", string_t(std::forward<KeyType>(key)), "' not found"), this))
2043 Возвращает it->second
```

<a id="sym-632065"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2048 · function

```
reference basic_json::operator [](size_type idx)
```

AST с фрагментами · строки 2048–2090

```
2051 Если (is_null())
2053   Записывает в m_type значение value_t::array
2054   Записывает в m_value.array значение create<array_t>()
2055   Вызывает assert_invariant()
2059 Если (JSON_HEDLEY_LIKELY(is_array()))
2062   Если (idx >= m_value.array->size())
2064     Ветка препроцессора — #if JSON_DIAGNOSTICS
2066       Объявляет — const auto old_size = m_value.array->size();
2067       Объявляет — const auto old_capacity = m_value.array->capacity();
2069     Вызывает m_value.array->resize(idx + 1)
2071     Ветка препроцессора — #if JSON_DIAGNOSTICS
2072       Если (JSON_HEDLEY_UNLIKELY(m_value.array->capacity() != old_capacity))
2075         Вызывает set_parents()
2077       Иначе
2080         Вызывает set_parents(begin() + static_cast<typename iterator::difference_type>(old_size), static_cast<typename iterator::difference_type>(idx + 1 - old_size))
2083     Вызывает assert_invariant()
2086   Возвращает m_value.array->operator[](idx)
2089 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a numeric argument with ", type_name()), this))
```

<a id="sym-632066"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2094 · function

```
const_reference basic_json::operator [](size_type idx) const
```

AST с фрагментами · строки 2094–2103

```
2097 Если (JSON_HEDLEY_LIKELY(is_array()))
2099   Возвращает m_value.array->operator[](idx)
2102 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a numeric argument with ", type_name()), this))
```

<a id="sym-632067"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2107 · function

```
reference basic_json::operator [](typename object_t::key_type key)
```

AST · строки 2107–2125

```
2110 Если (is_null())
2112   Записывает в m_type значение value_t::object
2113   Записывает в m_value.object значение create<object_t>()
2114   Вызывает assert_invariant()
2118 Если (JSON_HEDLEY_LIKELY(is_object()))
2120   Объявляет — auto result = m_value.object->emplace(std::move(key), nullptr);
2121   Возвращает set_parent(result.first->second)
2124 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a string argument with ", type_name()), this))
```

<a id="sym-632068"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2129 · function

```
const_reference basic_json::operator [](const typename object_t::key_type & key) const
```

AST · строки 2129–2140

```
2132 Если (JSON_HEDLEY_LIKELY(is_object()))
2134   Объявляет — auto it = m_value.object->find(key);
2135   Вызывает JSON_ASSERT(it != m_value.object->end())
2136   Возвращает it->second
2139 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a string argument with ", type_name()), this))
```

<a id="sym-632069"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2145 · function

```
reference basic_json::operator [](T * key)
```

AST с фрагментами · строки 2145–2148

```
2147 Возвращает operator[](typename object_t::key_type(key))
```

<a id="sym-632070"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2151 · function

```
const_reference basic_json::operator [](T * key) const
```

AST с фрагментами · строки 2151–2154

```
2153 Возвращает operator[](typename object_t::key_type(key))
```

<a id="sym-632071"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2160 · function

```
reference basic_json::operator [](KeyType && key)
```

AST · строки 2160–2178

```
2163 Если (is_null())
2165   Записывает в m_type значение value_t::object
2166   Записывает в m_value.object значение create<object_t>()
2167   Вызывает assert_invariant()
2171 Если (JSON_HEDLEY_LIKELY(is_object()))
2173   Объявляет — auto result = m_value.object->emplace(std::forward<KeyType>(key), nullptr);
2174   Возвращает set_parent(result.first->second)
2177 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a string argument with ", type_name()), this))
```

<a id="sym-632072"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2184 · function

```
const_reference basic_json::operator [](KeyType && key) const
```

AST · строки 2184–2195

```
2187 Если (JSON_HEDLEY_LIKELY(is_object()))
2189   Объявляет — auto it = m_value.object->find(std::forward<KeyType>(key));
2190   Вызывает JSON_ASSERT(it != m_value.object->end())
2191   Возвращает it->second
2194 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a string argument with ", type_name()), this))
```

<a id="sym-632073"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2214 · function

```
ValueType basic_json::value(const typename object_t::key_type & key,const ValueType & default_value) const
```

AST · строки 2214–2230

```
2217 Если (JSON_HEDLEY_LIKELY(is_object()))
2220   Объявляет — const auto it = find(key);
2221   Если (it != end())
2223     Возвращает it->template get<ValueType>()
2226   Возвращает default_value
2229 Вызывает JSON_THROW(type_error::create(306, detail::concat("cannot use value() with ", type_name()), this))
```

<a id="sym-632074"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2239 · function

```
ReturnType basic_json::value(const typename object_t::key_type & key,ValueType && default_value) const
```

AST · строки 2239–2255

```
2242 Если (JSON_HEDLEY_LIKELY(is_object()))
2245   Объявляет — const auto it = find(key);
2246   Если (it != end())
2248     Возвращает it->template get<ReturnType>()
2251   Возвращает std::forward<ValueType>(default_value)
2254 Вызывает JSON_THROW(type_error::create(306, detail::concat("cannot use value() with ", type_name()), this))
```

<a id="sym-632075"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2265 · function

```
ValueType basic_json::value(KeyType && key,const ValueType & default_value) const
```

AST · строки 2265–2281

```
2268 Если (JSON_HEDLEY_LIKELY(is_object()))
2271   Объявляет — const auto it = find(std::forward<KeyType>(key));
2272   Если (it != end())
2274     Возвращает it->template get<ValueType>()
2277   Возвращает default_value
2280 Вызывает JSON_THROW(type_error::create(306, detail::concat("cannot use value() with ", type_name()), this))
```

<a id="sym-632076"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2292 · function

```
ReturnType basic_json::value(KeyType && key,ValueType && default_value) const
```

AST · строки 2292–2308

```
2295 Если (JSON_HEDLEY_LIKELY(is_object()))
2298   Объявляет — const auto it = find(std::forward<KeyType>(key));
2299   Если (it != end())
2301     Возвращает it->template get<ReturnType>()
2304   Возвращает std::forward<ValueType>(default_value)
2307 Вызывает JSON_THROW(type_error::create(306, detail::concat("cannot use value() with ", type_name()), this))
```

<a id="sym-632077"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2315 · function

```
ValueType basic_json::value(const json_pointer & ptr,const ValueType & default_value) const
```

AST с фрагментами · строки 2315–2332

```
2318 Если (JSON_HEDLEY_LIKELY(is_object()))
2321   Операция — JSON_TRY { return ptr.get_checked(this).template get<ValueType>()
2325 Вложенное определение — JSON_INTERNAL_CATCH (out_of_range&)
```

<a id="sym-632078"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2340 · function

```
ReturnType basic_json::value(const json_pointer & ptr,ValueType && default_value) const
```

AST с фрагментами · строки 2340–2357

```
2343 Если (JSON_HEDLEY_LIKELY(is_object()))
2346   Операция — JSON_TRY { return ptr.get_checked(this).template get<ReturnType>()
2350 Вложенное определение — JSON_INTERNAL_CATCH (out_of_range&)
```

<a id="sym-632079"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2364 · function

```
basic_json::value(const::nlohmann::json_pointer<BasicJsonType> & ptr,const ValueType & default_value) const
```

AST · строки 2364–2367

```
2366 Возвращает value(ptr.convert(), default_value)
```

<a id="sym-632080"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2375 · function

```
basic_json::value(const::nlohmann::json_pointer<BasicJsonType> & ptr,ValueType && default_value) const
```

AST · строки 2375–2378

```
2377 Возвращает value(ptr.convert(), std::forward<ValueType>(default_value))
```

<a id="sym-632081"></a>

## basic_json::front

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2382 · function

```
reference basic_json::front()
```

AST · строки 2382–2385

```
2384 Возвращает *begin()
```

<a id="sym-632082"></a>

## basic_json::front

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2389 · function

```
const_reference basic_json::front() const
```

AST · строки 2389–2392

```
2391 Возвращает *cbegin()
```

<a id="sym-632083"></a>

## basic_json::back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2396 · function

```
reference basic_json::back()
```

AST · строки 2396–2401

```
2398 Объявляет — auto tmp = end();
2399 Операция — --tmp
2400 Возвращает *tmp
```

<a id="sym-632084"></a>

## basic_json::back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2405 · function

```
const_reference basic_json::back() const
```

AST · строки 2405–2410

```
2407 Объявляет — auto tmp = cend();
2408 Операция — --tmp
2409 Возвращает *tmp
```

<a id="sym-632085"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2417 · function

```
IteratorType basic_json::erase(IteratorType pos)
```

AST · строки 2417–2480

```
2420 Если (JSON_HEDLEY_UNLIKELY(this != pos.m_object))
2422   Вызывает JSON_THROW(invalid_iterator::create(202, "iterator does not fit current value", this))
2425 Объявляет — IteratorType result = end();
2427 Выбор ветви — switch (m_type)
2429   Ветка value_t::boolean
2430   Ветка value_t::number_float
2431   Ветка value_t::number_integer
2432   Ветка value_t::number_unsigned
2433   Ветка value_t::string
2434   Ветка value_t::binary
2436     Если (JSON_HEDLEY_UNLIKELY(!pos.m_it.primitive_iterator.is_begin()))
2438       Вызывает JSON_THROW(invalid_iterator::create(205, "iterator out of range", this))
2441     Если (is_string())
2443       Объявляет — AllocatorType<string_t> alloc;
2444       Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, m_value.string)
2445       Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, m_value.string, 1)
2446       Записывает в m_value.string значение nullptr
2448     Иначе
2448       Если (is_binary())
2450         Объявляет — AllocatorType<binary_t> alloc;
2451         Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, m_value.binary)
2452         Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, m_value.binary, 1)
2453         Записывает в m_value.binary значение nullptr
2456     Записывает в m_type значение value_t::null
2457     Вызывает assert_invariant()
2458     Выходит из ближайшего цикла или switch — break;
2461   Ветка value_t::object
2463     Записывает в result.m_it.object_iterator значение m_value.object->erase(pos.m_it.object_iterator)
2464     Выходит из ближайшего цикла или switch — break;
2467   Ветка value_t::array
2469     Записывает в result.m_it.array_iterator значение m_value.array->erase(pos.m_it.array_iterator)
2470     Выходит из ближайшего цикла или switch — break;
2473   Ветка value_t::null
2474   Ветка value_t::discarded
2475   Ветка default
2476     Вызывает JSON_THROW(type_error::create(307, detail::concat("cannot use erase() with ", type_name()), this))
2479 Возвращает result
```

<a id="sym-632086"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2487 · function

```
IteratorType basic_json::erase(IteratorType first,IteratorType last)
```

AST · строки 2487–2553

```
2490 Если (JSON_HEDLEY_UNLIKELY(this != first.m_object || this != last.m_object))
2492   Вызывает JSON_THROW(invalid_iterator::create(203, "iterators do not fit current value", this))
2495 Объявляет — IteratorType result = end();
2497 Выбор ветви — switch (m_type)
2499   Ветка value_t::boolean
2500   Ветка value_t::number_float
2501   Ветка value_t::number_integer
2502   Ветка value_t::number_unsigned
2503   Ветка value_t::string
2504   Ветка value_t::binary
2506     Если (JSON_HEDLEY_LIKELY(!first.m_it.primitive_iterator.is_begin() || !last.m_it.primitive_iterator.is_end()))
2509       Вызывает JSON_THROW(invalid_iterator::create(204, "iterators out of range", this))
2512     Если (is_string())
2514       Объявляет — AllocatorType<string_t> alloc;
2515       Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, m_value.string)
2516       Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, m_value.string, 1)
2517       Записывает в m_value.string значение nullptr
2519     Иначе
2519       Если (is_binary())
2521         Объявляет — AllocatorType<binary_t> alloc;
2522         Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, m_value.binary)
2523         Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, m_value.binary, 1)
2524         Записывает в m_value.binary значение nullptr
2527     Записывает в m_type значение value_t::null
2528     Вызывает assert_invariant()
2529     Выходит из ближайшего цикла или switch — break;
2532   Ветка value_t::object
2534     Записывает в result.m_it.object_iterator значение m_value.object->erase(first.m_it.object_iterator, last.m_it.object_iterator)
2536     Выходит из ближайшего цикла или switch — break;
2539   Ветка value_t::array
2541     Записывает в result.m_it.array_iterator значение m_value.array->erase(first.m_it.array_iterator, last.m_it.array_iterator)
2543     Выходит из ближайшего цикла или switch — break;
2546   Ветка value_t::null
2547   Ветка value_t::discarded
2548   Ветка default
2549     Вызывает JSON_THROW(type_error::create(307, detail::concat("cannot use erase() with ", type_name()), this))
2552 Возвращает result
```

<a id="sym-632087"></a>

## basic_json::erase_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2558 · function

```
size_type basic_json::erase_internal(KeyType && key)
```

AST · строки 2558–2567

```
2561 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
2563   Вызывает JSON_THROW(type_error::create(307, detail::concat("cannot use erase() with ", type_name()), this))
2566 Возвращает m_value.object->erase(std::forward<KeyType>(key))
```

<a id="sym-632088"></a>

## basic_json::erase_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2571 · function

```
size_type basic_json::erase_internal(KeyType && key)
```

AST · строки 2571–2586

```
2574 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
2576   Вызывает JSON_THROW(type_error::create(307, detail::concat("cannot use erase() with ", type_name()), this))
2579 Объявляет — const auto it = m_value.object->find(std::forward<KeyType>(key));
2580 Если (it != m_value.object->end())
2582   Вызывает m_value.object->erase(it)
2583   Возвращает 1
2585 Возвращает 0
```

<a id="sym-632089"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2592 · function

```
size_type basic_json::erase(const typename object_t::key_type & key)
```

Возвращает результат erase_internal с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2592–2597

```
2596 Возвращает erase_internal(key)
```

<a id="sym-632090"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2603 · function

```
size_type basic_json::erase(KeyType && key)
```

AST · строки 2603–2606

```
2605 Возвращает erase_internal(std::forward<KeyType>(key))
```

<a id="sym-632091"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2610 · function

```
void basic_json::erase(const size_type idx)
```

AST · строки 2610–2626

```
2613 Если (JSON_HEDLEY_LIKELY(is_array()))
2615   Если (JSON_HEDLEY_UNLIKELY(idx >= size()))
2617     Вызывает JSON_THROW(out_of_range::create(401, detail::concat("array index ", std::to_string(idx), " is out of range"), this))
2620   Вызывает m_value.array->erase(m_value.array->begin() + static_cast<difference_type>(idx))
2622 Иначе
2624   Вызывает JSON_THROW(type_error::create(307, detail::concat("cannot use erase() with ", type_name()), this))
```

<a id="sym-632092"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2640 · function

```
iterator basic_json::find(const typename object_t::key_type & key)
```

AST · строки 2640–2650

```
2642 Объявляет — auto result = end();
2644 Если (is_object())
2646   Записывает в result.m_it.object_iterator значение m_value.object->find(key)
2649 Возвращает result
```

<a id="sym-632093"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2654 · function

```
const_iterator basic_json::find(const typename object_t::key_type & key) const
```

AST · строки 2654–2664

```
2656 Объявляет — auto result = cend();
2658 Если (is_object())
2660   Записывает в result.m_it.object_iterator значение m_value.object->find(key)
2663 Возвращает result
```

<a id="sym-632094"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2670 · function

```
iterator basic_json::find(KeyType && key)
```

AST · строки 2670–2680

```
2672 Объявляет — auto result = end();
2674 Если (is_object())
2676   Записывает в result.m_it.object_iterator значение m_value.object->find(std::forward<KeyType>(key))
2679 Возвращает result
```

<a id="sym-632095"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2686 · function

```
const_iterator basic_json::find(KeyType && key) const
```

AST · строки 2686–2696

```
2688 Объявляет — auto result = cend();
2690 Если (is_object())
2692   Записывает в result.m_it.object_iterator значение m_value.object->find(std::forward<KeyType>(key))
2695 Возвращает result
```

<a id="sym-632096"></a>

## basic_json::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2700 · function

```
size_type basic_json::count(const typename object_t::key_type & key) const
```

AST · строки 2700–2704

```
2703 Возвращает is_object() ? m_value.object->count(key) : 0
```

<a id="sym-632097"></a>

## basic_json::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2710 · function

```
size_type basic_json::count(KeyType && key) const
```

AST · строки 2710–2714

```
2713 Возвращает is_object() ? m_value.object->count(std::forward<KeyType>(key)) : 0
```

<a id="sym-632098"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2718 · function

```
bool basic_json::contains(const typename object_t::key_type & key) const
```

AST · строки 2718–2721

```
2720 Возвращает is_object() && m_value.object->find(key) != m_value.object->end()
```

<a id="sym-632099"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2727 · function

```
bool basic_json::contains(KeyType && key) const
```

AST · строки 2727–2730

```
2729 Возвращает is_object() && m_value.object->find(std::forward<KeyType>(key)) != m_value.object->end()
```

<a id="sym-632100"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2734 · function

```
bool basic_json::contains(const json_pointer & ptr) const
```

Возвращает результат ptr.contains с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2734–2737

```
2736 Возвращает ptr.contains(this)
```

<a id="sym-632101"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2741 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,basic_json::json_pointer or nlohmann::json_pointer<basic_json::string_t>)bool basic_json::contains(const typename::nlohmann::json_pointer<BasicJsonType> & ptr) const
```

Возвращает результат ptr.contains с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2741–2744

```
2743 Возвращает ptr.contains(this)
```

<a id="sym-632102"></a>

## basic_json::begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2758 · function

```
iterator basic_json::begin()
```

AST · строки 2758–2763

```
2760 Объявляет — iterator result(this);
2761 Вызывает result.set_begin()
2762 Возвращает result
```

<a id="sym-632103"></a>

## basic_json::begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2767 · function

```
const_iterator basic_json::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2767–2770

```
2769 Возвращает cbegin()
```

<a id="sym-632104"></a>

## basic_json::cbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2774 · function

```
const_iterator basic_json::cbegin() const
```

AST · строки 2774–2779

```
2776 Объявляет — const_iterator result(this);
2777 Вызывает result.set_begin()
2778 Возвращает result
```

<a id="sym-632105"></a>

## basic_json::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2783 · function

```
iterator basic_json::end()
```

AST · строки 2783–2788

```
2785 Объявляет — iterator result(this);
2786 Вызывает result.set_end()
2787 Возвращает result
```

<a id="sym-632106"></a>

## basic_json::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2792 · function

```
const_iterator basic_json::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2792–2795

```
2794 Возвращает cend()
```

<a id="sym-632107"></a>

## basic_json::cend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2799 · function

```
const_iterator basic_json::cend() const
```

AST · строки 2799–2804

```
2801 Объявляет — const_iterator result(this);
2802 Вызывает result.set_end()
2803 Возвращает result
```

<a id="sym-632108"></a>

## basic_json::rbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2808 · function

```
reverse_iterator basic_json::rbegin()
```

AST · строки 2808–2811

```
2810 Возвращает reverse_iterator(end())
```

<a id="sym-632109"></a>

## basic_json::rbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2815 · function

```
const_reverse_iterator basic_json::rbegin() const
```

Возвращает результат crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2815–2818

```
2817 Возвращает crbegin()
```

<a id="sym-632110"></a>

## basic_json::rend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2822 · function

```
reverse_iterator basic_json::rend()
```

AST · строки 2822–2825

```
2824 Возвращает reverse_iterator(begin())
```

<a id="sym-632111"></a>

## basic_json::rend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2829 · function

```
const_reverse_iterator basic_json::rend() const
```

Возвращает результат crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2829–2832

```
2831 Возвращает crend()
```

<a id="sym-632112"></a>

## basic_json::crbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2836 · function

```
const_reverse_iterator basic_json::crbegin() const
```

AST · строки 2836–2839

```
2838 Возвращает const_reverse_iterator(cend())
```

<a id="sym-632113"></a>

## basic_json::crend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2843 · function

```
const_reverse_iterator basic_json::crend() const
```

AST · строки 2843–2846

```
2845 Возвращает const_reverse_iterator(cbegin())
```

<a id="sym-632114"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2854 · function

```
basic_json::items()
```

Возвращает результат ref.items без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2854–2858

```
2857 Возвращает ref.items()
```

<a id="sym-632115"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2865 · function

```
basic_json::items()
```

Возвращает результат ref.items без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2865–2869

```
2868 Возвращает ref.items()
```

<a id="sym-632116"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2873 · function

```
iteration_proxy<iterator> basic_json::items()
```

AST · строки 2873–2876

```
2875 Возвращает iteration_proxy<iterator>(*this)
```

<a id="sym-632117"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2880 · function

```
iteration_proxy<const_iterator> basic_json::items() const
```

AST · строки 2880–2883

```
2882 Возвращает iteration_proxy<const_iterator>(*this)
```

<a id="sym-632118"></a>

## basic_json::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2897 · function

```
bool basic_json::empty() const
```

AST · строки 2897–2932

```
2899 Выбор ветви — switch (m_type)
2901   Ветка value_t::null
2904     Возвращает true
2907   Ветка value_t::array
2910     Возвращает m_value.array->empty()
2913   Ветка value_t::object
2916     Возвращает m_value.object->empty()
2919   Ветка value_t::string
2920   Ветка value_t::boolean
2921   Ветка value_t::number_integer
2922   Ветка value_t::number_unsigned
2923   Ветка value_t::number_float
2924   Ветка value_t::binary
2925   Ветка value_t::discarded
2926   Ветка default
2929     Возвращает false
```

<a id="sym-632119"></a>

## basic_json::size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2936 · function

```
size_type basic_json::size() const
```

AST · строки 2936–2971

```
2938 Выбор ветви — switch (m_type)
2940   Ветка value_t::null
2943     Возвращает 0
2946   Ветка value_t::array
2949     Возвращает m_value.array->size()
2952   Ветка value_t::object
2955     Возвращает m_value.object->size()
2958   Ветка value_t::string
2959   Ветка value_t::boolean
2960   Ветка value_t::number_integer
2961   Ветка value_t::number_unsigned
2962   Ветка value_t::number_float
2963   Ветка value_t::binary
2964   Ветка value_t::discarded
2965   Ветка default
2968     Возвращает 1
```

<a id="sym-632120"></a>

## basic_json::max_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 2975 · function

```
size_type basic_json::max_size() const
```

AST · строки 2975–3005

```
2977 Выбор ветви — switch (m_type)
2979   Ветка value_t::array
2982     Возвращает m_value.array->max_size()
2985   Ветка value_t::object
2988     Возвращает m_value.object->max_size()
2991   Ветка value_t::null
2992   Ветка value_t::string
2993   Ветка value_t::boolean
2994   Ветка value_t::number_integer
2995   Ветка value_t::number_unsigned
2996   Ветка value_t::number_float
2997   Ветка value_t::binary
2998   Ветка value_t::discarded
2999   Ветка default
3002     Возвращает size()
```

<a id="sym-632121"></a>

## basic_json::clear

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3019 · function

```
void basic_json::clear()
```

AST · строки 3019–3076

```
3021 Выбор ветви — switch (m_type)
3023   Ветка value_t::number_integer
3025     Записывает в m_value.number_integer значение 0
3026     Выходит из ближайшего цикла или switch — break;
3029   Ветка value_t::number_unsigned
3031     Записывает в m_value.number_unsigned значение 0
3032     Выходит из ближайшего цикла или switch — break;
3035   Ветка value_t::number_float
3037     Записывает в m_value.number_float значение 0.0
3038     Выходит из ближайшего цикла или switch — break;
3041   Ветка value_t::boolean
3043     Записывает в m_value.boolean значение false
3044     Выходит из ближайшего цикла или switch — break;
3047   Ветка value_t::string
3049     Вызывает m_value.string->clear()
3050     Выходит из ближайшего цикла или switch — break;
3053   Ветка value_t::binary
3055     Вызывает m_value.binary->clear()
3056     Выходит из ближайшего цикла или switch — break;
3059   Ветка value_t::array
3061     Вызывает m_value.array->clear()
3062     Выходит из ближайшего цикла или switch — break;
3065   Ветка value_t::object
3067     Вызывает m_value.object->clear()
3068     Выходит из ближайшего цикла или switch — break;
3071   Ветка value_t::null
3072   Ветка value_t::discarded
3073   Ветка default
3074     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-632122"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3080 · function

```
void basic_json::push_back(basic_json && val)
```

AST · строки 3080–3101

```
3083 Если (JSON_HEDLEY_UNLIKELY(!(is_null() || is_array())))
3085   Вызывает JSON_THROW(type_error::create(308, detail::concat("cannot use push_back() with ", type_name()), this))
3089 Если (is_null())
3091   Записывает в m_type значение value_t::array
3092   Записывает в m_value значение value_t::array
3093   Вызывает assert_invariant()
3097 Объявляет — const auto old_capacity = m_value.array->capacity();
3098 Вызывает m_value.array->push_back(std::move(val))
3099 Вызывает set_parent(m_value.array->back(), old_capacity)
```

<a id="sym-632123"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3105 · function

```
reference basic_json::operator +=(basic_json && val)
```

AST · строки 3105–3109

```
3107 Вызывает push_back(std::move(val))
3108 Возвращает *this
```

<a id="sym-632124"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3113 · function

```
void basic_json::push_back(const basic_json & val)
```

AST · строки 3113–3133

```
3116 Если (JSON_HEDLEY_UNLIKELY(!(is_null() || is_array())))
3118   Вызывает JSON_THROW(type_error::create(308, detail::concat("cannot use push_back() with ", type_name()), this))
3122 Если (is_null())
3124   Записывает в m_type значение value_t::array
3125   Записывает в m_value значение value_t::array
3126   Вызывает assert_invariant()
3130 Объявляет — const auto old_capacity = m_value.array->capacity();
3131 Вызывает m_value.array->push_back(val)
3132 Вызывает set_parent(m_value.array->back(), old_capacity)
```

<a id="sym-632125"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3137 · function

```
reference basic_json::operator +=(const basic_json & val)
```

AST · строки 3137–3141

```
3139 Вызывает push_back(val)
3140 Возвращает *this
```

<a id="sym-632126"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3145 · function

```
void basic_json::push_back(const typename object_t::value_type & val)
```

AST · строки 3145–3164

```
3148 Если (JSON_HEDLEY_UNLIKELY(!(is_null() || is_object())))
3150   Вызывает JSON_THROW(type_error::create(308, detail::concat("cannot use push_back() with ", type_name()), this))
3154 Если (is_null())
3156   Записывает в m_type значение value_t::object
3157   Записывает в m_value значение value_t::object
3158   Вызывает assert_invariant()
3162 Объявляет — auto res = m_value.object->insert(val);
3163 Вызывает set_parent(res.first->second)
```

<a id="sym-632127"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3168 · function

```
reference basic_json::operator +=(const typename object_t::value_type & val)
```

AST · строки 3168–3172

```
3170 Вызывает push_back(val)
3171 Возвращает *this
```

<a id="sym-632128"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3176 · function

```
void basic_json::push_back(initializer_list_t init)
```

AST с фрагментами · строки 3176–3188

```
3178 Если (is_object() && init.size() == 2 && (*init.begin())->is_string())
3180   Объявляет — basic_json&& key = init.begin()->moved_or_copied();
3181   Фрагмент с неоднозначным синтаксисом — push_back(typename object_t::value_type( std::move(key.get_ref<string_t&>()), (init.begin() + 1)->moved_or_copied()));
3184 Иначе
3186   Вызывает push_back(basic_json(init))
```

<a id="sym-632129"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3192 · function

```
reference basic_json::operator +=(initializer_list_t init)
```

AST · строки 3192–3196

```
3194 Вызывает push_back(init)
3195 Возвращает *this
```

<a id="sym-632130"></a>

## basic_json::emplace_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3201 · function

```
reference basic_json::emplace_back(Args &&...args)
```

AST · строки 3201–3221

```
3204 Если (JSON_HEDLEY_UNLIKELY(!(is_null() || is_array())))
3206   Вызывает JSON_THROW(type_error::create(311, detail::concat("cannot use emplace_back() with ", type_name()), this))
3210 Если (is_null())
3212   Записывает в m_type значение value_t::array
3213   Записывает в m_value значение value_t::array
3214   Вызывает assert_invariant()
3218 Объявляет — const auto old_capacity = m_value.array->capacity();
3219 Вызывает m_value.array->emplace_back(std::forward<Args>(args)...)
3220 Возвращает set_parent(m_value.array->back(), old_capacity)
```

<a id="sym-632131"></a>

## basic_json::emplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3226 · function

```
std::pair<iterator,bool> basic_json::emplace(Args &&...args)
```

AST · строки 3226–3252

```
3229 Если (JSON_HEDLEY_UNLIKELY(!(is_null() || is_object())))
3231   Вызывает JSON_THROW(type_error::create(311, detail::concat("cannot use emplace() with ", type_name()), this))
3235 Если (is_null())
3237   Записывает в m_type значение value_t::object
3238   Записывает в m_value значение value_t::object
3239   Вызывает assert_invariant()
3243 Объявляет — auto res = m_value.object->emplace(std::forward<Args>(args)...);
3244 Вызывает set_parent(res.first->second)
3247 Объявляет — auto it = begin();
3248 Записывает в it.m_it.object_iterator значение res.first
3251 Возвращает {it, res.second}
```

<a id="sym-632132"></a>

## basic_json::insert_iterator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3258 · function

```
iterator basic_json::insert_iterator(const_iterator pos,Args &&...args)
```

AST · строки 3258–3273

```
3260 Объявляет — iterator result(this);
3261 Вызывает JSON_ASSERT(m_value.array != nullptr)
3263 Объявляет — auto insert_pos = std::distance(m_value.array->begin(), pos.m_it.array_iterator);
3264 Вызывает m_value.array->insert(pos.m_it.array_iterator, std::forward<Args>(args)...)
3265 Записывает в result.m_it.array_iterator значение m_value.array->begin() + insert_pos
3271 Вызывает set_parents()
3272 Возвращает result
```

<a id="sym-632133"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3277 · function

```
iterator basic_json::insert(const_iterator pos,const basic_json & val)
```

AST · строки 3277–3293

```
3280 Если (JSON_HEDLEY_LIKELY(is_array()))
3283   Если (JSON_HEDLEY_UNLIKELY(pos.m_object != this))
3285     Вызывает JSON_THROW(invalid_iterator::create(202, "iterator does not fit current value", this))
3289   Возвращает insert_iterator(pos, val)
3292 Вызывает JSON_THROW(type_error::create(309, detail::concat("cannot use insert() with ", type_name()), this))
```

<a id="sym-632134"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3297 · function

```
iterator basic_json::insert(const_iterator pos,basic_json && val)
```

Возвращает результат insert с аргументами pos, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3297–3300

```
3299 Возвращает insert(pos, val)
```

<a id="sym-632135"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3304 · function

```
iterator basic_json::insert(const_iterator pos,size_type cnt,const basic_json & val)
```

AST · строки 3304–3320

```
3307 Если (JSON_HEDLEY_LIKELY(is_array()))
3310   Если (JSON_HEDLEY_UNLIKELY(pos.m_object != this))
3312     Вызывает JSON_THROW(invalid_iterator::create(202, "iterator does not fit current value", this))
3316   Возвращает insert_iterator(pos, cnt, val)
3319 Вызывает JSON_THROW(type_error::create(309, detail::concat("cannot use insert() with ", type_name()), this))
```

<a id="sym-632136"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3324 · function

```
iterator basic_json::insert(const_iterator pos,const_iterator first,const_iterator last)
```

AST · строки 3324–3351

```
3327 Если (JSON_HEDLEY_UNLIKELY(!is_array()))
3329   Вызывает JSON_THROW(type_error::create(309, detail::concat("cannot use insert() with ", type_name()), this))
3333 Если (JSON_HEDLEY_UNLIKELY(pos.m_object != this))
3335   Вызывает JSON_THROW(invalid_iterator::create(202, "iterator does not fit current value", this))
3339 Если (JSON_HEDLEY_UNLIKELY(first.m_object != last.m_object))
3341   Вызывает JSON_THROW(invalid_iterator::create(210, "iterators do not fit", this))
3344 Если (JSON_HEDLEY_UNLIKELY(first.m_object == this))
3346   Вызывает JSON_THROW(invalid_iterator::create(211, "passed iterators may not belong to container", this))
3350 Возвращает insert_iterator(pos, first.m_it.array_iterator, last.m_it.array_iterator)
```

<a id="sym-632137"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3355 · function

```
iterator basic_json::insert(const_iterator pos,initializer_list_t ilist)
```

AST · строки 3355–3371

```
3358 Если (JSON_HEDLEY_UNLIKELY(!is_array()))
3360   Вызывает JSON_THROW(type_error::create(309, detail::concat("cannot use insert() with ", type_name()), this))
3364 Если (JSON_HEDLEY_UNLIKELY(pos.m_object != this))
3366   Вызывает JSON_THROW(invalid_iterator::create(202, "iterator does not fit current value", this))
3370 Возвращает insert_iterator(pos, ilist.begin(), ilist.end())
```

<a id="sym-632138"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3375 · function

```
void basic_json::insert(const_iterator first,const_iterator last)
```

AST · строки 3375–3396

```
3378 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
3380   Вызывает JSON_THROW(type_error::create(309, detail::concat("cannot use insert() with ", type_name()), this))
3384 Если (JSON_HEDLEY_UNLIKELY(first.m_object != last.m_object))
3386   Вызывает JSON_THROW(invalid_iterator::create(210, "iterators do not fit", this))
3390 Если (JSON_HEDLEY_UNLIKELY(!first.m_object->is_object()))
3392   Вызывает JSON_THROW(invalid_iterator::create(202, "iterators first and last must point to objects", this))
3395 Вызывает m_value.object->insert(first.m_it.object_iterator, last.m_it.object_iterator)
```

<a id="sym-632139"></a>

## basic_json::update

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3400 · function

```
void basic_json::update(const_reference j,bool merge_objects=false)
```

AST · строки 3400–3403

```
3402 Вызывает update(j.begin(), j.end(), merge_objects)
```

<a id="sym-632140"></a>

## basic_json::update

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3407 · function

```
void basic_json::update(const_iterator first,const_iterator last,bool merge_objects=false)
```

AST с фрагментами · строки 3407–3450

```
3410 Если (is_null())
3412   Записывает в m_type значение value_t::object
3413   Записывает в m_value.object значение create<object_t>()
3414   Вызывает assert_invariant()
3417 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
3419   Вызывает JSON_THROW(type_error::create(312, detail::concat("cannot use update() with ", type_name()), this))
3423 Если (JSON_HEDLEY_UNLIKELY(first.m_object != last.m_object))
3425   Вызывает JSON_THROW(invalid_iterator::create(210, "iterators do not fit", this))
3429 Если (JSON_HEDLEY_UNLIKELY(!first.m_object->is_object()))
3431   Вызывает JSON_THROW(type_error::create(312, detail::concat("cannot use update() with ", first.m_object->type_name()), first.m_object))
3434 Цикл — for (auto it = first; it != last; ++it)
3436   Если (merge_objects && it.value().is_object())
3438     Объявляет — auto it2 = m_value.object->find(it.key());
3439     Если (it2 != m_value.object->end())
3441       Вызывает it2->second.update(it.value(), true)
3442       Переходит к следующей итерации — continue;
3445   Записывает в m_value.object->operator[](it.key()) значение it.value()
3446   Ветка препроцессора — #if JSON_DIAGNOSTICS
3447     Записывает в m_value.object->operator[](it.key()).m_parent значение this
```

<a id="sym-632141"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3454 · function

```
void basic_json::swap(reference other)
```

AST · строки 3454–3467

```
3461 Вызывает std::swap(m_type, other.m_type)
3462 Вызывает std::swap(m_value, other.m_value)
3464 Вызывает set_parents()
3465 Вызывает other.set_parents()
3466 Вызывает assert_invariant()
```

<a id="sym-632142"></a>

## swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3471 · function

```
void swap(reference left,reference right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 3471–3479

```
3478 Вызывает left.swap(right)
```

<a id="sym-632143"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3483 · function

```
void basic_json::swap(array_t & other)
```

AST · строки 3483–3495

```
3486 Если (JSON_HEDLEY_LIKELY(is_array()))
3488   Объявляет — using std::swap;
3489   Вызывает swap(*(m_value.array), other)
3491 Иначе
3493   Вызывает JSON_THROW(type_error::create(310, detail::concat("cannot use swap(array_t&) with ", type_name()), this))
```

<a id="sym-632144"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3499 · function

```
void basic_json::swap(object_t & other)
```

AST · строки 3499–3511

```
3502 Если (JSON_HEDLEY_LIKELY(is_object()))
3504   Объявляет — using std::swap;
3505   Вызывает swap(*(m_value.object), other)
3507 Иначе
3509   Вызывает JSON_THROW(type_error::create(310, detail::concat("cannot use swap(object_t&) with ", type_name()), this))
```

<a id="sym-632145"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3515 · function

```
void basic_json::swap(string_t & other)
```

AST · строки 3515–3527

```
3518 Если (JSON_HEDLEY_LIKELY(is_string()))
3520   Объявляет — using std::swap;
3521   Вызывает swap(*(m_value.string), other)
3523 Иначе
3525   Вызывает JSON_THROW(type_error::create(310, detail::concat("cannot use swap(string_t&) with ", type_name()), this))
```

<a id="sym-632146"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3531 · function

```
void basic_json::swap(binary_t & other)
```

AST · строки 3531–3543

```
3534 Если (JSON_HEDLEY_LIKELY(is_binary()))
3536   Объявляет — using std::swap;
3537   Вызывает swap(*(m_value.binary), other)
3539 Иначе
3541   Вызывает JSON_THROW(type_error::create(310, detail::concat("cannot use swap(binary_t&) with ", type_name()), this))
```

<a id="sym-632147"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3547 · function

```
void basic_json::swap(typename binary_t::container_type & other)
```

AST · строки 3547–3559

```
3550 Если (JSON_HEDLEY_LIKELY(is_binary()))
3552   Объявляет — using std::swap;
3553   Вызывает swap(*(m_value.binary), other)
3555 Иначе
3557   Вызывает JSON_THROW(type_error::create(310, detail::concat("cannot use swap(binary_t::container_type&) with ", type_name()), this))
```

<a id="sym-632148"></a>

## basic_json::compares_unordered

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3665 · function

```
bool basic_json::compares_unordered(const_reference rhs,bool inverse=false) const
```

Возвращает результат compares_unordered с аргументами *this, rhs, inverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3665–3668

```
3667 Возвращает compares_unordered(*this, rhs, inverse)
```

<a id="sym-632149"></a>

## basic_json::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3674 · function

```
bool basic_json::operator ==(const_reference rhs) const
```

AST с фрагментами · строки 3674–3685

```
3676 Ветка препроцессора — #ifdef __GNUC__
3677   Операция — #pragma GCC diagnostic push
3678   Операция — #pragma GCC diagnostic ignored "-Wfloat-equal"
3680 Объявляет — const_reference lhs = *this;
3681 Фрагмент с неоднозначным синтаксисом — JSON_IMPLEMENT_OPERATOR( ==, true, false, false)
3682 Ветка препроцессора — #ifdef __GNUC__
3683   Операция — #pragma GCC diagnostic pop
```

<a id="sym-632150"></a>

## basic_json::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3691 · function

```
requires std::is_scalar_v<ScalarType> bool basic_json::operator ==(ScalarType rhs) const
```

AST · строки 3691–3694

```
3693 Возвращает *this == basic_json(rhs)
```

<a id="sym-632151"></a>

## basic_json::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3698 · function

```
bool basic_json::operator !=(const_reference rhs) const
```

AST · строки 3698–3705

```
3700 Если (compares_unordered(rhs, true))
3702   Возвращает false
3704 Возвращает !operator==(rhs)
```

<a id="sym-632152"></a>

## basic_json::operator <=>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3709 · function

```
std::partial_ordering basic_json::operator <=>(const_reference rhs) const
```

AST с фрагментами · строки 3709–3718

```
3711 Объявляет — const_reference lhs = *this;
3714 Фрагмент с неоднозначным синтаксисом — JSON_IMPLEMENT_OPERATOR(<=>, // *NOPAD* std::partial_ordering::equivalent, std::partial_ordering::unordered, lhs_type <=> rhs_type)
```

<a id="sym-632153"></a>

## basic_json::operator <=>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3724 · function

```
requires std::is_scalar_v<ScalarType> std::partial_ordering basic_json::operator <=>(ScalarType rhs) const
```

AST · строки 3724–3727

```
3726 Возвращает *this <=> basic_json(rhs)
```

<a id="sym-632154"></a>

## basic_json::operator <=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3736 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,undef JSON_USE_LEGACY_DISCARDED_VALUE_COMPARISON)bool basic_json::operator <=(const_reference rhs) const
```

AST · строки 3736–3743

```
3738 Если (compares_unordered(rhs, true))
3740   Возвращает false
3742 Возвращает !(rhs < *this)
```

<a id="sym-632155"></a>

## basic_json::operator <=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3749 · function

```
requires std::is_scalar_v<ScalarType> bool basic_json::operator <=(ScalarType rhs) const
```

AST · строки 3749–3752

```
3751 Возвращает *this <= basic_json(rhs)
```

<a id="sym-632156"></a>

## basic_json::operator >=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3757 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,undef JSON_USE_LEGACY_DISCARDED_VALUE_COMPARISON)bool basic_json::operator >=(const_reference rhs) const
```

AST · строки 3757–3764

```
3759 Если (compares_unordered(rhs, true))
3761   Возвращает false
3763 Возвращает !(*this < rhs)
```

<a id="sym-632157"></a>

## basic_json::operator >=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3770 · function

```
requires std::is_scalar_v<ScalarType> bool basic_json::operator >=(ScalarType rhs) const
```

AST · строки 3770–3773

```
3772 Возвращает *this >= basic_json(rhs)
```

<a id="sym-632158"></a>

## operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3967 · function

```
std::ostream & operator <<(std::ostream & o,const basic_json & j)
```

Границы Ctags · строки 3967–3980

```
3970 Объявляет — const bool pretty_print = o.width() > 0;
3971 Объявляет — const auto indentation = pretty_print ? o.width() : 0;
3974 Вызывает o.width(0)
3977 Объявляет — serializer s(detail::output_adapter<char>(o), o.fill());
3978 Вызывает s.dump(j, pretty_print, false, static_cast<unsigned int>(indentation))
3979 Возвращает o
```

<a id="sym-632159"></a>

## operator >>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 3989 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.0.0,operator<<(std::ostream &,const basic_json &))std::ostream & operator >>(const basic_json & j,std::ostream & o)
```

Границы Ctags · строки 3989–3992

```
3991 Возвращает o << j
```

<a id="sym-632160"></a>

## basic_json::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4008 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::parse(InputType && i,const parser_callback_t cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 4008–4016

```
4013 Объявляет — basic_json result;
4014 Вызывает parser(detail::input_adapter(std::forward<InputType>(i)), cb, allow_exceptions, ignore_comments).parse(true, result)
4015 Возвращает result
```

<a id="sym-632161"></a>

## basic_json::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4022 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::parse(IteratorType first,IteratorType last,const parser_callback_t cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 4022–4031

```
4028 Объявляет — basic_json result;
4029 Вызывает parser(detail::input_adapter(std::move(first), std::move(last)), cb, allow_exceptions, ignore_comments).parse(true, result)
4030 Возвращает result
```

<a id="sym-632162"></a>

## basic_json::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4035 · function

```
basic_json::parse(detail::span_input_adapter && i,const parser_callback_t cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 4035–4043

```
4040 Объявляет — basic_json result;
4041 Вызывает parser(i.get(), cb, allow_exceptions, ignore_comments).parse(true, result)
4042 Возвращает result
```

<a id="sym-632163"></a>

## basic_json::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4048 · function

```
bool basic_json::accept(InputType && i,const bool ignore_comments=false)
```

AST · строки 4048–4052

```
4051 Возвращает parser(detail::input_adapter(std::forward<InputType>(i)), nullptr, false, ignore_comments).accept(true)
```

<a id="sym-632164"></a>

## basic_json::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4057 · function

```
bool basic_json::accept(IteratorType first,IteratorType last,const bool ignore_comments=false)
```

AST · строки 4057–4061

```
4060 Возвращает parser(detail::input_adapter(std::move(first), std::move(last)), nullptr, false, ignore_comments).accept(true)
```

<a id="sym-632165"></a>

## basic_json::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4065 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT JSON_HEDLEY_DEPRECATED_FOR (3.8.0,accept (ptr,ptr+len))bool basic_json::accept(detail::span_input_adapter && i,const bool ignore_comments=false)
```

AST · строки 4065–4069

```
4068 Возвращает parser(i.get(), nullptr, false, ignore_comments).accept(true)
```

<a id="sym-632166"></a>

## basic_json::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4075 · function

```
JSON_HEDLEY_NON_NULL (2)bool basic_json::sax_parse(InputType && i,SAX * sax,input_format_t format=input_format_t::json,const bool strict=true,const bool ignore_comments=false)
```

AST · строки 4075–4084

```
4080 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4081 Возвращает format == input_format_t::json ? parser(std::move(ia), nullptr, true, ignore_comments).sax_parse(sax, strict) : detail::binary_reader<basic_json, decltype(ia), SAX>(std::move(ia), format).sax_parse(format, sax, strict)
```

<a id="sym-632167"></a>

## basic_json::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4090 · function

```
JSON_HEDLEY_NON_NULL (3)bool basic_json::sax_parse(IteratorType first,IteratorType last,SAX * sax,input_format_t format=input_format_t::json,const bool strict=true,const bool ignore_comments=false)
```

AST · строки 4090–4099

```
4095 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4096 Возвращает format == input_format_t::json ? parser(std::move(ia), nullptr, true, ignore_comments).sax_parse(sax, strict) : detail::binary_reader<basic_json, decltype(ia), SAX>(std::move(ia), format).sax_parse(format, sax, strict)
```

<a id="sym-632168"></a>

## basic_json::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4109 · function

```
basic_json::sax_parse(detail::span_input_adapter && i,SAX * sax,input_format_t format=input_format_t::json,const bool strict=true,const bool ignore_comments=false)
```

AST · строки 4109–4120

```
4114 Объявляет — auto ia = i.get();
4115 Возвращает format == input_format_t::json // NOLINTNEXTLINE(hicpp-move-const-arg,performance-move-const-arg) ? parser(std::move(ia), nullptr, true, ignore_comments).sax_parse(sax, strict) // NOLINTNEXTLINE(hicpp-move-const-arg,performance-move-const-arg) : detail::binary_reader<basic_json, decltype(ia), SAX>(std::move(ia), format).sax_parse(format, sax, strict)
```

<a id="sym-632169"></a>

## operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4129 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.0.0,operator>> (std::istream &,basic_json &))std::istream & operator <<(basic_json & j,std::istream & i)
```

Границы Ctags · строки 4129–4132

```
4131 Возвращает operator>>(i, j)
```

<a id="sym-632170"></a>

## operator >>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4136 · function

```
std::istream & operator >>(std::istream & i,basic_json & j)
```

Границы Ctags · строки 4136–4140

```
4138 Вызывает parser(detail::input_adapter(i)).parse(false, j)
4139 Возвращает i
```

<a id="sym-632171"></a>

## basic_json::type_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4151 · function

```
JSON_HEDLEY_RETURNS_NON_NULL const char * basic_json::type_name() const
```

AST · строки 4151–4175

```
4153 Выбор ветви — switch (m_type)
4155   Ветка value_t::null
4156     Возвращает "null"
4157   Ветка value_t::object
4158     Возвращает "object"
4159   Ветка value_t::array
4160     Возвращает "array"
4161   Ветка value_t::string
4162     Возвращает "string"
4163   Ветка value_t::boolean
4164     Возвращает "boolean"
4165   Ветка value_t::binary
4166     Возвращает "binary"
4167   Ветка value_t::discarded
4168     Возвращает "discarded"
4169   Ветка value_t::number_integer
4170   Ветка value_t::number_unsigned
4171   Ветка value_t::number_float
4172   Ветка default
4173     Возвращает "number"
```

<a id="sym-632172"></a>

## basic_json::to_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4204 · function

```
std::vector<std::uint8_t> basic_json::to_cbor(const basic_json & j)
```

AST · строки 4204–4209

```
4206 Объявляет — std::vector<std::uint8_t> result;
4207 Вызывает to_cbor(j, result)
4208 Возвращает result
```

<a id="sym-632173"></a>

## basic_json::to_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4213 · function

```
void basic_json::to_cbor(const basic_json & j,detail::output_adapter<std::uint8_t> o)
```

AST · строки 4213–4216

```
4215 Вызывает binary_writer<std::uint8_t>(o).write_cbor(j)
```

<a id="sym-632174"></a>

## basic_json::to_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4220 · function

```
void basic_json::to_cbor(const basic_json & j,detail::output_adapter<char> o)
```

AST · строки 4220–4223

```
4222 Вызывает binary_writer<char>(o).write_cbor(j)
```

<a id="sym-632175"></a>

## basic_json::to_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4227 · function

```
std::vector<std::uint8_t> basic_json::to_msgpack(const basic_json & j)
```

AST · строки 4227–4232

```
4229 Объявляет — std::vector<std::uint8_t> result;
4230 Вызывает to_msgpack(j, result)
4231 Возвращает result
```

<a id="sym-632176"></a>

## basic_json::to_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4236 · function

```
void basic_json::to_msgpack(const basic_json & j,detail::output_adapter<std::uint8_t> o)
```

AST · строки 4236–4239

```
4238 Вызывает binary_writer<std::uint8_t>(o).write_msgpack(j)
```

<a id="sym-632177"></a>

## basic_json::to_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4243 · function

```
void basic_json::to_msgpack(const basic_json & j,detail::output_adapter<char> o)
```

AST · строки 4243–4246

```
4245 Вызывает binary_writer<char>(o).write_msgpack(j)
```

<a id="sym-632178"></a>

## basic_json::to_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4250 · function

```
std::vector<std::uint8_t> basic_json::to_ubjson(const basic_json & j,const bool use_size=false,const bool use_type=false)
```

AST · строки 4250–4257

```
4254 Объявляет — std::vector<std::uint8_t> result;
4255 Вызывает to_ubjson(j, result, use_size, use_type)
4256 Возвращает result
```

<a id="sym-632179"></a>

## basic_json::to_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4261 · function

```
void basic_json::to_ubjson(const basic_json & j,detail::output_adapter<std::uint8_t> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4261–4265

```
4264 Вызывает binary_writer<std::uint8_t>(o).write_ubjson(j, use_size, use_type)
```

<a id="sym-632180"></a>

## basic_json::to_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4269 · function

```
void basic_json::to_ubjson(const basic_json & j,detail::output_adapter<char> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4269–4273

```
4272 Вызывает binary_writer<char>(o).write_ubjson(j, use_size, use_type)
```

<a id="sym-632181"></a>

## basic_json::to_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4277 · function

```
std::vector<std::uint8_t> basic_json::to_bjdata(const basic_json & j,const bool use_size=false,const bool use_type=false)
```

AST · строки 4277–4284

```
4281 Объявляет — std::vector<std::uint8_t> result;
4282 Вызывает to_bjdata(j, result, use_size, use_type)
4283 Возвращает result
```

<a id="sym-632182"></a>

## basic_json::to_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4288 · function

```
void basic_json::to_bjdata(const basic_json & j,detail::output_adapter<std::uint8_t> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4288–4292

```
4291 Вызывает binary_writer<std::uint8_t>(o).write_ubjson(j, use_size, use_type, true, true)
```

<a id="sym-632183"></a>

## basic_json::to_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4296 · function

```
void basic_json::to_bjdata(const basic_json & j,detail::output_adapter<char> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4296–4300

```
4299 Вызывает binary_writer<char>(o).write_ubjson(j, use_size, use_type, true, true)
```

<a id="sym-632184"></a>

## basic_json::to_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4304 · function

```
std::vector<std::uint8_t> basic_json::to_bson(const basic_json & j)
```

AST · строки 4304–4309

```
4306 Объявляет — std::vector<std::uint8_t> result;
4307 Вызывает to_bson(j, result)
4308 Возвращает result
```

<a id="sym-632185"></a>

## basic_json::to_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4313 · function

```
void basic_json::to_bson(const basic_json & j,detail::output_adapter<std::uint8_t> o)
```

AST · строки 4313–4316

```
4315 Вызывает binary_writer<std::uint8_t>(o).write_bson(j)
```

<a id="sym-632186"></a>

## basic_json::to_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4320 · function

```
void basic_json::to_bson(const basic_json & j,detail::output_adapter<char> o)
```

AST · строки 4320–4323

```
4322 Вызывает binary_writer<char>(o).write_bson(j)
```

<a id="sym-632187"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4329 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_cbor(InputType && i,const bool strict=true,const bool allow_exceptions=true,const cbor_tag_handler_t tag_handler=cbor_tag_handler_t::error)
```

AST · строки 4329–4339

```
4334 Объявляет — basic_json result;
4335 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4336 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4337 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::cbor).sax_parse(input_format_t::cbor, &sdp, strict, tag_handler);
4338 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632188"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4345 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_cbor(IteratorType first,IteratorType last,const bool strict=true,const bool allow_exceptions=true,const cbor_tag_handler_t tag_handler=cbor_tag_handler_t::error)
```

AST · строки 4345–4355

```
4350 Объявляет — basic_json result;
4351 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4352 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4353 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::cbor).sax_parse(input_format_t::cbor, &sdp, strict, tag_handler);
4354 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632189"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4360 · function

```
basic_json::from_cbor(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true,const cbor_tag_handler_t tag_handler=cbor_tag_handler_t::error)
```

Возвращает результат from_cbor с аргументами ptr, ptr + len, strict, allow_exceptions, tag_handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4360–4366

```
4365 Возвращает from_cbor(ptr, ptr + len, strict, allow_exceptions, tag_handler)
```

<a id="sym-632190"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4371 · function

```
basic_json::from_cbor(detail::span_input_adapter && i,const bool strict=true,const bool allow_exceptions=true,const cbor_tag_handler_t tag_handler=cbor_tag_handler_t::error)
```

AST · строки 4371–4382

```
4376 Объявляет — basic_json result;
4377 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4378 Объявляет — auto ia = i.get();
4380 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::cbor).sax_parse(input_format_t::cbor, &sdp, strict, tag_handler);
4381 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632191"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4388 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_msgpack(InputType && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4388–4397

```
4392 Объявляет — basic_json result;
4393 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4394 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4395 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::msgpack).sax_parse(input_format_t::msgpack, &sdp, strict);
4396 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632192"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4403 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_msgpack(IteratorType first,IteratorType last,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4403–4412

```
4407 Объявляет — basic_json result;
4408 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4409 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4410 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::msgpack).sax_parse(input_format_t::msgpack, &sdp, strict);
4411 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632193"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4417 · function

```
basic_json::from_msgpack(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true)
```

Возвращает результат from_msgpack с аргументами ptr, ptr + len, strict, allow_exceptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4417–4422

```
4421 Возвращает from_msgpack(ptr, ptr + len, strict, allow_exceptions)
```

<a id="sym-632194"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4426 · function

```
basic_json::from_msgpack(detail::span_input_adapter && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4426–4436

```
4430 Объявляет — basic_json result;
4431 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4432 Объявляет — auto ia = i.get();
4434 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::msgpack).sax_parse(input_format_t::msgpack, &sdp, strict);
4435 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632195"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4442 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_ubjson(InputType && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4442–4451

```
4446 Объявляет — basic_json result;
4447 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4448 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4449 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::ubjson).sax_parse(input_format_t::ubjson, &sdp, strict);
4450 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632196"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4457 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_ubjson(IteratorType first,IteratorType last,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4457–4466

```
4461 Объявляет — basic_json result;
4462 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4463 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4464 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::ubjson).sax_parse(input_format_t::ubjson, &sdp, strict);
4465 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632197"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4471 · function

```
basic_json::from_ubjson(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true)
```

Возвращает результат from_ubjson с аргументами ptr, ptr + len, strict, allow_exceptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4471–4476

```
4475 Возвращает from_ubjson(ptr, ptr + len, strict, allow_exceptions)
```

<a id="sym-632198"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4480 · function

```
basic_json::from_ubjson(detail::span_input_adapter && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4480–4490

```
4484 Объявляет — basic_json result;
4485 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4486 Объявляет — auto ia = i.get();
4488 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::ubjson).sax_parse(input_format_t::ubjson, &sdp, strict);
4489 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632199"></a>

## basic_json::from_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4497 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_bjdata(InputType && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4497–4506

```
4501 Объявляет — basic_json result;
4502 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4503 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4504 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::bjdata).sax_parse(input_format_t::bjdata, &sdp, strict);
4505 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632200"></a>

## basic_json::from_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4512 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_bjdata(IteratorType first,IteratorType last,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4512–4521

```
4516 Объявляет — basic_json result;
4517 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4518 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4519 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::bjdata).sax_parse(input_format_t::bjdata, &sdp, strict);
4520 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632201"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4527 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_bson(InputType && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4527–4536

```
4531 Объявляет — basic_json result;
4532 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4533 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4534 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::bson).sax_parse(input_format_t::bson, &sdp, strict);
4535 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632202"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4542 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::from_bson(IteratorType first,IteratorType last,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4542–4551

```
4546 Объявляет — basic_json result;
4547 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4548 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4549 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::bson).sax_parse(input_format_t::bson, &sdp, strict);
4550 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632203"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4556 · function

```
basic_json::from_bson(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true)
```

Возвращает результат from_bson с аргументами ptr, ptr + len, strict, allow_exceptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4556–4561

```
4560 Возвращает from_bson(ptr, ptr + len, strict, allow_exceptions)
```

<a id="sym-632204"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4565 · function

```
basic_json::from_bson(detail::span_input_adapter && i,const bool strict=true,const bool allow_exceptions=true)
```

AST · строки 4565–4575

```
4569 Объявляет — basic_json result;
4570 Объявляет — detail::json_sax_dom_parser<basic_json> sdp(result, allow_exceptions);
4571 Объявляет — auto ia = i.get();
4573 Объявляет — const bool res = binary_reader<decltype(ia)>(std::move(ia), input_format_t::bson).sax_parse(input_format_t::bson, &sdp, strict);
4574 Возвращает res ? result : basic_json(value_t::discarded)
```

<a id="sym-632205"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4587 · function

```
reference basic_json::operator [](const json_pointer & ptr)
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4587–4590

```
4589 Возвращает ptr.get_unchecked(this)
```

<a id="sym-632206"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4594 · function

```
basic_json::operator [](const::nlohmann::json_pointer<BasicJsonType> & ptr)
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4594–4597

```
4596 Возвращает ptr.get_unchecked(this)
```

<a id="sym-632207"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4601 · function

```
const_reference basic_json::operator [](const json_pointer & ptr) const
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4601–4604

```
4603 Возвращает ptr.get_unchecked(this)
```

<a id="sym-632208"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4608 · function

```
basic_json::operator [](const::nlohmann::json_pointer<BasicJsonType> & ptr) const
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4608–4611

```
4610 Возвращает ptr.get_unchecked(this)
```

<a id="sym-632209"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4615 · function

```
reference basic_json::at(const json_pointer & ptr)
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4615–4618

```
4617 Возвращает ptr.get_checked(this)
```

<a id="sym-632210"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4622 · function

```
basic_json::at(const::nlohmann::json_pointer<BasicJsonType> & ptr)
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4622–4625

```
4624 Возвращает ptr.get_checked(this)
```

<a id="sym-632211"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4629 · function

```
const_reference basic_json::at(const json_pointer & ptr) const
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4629–4632

```
4631 Возвращает ptr.get_checked(this)
```

<a id="sym-632212"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4636 · function

```
basic_json::at(const::nlohmann::json_pointer<BasicJsonType> & ptr) const
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4636–4639

```
4638 Возвращает ptr.get_checked(this)
```

<a id="sym-632213"></a>

## basic_json::flatten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4643 · function

```
basic_json basic_json::flatten() const
```

AST · строки 4643–4648

```
4645 Объявляет — basic_json result(value_t::object);
4646 Вызывает json_pointer::flatten("", *this, result)
4647 Возвращает result
```

<a id="sym-632214"></a>

## basic_json::unflatten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4652 · function

```
basic_json basic_json::unflatten() const
```

Возвращает результат json_pointer::unflatten с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4652–4655

```
4654 Возвращает json_pointer::unflatten(*this)
```

<a id="sym-632215"></a>

## basic_json::patch_inplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4668 · function

```
void basic_json::patch_inplace(const basic_json & json_patch)
```

AST с фрагментами · строки 4668–4935

```
4670 Объявляет — basic_json& result = *this;
4672 Операция — enum class patch_operations {add, remove, replace, move, copy, test, invalid}
4674 Объявляет — const auto get_op = [](const std::string & op) { if (op == "add") { return patch_operations::add; } if (op == "remove") { return patch_operations::remove; } if (op == "replace") { return patch_operations::replace; } if (op == "move") { return patch_operations::move; } if (op == "copy") { return patch_operations::copy; } if (op == "test") { return patch_operations::test; } return patch_operations::invalid; };
4705 Объявляет — const auto operation_add = [&result](json_pointer & ptr, basic_json val) { // adding to the root of the target document means replacing it if (ptr.empty()) { result = val; return; } // make sure the top element of the pointer exists json_pointer top_pointer = ptr.top(); if (top_pointer != ptr) { result.at(top_pointer); } // get reference to parent of JSON pointer ptr const auto last_path = ptr.back(); ptr.pop_back(); // parent must exist when performing patch add per RFC6902 specs basic_json& parent = result.at(ptr); switch (parent.m_type) { case value_t::null: case value_t::object: { // use operator[] to add value parent[last_path] = val; break; } case value_t::array: { if (last_path == "-") { // special case: append to back parent.push_back(val); } else { const auto idx = json_pointer::template array_index<basic_json_t>(last_path); if (JSON_HEDLEY_UNLIKELY(idx > parent.size())) { // avoid undefined behavior JSON_THROW(out_of_range::create(401, detail::concat("array index ", std::to_string(idx), " is out of range"), &parent)); } // default case: insert add offset parent.insert(parent.begin() + static_cast<difference_type>(idx), val); } break; } // if there exists a parent it cannot be primitive case value_t::string: // LCOV_EXCL_LINE case value_t::boolean: // LCOV_EXCL_LINE case value_t::number_integer: // LCOV_EXCL_LINE case value_t::number_unsigned: // LCOV_EXCL_LINE case value_t::number_float: // LCOV_EXCL_LINE case value_t::binary: // LCOV_EXCL_LINE case value_t::discarded: // LCOV_EXCL_LINE default: // LCOV_EXCL_LINE JSON_ASSERT(false); // NOLINT(cert-dcl03-c,hicpp-static-assert,misc-static-assert) LCOV_EXCL_LINE } };
4773 Объявляет — const auto operation_remove = [this, &result](json_pointer & ptr) { // get reference to parent of JSON pointer ptr const auto last_path = ptr.back(); ptr.pop_back(); basic_json& parent = result.at(ptr); // remove child if (parent.is_object()) { // perform range check auto it = parent.find(last_path); if (JSON_HEDLEY_LIKELY(it != parent.end())) { parent.erase(it); } else { JSON_THROW(out_of_range::create(403, detail::concat("key '", last_path, "' not found"), this)); } } else if (parent.is_array()) { // note erase performs range check parent.erase(json_pointer::template array_index<basic_json_t>(last_path)); } };
4802 Если (JSON_HEDLEY_UNLIKELY(!json_patch.is_array()))
4804   Вызывает JSON_THROW(parse_error::create(104, 0, "JSON patch must be an array of objects", &json_patch))
4808 Перебор — for (const auto& val : json_patch)
4811   Объявляет — const auto get_value = [&val](const std::string & op, const std::string & member, bool string_type) -> basic_json & { // find value auto it = val.m_value.object->find(member); // context-sensitive error message const auto error_msg = (op == "op") ? "operation" : detail::concat("operation '", op, '\''); // check if desired value is present if (JSON_HEDLEY_UNLIKELY(it == val.m_value.object->end())) { // NOLINTNEXTLINE(performance-inefficient-string-concatenation) JSON_THROW(parse_error::create(105, 0, detail::concat(error_msg, " must have member '", member, "'"), &val)); } // check if result is of type string if (JSON_HEDLEY_UNLIKELY(string_type && !it->second.is_string())) { // NOLINTNEXTLINE(performance-inefficient-string-concatenation) JSON_THROW(parse_error::create(105, 0, detail::concat(error_msg, " must have string member '", member, "'"), &val)); } // no error: return value return it->second; };
4840   Если (JSON_HEDLEY_UNLIKELY(!val.is_object()))
4842     Вызывает JSON_THROW(parse_error::create(104, 0, "JSON patch must be an array of objects", &val))
4846   Объявляет — const auto op = get_value("op", "op", true).template get<std::string>();
4847   Объявляет — const auto path = get_value(op, "path", true).template get<std::string>();
4848   Объявляет — json_pointer ptr(path);
4850   Выбор ветви — switch (get_op(op))
4852     Ветка patch_operations::add
4854       Вызывает operation_add(ptr, get_value("add", "value", false))
4855       Выходит из ближайшего цикла или switch — break;
4858     Ветка patch_operations::remove
4860       Вызывает operation_remove(ptr)
4861       Выходит из ближайшего цикла или switch — break;
4864     Ветка patch_operations::replace
4867       Записывает в result.at(ptr) значение get_value("replace", "value", false)
4868       Выходит из ближайшего цикла или switch — break;
4871     Ветка patch_operations::move
4873       Объявляет — const auto from_path = get_value("move", "from", true).template get<std::string>();
4874       Объявляет — json_pointer from_ptr(from_path);
4877       Объявляет — basic_json v = result.at(from_ptr);
4883       Вызывает operation_remove(from_ptr)
4884       Вызывает operation_add(ptr, v)
4885       Выходит из ближайшего цикла или switch — break;
4888     Ветка patch_operations::copy
4890       Объявляет — const auto from_path = get_value("copy", "from", true).template get<std::string>();
4891       Объявляет — const json_pointer from_ptr(from_path);
4894       Объявляет — basic_json v = result.at(from_ptr);
4899       Вызывает operation_add(ptr, v)
4900       Выходит из ближайшего цикла или switch — break;
4903     Ветка patch_operations::test
4905       Объявляет — bool success = false;
4906       Операция — JSON_TRY { // check if "value" matches the one at "path" // the "path" location must exist - use at() success = (result.at(ptr) == get_value("test", "value", false))
4912       Фрагмент с неоднозначным синтаксисом — JSON_INTERNAL_CATCH (out_of_range&) { // ignore out of range errors: success remains false } // throw an exception if test fails if (JSON_HEDLEY_UNLIKELY(!success)) { JSON_THROW(other_error::create(501, detail::concat("unsuccessful: ", val.dump()), &val)); }
4923       Выходит из ближайшего цикла или switch — break;
4926   Ветка patch_operations::invalid
4927   Ветка default
4931     Вызывает JSON_THROW(parse_error::create(105, 0, detail::concat("operation value '", op, "' is invalid"), &val))
```

<a id="sym-632216"></a>

## basic_json::patch_inplace::__anonee1890180402

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4675 · function

```
basic_json::patch_inplace::__anonee1890180402(const std::string & op)
```

Лямбда AST · строки 4675–4702

```
4674 Захват лямбды — []
4676 Если (op == "add")
4678   Возвращает patch_operations::add
4680 Если (op == "remove")
4682   Возвращает patch_operations::remove
4684 Если (op == "replace")
4686   Возвращает patch_operations::replace
4688 Если (op == "move")
4690   Возвращает patch_operations::move
4692 Если (op == "copy")
4694   Возвращает patch_operations::copy
4696 Если (op == "test")
4698   Возвращает patch_operations::test
4701 Возвращает patch_operations::invalid
```

<a id="sym-632217"></a>

## basic_json::patch_inplace::__anonee1890180502

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4706 · function

```
basic_json::patch_inplace::__anonee1890180502(json_pointer & ptr, basic_json val)
```

Лямбда AST · строки 4706–4770

```
4705 Захват лямбды — [&result]
4708 Если (ptr.empty())
4710   Записывает в result значение val
4711   Завершает вызов без значения
4715 Объявляет — json_pointer top_pointer = ptr.top();
4716 Если (top_pointer != ptr)
4718   Вызывает result.at(top_pointer)
4722 Объявляет — const auto last_path = ptr.back();
4723 Вызывает ptr.pop_back()
4725 Объявляет — basic_json& parent = result.at(ptr);
4727 Выбор ветви — switch (parent.m_type)
4729   Ветка value_t::null
4730   Ветка value_t::object
4733     Записывает в parent[last_path] значение val
4734     Выходит из ближайшего цикла или switch — break;
4737   Ветка value_t::array
4739     Если (last_path == "-")
4742       Вызывает parent.push_back(val)
4744     Иначе
4746       Объявляет — const auto idx = json_pointer::template array_index<basic_json_t>(last_path);
4747       Если (JSON_HEDLEY_UNLIKELY(idx > parent.size()))
4750         Вызывает JSON_THROW(out_of_range::create(401, detail::concat("array index ", std::to_string(idx), " is out of range"), &parent))
4754       Вызывает parent.insert(parent.begin() + static_cast<difference_type>(idx), val)
4756     Выходит из ближайшего цикла или switch — break;
4760   Ветка value_t::string
4761   Ветка value_t::boolean
4762   Ветка value_t::number_integer
4763   Ветка value_t::number_unsigned
4764   Ветка value_t::number_float
4765   Ветка value_t::binary
4766   Ветка value_t::discarded
4767   Ветка default
4768     Вызывает JSON_ASSERT(false)
```

<a id="sym-632218"></a>

## basic_json::patch_inplace::__anonee1890180602

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4774 · function

```
basic_json::patch_inplace::__anonee1890180602(json_pointer & ptr)
```

Лямбда AST · строки 4774–4799

```
4773 Захват лямбды — [this, &result]
4776 Объявляет — const auto last_path = ptr.back();
4777 Вызывает ptr.pop_back()
4778 Объявляет — basic_json& parent = result.at(ptr);
4781 Если (parent.is_object())
4784   Объявляет — auto it = parent.find(last_path);
4785   Если (JSON_HEDLEY_LIKELY(it != parent.end()))
4787     Вызывает parent.erase(it)
4789   Иначе
4791     Вызывает JSON_THROW(out_of_range::create(403, detail::concat("key '", last_path, "' not found"), this))
4794 Иначе
4794   Если (parent.is_array())
4797     Вызывает parent.erase(json_pointer::template array_index<basic_json_t>(last_path))
```

<a id="sym-632219"></a>

## basic_json::patch_inplace::__anonee1890180702

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4814 · function

```
basic_json & basic_json::patch_inplace::__anonee1890180702(const std::string & op, const std::string & member, bool string_type)
```

Лямбда AST · строки 4814–4837

```
4811 Захват лямбды — [&val]
4816 Объявляет — auto it = val.m_value.object->find(member);
4819 Объявляет — const auto error_msg = (op == "op") ? "operation" : detail::concat("operation '", op, '\'');
4822 Если (JSON_HEDLEY_UNLIKELY(it == val.m_value.object->end()))
4825   Вызывает JSON_THROW(parse_error::create(105, 0, detail::concat(error_msg, " must have member '", member, "'"), &val))
4829 Если (JSON_HEDLEY_UNLIKELY(string_type && !it->second.is_string()))
4832   Вызывает JSON_THROW(parse_error::create(105, 0, detail::concat(error_msg, " must have string member '", member, "'"), &val))
4836 Возвращает it->second
```

<a id="sym-632220"></a>

## basic_json::patch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4939 · function

```
basic_json basic_json::patch(const basic_json & json_patch) const
```

AST · строки 4939–4944

```
4941 Объявляет — basic_json result = *this;
4942 Вызывает result.patch_inplace(json_patch)
4943 Возвращает result
```

<a id="sym-632221"></a>

## basic_json::diff

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 4949 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::diff(const basic_json & source,const basic_json & target,const std::string & path="")
```

AST · строки 4949–5079

```
4953 Объявляет — basic_json result(value_t::array);
4956 Если (source == target)
4958   Возвращает result
4961 Если (source.type() != target.type())
4964   Вызывает result.push_back( { {"op", "replace"}, {"path", path}, {"value", target} })
4968   Возвращает result
4971 Выбор ветви — switch (source.type())
4973   Ветка value_t::array
4976     Объявляет — std::size_t i = 0;
4977     Цикл с условием — while (i < source.size() && i < target.size())
4980       Объявляет — auto temp_diff = diff(source[i], target[i], detail::concat(path, '/', std::to_string(i)));
4981       Вызывает result.insert(result.end(), temp_diff.begin(), temp_diff.end())
4982       Операция — ++i
4989     Объявляет — const auto end_index = static_cast<difference_type>(result.size());
4990     Цикл с условием — while (i < source.size())
4994       Вызывает result.insert(result.begin() + end_index, object( { {"op", "remove"}, {"path", detail::concat(path, '/', std::to_string(i))} }))
4999       Операция — ++i
5003     Цикл с условием — while (i < target.size())
5005       Вызывает result.push_back( { {"op", "add"}, {"path", detail::concat(path, "/-")}, {"value", target[i]} })
5011       Операция — ++i
5014     Выходит из ближайшего цикла или switch — break;
5017   Ветка value_t::object
5020     Цикл — for (auto it = source.cbegin(); it != source.cend(); ++it)
5023       Объявляет — const auto path_key = detail::concat(path, '/', detail::escape(it.key()));
5025       Если (target.find(it.key()) != target.end())
5028         Объявляет — auto temp_diff = diff(it.value(), target[it.key()], path_key);
5029         Вызывает result.insert(result.end(), temp_diff.begin(), temp_diff.end())
5031       Иначе
5034         Вызывает result.push_back(object( { {"op", "remove"}, {"path", path_key} }))
5042     Цикл — for (auto it = target.cbegin(); it != target.cend(); ++it)
5044       Если (source.find(it.key()) == source.end())
5047         Объявляет — const auto path_key = detail::concat(path, '/', detail::escape(it.key()));
5048         Вызывает result.push_back( { {"op", "add"}, {"path", path_key}, {"value", it.value()} })
5056     Выходит из ближайшего цикла или switch — break;
5059   Ветка value_t::null
5060   Ветка value_t::string
5061   Ветка value_t::boolean
5062   Ветка value_t::number_integer
5063   Ветка value_t::number_unsigned
5064   Ветка value_t::number_float
5065   Ветка value_t::binary
5066   Ветка value_t::discarded
5067   Ветка default
5070     Вызывает result.push_back( { {"op", "replace"}, {"path", path}, {"value", target} })
5074     Выходит из ближайшего цикла или switch — break;
5078 Возвращает result
```

<a id="sym-632222"></a>

## basic_json::merge_patch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5091 · function

```
void basic_json::merge_patch(const basic_json & apply_patch)
```

AST с фрагментами · строки 5091–5115

```
5093 Если (apply_patch.is_object())
5095   Если (!is_object())
5097     Записывает в *this значение object()
5099   Цикл — for (auto it = apply_patch.begin(); it != apply_patch.end(); ++it)
5101     Если (it.value().is_null())
5103       Вызывает erase(it.key())
5105     Иначе
5107       Фрагмент с неоднозначным синтаксисом — operator[](it.key()).
5107       Вызывает merge_patch(it.value())
5111 Иначе
5113   Записывает в *this значение apply_patch
```

<a id="sym-632223"></a>

## to_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5123 · function

```
NLOHMANN_BASIC_JSON_TPL_DECLARATION std::string to_string(const NLOHMANN_BASIC_JSON_TPL & j)
```

Возвращает результат j.dump без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5123–5126

```
5125 Возвращает j.dump()
```

<a id="sym-632224"></a>

## literals::json_literals::operator ""_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5136 · function

```
literals::json_literals::operator ""_json(const char * s,std::size_t n)
```

Возвращает результат nlohmann::json::parse с аргументами s, s + n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5136–5139

```
5138 Возвращает nlohmann::json::parse(s, s + n)
```

<a id="sym-632225"></a>

## literals::json_literals::operator ""_json_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5144 · function

```
literals::json_literals::operator ""_json_pointer(const char * s,std::size_t n)
```

AST · строки 5144–5147

```
5146 Возвращает nlohmann::json::json_pointer(std::string(s, n))
```

<a id="sym-632226"></a>

## std::hash::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5165 · function

```
std::size_t std::hash::operator ()(const nlohmann::NLOHMANN_BASIC_JSON_TPL & j) const
```

Возвращает результат nlohmann::detail::hash с аргументами j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5165–5168

```
5167 Возвращает nlohmann::detail::hash(j)
```

<a id="sym-632227"></a>

## std::less::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5179 · function

```
bool std::less::operator ()(::nlohmann::detail::value_t lhs,::nlohmann::detail::value_t rhs) const
```

AST · строки 5179–5187

```
5182 Ветка препроцессора — #if JSON_HAS_THREE_WAY_COMPARISON
5183   Возвращает std::is_lt(lhs <=> rhs)
5184   Ветка препроцессора — #else
5185     Возвращает ::nlohmann::detail::operator<(lhs, rhs)
```

<a id="sym-632228"></a>

## std::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/json.hpp, строка 5196 · function

```
NLOHMANN_BASIC_JSON_TPL_DECLARATION void std::swap(nlohmann::NLOHMANN_BASIC_JSON_TPL & j1,nlohmann::NLOHMANN_BASIC_JSON_TPL & j2)
```

Передаёт управление j1.swap с аргументами j2. Сам вызов записан как отдельная инструкция.

AST · строки 5196–5201

```
5200 Вызывает j1.swap(j2)
```

<a id="sym-632229"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 46 · function

```
ordered_map::ordered_map()
```

AST · строки 46–46

```
46 Инициализирует — : Container{}
46 Пустое тело функции.
```

<a id="sym-632230"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 47 · function

```
ordered_map::ordered_map(const Allocator & alloc)
```

AST · строки 47–47

```
47 Инициализирует — : Container{alloc}
47 Пустое тело функции.
```

<a id="sym-632231"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 49 · function

```
ordered_map::ordered_map(It first,It last,const Allocator & alloc=Allocator ())
```

AST · строки 49–50

```
50 Инициализирует — : Container{first, last, alloc}
50 Пустое тело функции.
```

<a id="sym-632232"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 51 · function

```
ordered_map::ordered_map(std::initializer_list<value_type> init,const Allocator & alloc=Allocator ())
```

AST · строки 51–52

```
52 Инициализирует — : Container{init, alloc}
52 Пустое тело функции.
```

<a id="sym-632233"></a>

## ordered_map::emplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 54 · function

```
std::pair<iterator,bool> ordered_map::emplace(const key_type & key,T && t)
```

AST · строки 54–65

```
56 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
58   Если (m_compare(it->first, key))
60     Возвращает {it, false}
63 Вызывает Container::emplace_back(key, std::forward<T>(t))
64 Возвращает {std::prev(this->end()), true}
```

<a id="sym-632234"></a>

## ordered_map::emplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 69 · function

```
std::pair<iterator,bool> ordered_map::emplace(KeyType && key,T && t)
```

AST · строки 69–80

```
71 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
73   Если (m_compare(it->first, key))
75     Возвращает {it, false}
78 Вызывает Container::emplace_back(std::forward<KeyType>(key), std::forward<T>(t))
79 Возвращает {std::prev(this->end()), true}
```

<a id="sym-632235"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 82 · function

```
T & ordered_map::operator [](const key_type & key)
```

Границы Ctags · строки 82–85

```
84 Возвращает emplace(key, T{}).first->second
```

<a id="sym-632236"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 89 · function

```
T & ordered_map::operator [](KeyType && key)
```

Границы Ctags · строки 89–92

```
91 Возвращает emplace(std::forward<KeyType>(key), T{}).first->second
```

<a id="sym-632237"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 94 · function

```
const T & ordered_map::operator [](const key_type & key) const
```

Возвращает результат at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–97

```
96 Возвращает at(key)
```

<a id="sym-632238"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 101 · function

```
const T & ordered_map::operator [](KeyType && key) const
```

Границы Ctags · строки 101–104

```
103 Возвращает at(std::forward<KeyType>(key))
```

<a id="sym-632239"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 106 · function

```
T & ordered_map::at(const key_type & key)
```

Границы Ctags · строки 106–117

```
108 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
110   Если (m_compare(it->first, key))
112     Возвращает it->second
116 Вызывает JSON_THROW(std::out_of_range("key not found"))
```

<a id="sym-632240"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 121 · function

```
T & ordered_map::at(KeyType && key)
```

Границы Ctags · строки 121–132

```
123 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
125   Если (m_compare(it->first, key))
127     Возвращает it->second
131 Вызывает JSON_THROW(std::out_of_range("key not found"))
```

<a id="sym-632241"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 134 · function

```
const T & ordered_map::at(const key_type & key) const
```

Границы Ctags · строки 134–145

```
136 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
138   Если (m_compare(it->first, key))
140     Возвращает it->second
144 Вызывает JSON_THROW(std::out_of_range("key not found"))
```

<a id="sym-632242"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 149 · function

```
const T & ordered_map::at(KeyType && key) const
```

Границы Ctags · строки 149–160

```
151 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
153   Если (m_compare(it->first, key))
155     Возвращает it->second
159 Вызывает JSON_THROW(std::out_of_range("key not found"))
```

<a id="sym-632243"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 162 · function

```
size_type ordered_map::erase(const key_type & key)
```

AST · строки 162–179

```
164 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
166   Если (m_compare(it->first, key))
169     Цикл — for (auto next = it; ++next != this->end(); ++it)
171       Вызывает it->~value_type()
172       Операция — new (&*it) value_type{std::move(*next)}
174     Вызывает Container::pop_back()
175     Возвращает 1
178 Возвращает 0
```

<a id="sym-632244"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 183 · function

```
size_type ordered_map::erase(KeyType && key)
```

AST · строки 183–200

```
185 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
187   Если (m_compare(it->first, key))
190     Цикл — for (auto next = it; ++next != this->end(); ++it)
192       Вызывает it->~value_type()
193       Операция — new (&*it) value_type{std::move(*next)}
195     Вызывает Container::pop_back()
196     Возвращает 1
199 Возвращает 0
```

<a id="sym-632245"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 202 · function

```
iterator ordered_map::erase(iterator pos)
```

AST · строки 202–205

```
204 Возвращает erase(pos, std::next(pos))
```

<a id="sym-632246"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 207 · function

```
iterator ordered_map::erase(iterator first,iterator last)
```

AST · строки 207–258

```
209 Если (first == last)
211   Возвращает first
214 Объявляет — const auto elements_affected = std::distance(first, last);
215 Объявляет — const auto offset = std::distance(Container::begin(), first);
237 Цикл — for (auto it = first; std::next(it, elements_affected) != Container::end(); ++it)
239   Вызывает it->~value_type()
240   Операция — new (&*it) value_type{std::move(*std::next(it, elements_affected))}
248 Вызывает Container::resize(this->size() - static_cast<size_type>(elements_affected))
257 Возвращает Container::begin() + offset
```

<a id="sym-632247"></a>

## ordered_map::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 260 · function

```
size_type ordered_map::count(const key_type & key) const
```

AST · строки 260–270

```
262 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
264   Если (m_compare(it->first, key))
266     Возвращает 1
269 Возвращает 0
```

<a id="sym-632248"></a>

## ordered_map::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 274 · function

```
size_type ordered_map::count(KeyType && key) const
```

AST · строки 274–284

```
276 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
278   Если (m_compare(it->first, key))
280     Возвращает 1
283 Возвращает 0
```

<a id="sym-632249"></a>

## ordered_map::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 286 · function

```
iterator ordered_map::find(const key_type & key)
```

AST · строки 286–296

```
288 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
290   Если (m_compare(it->first, key))
292     Возвращает it
295 Возвращает Container::end()
```

<a id="sym-632250"></a>

## ordered_map::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 300 · function

```
iterator ordered_map::find(KeyType && key)
```

AST · строки 300–310

```
302 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
304   Если (m_compare(it->first, key))
306     Возвращает it
309 Возвращает Container::end()
```

<a id="sym-632251"></a>

## ordered_map::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 312 · function

```
const_iterator ordered_map::find(const key_type & key) const
```

AST · строки 312–322

```
314 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
316   Если (m_compare(it->first, key))
318     Возвращает it
321 Возвращает Container::end()
```

<a id="sym-632252"></a>

## ordered_map::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 324 · function

```
std::pair<iterator,bool> ordered_map::insert(value_type && value)
```

AST · строки 324–327

```
326 Возвращает emplace(value.first, std::move(value.second))
```

<a id="sym-632253"></a>

## ordered_map::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 329 · function

```
std::pair<iterator,bool> ordered_map::insert(const value_type & value)
```

AST · строки 329–340

```
331 Цикл — for (auto it = this->begin(); it != this->end(); ++it)
333   Если (m_compare(it->first, value.first))
335     Возвращает {it, false}
338 Вызывает Container::push_back(value)
339 Возвращает {--this->end(), true}
```

<a id="sym-632254"></a>

## ordered_map::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/nlohmann/ordered_map.hpp, строка 347 · function

```
void ordered_map::insert(InputIt first,InputIt last)
```

AST · строки 347–353

```
349 Цикл — for (auto it = first; it != last; ++it)
351   Вызывает insert(*it)
```

<a id="sym-632255"></a>

## proj_context_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 378 · prototype

```
PJ_CONTEXT PROJ_DLL * proj_context_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-632256"></a>

## proj_context_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 379 · prototype

```
PJ_CONTEXT PROJ_DLL * proj_context_destroy(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632257"></a>

## proj_context_clone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 380 · prototype

```
PJ_CONTEXT PROJ_DLL * proj_context_clone(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632258"></a>

## proj_context_set_file_finder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 386 · prototype

```
void PROJ_DLL proj_context_set_file_finder(PJ_CONTEXT * ctx,proj_file_finder finder,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-632259"></a>

## proj_context_set_search_paths

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 387 · prototype

```
void PROJ_DLL proj_context_set_search_paths(PJ_CONTEXT * ctx,int count_paths,const char * const * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-632260"></a>

## proj_context_set_ca_bundle_path

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 388 · prototype

```
void PROJ_DLL proj_context_set_ca_bundle_path(PJ_CONTEXT * ctx,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-632261"></a>

## proj_context_use_proj4_init_rules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 390 · prototype

```
void PROJ_DLL proj_context_use_proj4_init_rules(PJ_CONTEXT * ctx,int enable)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632262"></a>

## proj_context_get_use_proj4_init_rules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 391 · prototype

```
int PROJ_DLL proj_context_get_use_proj4_init_rules(PJ_CONTEXT * ctx,int from_legacy_code_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-632263"></a>

## proj_context_set_fileapi

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 449 · prototype

```
int PROJ_DLL proj_context_set_fileapi(PJ_CONTEXT * ctx,const PROJ_FILE_API * fileapi,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-632264"></a>

## proj_context_set_sqlite3_vfs_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 452 · prototype

```
void PROJ_DLL proj_context_set_sqlite3_vfs_name(PJ_CONTEXT * ctx,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-632265"></a>

## proj_context_set_network_callbacks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 519 · prototype

```
int PROJ_DLL proj_context_set_network_callbacks(PJ_CONTEXT * ctx,proj_network_open_cbk_type open_cbk,proj_network_close_cbk_type close_cbk,proj_network_get_header_value_cbk_type get_header_value_cbk,proj_network_read_range_type read_range_cbk,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-632266"></a>

## proj_context_set_enable_network

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 527 · prototype

```
int PROJ_DLL proj_context_set_enable_network(PJ_CONTEXT * ctx,int enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-632267"></a>

## proj_context_is_network_enabled

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 530 · prototype

```
int PROJ_DLL proj_context_is_network_enabled(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632268"></a>

## proj_context_set_url_endpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 532 · prototype

```
void PROJ_DLL proj_context_set_url_endpoint(PJ_CONTEXT * ctx,const char * url)
```

Реализация для этой записи пока не установлена.

<a id="sym-632269"></a>

## proj_context_get_url_endpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 534 · prototype

```
const char PROJ_DLL * proj_context_get_url_endpoint(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632270"></a>

## proj_context_get_user_writable_directory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 536 · prototype

```
const char PROJ_DLL * proj_context_get_user_writable_directory(PJ_CONTEXT * ctx,int create)
```

Реализация для этой записи пока не установлена.

<a id="sym-632271"></a>

## proj_grid_cache_set_enable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 538 · prototype

```
void PROJ_DLL proj_grid_cache_set_enable(PJ_CONTEXT * ctx,int enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-632272"></a>

## proj_grid_cache_set_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 540 · prototype

```
void PROJ_DLL proj_grid_cache_set_filename(PJ_CONTEXT * ctx,const char * fullname)
```

Реализация для этой записи пока не установлена.

<a id="sym-632273"></a>

## proj_grid_cache_set_max_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 542 · prototype

```
void PROJ_DLL proj_grid_cache_set_max_size(PJ_CONTEXT * ctx,int max_size_MB)
```

Реализация для этой записи пока не установлена.

<a id="sym-632274"></a>

## proj_grid_cache_set_ttl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 544 · prototype

```
void PROJ_DLL proj_grid_cache_set_ttl(PJ_CONTEXT * ctx,int ttl_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-632275"></a>

## proj_grid_cache_clear

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 546 · prototype

```
void PROJ_DLL proj_grid_cache_clear(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632276"></a>

## proj_is_download_needed

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 548 · prototype

```
int PROJ_DLL proj_is_download_needed(PJ_CONTEXT * ctx,const char * url_or_filename,int ignore_ttl_setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-632277"></a>

## proj_download_file

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 551 · prototype

```
int PROJ_DLL proj_download_file(PJ_CONTEXT * ctx,const char * url_or_filename,int ignore_ttl_setting,int (* progress_cbk)(PJ_CONTEXT *,double pct,void * user_data),void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-632278"></a>

## proj_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 560 · prototype

```
PJ PROJ_DLL * proj_create(PJ_CONTEXT * ctx,const char * definition)
```

Комментарий исходника

```
Manage the transformation definition object PJ
```

<a id="sym-632279"></a>

## proj_create_argv

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 561 · prototype

```
PJ PROJ_DLL * proj_create_argv(PJ_CONTEXT * ctx,int argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-632280"></a>

## proj_create_crs_to_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 562 · prototype

```
PJ PROJ_DLL * proj_create_crs_to_crs(PJ_CONTEXT * ctx,const char * source_crs,const char * target_crs,PJ_AREA * area)
```

Реализация для этой записи пока не установлена.

<a id="sym-632281"></a>

## proj_create_crs_to_crs_from_pj

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 563 · prototype

```
PJ PROJ_DLL * proj_create_crs_to_crs_from_pj(PJ_CONTEXT * ctx,const PJ * source_crs,const PJ * target_crs,PJ_AREA * area,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632282"></a>

## proj_normalize_for_visualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 569 · prototype

```
PJ PROJ_DLL * proj_normalize_for_visualization(PJ_CONTEXT * ctx,const PJ * obj)
```

Комментарий исходника

```
! @endcond
```

<a id="sym-632283"></a>

## proj_assign_context

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 571 · prototype

```
void PROJ_DLL proj_assign_context(PJ * pj,PJ_CONTEXT * ctx)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632284"></a>

## proj_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 572 · prototype

```
PJ PROJ_DLL * proj_destroy(PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-632285"></a>

## proj_area_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 575 · prototype

```
PJ_AREA PROJ_DLL * proj_area_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-632286"></a>

## proj_area_set_bbox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 576 · prototype

```
void PROJ_DLL proj_area_set_bbox(PJ_AREA * area,double west_lon_degree,double south_lat_degree,double east_lon_degree,double north_lat_degree)
```

Реализация для этой записи пока не установлена.

<a id="sym-632287"></a>

## proj_area_set_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 581 · prototype

```
void PROJ_DLL proj_area_set_name(PJ_AREA * area,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-632288"></a>

## proj_area_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 582 · prototype

```
void PROJ_DLL proj_area_destroy(PJ_AREA * area)
```

Реализация для этой записи пока не установлена.

<a id="sym-632289"></a>

## proj_angular_input

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 593 · prototype

```
int PROJ_DLL proj_angular_input(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-632290"></a>

## proj_angular_output

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 594 · prototype

```
int PROJ_DLL proj_angular_output(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-632291"></a>

## proj_degree_input

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 596 · prototype

```
int PROJ_DLL proj_degree_input(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-632292"></a>

## proj_degree_output

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 597 · prototype

```
int PROJ_DLL proj_degree_output(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-632293"></a>

## proj_trans

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 599 · prototype

```
PJ_COORD PROJ_DLL proj_trans(PJ * P,PJ_DIRECTION direction,PJ_COORD coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-632294"></a>

## proj_trans_get_last_used_operation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 600 · prototype

```
PJ PROJ_DLL * proj_trans_get_last_used_operation(PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-632295"></a>

## proj_trans_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 601 · prototype

```
int PROJ_DLL proj_trans_array(PJ * P,PJ_DIRECTION direction,size_t n,PJ_COORD * coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-632296"></a>

## proj_trans_generic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 602 · prototype

```
size_t PROJ_DLL proj_trans_generic(PJ * P,PJ_DIRECTION direction,double * x,size_t sx,size_t nx,double * y,size_t sy,size_t ny,double * z,size_t sz,size_t nz,double * t,size_t st,size_t nt)
```

Реализация для этой записи пока не установлена.

<a id="sym-632297"></a>

## proj_trans_bounds

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 611 · prototype

```
int PROJ_DLL proj_trans_bounds(PJ_CONTEXT * context,PJ * P,PJ_DIRECTION direction,double xmin,double ymin,double xmax,double ymax,double * out_xmin,double * out_ymin,double * out_xmax,double * out_ymax,int densify_pts)
```

Комментарий исходника

```
! @endcond
```

<a id="sym-632298"></a>

## proj_coord

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 628 · prototype

```
PJ_COORD PROJ_DLL proj_coord(double x,double y,double z,double t)
```

Комментарий исходника

```
Initializers
```

<a id="sym-632299"></a>

## proj_roundtrip

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 631 · prototype

```
double PROJ_DLL proj_roundtrip(PJ * P,PJ_DIRECTION direction,int n,PJ_COORD * coord)
```

Комментарий исходника

```
Measure internal consistency - in forward or inverse direction
```

<a id="sym-632300"></a>

## proj_lp_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 634 · prototype

```
double PROJ_DLL proj_lp_dist(const PJ * P,PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Geodesic distance between two points with angular 2D coordinates
```

<a id="sym-632301"></a>

## proj_lpz_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 637 · prototype

```
double PROJ_DLL proj_lpz_dist(const PJ * P,PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
The geodesic distance AND the vertical offset
```

<a id="sym-632302"></a>

## proj_xy_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 640 · prototype

```
double PROJ_DLL proj_xy_dist(PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Euclidean distance between two points with linear 2D coordinates
```

<a id="sym-632303"></a>

## proj_xyz_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 643 · prototype

```
double PROJ_DLL proj_xyz_dist(PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Euclidean distance between two points with linear 3D coordinates
```

<a id="sym-632304"></a>

## proj_geod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 646 · prototype

```
PJ_COORD PROJ_DLL proj_geod(const PJ * P,PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Geodesic distance (in meter) + fwd and rev azimuth between two points on the ellipsoid
```

<a id="sym-632305"></a>

## proj_context_errno

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 677 · prototype

```
int PROJ_DLL proj_context_errno(PJ_CONTEXT * ctx)
```

Комментарий исходника

```
Set or read error level
```

<a id="sym-632306"></a>

## proj_errno

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 678 · prototype

```
int PROJ_DLL proj_errno(const PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-632307"></a>

## proj_errno_set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 679 · prototype

```
int PROJ_DLL proj_errno_set(const PJ * P,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-632308"></a>

## proj_errno_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 680 · prototype

```
int PROJ_DLL proj_errno_reset(const PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-632309"></a>

## proj_errno_restore

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 681 · prototype

```
int PROJ_DLL proj_errno_restore(const PJ * P,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-632310"></a>

## proj_errno_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 682 · prototype

```
const char PROJ_DLL * proj_errno_string(int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-632311"></a>

## proj_context_errno_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 683 · prototype

```
const char PROJ_DLL * proj_context_errno_string(PJ_CONTEXT * ctx,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-632312"></a>

## proj_log_level

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 685 · prototype

```
PJ_LOG_LEVEL PROJ_DLL proj_log_level(PJ_CONTEXT * ctx,PJ_LOG_LEVEL log_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-632313"></a>

## proj_log_func

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 686 · prototype

```
void PROJ_DLL proj_log_func(PJ_CONTEXT * ctx,void * app_data,PJ_LOG_FUNCTION logf)
```

Реализация для этой записи пока не установлена.

<a id="sym-632314"></a>

## proj_factors

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 689 · prototype

```
PJ_FACTORS PROJ_DLL proj_factors(PJ * P,PJ_COORD lp)
```

Комментарий исходника

```
Scaling and angular distortion factors
```

<a id="sym-632315"></a>

## proj_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 692 · prototype

```
PJ_INFO PROJ_DLL proj_info(void)
```

Комментарий исходника

```
Info functions - get information about various PROJ.4 entities
```

<a id="sym-632316"></a>

## proj_pj_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 693 · prototype

```
PJ_PROJ_INFO PROJ_DLL proj_pj_info(PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-632317"></a>

## proj_grid_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 694 · prototype

```
PJ_GRID_INFO PROJ_DLL proj_grid_info(const char * gridname)
```

Реализация для этой записи пока не установлена.

<a id="sym-632318"></a>

## proj_init_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 695 · prototype

```
PJ_INIT_INFO PROJ_DLL proj_init_info(const char * initname)
```

Реализация для этой записи пока не установлена.

<a id="sym-632319"></a>

## proj_list_operations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 699 · prototype

```
const PJ_OPERATIONS PROJ_DLL * proj_list_operations(void)
```

Комментарий исходника

```
Get lists of operations, ellipsoids, units and prime meridians.
```

<a id="sym-632320"></a>

## proj_list_ellps

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 700 · prototype

```
const PJ_ELLPS PROJ_DLL * proj_list_ellps(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-632321"></a>

## proj_list_prime_meridians

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 703 · prototype

```
const PJ_PRIME_MERIDIANS PROJ_DLL * proj_list_prime_meridians(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-632322"></a>

## proj_torad

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 708 · prototype

```
double PROJ_DLL proj_torad(double angle_in_degrees)
```

Комментарий исходника

```
angular units expected by classical proj, and by Charles Karney's geodesics subsystem
```

<a id="sym-632323"></a>

## proj_todeg

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 709 · prototype

```
double PROJ_DLL proj_todeg(double angle_in_radians)
```

Реализация для этой записи пока не установлена.

<a id="sym-632324"></a>

## proj_dmstor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 711 · prototype

```
double PROJ_DLL proj_dmstor(const char * is,char ** rs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632325"></a>

## proj_rtodms

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 712 · prototype

```
char PROJ_DLL * proj_rtodms(char * s,double r,int pos,int neg)
```

Реализация для этой записи пока не установлена.

<a id="sym-632326"></a>

## proj_cleanup

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 714 · prototype

```
void PROJ_DLL proj_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-632327"></a>

## proj_string_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1094 · prototype

```
void PROJ_DLL proj_string_list_destroy(PROJ_STRING_LIST list)
```

Реализация для этой записи пока не установлена.

<a id="sym-632328"></a>

## proj_context_set_autoclose_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1096 · prototype

```
void PROJ_DLL proj_context_set_autoclose_database(PJ_CONTEXT * ctx,int autoclose)
```

Реализация для этой записи пока не установлена.

<a id="sym-632329"></a>

## proj_context_set_database_path

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1099 · prototype

```
int PROJ_DLL proj_context_set_database_path(PJ_CONTEXT * ctx,const char * dbPath,const char * const * auxDbPaths,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632330"></a>

## proj_context_get_database_path

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1104 · prototype

```
const char PROJ_DLL * proj_context_get_database_path(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632331"></a>

## proj_context_get_database_metadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1106 · prototype

```
const char PROJ_DLL * proj_context_get_database_metadata(PJ_CONTEXT * ctx,const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-632332"></a>

## proj_context_get_database_structure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1109 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_context_get_database_structure(PJ_CONTEXT * ctx,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632333"></a>

## proj_context_guess_wkt_dialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1113 · prototype

```
PJ_GUESSED_WKT_DIALECT PROJ_DLL proj_context_guess_wkt_dialect(PJ_CONTEXT * ctx,const char * wkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-632334"></a>

## proj_create_from_wkt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1116 · prototype

```
PJ PROJ_DLL * proj_create_from_wkt(PJ_CONTEXT * ctx,const char * wkt,const char * const * options,PROJ_STRING_LIST * out_warnings,PROJ_STRING_LIST * out_grammar_errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-632335"></a>

## proj_create_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1121 · prototype

```
PJ PROJ_DLL * proj_create_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * code,PJ_CATEGORY category,int usePROJAlternativeGridNames,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632336"></a>

## proj_uom_get_info_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1128 · prototype

```
int PROJ_DLL proj_uom_get_info_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * code,const char ** out_name,double * out_conv_factor,const char ** out_category)
```

Реализация для этой записи пока не установлена.

<a id="sym-632337"></a>

## proj_grid_get_info_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1135 · prototype

```
int PROJ_DLL proj_grid_get_info_from_database(PJ_CONTEXT * ctx,const char * grid_name,const char ** out_full_name,const char ** out_package_name,const char ** out_url,int * out_direct_download,int * out_open_license,int * out_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-632338"></a>

## proj_clone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1144 · prototype

```
PJ PROJ_DLL * proj_clone(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632339"></a>

## proj_create_from_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1146 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_create_from_name(PJ_CONTEXT * ctx,const char * auth_name,const char * searchedName,const PJ_TYPE * types,size_t typesCount,int approximateMatch,size_t limitResultCount,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632340"></a>

## proj_get_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1155 · prototype

```
PJ_TYPE PROJ_DLL proj_get_type(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632341"></a>

## proj_is_deprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1157 · prototype

```
int PROJ_DLL proj_is_deprecated(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632342"></a>

## proj_get_non_deprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1159 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_get_non_deprecated(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632343"></a>

## proj_is_equivalent_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1162 · prototype

```
int PROJ_DLL proj_is_equivalent_to(const PJ * obj,const PJ * other,PJ_COMPARISON_CRITERION criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-632344"></a>

## proj_is_equivalent_to_with_ctx

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1165 · prototype

```
int PROJ_DLL proj_is_equivalent_to_with_ctx(PJ_CONTEXT * ctx,const PJ * obj,const PJ * other,PJ_COMPARISON_CRITERION criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-632345"></a>

## proj_is_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1169 · prototype

```
int PROJ_DLL proj_is_crs(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632346"></a>

## proj_get_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1171 · prototype

```
const char PROJ_DLL * proj_get_name(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632347"></a>

## proj_get_id_auth_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1173 · prototype

```
const char PROJ_DLL * proj_get_id_auth_name(const PJ * obj,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-632348"></a>

## proj_get_id_code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1175 · prototype

```
const char PROJ_DLL * proj_get_id_code(const PJ * obj,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-632349"></a>

## proj_get_remarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1177 · prototype

```
const char PROJ_DLL * proj_get_remarks(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632350"></a>

## proj_get_scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1179 · prototype

```
const char PROJ_DLL * proj_get_scope(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632351"></a>

## proj_get_area_of_use

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1181 · prototype

```
int PROJ_DLL proj_get_area_of_use(PJ_CONTEXT * ctx,const PJ * obj,double * out_west_lon_degree,double * out_south_lat_degree,double * out_east_lon_degree,double * out_north_lat_degree,const char ** out_area_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-632352"></a>

## proj_as_wkt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1189 · prototype

```
const char PROJ_DLL * proj_as_wkt(PJ_CONTEXT * ctx,const PJ * obj,PJ_WKT_TYPE type,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632353"></a>

## proj_as_proj_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1193 · prototype

```
const char PROJ_DLL * proj_as_proj_string(PJ_CONTEXT * ctx,const PJ * obj,PJ_PROJ_STRING_TYPE type,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632354"></a>

## proj_as_projjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1198 · prototype

```
const char PROJ_DLL * proj_as_projjson(PJ_CONTEXT * ctx,const PJ * obj,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632355"></a>

## proj_get_source_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1202 · prototype

```
PJ PROJ_DLL * proj_get_source_crs(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632356"></a>

## proj_get_target_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1205 · prototype

```
PJ PROJ_DLL * proj_get_target_crs(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632357"></a>

## proj_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1208 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_identify(PJ_CONTEXT * ctx,const PJ * obj,const char * auth_name,const char * const * options,int ** out_confidence)
```

Реализация для этой записи пока не установлена.

<a id="sym-632358"></a>

## proj_get_geoid_models_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1214 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_geoid_models_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * code,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632359"></a>

## proj_int_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1220 · prototype

```
void PROJ_DLL proj_int_list_destroy(int * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-632360"></a>

## proj_get_authorities_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1224 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_authorities_from_database(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632361"></a>

## proj_get_codes_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1226 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_codes_from_database(PJ_CONTEXT * ctx,const char * auth_name,PJ_TYPE type,int allow_deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-632362"></a>

## proj_get_celestial_body_list_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1231 · prototype

```
PROJ_CELESTIAL_BODY_INFO PROJ_DLL ** proj_get_celestial_body_list_from_database(PJ_CONTEXT * ctx,const char * auth_name,int * out_result_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-632363"></a>

## proj_celestial_body_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1236 · prototype

```
void PROJ_DLL proj_celestial_body_list_destroy(PROJ_CELESTIAL_BODY_INFO ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-632364"></a>

## proj_get_crs_list_parameters_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1238 · prototype

```
PROJ_CRS_LIST_PARAMETERS PROJ_DLL * proj_get_crs_list_parameters_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-632365"></a>

## proj_get_crs_list_parameters_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1240 · prototype

```
void PROJ_DLL proj_get_crs_list_parameters_destroy(PROJ_CRS_LIST_PARAMETERS * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-632366"></a>

## proj_get_crs_info_list_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1243 · prototype

```
PROJ_CRS_INFO PROJ_DLL ** proj_get_crs_info_list_from_database(PJ_CONTEXT * ctx,const char * auth_name,const PROJ_CRS_LIST_PARAMETERS * params,int * out_result_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-632367"></a>

## proj_crs_info_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1249 · prototype

```
void PROJ_DLL proj_crs_info_list_destroy(PROJ_CRS_INFO ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-632368"></a>

## proj_get_units_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1251 · prototype

```
PROJ_UNIT_INFO PROJ_DLL ** proj_get_units_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * category,int allow_deprecated,int * out_result_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-632369"></a>

## proj_unit_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1258 · prototype

```
void PROJ_DLL proj_unit_list_destroy(PROJ_UNIT_INFO ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-632370"></a>

## proj_insert_object_session_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1265 · prototype

```
PJ_INSERT_SESSION PROJ_DLL * proj_insert_object_session_create(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632371"></a>

## proj_insert_object_session_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1267 · prototype

```
void PROJ_DLL proj_insert_object_session_destroy(PJ_CONTEXT * ctx,PJ_INSERT_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-632372"></a>

## proj_get_insert_statements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1270 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_insert_statements(PJ_CONTEXT * ctx,PJ_INSERT_SESSION * session,const PJ * object,const char * authority,const char * code,int numeric_codes,const char * const * allowed_authorities,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632373"></a>

## proj_suggests_code_for

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1279 · prototype

```
char PROJ_DLL * proj_suggests_code_for(PJ_CONTEXT * ctx,const PJ * object,const char * authority,int numeric_code,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-632374"></a>

## proj_string_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1285 · prototype

```
void PROJ_DLL proj_string_destroy(char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-632375"></a>

## proj_create_operation_factory_context

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1292 · prototype

```
PJ_OPERATION_FACTORY_CONTEXT PROJ_DLL * proj_create_operation_factory_context(PJ_CONTEXT * ctx,const char * authority)
```

Реализация для этой записи пока не установлена.

<a id="sym-632376"></a>

## proj_operation_factory_context_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1296 · prototype

```
void PROJ_DLL proj_operation_factory_context_destroy(PJ_OPERATION_FACTORY_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-632377"></a>

## proj_operation_factory_context_set_desired_accuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1299 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_desired_accuracy(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-632378"></a>

## proj_operation_factory_context_set_area_of_interest

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1304 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_area_of_interest(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,double west_lon_degree,double south_lat_degree,double east_lon_degree,double north_lat_degree)
```

Реализация для этой записи пока не установлена.

<a id="sym-632379"></a>

## proj_operation_factory_context_set_area_of_interest_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1312 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_area_of_interest_name(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,const char * area_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-632380"></a>

## proj_operation_factory_context_set_crs_extent_use

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1317 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_crs_extent_use(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_CRS_EXTENT_USE use)
```

Реализация для этой записи пока не установлена.

<a id="sym-632381"></a>

## proj_operation_factory_context_set_spatial_criterion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1322 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_spatial_criterion(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_SPATIAL_CRITERION criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-632382"></a>

## proj_operation_factory_context_set_grid_availability_use

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1328 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_grid_availability_use(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_GRID_AVAILABILITY_USE use)
```

Реализация для этой записи пока не установлена.

<a id="sym-632383"></a>

## proj_operation_factory_context_set_use_proj_alternative_grid_names

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1333 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_use_proj_alternative_grid_names(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,int usePROJNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-632384"></a>

## proj_operation_factory_context_set_allow_use_intermediate_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1338 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_allow_use_intermediate_crs(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_INTERMEDIATE_CRS_USE use)
```

Реализация для этой записи пока не установлена.

<a id="sym-632385"></a>

## proj_operation_factory_context_set_allowed_intermediate_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1343 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_allowed_intermediate_crs(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,const char * const * list_of_auth_name_codes)
```

Реализация для этой записи пока не установлена.

<a id="sym-632386"></a>

## proj_operation_factory_context_set_discard_superseded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1348 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_discard_superseded(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,int discard)
```

Реализация для этой записи пока не установлена.

<a id="sym-632387"></a>

## proj_operation_factory_context_set_allow_ballpark_transformations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1353 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_allow_ballpark_transformations(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,int allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-632388"></a>

## proj_create_operations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1361 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_create_operations(PJ_CONTEXT * ctx,const PJ * source_crs,const PJ * target_crs,const PJ_OPERATION_FACTORY_CONTEXT * operationContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-632389"></a>

## proj_list_get_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1367 · prototype

```
int PROJ_DLL proj_list_get_count(const PJ_OBJ_LIST * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-632390"></a>

## proj_list_get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1369 · prototype

```
PJ PROJ_DLL * proj_list_get(PJ_CONTEXT * ctx,const PJ_OBJ_LIST * result,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-632391"></a>

## proj_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1373 · prototype

```
void PROJ_DLL proj_list_destroy(PJ_OBJ_LIST * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-632392"></a>

## proj_get_suggested_operation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1375 · prototype

```
int PROJ_DLL proj_get_suggested_operation(PJ_CONTEXT * ctx,PJ_OBJ_LIST * operations,PJ_DIRECTION direction,PJ_COORD coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-632393"></a>

## proj_crs_is_derived

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1382 · prototype

```
int PROJ_DLL proj_crs_is_derived(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632394"></a>

## proj_crs_get_geodetic_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1384 · prototype

```
PJ PROJ_DLL * proj_crs_get_geodetic_crs(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632395"></a>

## proj_crs_get_horizontal_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1386 · prototype

```
PJ PROJ_DLL * proj_crs_get_horizontal_datum(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632396"></a>

## proj_crs_get_sub_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1388 · prototype

```
PJ PROJ_DLL * proj_crs_get_sub_crs(PJ_CONTEXT * ctx,const PJ * crs,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-632397"></a>

## proj_crs_get_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1390 · prototype

```
PJ PROJ_DLL * proj_crs_get_datum(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632398"></a>

## proj_crs_get_datum_ensemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1392 · prototype

```
PJ PROJ_DLL * proj_crs_get_datum_ensemble(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632399"></a>

## proj_crs_get_datum_forced

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1394 · prototype

```
PJ PROJ_DLL * proj_crs_get_datum_forced(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632400"></a>

## proj_datum_ensemble_get_member_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1396 · prototype

```
int PROJ_DLL proj_datum_ensemble_get_member_count(PJ_CONTEXT * ctx,const PJ * datum_ensemble)
```

Реализация для этой записи пока не установлена.

<a id="sym-632401"></a>

## proj_datum_ensemble_get_accuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1399 · prototype

```
double PROJ_DLL proj_datum_ensemble_get_accuracy(PJ_CONTEXT * ctx,const PJ * datum_ensemble)
```

Реализация для этой записи пока не установлена.

<a id="sym-632402"></a>

## proj_datum_ensemble_get_member

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1402 · prototype

```
PJ PROJ_DLL * proj_datum_ensemble_get_member(PJ_CONTEXT * ctx,const PJ * datum_ensemble,int member_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-632403"></a>

## proj_dynamic_datum_get_frame_reference_epoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1406 · prototype

```
double PROJ_DLL proj_dynamic_datum_get_frame_reference_epoch(PJ_CONTEXT * ctx,const PJ * datum)
```

Реализация для этой записи пока не установлена.

<a id="sym-632404"></a>

## proj_crs_get_coordinate_system

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1409 · prototype

```
PJ PROJ_DLL * proj_crs_get_coordinate_system(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632405"></a>

## proj_cs_get_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1411 · prototype

```
PJ_COORDINATE_SYSTEM_TYPE PROJ_DLL proj_cs_get_type(PJ_CONTEXT * ctx,const PJ * cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632406"></a>

## proj_cs_get_axis_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1414 · prototype

```
int PROJ_DLL proj_cs_get_axis_count(PJ_CONTEXT * ctx,const PJ * cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632407"></a>

## proj_cs_get_axis_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1417 · prototype

```
int PROJ_DLL proj_cs_get_axis_info(PJ_CONTEXT * ctx,const PJ * cs,int index,const char ** out_name,const char ** out_abbrev,const char ** out_direction,double * out_unit_conv_factor,const char ** out_unit_name,const char ** out_unit_auth_name,const char ** out_unit_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-632408"></a>

## proj_get_ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1427 · prototype

```
PJ PROJ_DLL * proj_get_ellipsoid(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632409"></a>

## proj_ellipsoid_get_parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1430 · prototype

```
int PROJ_DLL proj_ellipsoid_get_parameters(PJ_CONTEXT * ctx,const PJ * ellipsoid,double * out_semi_major_metre,double * out_semi_minor_metre,int * out_is_semi_minor_computed,double * out_inv_flattening)
```

Реализация для этой записи пока не установлена.

<a id="sym-632410"></a>

## proj_get_celestial_body_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1437 · prototype

```
const char PROJ_DLL * proj_get_celestial_body_name(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632411"></a>

## proj_get_prime_meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1439 · prototype

```
PJ PROJ_DLL * proj_get_prime_meridian(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632412"></a>

## proj_prime_meridian_get_parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1442 · prototype

```
int PROJ_DLL proj_prime_meridian_get_parameters(PJ_CONTEXT * ctx,const PJ * prime_meridian,double * out_longitude,double * out_unit_conv_factor,const char ** out_unit_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-632413"></a>

## proj_crs_get_coordoperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1448 · prototype

```
PJ PROJ_DLL * proj_crs_get_coordoperation(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632414"></a>

## proj_coordoperation_get_method_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1451 · prototype

```
int PROJ_DLL proj_coordoperation_get_method_info(PJ_CONTEXT * ctx,const PJ * coordoperation,const char ** out_method_name,const char ** out_method_auth_name,const char ** out_method_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-632415"></a>

## proj_coordoperation_is_instantiable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1457 · prototype

```
int PROJ_DLL proj_coordoperation_is_instantiable(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-632416"></a>

## proj_coordoperation_has_ballpark_transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1460 · prototype

```
int PROJ_DLL proj_coordoperation_has_ballpark_transformation(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-632417"></a>

## proj_coordoperation_get_param_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1463 · prototype

```
int PROJ_DLL proj_coordoperation_get_param_count(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-632418"></a>

## proj_coordoperation_get_param_index

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1466 · prototype

```
int PROJ_DLL proj_coordoperation_get_param_index(PJ_CONTEXT * ctx,const PJ * coordoperation,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-632419"></a>

## proj_coordoperation_get_param

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1470 · prototype

```
int PROJ_DLL proj_coordoperation_get_param(PJ_CONTEXT * ctx,const PJ * coordoperation,int index,const char ** out_name,const char ** out_auth_name,const char ** out_code,double * out_value,const char ** out_value_string,double * out_unit_conv_factor,const char ** out_unit_name,const char ** out_unit_auth_name,const char ** out_unit_code,const char ** out_unit_category)
```

Реализация для этой записи пока не установлена.

<a id="sym-632420"></a>

## proj_coordoperation_get_grid_used_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1484 · prototype

```
int PROJ_DLL proj_coordoperation_get_grid_used_count(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-632421"></a>

## proj_coordoperation_get_grid_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1487 · prototype

```
int PROJ_DLL proj_coordoperation_get_grid_used(PJ_CONTEXT * ctx,const PJ * coordoperation,int index,const char ** out_short_name,const char ** out_full_name,const char ** out_package_name,const char ** out_url,int * out_direct_download,int * out_open_license,int * out_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-632422"></a>

## proj_coordoperation_get_accuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1498 · prototype

```
double PROJ_DLL proj_coordoperation_get_accuracy(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632423"></a>

## proj_coordoperation_get_towgs84_values

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1501 · prototype

```
int PROJ_DLL proj_coordoperation_get_towgs84_values(PJ_CONTEXT * ctx,const PJ * coordoperation,double * out_values,int value_count,int emit_error_if_incompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-632424"></a>

## proj_coordoperation_create_inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1507 · prototype

```
PJ PROJ_DLL * proj_coordoperation_create_inverse(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-632425"></a>

## proj_concatoperation_get_step_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1510 · prototype

```
int PROJ_DLL proj_concatoperation_get_step_count(PJ_CONTEXT * ctx,const PJ * concatoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-632426"></a>

## proj_concatoperation_get_step

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj.h, строка 1513 · prototype

```
PJ PROJ_DLL * proj_concatoperation_get_step(PJ_CONTEXT * ctx,const PJ * concatoperation,int i_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-632427"></a>

## common::UnitOfMeasure::UnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 80 · prototype

```
PROJ_DLL common::UnitOfMeasure::UnitOfMeasure(const std::string & nameIn=std::string (),double toSIIn=1.0,Type typeIn=Type::UNKNOWN,const std::string & codeSpaceIn=std::string (),const std::string & codeIn=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-632428"></a>

## common::UnitOfMeasure::UnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 87 · prototype

```
PROJ_DLL common::UnitOfMeasure::UnitOfMeasure(const UnitOfMeasure & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632429"></a>

## common::UnitOfMeasure::~UnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 88 · prototype

```
PROJ_DLL common::UnitOfMeasure::~UnitOfMeasure()
```

Реализация для этой записи пока не установлена.

<a id="sym-632430"></a>

## common::UnitOfMeasure::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 89 · prototype

```
PROJ_DLL UnitOfMeasure & common::UnitOfMeasure::operator =(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632431"></a>

## common::UnitOfMeasure::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 90 · prototype

```
PROJ_DLL UnitOfMeasure & common::UnitOfMeasure::operator =(UnitOfMeasure && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632432"></a>

## common::UnitOfMeasure::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 91 · prototype

```
PROJ_INTERNAL UnitOfMeasureNNPtr common::UnitOfMeasure::create(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632433"></a>

## common::UnitOfMeasure::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 94 · prototype

```
PROJ_DLL const std::string & common::UnitOfMeasure::name()
```

Реализация для этой записи пока не установлена.

<a id="sym-632434"></a>

## common::UnitOfMeasure::conversionToSI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 95 · prototype

```
PROJ_DLL double common::UnitOfMeasure::conversionToSI()
```

Реализация для этой записи пока не установлена.

<a id="sym-632435"></a>

## common::UnitOfMeasure::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 96 · prototype

```
PROJ_DLL Type common::UnitOfMeasure::type()
```

Реализация для этой записи пока не установлена.

<a id="sym-632436"></a>

## common::UnitOfMeasure::codeSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 98 · prototype

```
PROJ_DLL const std::string & common::UnitOfMeasure::codeSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-632437"></a>

## common::UnitOfMeasure::code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 99 · prototype

```
PROJ_DLL const std::string & common::UnitOfMeasure::code()
```

Реализация для этой записи пока не установлена.

<a id="sym-632438"></a>

## common::UnitOfMeasure::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 101 · prototype

```
PROJ_DLL bool common::UnitOfMeasure::operator ==(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632439"></a>

## common::UnitOfMeasure::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 102 · prototype

```
PROJ_DLL bool common::UnitOfMeasure::operator !=(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632440"></a>

## common::UnitOfMeasure::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 105 · prototype

```
PROJ_INTERNAL void common::UnitOfMeasure::_exportToWKT(io::WKTFormatter * formatter,const std::string & unitType=std::string ()) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632441"></a>

## common::UnitOfMeasure::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 109 · prototype

```
PROJ_INTERNAL void common::UnitOfMeasure::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632442"></a>

## common::UnitOfMeasure::exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 112 · prototype

```
PROJ_INTERNAL std::string common::UnitOfMeasure::exportToPROJString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632443"></a>

## common::UnitOfMeasure::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 115 · prototype

```
PROJ_INTERNAL bool common::UnitOfMeasure::_isEquivalentTo(const UnitOfMeasure & other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632444"></a>

## common::Measure::Measure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 152 · prototype

```
PROJ_DLL common::Measure::Measure(double valueIn=0.0,const UnitOfMeasure & unitIn=UnitOfMeasure ())
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-632445"></a>

## common::Measure::Measure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 156 · prototype

```
PROJ_DLL common::Measure::Measure(const Measure & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632446"></a>

## common::Measure::~Measure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 157 · prototype

```
PROJ_DLL common::Measure::~Measure()
```

Реализация для этой записи пока не установлена.

<a id="sym-632447"></a>

## common::Measure::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 160 · prototype

```
PROJ_DLL const UnitOfMeasure & common::Measure::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-632448"></a>

## common::Measure::getSIValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 161 · prototype

```
PROJ_DLL double common::Measure::getSIValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632449"></a>

## common::Measure::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 162 · prototype

```
PROJ_DLL double common::Measure::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-632450"></a>

## common::Measure::convertToUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 165 · prototype

```
PROJ_DLL double common::Measure::convertToUnit(const UnitOfMeasure & otherUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632451"></a>

## common::Measure::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 167 · prototype

```
PROJ_DLL bool common::Measure::operator ==(const Measure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632452"></a>

## common::Measure::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 173 · prototype

```
PROJ_INTERNAL bool common::Measure::_isEquivalentTo(const Measure & other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,double maxRelativeError=DEFAULT_MAX_REL_ERROR) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632453"></a>

## common::Measure::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 180 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Measure & common::Measure::operator =(const Measure &)
```

Явное объявление · строки 180–180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632454"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 188 · prototype

```
PROJ_DLL common::Scale::Scale(double valueIn=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-632455"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 189 · prototype

```
PROJ_DLL common::Scale::Scale(double valueIn,const UnitOfMeasure & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632456"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 192 · function

```
common::Scale::Scale(const Measure & other)
```

AST · строки 192–192

```
192 Инициализирует — : Scale(other.value(), other.unit())
192 Пустое тело функции.
```

<a id="sym-632457"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 193 · prototype

```
PROJ_DLL common::Scale::Scale(const Scale & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632458"></a>

## common::Scale::~Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 194 · prototype

```
PROJ_DLL common::Scale::~Scale()
```

Реализация для этой записи пока не установлена.

<a id="sym-632459"></a>

## common::Scale::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 198 · prototype

```
common::Scale::PROJ_FRIEND_OPTIONAL(Scale)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-632460"></a>

## common::Scale::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 199 · prototype

```
Scale & common::Scale::operator =(const Scale &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632461"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 207 · prototype

```
PROJ_DLL common::Angle::Angle(double valueIn=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-632462"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 208 · prototype

```
PROJ_DLL common::Angle::Angle(double valueIn,const UnitOfMeasure & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632463"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 211 · function

```
common::Angle::Angle(const Measure & other)
```

AST · строки 211–211

```
211 Инициализирует — : Angle(other.value(), other.unit())
211 Пустое тело функции.
```

<a id="sym-632464"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 212 · prototype

```
PROJ_DLL common::Angle::Angle(const Angle & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632465"></a>

## common::Angle::~Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 213 · prototype

```
PROJ_DLL common::Angle::~Angle()
```

Реализация для этой записи пока не установлена.

<a id="sym-632466"></a>

## common::Angle::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 217 · prototype

```
common::Angle::PROJ_FRIEND_OPTIONAL(Angle)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-632467"></a>

## common::Angle::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 218 · prototype

```
Angle & common::Angle::operator =(const Angle &)
```

Явное объявление · строки 218–218

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632468"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 226 · prototype

```
PROJ_DLL common::Length::Length(double valueIn=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-632469"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 227 · prototype

```
PROJ_DLL common::Length::Length(double valueIn,const UnitOfMeasure & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632470"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 230 · function

```
common::Length::Length(const Measure & other)
```

AST · строки 230–231

```
231 Инициализирует — : Length(other.value(), other.unit())
231 Пустое тело функции.
```

<a id="sym-632471"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 232 · prototype

```
PROJ_DLL common::Length::Length(const Length & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632472"></a>

## common::Length::~Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 233 · prototype

```
PROJ_DLL common::Length::~Length()
```

Реализация для этой записи пока не установлена.

<a id="sym-632473"></a>

## common::Length::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 237 · prototype

```
common::Length::PROJ_FRIEND_OPTIONAL(Length)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-632474"></a>

## common::Length::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 238 · prototype

```
Length & common::Length::operator =(const Length &)
```

Явное объявление · строки 238–238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632475"></a>

## common::DateTime::DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 248 · prototype

```
PROJ_DLL common::DateTime::DateTime(const DateTime & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632476"></a>

## common::DateTime::~DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 249 · prototype

```
PROJ_DLL common::DateTime::~DateTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-632477"></a>

## common::DateTime::isISO_8601

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 252 · prototype

```
PROJ_DLL bool common::DateTime::isISO_8601() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632478"></a>

## common::DateTime::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 253 · prototype

```
PROJ_DLL std::string common::DateTime::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632479"></a>

## common::DateTime::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 256 · prototype

```
PROJ_DLL DateTime common::DateTime::create(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-632480"></a>

## common::DateTime::DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 259 · prototype

```
common::DateTime::DateTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-632481"></a>

## common::DateTime::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 260 · prototype

```
common::DateTime::PROJ_FRIEND_OPTIONAL(DateTime)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-632482"></a>

## common::DateTime::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 261 · prototype

```
DateTime & common::DateTime::operator =(const DateTime & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632483"></a>

## common::DateTime::DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 264 · prototype

```
common::DateTime::DateTime(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-632484"></a>

## common::DataEpoch::DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 275 · prototype

```
PROJ_DLL common::DataEpoch::DataEpoch(const Measure & coordinateEpochIn)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632485"></a>

## common::DataEpoch::DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 276 · prototype

```
PROJ_DLL common::DataEpoch::DataEpoch(const DataEpoch & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632486"></a>

## common::DataEpoch::~DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 277 · prototype

```
PROJ_DLL common::DataEpoch::~DataEpoch()
```

Реализация для этой записи пока не установлена.

<a id="sym-632487"></a>

## common::DataEpoch::coordinateEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 280 · prototype

```
PROJ_DLL const Measure & common::DataEpoch::coordinateEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632488"></a>

## common::DataEpoch::DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 283 · prototype

```
common::DataEpoch::DataEpoch()
```

Реализация для этой записи пока не установлена.

<a id="sym-632489"></a>

## common::DataEpoch::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 284 · prototype

```
common::DataEpoch::PROJ_FRIEND_OPTIONAL(DataEpoch)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-632490"></a>

## common::DataEpoch::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 287 · prototype

```
DataEpoch & common::DataEpoch::operator =(const DataEpoch & other)
```

Явное объявление · строки 287–287

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632491"></a>

## common::IdentifiedObject::~IdentifiedObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 309 · prototype

```
PROJ_DLL common::IdentifiedObject::~IdentifiedObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632492"></a>

## common::IdentifiedObject::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 319 · prototype

```
PROJ_DLL const metadata::IdentifierNNPtr & common::IdentifiedObject::name()
```

Комментарий исходника

```
in practice only name().description() is used
```

<a id="sym-632493"></a>

## common::IdentifiedObject::nameStr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 320 · prototype

```
PROJ_DLL const std::string & common::IdentifiedObject::nameStr()
```

Реализация для этой записи пока не установлена.

<a id="sym-632494"></a>

## common::IdentifiedObject::identifiers

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 322 · prototype

```
PROJ_DLL const std::vector<metadata::IdentifierNNPtr> & common::IdentifiedObject::identifiers()
```

Реализация для этой записи пока не установлена.

<a id="sym-632495"></a>

## common::IdentifiedObject::aliases

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 324 · prototype

```
PROJ_DLL const std::vector<util::GenericNameNNPtr> & common::IdentifiedObject::aliases()
```

Реализация для этой записи пока не установлена.

<a id="sym-632496"></a>

## common::IdentifiedObject::remarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 325 · prototype

```
PROJ_DLL const std::string & common::IdentifiedObject::remarks()
```

Реализация для этой записи пока не установлена.

<a id="sym-632497"></a>

## common::IdentifiedObject::isDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 328 · prototype

```
PROJ_DLL bool common::IdentifiedObject::isDeprecated()
```

Комментарий исходника

```
from Apache SIS AbstractIdentifiedObject
```

<a id="sym-632498"></a>

## common::IdentifiedObject::alias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 331 · prototype

```
PROJ_DLL std::string common::IdentifiedObject::alias()
```

Комментарий исходника

```
Non-standard
```

<a id="sym-632499"></a>

## common::IdentifiedObject::getEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 332 · prototype

```
PROJ_DLL int common::IdentifiedObject::getEPSGCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-632500"></a>

## common::IdentifiedObject::formatID

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 339 · prototype

```
PROJ_INTERNAL void common::IdentifiedObject::formatID(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632501"></a>

## common::IdentifiedObject::formatRemarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 341 · prototype

```
PROJ_INTERNAL void common::IdentifiedObject::formatRemarks(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632502"></a>

## common::IdentifiedObject::formatRemarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 343 · prototype

```
PROJ_INTERNAL void common::IdentifiedObject::formatRemarks(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632503"></a>

## common::IdentifiedObject::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 345 · prototype

```
PROJ_INTERNAL bool common::IdentifiedObject::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632504"></a>

## common::IdentifiedObject::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 351 · prototype

```
PROJ_INTERNAL bool common::IdentifiedObject::_isEquivalentTo(const IdentifiedObject * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-632505"></a>

## common::IdentifiedObject::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 359 · prototype

```
common::IdentifiedObject::PROJ_FRIEND_OPTIONAL(IdentifiedObject)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-632506"></a>

## common::IdentifiedObject::IdentifiedObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 361 · prototype

```
INLINED_MAKE_SHARED common::IdentifiedObject::IdentifiedObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-632507"></a>

## common::IdentifiedObject::IdentifiedObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 362 · prototype

```
common::IdentifiedObject::IdentifiedObject(const IdentifiedObject & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632508"></a>

## common::IdentifiedObject::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 364 · prototype

```
void common::IdentifiedObject::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632509"></a>

## common::IdentifiedObject::hasEquivalentNameToUsingAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 367 · prototype

```
bool common::IdentifiedObject::hasEquivalentNameToUsingAlias(const IdentifiedObject * other,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632510"></a>

## common::IdentifiedObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 373 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA IdentifiedObject & common::IdentifiedObject::operator =(const IdentifiedObject & other)
```

Явное объявление · строки 373–373

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632511"></a>

## common::ObjectDomain::~ObjectDomain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 392 · prototype

```
PROJ_DLL common::ObjectDomain::~ObjectDomain()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632512"></a>

## common::ObjectDomain::scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 398 · prototype

```
PROJ_DLL const util::optional<std::string> & common::ObjectDomain::scope()
```

Комментарий исходника

```
In ISO_19111:2018, scope and domain are compulsory, but in WKT2:2015,
they
are not necessarily both specified
```

<a id="sym-632513"></a>

## common::ObjectDomain::domainOfValidity

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 399 · prototype

```
PROJ_DLL const metadata::ExtentPtr & common::ObjectDomain::domainOfValidity()
```

Реализация для этой записи пока не установлена.

<a id="sym-632514"></a>

## common::ObjectDomain::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 402 · prototype

```
PROJ_DLL ObjectDomainNNPtr common::ObjectDomain::create(const util::optional<std::string> & scopeIn,const metadata::ExtentPtr & extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-632515"></a>

## common::ObjectDomain::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 411 · prototype

```
PROJ_INTERNAL void common::ObjectDomain::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632516"></a>

## common::ObjectDomain::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 414 · prototype

```
bool common::ObjectDomain::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632517"></a>

## common::ObjectDomain::ObjectDomain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 423 · prototype

```
common::ObjectDomain::ObjectDomain(const util::optional<std::string> & scopeIn,const metadata::ExtentPtr & extent)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632518"></a>

## common::ObjectDomain::ObjectDomain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 427 · prototype

```
common::ObjectDomain::ObjectDomain(const ObjectDomain & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632519"></a>

## common::ObjectDomain::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 432 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ObjectDomain & common::ObjectDomain::operator =(const ObjectDomain & other)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632520"></a>

## common::ObjectUsage::~ObjectUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 450 · prototype

```
PROJ_DLL common::ObjectUsage::~ObjectUsage()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632521"></a>

## common::ObjectUsage::domains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 453 · prototype

```
PROJ_DLL const std::vector<ObjectDomainNNPtr> & common::ObjectUsage::domains()
```

Реализация для этой записи пока не установлена.

<a id="sym-632522"></a>

## common::ObjectUsage::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 461 · prototype

```
bool common::ObjectUsage::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632523"></a>

## common::ObjectUsage::ObjectUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 469 · prototype

```
common::ObjectUsage::ObjectUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-632524"></a>

## common::ObjectUsage::ObjectUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 470 · prototype

```
common::ObjectUsage::ObjectUsage(const ObjectUsage & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632525"></a>

## common::ObjectUsage::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 471 · prototype

```
void common::ObjectUsage::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632526"></a>

## common::ObjectUsage::baseExportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 474 · prototype

```
void common::ObjectUsage::baseExportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632527"></a>

## common::ObjectUsage::baseExportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 477 · prototype

```
void common::ObjectUsage::baseExportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632528"></a>

## common::ObjectUsage::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/common.hpp, строка 482 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ObjectUsage & common::ObjectUsage::operator =(const ObjectUsage & other)
```

Явное объявление · строки 482–482

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632529"></a>

## operation::GridDescription::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 77 · function

```
bool operation::GridDescription::operator <(const GridDescription & other) const
```

Результат определяет оператор < для левого операнда shortName и правого операнда other.shortName.

AST · строки 77–79

```
78 Возвращает shortName < other.shortName
```

<a id="sym-632530"></a>

## operation::GridDescription::GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 81 · prototype

```
PROJ_DLL operation::GridDescription::GridDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-632531"></a>

## operation::GridDescription::~GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 82 · prototype

```
PROJ_DLL operation::GridDescription::~GridDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-632532"></a>

## operation::GridDescription::GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 83 · prototype

```
PROJ_DLL operation::GridDescription::GridDescription(const GridDescription &)
```

Реализация для этой записи пока не установлена.

<a id="sym-632533"></a>

## operation::GridDescription::GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 84 · prototype

```
PROJ_DLL operation::GridDescription::GridDescription(GridDescription &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-632534"></a>

## operation::CoordinateOperation::~CoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 129 · prototype

```
PROJ_DLL operation::CoordinateOperation::~CoordinateOperation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632535"></a>

## operation::CoordinateOperation::operationVersion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 132 · prototype

```
PROJ_DLL const util::optional<std::string> & operation::CoordinateOperation::operationVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632536"></a>

## operation::CoordinateOperation::coordinateOperationAccuracies

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 134 · prototype

```
PROJ_DLL const std::vector<metadata::PositionalAccuracyNNPtr> & operation::CoordinateOperation::coordinateOperationAccuracies() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632537"></a>

## operation::CoordinateOperation::sourceCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 136 · prototype

```
PROJ_DLL const crs::CRSPtr operation::CoordinateOperation::sourceCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632538"></a>

## operation::CoordinateOperation::targetCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 137 · prototype

```
PROJ_DLL const crs::CRSPtr operation::CoordinateOperation::targetCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632539"></a>

## operation::CoordinateOperation::interpolationCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 138 · prototype

```
PROJ_DLL const crs::CRSPtr & operation::CoordinateOperation::interpolationCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632540"></a>

## operation::CoordinateOperation::sourceCoordinateEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 140 · prototype

```
PROJ_DLL const util::optional<common::DataEpoch> & operation::CoordinateOperation::sourceCoordinateEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632541"></a>

## operation::CoordinateOperation::targetCoordinateEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 142 · prototype

```
PROJ_DLL const util::optional<common::DataEpoch> & operation::CoordinateOperation::targetCoordinateEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632542"></a>

## operation::CoordinateOperation::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 149 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::CoordinateOperation::inverse() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632543"></a>

## operation::CoordinateOperation::gridsNeeded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 153 · prototype

```
PROJ_DLL std::set<GridDescription> operation::CoordinateOperation::gridsNeeded(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632544"></a>

## operation::CoordinateOperation::isPROJInstantiable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 157 · prototype

```
PROJ_DLL bool operation::CoordinateOperation::isPROJInstantiable(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632545"></a>

## operation::CoordinateOperation::hasBallparkTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 160 · prototype

```
PROJ_DLL bool operation::CoordinateOperation::hasBallparkTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632546"></a>

## operation::CoordinateOperation::normalizeForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 164 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::CoordinateOperation::normalizeForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632547"></a>

## operation::CoordinateOperation::CoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 173 · prototype

```
PROJ_INTERNAL operation::CoordinateOperation::CoordinateOperation()
```

Реализация для этой записи пока не установлена.

<a id="sym-632548"></a>

## operation::CoordinateOperation::CoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 174 · prototype

```
PROJ_INTERNAL operation::CoordinateOperation::CoordinateOperation(const CoordinateOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632549"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 176 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(crs::DerivedCRS)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632550"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 177 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(io::AuthorityFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632551"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 178 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(CoordinateOperationFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632552"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 179 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(ConcatenatedOperation)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632553"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 180 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(io::WKTParser)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632554"></a>

## operation::CoordinateOperation::setWeakSourceTargetCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 182 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setWeakSourceTargetCRS(std::weak_ptr<crs::CRS> sourceCRSIn,std::weak_ptr<crs::CRS> targetCRSIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632555"></a>

## operation::CoordinateOperation::setCRSs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 184 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setCRSs(const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632556"></a>

## operation::CoordinateOperation::setInterpolationCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 188 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setInterpolationCRS(const crs::CRSPtr & interpolationCRSIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632557"></a>

## operation::CoordinateOperation::setCRSs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 189 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setCRSs(const CoordinateOperation * in,bool inverseSourceTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-632558"></a>

## operation::CoordinateOperation::setAccuracies

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 192 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setAccuracies(const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632559"></a>

## operation::CoordinateOperation::setHasBallparkTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 194 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setHasBallparkTransformation(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-632560"></a>

## operation::CoordinateOperation::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 197 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632561"></a>

## operation::CoordinateOperation::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 200 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::CoordinateOperation::_shallowClone() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632562"></a>

## operation::CoordinateOperation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 204 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA CoordinateOperation & operation::CoordinateOperation::operator =(const CoordinateOperation & other)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632563"></a>

## operation::GeneralOperationParameter::~GeneralOperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 217 · prototype

```
PROJ_DLL operation::GeneralOperationParameter::~GeneralOperationParameter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632564"></a>

## operation::GeneralOperationParameter::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 221 · prototype

```
PROJ_INTERNAL bool operation::GeneralOperationParameter::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632565"></a>

## operation::GeneralOperationParameter::GeneralOperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 229 · prototype

```
PROJ_INTERNAL operation::GeneralOperationParameter::GeneralOperationParameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-632566"></a>

## operation::GeneralOperationParameter::GeneralOperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 231 · prototype

```
PROJ_INTERNAL operation::GeneralOperationParameter::GeneralOperationParameter(const GeneralOperationParameter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632567"></a>

## operation::GeneralOperationParameter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 236 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeneralOperationParameter & operation::GeneralOperationParameter::operator =(const GeneralOperationParameter & other)
```

Явное объявление · строки 236–236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632568"></a>

## operation::OperationParameter::~OperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 262 · prototype

```
PROJ_DLL operation::OperationParameter::~OperationParameter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632569"></a>

## operation::OperationParameter::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 266 · prototype

```
PROJ_INTERNAL bool operation::OperationParameter::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632570"></a>

## operation::OperationParameter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 275 · prototype

```
PROJ_DLL OperationParameterNNPtr operation::OperationParameter::create(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632571"></a>

## operation::OperationParameter::getEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 277 · prototype

```
PROJ_DLL int operation::OperationParameter::getEPSGCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-632572"></a>

## operation::OperationParameter::getNameForEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 279 · prototype

```
PROJ_DLL const char * operation::OperationParameter::getNameForEPSGCode(int epsg_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-632573"></a>

## operation::OperationParameter::OperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 282 · prototype

```
PROJ_INTERNAL operation::OperationParameter::OperationParameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-632574"></a>

## operation::OperationParameter::OperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 283 · prototype

```
PROJ_INTERNAL operation::OperationParameter::OperationParameter(const OperationParameter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632575"></a>

## operation::OperationParameter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 288 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA OperationParameter & operation::OperationParameter::operator =(const OperationParameter & other)
```

Явное объявление · строки 288–288

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632576"></a>

## operation::OperationParameter::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 291 · prototype

```
PROJ_INTERNAL void operation::OperationParameter::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-632577"></a>

## operation::GeneralParameterValue::~GeneralParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 312 · prototype

```
PROJ_DLL operation::GeneralParameterValue::~GeneralParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632578"></a>

## operation::GeneralParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 314 · prototype

```
PROJ_INTERNAL void operation::GeneralParameterValue::_exportToWKT(io::WKTFormatter * formatter) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632579"></a>

## operation::GeneralParameterValue::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 317 · prototype

```
PROJ_INTERNAL void operation::GeneralParameterValue::_exportToJSON(io::JSONFormatter * formatter) const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632580"></a>

## operation::GeneralParameterValue::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 320 · prototype

```
PROJ_INTERNAL bool operation::GeneralParameterValue::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632581"></a>

## operation::GeneralParameterValue::GeneralParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 329 · prototype

```
PROJ_INTERNAL operation::GeneralParameterValue::GeneralParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632582"></a>

## operation::GeneralParameterValue::GeneralParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 330 · prototype

```
PROJ_INTERNAL operation::GeneralParameterValue::GeneralParameterValue(const GeneralParameterValue & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632583"></a>

## operation::GeneralParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 334 · prototype

```
PROJ_INTERNAL void operation::GeneralParameterValue::_exportToWKT(io::WKTFormatter * formatter,const MethodMapping * mapping) const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632584"></a>

## operation::GeneralParameterValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 342 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeneralParameterValue & operation::GeneralParameterValue::operator =(const GeneralParameterValue & other)
```

Явное объявление · строки 342–342

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632585"></a>

## operation::ParameterValue::~ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 383 · prototype

```
PROJ_DLL operation::ParameterValue::~ParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632586"></a>

## operation::ParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 385 · prototype

```
PROJ_INTERNAL void operation::ParameterValue::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632587"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 390 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(const common::Measure & measureIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632588"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 391 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(const char * stringValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632589"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 393 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(const std::string & stringValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632590"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 394 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(int integerValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632591"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 395 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(bool booleanValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632592"></a>

## operation::ParameterValue::createFilename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 397 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::createFilename(const std::string & stringValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632593"></a>

## operation::ParameterValue::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 399 · prototype

```
PROJ_DLL const Type & operation::ParameterValue::type()
```

Реализация для этой записи пока не установлена.

<a id="sym-632594"></a>

## operation::ParameterValue::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 400 · prototype

```
PROJ_DLL const common::Measure & operation::ParameterValue::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-632595"></a>

## operation::ParameterValue::stringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 401 · prototype

```
PROJ_DLL const std::string & operation::ParameterValue::stringValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632596"></a>

## operation::ParameterValue::valueFile

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 402 · prototype

```
PROJ_DLL const std::string & operation::ParameterValue::valueFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-632597"></a>

## operation::ParameterValue::integerValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 403 · prototype

```
PROJ_DLL int operation::ParameterValue::integerValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632598"></a>

## operation::ParameterValue::booleanValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 404 · prototype

```
PROJ_DLL bool operation::ParameterValue::booleanValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632599"></a>

## operation::ParameterValue::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 407 · prototype

```
PROJ_INTERNAL bool operation::ParameterValue::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632600"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 415 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(const common::Measure & measureIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632601"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 416 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(const std::string & stringValueIn,Type typeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632602"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 418 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(int integerValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632603"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 419 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(bool booleanValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632604"></a>

## operation::ParameterValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 423 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ParameterValue & operation::ParameterValue::operator =(const ParameterValue & other)
```

Явное объявление · строки 423–423

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632605"></a>

## operation::OperationParameterValue::~OperationParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 445 · prototype

```
PROJ_DLL operation::OperationParameterValue::~OperationParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632606"></a>

## operation::OperationParameterValue::parameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 448 · prototype

```
PROJ_DLL const OperationParameterNNPtr & operation::OperationParameterValue::parameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-632607"></a>

## operation::OperationParameterValue::parameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 449 · prototype

```
PROJ_DLL const ParameterValueNNPtr & operation::OperationParameterValue::parameterValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632608"></a>

## operation::OperationParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 452 · prototype

```
PROJ_DLL OperationParameterValueNNPtr operation::OperationParameterValue::create(const OperationParameterNNPtr & parameterIn,const ParameterValueNNPtr & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632609"></a>

## operation::OperationParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 462 · prototype

```
PROJ_INTERNAL void operation::OperationParameterValue::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632610"></a>

## operation::OperationParameterValue::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 465 · prototype

```
PROJ_INTERNAL void operation::OperationParameterValue::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632611"></a>

## operation::OperationParameterValue::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 468 · prototype

```
PROJ_INTERNAL bool operation::OperationParameterValue::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632612"></a>

## operation::OperationParameterValue::OperationParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 477 · prototype

```
PROJ_INTERNAL operation::OperationParameterValue::OperationParameterValue(const OperationParameterNNPtr & parameterIn,const ParameterValueNNPtr & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632613"></a>

## operation::OperationParameterValue::OperationParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 479 · prototype

```
PROJ_INTERNAL operation::OperationParameterValue::OperationParameterValue(const OperationParameterValue & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632614"></a>

## operation::OperationParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 482 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL void operation::OperationParameterValue::_exportToWKT(io::WKTFormatter * formatter,const MethodMapping * mapping) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632615"></a>

## operation::OperationParameterValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 489 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA OperationParameterValue & operation::OperationParameterValue::operator =(const OperationParameterValue & other)
```

Явное объявление · строки 489–489

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632616"></a>

## operation::OperationMethod::~OperationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 512 · prototype

```
PROJ_DLL operation::OperationMethod::~OperationMethod()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632617"></a>

## operation::OperationMethod::formula

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 515 · prototype

```
PROJ_DLL const util::optional<std::string> & operation::OperationMethod::formula()
```

Реализация для этой записи пока не установлена.

<a id="sym-632618"></a>

## operation::OperationMethod::formulaCitation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 517 · prototype

```
PROJ_DLL const util::optional<metadata::Citation> & operation::OperationMethod::formulaCitation()
```

Реализация для этой записи пока не установлена.

<a id="sym-632619"></a>

## operation::OperationMethod::parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 519 · prototype

```
PROJ_DLL const std::vector<GeneralOperationParameterNNPtr> & operation::OperationMethod::parameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-632620"></a>

## operation::OperationMethod::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 522 · prototype

```
PROJ_DLL OperationMethodNNPtr operation::OperationMethod::create(const util::PropertyMap & properties,const std::vector<GeneralOperationParameterNNPtr> & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-632621"></a>

## operation::OperationMethod::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 526 · prototype

```
PROJ_DLL OperationMethodNNPtr operation::OperationMethod::create(const util::PropertyMap & properties,const std::vector<OperationParameterNNPtr> & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-632622"></a>

## operation::OperationMethod::getEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 529 · prototype

```
PROJ_DLL int operation::OperationMethod::getEPSGCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-632623"></a>

## operation::OperationMethod::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 532 · prototype

```
PROJ_INTERNAL void operation::OperationMethod::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632624"></a>

## operation::OperationMethod::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 535 · prototype

```
PROJ_INTERNAL void operation::OperationMethod::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632625"></a>

## operation::OperationMethod::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 538 · prototype

```
PROJ_INTERNAL bool operation::OperationMethod::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632626"></a>

## operation::OperationMethod::OperationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 546 · prototype

```
PROJ_INTERNAL operation::OperationMethod::OperationMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-632627"></a>

## operation::OperationMethod::OperationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 547 · prototype

```
PROJ_INTERNAL operation::OperationMethod::OperationMethod(const OperationMethod & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632628"></a>

## operation::OperationMethod::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 553 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA OperationMethod & operation::OperationMethod::operator =(const OperationMethod & other)
```

Явное объявление · строки 553–553

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632629"></a>

## operation::InvalidOperation::InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 564 · prototype

```
PROJ_INTERNAL operation::InvalidOperation::InvalidOperation(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632630"></a>

## operation::InvalidOperation::InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 565 · prototype

```
PROJ_INTERNAL operation::InvalidOperation::InvalidOperation(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-632631"></a>

## operation::InvalidOperation::InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 566 · prototype

```
PROJ_DLL operation::InvalidOperation::InvalidOperation(const InvalidOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632632"></a>

## operation::InvalidOperation::~InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 567 · prototype

```
PROJ_DLL operation::InvalidOperation::~InvalidOperation()
```

Реализация для этой записи пока не установлена.

<a id="sym-632633"></a>

## operation::SingleOperation::~SingleOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 587 · prototype

```
PROJ_DLL operation::SingleOperation::~SingleOperation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632634"></a>

## operation::SingleOperation::parameterValues

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 591 · prototype

```
PROJ_DLL const std::vector<GeneralParameterValueNNPtr> & operation::SingleOperation::parameterValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-632635"></a>

## operation::SingleOperation::method

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 592 · prototype

```
PROJ_DLL const OperationMethodNNPtr & operation::SingleOperation::method()
```

Реализация для этой записи пока не установлена.

<a id="sym-632636"></a>

## operation::SingleOperation::parameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 595 · prototype

```
PROJ_DLL const ParameterValuePtr & operation::SingleOperation::parameterValue(const std::string & paramName,int epsg_code=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632637"></a>

## operation::SingleOperation::parameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 599 · prototype

```
PROJ_DLL const ParameterValuePtr & operation::SingleOperation::parameterValue(int epsg_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632638"></a>

## operation::SingleOperation::parameterValueMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 602 · prototype

```
PROJ_DLL const common::Measure & operation::SingleOperation::parameterValueMeasure(const std::string & paramName,int epsg_code=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632639"></a>

## operation::SingleOperation::parameterValueMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 606 · prototype

```
PROJ_DLL const common::Measure & operation::SingleOperation::parameterValueMeasure(int epsg_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632640"></a>

## operation::SingleOperation::createPROJBased

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 608 · prototype

```
PROJ_DLL SingleOperationNNPtr operation::SingleOperation::createPROJBased(const util::PropertyMap & properties,const std::string & PROJString,const crs::CRSPtr & sourceCRS,const crs::CRSPtr & targetCRS,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies=std::vector<metadata::PositionalAccuracyNNPtr> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-632641"></a>

## operation::SingleOperation::gridsNeeded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 615 · prototype

```
PROJ_DLL std::set<GridDescription> operation::SingleOperation::gridsNeeded(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632642"></a>

## operation::SingleOperation::validateParameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 618 · prototype

```
PROJ_DLL std::list<std::string> operation::SingleOperation::validateParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632643"></a>

## operation::SingleOperation::substitutePROJAlternativeGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 620 · prototype

```
PROJ_DLL TransformationNNPtr operation::SingleOperation::substitutePROJAlternativeGridNames(io::DatabaseContextNNPtr databaseContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632644"></a>

## operation::SingleOperation::parameterValueNumeric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 631 · prototype

```
PROJ_INTERNAL double operation::SingleOperation::parameterValueNumeric(const char * param_name,const common::UnitOfMeasure & targetUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632645"></a>

## operation::SingleOperation::parameterValueNumericAsSI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 636 · prototype

```
PROJ_INTERNAL double operation::SingleOperation::parameterValueNumericAsSI(int epsg_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632646"></a>

## operation::SingleOperation::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 638 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632647"></a>

## operation::SingleOperation::isLongitudeRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 644 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::isLongitudeRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632648"></a>

## operation::SingleOperation::SingleOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 649 · prototype

```
PROJ_INTERNAL operation::SingleOperation::SingleOperation(const OperationMethodNNPtr & methodIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632649"></a>

## operation::SingleOperation::SingleOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 651 · prototype

```
PROJ_INTERNAL operation::SingleOperation::SingleOperation(const SingleOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632650"></a>

## operation::SingleOperation::setParameterValues

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 654 · prototype

```
PROJ_INTERNAL void operation::SingleOperation::setParameterValues(const std::vector<GeneralParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-632651"></a>

## operation::SingleOperation::exportTransformationToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 657 · prototype

```
PROJ_INTERNAL void operation::SingleOperation::exportTransformationToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632652"></a>

## operation::SingleOperation::exportToPROJStringGeneric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 660 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::exportToPROJStringGeneric(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632653"></a>

## operation::SingleOperation::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 662 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext,bool inOtherDirection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632654"></a>

## operation::SingleOperation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 669 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA SingleOperation & operation::SingleOperation::operator =(const SingleOperation & other)
```

Явное объявление · строки 669–669

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632655"></a>

## operation::Conversion::~Conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 886 · prototype

```
PROJ_DLL operation::Conversion::~Conversion()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632656"></a>

## operation::Conversion::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 889 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::Conversion::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632657"></a>

## operation::Conversion::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 892 · prototype

```
PROJ_INTERNAL void operation::Conversion::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632658"></a>

## operation::Conversion::isUTM

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 896 · prototype

```
PROJ_DLL bool operation::Conversion::isUTM(int & zone,bool & north) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632659"></a>

## operation::Conversion::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 898 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::identify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632660"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 901 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & properties,const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-632661"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 907 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & propertiesConversion,const util::PropertyMap & propertiesOperationMethod,const std::vector<OperationParameterNNPtr> & parameters,const std::vector<ParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-632662"></a>

## operation::Conversion::createUTM

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 914 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createUTM(const util::PropertyMap & properties,int zone,bool north)
```

Реализация для этой записи пока не установлена.

<a id="sym-632663"></a>

## operation::Conversion::createTransverseMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 916 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTransverseMercator(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632664"></a>

## operation::Conversion::createGaussSchreiberTransverseMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 922 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGaussSchreiberTransverseMercator(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632665"></a>

## operation::Conversion::createTransverseMercatorSouthOriented

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 928 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTransverseMercatorSouthOriented(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632666"></a>

## operation::Conversion::createTwoPointEquidistant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 935 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTwoPointEquidistant(const util::PropertyMap & properties,const common::Angle & latitudeFirstPoint,const common::Angle & longitudeFirstPoint,const common::Angle & latitudeSecondPoint,const common::Angle & longitudeSeconPoint,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632667"></a>

## operation::Conversion::createTunisiaMappingGrid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 943 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTunisiaMappingGrid(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632668"></a>

## operation::Conversion::createAlbersEqualArea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 949 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAlbersEqualArea(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-632669"></a>

## operation::Conversion::createLambertConicConformal_1SP

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 957 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_1SP(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632670"></a>

## operation::Conversion::createLambertConicConformal_2SP

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 964 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_2SP(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-632671"></a>

## operation::Conversion::createLambertConicConformal_2SP_Michigan

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 972 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_2SP_Michigan(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin,const common::Scale & ellipsoidScalingFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-632672"></a>

## operation::Conversion::createLambertConicConformal_2SP_Belgium

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 982 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_2SP_Belgium(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-632673"></a>

## operation::Conversion::createAzimuthalEquidistant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 992 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAzimuthalEquidistant(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632674"></a>

## operation::Conversion::createGuamProjection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 999 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGuamProjection(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632675"></a>

## operation::Conversion::createBonne

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1006 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createBonne(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632676"></a>

## operation::Conversion::createLambertCylindricalEqualAreaSpherical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1012 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertCylindricalEqualAreaSpherical(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632677"></a>

## operation::Conversion::createLambertCylindricalEqualArea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1019 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertCylindricalEqualArea(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632678"></a>

## operation::Conversion::createCassiniSoldner

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1026 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createCassiniSoldner(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632679"></a>

## operation::Conversion::createEquidistantConic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1032 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEquidistantConic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632680"></a>

## operation::Conversion::createEckertI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1041 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632681"></a>

## operation::Conversion::createEckertII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1047 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632682"></a>

## operation::Conversion::createEckertIII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1053 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertIII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632683"></a>

## operation::Conversion::createEckertIV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1059 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertIV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632684"></a>

## operation::Conversion::createEckertV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1065 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632685"></a>

## operation::Conversion::createEckertVI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1071 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertVI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632686"></a>

## operation::Conversion::createEquidistantCylindrical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1077 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEquidistantCylindrical(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632687"></a>

## operation::Conversion::createEquidistantCylindricalSpherical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1083 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEquidistantCylindricalSpherical(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632688"></a>

## operation::Conversion::createGall

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1091 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGall(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632689"></a>

## operation::Conversion::createGoodeHomolosine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1097 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGoodeHomolosine(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632690"></a>

## operation::Conversion::createInterruptedGoodeHomolosine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1103 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createInterruptedGoodeHomolosine(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632691"></a>

## operation::Conversion::createGeostationarySatelliteSweepX

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1108 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeostationarySatelliteSweepX(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & height,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632692"></a>

## operation::Conversion::createGeostationarySatelliteSweepY

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1113 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeostationarySatelliteSweepY(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & height,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632693"></a>

## operation::Conversion::createGnomonic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1118 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGnomonic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632694"></a>

## operation::Conversion::createHotineObliqueMercatorVariantA

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1123 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHotineObliqueMercatorVariantA(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeProjectionCentre,const common::Angle & azimuthInitialLine,const common::Angle & angleFromRectifiedToSkrewGrid,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632695"></a>

## operation::Conversion::createHotineObliqueMercatorVariantB

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1132 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHotineObliqueMercatorVariantB(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeProjectionCentre,const common::Angle & azimuthInitialLine,const common::Angle & angleFromRectifiedToSkrewGrid,const common::Scale & scale,const common::Length & eastingProjectionCentre,const common::Length & northingProjectionCentre)
```

Реализация для этой записи пока не установлена.

<a id="sym-632696"></a>

## operation::Conversion::createHotineObliqueMercatorTwoPointNaturalOrigin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1143 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHotineObliqueMercatorTwoPointNaturalOrigin(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & latitudePoint1,const common::Angle & longitudePoint1,const common::Angle & latitudePoint2,const common::Angle & longitudePoint2,const common::Scale & scale,const common::Length & eastingProjectionCentre,const common::Length & northingProjectionCentre)
```

Реализация для этой записи пока не установлена.

<a id="sym-632697"></a>

## operation::Conversion::createLabordeObliqueMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1154 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLabordeObliqueMercator(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeProjectionCentre,const common::Angle & azimuthInitialLine,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632698"></a>

## operation::Conversion::createInternationalMapWorldPolyconic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1162 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createInternationalMapWorldPolyconic(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632699"></a>

## operation::Conversion::createKrovakNorthOriented

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1169 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createKrovakNorthOriented(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeOfOrigin,const common::Angle & colatitudeConeAxis,const common::Angle & latitudePseudoStandardParallel,const common::Scale & scaleFactorPseudoStandardParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632700"></a>

## operation::Conversion::createKrovak

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1180 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createKrovak(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeOfOrigin,const common::Angle & colatitudeConeAxis,const common::Angle & latitudePseudoStandardParallel,const common::Scale & scaleFactorPseudoStandardParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632701"></a>

## operation::Conversion::createLambertAzimuthalEqualArea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1190 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertAzimuthalEqualArea(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632702"></a>

## operation::Conversion::createMillerCylindrical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1197 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMillerCylindrical(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632703"></a>

## operation::Conversion::createMercatorVariantA

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1202 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMercatorVariantA(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632704"></a>

## operation::Conversion::createMercatorVariantB

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1209 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMercatorVariantB(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632705"></a>

## operation::Conversion::createPopularVisualisationPseudoMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1215 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPopularVisualisationPseudoMercator(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632706"></a>

## operation::Conversion::createMollweide

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1221 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMollweide(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632707"></a>

## operation::Conversion::createNewZealandMappingGrid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1226 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createNewZealandMappingGrid(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632708"></a>

## operation::Conversion::createObliqueStereographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1231 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createObliqueStereographic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632709"></a>

## operation::Conversion::createOrthographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1237 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createOrthographic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632710"></a>

## operation::Conversion::createAmericanPolyconic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1242 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAmericanPolyconic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632711"></a>

## operation::Conversion::createPolarStereographicVariantA

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1247 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPolarStereographicVariantA(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632712"></a>

## operation::Conversion::createPolarStereographicVariantB

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1253 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPolarStereographicVariantB(const util::PropertyMap & properties,const common::Angle & latitudeStandardParallel,const common::Angle & longitudeOfOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632713"></a>

## operation::Conversion::createRobinson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1261 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createRobinson(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632714"></a>

## operation::Conversion::createSinusoidal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1267 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createSinusoidal(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632715"></a>

## operation::Conversion::createStereographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1272 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createStereographic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632716"></a>

## operation::Conversion::createVanDerGrinten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1279 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createVanDerGrinten(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632717"></a>

## operation::Conversion::createWagnerI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1285 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632718"></a>

## operation::Conversion::createWagnerII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1291 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632719"></a>

## operation::Conversion::createWagnerIII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1297 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerIII(const util::PropertyMap & properties,const common::Angle & latitudeTrueScale,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632720"></a>

## operation::Conversion::createWagnerIV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1304 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerIV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632721"></a>

## operation::Conversion::createWagnerV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1310 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632722"></a>

## operation::Conversion::createWagnerVI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1316 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerVI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632723"></a>

## operation::Conversion::createWagnerVII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1322 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerVII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632724"></a>

## operation::Conversion::createQuadrilateralizedSphericalCube

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1327 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createQuadrilateralizedSphericalCube(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632725"></a>

## operation::Conversion::createSphericalCrossTrackHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1332 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createSphericalCrossTrackHeight(const util::PropertyMap & properties,const common::Angle & pegPointLat,const common::Angle & pegPointLong,const common::Angle & pegPointHeading,const common::Length & pegPointHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-632726"></a>

## operation::Conversion::createEqualEarth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1338 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEqualEarth(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632727"></a>

## operation::Conversion::createVerticalPerspective

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1344 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createVerticalPerspective(const util::PropertyMap & properties,const common::Angle & topoOriginLat,const common::Angle & topoOriginLong,const common::Length & topoOriginHeight,const common::Length & viewPointHeight,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-632728"></a>

## operation::Conversion::createPoleRotationGRIBConvention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1352 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPoleRotationGRIBConvention(const util::PropertyMap & properties,const common::Angle & southPoleLatInUnrotatedCRS,const common::Angle & southPoleLongInUnrotatedCRS,const common::Angle & axisRotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-632729"></a>

## operation::Conversion::createPoleRotationNetCDFCFConvention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1358 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPoleRotationNetCDFCFConvention(const util::PropertyMap & properties,const common::Angle & gridNorthPoleLatitude,const common::Angle & gridNorthPoleLongitude,const common::Angle & northPoleGridLongitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-632730"></a>

## operation::Conversion::createChangeVerticalUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1365 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createChangeVerticalUnit(const util::PropertyMap & properties,const common::Scale & factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-632731"></a>

## operation::Conversion::createChangeVerticalUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1369 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createChangeVerticalUnit(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632732"></a>

## operation::Conversion::createHeightDepthReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1372 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHeightDepthReversal(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632733"></a>

## operation::Conversion::createAxisOrderReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1374 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAxisOrderReversal(bool is3D)
```

Реализация для этой записи пока не установлена.

<a id="sym-632734"></a>

## operation::Conversion::createGeographicGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1377 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographicGeocentric(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632735"></a>

## operation::Conversion::createGeographic2DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1380 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographic2DOffsets(const util::PropertyMap & properties,const common::Angle & offsetLat,const common::Angle & offsetLon)
```

Реализация для этой записи пока не установлена.

<a id="sym-632736"></a>

## operation::Conversion::createGeographic3DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1384 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographic3DOffsets(const util::PropertyMap & properties,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-632737"></a>

## operation::Conversion::createGeographic2DWithHeightOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1388 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographic2DWithHeightOffsets(const util::PropertyMap & properties,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-632738"></a>

## operation::Conversion::createVerticalOffset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1393 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createVerticalOffset(const util::PropertyMap & properties,const common::Length & offsetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-632739"></a>

## operation::Conversion::convertToOtherMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1396 · prototype

```
PROJ_DLL ConversionPtr operation::Conversion::convertToOtherMethod(int targetEPSGCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632740"></a>

## operation::Conversion::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1404 · prototype

```
PROJ_INTERNAL void operation::Conversion::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632741"></a>

## operation::Conversion::getESRIMethodName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1407 · prototype

```
PROJ_INTERNAL const char * operation::Conversion::getESRIMethodName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632742"></a>

## operation::Conversion::getWKT1GDALMethodName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1409 · prototype

```
PROJ_INTERNAL const char * operation::Conversion::getWKT1GDALMethodName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632743"></a>

## operation::Conversion::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1411 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632744"></a>

## operation::Conversion::alterParametersLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1413 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::alterParametersLinearUnit(const common::UnitOfMeasure & unit,bool convertToNewUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632745"></a>

## operation::Conversion::createGeographicGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1417 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::createGeographicGeocentric(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-632746"></a>

## operation::Conversion::createGeographicGeocentricLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1421 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::createGeographicGeocentricLatitude(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-632747"></a>

## operation::Conversion::Conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1428 · prototype

```
PROJ_INTERNAL operation::Conversion::Conversion(const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-632748"></a>

## operation::Conversion::Conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1430 · prototype

```
PROJ_INTERNAL operation::Conversion::Conversion(const Conversion & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632749"></a>

## operation::Conversion::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1433 · prototype

```
INLINED_MAKE_SHARED operation::Conversion::PROJ_FRIEND(crs::ProjectedCRS)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632750"></a>

## operation::Conversion::addWKTExtensionNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1434 · prototype

```
PROJ_INTERNAL bool operation::Conversion::addWKTExtensionNode(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632751"></a>

## operation::Conversion::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1436 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::Conversion::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632752"></a>

## operation::Conversion::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1440 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Conversion & operation::Conversion::operator =(const Conversion & other)
```

Явное объявление · строки 1440–1440

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632753"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1443 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & properties,int method_epsg_code,const std::vector<ParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-632754"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1447 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & properties,const char * method_wkt2_name,const std::vector<ParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-632755"></a>

## operation::Transformation::~Transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1470 · prototype

```
PROJ_DLL operation::Transformation::~Transformation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632756"></a>

## operation::Transformation::sourceCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1473 · prototype

```
PROJ_DLL const crs::CRSNNPtr & operation::Transformation::sourceCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-632757"></a>

## operation::Transformation::targetCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1474 · prototype

```
PROJ_DLL const crs::CRSNNPtr & operation::Transformation::targetCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-632758"></a>

## operation::Transformation::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1476 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::Transformation::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632759"></a>

## operation::Transformation::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1479 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::create(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632760"></a>

## operation::Transformation::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1488 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::create(const util::PropertyMap & propertiesTransformation,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const util::PropertyMap & propertiesOperationMethod,const std::vector<OperationParameterNNPtr> & parameters,const std::vector<ParameterValueNNPtr> & values,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632761"></a>

## operation::Transformation::createGeocentricTranslations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1497 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeocentricTranslations(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632762"></a>

## operation::Transformation::createPositionVector

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1503 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createPositionVector(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632763"></a>

## operation::Transformation::createCoordinateFrameRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1511 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createCoordinateFrameRotation(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632764"></a>

## operation::Transformation::createTimeDependentPositionVector

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1519 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createTimeDependentPositionVector(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,double rateTranslationX,double rateTranslationY,double rateTranslationZ,double rateRotationX,double rateRotationY,double rateRotationZ,double rateScaleDifference,double referenceEpochYear,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632765"></a>

## operation::Transformation::createTimeDependentCoordinateFrameRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1532 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createTimeDependentCoordinateFrameRotation(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,double rateTranslationX,double rateTranslationY,double rateTranslationZ,double rateRotationX,double rateRotationY,double rateRotationZ,double rateScaleDifference,double referenceEpochYear,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632766"></a>

## operation::Transformation::createTOWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1544 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createTOWGS84(const crs::CRSNNPtr & sourceCRSIn,const std::vector<double> & TOWGS84Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-632767"></a>

## operation::Transformation::createNTv2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1548 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createNTv2(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const std::string & filename,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632768"></a>

## operation::Transformation::createMolodensky

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1553 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createMolodensky(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double semiMajorAxisDifferenceMetre,double flattingDifference,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632769"></a>

## operation::Transformation::createAbridgedMolodensky

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1560 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createAbridgedMolodensky(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double semiMajorAxisDifferenceMetre,double flattingDifference,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632770"></a>

## operation::Transformation::createGravityRelatedHeightToGeographic3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1568 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGravityRelatedHeightToGeographic3D(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const std::string & filename,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632771"></a>

## operation::Transformation::createVERTCON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1574 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createVERTCON(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const std::string & filename,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632772"></a>

## operation::Transformation::createLongitudeRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1579 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createLongitudeRotation(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-632773"></a>

## operation::Transformation::createGeographic2DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1583 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeographic2DOffsets(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offsetLat,const common::Angle & offsetLon,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632774"></a>

## operation::Transformation::createGeographic3DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1589 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeographic3DOffsets(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632775"></a>

## operation::Transformation::createGeographic2DWithHeightOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1595 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeographic2DWithHeightOffsets(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632776"></a>

## operation::Transformation::createVerticalOffset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1601 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createVerticalOffset(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Length & offsetHeight,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632777"></a>

## operation::Transformation::createChangeVerticalUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1606 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createChangeVerticalUnit(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Scale & factor,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632778"></a>

## operation::Transformation::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1617 · prototype

```
PROJ_FOR_TEST std::vector<double> operation::Transformation::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632779"></a>

## operation::Transformation::getHeightToGeographic3DFilename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1619 · prototype

```
PROJ_INTERNAL const std::string & operation::Transformation::getHeightToGeographic3DFilename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632780"></a>

## operation::Transformation::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1621 · prototype

```
PROJ_INTERNAL void operation::Transformation::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632781"></a>

## operation::Transformation::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1624 · prototype

```
PROJ_INTERNAL void operation::Transformation::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632782"></a>

## operation::Transformation::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1627 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632783"></a>

## operation::Transformation::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1630 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632784"></a>

## operation::Transformation::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1634 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632785"></a>

## operation::Transformation::isGeographic3DToGravityRelatedHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1638 · prototype

```
PROJ_INTERNAL bool operation::Transformation::isGeographic3DToGravityRelatedHeight(const OperationMethodNNPtr & method,bool allowInverse)
```

Реализация для этой записи пока не установлена.

<a id="sym-632786"></a>

## operation::Transformation::Transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1643 · prototype

```
PROJ_INTERNAL operation::Transformation::Transformation(const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632787"></a>

## operation::Transformation::Transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1649 · prototype

```
PROJ_INTERNAL operation::Transformation::Transformation(const Transformation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632788"></a>

## operation::Transformation::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1652 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL void operation::Transformation::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632789"></a>

## operation::Transformation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1655 · prototype

```
operation::Transformation::PROJ_FRIEND(CoordinateOperationFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632790"></a>

## operation::Transformation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1656 · prototype

```
operation::Transformation::PROJ_FRIEND(SingleOperation)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-632791"></a>

## operation::Transformation::inverseAsTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1657 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::inverseAsTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632792"></a>

## operation::Transformation::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1659 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::Transformation::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632793"></a>

## operation::PointMotionOperation::~PointMotionOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1685 · prototype

```
PROJ_DLL operation::PointMotionOperation::~PointMotionOperation()
```

Комментарий исходника

```
TODO
! @cond Doxygen_Suppress
```

<a id="sym-632794"></a>

## operation::PointMotionOperation::PointMotionOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1689 · prototype

```
operation::PointMotionOperation::PointMotionOperation(const PointMotionOperation &)
```

Явное объявление · строки 1689–1689

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632795"></a>

## operation::ConcatenatedOperation::~ConcatenatedOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1713 · prototype

```
PROJ_DLL operation::ConcatenatedOperation::~ConcatenatedOperation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632796"></a>

## operation::ConcatenatedOperation::operations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1716 · prototype

```
PROJ_DLL const std::vector<CoordinateOperationNNPtr> & operation::ConcatenatedOperation::operations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632797"></a>

## operation::ConcatenatedOperation::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1718 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::ConcatenatedOperation::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632798"></a>

## operation::ConcatenatedOperation::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1721 · prototype

```
PROJ_DLL ConcatenatedOperationNNPtr operation::ConcatenatedOperation::create(const util::PropertyMap & properties,const std::vector<CoordinateOperationNNPtr> & operationsIn,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-632799"></a>

## operation::ConcatenatedOperation::createComputeMetadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1726 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::ConcatenatedOperation::createComputeMetadata(const std::vector<CoordinateOperationNNPtr> & operationsIn,bool checkExtent)
```

Реализация для этой записи пока не установлена.

<a id="sym-632800"></a>

## operation::ConcatenatedOperation::gridsNeeded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1731 · prototype

```
PROJ_DLL std::set<GridDescription> operation::ConcatenatedOperation::gridsNeeded(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632801"></a>

## operation::ConcatenatedOperation::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1741 · prototype

```
PROJ_INTERNAL bool operation::ConcatenatedOperation::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632802"></a>

## operation::ConcatenatedOperation::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1747 · prototype

```
PROJ_INTERNAL void operation::ConcatenatedOperation::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632803"></a>

## operation::ConcatenatedOperation::fixStepsDirection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1751 · prototype

```
PROJ_INTERNAL void operation::ConcatenatedOperation::fixStepsDirection(const crs::CRSNNPtr & concatOpSourceCRS,const crs::CRSNNPtr & concatOpTargetCRS,std::vector<CoordinateOperationNNPtr> & operationsInOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-632804"></a>

## operation::ConcatenatedOperation::ConcatenatedOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1757 · prototype

```
PROJ_INTERNAL operation::ConcatenatedOperation::ConcatenatedOperation(const ConcatenatedOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632805"></a>

## operation::ConcatenatedOperation::ConcatenatedOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1758 · prototype

```
PROJ_INTERNAL operation::ConcatenatedOperation::ConcatenatedOperation(const std::vector<CoordinateOperationNNPtr> & operationsIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632806"></a>

## operation::ConcatenatedOperation::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1761 · prototype

```
PROJ_INTERNAL void operation::ConcatenatedOperation::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632807"></a>

## operation::ConcatenatedOperation::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1764 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::ConcatenatedOperation::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632808"></a>

## operation::ConcatenatedOperation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1771 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ConcatenatedOperation & operation::ConcatenatedOperation::operator =(const ConcatenatedOperation & other)
```

Явное объявление · строки 1771–1771

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632809"></a>

## operation::CoordinateOperationContext::~CoordinateOperationContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1794 · prototype

```
PROJ_DLL operation::CoordinateOperationContext::~CoordinateOperationContext()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632810"></a>

## operation::CoordinateOperationContext::getAuthorityFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1797 · prototype

```
PROJ_DLL const io::AuthorityFactoryPtr & operation::CoordinateOperationContext::getAuthorityFactory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632811"></a>

## operation::CoordinateOperationContext::getAreaOfInterest

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1799 · prototype

```
PROJ_DLL const metadata::ExtentPtr & operation::CoordinateOperationContext::getAreaOfInterest() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632812"></a>

## operation::CoordinateOperationContext::setAreaOfInterest

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1801 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setAreaOfInterest(const metadata::ExtentPtr & extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-632813"></a>

## operation::CoordinateOperationContext::getDesiredAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1803 · prototype

```
PROJ_DLL double operation::CoordinateOperationContext::getDesiredAccuracy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632814"></a>

## operation::CoordinateOperationContext::setDesiredAccuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1805 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setDesiredAccuracy(double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-632815"></a>

## operation::CoordinateOperationContext::setAllowBallparkTransformations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1807 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setAllowBallparkTransformations(bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-632816"></a>

## operation::CoordinateOperationContext::getAllowBallparkTransformations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1809 · prototype

```
PROJ_DLL bool operation::CoordinateOperationContext::getAllowBallparkTransformations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632817"></a>

## operation::CoordinateOperationContext::setSourceAndTargetCRSExtentUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1827 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setSourceAndTargetCRSExtentUse(SourceTargetCRSExtentUse use)
```

Реализация для этой записи пока не установлена.

<a id="sym-632818"></a>

## operation::CoordinateOperationContext::getSourceAndTargetCRSExtentUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1829 · prototype

```
PROJ_DLL SourceTargetCRSExtentUse operation::CoordinateOperationContext::getSourceAndTargetCRSExtentUse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632819"></a>

## operation::CoordinateOperationContext::setSpatialCriterion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1842 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setSpatialCriterion(SpatialCriterion criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-632820"></a>

## operation::CoordinateOperationContext::getSpatialCriterion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1844 · prototype

```
PROJ_DLL SpatialCriterion operation::CoordinateOperationContext::getSpatialCriterion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632821"></a>

## operation::CoordinateOperationContext::setUsePROJAlternativeGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1846 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setUsePROJAlternativeGridNames(bool usePROJNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-632822"></a>

## operation::CoordinateOperationContext::getUsePROJAlternativeGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1848 · prototype

```
PROJ_DLL bool operation::CoordinateOperationContext::getUsePROJAlternativeGridNames() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632823"></a>

## operation::CoordinateOperationContext::setDiscardSuperseded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1850 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setDiscardSuperseded(bool discard)
```

Реализация для этой записи пока не установлена.

<a id="sym-632824"></a>

## operation::CoordinateOperationContext::getDiscardSuperseded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1852 · prototype

```
PROJ_DLL bool operation::CoordinateOperationContext::getDiscardSuperseded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632825"></a>

## operation::CoordinateOperationContext::setGridAvailabilityUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1874 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setGridAvailabilityUse(GridAvailabilityUse use)
```

Реализация для этой записи пока не установлена.

<a id="sym-632826"></a>

## operation::CoordinateOperationContext::getGridAvailabilityUse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1876 · prototype

```
PROJ_DLL GridAvailabilityUse operation::CoordinateOperationContext::getGridAvailabilityUse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632827"></a>

## operation::CoordinateOperationContext::setAllowUseIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1891 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setAllowUseIntermediateCRS(IntermediateCRSUse use)
```

Реализация для этой записи пока не установлена.

<a id="sym-632828"></a>

## operation::CoordinateOperationContext::getAllowUseIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1893 · prototype

```
PROJ_DLL IntermediateCRSUse operation::CoordinateOperationContext::getAllowUseIntermediateCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632829"></a>

## operation::CoordinateOperationContext::setIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1896 · prototype

```
PROJ_DLL void operation::CoordinateOperationContext::setIntermediateCRS(const std::vector<std::pair<std::string,std::string>> & intermediateCRSAuthCodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-632830"></a>

## operation::CoordinateOperationContext::getIntermediateCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1900 · prototype

```
PROJ_DLL const std::vector<std::pair<std::string,std::string>> & operation::CoordinateOperationContext::getIntermediateCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632831"></a>

## operation::CoordinateOperationContext::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1903 · prototype

```
PROJ_DLL CoordinateOperationContextNNPtr operation::CoordinateOperationContext::create(const io::AuthorityFactoryPtr & authorityFactory,const metadata::ExtentPtr & extent,double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-632832"></a>

## operation::CoordinateOperationContext::CoordinateOperationContext

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1907 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationContext::CoordinateOperationContext()
```

Реализация для этой записи пока не установлена.

<a id="sym-632833"></a>

## operation::CoordinateOperationFactory::~CoordinateOperationFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1934 · prototype

```
PROJ_DLL operation::CoordinateOperationFactory::~CoordinateOperationFactory()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632834"></a>

## operation::CoordinateOperationFactory::createOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1937 · prototype

```
PROJ_DLL CoordinateOperationPtr operation::CoordinateOperationFactory::createOperation(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632835"></a>

## operation::CoordinateOperationFactory::createOperations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1941 · prototype

```
PROJ_DLL std::vector<CoordinateOperationNNPtr> operation::CoordinateOperationFactory::createOperations(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS,const CoordinateOperationContextNNPtr & context) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632836"></a>

## operation::CoordinateOperationFactory::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1945 · prototype

```
PROJ_DLL CoordinateOperationFactoryNNPtr operation::CoordinateOperationFactory::create()
```

Реализация для этой записи пока не установлена.

<a id="sym-632837"></a>

## operation::CoordinateOperationFactory::CoordinateOperationFactory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinateoperation.hpp, строка 1948 · prototype

```
PROJ_INTERNAL operation::CoordinateOperationFactory::CoordinateOperationFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-632838"></a>

## cs::AxisDirection::valueOf

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 60 · prototype

```
PROJ_DLL const AxisDirection * cs::AxisDirection::valueOf(const std::string & nameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632839"></a>

## cs::AxisDirection::AxisDirection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 106 · prototype

```
cs::AxisDirection::AxisDirection(const std::string & nameIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632840"></a>

## cs::Meridian::~Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 130 · prototype

```
PROJ_DLL cs::Meridian::~Meridian()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632841"></a>

## cs::Meridian::longitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 133 · prototype

```
PROJ_DLL const common::Angle & cs::Meridian::longitude()
```

Реализация для этой записи пока не установлена.

<a id="sym-632842"></a>

## cs::Meridian::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 136 · prototype

```
PROJ_DLL MeridianNNPtr cs::Meridian::create(const common::Angle & longitudeIn)
```

Комментарий исходника

```
non-standard
```

<a id="sym-632843"></a>

## cs::Meridian::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 139 · prototype

```
PROJ_INTERNAL void cs::Meridian::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632844"></a>

## cs::Meridian::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 142 · prototype

```
PROJ_INTERNAL void cs::Meridian::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632845"></a>

## cs::Meridian::Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 151 · prototype

```
PROJ_INTERNAL cs::Meridian::Meridian(const common::Angle & longitudeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632846"></a>

## cs::Meridian::Meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 156 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::Meridian::Meridian(const Meridian & other)
```

Явное объявление · строки 156–156

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632847"></a>

## cs::Meridian::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 157 · prototype

```
Meridian & cs::Meridian::operator =(const Meridian & other)
```

Явное объявление · строки 157–157

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632848"></a>

## cs::CoordinateSystemAxis::~CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 176 · prototype

```
PROJ_DLL cs::CoordinateSystemAxis::~CoordinateSystemAxis()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632849"></a>

## cs::CoordinateSystemAxis::abbreviation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 179 · prototype

```
PROJ_DLL const std::string & cs::CoordinateSystemAxis::abbreviation()
```

Реализация для этой записи пока не установлена.

<a id="sym-632850"></a>

## cs::CoordinateSystemAxis::direction

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 180 · prototype

```
PROJ_DLL const AxisDirection & cs::CoordinateSystemAxis::direction()
```

Реализация для этой записи пока не установлена.

<a id="sym-632851"></a>

## cs::CoordinateSystemAxis::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 181 · prototype

```
PROJ_DLL const common::UnitOfMeasure & cs::CoordinateSystemAxis::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-632852"></a>

## cs::CoordinateSystemAxis::minimumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 182 · prototype

```
PROJ_DLL const util::optional<double> & cs::CoordinateSystemAxis::minimumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632853"></a>

## cs::CoordinateSystemAxis::maximumValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 183 · prototype

```
PROJ_DLL const util::optional<double> & cs::CoordinateSystemAxis::maximumValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-632854"></a>

## cs::CoordinateSystemAxis::meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 184 · prototype

```
PROJ_DLL const MeridianPtr & cs::CoordinateSystemAxis::meridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-632855"></a>

## cs::CoordinateSystemAxis::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 188 · prototype

```
PROJ_DLL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::create(const util::PropertyMap & properties,const std::string & abbreviationIn,const AxisDirection & directionIn,const common::UnitOfMeasure & unitIn,const MeridianPtr & meridianIn=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-632856"></a>

## cs::CoordinateSystemAxis::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 203 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToWKT(io::WKTFormatter * formatter,int order,bool disableAbbrev) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632857"></a>

## cs::CoordinateSystemAxis::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 206 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632858"></a>

## cs::CoordinateSystemAxis::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 209 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystemAxis::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632859"></a>

## cs::CoordinateSystemAxis::normalizeAxisName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 212 · prototype

```
PROJ_INTERNAL std::string cs::CoordinateSystemAxis::normalizeAxisName(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-632860"></a>

## cs::CoordinateSystemAxis::createLAT_NORTH

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 215 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::createLAT_NORTH(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632861"></a>

## cs::CoordinateSystemAxis::createLONG_EAST

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 217 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::createLONG_EAST(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632862"></a>

## cs::CoordinateSystemAxis::alterUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 220 · prototype

```
PROJ_INTERNAL CoordinateSystemAxisNNPtr cs::CoordinateSystemAxis::alterUnit(const common::UnitOfMeasure & newUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632863"></a>

## cs::CoordinateSystemAxis::CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 226 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::CoordinateSystemAxis::CoordinateSystemAxis(const CoordinateSystemAxis & other)
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632864"></a>

## cs::CoordinateSystemAxis::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 227 · prototype

```
CoordinateSystemAxis & cs::CoordinateSystemAxis::operator =(const CoordinateSystemAxis & other)
```

Явное объявление · строки 227–227

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632865"></a>

## cs::CoordinateSystemAxis::CoordinateSystemAxis

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 229 · prototype

```
PROJ_INTERNAL cs::CoordinateSystemAxis::CoordinateSystemAxis()
```

Реализация для этой записи пока не установлена.

<a id="sym-632866"></a>

## cs::CoordinateSystem::~CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 250 · prototype

```
PROJ_DLL cs::CoordinateSystem::~CoordinateSystem()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632867"></a>

## cs::CoordinateSystem::axisList

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 254 · prototype

```
PROJ_DLL const std::vector<CoordinateSystemAxisNNPtr> & cs::CoordinateSystem::axisList()
```

Реализация для этой записи пока не установлена.

<a id="sym-632868"></a>

## cs::CoordinateSystem::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 263 · prototype

```
PROJ_INTERNAL void cs::CoordinateSystem::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632869"></a>

## cs::CoordinateSystem::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 266 · prototype

```
PROJ_INTERNAL std::string cs::CoordinateSystem::getWKT2Type(bool) const
```

Явное объявление · строки 266–266

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632870"></a>

## cs::CoordinateSystem::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 268 · prototype

```
PROJ_INTERNAL bool cs::CoordinateSystem::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632871"></a>

## cs::CoordinateSystem::CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 276 · prototype

```
PROJ_INTERNAL cs::CoordinateSystem::CoordinateSystem(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632872"></a>

## cs::CoordinateSystem::CoordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 281 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA cs::CoordinateSystem::CoordinateSystem(const CoordinateSystem & other)
```

Явное объявление · строки 281–281

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632873"></a>

## cs::CoordinateSystem::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 282 · prototype

```
CoordinateSystem & cs::CoordinateSystem::operator =(const CoordinateSystem & other)
```

Явное объявление · строки 282–282

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632874"></a>

## cs::SphericalCS::~SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 310 · prototype

```
PROJ_DLL cs::SphericalCS::~SphericalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632875"></a>

## cs::SphericalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 316 · prototype

```
PROJ_DLL SphericalCSNNPtr cs::SphericalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-632876"></a>

## cs::SphericalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 322 · prototype

```
PROJ_DLL SphericalCSNNPtr cs::SphericalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-632877"></a>

## cs::SphericalCS::SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 327 · prototype

```
PROJ_INTERNAL cs::SphericalCS::SphericalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632878"></a>

## cs::SphericalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 331 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::SphericalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 331–333

```
332 Возвращает "spherical"
```

<a id="sym-632879"></a>

## cs::SphericalCS::SphericalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 336 · prototype

```
cs::SphericalCS::SphericalCS(const SphericalCS & other)
```

Явное объявление · строки 336–336

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632880"></a>

## cs::EllipsoidalCS::~EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 358 · prototype

```
PROJ_DLL cs::EllipsoidalCS::~EllipsoidalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632881"></a>

## cs::EllipsoidalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 363 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-632882"></a>

## cs::EllipsoidalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 368 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-632883"></a>

## cs::EllipsoidalCS::createLatitudeLongitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 374 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLatitudeLongitude(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632884"></a>

## cs::EllipsoidalCS::createLatitudeLongitudeEllipsoidalHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 376 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLatitudeLongitudeEllipsoidalHeight(const common::UnitOfMeasure & angularUnit,const common::UnitOfMeasure & linearUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632885"></a>

## cs::EllipsoidalCS::createLongitudeLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 381 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLongitudeLatitude(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632886"></a>

## cs::EllipsoidalCS::createLongitudeLatitudeEllipsoidalHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 383 · prototype

```
PROJ_DLL EllipsoidalCSNNPtr cs::EllipsoidalCS::createLongitudeLatitudeEllipsoidalHeight(const common::UnitOfMeasure & angularUnit,const common::UnitOfMeasure & linearUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632887"></a>

## cs::EllipsoidalCS::axisOrder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 403 · prototype

```
PROJ_INTERNAL AxisOrder cs::EllipsoidalCS::axisOrder() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632888"></a>

## cs::EllipsoidalCS::alterAngularUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 406 · prototype

```
PROJ_INTERNAL EllipsoidalCSNNPtr cs::EllipsoidalCS::alterAngularUnit(const common::UnitOfMeasure & angularUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632889"></a>

## cs::EllipsoidalCS::alterLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 409 · prototype

```
PROJ_INTERNAL EllipsoidalCSNNPtr cs::EllipsoidalCS::alterLinearUnit(const common::UnitOfMeasure & linearUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632890"></a>

## cs::EllipsoidalCS::EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 414 · prototype

```
PROJ_INTERNAL cs::EllipsoidalCS::EllipsoidalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632891"></a>

## cs::EllipsoidalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 418 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::EllipsoidalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 418–420

```
419 Возвращает "ellipsoidal"
```

<a id="sym-632892"></a>

## cs::EllipsoidalCS::EllipsoidalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 423 · prototype

```
cs::EllipsoidalCS::EllipsoidalCS(const EllipsoidalCS & other)
```

Явное объявление · строки 423–423

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632893"></a>

## cs::VerticalCS::~VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 445 · prototype

```
PROJ_DLL cs::VerticalCS::~VerticalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632894"></a>

## cs::VerticalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 449 · prototype

```
PROJ_DLL VerticalCSNNPtr cs::VerticalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632895"></a>

## cs::VerticalCS::createGravityRelatedHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 453 · prototype

```
PROJ_DLL VerticalCSNNPtr cs::VerticalCS::createGravityRelatedHeight(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632896"></a>

## cs::VerticalCS::VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 463 · prototype

```
PROJ_INTERNAL cs::VerticalCS::VerticalCS(const CoordinateSystemAxisNNPtr & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632897"></a>

## cs::VerticalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 466 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::VerticalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 466–468

```
467 Возвращает "vertical"
```

<a id="sym-632898"></a>

## cs::VerticalCS::VerticalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 471 · prototype

```
cs::VerticalCS::VerticalCS(const VerticalCS & other)
```

Явное объявление · строки 471–471

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632899"></a>

## cs::CartesianCS::~CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 494 · prototype

```
PROJ_DLL cs::CartesianCS::~CartesianCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632900"></a>

## cs::CartesianCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 498 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2)
```

Реализация для этой записи пока не установлена.

<a id="sym-632901"></a>

## cs::CartesianCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 502 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis1,const CoordinateSystemAxisNNPtr & axis2,const CoordinateSystemAxisNNPtr & axis3)
```

Реализация для этой записи пока не установлена.

<a id="sym-632902"></a>

## cs::CartesianCS::createEastingNorthing

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 508 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createEastingNorthing(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632903"></a>

## cs::CartesianCS::createNorthingEasting

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 511 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createNorthingEasting(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632904"></a>

## cs::CartesianCS::createNorthPoleEastingSouthNorthingSouth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 514 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createNorthPoleEastingSouthNorthingSouth(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632905"></a>

## cs::CartesianCS::createSouthPoleEastingNorthNorthingNorth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 517 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createSouthPoleEastingNorthNorthingNorth(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632906"></a>

## cs::CartesianCS::createWestingSouthing

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 520 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createWestingSouthing(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632907"></a>

## cs::CartesianCS::createGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 523 · prototype

```
PROJ_DLL CartesianCSNNPtr cs::CartesianCS::createGeocentric(const common::UnitOfMeasure & unit)
```

Реализация для этой записи пока не установлена.

<a id="sym-632908"></a>

## cs::CartesianCS::CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 533 · prototype

```
PROJ_INTERNAL cs::CartesianCS::CartesianCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632909"></a>

## cs::CartesianCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 537 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::CartesianCS::getWKT2Type(bool) const
```

Границы Ctags · строки 537–539

```
538 Возвращает "Cartesian"
```

<a id="sym-632910"></a>

## cs::CartesianCS::CartesianCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 542 · prototype

```
cs::CartesianCS::CartesianCS(const CartesianCS & other)
```

Явное объявление · строки 542–542

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632911"></a>

## cs::OrdinalCS::~OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 563 · prototype

```
PROJ_DLL cs::OrdinalCS::~OrdinalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632912"></a>

## cs::OrdinalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 567 · prototype

```
PROJ_DLL OrdinalCSNNPtr cs::OrdinalCS::create(const util::PropertyMap & properties,const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632913"></a>

## cs::OrdinalCS::OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 571 · prototype

```
PROJ_INTERNAL cs::OrdinalCS::OrdinalCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632914"></a>

## cs::OrdinalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 575 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::OrdinalCS::getWKT2Type(bool) const
```

Границы Ctags · строки 575–577

```
576 Возвращает "ordinal"
```

<a id="sym-632915"></a>

## cs::OrdinalCS::OrdinalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 580 · prototype

```
cs::OrdinalCS::OrdinalCS(const OrdinalCS & other)
```

Явное объявление · строки 580–580

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632916"></a>

## cs::ParametricCS::~ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 599 · prototype

```
PROJ_DLL cs::ParametricCS::~ParametricCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632917"></a>

## cs::ParametricCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 603 · prototype

```
PROJ_DLL ParametricCSNNPtr cs::ParametricCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632918"></a>

## cs::ParametricCS::ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 607 · prototype

```
PROJ_INTERNAL cs::ParametricCS::ParametricCS(const std::vector<CoordinateSystemAxisNNPtr> & axisIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632919"></a>

## cs::ParametricCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 611 · function

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::ParametricCS::getWKT2Type(bool) const
```

Границы Ctags · строки 611–613

```
612 Возвращает "parametric"
```

<a id="sym-632920"></a>

## cs::ParametricCS::ParametricCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 616 · prototype

```
cs::ParametricCS::ParametricCS(const ParametricCS & other)
```

Явное объявление · строки 616–616

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632921"></a>

## cs::TemporalCS::~TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 637 · prototype

```
PROJ_DLL cs::TemporalCS::~TemporalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632922"></a>

## cs::TemporalCS::TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 641 · prototype

```
PROJ_INTERNAL cs::TemporalCS::TemporalCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632923"></a>

## cs::TemporalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 645 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalCS::getWKT2Type(bool use2019Keywords) const
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632924"></a>

## cs::TemporalCS::TemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 648 · prototype

```
cs::TemporalCS::TemporalCS(const TemporalCS & other)
```

Явное объявление · строки 648–648

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632925"></a>

## cs::DateTimeTemporalCS::~DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 671 · prototype

```
PROJ_DLL cs::DateTimeTemporalCS::~DateTimeTemporalCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632926"></a>

## cs::DateTimeTemporalCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 675 · prototype

```
PROJ_DLL DateTimeTemporalCSNNPtr cs::DateTimeTemporalCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632927"></a>

## cs::DateTimeTemporalCS::DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 679 · prototype

```
PROJ_INTERNAL cs::DateTimeTemporalCS::DateTimeTemporalCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632928"></a>

## cs::DateTimeTemporalCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 683 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::DateTimeTemporalCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632929"></a>

## cs::DateTimeTemporalCS::DateTimeTemporalCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 686 · prototype

```
cs::DateTimeTemporalCS::DateTimeTemporalCS(const DateTimeTemporalCS & other)
```

Явное объявление · строки 686–686

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632930"></a>

## cs::TemporalCountCS::~TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 707 · prototype

```
PROJ_DLL cs::TemporalCountCS::~TemporalCountCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632931"></a>

## cs::TemporalCountCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 711 · prototype

```
PROJ_DLL TemporalCountCSNNPtr cs::TemporalCountCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632932"></a>

## cs::TemporalCountCS::TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 715 · prototype

```
PROJ_INTERNAL cs::TemporalCountCS::TemporalCountCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632933"></a>

## cs::TemporalCountCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 719 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalCountCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632934"></a>

## cs::TemporalCountCS::TemporalCountCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 722 · prototype

```
cs::TemporalCountCS::TemporalCountCS(const TemporalCountCS & other)
```

Явное объявление · строки 722–722

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632935"></a>

## cs::TemporalMeasureCS::~TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 743 · prototype

```
PROJ_DLL cs::TemporalMeasureCS::~TemporalMeasureCS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632936"></a>

## cs::TemporalMeasureCS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 747 · prototype

```
PROJ_DLL TemporalMeasureCSNNPtr cs::TemporalMeasureCS::create(const util::PropertyMap & properties,const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632937"></a>

## cs::TemporalMeasureCS::TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 751 · prototype

```
PROJ_INTERNAL cs::TemporalMeasureCS::TemporalMeasureCS(const CoordinateSystemAxisNNPtr & axis)
```

Реализация для этой записи пока не установлена.

<a id="sym-632938"></a>

## cs::TemporalMeasureCS::getWKT2Type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 755 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL std::string cs::TemporalMeasureCS::getWKT2Type(bool use2019Keywords) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632939"></a>

## cs::TemporalMeasureCS::TemporalMeasureCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/coordinatesystem.hpp, строка 758 · prototype

```
cs::TemporalMeasureCS::TemporalMeasureCS(const TemporalMeasureCS & other)
```

Явное объявление · строки 758–758

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-632940"></a>

## crs::CRS::~CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 94 · prototype

```
PROJ_DLL crs::CRS::~CRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632941"></a>

## crs::CRS::extractGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 99 · prototype

```
PROJ_DLL GeodeticCRSPtr crs::CRS::extractGeodeticCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632942"></a>

## crs::CRS::extractGeographicCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 100 · prototype

```
PROJ_DLL GeographicCRSPtr crs::CRS::extractGeographicCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632943"></a>

## crs::CRS::extractVerticalCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 101 · prototype

```
PROJ_DLL VerticalCRSPtr crs::CRS::extractVerticalCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632944"></a>

## crs::CRS::createBoundCRSToWGS84IfPossible

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 102 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::createBoundCRSToWGS84IfPossible(const io::DatabaseContextPtr & dbContext,operation::CoordinateOperationContext::IntermediateCRSUse allowIntermediateCRSUse) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632945"></a>

## crs::CRS::stripVerticalComponent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 106 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::stripVerticalComponent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632946"></a>

## crs::CRS::canonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 108 · prototype

```
PROJ_DLL const BoundCRSPtr & crs::CRS::canonicalBoundCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-632947"></a>

## crs::CRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 111 · prototype

```
PROJ_DLL std::list<std::pair<CRSNNPtr,int>> crs::CRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Вхождение вызова · строки 111–111

```
111 В теле другой функции вызывается identify(const io::AuthorityFactoryPtr &authorityFactory). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632948"></a>

## crs::CRS::getNonDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 114 · prototype

```
PROJ_DLL std::list<CRSNNPtr> crs::CRS::getNonDeprecated(const io::DatabaseContextNNPtr & dbContext) const
```

Вхождение вызова · строки 114–114

```
114 В теле другой функции вызывается getNonDeprecated(const io::DatabaseContextNNPtr &dbContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632949"></a>

## crs::CRS::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 117 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Вхождение вызова · строки 117–118

```
117 В теле другой функции вызывается promoteTo3D(const std::string &newName, const io::DatabaseContextPtr &dbContext). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632950"></a>

## crs::CRS::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 120 · prototype

```
PROJ_DLL CRSNNPtr crs::CRS::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632951"></a>

## crs::CRS::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 128 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632952"></a>

## crs::CRS::alterName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 130 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterName(const std::string & newName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632953"></a>

## crs::CRS::alterId

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 132 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterId(const std::string & authName,const std::string & code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632954"></a>

## crs::CRS::getExtensionProj4

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 135 · prototype

```
PROJ_INTERNAL const std::string & crs::CRS::getExtensionProj4() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632955"></a>

## crs::CRS::alterGeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 138 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterGeodeticCRS(const GeodeticCRSNNPtr & newGeodCRS) const
```

Вхождение вызова · строки 138–138

```
138 В теле другой функции вызывается alterGeodeticCRS(const GeodeticCRSNNPtr &newGeodCRS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632956"></a>

## crs::CRS::alterCSLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 141 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::alterCSLinearUnit(const common::UnitOfMeasure & unit) const
```

Вхождение вызова · строки 141–141

```
141 В теле другой функции вызывается alterCSLinearUnit(const common::UnitOfMeasure &unit). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632957"></a>

## crs::CRS::mustAxisOrderBeSwitchedForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 143 · prototype

```
PROJ_INTERNAL bool crs::CRS::mustAxisOrderBeSwitchedForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632958"></a>

## crs::CRS::applyAxisOrderReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 145 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::applyAxisOrderReversal(const char * nameSuffix) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632959"></a>

## crs::CRS::normalizeForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 147 · prototype

```
PROJ_FOR_TEST CRSNNPtr crs::CRS::normalizeForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632960"></a>

## crs::CRS::allowNonConformantWKT1Export

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 149 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::allowNonConformantWKT1Export() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632961"></a>

## crs::CRS::attachOriginalCompoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 152 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::attachOriginalCompoundCRS(const CompoundCRSNNPtr & compoundCRS) const
```

Вхождение вызова · строки 152–152

```
152 В теле другой функции вызывается attachOriginalCompoundCRS(const CompoundCRSNNPtr &compoundCRS). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632962"></a>

## crs::CRS::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 154 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext,const cs::CoordinateSystemAxisNNPtr & verticalAxisIfNotAlreadyPresent) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632963"></a>

## crs::CRS::hasImplicitCS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 159 · prototype

```
PROJ_INTERNAL bool crs::CRS::hasImplicitCS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632964"></a>

## crs::CRS::hasOver

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 161 · prototype

```
PROJ_INTERNAL bool crs::CRS::hasOver() const
```

Реализация для этой записи пока не установлена.

<a id="sym-632965"></a>

## crs::CRS::getResolvedCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 164 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::getResolvedCRS(const CRSNNPtr & crs,const io::AuthorityFactoryPtr & authFactory,metadata::ExtentPtr & extentOut)
```

Вхождение вызова · строки 164–166

```
164 В теле другой функции вызывается getResolvedCRS(const CRSNNPtr &crs, const io::AuthorityFactoryPtr &authFactory, metadata::ExtentPtr &extentOut). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632966"></a>

## crs::CRS::CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 170 · prototype

```
PROJ_INTERNAL crs::CRS::CRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-632967"></a>

## crs::CRS::CRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 171 · prototype

```
PROJ_INTERNAL crs::CRS::CRS(const CRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632968"></a>

## crs::CRS::setCanonicalBoundCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 173 · prototype

```
PROJ_INTERNAL void crs::CRS::setCanonicalBoundCRS(const BoundCRSNNPtr & boundCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-632969"></a>

## crs::CRS::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 175 · prototype

```
PROJ_INTERNAL CRSNNPtr crs::CRS::_shallowClone() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-632970"></a>

## crs::CRS::_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 178 · prototype

```
PROJ_INTERNAL std::list<std::pair<CRSNNPtr,int>> crs::CRS::_identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632971"></a>

## crs::CRS::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 181 · prototype

```
PROJ_INTERNAL void crs::CRS::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-632972"></a>

## crs::SingleCRS::~SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 199 · prototype

```
PROJ_DLL crs::SingleCRS::~SingleCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632973"></a>

## crs::SingleCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 202 · prototype

```
PROJ_DLL const datum::DatumPtr & crs::SingleCRS::datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-632974"></a>

## crs::SingleCRS::datumEnsemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 203 · prototype

```
PROJ_DLL const datum::DatumEnsemblePtr & crs::SingleCRS::datumEnsemble()
```

Реализация для этой записи пока не установлена.

<a id="sym-632975"></a>

## crs::SingleCRS::coordinateSystem

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 204 · prototype

```
PROJ_DLL const cs::CoordinateSystemNNPtr & crs::SingleCRS::coordinateSystem()
```

Реализация для этой записи пока не установлена.

<a id="sym-632976"></a>

## crs::SingleCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 213 · prototype

```
PROJ_INTERNAL const datum::DatumNNPtr crs::SingleCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632977"></a>

## crs::SingleCRS::SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 217 · prototype

```
PROJ_INTERNAL crs::SingleCRS::SingleCRS(const datum::DatumPtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::CoordinateSystemNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-632978"></a>

## crs::SingleCRS::SingleCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 220 · prototype

```
PROJ_INTERNAL crs::SingleCRS::SingleCRS(const SingleCRS & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-632979"></a>

## crs::SingleCRS::baseIsEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 223 · prototype

```
PROJ_INTERNAL bool crs::SingleCRS::baseIsEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632980"></a>

## crs::SingleCRS::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 230 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA SingleCRS & crs::SingleCRS::operator =(const SingleCRS & other)
```

Явное объявление · строки 230–230

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-632981"></a>

## crs::GeodeticCRS::~GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 259 · prototype

```
PROJ_DLL crs::GeodeticCRS::~GeodeticCRS()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-632982"></a>

## crs::GeodeticCRS::datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 262 · prototype

```
PROJ_DLL const datum::GeodeticReferenceFramePtr & crs::GeodeticCRS::datum()
```

Реализация для этой записи пока не установлена.

<a id="sym-632983"></a>

## crs::GeodeticCRS::primeMeridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 264 · prototype

```
PROJ_DLL const datum::PrimeMeridianNNPtr & crs::GeodeticCRS::primeMeridian()
```

Реализация для этой записи пока не установлена.

<a id="sym-632984"></a>

## crs::GeodeticCRS::ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 265 · prototype

```
PROJ_DLL const datum::EllipsoidNNPtr & crs::GeodeticCRS::ellipsoid()
```

Реализация для этой записи пока не установлена.

<a id="sym-632985"></a>

## crs::GeodeticCRS::velocityModel

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 271 · prototype

```
PROJ_DLL const std::vector<operation::PointMotionOperationNNPtr> & crs::GeodeticCRS::velocityModel()
```

Вхождение вызова · строки 271–271

```
271 В теле другой функции вызывается velocityModel(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632986"></a>

## crs::GeodeticCRS::isGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 275 · prototype

```
PROJ_DLL bool crs::GeodeticCRS::isGeocentric()
```

Реализация для этой записи пока не установлена.

<a id="sym-632987"></a>

## crs::GeodeticCRS::isSphericalPlanetocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 277 · prototype

```
PROJ_DLL bool crs::GeodeticCRS::isSphericalPlanetocentric()
```

Реализация для этой записи пока не установлена.

<a id="sym-632988"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 280 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::SphericalCSNNPtr & cs)
```

Вхождение вызова · строки 280–282

```
280 В теле другой функции вызывается create(const util::PropertyMap &properties, const datum::GeodeticReferenceFrameNNPtr &datum, const cs::SphericalCSNNPtr &cs). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-632989"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 285 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFrameNNPtr & datum,const cs::CartesianCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632990"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 290 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::SphericalCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632991"></a>

## crs::GeodeticCRS::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 296 · prototype

```
PROJ_DLL GeodeticCRSNNPtr crs::GeodeticCRS::create(const util::PropertyMap & properties,const datum::GeodeticReferenceFramePtr & datum,const datum::DatumEnsemblePtr & datumEnsemble,const cs::CartesianCSNNPtr & cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-632992"></a>

## crs::GeodeticCRS::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 304 · prototype

```
PROJ_DLL std::list<std::pair<GeodeticCRSNNPtr,int>> crs::GeodeticCRS::identify(const io::AuthorityFactoryPtr & authorityFactory) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632993"></a>

## crs::GeodeticCRS::datumNonNull

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 312 · prototype

```
PROJ_INTERNAL const datum::GeodeticReferenceFrameNNPtr crs::GeodeticCRS::datumNonNull(const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632994"></a>

## crs::GeodeticCRS::addGeocentricUnitConversionIntoPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 314 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::addGeocentricUnitConversionIntoPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632995"></a>

## crs::GeodeticCRS::addAngularUnitConvertAndAxisSwap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 318 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::addAngularUnitConvertAndAxisSwap(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632996"></a>

## crs::GeodeticCRS::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 320 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632997"></a>

## crs::GeodeticCRS::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 323 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632998"></a>

## crs::GeodeticCRS::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 326 · prototype

```
PROJ_INTERNAL void crs::GeodeticCRS::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-632999"></a>

## crs::GeodeticCRS::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 329 · prototype

```
PROJ_INTERNAL bool crs::GeodeticCRS::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-633000"></a>

## crs::GeodeticCRS::GeodeticCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/x64-android/include/proj/crs.hpp, строка 338 · prototype

```
PROJ_INTERNAL crs::GeodeticCRS::GeodeticCRS(const datum::GeodeticReferenceFramePtr & datumIn,const datum::DatumEnsemblePtr & datumEnsembleIn,const cs::EllipsoidalCSNNPtr & csIn)
```

Реализация для этой записи пока не установлена.

