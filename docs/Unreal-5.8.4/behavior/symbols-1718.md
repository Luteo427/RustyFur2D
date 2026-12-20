# Записи 1717001–1718000

[По модулям](README.md) · [Предыдущий том](symbols-1717.md) · [Следующий том](symbols-1719.md)

<a id="sym-1717001"></a>

## boost::parser::detail::text::detail::trans_ins_iter::iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 595 · function

```
Iter & boost::parser::detail::text::detail::trans_ins_iter::iter()
```

Границы Ctags · строки 595–595

```
595 Возвращает it_
```

<a id="sym-1717002"></a>

## boost::parser::detail::text::detail::trans_ins_iter::derived

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 598 · function

```
Derived & boost::parser::detail::text::detail::trans_ins_iter::derived()
```

Границы Ctags · строки 598–601

```
600 Возвращает static_cast<Derived &>(*this)
```

<a id="sym-1717003"></a>

## boost::parser::detail::text::use_replacement_character::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 929 · function

```
char32_t boost::parser::detail::text::use_replacement_character::operator ()(std::string_view) const
```

AST · строки 929–932

```
931 Возвращает replacement_character
```

<a id="sym-1717004"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 946 · function

```
boost::parser::detail::text::operator ==(I it,null_sentinel_t)
```

AST · строки 946–949

```
948 Возвращает *it == detail::iter_value_t<I>{}
```

<a id="sym-1717005"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 952 · function

```
bool boost::parser::detail::text::operator ==(null_sentinel_t,I it)
```

AST · строки 952–955

```
954 Возвращает *it == detail::iter_value_t<I>{}
```

<a id="sym-1717006"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 957 · function

```
bool boost::parser::detail::text::operator !=(I it,null_sentinel_t)
```

AST · строки 957–960

```
959 Возвращает *it != detail::iter_value_t<I>{}
```

<a id="sym-1717007"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 962 · function

```
bool boost::parser::detail::text::operator !=(null_sentinel_t,I it)
```

AST · строки 962–965

```
964 Возвращает *it != detail::iter_value_t<I>{}
```

<a id="sym-1717008"></a>

## boost::parser::detail::text::utf_32_to_8_out_iterator::utf_32_to_8_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 986 · function

```
boost::parser::detail::text::utf_32_to_8_out_iterator::utf_32_to_8_out_iterator()
```

AST · строки 986–986

```
986 Пустое тело функции.
```

<a id="sym-1717009"></a>

## boost::parser::detail::text::utf_32_to_8_out_iterator::utf_32_to_8_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 987 · function

```
boost::parser::detail::text::utf_32_to_8_out_iterator::utf_32_to_8_out_iterator(Iter it)
```

AST · строки 987–989

```
987 Инициализирует — : detail::trans_ins_iter<utf_32_to_8_out_iterator<Iter>, Iter>(it)
989 Пустое тело функции.
```

<a id="sym-1717010"></a>

## boost::parser::detail::text::utf_32_to_8_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 991 · function

```
utf_32_to_8_out_iterator & boost::parser::detail::text::utf_32_to_8_out_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 991–996

```
993 Объявляет — auto & out = this->iter();
994 Записывает в out значение detail::write_cp_utf8(cp, out)
995 Возвращает *this
```

<a id="sym-1717011"></a>

## boost::parser::detail::text::utf_32_to_8_insert_iterator::utf_32_to_8_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1006 · function

```
boost::parser::detail::text::utf_32_to_8_insert_iterator::utf_32_to_8_insert_iterator()
```

AST · строки 1006–1006

```
1006 Пустое тело функции.
```

<a id="sym-1717012"></a>

## boost::parser::detail::text::utf_32_to_8_insert_iterator::utf_32_to_8_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1007 · function

```
boost::parser::detail::text::utf_32_to_8_insert_iterator::utf_32_to_8_insert_iterator(Cont & c,typename Cont::iterator it)
```

AST · строки 1007–1012

```
1008 Инициализирует — : detail::trans_ins_iter< utf_32_to_8_insert_iterator<Cont>, std::insert_iterator<Cont>>(std::insert_iterator<Cont>(c, it))
1012 Пустое тело функции.
```

<a id="sym-1717013"></a>

## boost::parser::detail::text::utf_32_to_8_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1014 · function

```
utf_32_to_8_insert_iterator & boost::parser::detail::text::utf_32_to_8_insert_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1014–1019

```
1016 Объявляет — auto & out = this->iter();
1017 Записывает в out значение detail::write_cp_utf8(cp, out)
1018 Возвращает *this
```

<a id="sym-1717014"></a>

## boost::parser::detail::text::utf_32_to_8_front_insert_iterator::utf_32_to_8_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1030 · function

```
boost::parser::detail::text::utf_32_to_8_front_insert_iterator::utf_32_to_8_front_insert_iterator()
```

AST · строки 1030–1030

```
1030 Пустое тело функции.
```

<a id="sym-1717015"></a>

## boost::parser::detail::text::utf_32_to_8_front_insert_iterator::utf_32_to_8_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1031 · function

```
boost::parser::detail::text::utf_32_to_8_front_insert_iterator::utf_32_to_8_front_insert_iterator(Cont & c)
```

AST · строки 1031–1036

```
1031 Инициализирует — : detail::trans_ins_iter< utf_32_to_8_front_insert_iterator<Cont>, std::front_insert_iterator<Cont>>( std::front_insert_iterator<Cont>(c))
1036 Пустое тело функции.
```

<a id="sym-1717016"></a>

## boost::parser::detail::text::utf_32_to_8_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1038 · function

```
utf_32_to_8_front_insert_iterator & boost::parser::detail::text::utf_32_to_8_front_insert_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1038–1043

```
1040 Объявляет — auto & out = this->iter();
1041 Записывает в out значение detail::write_cp_utf8(cp, out)
1042 Возвращает *this
```

<a id="sym-1717017"></a>

## boost::parser::detail::text::utf_32_to_8_back_insert_iterator::utf_32_to_8_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1054 · function

```
boost::parser::detail::text::utf_32_to_8_back_insert_iterator::utf_32_to_8_back_insert_iterator()
```

AST · строки 1054–1054

```
1054 Пустое тело функции.
```

<a id="sym-1717018"></a>

## boost::parser::detail::text::utf_32_to_8_back_insert_iterator::utf_32_to_8_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1055 · function

```
boost::parser::detail::text::utf_32_to_8_back_insert_iterator::utf_32_to_8_back_insert_iterator(Cont & c)
```

AST · строки 1055–1060

```
1055 Инициализирует — : detail::trans_ins_iter< utf_32_to_8_back_insert_iterator<Cont>, std::back_insert_iterator<Cont>>( std::back_insert_iterator<Cont>(c))
1060 Пустое тело функции.
```

<a id="sym-1717019"></a>

## boost::parser::detail::text::utf_32_to_8_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1062 · function

```
utf_32_to_8_back_insert_iterator & boost::parser::detail::text::utf_32_to_8_back_insert_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1062–1067

```
1064 Объявляет — auto & out = this->iter();
1065 Записывает в out значение detail::write_cp_utf8(cp, out)
1066 Возвращает *this
```

<a id="sym-1717020"></a>

## boost::parser::detail::text::detail::assign_8_to_32_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1073 · function

```
OutIter boost::parser::detail::text::detail::assign_8_to_32_insert(unsigned char cu,char32_t & cp,int & state,OutIter out)
```

AST · строки 1073–1103

```
1076 Объявляет — auto write = [&] { *out = cp; ++out; state = invalid_table_state; };
1081 Объявляет — auto start_cp = [&] { first_cu const info = first_cus[cu]; state = info.next; cp = info.initial_octet; if (state == bgn) write(); };
1088 Если (state == invalid_table_state)
1089   Вызывает start_cp()
1090 Иначе
1091   Записывает в cp значение (cp << 6) | (cu & 0x3f)
1092   Объявляет — char_class const class_ = octet_classes[cu];
1093   Записывает в state значение transitions[state + class_]
1094   Если (state == bgn)
1095     Вызывает write()
1096   Иначе
1096     Если (state == err)
1097       Записывает в *out значение replacement_character
1098       Операция — ++out
1099       Вызывает start_cp()
1102 Возвращает out
```

<a id="sym-1717021"></a>

## boost::parser::detail::text::detail::assign_8_to_32_insert::__anond39cac7e0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1076 · function

```
boost::parser::detail::text::detail::assign_8_to_32_insert::__anond39cac7e0402
```

Лямбда AST · строки 1076–1080

```
1076 Захват лямбды — [&]
1077 Записывает в *out значение cp
1078 Операция — ++out
1079 Записывает в state значение invalid_table_state
```

<a id="sym-1717022"></a>

## boost::parser::detail::text::detail::assign_8_to_32_insert::__anond39cac7e0502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1081 · function

```
boost::parser::detail::text::detail::assign_8_to_32_insert::__anond39cac7e0502
```

Лямбда AST · строки 1081–1087

```
1081 Захват лямбды — [&]
1082 Объявляет — first_cu const info = first_cus[cu];
1083 Записывает в state значение info.next
1084 Записывает в cp значение info.initial_octet
1085 Если (state == bgn)
1086   Вызывает write()
```

<a id="sym-1717023"></a>

## boost::parser::detail::text::utf_8_to_32_out_iterator::utf_8_to_32_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1115 · function

```
boost::parser::detail::text::utf_8_to_32_out_iterator::utf_8_to_32_out_iterator()
```

AST · строки 1115–1115

```
1115 Пустое тело функции.
```

<a id="sym-1717024"></a>

## boost::parser::detail::text::utf_8_to_32_out_iterator::utf_8_to_32_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1116 · function

```
boost::parser::detail::text::utf_8_to_32_out_iterator::utf_8_to_32_out_iterator(Iter it)
```

AST · строки 1116–1119

```
1116 Инициализирует — : detail::trans_ins_iter<utf_8_to_32_out_iterator<Iter>, Iter>(it), state_(detail::invalid_table_state)
1119 Пустое тело функции.
```

<a id="sym-1717025"></a>

## boost::parser::detail::text::utf_8_to_32_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1121 · function

```
utf_8_to_32_out_iterator & boost::parser::detail::text::utf_8_to_32_out_iterator::operator =(char8_type cu)
```

Границы Ctags · строки 1121–1126

```
1123 Объявляет — auto & out = this->iter();
1124 Записывает в out значение detail::assign_8_to_32_insert(cu, cp_, state_, out)
1125 Возвращает *this
```

<a id="sym-1717026"></a>

## boost::parser::detail::text::utf_8_to_32_insert_iterator::utf_8_to_32_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1142 · function

```
boost::parser::detail::text::utf_8_to_32_insert_iterator::utf_8_to_32_insert_iterator()
```

AST · строки 1142–1142

```
1142 Пустое тело функции.
```

<a id="sym-1717027"></a>

## boost::parser::detail::text::utf_8_to_32_insert_iterator::utf_8_to_32_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1143 · function

```
boost::parser::detail::text::utf_8_to_32_insert_iterator::utf_8_to_32_insert_iterator(Cont & c,typename Cont::iterator it)
```

AST · строки 1143–1149

```
1144 Инициализирует — : detail::trans_ins_iter< utf_8_to_32_insert_iterator<Cont>, std::insert_iterator<Cont>>(std::insert_iterator<Cont>(c, it)), state_(detail::invalid_table_state)
1149 Пустое тело функции.
```

<a id="sym-1717028"></a>

## boost::parser::detail::text::utf_8_to_32_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1151 · function

```
utf_8_to_32_insert_iterator & boost::parser::detail::text::utf_8_to_32_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1151–1156

```
1153 Объявляет — auto & out = this->iter();
1154 Записывает в out значение detail::assign_8_to_32_insert(cu, cp_, state_, out)
1155 Возвращает *this
```

<a id="sym-1717029"></a>

## boost::parser::detail::text::utf_8_to_32_front_insert_iterator::utf_8_to_32_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1173 · function

```
boost::parser::detail::text::utf_8_to_32_front_insert_iterator::utf_8_to_32_front_insert_iterator()
```

AST · строки 1173–1173

```
1173 Пустое тело функции.
```

<a id="sym-1717030"></a>

## boost::parser::detail::text::utf_8_to_32_front_insert_iterator::utf_8_to_32_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1174 · function

```
boost::parser::detail::text::utf_8_to_32_front_insert_iterator::utf_8_to_32_front_insert_iterator(Cont & c)
```

AST · строки 1174–1180

```
1174 Инициализирует — : detail::trans_ins_iter< utf_8_to_32_front_insert_iterator<Cont>, std::front_insert_iterator<Cont>>( std::front_insert_iterator<Cont>(c)), state_(detail::invalid_table_state)
1180 Пустое тело функции.
```

<a id="sym-1717031"></a>

## boost::parser::detail::text::utf_8_to_32_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1182 · function

```
utf_8_to_32_front_insert_iterator & boost::parser::detail::text::utf_8_to_32_front_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1182–1187

```
1184 Объявляет — auto & out = this->iter();
1185 Записывает в out значение detail::assign_8_to_32_insert(cu, cp_, state_, out)
1186 Возвращает *this
```

<a id="sym-1717032"></a>

## boost::parser::detail::text::utf_8_to_32_back_insert_iterator::utf_8_to_32_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1204 · function

```
boost::parser::detail::text::utf_8_to_32_back_insert_iterator::utf_8_to_32_back_insert_iterator()
```

AST · строки 1204–1204

```
1204 Пустое тело функции.
```

<a id="sym-1717033"></a>

## boost::parser::detail::text::utf_8_to_32_back_insert_iterator::utf_8_to_32_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1205 · function

```
boost::parser::detail::text::utf_8_to_32_back_insert_iterator::utf_8_to_32_back_insert_iterator(Cont & c)
```

AST · строки 1205–1211

```
1205 Инициализирует — : detail::trans_ins_iter< utf_8_to_32_back_insert_iterator<Cont>, std::back_insert_iterator<Cont>>( std::back_insert_iterator<Cont>(c)), state_(detail::invalid_table_state)
1211 Пустое тело функции.
```

<a id="sym-1717034"></a>

## boost::parser::detail::text::utf_8_to_32_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1213 · function

```
utf_8_to_32_back_insert_iterator & boost::parser::detail::text::utf_8_to_32_back_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1213–1218

```
1215 Объявляет — auto & out = this->iter();
1216 Записывает в out значение detail::assign_8_to_32_insert(cu, cp_, state_, out)
1217 Возвращает *this
```

<a id="sym-1717035"></a>

## boost::parser::detail::text::utf_32_to_16_out_iterator::utf_32_to_16_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1237 · function

```
boost::parser::detail::text::utf_32_to_16_out_iterator::utf_32_to_16_out_iterator()
```

AST · строки 1237–1237

```
1237 Пустое тело функции.
```

<a id="sym-1717036"></a>

## boost::parser::detail::text::utf_32_to_16_out_iterator::utf_32_to_16_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1238 · function

```
boost::parser::detail::text::utf_32_to_16_out_iterator::utf_32_to_16_out_iterator(Iter it)
```

AST · строки 1238–1240

```
1238 Инициализирует — : detail::trans_ins_iter<utf_32_to_16_out_iterator<Iter>, Iter>(it)
1240 Пустое тело функции.
```

<a id="sym-1717037"></a>

## boost::parser::detail::text::utf_32_to_16_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1242 · function

```
utf_32_to_16_out_iterator & boost::parser::detail::text::utf_32_to_16_out_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1242–1247

```
1244 Объявляет — auto & out = this->iter();
1245 Записывает в out значение detail::write_cp_utf16(cp, out)
1246 Возвращает *this
```

<a id="sym-1717038"></a>

## boost::parser::detail::text::utf_32_to_16_insert_iterator::utf_32_to_16_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1258 · function

```
boost::parser::detail::text::utf_32_to_16_insert_iterator::utf_32_to_16_insert_iterator()
```

AST · строки 1258–1258

```
1258 Пустое тело функции.
```

<a id="sym-1717039"></a>

## boost::parser::detail::text::utf_32_to_16_insert_iterator::utf_32_to_16_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1259 · function

```
boost::parser::detail::text::utf_32_to_16_insert_iterator::utf_32_to_16_insert_iterator(Cont & c,typename Cont::iterator it)
```

AST · строки 1259–1264

```
1260 Инициализирует — : detail::trans_ins_iter< utf_32_to_16_insert_iterator<Cont>, std::insert_iterator<Cont>>(std::insert_iterator<Cont>(c, it))
1264 Пустое тело функции.
```

<a id="sym-1717040"></a>

## boost::parser::detail::text::utf_32_to_16_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1266 · function

```
utf_32_to_16_insert_iterator & boost::parser::detail::text::utf_32_to_16_insert_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1266–1271

```
1268 Объявляет — auto & out = this->iter();
1269 Записывает в out значение detail::write_cp_utf16(cp, out)
1270 Возвращает *this
```

<a id="sym-1717041"></a>

## boost::parser::detail::text::utf_32_to_16_front_insert_iterator::utf_32_to_16_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1282 · function

```
boost::parser::detail::text::utf_32_to_16_front_insert_iterator::utf_32_to_16_front_insert_iterator()
```

AST · строки 1282–1282

```
1282 Пустое тело функции.
```

<a id="sym-1717042"></a>

## boost::parser::detail::text::utf_32_to_16_front_insert_iterator::utf_32_to_16_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1283 · function

```
boost::parser::detail::text::utf_32_to_16_front_insert_iterator::utf_32_to_16_front_insert_iterator(Cont & c)
```

AST · строки 1283–1288

```
1283 Инициализирует — : detail::trans_ins_iter< utf_32_to_16_front_insert_iterator<Cont>, std::front_insert_iterator<Cont>>( std::front_insert_iterator<Cont>(c))
1288 Пустое тело функции.
```

<a id="sym-1717043"></a>

## boost::parser::detail::text::utf_32_to_16_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1290 · function

```
utf_32_to_16_front_insert_iterator & boost::parser::detail::text::utf_32_to_16_front_insert_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1290–1295

```
1292 Объявляет — auto & out = this->iter();
1293 Записывает в out значение detail::write_cp_utf16(cp, out)
1294 Возвращает *this
```

<a id="sym-1717044"></a>

## boost::parser::detail::text::utf_32_to_16_back_insert_iterator::utf_32_to_16_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1306 · function

```
boost::parser::detail::text::utf_32_to_16_back_insert_iterator::utf_32_to_16_back_insert_iterator()
```

AST · строки 1306–1306

```
1306 Пустое тело функции.
```

<a id="sym-1717045"></a>

## boost::parser::detail::text::utf_32_to_16_back_insert_iterator::utf_32_to_16_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1307 · function

```
boost::parser::detail::text::utf_32_to_16_back_insert_iterator::utf_32_to_16_back_insert_iterator(Cont & c)
```

AST · строки 1307–1312

```
1307 Инициализирует — : detail::trans_ins_iter< utf_32_to_16_back_insert_iterator<Cont>, std::back_insert_iterator<Cont>>( std::back_insert_iterator<Cont>(c))
1312 Пустое тело функции.
```

<a id="sym-1717046"></a>

## boost::parser::detail::text::utf_32_to_16_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1314 · function

```
utf_32_to_16_back_insert_iterator & boost::parser::detail::text::utf_32_to_16_back_insert_iterator::operator =(char32_t cp)
```

Границы Ctags · строки 1314–1319

```
1316 Объявляет — auto & out = this->iter();
1317 Записывает в out значение detail::write_cp_utf16(cp, out)
1318 Возвращает *this
```

<a id="sym-1717047"></a>

## boost::parser::detail::text::detail::assign_16_to_32_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1326 · function

```
OutIter boost::parser::detail::text::detail::assign_16_to_32_insert(char16_t & prev_cu,char16_t cu,OutIter out)
```

AST · строки 1326–1353

```
1328 Если (high_surrogate(cu))
1329   Если (prev_cu)
1330     Записывает в *out значение replacement_character
1331     Операция — ++out
1333   Записывает в prev_cu значение cu
1334 Иначе
1334   Если (low_surrogate(cu))
1335     Если (prev_cu)
1336       Записывает в *out значение detail::surrogates_to_cp(prev_cu, cu)
1337       Операция — ++out
1338     Иначе
1339       Записывает в *out значение replacement_character
1340       Операция — ++out
1342     Записывает в prev_cu значение 0
1343   Иначе
1344     Если (prev_cu)
1345       Записывает в *out значение replacement_character
1346       Операция — ++out
1348     Записывает в *out значение cu
1349     Операция — ++out
1350     Записывает в prev_cu значение 0
1352 Возвращает out
```

<a id="sym-1717048"></a>

## boost::parser::detail::text::utf_16_to_32_out_iterator::utf_16_to_32_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1365 · function

```
boost::parser::detail::text::utf_16_to_32_out_iterator::utf_16_to_32_out_iterator()
```

AST · строки 1365–1365

```
1365 Пустое тело функции.
```

<a id="sym-1717049"></a>

## boost::parser::detail::text::utf_16_to_32_out_iterator::utf_16_to_32_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1366 · function

```
boost::parser::detail::text::utf_16_to_32_out_iterator::utf_16_to_32_out_iterator(Iter it)
```

AST · строки 1366–1369

```
1366 Инициализирует — : detail::trans_ins_iter<utf_16_to_32_out_iterator<Iter>, Iter>(it), prev_cu_(0)
1369 Пустое тело функции.
```

<a id="sym-1717050"></a>

## boost::parser::detail::text::utf_16_to_32_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1371 · function

```
utf_16_to_32_out_iterator & boost::parser::detail::text::utf_16_to_32_out_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1371–1376

```
1373 Объявляет — auto & out = this->iter();
1374 Записывает в out значение detail::assign_16_to_32_insert(prev_cu_, cu, out)
1375 Возвращает *this
```

<a id="sym-1717051"></a>

## boost::parser::detail::text::utf_16_to_32_insert_iterator::utf_16_to_32_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1392 · function

```
boost::parser::detail::text::utf_16_to_32_insert_iterator::utf_16_to_32_insert_iterator()
```

AST · строки 1392–1392

```
1392 Пустое тело функции.
```

<a id="sym-1717052"></a>

## boost::parser::detail::text::utf_16_to_32_insert_iterator::utf_16_to_32_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1393 · function

```
boost::parser::detail::text::utf_16_to_32_insert_iterator::utf_16_to_32_insert_iterator(Cont & c,typename Cont::iterator it)
```

AST · строки 1393–1399

```
1394 Инициализирует — : detail::trans_ins_iter< utf_16_to_32_insert_iterator<Cont>, std::insert_iterator<Cont>>(std::insert_iterator<Cont>(c, it)), prev_cu_(0)
1399 Пустое тело функции.
```

<a id="sym-1717053"></a>

## boost::parser::detail::text::utf_16_to_32_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1401 · function

```
utf_16_to_32_insert_iterator & boost::parser::detail::text::utf_16_to_32_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1401–1406

```
1403 Объявляет — auto & out = this->iter();
1404 Записывает в out значение detail::assign_16_to_32_insert(prev_cu_, cu, out)
1405 Возвращает *this
```

<a id="sym-1717054"></a>

## boost::parser::detail::text::utf_16_to_32_front_insert_iterator::utf_16_to_32_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1422 · function

```
boost::parser::detail::text::utf_16_to_32_front_insert_iterator::utf_16_to_32_front_insert_iterator()
```

AST · строки 1422–1422

```
1422 Пустое тело функции.
```

<a id="sym-1717055"></a>

## boost::parser::detail::text::utf_16_to_32_front_insert_iterator::utf_16_to_32_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1423 · function

```
boost::parser::detail::text::utf_16_to_32_front_insert_iterator::utf_16_to_32_front_insert_iterator(Cont & c)
```

AST · строки 1423–1429

```
1423 Инициализирует — : detail::trans_ins_iter< utf_16_to_32_front_insert_iterator<Cont>, std::front_insert_iterator<Cont>>( std::front_insert_iterator<Cont>(c)), prev_cu_(0)
1429 Пустое тело функции.
```

<a id="sym-1717056"></a>

## boost::parser::detail::text::utf_16_to_32_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1431 · function

```
utf_16_to_32_front_insert_iterator & boost::parser::detail::text::utf_16_to_32_front_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1431–1436

```
1433 Объявляет — auto & out = this->iter();
1434 Записывает в out значение detail::assign_16_to_32_insert(prev_cu_, cu, out)
1435 Возвращает *this
```

<a id="sym-1717057"></a>

## boost::parser::detail::text::utf_16_to_32_back_insert_iterator::utf_16_to_32_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1452 · function

```
boost::parser::detail::text::utf_16_to_32_back_insert_iterator::utf_16_to_32_back_insert_iterator()
```

AST · строки 1452–1452

```
1452 Пустое тело функции.
```

<a id="sym-1717058"></a>

## boost::parser::detail::text::utf_16_to_32_back_insert_iterator::utf_16_to_32_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1453 · function

```
boost::parser::detail::text::utf_16_to_32_back_insert_iterator::utf_16_to_32_back_insert_iterator(Cont & c)
```

AST · строки 1453–1459

```
1453 Инициализирует — : detail::trans_ins_iter< utf_16_to_32_back_insert_iterator<Cont>, std::back_insert_iterator<Cont>>( std::back_insert_iterator<Cont>(c)), prev_cu_(0)
1459 Пустое тело функции.
```

<a id="sym-1717059"></a>

## boost::parser::detail::text::utf_16_to_32_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1461 · function

```
utf_16_to_32_back_insert_iterator & boost::parser::detail::text::utf_16_to_32_back_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1461–1466

```
1463 Объявляет — auto & out = this->iter();
1464 Записывает в out значение detail::assign_16_to_32_insert(prev_cu_, cu, out)
1465 Возвращает *this
```

<a id="sym-1717060"></a>

## boost::parser::detail::text::detail::assign_16_to_8_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1478 · function

```
OutIter boost::parser::detail::text::detail::assign_16_to_8_insert(char16_t & prev_cu,char16_t cu,OutIter out)
```

AST · строки 1478–1499

```
1480 Если (high_surrogate(cu))
1481   Если (prev_cu)
1482     Записывает в out значение detail::write_cp_utf8(replacement_character, out)
1483   Записывает в prev_cu значение cu
1484 Иначе
1484   Если (low_surrogate(cu))
1485     Если (prev_cu)
1486       Объявляет — auto const cp = detail::surrogates_to_cp(prev_cu, cu);
1487       Записывает в out значение detail::write_cp_utf8(cp, out)
1488     Иначе
1489       Записывает в out значение detail::write_cp_utf8(replacement_character, out)
1491     Записывает в prev_cu значение 0
1492   Иначе
1493     Если (prev_cu)
1494       Записывает в out значение detail::write_cp_utf8(replacement_character, out)
1495     Записывает в out значение detail::write_cp_utf8(cu, out)
1496     Записывает в prev_cu значение 0
1498 Возвращает out
```

<a id="sym-1717061"></a>

## boost::parser::detail::text::utf_16_to_8_out_iterator::utf_16_to_8_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1511 · function

```
boost::parser::detail::text::utf_16_to_8_out_iterator::utf_16_to_8_out_iterator()
```

AST · строки 1511–1511

```
1511 Пустое тело функции.
```

<a id="sym-1717062"></a>

## boost::parser::detail::text::utf_16_to_8_out_iterator::utf_16_to_8_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1512 · function

```
boost::parser::detail::text::utf_16_to_8_out_iterator::utf_16_to_8_out_iterator(Iter it)
```

AST · строки 1512–1515

```
1512 Инициализирует — : detail::trans_ins_iter<utf_16_to_8_out_iterator<Iter>, Iter>(it), prev_cu_(0)
1515 Пустое тело функции.
```

<a id="sym-1717063"></a>

## boost::parser::detail::text::utf_16_to_8_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1517 · function

```
utf_16_to_8_out_iterator & boost::parser::detail::text::utf_16_to_8_out_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1517–1522

```
1519 Объявляет — auto & out = this->iter();
1520 Записывает в out значение detail::assign_16_to_8_insert(prev_cu_, cu, out)
1521 Возвращает *this
```

<a id="sym-1717064"></a>

## boost::parser::detail::text::utf_16_to_8_insert_iterator::utf_16_to_8_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1537 · function

```
boost::parser::detail::text::utf_16_to_8_insert_iterator::utf_16_to_8_insert_iterator()
```

AST · строки 1537–1537

```
1537 Пустое тело функции.
```

<a id="sym-1717065"></a>

## boost::parser::detail::text::utf_16_to_8_insert_iterator::utf_16_to_8_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1538 · function

```
boost::parser::detail::text::utf_16_to_8_insert_iterator::utf_16_to_8_insert_iterator(Cont & c,typename Cont::iterator it)
```

AST · строки 1538–1544

```
1539 Инициализирует — : detail::trans_ins_iter< utf_16_to_8_insert_iterator<Cont>, std::insert_iterator<Cont>>(std::insert_iterator<Cont>(c, it)), prev_cu_(0)
1544 Пустое тело функции.
```

<a id="sym-1717066"></a>

## boost::parser::detail::text::utf_16_to_8_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1546 · function

```
utf_16_to_8_insert_iterator & boost::parser::detail::text::utf_16_to_8_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1546–1551

```
1548 Объявляет — auto & out = this->iter();
1549 Записывает в out значение detail::assign_16_to_8_insert(prev_cu_, cu, out)
1550 Возвращает *this
```

<a id="sym-1717067"></a>

## boost::parser::detail::text::utf_16_to_8_front_insert_iterator::utf_16_to_8_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1567 · function

```
boost::parser::detail::text::utf_16_to_8_front_insert_iterator::utf_16_to_8_front_insert_iterator()
```

AST · строки 1567–1567

```
1567 Пустое тело функции.
```

<a id="sym-1717068"></a>

## boost::parser::detail::text::utf_16_to_8_front_insert_iterator::utf_16_to_8_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1568 · function

```
boost::parser::detail::text::utf_16_to_8_front_insert_iterator::utf_16_to_8_front_insert_iterator(Cont & c)
```

AST · строки 1568–1574

```
1568 Инициализирует — : detail::trans_ins_iter< utf_16_to_8_front_insert_iterator<Cont>, std::front_insert_iterator<Cont>>( std::front_insert_iterator<Cont>(c)), prev_cu_(0)
1574 Пустое тело функции.
```

<a id="sym-1717069"></a>

## boost::parser::detail::text::utf_16_to_8_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1576 · function

```
utf_16_to_8_front_insert_iterator & boost::parser::detail::text::utf_16_to_8_front_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1576–1581

```
1578 Объявляет — auto & out = this->iter();
1579 Записывает в out значение detail::assign_16_to_8_insert(prev_cu_, cu, out)
1580 Возвращает *this
```

<a id="sym-1717070"></a>

## boost::parser::detail::text::utf_16_to_8_back_insert_iterator::utf_16_to_8_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1597 · function

```
boost::parser::detail::text::utf_16_to_8_back_insert_iterator::utf_16_to_8_back_insert_iterator()
```

AST · строки 1597–1597

```
1597 Пустое тело функции.
```

<a id="sym-1717071"></a>

## boost::parser::detail::text::utf_16_to_8_back_insert_iterator::utf_16_to_8_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1598 · function

```
boost::parser::detail::text::utf_16_to_8_back_insert_iterator::utf_16_to_8_back_insert_iterator(Cont & c)
```

AST · строки 1598–1604

```
1598 Инициализирует — : detail::trans_ins_iter< utf_16_to_8_back_insert_iterator<Cont>, std::back_insert_iterator<Cont>>( std::back_insert_iterator<Cont>(c)), prev_cu_(0)
1604 Пустое тело функции.
```

<a id="sym-1717072"></a>

## boost::parser::detail::text::utf_16_to_8_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1606 · function

```
utf_16_to_8_back_insert_iterator & boost::parser::detail::text::utf_16_to_8_back_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1606–1611

```
1608 Объявляет — auto & out = this->iter();
1609 Записывает в out значение detail::assign_16_to_8_insert(prev_cu_, cu, out)
1610 Возвращает *this
```

<a id="sym-1717073"></a>

## boost::parser::detail::text::detail::assign_8_to_16_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1622 · function

```
OutIter boost::parser::detail::text::detail::assign_8_to_16_insert(unsigned char cu,char32_t & cp,int & state,OutIter out)
```

AST · строки 1622–1650

```
1625 Объявляет — auto write = [&] { out = detail::write_cp_utf16(cp, out); state = invalid_table_state; };
1629 Объявляет — auto start_cp = [&] { first_cu const info = first_cus[cu]; state = info.next; cp = info.initial_octet; if (state == bgn) write(); };
1636 Если (state == invalid_table_state)
1637   Вызывает start_cp()
1638 Иначе
1639   Записывает в cp значение (cp << 6) | (cu & 0x3f)
1640   Объявляет — char_class const class_ = octet_classes[cu];
1641   Записывает в state значение transitions[state + class_]
1642   Если (state == bgn)
1643     Вызывает write()
1644   Иначе
1644     Если (state == err)
1645       Записывает в out значение detail::write_cp_utf16(replacement_character, out)
1646       Вызывает start_cp()
1649 Возвращает out
```

<a id="sym-1717074"></a>

## boost::parser::detail::text::detail::assign_8_to_16_insert::__anond39cac7e0602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1625 · function

```
boost::parser::detail::text::detail::assign_8_to_16_insert::__anond39cac7e0602
```

Лямбда AST · строки 1625–1628

```
1625 Захват лямбды — [&]
1626 Записывает в out значение detail::write_cp_utf16(cp, out)
1627 Записывает в state значение invalid_table_state
```

<a id="sym-1717075"></a>

## boost::parser::detail::text::detail::assign_8_to_16_insert::__anond39cac7e0702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1629 · function

```
boost::parser::detail::text::detail::assign_8_to_16_insert::__anond39cac7e0702
```

Лямбда AST · строки 1629–1635

```
1629 Захват лямбды — [&]
1630 Объявляет — first_cu const info = first_cus[cu];
1631 Записывает в state значение info.next
1632 Записывает в cp значение info.initial_octet
1633 Если (state == bgn)
1634   Вызывает write()
```

<a id="sym-1717076"></a>

## boost::parser::detail::text::utf_8_to_16_out_iterator::utf_8_to_16_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1662 · function

```
boost::parser::detail::text::utf_8_to_16_out_iterator::utf_8_to_16_out_iterator()
```

AST · строки 1662–1662

```
1662 Пустое тело функции.
```

<a id="sym-1717077"></a>

## boost::parser::detail::text::utf_8_to_16_out_iterator::utf_8_to_16_out_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1663 · function

```
boost::parser::detail::text::utf_8_to_16_out_iterator::utf_8_to_16_out_iterator(Iter it)
```

AST · строки 1663–1666

```
1663 Инициализирует — : detail::trans_ins_iter<utf_8_to_16_out_iterator<Iter>, Iter>(it), state_(detail::invalid_table_state)
1666 Пустое тело функции.
```

<a id="sym-1717078"></a>

## boost::parser::detail::text::utf_8_to_16_out_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1668 · function

```
utf_8_to_16_out_iterator & boost::parser::detail::text::utf_8_to_16_out_iterator::operator =(char8_type cu)
```

Границы Ctags · строки 1668–1673

```
1670 Объявляет — auto & out = this->iter();
1671 Записывает в out значение detail::assign_8_to_16_insert(cu, cp_, state_, out)
1672 Возвращает *this
```

<a id="sym-1717079"></a>

## boost::parser::detail::text::utf_8_to_16_insert_iterator::utf_8_to_16_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1689 · function

```
boost::parser::detail::text::utf_8_to_16_insert_iterator::utf_8_to_16_insert_iterator()
```

AST · строки 1689–1689

```
1689 Пустое тело функции.
```

<a id="sym-1717080"></a>

## boost::parser::detail::text::utf_8_to_16_insert_iterator::utf_8_to_16_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1690 · function

```
boost::parser::detail::text::utf_8_to_16_insert_iterator::utf_8_to_16_insert_iterator(Cont & c,typename Cont::iterator it)
```

AST · строки 1690–1696

```
1691 Инициализирует — : detail::trans_ins_iter< utf_8_to_16_insert_iterator<Cont>, std::insert_iterator<Cont>>(std::insert_iterator<Cont>(c, it)), state_(detail::invalid_table_state)
1696 Пустое тело функции.
```

<a id="sym-1717081"></a>

## boost::parser::detail::text::utf_8_to_16_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1698 · function

```
utf_8_to_16_insert_iterator & boost::parser::detail::text::utf_8_to_16_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1698–1703

```
1700 Объявляет — auto & out = this->iter();
1701 Записывает в out значение detail::assign_8_to_16_insert(cu, cp_, state_, out)
1702 Возвращает *this
```

<a id="sym-1717082"></a>

## boost::parser::detail::text::utf_8_to_16_front_insert_iterator::utf_8_to_16_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1720 · function

```
boost::parser::detail::text::utf_8_to_16_front_insert_iterator::utf_8_to_16_front_insert_iterator()
```

AST · строки 1720–1720

```
1720 Пустое тело функции.
```

<a id="sym-1717083"></a>

## boost::parser::detail::text::utf_8_to_16_front_insert_iterator::utf_8_to_16_front_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1721 · function

```
boost::parser::detail::text::utf_8_to_16_front_insert_iterator::utf_8_to_16_front_insert_iterator(Cont & c)
```

AST · строки 1721–1727

```
1721 Инициализирует — : detail::trans_ins_iter< utf_8_to_16_front_insert_iterator<Cont>, std::front_insert_iterator<Cont>>( std::front_insert_iterator<Cont>(c)), state_(detail::invalid_table_state)
1727 Пустое тело функции.
```

<a id="sym-1717084"></a>

## boost::parser::detail::text::utf_8_to_16_front_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1729 · function

```
utf_8_to_16_front_insert_iterator & boost::parser::detail::text::utf_8_to_16_front_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1729–1734

```
1731 Объявляет — auto & out = this->iter();
1732 Записывает в out значение detail::assign_8_to_16_insert(cu, cp_, state_, out)
1733 Возвращает *this
```

<a id="sym-1717085"></a>

## boost::parser::detail::text::utf_8_to_16_back_insert_iterator::utf_8_to_16_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1751 · function

```
boost::parser::detail::text::utf_8_to_16_back_insert_iterator::utf_8_to_16_back_insert_iterator()
```

AST · строки 1751–1751

```
1751 Пустое тело функции.
```

<a id="sym-1717086"></a>

## boost::parser::detail::text::utf_8_to_16_back_insert_iterator::utf_8_to_16_back_insert_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1752 · function

```
boost::parser::detail::text::utf_8_to_16_back_insert_iterator::utf_8_to_16_back_insert_iterator(Cont & c)
```

AST · строки 1752–1758

```
1752 Инициализирует — : detail::trans_ins_iter< utf_8_to_16_back_insert_iterator<Cont>, std::back_insert_iterator<Cont>>( std::back_insert_iterator<Cont>(c)), state_(detail::invalid_table_state)
1758 Пустое тело функции.
```

<a id="sym-1717087"></a>

## boost::parser::detail::text::utf_8_to_16_back_insert_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1760 · function

```
utf_8_to_16_back_insert_iterator & boost::parser::detail::text::utf_8_to_16_back_insert_iterator::operator =(char16_t cu)
```

Границы Ctags · строки 1760–1765

```
1762 Объявляет — auto & out = this->iter();
1763 Записывает в out значение detail::assign_8_to_16_insert(cu, cp_, state_, out)
1764 Возвращает *this
```

<a id="sym-1717088"></a>

## boost::parser::detail::text::detail::make_utf8_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1787 · function

```
Iter boost::parser::detail::text::detail::make_utf8_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1787–1790

```
1789 Возвращает it
```

<a id="sym-1717089"></a>

## boost::parser::detail::text::detail::make_utf8_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1802 · function

```
utf_iterator<format::utf16,format::utf8,Iter,Sentinel> boost::parser::detail::text::detail::make_utf8_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1802–1805

```
1804 Возвращает {first, it, last}
```

<a id="sym-1717090"></a>

## boost::parser::detail::text::detail::make_utf8_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1817 · function

```
utf_iterator<format::utf32,format::utf8,Iter,Sentinel> boost::parser::detail::text::detail::make_utf8_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1817–1820

```
1819 Возвращает {first, it, last}
```

<a id="sym-1717091"></a>

## boost::parser::detail::text::detail::make_utf16_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1835 · function

```
utf_iterator<format::utf8,format::utf16,Iter,Sentinel> boost::parser::detail::text::detail::make_utf16_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1835–1838

```
1837 Возвращает {first, it, last}
```

<a id="sym-1717092"></a>

## boost::parser::detail::text::detail::make_utf16_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1845 · function

```
Iter boost::parser::detail::text::detail::make_utf16_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1845–1848

```
1847 Возвращает it
```

<a id="sym-1717093"></a>

## boost::parser::detail::text::detail::make_utf16_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1860 · function

```
utf_iterator<format::utf32,format::utf16,Iter,Sentinel> boost::parser::detail::text::detail::make_utf16_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1860–1863

```
1862 Возвращает {first, it, last}
```

<a id="sym-1717094"></a>

## boost::parser::detail::text::detail::make_utf32_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1878 · function

```
utf_iterator<format::utf8,format::utf32,Iter,Sentinel> boost::parser::detail::text::detail::make_utf32_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1878–1881

```
1880 Возвращает {first, it, last}
```

<a id="sym-1717095"></a>

## boost::parser::detail::text::detail::make_utf32_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1893 · function

```
utf_iterator<format::utf16,format::utf32,Iter,Sentinel> boost::parser::detail::text::detail::make_utf32_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1893–1896

```
1895 Возвращает {first, it, last}
```

<a id="sym-1717096"></a>

## boost::parser::detail::text::detail::make_utf32_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 1903 · function

```
Iter boost::parser::detail::text::detail::make_utf32_dispatch::call(Iter first,Iter it,Sentinel last)
```

AST · строки 1903–1906

```
1905 Возвращает it
```

<a id="sym-1717097"></a>

## boost::parser::detail::text::detail::format_to_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2484 · function

```
auto boost::parser::detail::text::detail::format_to_type()
```

AST · строки 2484–2493

```
2486 Если (Format == format::utf8)
2487   Возвращает char8_type{}
2488 Иначе
2488   Если (Format == format::utf16)
2489     Возвращает char16_t{}
2490   Иначе
2491     Возвращает char32_t{}
```

<a id="sym-1717098"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2509 · prototype

```
boost::parser::detail::text::detail::first_and_curr::first_and_curr()
```

Явное объявление · строки 2509–2509

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717099"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2510 · function

```
boost::parser::detail::text::detail::first_and_curr::first_and_curr(I curr)
```

AST · строки 2510–2510

```
2510 Инициализирует — : curr{curr}
2510 Пустое тело функции.
```

<a id="sym-1717100"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2511 · prototype

```
boost::parser::detail::text::detail::first_and_curr::first_and_curr(const first_and_curr & other)
```

Явное объявление · строки 2511–2511

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717101"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2522 · function

```
requires std::convertible_to<I2,I> boost::parser::detail::text::detail::first_and_curr::first_and_curr(const first_and_curr<I2> & other)
```

AST · строки 2522–2523

```
2522 Инициализирует — : curr{other.curr}
2523 Пустое тело функции.
```

<a id="sym-1717102"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2530 · prototype

```
boost::parser::detail::text::detail::first_and_curr::first_and_curr()
```

Явное объявление · строки 2530–2530

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717103"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2531 · function

```
boost::parser::detail::text::detail::first_and_curr::first_and_curr(I first,I curr)
```

AST · строки 2531–2531

```
2531 Инициализирует — : first{first}, curr{curr}
2531 Пустое тело функции.
```

<a id="sym-1717104"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2532 · prototype

```
boost::parser::detail::text::detail::first_and_curr::first_and_curr(const first_and_curr & other)
```

Явное объявление · строки 2532–2532

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717105"></a>

## boost::parser::detail::text::detail::first_and_curr::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2543 · function

```
requires std::convertible_to<I2,I> boost::parser::detail::text::detail::first_and_curr::first_and_curr(const first_and_curr<I2> & other)
```

AST · строки 2543–2545

```
2543 Инициализирует — : first{other.first}, curr{other.curr}
2545 Пустое тело функции.
```

<a id="sym-1717106"></a>

## boost::parser::detail::text::detail::iter_access::buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2556 · function

```
auto & boost::parser::detail::text::detail::iter_access::buf(T & it)
```

Границы Ctags · строки 2556–2559

```
2558 Возвращает it.buf_
```

<a id="sym-1717107"></a>

## boost::parser::detail::text::detail::iter_access::first_and_curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2561 · function

```
auto & boost::parser::detail::text::detail::iter_access::first_and_curr(T & it)
```

Границы Ctags · строки 2561–2564

```
2563 Возвращает it.first_and_curr_
```

<a id="sym-1717108"></a>

## boost::parser::detail::text::detail::iter_access::buf_index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2566 · function

```
auto & boost::parser::detail::text::detail::iter_access::buf_index(T & it)
```

Границы Ctags · строки 2566–2569

```
2568 Возвращает it.buf_index_
```

<a id="sym-1717109"></a>

## boost::parser::detail::text::detail::iter_access::buf_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2571 · function

```
auto & boost::parser::detail::text::detail::iter_access::buf_last(T & it)
```

Границы Ctags · строки 2571–2574

```
2573 Возвращает it.buf_last_
```

<a id="sym-1717110"></a>

## boost::parser::detail::text::detail::iter_access::to_increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2576 · function

```
auto & boost::parser::detail::text::detail::iter_access::to_increment(T & it)
```

Границы Ctags · строки 2576–2579

```
2578 Возвращает it.to_increment_
```

<a id="sym-1717111"></a>

## boost::parser::detail::text::detail::iter_access::last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2581 · function

```
auto & boost::parser::detail::text::detail::iter_access::last(T & it)
```

Границы Ctags · строки 2581–2584

```
2583 Возвращает it.last_
```

<a id="sym-1717112"></a>

## boost::parser::detail::text::utf_iterator::utf_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2642 · prototype

```
boost::parser::detail::text::utf_iterator::utf_iterator()
```

Явное объявление · строки 2642–2642

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717113"></a>

## boost::parser::detail::text::utf_iterator::utf_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2649 · function

```
boost::parser::detail::text::utf_iterator::utf_iterator(I first,I it,S last)
```

AST · строки 2649–2657

```
2653 Инициализирует — : first_and_curr_{first, it}, last_(last)
2655 Если (curr() != last_)
2656   Вызывает read()
```

<a id="sym-1717114"></a>

## boost::parser::detail::text::utf_iterator::utf_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2663 · function

```
boost::parser::detail::text::utf_iterator::utf_iterator(I it,S last)
```

Границы Ctags · строки 2663–2672

```
2670 Если (curr() != last_)
2671   Вызывает read()
```

<a id="sym-1717115"></a>

## boost::parser::detail::text::utf_iterator::utf_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2686 · function

```
requires std::convertible_to<I2,I> && std::convertible_to<S2,S>  boost::parser::detail::text::utf_iterator::utf_iterator(utf_iterator<FromFormat,ToFormat,I2,S2,ErrorHandler> const & other)
```

AST · строки 2686–2695

```
2688 Инициализирует — : buf_(detail::iter_access::buf(other)), first_and_curr_(detail::iter_access::first_and_curr(other)), buf_index_(detail::iter_access::buf_index(other)), buf_last_(detail::iter_access::buf_last(other)), to_increment_(detail::iter_access::to_increment(other)), last_(detail::iter_access::last(other))
2695 Пустое тело функции.
```

<a id="sym-1717116"></a>

## boost::parser::detail::text::utf_iterator::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2702 · function

```
I boost::parser::detail::text::utf_iterator::begin() const
```

Возвращает результат first без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2702–2708

```
2707 Возвращает first()
```

<a id="sym-1717117"></a>

## boost::parser::detail::text::utf_iterator::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2709 · function

```
S boost::parser::detail::text::utf_iterator::end() const
```

AST · строки 2709–2709

```
2709 Возвращает last_
```

<a id="sym-1717118"></a>

## boost::parser::detail::text::utf_iterator::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2716 · function

```
I boost::parser::detail::text::utf_iterator::base() const
```

Возвращает результат curr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2716–2722

```
2721 Возвращает curr()
```

<a id="sym-1717119"></a>

## boost::parser::detail::text::utf_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2724 · function

```
value_type boost::parser::detail::text::utf_iterator::operator *() const
```

AST · строки 2724–2728

```
2726 Вызывает BOOST_PARSER_DEBUG_ASSERT(buf_index_ < buf_last_)
2727 Возвращает buf_[buf_index_]
```

<a id="sym-1717120"></a>

## boost::parser::detail::text::utf_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2730 · function

```
utf_iterator & boost::parser::detail::text::utf_iterator::operator ++()
```

Границы Ctags с фрагментами · строки 2730–2751

```
2732 Вызывает BOOST_PARSER_DEBUG_ASSERT(buf_index_ != buf_last_ || curr() != last_)
2733 Если (buf_index_ + 1 == buf_last_ && curr() != last_)
2734   Если ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS std::forward_iterator<I> #else is_forward<I> #endif ) { std::advance(curr(), to_increment_); } if (curr() == last_)
2744     Записывает в buf_index_ значение 0
2745   Иначе
2746     Вызывает read()
2747 Иначе
2747   Если (buf_index_ + 1 <= buf_last_)
2748     Операция — ++buf_index_
2750 Возвращает *this
```

<a id="sym-1717121"></a>

## boost::parser::detail::text::utf_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2758 · function

```
utf_iterator & boost::parser::detail::text::utf_iterator::operator --()
```

Границы Ctags · строки 2758–2769

```
2763 Вызывает BOOST_PARSER_DEBUG_ASSERT(buf_index_ || curr() != first())
2764 Если (!buf_index_ && curr() != first())
2765   Вызывает read_reverse()
2766 Иначе
2766   Если (buf_index_)
2767     Операция — --buf_index_
2768 Возвращает *this
```

<a id="sym-1717122"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2805 · function

```
BOOST_PARSER_CONSTEXPR bool boost::parser::detail::text::operator !=(std::enable_if_t<is_forward<I>,utf_iterator> lhs,utf_iterator rhs)
```

AST · строки 2805–2807

```
2807 Возвращает !(lhs == rhs)
```

<a id="sym-1717123"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2810 · function

```
bool boost::parser::detail::text::operator ==(utf_iterator lhs,S rhs)
```

AST с фрагментами · строки 2810–2823

```
2812 Фрагмент с неоднозначным синтаксисом — if constexpr ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS std::forward_iterator<I> #else is_forward<I> #endif ) { return lhs.curr() == rhs; } else { return lhs.curr() == rhs && lhs.buf_index_ == lhs.buf_last_; }
```

<a id="sym-1717124"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2826 · function

```
BOOST_PARSER_CONSTEXPR bool boost::parser::detail::text::operator !=(utf_iterator lhs,S rhs)
```

AST · строки 2826–2827

```
2827 Возвращает !(lhs == rhs)
```

<a id="sym-1717125"></a>

## boost::parser::detail::text::utf_iterator::decode_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2840 · function

```
char32_t boost::parser::detail::text::utf_iterator::decode_code_point()
```

AST · строки 2840–3067

```
2842 Если (FromFormat == format::utf8)
2843   Объявляет — char32_t cp = *curr();
2844   Операция — ++curr()
2845   Записывает в to_increment_ значение 1
2846   Если (cp < 0x80)
2847     Возвращает cp
2872   Объявляет — unsigned char curr_c = (unsigned char)cp;
2874   Объявляет — auto error = [&]() { return ErrorHandler{}("Ill-formed UTF-8."); };
2877   Объявляет — auto next = [&]() { ++curr(); ++to_increment_; };
2885   Если (detail::in(0xc2, curr_c, 0xdf))
2886     Записывает в cp значение curr_c & 0b00011111
2887     Если (curr() == last_)
2888       Возвращает error()
2889     Записывает в curr_c значение *curr()
2890     Если (!detail::in(0x80, curr_c, 0xbf))
2891       Возвращает error()
2892     Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2893     Вызывает next()
2895   Иначе
2895     Если (curr_c == 0xe0)
2896       Записывает в cp значение curr_c & 0b00001111
2897       Если (curr() == last_)
2898         Возвращает error()
2899       Записывает в curr_c значение *curr()
2900       Если (!detail::in(0xa0, curr_c, 0xbf))
2901         Возвращает error()
2902       Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2903       Вызывает next()
2904       Если (curr() == last_)
2905         Возвращает error()
2906       Записывает в curr_c значение *curr()
2907       Если (!detail::in(0x80, curr_c, 0xbf))
2908         Возвращает error()
2909       Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2910       Вызывает next()
2911     Иначе
2911       Если (detail::in(0xe1, curr_c, 0xec))
2912         Записывает в cp значение curr_c & 0b00001111
2913         Если (curr() == last_)
2914           Возвращает error()
2915         Записывает в curr_c значение *curr()
2916         Если (!detail::in(0x80, curr_c, 0xbf))
2917           Возвращает error()
2918         Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2919         Вызывает next()
2920         Если (curr() == last_)
2921           Возвращает error()
2922         Записывает в curr_c значение *curr()
2923         Если (!detail::in(0x80, curr_c, 0xbf))
2924           Возвращает error()
2925         Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2926         Вызывает next()
2927       Иначе
2927         Если (curr_c == 0xed)
2928           Записывает в cp значение curr_c & 0b00001111
2929           Если (curr() == last_)
2930             Возвращает error()
2931           Записывает в curr_c значение *curr()
2932           Если (!detail::in(0x80, curr_c, 0x9f))
2933             Возвращает error()
2934           Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2935           Вызывает next()
2936           Если (curr() == last_)
2937             Возвращает error()
2938           Записывает в curr_c значение *curr()
2939           Если (!detail::in(0x80, curr_c, 0xbf))
2940             Возвращает error()
2941           Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2942           Вызывает next()
2943         Иначе
2943           Если (detail::in(0xee, curr_c, 0xef))
2944             Записывает в cp значение curr_c & 0b00001111
2945             Если (curr() == last_)
2946               Возвращает error()
2947             Записывает в curr_c значение *curr()
2948             Если (!detail::in(0x80, curr_c, 0xbf))
2949               Возвращает error()
2950             Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2951             Вызывает next()
2952             Если (curr() == last_)
2953               Возвращает error()
2954             Записывает в curr_c значение *curr()
2955             Если (!detail::in(0x80, curr_c, 0xbf))
2956               Возвращает error()
2957             Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2958             Вызывает next()
2960           Иначе
2960             Если (curr_c == 0xf0)
2961               Записывает в cp значение curr_c & 0b00000111
2962               Если (curr() == last_)
2963                 Возвращает error()
2964               Записывает в curr_c значение *curr()
2965               Если (!detail::in(0x90, curr_c, 0xbf))
2966                 Возвращает error()
2967               Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2968               Вызывает next()
2969               Если (curr() == last_)
2970                 Возвращает error()
2971               Записывает в curr_c значение *curr()
2972               Если (!detail::in(0x80, curr_c, 0xbf))
2973                 Возвращает error()
2974               Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2975               Вызывает next()
2976               Если (curr() == last_)
2977                 Возвращает error()
2978               Записывает в curr_c значение *curr()
2979               Если (!detail::in(0x80, curr_c, 0xbf))
2980                 Возвращает error()
2981               Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2982               Вызывает next()
2983             Иначе
2983               Если (detail::in(0xf1, curr_c, 0xf3))
2984                 Записывает в cp значение curr_c & 0b00000111
2985                 Если (curr() == last_)
2986                   Возвращает error()
2987                 Записывает в curr_c значение *curr()
2988                 Если (!detail::in(0x80, curr_c, 0xbf))
2989                   Возвращает error()
2990                 Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2991                 Вызывает next()
2992                 Если (curr() == last_)
2993                   Возвращает error()
2994                 Записывает в curr_c значение *curr()
2995                 Если (!detail::in(0x80, curr_c, 0xbf))
2996                   Возвращает error()
2997                 Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
2998                 Вызывает next()
2999                 Если (curr() == last_)
3000                   Возвращает error()
3001                 Записывает в curr_c значение *curr()
3002                 Если (!detail::in(0x80, curr_c, 0xbf))
3003                   Возвращает error()
3004                 Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
3005                 Вызывает next()
3006               Иначе
3006                 Если (curr_c == 0xf4)
3007                   Записывает в cp значение curr_c & 0b00000111
3008                   Если (curr() == last_)
3009                     Возвращает error()
3010                   Записывает в curr_c значение *curr()
3011                   Если (!detail::in(0x80, curr_c, 0x8f))
3012                     Возвращает error()
3013                   Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
3014                   Вызывает next()
3015                   Если (curr() == last_)
3016                     Возвращает error()
3017                   Записывает в curr_c значение *curr()
3018                   Если (!detail::in(0x80, curr_c, 0xbf))
3019                     Возвращает error()
3020                   Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
3021                   Вызывает next()
3022                   Если (curr() == last_)
3023                     Возвращает error()
3024                   Записывает в curr_c значение *curr()
3025                   Если (!detail::in(0x80, curr_c, 0xbf))
3026                     Возвращает error()
3027                   Записывает в cp значение (cp << 6) + (curr_c & 0b00111111)
3028                   Вызывает next()
3029                 Иначе
3030                   Возвращает error()
3032   Возвращает cp
3033 Иначе
3033   Если (FromFormat == format::utf16)
3034     Объявляет — char16_t hi = *curr();
3035     Операция — ++curr()
3036     Записывает в to_increment_ значение 1
3037     Если (!boost::parser::detail::text::surrogate(hi))
3038       Возвращает hi
3040     Если (boost::parser::detail::text::low_surrogate(hi))
3041       Возвращает ErrorHandler{}( "Invalid UTF-16 sequence; lone trailing surrogate.")
3046     Если (curr() == last_)
3047       Возвращает ErrorHandler{}( "Invalid UTF-16 sequence; lone leading surrogate.")
3051     Объявляет — char16_t lo = *curr();
3052     Операция — ++curr()
3053     Операция — ++to_increment_
3054     Если (!boost::parser::detail::text::low_surrogate(lo))
3055       Возвращает ErrorHandler{}( "Invalid UTF-16 sequence; lone leading surrogate.")
3059     Возвращает char32_t((hi - high_surrogate_base) << 10) + (lo - low_surrogate_base)
3061   Иначе
3062     Объявляет — char32_t retval = *curr();
3063     Операция — ++curr()
3064     Записывает в to_increment_ значение 1
3065     Возвращает retval
```

<a id="sym-1717126"></a>

## boost::parser::detail::text::utf_iterator::decode_code_point::__anond39cac7e0802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2874 · function

```
boost::parser::detail::text::utf_iterator::decode_code_point::__anond39cac7e0802()
```

Лямбда AST · строки 2874–2876

```
2874 Захват лямбды — [&]
2875 Возвращает ErrorHandler{}("Ill-formed UTF-8.")
```

<a id="sym-1717127"></a>

## boost::parser::detail::text::utf_iterator::decode_code_point::__anond39cac7e0902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 2877 · function

```
boost::parser::detail::text::utf_iterator::decode_code_point::__anond39cac7e0902()
```

Лямбда AST · строки 2877–2880

```
2877 Захват лямбды — [&]
2878 Операция — ++curr()
2879 Операция — ++to_increment_
```

<a id="sym-1717128"></a>

## boost::parser::detail::text::utf_iterator::decode_code_point_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3074 · function

```
char32_t boost::parser::detail::text::utf_iterator::decode_code_point_reverse()
```

Границы Ctags · строки 3074–3113

```
3079 Если (FromFormat == format::utf8)
3080   Записывает в curr() значение detail::decrement(first(), curr())
3081   Объявляет — auto initial = curr();
3082   Объявляет — char32_t cp = decode_code_point();
3083   Записывает в curr() значение initial
3084   Возвращает cp
3085 Иначе
3085   Если (FromFormat == format::utf16)
3086     Объявляет — char16_t lo = *--curr();
3087     Если (!boost::parser::detail::text::surrogate(lo))
3088       Возвращает lo
3090     Если (boost::parser::detail::text::high_surrogate(lo))
3091       Возвращает ErrorHandler{}( "Invalid UTF-16 sequence; lone leading surrogate.")
3096     Если (curr() == first())
3097       Возвращает ErrorHandler{}( "Invalid UTF-16 sequence; lone trailing surrogate.")
3101     Объявляет — char16_t hi = *detail::prev(curr());
3102     Если (!boost::parser::detail::text::high_surrogate(hi))
3103       Возвращает ErrorHandler{}( "Invalid UTF-16 sequence; lone trailing surrogate.")
3106     Операция — --curr()
3108     Возвращает char32_t((hi - high_surrogate_base) << 10) + (lo - low_surrogate_base)
3110   Иначе
3111     Возвращает *--curr()
```

<a id="sym-1717129"></a>

## boost::parser::detail::text::utf_iterator::encode_code_point

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3116 · function

```
Out boost::parser::detail::text::utf_iterator::encode_code_point(char32_t cp,Out out)
```

AST · строки 3116–3147

```
3118 Если (ToFormat == format::utf8)
3119   Если (cp < 0x80)
3120     Записывает в *out++ значение static_cast<char8_type>(cp)
3121   Иначе
3121     Если (cp < 0x800)
3122       Записывает в *out++ значение static_cast<char8_type>(0xC0 + (cp >> 6))
3123       Записывает в *out++ значение static_cast<char8_type>(0x80 + (cp & 0x3f))
3124     Иначе
3124       Если (cp < 0x10000)
3125         Записывает в *out++ значение static_cast<char8_type>(0xe0 + (cp >> 12))
3126         Записывает в *out++ значение static_cast<char8_type>(0x80 + ((cp >> 6) & 0x3f))
3127         Записывает в *out++ значение static_cast<char8_type>(0x80 + (cp & 0x3f))
3128       Иначе
3129         Записывает в *out++ значение static_cast<char8_type>(0xf0 + (cp >> 18))
3130         Записывает в *out++ значение static_cast<char8_type>(0x80 + ((cp >> 12) & 0x3f))
3131         Записывает в *out++ значение static_cast<char8_type>(0x80 + ((cp >> 6) & 0x3f))
3132         Записывает в *out++ значение static_cast<char8_type>(0x80 + (cp & 0x3f))
3134 Иначе
3134   Если (ToFormat == format::utf16)
3135     Если (cp < 0x10000)
3136       Записывает в *out++ значение static_cast<char16_t>(cp)
3137     Иначе
3138       Записывает в *out++ значение static_cast<char16_t>(cp >> 10) + high_surrogate_base
3140       Записывает в *out++ значение static_cast<char16_t>(cp & 0x3ff) + low_surrogate_base
3143   Иначе
3144     Записывает в *out++ значение cp
3146 Возвращает out
```

<a id="sym-1717130"></a>

## boost::parser::detail::text::utf_iterator::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3149 · function

```
void boost::parser::detail::text::utf_iterator::read()
```

AST с фрагментами · строки 3149–3192

```
3151 Объявляет — I initial;
3152 Если ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS std::forward_iterator<I> #else is_forward<I> #endif ) { initial = curr(); } if constexpr (noexcept(ErrorHandler{}(""))) { char32_t cp = decode_code_point(); auto it = encode_code_point(cp, buf_.begin()); buf_index_ = 0; buf_last_ = uint8_t(it - buf_.begin()); }
3166   Операция — else { #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS auto buf = buf_
3169 Защищённый блок — try
3170   Операция — #endif
3171   Объявляет — char32_t cp = decode_code_point();
3172   Объявляет — auto it = encode_code_point(cp, buf_.begin());
3173   Записывает в buf_index_ значение 0
3174   Записывает в buf_last_ значение it - buf_.begin()
3175   Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
3176   Обработчик исключения — catch (...)
3177     Записывает в buf_ значение buf
3178     Записывает в curr() значение initial
3179     Выбрасывает исключение — throw;
3181 Операция — #endif
```

<a id="sym-1717131"></a>

## boost::parser::detail::text::utf_iterator::read_reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3194 · function

```
void boost::parser::detail::text::utf_iterator::read_reverse()
```

AST с фрагментами · строки 3194–3221

```
3196 Объявляет — auto initial = curr();
3197 Если (noexcept(ErrorHandler{}("")))
3198   Объявляет — char32_t cp = decode_code_point_reverse();
3199   Объявляет — auto it = encode_code_point(cp, buf_.begin());
3200   Записывает в buf_last_ значение uint8_t(it - buf_.begin())
3201   Записывает в buf_index_ значение buf_last_ - 1
3202   Записывает в to_increment_ значение (int)std::distance(curr(), initial)
3203 Иначе
3204   Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
3205     Объявляет — auto buf = buf_;
3206     Защищённый блок — try
3207       Операция — #endif
3208       Объявляет — char32_t cp = decode_code_point_reverse();
3209       Объявляет — auto it = encode_code_point(cp, buf_.begin());
3210       Записывает в buf_last_ значение it - buf_.begin()
3211       Записывает в buf_index_ значение buf_last_ - 1
3212       Записывает в to_increment_ значение std::distance(curr(), initial)
3213       Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
3214       Обработчик исключения — catch (...)
3215         Записывает в buf_ значение buf
3216         Записывает в curr() значение initial
3217         Выбрасывает исключение — throw;
```

<a id="sym-1717132"></a>

## boost::parser::detail::text::utf_iterator::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3228 · function

```
I boost::parser::detail::text::utf_iterator::first() const
```

Границы Ctags · строки 3228–3234

```
3233 Возвращает first_and_curr_.first
```

<a id="sym-1717133"></a>

## boost::parser::detail::text::utf_iterator::curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3235 · function

```
I & boost::parser::detail::text::utf_iterator::curr()
```

Границы Ctags · строки 3235–3235

```
3235 Возвращает first_and_curr_.curr
```

<a id="sym-1717134"></a>

## boost::parser::detail::text::utf_iterator::curr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3236 · function

```
I boost::parser::detail::text::utf_iterator::curr() const
```

AST · строки 3236–3236

```
3236 Возвращает first_and_curr_.curr
```

<a id="sym-1717135"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3350 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage()
```

Границы Ctags · строки 3350–3355

```
3355 Пустое тело функции.
```

<a id="sym-1717136"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3356 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage(V & base)
```

AST · строки 3356–3358

```
3356 Инициализирует — : first_{detail::begin(base)}, last_{detail::end(base)}
3358 Пустое тело функции.
```

<a id="sym-1717137"></a>

## boost::parser::detail::text::detail::first_last_storage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3360 · function

```
auto boost::parser::detail::text::detail::first_last_storage::begin(iterator_t<V> & it) const
```

AST · строки 3360–3360

```
3360 Возвращает first_
```

<a id="sym-1717138"></a>

## boost::parser::detail::text::detail::first_last_storage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3361 · function

```
auto boost::parser::detail::text::detail::first_last_storage::end(iterator_t<V> & it) const
```

AST · строки 3361–3361

```
3361 Возвращает last_
```

<a id="sym-1717139"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3381 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage()
```

Границы Ctags · строки 3381–3385

```
3385 Пустое тело функции.
```

<a id="sym-1717140"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3386 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage(V & base)
```

AST · строки 3386–3386

```
3386 Инициализирует — : first_{detail::begin(base)}
3386 Пустое тело функции.
```

<a id="sym-1717141"></a>

## boost::parser::detail::text::detail::first_last_storage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3388 · function

```
auto boost::parser::detail::text::detail::first_last_storage::begin(iterator_t<V> & it) const
```

AST · строки 3388–3388

```
3388 Возвращает first_
```

<a id="sym-1717142"></a>

## boost::parser::detail::text::detail::first_last_storage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3389 · function

```
auto boost::parser::detail::text::detail::first_last_storage::end(iterator_t<V> & it) const
```

AST с фрагментами · строки 3389–3401

```
3390 Фрагмент с неоднозначным синтаксисом — if constexpr ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS requires { iterator_t<V>(it.begin(), it.end(), it.end()); } #else is_detected_v<trinary_iter_ctor, iterator_t<V>> #endif ) { return iterator_t<V>(it.begin(), it.end(), it.end()); } else { return it.end(); }
```

<a id="sym-1717143"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3414 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage()
```

Границы Ctags · строки 3414–3418

```
3418 Пустое тело функции.
```

<a id="sym-1717144"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3419 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage(V & base)
```

AST · строки 3419–3419

```
3419 Инициализирует — : last_{detail::end(base)}
3419 Пустое тело функции.
```

<a id="sym-1717145"></a>

## boost::parser::detail::text::detail::first_last_storage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3421 · function

```
auto boost::parser::detail::text::detail::first_last_storage::begin(iterator_t<V> & it) const
```

AST · строки 3421–3427

```
3422 Если (is_utf_iter<iterator_t<V>>)
3423   Возвращает iterator_t<V>(it.begin(), it.begin(), it.end())
3424 Иначе
3425   Завершает вызов без значения
```

<a id="sym-1717146"></a>

## boost::parser::detail::text::detail::first_last_storage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3428 · function

```
auto boost::parser::detail::text::detail::first_last_storage::end(iterator_t<V> & it) const
```

AST · строки 3428–3428

```
3428 Возвращает last_
```

<a id="sym-1717147"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3436 · prototype

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage()
```

Явное объявление · строки 3436–3436

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717148"></a>

## boost::parser::detail::text::detail::first_last_storage::first_last_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3437 · function

```
boost::parser::detail::text::detail::first_last_storage::first_last_storage(V & base)
```

AST · строки 3437–3437

```
3437 Пустое тело функции.
```

<a id="sym-1717149"></a>

## boost::parser::detail::text::detail::first_last_storage::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3439 · function

```
auto boost::parser::detail::text::detail::first_last_storage::begin(iterator_t<V> & it) const
```

AST · строки 3439–3445

```
3440 Если (is_utf_iter<iterator_t<V>>)
3441   Возвращает iterator_t<V>(it.begin(), it.begin(), it.end())
3442 Иначе
3443   Завершает вызов без значения
```

<a id="sym-1717150"></a>

## boost::parser::detail::text::detail::first_last_storage::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3446 · function

```
auto boost::parser::detail::text::detail::first_last_storage::end(iterator_t<V> & it) const
```

AST с фрагментами · строки 3446–3458

```
3447 Фрагмент с неоднозначным синтаксисом — if constexpr ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS requires { iterator_t<V>(it.begin(), it.end(), it.end()); } #else is_detected_v<trinary_iter_ctor, iterator_t<V>> #endif ) { return iterator_t<V>(it.begin(), it.end(), it.end()); } else { return it.end(); }
```

<a id="sym-1717151"></a>

## boost::parser::detail::text::detail::uc_view_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 3463 · function

```
auto boost::parser::detail::text::detail::uc_view_category()
```

AST · строки 3463–3469

```
3464 Если (common_range_v<V> && bidirectional_range_v<V>)
3465   Возвращает std::bidirectional_iterator_tag{}
3466 Иначе
3467   Возвращает std::forward_iterator_tag{}
```

<a id="sym-1717152"></a>

## boost::parser::detail::text::detail::format_to_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator_fwd.hpp, строка 30 · prototype

```
auto boost::parser::detail::text::detail::format_to_type()
```

[Разбор связанной реализации](symbols-1718.md#sym-1717097)

<a id="sym-1717153"></a>

## boost::parser::detail::text::detail::iterator_to_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 23 · function

```
auto boost::parser::detail::text::detail::iterator_to_tag()
```

Текст тела в диапазоне Ctags · строки 23–42

```
25 Директива препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
26 Условие в исходнике — if constexpr (std::random_access_iterator<I>) {
27 Возвращает — return std::random_access_iterator_tag{};
28 Строка реализации — } else if constexpr (std::bidirectional_iterator<I>) {
29 Возвращает — return std::bidirectional_iterator_tag{};
30 Строка реализации — } else if constexpr (std::forward_iterator<I>) {
31 Директива препроцессора — #else
32 Условие в исходнике — if constexpr (detail::random_access_iterator_v<I>) {
33 Возвращает — return std::random_access_iterator_tag{};
34 Строка реализации — } else if constexpr (detail::bidirectional_iterator_v<I>) {
35 Возвращает — return std::bidirectional_iterator_tag{};
36 Строка реализации — } else if constexpr (detail::forward_iterator_v<I>) {
37 Директива препроцессора — #endif
38 Возвращает — return std::forward_iterator_tag{};
39 Строка реализации — } else {
40 Возвращает — return std::input_iterator_tag{};
```

<a id="sym-1717154"></a>

## boost::parser::detail::text::detail::cast_to_charn::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 56 · function

```
Char boost::parser::detail::text::detail::cast_to_charn::operator ()(Char c) const
```

AST · строки 56–56

```
56 Возвращает c
```

<a id="sym-1717155"></a>

## boost::parser::detail::text::detail::function_for_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 63 · function

```
auto boost::parser::detail::text::detail::function_for_tag(Arg arg)
```

AST с фрагментами · строки 63–75

```
65 Ветка препроцессора — #if defined(__cpp_char8_t)
66   Если (std::is_same_v<Tag, cast_to_char8>)
67     Возвращает (char8_t)arg
68   Фрагмент с неоднозначным синтаксисом — else
70 Если (std::is_same_v<Tag, cast_to_char16>)
71   Возвращает (char16_t)arg
72 Иначе
72   Если (std::is_same_v<Tag, cast_to_char32>)
73     Возвращает (char32_t)arg
```

<a id="sym-1717156"></a>

## boost::parser::detail::text::project_view::project_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 97 · prototype

```
boost::parser::detail::text::project_view::project_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1717157"></a>

## boost::parser::detail::text::project_view::project_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 102 · function

```
boost::parser::detail::text::project_view::project_view(V base)
```

AST · строки 102–102

```
102 Инициализирует — : base_(std::move(base))
102 Пустое тело функции.
```

<a id="sym-1717158"></a>

## boost::parser::detail::text::project_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 104 · function

```
V & boost::parser::detail::text::project_view::base()
```

Границы Ctags · строки 104–104

```
104 Возвращает base_
```

<a id="sym-1717159"></a>

## boost::parser::detail::text::project_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 105 · function

```
const V & boost::parser::detail::text::project_view::base() const
```

Границы Ctags · строки 105–105

```
105 Возвращает base_
```

<a id="sym-1717160"></a>

## boost::parser::detail::text::project_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 106 · function

```
V boost::parser::detail::text::project_view::base()
```

Возвращает результат std::move с аргументами base_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает std::move(base_)
```

<a id="sym-1717161"></a>

## boost::parser::detail::text::project_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 108 · function

```
iterator<false> boost::parser::detail::text::project_view::begin()
```

AST · строки 108–108

```
108 Возвращает iterator<false>{detail::begin(base_)}
```

<a id="sym-1717162"></a>

## boost::parser::detail::text::project_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 109 · function

```
iterator<true> boost::parser::detail::text::project_view::begin() const
```

Границы Ctags · строки 109–113

```
113 Возвращает iterator<true>{detail::begin(base_)}
```

<a id="sym-1717163"></a>

## boost::parser::detail::text::project_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 115 · function

```
sentinel<false> boost::parser::detail::text::project_view::end()
```

AST · строки 115–115

```
115 Возвращает sentinel<false>{detail::end(base_)}
```

<a id="sym-1717164"></a>

## boost::parser::detail::text::project_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 117 · function

```
iterator<false> boost::parser::detail::text::project_view::end()
```

AST · строки 117–118

```
118 Возвращает iterator<false>{detail::end(base_)}
```

<a id="sym-1717165"></a>

## boost::parser::detail::text::project_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 120 · function

```
sentinel<true> boost::parser::detail::text::project_view::end() const
```

Границы Ctags · строки 120–123

```
123 Возвращает sentinel<true>{detail::end(base_)}
```

<a id="sym-1717166"></a>

## boost::parser::detail::text::project_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 124 · function

```
iterator<true> boost::parser::detail::text::project_view::end() const
```

AST · строки 124–127

```
127 Возвращает iterator<true>{detail::end(base_)}
```

<a id="sym-1717167"></a>

## boost::parser::detail::text::project_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 130 · function

```
auto boost::parser::detail::text::project_view::size()
```

Возвращает результат std::ranges::size с аргументами base_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–130

```
130 Возвращает std::ranges::size(base_)
```

<a id="sym-1717168"></a>

## boost::parser::detail::text::project_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 131 · function

```
auto boost::parser::detail::text::project_view::size() const
```

Возвращает результат std::ranges::size с аргументами base_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–131

```
131 Возвращает std::ranges::size(base_)
```

<a id="sym-1717169"></a>

## boost::parser::detail::text::project_view::iterator::base_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 167 · function

```
iterator_type & boost::parser::detail::text::project_view::iterator::base_reference()
```

Границы Ctags · строки 167–167

```
167 Возвращает it_
```

<a id="sym-1717170"></a>

## boost::parser::detail::text::project_view::iterator::base_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 168 · function

```
iterator_type boost::parser::detail::text::project_view::iterator::base_reference() const
```

AST · строки 168–168

```
168 Возвращает it_
```

<a id="sym-1717171"></a>

## boost::parser::detail::text::project_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 178 · function

```
requires std::sentinel_for<sentinel_type,std::ranges::iterator_t<detail::maybe_const<OtherConst,V>>> bool boost::parser::detail::text::project_view::operator ==(const iterator<OtherConst> & x,const sentinel & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.end_.

AST · строки 178–180

```
180 Возвращает x.it_ == y.end_
```

<a id="sym-1717172"></a>

## boost::parser::detail::text::project_view::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 187 · function

```
boost::parser::detail::text::project_view::operator -(const iterator<OtherConst> & x,const sentinel & y)
```

AST · строки 187–188

```
188 Возвращает x.it_ - y.end_
```

<a id="sym-1717173"></a>

## boost::parser::detail::text::project_view::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 195 · function

```
boost::parser::detail::text::project_view::operator -(const sentinel & y,const iterator<OtherConst> & x)
```

AST · строки 195–196

```
196 Возвращает y.end_ - x.it_
```

<a id="sym-1717174"></a>

## boost::parser::detail::text::project_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 199 · prototype

```
boost::parser::detail::text::project_view::iterator::iterator()
```

Явное объявление · строки 199–199

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717175"></a>

## boost::parser::detail::text::project_view::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 200 · function

```
boost::parser::detail::text::project_view::iterator::iterator(iterator_type it)
```

AST · строки 200–200

```
200 Инициализирует — : it_(std::move(it))
200 Пустое тело функции.
```

<a id="sym-1717176"></a>

## boost::parser::detail::text::project_view::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 203 · function

```
reference_type boost::parser::detail::text::project_view::iterator::operator *() const
```

Возвращает результат F с аргументами *it_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает F(*it_)
```

<a id="sym-1717177"></a>

## boost::parser::detail::text::project_view::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 205 · function

```
reference_type boost::parser::detail::text::project_view::iterator::operator *() const
```

AST · строки 205–208

```
207 Возвращает detail::function_for_tag<F>(*it_)
```

<a id="sym-1717178"></a>

## boost::parser::detail::text::project_view::sentinel::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 229 · prototype

```
boost::parser::detail::text::project_view::sentinel::sentinel()
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717179"></a>

## boost::parser::detail::text::project_view::sentinel::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 230 · function

```
boost::parser::detail::text::project_view::sentinel::sentinel(sentinel_type end)
```

AST · строки 230–230

```
230 Инициализирует — : end_(std::move(end))
230 Пустое тело функции.
```

<a id="sym-1717180"></a>

## boost::parser::detail::text::project_view::sentinel::sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 234 · function

```
boost::parser::detail::text::project_view::sentinel::sentinel(sentinel<!Const> i)
```

Границы Ctags · строки 234–240

```
240 Пустое тело функции.
```

<a id="sym-1717181"></a>

## boost::parser::detail::text::project_view::sentinel::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 242 · function

```
sentinel_type boost::parser::detail::text::project_view::sentinel::base() const
```

AST · строки 242–242

```
242 Возвращает end_
```

<a id="sym-1717182"></a>

## boost::parser::detail::text::project_view::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 248 · function

```
requires std::sentinel_for<sentinel_type,std::ranges::iterator_t<detail::maybe_const<OtherConst,V>>> bool boost::parser::detail::text::project_view::operator ==(const iterator<OtherConst> & x,const sentinel & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.end_.

AST · строки 248–250

```
250 Возвращает x.it_ == y.end_
```

<a id="sym-1717183"></a>

## boost::parser::detail::text::project_view::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 257 · function

```
boost::parser::detail::text::project_view::operator -(const iterator<OtherConst> & x,const sentinel & y)
```

AST · строки 257–258

```
258 Возвращает x.it_ - y.end_
```

<a id="sym-1717184"></a>

## boost::parser::detail::text::project_view::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 265 · function

```
boost::parser::detail::text::project_view::operator -(const sentinel & y,const iterator<OtherConst> & x)
```

AST · строки 265–266

```
266 Возвращает y.end_ - x.it_
```

<a id="sym-1717185"></a>

## boost::parser::detail::text::detail::project_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 289 · function

```
boost::parser::detail::text::detail::project_impl::operator ()(R && r) const
```

AST · строки 289–292

```
291 Возвращает project_view_type<R>(std::forward<R>(r))
```

<a id="sym-1717186"></a>

## boost::parser::detail::text::char8_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 377 · prototype

```
boost::parser::detail::text::char8_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717187"></a>

## boost::parser::detail::text::char16_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 379 · prototype

```
boost::parser::detail::text::char16_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717188"></a>

## boost::parser::detail::text::char32_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 381 · prototype

```
boost::parser::detail::text::char32_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717189"></a>

## boost::parser::detail::text::detail::as_charn_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 396 · function

```
requires (std::ranges::viewable_range<R> && std::ranges::input_range<R> && std::convertible_to<std::ranges::range_reference_t<R>,format_to_type_t<Format>>)auto boost::parser::detail::text::detail::as_charn_impl::operator ()(R && r) const
```

AST · строки 396–408

```
398 Операция — using T = remove_cv_ref_t<R>;
399 Если (detail::is_empty_view<T>)
400   Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
401     Возвращает std::ranges::empty_view<format_to_type_t<Format>>{}
402     Ветка препроцессора — #else
403       Возвращает 42
405 Иначе
406   Возвращает View(std::forward<R>(r))
```

<a id="sym-1717190"></a>

## boost::parser::detail::text::unpacking_view::unpacking_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 443 · prototype

```
boost::parser::detail::text::unpacking_view::unpacking_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1717191"></a>

## boost::parser::detail::text::unpacking_view::unpacking_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 448 · function

```
boost::parser::detail::text::unpacking_view::unpacking_view(V base)
```

AST · строки 448–448

```
448 Инициализирует — : base_(std::move(base))
448 Пустое тело функции.
```

<a id="sym-1717192"></a>

## boost::parser::detail::text::unpacking_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 450 · function

```
V boost::parser::detail::text::unpacking_view::base() const
```

Границы Ctags · строки 450–456

```
455 Возвращает base_
```

<a id="sym-1717193"></a>

## boost::parser::detail::text::unpacking_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 457 · function

```
V boost::parser::detail::text::unpacking_view::base()
```

Возвращает результат std::move с аргументами base_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–457

```
457 Возвращает std::move(base_)
```

<a id="sym-1717194"></a>

## boost::parser::detail::text::unpacking_view::code_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 459 · function

```
auto boost::parser::detail::text::unpacking_view::code_units() const
```

AST · строки 459–466

```
461 Объявляет — auto unpacked = boost::parser::detail::text::unpack_iterator_and_sentinel( detail::begin(base_), detail::end(base_));
464 Возвращает BOOST_PARSER_DETAIL_TEXT_SUBRANGE( unpacked.first, unpacked.last)
```

<a id="sym-1717195"></a>

## boost::parser::detail::text::unpacking_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 468 · function

```
auto boost::parser::detail::text::unpacking_view::begin()
```

AST · строки 468–468

```
468 Возвращает code_units().begin()
```

<a id="sym-1717196"></a>

## boost::parser::detail::text::unpacking_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 469 · function

```
auto boost::parser::detail::text::unpacking_view::begin() const
```

AST · строки 469–469

```
469 Возвращает code_units().begin()
```

<a id="sym-1717197"></a>

## boost::parser::detail::text::unpacking_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 471 · function

```
auto boost::parser::detail::text::unpacking_view::end()
```

AST · строки 471–471

```
471 Возвращает code_units().end()
```

<a id="sym-1717198"></a>

## boost::parser::detail::text::unpacking_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 472 · function

```
auto boost::parser::detail::text::unpacking_view::end() const
```

AST · строки 472–472

```
472 Возвращает code_units().end()
```

<a id="sym-1717199"></a>

## boost::parser::detail::text::unpacking_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 476 · prototype

```
boost::parser::detail::text::unpacking_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717200"></a>

## boost::parser::detail::text::utf_view::make_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 489 · function

```
auto boost::parser::detail::text::utf_view::make_begin(I first,S last)
```

AST · строки 489–496

```
491 Если (detail::bidirectional_iterator_v<I>)
492   Возвращает utf_iterator<FromFormat, Format, I, S>{first, first, last}
493 Иначе
494   Возвращает utf_iterator<FromFormat, Format, I, S>{first, last}
```

<a id="sym-1717201"></a>

## boost::parser::detail::text::utf_view::make_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 498 · function

```
auto boost::parser::detail::text::utf_view::make_end(I first,S last)
```

AST · строки 498–507

```
500 Если (!std::is_same_v<I, S>)
501   Возвращает last
502 Иначе
502   Если (detail::bidirectional_iterator_v<I>)
503     Возвращает utf_iterator<FromFormat, Format, I, S>{first, last, last}
504   Иначе
505     Возвращает utf_iterator<FromFormat, Format, I, S>{last, last}
```

<a id="sym-1717202"></a>

## boost::parser::detail::text::utf_view::utf_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 511 · prototype

```
boost::parser::detail::text::utf_view::utf_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1717203"></a>

## boost::parser::detail::text::utf_view::utf_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 513 · function

```
boost::parser::detail::text::utf_view::utf_view(V base)
```

AST · строки 513–513

```
513 Инициализирует — : base_{std::move(base)}
513 Пустое тело функции.
```

<a id="sym-1717204"></a>

## boost::parser::detail::text::utf_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 515 · function

```
V boost::parser::detail::text::utf_view::base() const
```

Границы Ctags · строки 515–519

```
519 Возвращает base_
```

<a id="sym-1717205"></a>

## boost::parser::detail::text::utf_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 520 · function

```
V boost::parser::detail::text::utf_view::base()
```

Возвращает результат std::move с аргументами base_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–520

```
520 Возвращает std::move(base_)
```

<a id="sym-1717206"></a>

## boost::parser::detail::text::utf_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 522 · function

```
auto boost::parser::detail::text::utf_view::begin()
```

AST · строки 522–530

```
524 Объявляет — constexpr format from_format = detail::format_of<detail::range_value_t<V>>();
525 Если (detail::is_charn_view<V>)
526   Возвращает make_begin<from_format>(detail::begin(base_.base()), detail::end(base_.base()))
527 Иначе
528   Возвращает make_begin<from_format>(detail::begin(base_), detail::end(base_))
```

<a id="sym-1717207"></a>

## boost::parser::detail::text::utf_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 531 · function

```
auto boost::parser::detail::text::utf_view::begin() const
```

AST · строки 531–539

```
533 Объявляет — constexpr format from_format = detail::format_of<detail::range_value_t<const V>>();
534 Если (detail::is_charn_view<V>)
535   Возвращает make_begin<from_format>(detail::begin(base_.base()), detail::end(base_.base()))
536 Иначе
537   Возвращает make_begin<from_format>(detail::begin(base_), detail::end(base_))
```

<a id="sym-1717208"></a>

## boost::parser::detail::text::utf_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 541 · function

```
auto boost::parser::detail::text::utf_view::end()
```

AST · строки 541–549

```
543 Объявляет — constexpr format from_format = detail::format_of<detail::range_value_t<V>>();
544 Если (detail::is_charn_view<V>)
545   Возвращает make_end<from_format>(detail::begin(base_.base()), detail::end(base_.base()))
546 Иначе
547   Возвращает make_end<from_format>(detail::begin(base_), detail::end(base_))
```

<a id="sym-1717209"></a>

## boost::parser::detail::text::utf_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 550 · function

```
auto boost::parser::detail::text::utf_view::end() const
```

AST · строки 550–558

```
552 Объявляет — constexpr format from_format = detail::format_of<detail::range_value_t<const V>>();
553 Если (detail::is_charn_view<V>)
554   Возвращает make_end<from_format>(detail::begin(base_.base()), detail::end(base_.base()))
555 Иначе
556   Возвращает make_end<from_format>(detail::begin(base_), detail::end(base_))
```

<a id="sym-1717210"></a>

## boost::parser::detail::text::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 562 · function

```
std::ostream & boost::parser::detail::text::operator <<(std::ostream & os,utf_view v)
```

Границы Ctags · строки 562–574

```
564 Если (Format == format::utf8)
565   Объявляет — auto out = std::ostreambuf_iterator<char>(os);
566   Цикл — for (auto it = v.begin(); it != v.end(); ++it, ++out)
567     Записывает в *out значение *it
569 Иначе
570   Вызывает boost::parser::detail::text::transcode_to_utf8( v.begin(), v.end(), std::ostreambuf_iterator<char>(os))
573 Возвращает os
```

<a id="sym-1717211"></a>

## boost::parser::detail::text::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 578 · function

```
std::wostream & boost::parser::detail::text::operator <<(std::wostream & os,utf_view v)
```

Границы Ctags · строки 578–590

```
580 Если (Format == format::utf16)
581   Объявляет — auto out = std::ostreambuf_iterator<wchar_t>(os);
582   Цикл — for (auto it = v.begin(); it != v.end(); ++it, ++out)
583     Записывает в *out значение *it
585 Иначе
586   Вызывает boost::parser::detail::text::transcode_to_utf16( v.begin(), v.end(), std::ostreambuf_iterator<wchar_t>(os))
589 Возвращает os
```

<a id="sym-1717212"></a>

## boost::parser::detail::text::utf8_view::utf8_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 604 · prototype

```
boost::parser::detail::text::utf8_view::utf8_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1717213"></a>

## boost::parser::detail::text::utf8_view::utf8_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 609 · function

```
boost::parser::detail::text::utf8_view::utf8_view(V base)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1717213)

<a id="sym-1717214"></a>

## boost::parser::detail::text::utf16_view::utf16_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 622 · prototype

```
boost::parser::detail::text::utf16_view::utf16_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1717215"></a>

## boost::parser::detail::text::utf16_view::utf16_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 627 · function

```
boost::parser::detail::text::utf16_view::utf16_view(V base)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1717215)

<a id="sym-1717216"></a>

## boost::parser::detail::text::utf32_view::utf32_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 640 · prototype

```
boost::parser::detail::text::utf32_view::utf32_view()
```

Реализация для этой записи пока не установлена.

<a id="sym-1717217"></a>

## boost::parser::detail::text::utf32_view::utf32_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 645 · function

```
boost::parser::detail::text::utf32_view::utf32_view(V base)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1717217)

<a id="sym-1717218"></a>

## boost::parser::detail::text::utf8_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 651 · prototype

```
boost::parser::detail::text::utf8_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717219"></a>

## boost::parser::detail::text::utf16_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 653 · prototype

```
boost::parser::detail::text::utf16_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717220"></a>

## boost::parser::detail::text::utf32_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 655 · prototype

```
boost::parser::detail::text::utf32_view(R &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717221"></a>

## boost::parser::detail::text::detail::unpack_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_view.hpp, строка 699 · function

```
decltype(auto) boost::parser::detail::text::detail::unpack_range(R && r)
```

AST · строки 699–720

```
701 Операция — using T = detail::remove_cv_ref_t<R>;
702 Если (forward_range_v<T>)
703   Объявляет — auto unpacked = boost::parser::detail::text::unpack_iterator_and_sentinel(detail::begin(r), detail::end(r));
705   Если (is_bounded_array_v<T>)
706     Объявляет — constexpr auto n = std::extent_v<T>;
707     Если (n && !r[n - 1])
708       Операция — --unpacked.last
709     Возвращает BOOST_PARSER_DETAIL_TEXT_SUBRANGE(unpacked.first, unpacked.last)
710   Иначе
710     Если ( !std::is_same_v<decltype(unpacked.first), iterator_t<R>> || !std::is_same_v<decltype(unpacked.last), sentinel_t<R>>)
713       Возвращает unpacking_view(std::forward<R>(r))
714     Иначе
715       Возвращает std::forward<R>(r)
717 Иначе
718   Возвращает std::forward<R>(r)
```

<a id="sym-1717222"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 30 · function

```
boost::parser::detail::text::optional_ref::optional_ref()
```

AST · строки 30–30

```
30 Инициализирует — : t_(nullptr)
30 Пустое тело функции.
```

<a id="sym-1717223"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 31 · function

```
boost::parser::detail::text::optional_ref::optional_ref(T & t)
```

AST · строки 31–31

```
31 Инициализирует — : t_(&t)
31 Пустое тело функции.
```

<a id="sym-1717224"></a>

## boost::parser::detail::text::optional_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 34 · function

```
decltype(* this->t_=static_cast<U &&> (u),* this) boost::parser::detail::text::optional_ref::operator =(U && u)
```

AST · строки 34–40

```
37 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
38 Записывает в *t_ значение static_cast<U &&>(u)
39 Возвращает *this
```

<a id="sym-1717225"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 42 · function

```
boost::parser::detail::text::optional_ref::operator bool() const
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 42–42

```
42 Возвращает t_ != nullptr
```

<a id="sym-1717226"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 43 · function

```
boost::parser::detail::text::optional_ref::operator bool()
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 43–43

```
43 Возвращает t_ != nullptr
```

<a id="sym-1717227"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 44 · function

```
boost::parser::detail::text::optional_ref::operator bool()
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 44–44

```
44 Возвращает t_ != nullptr
```

<a id="sym-1717228"></a>

## boost::parser::detail::text::optional_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 46 · function

```
T const & boost::parser::detail::text::optional_ref::operator *() const
```

Границы Ctags · строки 46–50

```
48 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
49 Возвращает *t_
```

<a id="sym-1717229"></a>

## boost::parser::detail::text::optional_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 51 · function

```
T const * boost::parser::detail::text::optional_ref::operator ->() const
```

AST · строки 51–55

```
53 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
54 Возвращает t_
```

<a id="sym-1717230"></a>

## boost::parser::detail::text::optional_ref::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 57 · function

```
boost::parser::detail::text::optional_ref::operator T const&() const
```

Границы Ctags · строки 57–61

```
59 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
60 Возвращает *t_
```

<a id="sym-1717231"></a>

## boost::parser::detail::text::optional_ref::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 63 · function

```
boost::parser::detail::text::optional_ref::operator T const&() const
```

Границы Ctags · строки 63–67

```
65 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
66 Возвращает *t_
```

<a id="sym-1717232"></a>

## boost::parser::detail::text::optional_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 69 · function

```
T & boost::parser::detail::text::optional_ref::operator *()
```

Границы Ctags · строки 69–73

```
71 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
72 Возвращает *t_
```

<a id="sym-1717233"></a>

## boost::parser::detail::text::optional_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 75 · function

```
T * boost::parser::detail::text::optional_ref::operator ->()
```

AST · строки 75–79

```
77 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
78 Возвращает t_
```

<a id="sym-1717234"></a>

## boost::parser::detail::text::optional_ref::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 81 · function

```
boost::parser::detail::text::optional_ref::operator T&()
```

Границы Ctags · строки 81–85

```
83 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
84 Возвращает *t_
```

<a id="sym-1717235"></a>

## boost::parser::detail::text::optional_ref::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 87 · function

```
boost::parser::detail::text::optional_ref::operator T&()
```

Границы Ctags · строки 87–91

```
89 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
90 Возвращает *t_
```

<a id="sym-1717236"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 101 · function

```
boost::parser::detail::text::optional_ref::optional_ref()
```

AST · строки 101–101

```
101 Инициализирует — : t_(nullptr)
101 Пустое тело функции.
```

<a id="sym-1717237"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 102 · function

```
boost::parser::detail::text::optional_ref::optional_ref(T & t)
```

AST · строки 102–102

```
102 Инициализирует — : t_(&t)
102 Пустое тело функции.
```

<a id="sym-1717238"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 104 · function

```
boost::parser::detail::text::optional_ref::operator bool() const
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 104–104

```
104 Возвращает t_ != nullptr
```

<a id="sym-1717239"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 105 · function

```
boost::parser::detail::text::optional_ref::operator bool()
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 105–105

```
105 Возвращает t_ != nullptr
```

<a id="sym-1717240"></a>

## boost::parser::detail::text::optional_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 107 · function

```
T & boost::parser::detail::text::optional_ref::operator *() const
```

Границы Ctags · строки 107–111

```
109 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
110 Возвращает *t_
```

<a id="sym-1717241"></a>

## boost::parser::detail::text::optional_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 112 · function

```
T * boost::parser::detail::text::optional_ref::operator ->() const
```

AST · строки 112–116

```
114 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
115 Возвращает t_
```

<a id="sym-1717242"></a>

## boost::parser::detail::text::optional_ref::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 118 · function

```
boost::parser::detail::text::optional_ref::operator T&() const
```

Границы Ctags · строки 118–122

```
120 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
121 Возвращает *t_
```

<a id="sym-1717243"></a>

## boost::parser::detail::text::optional_ref::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 124 · function

```
boost::parser::detail::text::optional_ref::operator T&() const
```

Границы Ctags · строки 124–128

```
126 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
127 Возвращает *t_
```

<a id="sym-1717244"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 138 · function

```
boost::parser::detail::text::optional_ref::optional_ref()
```

AST · строки 138–138

```
138 Инициализирует — : t_(nullptr)
138 Пустое тело функции.
```

<a id="sym-1717245"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 139 · function

```
boost::parser::detail::text::optional_ref::optional_ref(bool & t)
```

AST · строки 139–139

```
139 Инициализирует — : t_(&t)
139 Пустое тело функции.
```

<a id="sym-1717246"></a>

## boost::parser::detail::text::optional_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 142 · function

```
decltype(* this->t_=static_cast<U &&> (u),* this) boost::parser::detail::text::optional_ref::operator =(U && u)
```

AST · строки 142–148

```
145 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
146 Записывает в *t_ значение static_cast<U &&>(u)
147 Возвращает *this
```

<a id="sym-1717247"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 150 · function

```
boost::parser::detail::text::optional_ref::operator bool() const
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 150–150

```
150 Возвращает t_ != nullptr
```

<a id="sym-1717248"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 151 · function

```
boost::parser::detail::text::optional_ref::operator bool()
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 151–151

```
151 Возвращает t_ != nullptr
```

<a id="sym-1717249"></a>

## boost::parser::detail::text::optional_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 153 · function

```
bool const & boost::parser::detail::text::optional_ref::operator *() const
```

Границы Ctags · строки 153–157

```
155 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
156 Возвращает *t_
```

<a id="sym-1717250"></a>

## boost::parser::detail::text::optional_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 158 · function

```
bool const * boost::parser::detail::text::optional_ref::operator ->() const
```

AST · строки 158–162

```
160 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
161 Возвращает t_
```

<a id="sym-1717251"></a>

## boost::parser::detail::text::optional_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 164 · function

```
bool & boost::parser::detail::text::optional_ref::operator *()
```

Границы Ctags · строки 164–168

```
166 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
167 Возвращает *t_
```

<a id="sym-1717252"></a>

## boost::parser::detail::text::optional_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 170 · function

```
bool * boost::parser::detail::text::optional_ref::operator ->()
```

AST · строки 170–174

```
172 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
173 Возвращает t_
```

<a id="sym-1717253"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 184 · function

```
boost::parser::detail::text::optional_ref::optional_ref()
```

AST · строки 184–184

```
184 Инициализирует — : t_(nullptr)
184 Пустое тело функции.
```

<a id="sym-1717254"></a>

## boost::parser::detail::text::optional_ref::optional_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 185 · function

```
boost::parser::detail::text::optional_ref::optional_ref(bool const & t)
```

AST · строки 185–185

```
185 Инициализирует — : t_(&t)
185 Пустое тело функции.
```

<a id="sym-1717255"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 187 · function

```
boost::parser::detail::text::optional_ref::operator bool() const
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 187–187

```
187 Возвращает t_ != nullptr
```

<a id="sym-1717256"></a>

## boost::parser::detail::text::optional_ref::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 188 · function

```
boost::parser::detail::text::optional_ref::operator bool()
```

Результат определяет оператор != для левого операнда t_ и правого операнда nullptr.

Границы Ctags · строки 188–188

```
188 Возвращает t_ != nullptr
```

<a id="sym-1717257"></a>

## boost::parser::detail::text::optional_ref::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 190 · function

```
bool const & boost::parser::detail::text::optional_ref::operator *() const
```

Границы Ctags · строки 190–194

```
192 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
193 Возвращает *t_
```

<a id="sym-1717258"></a>

## boost::parser::detail::text::optional_ref::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 195 · function

```
bool const * boost::parser::detail::text::optional_ref::operator ->() const
```

AST · строки 195–199

```
197 Вызывает BOOST_PARSER_DEBUG_ASSERT(t_)
198 Возвращает t_
```

<a id="sym-1717259"></a>

## boost::parser::detail::text::detail::no_index_within_parent_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 213 · function

```
std::size_t boost::parser::detail::text::detail::no_index_within_parent_t::value() const
```

AST · строки 213–217

```
215 Вызывает BOOST_PARSER_DEBUG_ASSERT(!"This should never be called.")
216 Возвращает 0
```

<a id="sym-1717260"></a>

## boost::parser::detail::text::detail::no_index_within_parent_t::insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 224 · function

```
void boost::parser::detail::text::detail::no_index_within_parent_t::insert_at(std::unique_ptr<trie_node_t<no_index_within_parent_t,Key,Value,KeySize>> const & child,std::ptrdiff_t offset,Iter it,Iter end)
```

AST · строки 224–233

```
233 Пустое тело функции.
```

<a id="sym-1717261"></a>

## boost::parser::detail::text::detail::no_index_within_parent_t::insert_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 236 · function

```
void boost::parser::detail::text::detail::no_index_within_parent_t::insert_ptr(std::unique_ptr<trie_node_t<no_index_within_parent_t,Key,Value,KeySize>> const & child)
```

AST · строки 236–241

```
241 Пустое тело функции.
```

<a id="sym-1717262"></a>

## boost::parser::detail::text::detail::no_index_within_parent_t::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 244 · function

```
void boost::parser::detail::text::detail::no_index_within_parent_t::erase(Iter it,Iter end)
```

AST · строки 244–245

```
245 Пустое тело функции.
```

<a id="sym-1717263"></a>

## boost::parser::detail::text::detail::char_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 254 · function

```
Char * boost::parser::detail::text::detail::char_range::begin() const
```

AST · строки 254–254

```
254 Возвращает first_
```

<a id="sym-1717264"></a>

## boost::parser::detail::text::detail::char_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 255 · function

```
Char * boost::parser::detail::text::detail::char_range::end() const
```

AST · строки 255–255

```
255 Возвращает last_
```

<a id="sym-1717265"></a>

## boost::parser::detail::text::trie_element::trie_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 266 · function

```
boost::parser::detail::text::trie_element::trie_element()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1717266"></a>

## boost::parser::detail::text::trie_element::trie_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 267 · function

```
boost::parser::detail::text::trie_element::trie_element(Key k,Value v)
```

AST · строки 267–267

```
267 Инициализирует — : key(k), value(v)
267 Пустое тело функции.
```

<a id="sym-1717267"></a>

## boost::parser::detail::text::trie_element::trie_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 270 · function

```
boost::parser::detail::text::trie_element::trie_element(trie_element<KeyT,ValueT> const & rhs)
```

AST · строки 270–272

```
270 Инициализирует — : key(rhs.key), value(rhs.value)
272 Пустое тело функции.
```

<a id="sym-1717268"></a>

## boost::parser::detail::text::trie_element::trie_element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 275 · function

```
boost::parser::detail::text::trie_element::trie_element(trie_element<KeyT,ValueT> && rhs)
```

AST · строки 275–277

```
275 Инициализирует — : key(std::move(rhs.key)), value(std::move(rhs.value))
277 Пустое тело функции.
```

<a id="sym-1717269"></a>

## boost::parser::detail::text::trie_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 280 · function

```
trie_element & boost::parser::detail::text::trie_element::operator =(trie_element<KeyT,ValueT> const & rhs)
```

Границы Ctags · строки 280–285

```
282 Записывает в key значение rhs.key
283 Записывает в value значение rhs.value
284 Возвращает *this
```

<a id="sym-1717270"></a>

## boost::parser::detail::text::trie_element::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 288 · function

```
trie_element & boost::parser::detail::text::trie_element::operator =(trie_element<KeyT,ValueT> && rhs)
```

Границы Ctags · строки 288–293

```
290 Записывает в key значение std::move(rhs.key)
291 Записывает в value значение std::move(rhs.value)
292 Возвращает *this
```

<a id="sym-1717271"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 299 · function

```
bool boost::parser::detail::text::operator ==(trie_element const & lhs,trie_element const & rhs)
```

AST · строки 299–302

```
301 Возвращает lhs.key == rhs.key && lhs.value == rhs.value
```

<a id="sym-1717272"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 304 · function

```
bool boost::parser::detail::text::operator !=(trie_element const & lhs,trie_element const & rhs)
```

AST · строки 304–307

```
306 Возвращает !(lhs == rhs)
```

<a id="sym-1717273"></a>

## boost::parser::detail::text::trie_match_result::trie_match_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 314 · function

```
boost::parser::detail::text::trie_match_result::trie_match_result()
```

AST · строки 314–315

```
314 Инициализирует — : node(nullptr), size(0), match(false), leaf(false)
315 Пустое тело функции.
```

<a id="sym-1717274"></a>

## boost::parser::detail::text::trie_match_result::trie_match_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 316 · function

```
boost::parser::detail::text::trie_match_result::trie_match_result(void const * n,std::ptrdiff_t s,bool m,bool l)
```

AST · строки 316–321

```
316 Инициализирует — : node(n), size(s), match(m), leaf(l)
321 Пустое тело функции.
```

<a id="sym-1717275"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 340 · function

```
bool boost::parser::detail::text::operator ==(trie_match_result const & lhs,trie_match_result const & rhs)
```

AST · строки 340–344

```
342 Возвращает lhs.node == rhs.node && lhs.size == rhs.size && lhs.match == rhs.match && lhs.leaf == rhs.leaf
```

<a id="sym-1717276"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 346 · function

```
bool boost::parser::detail::text::operator !=(trie_match_result const & lhs,trie_match_result const & rhs)
```

AST · строки 346–349

```
348 Возвращает !(lhs == rhs)
```

<a id="sym-1717277"></a>

## boost::parser::detail::text::trie::trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 397 · function

```
boost::parser::detail::text::trie::trie()
```

AST · строки 397–397

```
397 Инициализирует — : size_(0)
397 Пустое тело функции.
```

<a id="sym-1717278"></a>

## boost::parser::detail::text::trie::trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 399 · function

```
boost::parser::detail::text::trie::trie(Compare const & comp)
```

AST · строки 399–399

```
399 Инициализирует — : size_(0), comp_(comp)
399 Пустое тело функции.
```

<a id="sym-1717279"></a>

## boost::parser::detail::text::trie::trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 402 · function

```
boost::parser::detail::text::trie::trie(Iter first,Sentinel last,Compare const & comp=Compare ())
```

AST · строки 402–406

```
402 Инициализирует — : size_(0), comp_(comp)
405 Вызывает insert(first, last)
```

<a id="sym-1717280"></a>

## boost::parser::detail::text::trie::trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 408 · function

```
boost::parser::detail::text::trie::trie(Range r,Compare const & comp=Compare ())
```

AST · строки 408–412

```
408 Инициализирует — : size_(0), comp_(comp)
411 Вызывает insert(detail::begin(r), detail::end(r))
```

<a id="sym-1717281"></a>

## boost::parser::detail::text::trie::trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 413 · function

```
boost::parser::detail::text::trie::trie(std::initializer_list<trie_element<key_type,value_type>> il)
```

AST · строки 413–417

```
413 Инициализирует — : size_(0)
416 Вызывает insert(il)
```

<a id="sym-1717282"></a>

## boost::parser::detail::text::trie::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 420 · function

```
trie & boost::parser::detail::text::trie::operator =(std::initializer_list<trie_element<key_type,value_type>> il)
```

AST · строки 420–427

```
422 Вызывает clear()
423 Перебор — for (auto const & x : il)
424   Вызывает insert(x)
426 Возвращает *this
```

<a id="sym-1717283"></a>

## boost::parser::detail::text::trie::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 429 · function

```
bool boost::parser::detail::text::trie::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 429–429

```
429 Возвращает size_ == 0
```

<a id="sym-1717284"></a>

## boost::parser::detail::text::trie::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 430 · function

```
size_type boost::parser::detail::text::trie::size() const
```

AST · строки 430–430

```
430 Возвращает size_
```

<a id="sym-1717285"></a>

## boost::parser::detail::text::trie::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 458 · function

```
bool boost::parser::detail::text::trie::contains(KeyRange const & key) const
```

AST · строки 458–464

```
460 Объявляет — auto first = detail::begin(key);
461 Объявляет — auto const last = detail::end(key);
462 Объявляет — auto match = longest_match_impl<false>(first, last);
463 Возвращает first == last && match.match
```

<a id="sym-1717286"></a>

## boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 467 · function

```
boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS(bool,contains,const)
```

AST · строки 467–476

```
475 Возвращает longest_match_impl<false>(first, last)
```

<a id="sym-1717287"></a>

## boost::parser::detail::text::trie::longest_subsequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 481 · function

```
match_result boost::parser::detail::text::trie::longest_subsequence(KeyRange const & key) const
```

AST · строки 481–484

```
483 Возвращает longest_subsequence(detail::begin(key), detail::end(key))
```

<a id="sym-1717288"></a>

## boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 487 · function

```
boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS(match_result,longest_subsequence,const)
```

Границы Ctags · строки 487–496

```
495 Возвращает longest_match_impl<true>(first, last)
```

<a id="sym-1717289"></a>

## boost::parser::detail::text::trie::longest_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 501 · function

```
match_result boost::parser::detail::text::trie::longest_match(KeyRange const & key) const
```

AST · строки 501–504

```
503 Возвращает longest_match(detail::begin(key), detail::end(key))
```

<a id="sym-1717290"></a>

## boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 507 · function

```
boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS(match_result,longest_match,const)
```

Границы Ctags · строки 507–517

```
514 Объявляет — auto e_ptr = &e;
515 Возвращает extend_subsequence_impl<false>( match_result{prev}, e_ptr, e_ptr + 1)
```

<a id="sym-1717291"></a>

## boost::parser::detail::text::trie::extend_subsequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 522 · function

```
match_result boost::parser::detail::text::trie::extend_subsequence(match_result prev,KeyIter first,Sentinel last) const
```

AST · строки 522–527

```
525 Возвращает extend_subsequence_impl<false>( match_result{prev}, first, last)
```

<a id="sym-1717292"></a>

## boost::parser::detail::text::trie::extend_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 533 · function

```
match_result boost::parser::detail::text::trie::extend_match(match_result prev,KeyElementT e) const
```

AST · строки 533–538

```
535 Вызывает BOOST_PARSER_DEBUG_ASSERT(prev.match)
536 Объявляет — auto e_ptr = &e;
537 Возвращает extend_subsequence_impl<true>(prev, e_ptr, e_ptr + 1)
```

<a id="sym-1717293"></a>

## boost::parser::detail::text::trie::extend_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 545 · function

```
match_result boost::parser::detail::text::trie::extend_match(match_result prev,KeyIter first,Sentinel last) const
```

AST · строки 545–549

```
547 Вызывает BOOST_PARSER_DEBUG_ASSERT(prev.match)
548 Возвращает extend_subsequence_impl<true>(prev, first, last)
```

<a id="sym-1717294"></a>

## boost::parser::detail::text::trie::copy_next_key_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 555 · function

```
OutIter boost::parser::detail::text::trie::copy_next_key_elements(match_result prev,OutIter out) const
```

AST · строки 555–559

```
557 Объявляет — auto node = to_node_ptr(prev.node);
558 Возвращает node->copy_next_key_elements(out)
```

<a id="sym-1717295"></a>

## boost::parser::detail::text::trie::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 564 · function

```
optional_ref<value_type const> boost::parser::detail::text::trie::operator [](KeyRange const & key) const
```

AST · строки 564–572

```
566 Объявляет — auto first = detail::begin(key);
567 Объявляет — auto const last = detail::end(key);
568 Объявляет — auto match = longest_match_impl<false>(first, last);
569 Если (first != last || !match.match)
570   Возвращает {}
571 Возвращает *to_node_ptr(match.node)->value()
```

<a id="sym-1717296"></a>

## boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 575 · function

```
boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD_QUALS(optional_ref<value_type const>,operator[],const)
```

Границы Ctags · строки 575–586

```
583 Если (!match.match)
584   Возвращает {}
585 Возвращает *to_node_ptr(match.node)->value()
```

<a id="sym-1717297"></a>

## boost::parser::detail::text::trie::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 588 · function

```
void boost::parser::detail::text::trie::clear()
```

AST · строки 588–592

```
590 Записывает в header_ значение node_t()
591 Записывает в size_ значение 0
```

<a id="sym-1717298"></a>

## boost::parser::detail::text::trie::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 597 · function

```
optional_ref<value_type> boost::parser::detail::text::trie::operator [](KeyRange const & key)
```

AST · строки 597–605

```
599 Объявляет — auto first = detail::begin(key);
600 Объявляет — auto const last = detail::end(key);
601 Объявляет — auto match = longest_match_impl<false>(first, last);
602 Если (first != last || !match.match)
603   Возвращает {}
604 Возвращает *const_cast<node_t *>(to_node_ptr(match.node))->value()
```

<a id="sym-1717299"></a>

## boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 608 · function

```
boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD(optional_ref<value_type>,operator[])
```

Границы Ctags · строки 608–618

```
615 Если (!match.match)
616   Возвращает {}
617 Возвращает *const_cast<node_t *>(to_node_ptr(match.node))->value()
```

<a id="sym-1717300"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 624 · function

```
bool boost::parser::detail::text::trie::insert(KeyIter first,Sentinel last,Value value)
```

AST · строки 624–641

```
626 Если (empty())
627   Объявляет — std::unique_ptr<node_t> new_node(new node_t(&header_));
628   Вызывает header_.insert(std::move(new_node))
631 Объявляет — auto match = longest_match_impl<false>(first, last);
632 Если (first == last && match.match)
633   Возвращает false
635 Объявляет — auto node = create_children( const_cast<node_t *>(to_node_ptr(match.node)), first, last);
637 Записывает в node->value() значение std::move(value)
638 Операция — ++size_
640 Возвращает true
```

<a id="sym-1717301"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 646 · function

```
bool boost::parser::detail::text::trie::insert(KeyRange const & key,Value value)
```

AST · строки 646–650

```
648 Возвращает insert( detail::begin(key), detail::end(key), std::move(value))
```

<a id="sym-1717302"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 653 · function

```
bool boost::parser::detail::text::trie::insert(Char const (& chars)[N],Value value)
```

AST · строки 653–661

```
655 Операция — static_assert( std::is_same<Char, key_element_type>::value, "Only well-formed when Char is Key::value_type.");
658 Возвращает insert( detail::char_range<Char const>{chars, chars + N - 1}, std::move(value))
```

<a id="sym-1717303"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 666 · function

```
void boost::parser::detail::text::trie::insert(Iter first,Sentinel last)
```

AST · строки 666–671

```
668 Цикл — for (; first != last; ++first)
669   Вызывает insert(first->key, first->value)
```

<a id="sym-1717304"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 674 · function

```
bool boost::parser::detail::text::trie::insert(trie_element<key_type,value_type> const & e)
```

Возвращает результат insert с аргументами e.key, e.value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает insert(e.key, e.value)
```

<a id="sym-1717305"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 682 · function

```
bool boost::parser::detail::text::trie::insert(Range const & r)
```

AST · строки 682–685

```
684 Возвращает insert(detail::begin(r), detail::end(r))
```

<a id="sym-1717306"></a>

## boost::parser::detail::text::trie::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 689 · function

```
void boost::parser::detail::text::trie::insert(std::initializer_list<trie_element<key_type,value_type>> il)
```

AST · строки 689–694

```
691 Перебор — for (auto const & x : il)
692   Вызывает insert(x)
```

<a id="sym-1717307"></a>

## boost::parser::detail::text::trie::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 702 · function

```
void boost::parser::detail::text::trie::insert_or_assign(KeyIter first,Sentinel last,Value value)
```

AST · строки 702–711

```
704 Объявляет — auto it = first;
705 Объявляет — auto match = longest_match_impl<false>(it, last);
706 Если (it == last && match.match)
707   Записывает в const_cast<Value &>(*to_node_ptr(match.node)->value()) значение std::move(value)
710 Вызывает insert(first, last, std::move(value))
```

<a id="sym-1717308"></a>

## boost::parser::detail::text::trie::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 719 · function

```
void boost::parser::detail::text::trie::insert_or_assign(KeyRange const & key,Value value)
```

AST · строки 719–723

```
721 Вызывает insert_or_assign( detail::begin(key), detail::end(key), std::move(value))
```

<a id="sym-1717309"></a>

## boost::parser::detail::text::trie::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 728 · function

```
bool boost::parser::detail::text::trie::erase(KeyRange const & key)
```

AST · строки 728–736

```
730 Объявляет — auto first = detail::begin(key);
731 Объявляет — auto const last = detail::end(key);
732 Объявляет — auto match = longest_match_impl<false>(first, last);
733 Если (first != last || !match.match)
734   Возвращает false
735 Возвращает erase(match)
```

<a id="sym-1717310"></a>

## boost::parser::detail::text::trie::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 740 · function

```
bool boost::parser::detail::text::trie::erase(match_result match)
```

AST · строки 740–766

```
742 Объявляет — auto node = const_cast<node_t *>(to_node_ptr(match.node));
743 Если (node == &header_)
744   Возвращает false
746 Операция — --size_
748 Если (!node->empty())
751   Записывает в node->value() значение std::optional<Value>()
752   Возвращает true
757 Объявляет — auto parent = const_cast<node_t *>(node->parent());
758 Вызывает parent->erase(node)
759 Цикл с условием — while (parent->parent() && parent->empty() && !parent->value())
760   Записывает в node значение parent
761   Записывает в parent значение const_cast<node_t *>(node->parent())
762   Вызывает parent->erase(node)
765 Возвращает true
```

<a id="sym-1717311"></a>

## boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 769 · function

```
boost::parser::detail::text::trie::BOOST_TRIE_C_STR_OVERLOAD(bool,erase)
```

Границы Ctags · строки 769–777

```
774 Вызывает header_.swap(other.header_)
775 Вызывает std::swap(size_, other.size_)
776 Вызывает std::swap(comp_, other.comp_)
```

<a id="sym-1717312"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 779 · function

```
bool boost::parser::detail::text::operator ==(trie const & lhs,trie const & rhs)
```

AST · строки 779–784

```
781 Если (lhs.size_ != rhs.size_)
782   Возвращает false
783 Возвращает lhs.header_ == rhs.header_
```

<a id="sym-1717313"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 785 · function

```
bool boost::parser::detail::text::operator !=(trie const & lhs,trie const & rhs)
```

AST · строки 785–788

```
787 Возвращает !(lhs == rhs)
```

<a id="sym-1717314"></a>

## boost::parser::detail::text::trie::const_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 793 · function

```
trie const * boost::parser::detail::text::trie::const_this()
```

AST · строки 793–793

```
793 Возвращает const_cast<trie const *>(this)
```

<a id="sym-1717315"></a>

## boost::parser::detail::text::trie::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 794 · function

```
node_t const * boost::parser::detail::text::trie::to_node_ptr(void const * ptr)
```

AST · строки 794–797

```
796 Возвращает static_cast<node_t const *>(ptr)
```

<a id="sym-1717316"></a>

## boost::parser::detail::text::trie::longest_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 801 · function

```
match_result boost::parser::detail::text::trie::longest_match_impl(KeyIter & first,Sentinel last) const
```

AST · строки 801–805

```
803 Возвращает extend_subsequence_impl<StopAtMatch>( match_result{&header_, 0, false, true}, first, last)
```

<a id="sym-1717317"></a>

## boost::parser::detail::text::trie::extend_subsequence_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 808 · function

```
match_result boost::parser::detail::text::trie::extend_subsequence_impl(match_result prev,KeyIter & first,Sentinel last) const
```

AST · строки 808–845

```
811 Если (to_node_ptr(prev.node) == &header_)
812   Если (header_.empty())
813     Возвращает prev
814   Записывает в prev.node значение header_.child(0)
817 Если (first == last)
818   Записывает в prev.match значение !!to_node_ptr(prev.node)->value()
819   Записывает в prev.leaf значение to_node_ptr(prev.node)->empty()
820   Возвращает prev
823 Объявляет — node_t const * node = to_node_ptr(prev.node);
824 Объявляет — size_type size = prev.size;
825 Объявляет — node_t const * last_match_node = nullptr;
826 Объявляет — size_type last_match_size = 0;
827 Цикл с условием — while (first != last)
828   Объявляет — auto const it = node->find(*first, comp_);
829   Если (it == node->end())
830     Выходит из ближайшего цикла или switch — break;
831   Операция — ++first
832   Операция — ++size
833   Записывает в node значение it->get()
834   Если (StopAtMatch && !!node->value())
835     Записывает в last_match_node значение node
836     Записывает в last_match_size значение size
839 Если (StopAtMatch && last_match_node)
840   Записывает в node значение last_match_node
841   Записывает в size значение last_match_size
844 Возвращает match_result{node, size, !!node->value(), node->empty()}
```

<a id="sym-1717318"></a>

## boost::parser::detail::text::trie::create_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 848 · function

```
node_t * boost::parser::detail::text::trie::create_children(node_t * node,KeyIter first,Sentinel last)
```

AST · строки 848–857

```
850 Объявляет — auto retval = node;
851 Цикл — for (; first != last; ++first)
852   Объявляет — std::unique_ptr<node_t> new_node(new node_t(retval));
853   Записывает в retval значение retval->insert(*first, comp_, std::move(new_node))->get()
856 Возвращает retval
```

<a id="sym-1717319"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 884 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t()
```

AST · строки 884–884

```
884 Инициализирует — : parent_(nullptr)
884 Пустое тело функции.
```

<a id="sym-1717320"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 885 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t(trie_node_t * parent)
```

AST · строки 885–885

```
885 Инициализирует — : parent_(parent)
885 Пустое тело функции.
```

<a id="sym-1717321"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 886 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t(trie_node_t const & other)
```

AST · строки 886–898

```
886 Инициализирует — : children_(other.children_.size()), value_(other.value_), parent_(other.parent_), index_within_parent_(other.index_within_parent_)
892 Цикл — for (int i = 0, end = (int)children_.size(); i < end; ++i)
893   Если (other.children_[i])
894     Вызывает children_[i].reset( new trie_node_t(*other.children_[i]))
```

<a id="sym-1717322"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 899 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t(trie_node_t && other)
```

AST · строки 899–902

```
899 Инициализирует — : parent_(nullptr)
901 Вызывает swap(other)
```

<a id="sym-1717323"></a>

## boost::parser::detail::text::detail::trie_node_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 903 · function

```
trie_node_t & boost::parser::detail::text::detail::trie_node_t::operator =(trie_node_t const & rhs)
```

Границы Ctags · строки 903–912

```
905 Вызывает BOOST_PARSER_DEBUG_ASSERT( parent_ == nullptr && "Assignment of trie_node_ts are defined only for the " "header node.")
909 Объявляет — trie_node_t temp(rhs);
910 Вызывает temp.swap(*this)
911 Возвращает *this
```

<a id="sym-1717324"></a>

## boost::parser::detail::text::detail::trie_node_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 913 · function

```
trie_node_t & boost::parser::detail::text::detail::trie_node_t::operator =(trie_node_t && rhs)
```

Границы Ctags · строки 913–922

```
915 Вызывает BOOST_PARSER_DEBUG_ASSERT( parent_ == nullptr && "Move assignments of trie_node_ts are defined only for the " "header node.")
919 Объявляет — trie_node_t temp(std::move(rhs));
920 Вызывает temp.swap(*this)
921 Возвращает *this
```

<a id="sym-1717325"></a>

## boost::parser::detail::text::detail::trie_node_t::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 924 · function

```
auto boost::parser::detail::text::detail::trie_node_t::max_size() const
```

AST · строки 924–924

```
924 Возвращает KeySize
```

<a id="sym-1717326"></a>

## boost::parser::detail::text::detail::trie_node_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 926 · function

```
std::optional<Value> const & boost::parser::detail::text::detail::trie_node_t::value() const
```

Границы Ctags · строки 926–926

```
926 Возвращает value_
```

<a id="sym-1717327"></a>

## boost::parser::detail::text::detail::trie_node_t::child_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 928 · function

```
Value & boost::parser::detail::text::detail::trie_node_t::child_value(std::size_t i) const
```

Границы Ctags · строки 928–931

```
930 Возвращает *children_[i]->value_
```

<a id="sym-1717328"></a>

## boost::parser::detail::text::detail::trie_node_t::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 933 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::parent() const
```

AST · строки 933–933

```
933 Возвращает parent_
```

<a id="sym-1717329"></a>

## boost::parser::detail::text::detail::trie_node_t::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 935 · function

```
bool boost::parser::detail::text::detail::trie_node_t::empty() const
```

AST · строки 935–935

```
935 Возвращает children_.size() == 0
```

<a id="sym-1717330"></a>

## boost::parser::detail::text::detail::trie_node_t::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 937 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::end() const
```

Возвращает результат children_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–937

```
937 Возвращает children_.end()
```

<a id="sym-1717331"></a>

## boost::parser::detail::text::detail::trie_node_t::index_within_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 939 · function

```
std::size_t boost::parser::detail::text::detail::trie_node_t::index_within_parent() const
```

Возвращает результат index_within_parent_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 939–942

```
941 Возвращает index_within_parent_.value()
```

<a id="sym-1717332"></a>

## boost::parser::detail::text::detail::trie_node_t::before_child_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 944 · function

```
bool boost::parser::detail::text::detail::trie_node_t::before_child_subtree(key_element const & e) const
```

AST · строки 944–947

```
946 Возвращает e < key_element(0)
```

<a id="sym-1717333"></a>

## boost::parser::detail::text::detail::trie_node_t::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 951 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::lower_bound(key_element const & e,Compare const &) const
```

AST · строки 951–954

```
953 Возвращает children_.empty() ? children_.end() : children_.begin() + e
```

<a id="sym-1717334"></a>

## boost::parser::detail::text::detail::trie_node_t::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 957 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::find(key_element const & e,Compare const & comp) const
```

AST · строки 957–963

```
959 Объявляет — auto const it = lower_bound(e, comp);
960 Если (children_.empty() || !*it)
961   Возвращает children_.end()
962 Возвращает it
```

<a id="sym-1717335"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 967 · function

```
trie_node_t const * boost::parser::detail::text::detail::trie_node_t::child(key_element const & e,Compare const &) const
```

AST · строки 967–970

```
969 Возвращает children_[e].get()
```

<a id="sym-1717336"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 971 · function

```
trie_node_t const * boost::parser::detail::text::detail::trie_node_t::child(std::size_t i) const
```

AST · строки 971–974

```
973 Возвращает children_[i].get()
```

<a id="sym-1717337"></a>

## boost::parser::detail::text::detail::trie_node_t::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 976 · function

```
key_element const & boost::parser::detail::text::detail::trie_node_t::key(std::size_t i) const
```

Границы Ctags · строки 976–980

```
978 Вызывает BOOST_PARSER_DEBUG_ASSERT(key_element(i) == i)
979 Возвращает key_element(i)
```

<a id="sym-1717338"></a>

## boost::parser::detail::text::detail::trie_node_t::copy_next_key_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 983 · function

```
OutIter boost::parser::detail::text::detail::trie_node_t::copy_next_key_elements(OutIter out) const
```

AST · строки 983–994

```
985 Цикл — for (key_element i = 0, end = (key_element)children_.size(); i < end; ++i)
988   Если (children_[i])
989     Записывает в *out значение i
990     Операция — ++out
993 Возвращает out
```

<a id="sym-1717339"></a>

## boost::parser::detail::text::detail::trie_node_t::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 996 · function

```
void boost::parser::detail::text::detail::trie_node_t::swap(trie_node_t & other)
```

AST · строки 996–1013

```
998 Вызывает BOOST_PARSER_DEBUG_ASSERT( parent_ == nullptr && "Swaps of trie_node_ts are defined only for the header " "node.")
1002 Вызывает children_.swap(other.children_)
1003 Вызывает value_.swap(other.value_)
1004 Перебор — for (auto const & node : children_)
1005   Если (node)
1006     Записывает в node->parent_ значение this
1008 Перебор — for (auto const & node : other.children_)
1009   Если (node)
1010     Записывает в node->parent_ значение &other
1012 Вызывает std::swap(index_within_parent_, other.index_within_parent_)
```

<a id="sym-1717340"></a>

## boost::parser::detail::text::detail::trie_node_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1015 · function

```
std::optional<Value> & boost::parser::detail::text::detail::trie_node_t::value()
```

Границы Ctags · строки 1015–1015

```
1015 Возвращает value_
```

<a id="sym-1717341"></a>

## boost::parser::detail::text::detail::trie_node_t::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1018 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::insert(key_element const & e,Compare const & comp,std::unique_ptr<trie_node_t> && child)
```

AST · строки 1018–1030

```
1023 Если (children_.empty())
1024   Вызывает children_.resize(max_size())
1025 Объявляет — auto child_it = children_.begin() + e;
1026 Вызывает index_within_parent_.insert_at( child, e, child_it, children_.end())
1028 Записывает в children_[e] значение std::move(child)
1029 Возвращает child_it
```

<a id="sym-1717342"></a>

## boost::parser::detail::text::detail::trie_node_t::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1031 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::insert(std::unique_ptr<trie_node_t> && child)
```

AST · строки 1031–1037

```
1033 Если (children_.empty())
1034   Вызывает children_.resize(max_size())
1035 Вызывает index_within_parent_.insert_ptr(child)
1036 Возвращает children_.insert(children_.begin(), std::move(child))
```

<a id="sym-1717343"></a>

## boost::parser::detail::text::detail::trie_node_t::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1038 · function

```
void boost::parser::detail::text::detail::trie_node_t::erase(std::size_t i)
```

AST · строки 1038–1043

```
1040 Объявляет — auto it = children_.begin() + i;
1041 Вызывает it->reset(nullptr)
1042 Вызывает index_within_parent_.erase(it, children_.end())
```

<a id="sym-1717344"></a>

## boost::parser::detail::text::detail::trie_node_t::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1044 · function

```
void boost::parser::detail::text::detail::trie_node_t::erase(trie_node_t const * child)
```

AST · строки 1044–1054

```
1046 Объявляет — auto const it = std::find_if( children_.begin(), children_.end(), [child](std::unique_ptr<trie_node_t> const & ptr) { return child == ptr.get(); });
1052 Вызывает BOOST_PARSER_DEBUG_ASSERT(it != children_.end())
1053 Вызывает erase(it - children_.begin())
```

<a id="sym-1717345"></a>

## boost::parser::detail::text::detail::trie_node_t::erase::__anonc1adf6060102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1049 · function

```
boost::parser::detail::text::detail::trie_node_t::erase::__anonc1adf6060102(std::unique_ptr<trie_node_t> const & ptr)
```

Лямбда AST · строки 1049–1051

```
1049 Захват лямбды — [child]
1050 Возвращает child == ptr.get()
```

<a id="sym-1717346"></a>

## boost::parser::detail::text::detail::trie_node_t::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1058 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::lower_bound(key_element const & e,Compare const &)
```

AST · строки 1058–1061

```
1060 Возвращает children_.begin() + e
```

<a id="sym-1717347"></a>

## boost::parser::detail::text::detail::trie_node_t::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1063 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::find(key_element const & e,Compare const & comp)
```

AST · строки 1063–1071

```
1065 Если (children_.empty())
1066   Возвращает children_.end()
1067 Объявляет — auto const it = lower_bound(e, comp);
1068 Если (!*it)
1069   Возвращает children_.end()
1070 Возвращает it
```

<a id="sym-1717348"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1074 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::child(key_element const & e,Compare const &)
```

AST · строки 1074–1077

```
1076 Возвращает children_[e].get()
```

<a id="sym-1717349"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1078 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::child(std::size_t i)
```

AST · строки 1078–1081

```
1080 Возвращает children_[i].get()
```

<a id="sym-1717350"></a>

## boost::parser::detail::text::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1084 · function

```
bool boost::parser::detail::text::detail::operator ==(trie_node_t const & lhs,trie_node_t const & rhs)
```

AST · строки 1084–1100

```
1086 Если (lhs.value_ != rhs.value_)
1087   Возвращает false
1088 Возвращает std::equal( lhs.children_.begin(), lhs.children_.end(), rhs.children_.begin(), rhs.children_.end(), [](auto const & l_ptr, auto const & r_ptr) { if (!l_ptr && !r_ptr) return true; if (!l_ptr || !r_ptr) return false; return *l_ptr == *r_ptr; })
```

<a id="sym-1717351"></a>

## boost::parser::detail::text::detail::trie_node_t::operator ==::__anonc1adf6060202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1093 · function

```
boost::parser::detail::text::detail::trie_node_t::operator ==::__anonc1adf6060202(auto const & l_ptr, auto const & r_ptr)
```

Лямбда AST · строки 1093–1099

```
1093 Захват лямбды — []
1094 Если (!l_ptr && !r_ptr)
1095   Возвращает true
1096 Если (!l_ptr || !r_ptr)
1097   Возвращает false
1098 Возвращает *l_ptr == *r_ptr
```

<a id="sym-1717352"></a>

## boost::parser::detail::text::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1102 · function

```
bool boost::parser::detail::text::detail::operator !=(trie_node_t const & lhs,trie_node_t const & rhs)
```

AST · строки 1102–1105

```
1104 Возвращает !(lhs == rhs)
```

<a id="sym-1717353"></a>

## boost::parser::detail::text::detail::trie_node_t::const_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1108 · function

```
trie_node_t const * boost::parser::detail::text::detail::trie_node_t::const_this()
```

AST · строки 1108–1111

```
1110 Возвращает const_cast<trie_node_t const *>(this)
```

<a id="sym-1717354"></a>

## boost::parser::detail::text::detail::trie_node_t::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1112 · function

```
key_element const & boost::parser::detail::text::detail::trie_node_t::key(const_iterator it) const
```

Границы Ctags · строки 1112–1115

```
1114 Возвращает key_element(it - children_.begin())
```

<a id="sym-1717355"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1135 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t()
```

AST · строки 1135–1135

```
1135 Инициализирует — : parent_(nullptr)
1135 Пустое тело функции.
```

<a id="sym-1717356"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1136 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t(trie_node_t * parent)
```

AST · строки 1136–1136

```
1136 Инициализирует — : parent_(parent)
1136 Пустое тело функции.
```

<a id="sym-1717357"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1137 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t(trie_node_t const & other)
```

AST · строки 1137–1149

```
1137 Инициализирует — : keys_(other.keys_), value_(other.value_), parent_(other.parent_), index_within_parent_(other.index_within_parent_)
1143 Вызывает children_.reserve(other.children_.size())
1144 Перебор — for (auto const & node : other.children_)
1145   Объявляет — std::unique_ptr<trie_node_t> new_node( new trie_node_t(*node));
1147   Вызывает children_.push_back(std::move(new_node))
```

<a id="sym-1717358"></a>

## boost::parser::detail::text::detail::trie_node_t::trie_node_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1150 · function

```
boost::parser::detail::text::detail::trie_node_t::trie_node_t(trie_node_t && other)
```

AST · строки 1150–1153

```
1150 Инициализирует — : parent_(nullptr)
1152 Вызывает swap(other)
```

<a id="sym-1717359"></a>

## boost::parser::detail::text::detail::trie_node_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1154 · function

```
trie_node_t & boost::parser::detail::text::detail::trie_node_t::operator =(trie_node_t const & rhs)
```

Границы Ctags · строки 1154–1163

```
1156 Вызывает BOOST_PARSER_DEBUG_ASSERT( parent_ == nullptr && "Assignment of trie_node_ts are defined only for the " "header node.")
1160 Объявляет — trie_node_t temp(rhs);
1161 Вызывает temp.swap(*this)
1162 Возвращает *this
```

<a id="sym-1717360"></a>

## boost::parser::detail::text::detail::trie_node_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1164 · function

```
trie_node_t & boost::parser::detail::text::detail::trie_node_t::operator =(trie_node_t && rhs)
```

Границы Ctags · строки 1164–1173

```
1166 Вызывает BOOST_PARSER_DEBUG_ASSERT( parent_ == nullptr && "Move assignments of trie_node_ts are defined only for the " "header node.")
1170 Объявляет — trie_node_t temp(std::move(rhs));
1171 Вызывает temp.swap(*this)
1172 Возвращает *this
```

<a id="sym-1717361"></a>

## boost::parser::detail::text::detail::trie_node_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1175 · function

```
std::optional<Value> const & boost::parser::detail::text::detail::trie_node_t::value() const
```

Границы Ctags · строки 1175–1175

```
1175 Возвращает value_
```

<a id="sym-1717362"></a>

## boost::parser::detail::text::detail::trie_node_t::child_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1177 · function

```
Value & boost::parser::detail::text::detail::trie_node_t::child_value(std::size_t i) const
```

Границы Ctags · строки 1177–1180

```
1179 Возвращает *children_[i]->value_
```

<a id="sym-1717363"></a>

## boost::parser::detail::text::detail::trie_node_t::parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1182 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::parent() const
```

AST · строки 1182–1182

```
1182 Возвращает parent_
```

<a id="sym-1717364"></a>

## boost::parser::detail::text::detail::trie_node_t::min_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1183 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::min_child() const
```

AST · строки 1183–1186

```
1185 Возвращает children_.front().get()
```

<a id="sym-1717365"></a>

## boost::parser::detail::text::detail::trie_node_t::max_child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1187 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::max_child() const
```

AST · строки 1187–1190

```
1189 Возвращает children_.back().get()
```

<a id="sym-1717366"></a>

## boost::parser::detail::text::detail::trie_node_t::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1192 · function

```
bool boost::parser::detail::text::detail::trie_node_t::empty() const
```

AST · строки 1192–1192

```
1192 Возвращает children_.size() == 0
```

<a id="sym-1717367"></a>

## boost::parser::detail::text::detail::trie_node_t::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1193 · function

```
std::size_t boost::parser::detail::text::detail::trie_node_t::size() const
```

Возвращает результат children_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1193

```
1193 Возвращает children_.size()
```

<a id="sym-1717368"></a>

## boost::parser::detail::text::detail::trie_node_t::min_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1195 · function

```
bool boost::parser::detail::text::detail::trie_node_t::min_value() const
```

AST · строки 1195–1198

```
1197 Возвращает !!children_.front()->value_
```

<a id="sym-1717369"></a>

## boost::parser::detail::text::detail::trie_node_t::max_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1199 · function

```
bool boost::parser::detail::text::detail::trie_node_t::max_value() const
```

AST · строки 1199–1202

```
1201 Возвращает !!children_.back()->value_
```

<a id="sym-1717370"></a>

## boost::parser::detail::text::detail::trie_node_t::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1204 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::begin() const
```

Возвращает результат children_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1204–1204

```
1204 Возвращает children_.begin()
```

<a id="sym-1717371"></a>

## boost::parser::detail::text::detail::trie_node_t::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1205 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::end() const
```

Возвращает результат children_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1205–1205

```
1205 Возвращает children_.end()
```

<a id="sym-1717372"></a>

## boost::parser::detail::text::detail::trie_node_t::key_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1207 · function

```
key_iterator boost::parser::detail::text::detail::trie_node_t::key_begin() const
```

Возвращает результат keys_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1207–1207

```
1207 Возвращает keys_.begin()
```

<a id="sym-1717373"></a>

## boost::parser::detail::text::detail::trie_node_t::key_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1208 · function

```
key_iterator boost::parser::detail::text::detail::trie_node_t::key_end() const
```

Возвращает результат keys_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1208

```
1208 Возвращает keys_.end()
```

<a id="sym-1717374"></a>

## boost::parser::detail::text::detail::trie_node_t::index_within_parent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1210 · function

```
std::size_t boost::parser::detail::text::detail::trie_node_t::index_within_parent() const
```

Возвращает результат index_within_parent_.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1210–1213

```
1212 Возвращает index_within_parent_.value()
```

<a id="sym-1717375"></a>

## boost::parser::detail::text::detail::trie_node_t::before_child_subtree

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1215 · function

```
bool boost::parser::detail::text::detail::trie_node_t::before_child_subtree(key_element const & e) const
```

AST · строки 1215–1218

```
1217 Возвращает keys_.empty() || e < keys_.front()
```

<a id="sym-1717376"></a>

## boost::parser::detail::text::detail::trie_node_t::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1222 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::lower_bound(key_element const & e,Compare const & comp) const
```

AST · строки 1222–1227

```
1224 Объявляет — auto const it = std::lower_bound(keys_.begin(), keys_.end(), e, comp);
1226 Возвращает children_.begin() + (it - keys_.begin())
```

<a id="sym-1717377"></a>

## boost::parser::detail::text::detail::trie_node_t::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1230 · function

```
const_iterator boost::parser::detail::text::detail::trie_node_t::find(key_element const & e,Compare const & comp) const
```

AST · строки 1230–1237

```
1232 Объявляет — auto const it = lower_bound(e, comp);
1233 Объявляет — auto const end_ = end();
1234 Если (it != end_ && comp(e, key(it)))
1235   Возвращает end_
1236 Возвращает it
```

<a id="sym-1717378"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1241 · function

```
trie_node_t const * boost::parser::detail::text::detail::trie_node_t::child(key_element const & e,Compare const & comp) const
```

AST · строки 1241–1247

```
1243 Объявляет — auto const it = find(e, comp);
1244 Если (it == children_.end())
1245   Возвращает nullptr
1246 Возвращает it->get()
```

<a id="sym-1717379"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1248 · function

```
trie_node_t const * boost::parser::detail::text::detail::trie_node_t::child(std::size_t i) const
```

AST · строки 1248–1251

```
1250 Возвращает children_[i].get()
```

<a id="sym-1717380"></a>

## boost::parser::detail::text::detail::trie_node_t::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1253 · function

```
key_element const & boost::parser::detail::text::detail::trie_node_t::key(std::size_t i) const
```

Возвращает результат индексирования keys_ значением i. Проверка допустимости индекса внутри оператора [] зависит от типа keys_.

Границы Ctags · строки 1253–1256

```
1255 Возвращает keys_[i]
```

<a id="sym-1717381"></a>

## boost::parser::detail::text::detail::trie_node_t::copy_next_key_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1259 · function

```
OutIter boost::parser::detail::text::detail::trie_node_t::copy_next_key_elements(OutIter out) const
```

AST · строки 1259–1262

```
1261 Возвращает std::copy(key_begin(), key_end(), out)
```

<a id="sym-1717382"></a>

## boost::parser::detail::text::detail::trie_node_t::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1264 · function

```
void boost::parser::detail::text::detail::trie_node_t::swap(trie_node_t & other)
```

AST · строки 1264–1280

```
1266 Вызывает BOOST_PARSER_DEBUG_ASSERT( parent_ == nullptr && "Swaps of trie_node_ts are defined only for the header " "node.")
1270 Вызывает keys_.swap(other.keys_)
1271 Вызывает children_.swap(other.children_)
1272 Вызывает value_.swap(other.value_)
1273 Перебор — for (auto const & node : children_)
1274   Записывает в node->parent_ значение this
1276 Перебор — for (auto const & node : other.children_)
1277   Записывает в node->parent_ значение &other
1279 Вызывает std::swap(index_within_parent_, other.index_within_parent_)
```

<a id="sym-1717383"></a>

## boost::parser::detail::text::detail::trie_node_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1282 · function

```
std::optional<Value> & boost::parser::detail::text::detail::trie_node_t::value()
```

Границы Ctags · строки 1282–1282

```
1282 Возвращает value_
```

<a id="sym-1717384"></a>

## boost::parser::detail::text::detail::trie_node_t::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1284 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::begin()
```

Возвращает результат children_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1284–1284

```
1284 Возвращает children_.begin()
```

<a id="sym-1717385"></a>

## boost::parser::detail::text::detail::trie_node_t::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1285 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::end()
```

Возвращает результат children_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1285–1285

```
1285 Возвращает children_.end()
```

<a id="sym-1717386"></a>

## boost::parser::detail::text::detail::trie_node_t::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1288 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::insert(key_element const & e,Compare const & comp,std::unique_ptr<trie_node_t> && child)
```

AST · строки 1288–1301

```
1293 Вызывает BOOST_PARSER_DEBUG_ASSERT(child->empty())
1294 Объявляет — auto it = std::lower_bound(keys_.begin(), keys_.end(), e, comp);
1295 Записывает в it значение keys_.insert(it, e)
1296 Объявляет — auto const offset = it - keys_.begin();
1297 Объявляет — auto child_it = children_.begin() + offset;
1298 Вызывает index_within_parent_.insert_at( child, offset, child_it, children_.end())
1300 Возвращает children_.insert(child_it, std::move(child))
```

<a id="sym-1717387"></a>

## boost::parser::detail::text::detail::trie_node_t::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1302 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::insert(std::unique_ptr<trie_node_t> && child)
```

AST · строки 1302–1307

```
1304 Вызывает BOOST_PARSER_DEBUG_ASSERT(empty())
1305 Вызывает index_within_parent_.insert_ptr(child)
1306 Возвращает children_.insert(children_.begin(), std::move(child))
```

<a id="sym-1717388"></a>

## boost::parser::detail::text::detail::trie_node_t::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1308 · function

```
void boost::parser::detail::text::detail::trie_node_t::erase(std::size_t i)
```

AST · строки 1308–1315

```
1311 Если (!keys_.empty())
1312   Вызывает keys_.erase(keys_.begin() + i)
1313 Объявляет — auto it = children_.erase(children_.begin() + i);
1314 Вызывает index_within_parent_.erase(it, children_.end())
```

<a id="sym-1717389"></a>

## boost::parser::detail::text::detail::trie_node_t::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1316 · function

```
void boost::parser::detail::text::detail::trie_node_t::erase(trie_node_t const * child)
```

AST · строки 1316–1326

```
1318 Объявляет — auto const it = std::find_if( children_.begin(), children_.end(), [child](std::unique_ptr<trie_node_t> const & ptr) { return child == ptr.get(); });
1324 Вызывает BOOST_PARSER_DEBUG_ASSERT(it != children_.end())
1325 Вызывает erase(it - children_.begin())
```

<a id="sym-1717390"></a>

## boost::parser::detail::text::detail::trie_node_t::erase::__anonc1adf6060302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1321 · function

```
boost::parser::detail::text::detail::trie_node_t::erase::__anonc1adf6060302(std::unique_ptr<trie_node_t> const & ptr)
```

Лямбда AST · строки 1321–1323

```
1321 Захват лямбды — [child]
1322 Возвращает child == ptr.get()
```

<a id="sym-1717391"></a>

## boost::parser::detail::text::detail::trie_node_t::lower_bound

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1330 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::lower_bound(key_element const & e,Compare const & comp)
```

AST · строки 1330–1335

```
1332 Объявляет — auto const it = const_this()->lower_bound(e, comp);
1333 Возвращает children_.begin() + (it - const_iterator(children_.begin()))
```

<a id="sym-1717392"></a>

## boost::parser::detail::text::detail::trie_node_t::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1337 · function

```
iterator boost::parser::detail::text::detail::trie_node_t::find(key_element const & e,Compare const & comp)
```

AST · строки 1337–1342

```
1339 Объявляет — auto const it = const_this()->find(e, comp);
1340 Возвращает children_.begin() + (it - const_iterator(children_.begin()))
```

<a id="sym-1717393"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1346 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::child(key_element const & e,Compare const & comp)
```

AST · строки 1346–1349

```
1348 Возвращает const_cast<trie_node_t *>(const_this()->child(e, comp))
```

<a id="sym-1717394"></a>

## boost::parser::detail::text::detail::trie_node_t::child

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1350 · function

```
trie_node_t * boost::parser::detail::text::detail::trie_node_t::child(std::size_t i)
```

AST · строки 1350–1353

```
1352 Возвращает const_cast<trie_node_t *>(const_this()->child(i))
```

<a id="sym-1717395"></a>

## boost::parser::detail::text::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1356 · function

```
bool boost::parser::detail::text::detail::operator ==(trie_node_t const & lhs,trie_node_t const & rhs)
```

AST · строки 1356–1372

```
1358 Если (lhs.keys_ != rhs.keys_ || lhs.value_ != rhs.value_)
1359   Возвращает false
1360 Возвращает std::equal( lhs.children_.begin(), lhs.children_.end(), rhs.children_.begin(), rhs.children_.end(), [](auto const & l_ptr, auto const & r_ptr) { if (!l_ptr && !r_ptr) return true; if (!l_ptr || !r_ptr) return false; return *l_ptr == *r_ptr; })
```

<a id="sym-1717396"></a>

## boost::parser::detail::text::detail::trie_node_t::operator ==::__anonc1adf6060402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1365 · function

```
boost::parser::detail::text::detail::trie_node_t::operator ==::__anonc1adf6060402(auto const & l_ptr, auto const & r_ptr)
```

Лямбда AST · строки 1365–1371

```
1365 Захват лямбды — []
1366 Если (!l_ptr && !r_ptr)
1367   Возвращает true
1368 Если (!l_ptr || !r_ptr)
1369   Возвращает false
1370 Возвращает *l_ptr == *r_ptr
```

<a id="sym-1717397"></a>

## boost::parser::detail::text::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1374 · function

```
bool boost::parser::detail::text::detail::operator !=(trie_node_t const & lhs,trie_node_t const & rhs)
```

AST · строки 1374–1377

```
1376 Возвращает !(lhs == rhs)
```

<a id="sym-1717398"></a>

## boost::parser::detail::text::detail::trie_node_t::const_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1380 · function

```
trie_node_t const * boost::parser::detail::text::detail::trie_node_t::const_this()
```

AST · строки 1380–1383

```
1382 Возвращает const_cast<trie_node_t const *>(this)
```

<a id="sym-1717399"></a>

## boost::parser::detail::text::detail::trie_node_t::key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie.hpp, строка 1384 · function

```
key_element const & boost::parser::detail::text::detail::trie_node_t::key(const_iterator it) const
```

Границы Ctags · строки 1384–1387

```
1386 Возвращает keys_[it - children_.begin()]
```

<a id="sym-1717400"></a>

## boost::parser::detail::text::less::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_fwd.hpp, строка 17 · function

```
bool boost::parser::detail::text::less::operator ()(T const & lhs,T const & rhs) const
```

AST · строки 17–20

```
19 Возвращает std::less<T>{}(lhs, rhs)
```

<a id="sym-1717401"></a>

## boost::parser::detail::text::trie_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 40 · function

```
iterator boost::parser::detail::text::trie_range::begin() const
```

AST · строки 40–40

```
40 Возвращает first
```

<a id="sym-1717402"></a>

## boost::parser::detail::text::trie_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 41 · function

```
iterator boost::parser::detail::text::trie_range::end() const
```

AST · строки 41–41

```
41 Возвращает last
```

<a id="sym-1717403"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 43 · function

```
bool boost::parser::detail::text::operator ==(trie_range const & lhs,trie_range const & rhs)
```

AST · строки 43–46

```
45 Возвращает lhs.first == rhs.first && lhs.last == rhs.last
```

<a id="sym-1717404"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 47 · function

```
bool boost::parser::detail::text::operator !=(trie_range const & lhs,trie_range const & rhs)
```

AST · строки 47–50

```
49 Возвращает !(lhs == rhs)
```

<a id="sym-1717405"></a>

## boost::parser::detail::text::const_trie_range::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 63 · function

```
const_iterator boost::parser::detail::text::const_trie_range::begin() const
```

AST · строки 63–63

```
63 Возвращает first
```

<a id="sym-1717406"></a>

## boost::parser::detail::text::const_trie_range::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 64 · function

```
const_iterator boost::parser::detail::text::const_trie_range::end() const
```

AST · строки 64–64

```
64 Возвращает last
```

<a id="sym-1717407"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 67 · function

```
bool boost::parser::detail::text::operator ==(const_trie_range const & lhs,const_trie_range const & rhs)
```

AST · строки 67–70

```
69 Возвращает lhs.first == rhs.first && lhs.last == rhs.last
```

<a id="sym-1717408"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 72 · function

```
bool boost::parser::detail::text::operator !=(const_trie_range const & lhs,const_trie_range const & rhs)
```

AST · строки 72–75

```
74 Возвращает !(lhs == rhs)
```

<a id="sym-1717409"></a>

## boost::parser::detail::text::trie_insert_result::trie_insert_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 84 · function

```
boost::parser::detail::text::trie_insert_result::trie_insert_result()
```

AST · строки 84–84

```
84 Инициализирует — : iter(), inserted(false)
84 Пустое тело функции.
```

<a id="sym-1717410"></a>

## boost::parser::detail::text::trie_insert_result::trie_insert_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 85 · function

```
boost::parser::detail::text::trie_insert_result::trie_insert_result(iterator it,bool ins)
```

AST · строки 85–85

```
85 Инициализирует — : iter(it), inserted(ins)
85 Пустое тело функции.
```

<a id="sym-1717411"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 90 · function

```
bool boost::parser::detail::text::operator ==(trie_insert_result const & lhs,trie_insert_result const & rhs)
```

AST · строки 90–94

```
93 Возвращает lhs.iter == rhs.iter && lhs.inserted == rhs.inserted
```

<a id="sym-1717412"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 95 · function

```
bool boost::parser::detail::text::operator !=(trie_insert_result const & lhs,trie_insert_result const & rhs)
```

AST · строки 95–99

```
98 Возвращает !(lhs == rhs)
```

<a id="sym-1717413"></a>

## boost::parser::detail::text::detail::index_within_parent_t::index_within_parent_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 106 · function

```
boost::parser::detail::text::detail::index_within_parent_t::index_within_parent_t()
```

AST · строки 106–106

```
106 Инициализирует — : value_(-1)
106 Пустое тело функции.
```

<a id="sym-1717414"></a>

## boost::parser::detail::text::detail::index_within_parent_t::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 108 · function

```
std::size_t boost::parser::detail::text::detail::index_within_parent_t::value() const
```

AST · строки 108–108

```
108 Возвращает value_
```

<a id="sym-1717415"></a>

## boost::parser::detail::text::detail::index_within_parent_t::insert_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 115 · function

```
void boost::parser::detail::text::detail::index_within_parent_t::insert_at(std::unique_ptr<trie_node_t<index_within_parent_t,Key,Value,KeySize>> const & child,std::ptrdiff_t offset,Iter it,Iter end)
```

AST · строки 115–129

```
125 Записывает в child->index_within_parent_.value_ значение offset
126 Цикл — for (; it != end; ++it)
127   Операция — ++(*it)->index_within_parent_.value_
```

<a id="sym-1717416"></a>

## boost::parser::detail::text::detail::index_within_parent_t::insert_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 132 · function

```
void boost::parser::detail::text::detail::index_within_parent_t::insert_ptr(std::unique_ptr<trie_node_t<index_within_parent_t,Key,Value,KeySize>> const & child)
```

Выполняет присваивание child->index_within_parent_.value_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–139

```
138 Записывает в child->index_within_parent_.value_ значение 0
```

<a id="sym-1717417"></a>

## boost::parser::detail::text::detail::index_within_parent_t::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 142 · function

```
void boost::parser::detail::text::detail::index_within_parent_t::erase(Iter it,Iter end)
```

AST · строки 142–147

```
144 Цикл — for (; it != end; ++it)
145   Операция — --(*it)->index_within_parent_.value_
```

<a id="sym-1717418"></a>

## boost::parser::detail::text::detail::parent_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 163 · function

```
trie_iterator_state_t<Key,Value,KeySize> boost::parser::detail::text::detail::parent_state(trie_iterator_state_t<Key,Value,KeySize> state)
```

AST · строки 163–167

```
165 Возвращает {state.parent_->parent(), state.parent_->index_within_parent()}
```

<a id="sym-1717419"></a>

## boost::parser::detail::text::detail::reconstruct_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 170 · function

```
Key boost::parser::detail::text::detail::reconstruct_key(trie_iterator_state_t<Key,Value,KeySize> state)
```

AST · строки 170–179

```
172 Объявляет — Key retval;
173 Цикл с условием — while (state.parent_->parent())
174   Вызывает retval.insert(retval.end(), state.parent_->key(state.index_))
175   Записывает в state значение parent_state(state)
177 Вызывает std::reverse(retval.begin(), retval.end())
178 Возвращает retval
```

<a id="sym-1717420"></a>

## boost::parser::detail::text::detail::to_node

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 183 · function

```
trie_node_t<index_within_parent_t,Key,Value,KeySize> const * boost::parser::detail::text::detail::to_node(trie_iterator_state_t<Key,Value,KeySize> state)
```

AST · строки 183–188

```
185 Если (state.index_ < state.parent_->size())
186   Возвращает state.parent_->child(state.index_)
187 Возвращает nullptr
```

<a id="sym-1717421"></a>

## boost::parser::detail::text::trie_map::trie_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 240 · function

```
boost::parser::detail::text::trie_map::trie_map()
```

AST · строки 240–240

```
240 Инициализирует — : size_(0)
240 Пустое тело функции.
```

<a id="sym-1717422"></a>

## boost::parser::detail::text::trie_map::trie_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 242 · function

```
boost::parser::detail::text::trie_map::trie_map(Compare const & comp)
```

AST · строки 242–242

```
242 Инициализирует — : size_(0), comp_(comp)
242 Пустое тело функции.
```

<a id="sym-1717423"></a>

## boost::parser::detail::text::trie_map::trie_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 245 · function

```
boost::parser::detail::text::trie_map::trie_map(Iter first,Sentinel last,Compare const & comp=Compare ())
```

AST · строки 245–250

```
245 Инициализирует — : size_(0), comp_(comp)
249 Вызывает insert(first, last)
```

<a id="sym-1717424"></a>

## boost::parser::detail::text::trie_map::trie_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 252 · function

```
boost::parser::detail::text::trie_map::trie_map(Range r,Compare const & comp=Compare ())
```

AST · строки 252–257

```
252 Инициализирует — : size_(0), comp_(comp)
256 Вызывает insert(detail::begin(r), detail::end(r))
```

<a id="sym-1717425"></a>

## boost::parser::detail::text::trie_map::trie_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 259 · function

```
boost::parser::detail::text::trie_map::trie_map(parser::detail::text::trie<Key,Value,Compare,KeySize> const & trie)
```

AST · строки 259–266

```
261 Инициализирует — : size_(0)
264 Объявляет — Key key;
265 Вызывает from_trie_impl(trie.header_, key)
```

<a id="sym-1717426"></a>

## boost::parser::detail::text::trie_map::trie_map

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 267 · function

```
boost::parser::detail::text::trie_map::trie_map(std::initializer_list<value_type> il)
```

AST · строки 267–270

```
267 Инициализирует — : size_(0)
269 Вызывает insert(il)
```

<a id="sym-1717427"></a>

## boost::parser::detail::text::trie_map::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 272 · function

```
trie_map & boost::parser::detail::text::trie_map::operator =(std::initializer_list<value_type> il)
```

Границы Ctags · строки 272–279

```
274 Вызывает clear()
275 Перебор — for (auto const & x : il)
276   Вызывает insert(x)
278 Возвращает *this
```

<a id="sym-1717428"></a>

## boost::parser::detail::text::trie_map::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 281 · function

```
bool boost::parser::detail::text::trie_map::empty() const
```

Результат определяет оператор == для левого операнда size_ и правого операнда 0.

AST · строки 281–281

```
281 Возвращает size_ == 0
```

<a id="sym-1717429"></a>

## boost::parser::detail::text::trie_map::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 282 · function

```
size_type boost::parser::detail::text::trie_map::size() const
```

AST · строки 282–282

```
282 Возвращает size_
```

<a id="sym-1717430"></a>

## boost::parser::detail::text::trie_map::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 283 · function

```
size_type boost::parser::detail::text::trie_map::max_size() const
```

AST · строки 283–283

```
283 Возвращает PTRDIFF_MAX
```

<a id="sym-1717431"></a>

## boost::parser::detail::text::trie_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 285 · function

```
const_iterator boost::parser::detail::text::trie_map::begin() const
```

AST · строки 285–294

```
287 Объявляет — iter_state_t state{&header_, 0};
288 Если (size_)
289   Цикл с условием — while (!state.parent_->min_value())
290     Записывает в state.parent_ значение state.parent_->min_child()
293 Возвращает const_iterator(state)
```

<a id="sym-1717432"></a>

## boost::parser::detail::text::trie_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 295 · function

```
const_iterator boost::parser::detail::text::trie_map::end() const
```

AST · строки 295–308

```
297 Объявляет — iter_state_t state{&header_, 0};
298 Если (size_)
299   Объявляет — node_t const * node = nullptr;
300   Цикл с условием — while ((node = to_node(state)))
301     Записывает в state.parent_ значение node
302     Записывает в state.index_ значение state.parent_->size() - 1
304   Записывает в state.parent_ значение state.parent_->parent()
305   Записывает в state.index_ значение state.parent_->size()
307 Возвращает const_iterator(state)
```

<a id="sym-1717433"></a>

## boost::parser::detail::text::trie_map::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 309 · function

```
const_iterator boost::parser::detail::text::trie_map::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–309

```
309 Возвращает begin()
```

<a id="sym-1717434"></a>

## boost::parser::detail::text::trie_map::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 310 · function

```
const_iterator boost::parser::detail::text::trie_map::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–310

```
310 Возвращает end()
```

<a id="sym-1717435"></a>

## boost::parser::detail::text::trie_map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 312 · function

```
const_reverse_iterator boost::parser::detail::text::trie_map::rbegin() const
```

AST · строки 312–315

```
314 Возвращает const_reverse_iterator{end()}
```

<a id="sym-1717436"></a>

## boost::parser::detail::text::trie_map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 316 · function

```
const_reverse_iterator boost::parser::detail::text::trie_map::rend() const
```

AST · строки 316–319

```
318 Возвращает const_reverse_iterator{begin()}
```

<a id="sym-1717437"></a>

## boost::parser::detail::text::trie_map::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 320 · function

```
const_reverse_iterator boost::parser::detail::text::trie_map::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–320

```
320 Возвращает rbegin()
```

<a id="sym-1717438"></a>

## boost::parser::detail::text::trie_map::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 321 · function

```
const_reverse_iterator boost::parser::detail::text::trie_map::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 321–321

```
321 Возвращает rend()
```

<a id="sym-1717439"></a>

## boost::parser::detail::text::trie_map::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 349 · function

```
bool boost::parser::detail::text::trie_map::contains(KeyRange const & key) const
```

AST · строки 349–352

```
351 Возвращает find(key) != end()
```

<a id="sym-1717440"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 355 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(bool,contains,const)
```

Границы Ctags · строки 355–373

```
364 Объявляет — auto first = detail::begin(key);
365 Объявляет — auto const last = detail::end(key);
366 Объявляет — auto match = longest_match_impl(first, last);
367 Если (first == last && match.match)
368   Возвращает const_iterator(iter_state_t{ to_node_ptr(match.node)->parent(), to_node_ptr(match.node)->index_within_parent()})
372 Возвращает this->end()
```

<a id="sym-1717441"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 376 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(const_iterator,find,const)
```

Границы Ctags · строки 376–386

```
385 Возвращает bound_impl<true>(key)
```

<a id="sym-1717442"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 389 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(const_iterator,lower_bound,const)
```

Границы Ctags · строки 389–399

```
398 Возвращает bound_impl<false>(key)
```

<a id="sym-1717443"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 402 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(const_iterator,upper_bound,const)
```

Границы Ctags · строки 402–410

```
409 Возвращает {lower_bound(key), upper_bound(key)}
```

<a id="sym-1717444"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 413 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(const_range,equal_range,const)
```

Возвращает результат longest_match_impl с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 413–423

```
422 Возвращает longest_match_impl(first, last)
```

<a id="sym-1717445"></a>

## boost::parser::detail::text::trie_map::longest_subsequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 428 · function

```
match_result boost::parser::detail::text::trie_map::longest_subsequence(KeyRange const & key) const
```

AST · строки 428–431

```
430 Возвращает longest_subsequence(detail::begin(key), detail::end(key))
```

<a id="sym-1717446"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 434 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(match_result,longest_subsequence,const)
```

Границы Ctags · строки 434–445

```
443 Объявляет — auto const retval = longest_match_impl(first, last);
444 Возвращает back_up_to_match(retval)
```

<a id="sym-1717447"></a>

## boost::parser::detail::text::trie_map::longest_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 450 · function

```
match_result boost::parser::detail::text::trie_map::longest_match(KeyRange const & key) const
```

AST · строки 450–453

```
452 Возвращает longest_match(detail::begin(key), detail::end(key))
```

<a id="sym-1717448"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 456 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(match_result,longest_match,const)
```

Границы Ctags · строки 456–465

```
463 Объявляет — auto e_ptr = &e;
464 Возвращает extend_subsequence_impl(prev, e_ptr, e_ptr + 1)
```

<a id="sym-1717449"></a>

## boost::parser::detail::text::trie_map::extend_subsequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 470 · function

```
match_result boost::parser::detail::text::trie_map::extend_subsequence(match_result prev,KeyIter first,Sentinel last) const
```

Возвращает результат extend_subsequence_impl с аргументами prev, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–474

```
473 Возвращает extend_subsequence_impl(prev, first, last)
```

<a id="sym-1717450"></a>

## boost::parser::detail::text::trie_map::extend_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 480 · function

```
match_result boost::parser::detail::text::trie_map::extend_match(match_result prev,KeyElementT e) const
```

AST · строки 480–486

```
482 Вызывает BOOST_PARSER_ASSERT(prev.match)
483 Объявляет — auto e_ptr = &e;
484 Объявляет — auto const retval = extend_subsequence_impl(prev, e_ptr, e_ptr + 1);
485 Возвращает back_up_to_match(retval)
```

<a id="sym-1717451"></a>

## boost::parser::detail::text::trie_map::extend_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 493 · function

```
match_result boost::parser::detail::text::trie_map::extend_match(match_result prev,KeyIter first,Sentinel last) const
```

AST · строки 493–498

```
495 Вызывает BOOST_PARSER_ASSERT(prev.match)
496 Объявляет — auto const retval = extend_subsequence_impl(prev, first, last);
497 Возвращает back_up_to_match(retval)
```

<a id="sym-1717452"></a>

## boost::parser::detail::text::trie_map::copy_next_key_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 504 · function

```
OutIter boost::parser::detail::text::trie_map::copy_next_key_elements(match_result prev,OutIter out) const
```

AST · строки 504–508

```
506 Объявляет — auto node = to_node_ptr(prev.node);
507 Возвращает std::copy(node->key_begin(), node->key_end(), out)
```

<a id="sym-1717453"></a>

## boost::parser::detail::text::trie_map::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 513 · function

```
optional_ref<mapped_type const> boost::parser::detail::text::trie_map::operator [](KeyRange const & key) const
```

AST · строки 513–519

```
515 Объявляет — auto it = find(key);
516 Если (it == end())
517   Возвращает {}
518 Возвращает it->value
```

<a id="sym-1717454"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 522 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD_QUALS(optional_ref<mapped_type const>,operator[],const)
```

Границы Ctags · строки 522–533

```
530 Если (!match.match)
531   Возвращает {}
532 Возвращает *to_node_ptr(match.node)->value()
```

<a id="sym-1717455"></a>

## boost::parser::detail::text::trie_map::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 535 · function

```
iterator boost::parser::detail::text::trie_map::begin()
```

AST · строки 535–535

```
535 Возвращает iterator(const_this()->begin())
```

<a id="sym-1717456"></a>

## boost::parser::detail::text::trie_map::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 536 · function

```
iterator boost::parser::detail::text::trie_map::end()
```

AST · строки 536–536

```
536 Возвращает iterator(const_this()->end())
```

<a id="sym-1717457"></a>

## boost::parser::detail::text::trie_map::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 538 · function

```
reverse_iterator boost::parser::detail::text::trie_map::rbegin()
```

AST · строки 538–538

```
538 Возвращает reverse_iterator{end()}
```

<a id="sym-1717458"></a>

## boost::parser::detail::text::trie_map::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 539 · function

```
reverse_iterator boost::parser::detail::text::trie_map::rend()
```

AST · строки 539–539

```
539 Возвращает reverse_iterator{begin()}
```

<a id="sym-1717459"></a>

## boost::parser::detail::text::trie_map::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 541 · function

```
void boost::parser::detail::text::trie_map::clear()
```

AST · строки 541–545

```
543 Записывает в header_ значение node_t()
544 Записывает в size_ значение 0
```

<a id="sym-1717460"></a>

## boost::parser::detail::text::trie_map::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 551 · function

```
iterator boost::parser::detail::text::trie_map::find(KeyRange const & key)
```

AST · строки 551–554

```
553 Возвращает iterator(const_this()->find(key))
```

<a id="sym-1717461"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 557 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD(iterator,find)
```

Границы Ctags · строки 557–567

```
566 Возвращает iterator(const_this()->lower_bound(key))
```

<a id="sym-1717462"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 570 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD(iterator,lower_bound)
```

Границы Ctags · строки 570–580

```
579 Возвращает iterator(const_this()->upper_bound(key))
```

<a id="sym-1717463"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 583 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD(iterator,upper_bound)
```

Границы Ctags · строки 583–591

```
590 Возвращает {lower_bound(key), upper_bound(key)}
```

<a id="sym-1717464"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 594 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD(range,equal_range)
```

Границы Ctags · строки 594–606

```
602 Объявляет — auto it = find(key);
603 Если (it == end())
604   Возвращает {}
605 Возвращает it->value
```

<a id="sym-1717465"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 609 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD(optional_ref<mapped_type>,operator[])
```

Границы Ctags · строки 609–620

```
617 Если (!match.match)
618   Возвращает {}
619 Возвращает *const_cast<node_t *>(to_node_ptr(match.node))->value()
```

<a id="sym-1717466"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 626 · function

```
insert_result boost::parser::detail::text::trie_map::insert(KeyIter first,Sentinel last,Value value)
```

AST · строки 626–645

```
628 Если (empty())
629   Объявляет — std::unique_ptr<node_t> new_node(new node_t(&header_));
630   Вызывает header_.insert(std::move(new_node))
633 Объявляет — auto match = longest_match_impl(first, last);
634 Если (first == last && match.match)
635   Возвращает {iterator(iter_state_t{ to_node_ptr(match.node)->parent(), to_node_ptr(match.node)->index_within_parent()}), false}
640 Объявляет — auto node = create_children( const_cast<node_t *>(to_node_ptr(match.node)), first, last);
642 Записывает в node->value() значение std::move(value)
643 Операция — ++size_
644 Возвращает {iterator(iter_state_t{node->parent(), 0}), true}
```

<a id="sym-1717467"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 651 · function

```
insert_result boost::parser::detail::text::trie_map::insert(KeyRange const & key,Value value)
```

AST · строки 651–654

```
653 Возвращает insert(detail::begin(key), detail::end(key), std::move(value))
```

<a id="sym-1717468"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 657 · function

```
insert_result boost::parser::detail::text::trie_map::insert(Char const (& chars)[N],Value value)
```

AST · строки 657–665

```
659 Операция — static_assert( std::is_same<Char, key_element_type>::value, "Only well-formed when Char is Key::value_type.");
662 Возвращает insert( detail::char_range<Char const>{chars, chars + N - 1}, std::move(value))
```

<a id="sym-1717469"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 670 · function

```
insert_result boost::parser::detail::text::trie_map::insert(value_type e)
```

AST · строки 670–674

```
672 Возвращает insert( detail::begin(e.key), detail::end(e.key), std::move(e.value))
```

<a id="sym-1717470"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 680 · function

```
void boost::parser::detail::text::trie_map::insert(Iter first,Sentinel last)
```

AST · строки 680–685

```
682 Цикл — for (; first != last; ++first)
683   Вызывает insert(first->key, first->value)
```

<a id="sym-1717471"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 691 · function

```
insert_result boost::parser::detail::text::trie_map::insert(Range const & r)
```

AST · строки 691–694

```
693 Возвращает insert(detail::begin(r), detail::end(r))
```

<a id="sym-1717472"></a>

## boost::parser::detail::text::trie_map::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 699 · function

```
void boost::parser::detail::text::trie_map::insert(std::initializer_list<value_type> il)
```

AST · строки 699–704

```
701 Перебор — for (auto const & x : il)
702   Вызывает insert(x)
```

<a id="sym-1717473"></a>

## boost::parser::detail::text::trie_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 713 · function

```
insert_result boost::parser::detail::text::trie_map::insert_or_assign(KeyIter first,Sentinel last,Value value)
```

AST · строки 713–727

```
715 Объявляет — auto it = first;
716 Объявляет — auto match = longest_match_impl(it, last);
717 Если (it == last && match.match)
718   Записывает в const_cast<Value &>(*to_node_ptr(match.node)->value()) значение std::move(value)
720   Возвращает insert_result{ iterator(iter_state_t{ to_node_ptr(match.node)->parent(), to_node_ptr(match.node)->index_within_parent()}), false}
726 Возвращает insert(first, last, std::move(value))
```

<a id="sym-1717474"></a>

## boost::parser::detail::text::trie_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 735 · function

```
insert_result boost::parser::detail::text::trie_map::insert_or_assign(KeyRange const & key,Value value)
```

AST · строки 735–739

```
737 Возвращает insert_or_assign( detail::begin(key), detail::end(key), std::move(value))
```

<a id="sym-1717475"></a>

## boost::parser::detail::text::trie_map::insert_or_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 742 · function

```
insert_result boost::parser::detail::text::trie_map::insert_or_assign(Char const (& chars)[N],Value value)
```

AST · строки 742–750

```
744 Операция — static_assert( std::is_same<Char, key_element_type>::value, "Only well-formed when Char is Key::value_type.");
747 Возвращает insert_or_assign( detail::char_range<Char const>{chars, chars + N - 1}, std::move(value))
```

<a id="sym-1717476"></a>

## boost::parser::detail::text::trie_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 756 · function

```
bool boost::parser::detail::text::trie_map::erase(KeyRange const & key)
```

AST · строки 756–763

```
758 Объявляет — auto it = find(key);
759 Если (it == end())
760   Возвращает false
761 Вызывает erase(it)
762 Возвращает true
```

<a id="sym-1717477"></a>

## boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 766 · function

```
boost::parser::detail::text::trie_map::BOOST_TRIE_MAP_C_STR_OVERLOAD(bool,erase)
```

Границы Ctags · строки 766–803

```
773 Объявляет — auto state = it.it_.state_;
775 Операция — --size_
777 Объявляет — auto node = const_cast<node_t *>(state.parent_->child(state.index_));
779 Если (!node->empty())
782   Операция — ++it
783   Записывает в node->value() значение std::optional<Value>()
784   Возвращает it
789 Вызывает const_cast<node_t *>(state.parent_)->erase(state.index_)
790 Цикл с условием — while (state.parent_->parent() && state.parent_->empty() && !state.parent_->value())
792   Записывает в state значение parent_state(state)
793   Вызывает const_cast<node_t *>(state.parent_)->erase(state.index_)
796 Если (state.parent_->parent())
797   Записывает в state значение parent_state(state)
798 Объявляет — auto retval = iterator(state);
799 Если (!empty())
800   Операция — ++retval
802 Возвращает retval
```

<a id="sym-1717478"></a>

## boost::parser::detail::text::trie_map::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 808 · function

```
iterator boost::parser::detail::text::trie_map::erase(iterator first,iterator last)
```

AST · строки 808–819

```
810 Объявляет — auto retval = last;
811 Если (first == last)
812   Возвращает retval
813 Операция — --last
814 Цикл с условием — while (last != first)
815   Вызывает erase(last--)
817 Вызывает erase(last)
818 Возвращает retval
```

<a id="sym-1717479"></a>

## boost::parser::detail::text::trie_map::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 821 · function

```
void boost::parser::detail::text::trie_map::swap(trie_map & other)
```

AST · строки 821–826

```
823 Вызывает header_.swap(other.header_)
824 Вызывает std::swap(size_, other.size_)
825 Вызывает std::swap(comp_, other.comp_)
```

<a id="sym-1717480"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 828 · function

```
bool boost::parser::detail::text::operator ==(trie_map const & lhs,trie_map const & rhs)
```

AST · строки 828–832

```
830 Возвращает lhs.size() == rhs.size() && std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-1717481"></a>

## boost::parser::detail::text::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 833 · function

```
bool boost::parser::detail::text::operator !=(trie_map const & lhs,trie_map const & rhs)
```

AST · строки 833–836

```
835 Возвращает !(lhs == rhs)
```

<a id="sym-1717482"></a>

## boost::parser::detail::text::trie_map::const_this

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 841 · function

```
trie_map const * boost::parser::detail::text::trie_map::const_this()
```

AST · строки 841–844

```
843 Возвращает const_cast<trie_map const *>(this)
```

<a id="sym-1717483"></a>

## boost::parser::detail::text::trie_map::to_node_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 845 · function

```
node_t const * boost::parser::detail::text::trie_map::to_node_ptr(void const * ptr)
```

AST · строки 845–848

```
847 Возвращает static_cast<node_t const *>(ptr)
```

<a id="sym-1717484"></a>

## boost::parser::detail::text::trie_map::from_trie_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 851 · function

```
void boost::parser::detail::text::trie_map::from_trie_impl(detail::trie_node_t<detail::no_index_within_parent_t,Key,Value,KeySize> const & node,Key & key,bool root=true)
```

AST · строки 851–876

```
862 Если (!!node.value())
863   Вызывает insert(key, *node.value())
866 Объявляет — std::vector<key_element_type> next_elements;
867 Вызывает node.copy_next_key_elements(std::back_inserter(next_elements))
868 Перебор — for (auto const & e : next_elements)
869   Объявляет — auto const * n = node.child(e, comp_);
870   Если (!root)
871     Вызывает key.insert(key.end(), e)
872   Вызывает from_trie_impl(*n, key, false)
873   Если (!root)
874     Вызывает key.erase(std::prev(key.end()))
```

<a id="sym-1717485"></a>

## boost::parser::detail::text::trie_map::longest_match_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 879 · function

```
match_result boost::parser::detail::text::trie_map::longest_match_impl(KeyIter & first,Sentinel last) const
```

Возвращает результат extend_subsequence_impl с аргументами  match_result{&header_, 0, false, true}, first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 879–883

```
881 Возвращает extend_subsequence_impl( match_result{&header_, 0, false, true}, first, last)
```

<a id="sym-1717486"></a>

## boost::parser::detail::text::trie_map::extend_subsequence_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 886 · function

```
match_result boost::parser::detail::text::trie_map::extend_subsequence_impl(match_result prev,KeyIter & first,Sentinel last) const
```

AST · строки 886–913

```
889 Если (to_node_ptr(prev.node) == &header_)
890   Если (header_.empty())
891     Возвращает prev
892   Записывает в prev.node значение header_.child(0)
895 Если (first == last)
896   Записывает в prev.match значение !!to_node_ptr(prev.node)->value()
897   Записывает в prev.leaf значение to_node_ptr(prev.node)->empty()
898   Возвращает prev
901 Объявляет — node_t const * node = to_node_ptr(prev.node);
902 Объявляет — size_type size = prev.size;
903 Цикл с условием — while (first != last)
904   Объявляет — auto const it = node->find(*first, comp_);
905   Если (it == node->end())
906     Выходит из ближайшего цикла или switch — break;
907   Операция — ++first
908   Операция — ++size
909   Записывает в node значение it->get()
912 Возвращает match_result{node, size, !!node->value(), node->empty()}
```

<a id="sym-1717487"></a>

## boost::parser::detail::text::trie_map::back_up_to_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 915 · function

```
match_result boost::parser::detail::text::trie_map::back_up_to_match(match_result retval)
```

AST · строки 915–925

```
917 Объявляет — auto node = to_node_ptr(retval.node);
918 Цикл с условием — while (node->parent() && !node->value())
919   Записывает в retval.node значение node = node->parent()
920   Операция — --retval.size
922 Если (!!node->value())
923   Записывает в retval.match значение true
924 Возвращает retval
```

<a id="sym-1717488"></a>

## boost::parser::detail::text::trie_map::create_children

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 928 · function

```
node_t * boost::parser::detail::text::trie_map::create_children(node_t * node,KeyIter first,Sentinel last)
```

AST · строки 928–937

```
930 Объявляет — auto retval = node;
931 Цикл — for (; first != last; ++first)
932   Объявляет — std::unique_ptr<node_t> new_node(new node_t(retval));
933   Записывает в retval значение retval->insert(*first, comp_, std::move(new_node))->get()
936 Возвращает retval
```

<a id="sym-1717489"></a>

## boost::parser::detail::text::trie_map::bound_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 940 · function

```
const_iterator boost::parser::detail::text::trie_map::bound_impl(KeyRange const & key) const
```

AST · строки 940–982

```
942 Объявляет — auto first = detail::begin(key);
943 Объявляет — auto const last = detail::end(key);
944 Объявляет — auto match = longest_match_impl(first, last);
945 Если (first == last && match.match)
946   Объявляет — auto retval = const_iterator(iter_state_t{ to_node_ptr(match.node)->parent(), to_node_ptr(match.node)->index_within_parent()});
949   Если (!LowerBound)
950     Операция — ++retval
951   Возвращает retval
954 Объявляет — auto node = to_node_ptr(match.node);
955 Если (node->before_child_subtree(*first))
960   Возвращает ++const_iterator( iter_state_t{node->parent(), node->index_within_parent()})
964 Объявляет — auto const it = node->lower_bound(*first, comp_);
965 Если (it == node->end())
967   Тело цикла — do
968     Записывает в node значение to_node_ptr(node->max_child())
967   Условие продолжения — (!node->value())
970   Возвращает ++const_iterator( iter_state_t{node->parent(), node->parent()->size() - 1})
975 Объявляет — std::size_t parent_index = it - node->begin();
976 Записывает в node значение to_node_ptr(it->get())
977 Цикл с условием — while (!node->value())
978   Записывает в node значение to_node_ptr(node->min_child())
979   Записывает в parent_index значение 0
981 Возвращает const_iterator(iter_state_t{node->parent(), parent_index})
```

<a id="sym-1717490"></a>

## boost::parser::detail::text::const_trie_map_iterator::const_trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1011 · function

```
boost::parser::detail::text::const_trie_map_iterator::const_trie_map_iterator()
```

AST · строки 1011–1011

```
1011 Инициализирует — : state_{nullptr, 0}
1011 Пустое тело функции.
```

<a id="sym-1717491"></a>

## boost::parser::detail::text::const_trie_map_iterator::const_trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1013 · function

```
boost::parser::detail::text::const_trie_map_iterator::const_trie_map_iterator(trie_match_result match_result)
```

AST · строки 1013–1023

```
1015 Вызывает BOOST_PARSER_ASSERT(match_result.node)
1016 Вызывает BOOST_PARSER_ASSERT(match_result.match)
1017 Объявляет — auto node = static_cast<detail::trie_node_t< detail::index_within_parent_t, Key, Value> const *>(match_result.node);
1021 Записывает в state_.parent_ значение node->parent()
1022 Записывает в state_.index_ значение node->index_within_parent()
```

<a id="sym-1717492"></a>

## boost::parser::detail::text::const_trie_map_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1025 · function

```
ref_type boost::parser::detail::text::const_trie_map_iterator::operator *() const
```

AST · строки 1025–1029

```
1027 Возвращает ref_type{detail::reconstruct_key(state_), state_.parent_->child_value(state_.index_)}
```

<a id="sym-1717493"></a>

## boost::parser::detail::text::const_trie_map_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1030 · function

```
ptr_type boost::parser::detail::text::const_trie_map_iterator::operator ->() const
```

AST · строки 1030–1035

```
1032 Объявляет — ref_type && deref_result = **this;
1033 Возвращает ptr_type( ref_type{std::move(deref_result.key), deref_result.value})
```

<a id="sym-1717494"></a>

## boost::parser::detail::text::const_trie_map_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1037 · function

```
const_trie_map_iterator & boost::parser::detail::text::const_trie_map_iterator::operator ++()
```

Границы Ctags · строки 1037–1073

```
1039 Объявляет — auto node = to_node(state_);
1040 Если (node && !node->empty())
1041   Записывает в state_.parent_ значение node
1042   Записывает в state_.index_ значение 0
1043 Иначе
1045   Операция — ++state_.index_
1046   Объявляет — auto const first_state = state_;
1047   Цикл с условием — while (state_.parent_->parent() && state_.parent_->parent()->parent() && state_.parent_->size() <= state_.index_)
1050     Записывает в state_ значение parent_state(state_)
1051     Операция — ++state_.index_
1057   Если ((!state_.parent_->parent() || !state_.parent_->parent()->parent()) && state_.parent_->size() <= state_.index_)
1060     Записывает в state_ значение first_state
1061     Возвращает *this
1065 Записывает в node значение state_.parent_->child(state_.index_)
1066 Цикл с условием — while (!node->value())
1067   Объявляет — auto i = 0u;
1068   Записывает в node значение node->child(i)
1069   Записывает в state_ значение state_t{node->parent(), i}
1072 Возвращает *this
```

<a id="sym-1717495"></a>

## boost::parser::detail::text::const_trie_map_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1074 · function

```
const_trie_map_iterator & boost::parser::detail::text::const_trie_map_iterator::operator --()
```

Границы Ctags · строки 1074–1102

```
1077 Если (state_.index_ == state_.parent_->size())
1078   Операция — --state_.index_
1079   Возвращает *this
1084 Цикл с условием — while (state_.parent_->parent() && state_.index_ == 0)
1085   Записывает в state_ значение parent_state(state_)
1086   Если (state_.parent_->child(state_.index_)->value())
1087     Возвращает *this
1092 Если (state_.index_)
1093   Операция — --state_.index_
1094 Объявляет — auto node = state_.parent_->child(state_.index_);
1095 Цикл с условием — while (!node->empty())
1096   Объявляет — auto i = node->size() - 1;
1097   Записывает в node значение node->child(i)
1098   Записывает в state_ значение state_t{node->parent(), i}
1101 Возвращает *this
```

<a id="sym-1717496"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1104 · function

```
bool boost::parser::detail::text::operator ==(const_trie_map_iterator lhs,const_trie_map_iterator rhs)
```

AST · строки 1104–1109

```
1107 Возвращает lhs.state_.parent_ == rhs.state_.parent_ && lhs.state_.index_ == rhs.state_.index_
```

<a id="sym-1717497"></a>

## boost::parser::detail::text::const_trie_map_iterator::const_trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1122 · function

```
boost::parser::detail::text::const_trie_map_iterator::const_trie_map_iterator(state_t state)
```

AST · строки 1122–1122

```
1122 Инициализирует — : state_(state)
1122 Пустое тело функции.
```

<a id="sym-1717498"></a>

## boost::parser::detail::text::trie_map_iterator::trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1149 · function

```
boost::parser::detail::text::trie_map_iterator::trie_map_iterator()
```

AST · строки 1149–1149

```
1149 Пустое тело функции.
```

<a id="sym-1717499"></a>

## boost::parser::detail::text::trie_map_iterator::trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1151 · function

```
boost::parser::detail::text::trie_map_iterator::trie_map_iterator(trie_match_result match_result)
```

AST · строки 1151–1153

```
1151 Инициализирует — : trie_map_iterator(const_trie_map_iterator<Key, Value>(match_result))
1153 Пустое тело функции.
```

<a id="sym-1717500"></a>

## boost::parser::detail::text::trie_map_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1155 · function

```
ref_type boost::parser::detail::text::trie_map_iterator::operator *() const
```

AST · строки 1155–1159

```
1157 Возвращает ref_type{detail::reconstruct_key(it_.state_), it_.state_.parent_->child_value(it_.state_.index_)}
```

<a id="sym-1717501"></a>

## boost::parser::detail::text::trie_map_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1161 · function

```
ptr_type boost::parser::detail::text::trie_map_iterator::operator ->() const
```

AST · строки 1161–1166

```
1163 Объявляет — ref_type && deref_result = **this;
1164 Возвращает ptr_type( ref_type{std::move(deref_result.key), deref_result.value})
```

<a id="sym-1717502"></a>

## boost::parser::detail::text::trie_map_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1168 · function

```
trie_map_iterator & boost::parser::detail::text::trie_map_iterator::operator ++()
```

Границы Ctags · строки 1168–1172

```
1170 Операция — ++it_
1171 Возвращает *this
```

<a id="sym-1717503"></a>

## boost::parser::detail::text::trie_map_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1173 · function

```
trie_map_iterator & boost::parser::detail::text::trie_map_iterator::operator --()
```

Границы Ctags · строки 1173–1177

```
1175 Операция — --it_
1176 Возвращает *this
```

<a id="sym-1717504"></a>

## boost::parser::detail::text::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1180 · function

```
bool boost::parser::detail::text::operator ==(trie_map_iterator lhs,trie_map_iterator rhs)
```

Результат определяет оператор == для левого операнда lhs.it_ и правого операнда rhs.it_.

AST · строки 1180–1183

```
1182 Возвращает lhs.it_ == rhs.it_
```

<a id="sym-1717505"></a>

## boost::parser::detail::text::trie_map_iterator::trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1196 · function

```
boost::parser::detail::text::trie_map_iterator::trie_map_iterator(detail::trie_iterator_state_t<Key,Value> state)
```

AST · строки 1196–1199

```
1197 Инициализирует — : it_(state)
1199 Пустое тело функции.
```

<a id="sym-1717506"></a>

## boost::parser::detail::text::trie_map_iterator::trie_map_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/trie_map.hpp, строка 1200 · function

```
boost::parser::detail::text::trie_map_iterator::trie_map_iterator(const_trie_map_iterator<Key,Value> it)
```

AST · строки 1200–1202

```
1200 Инициализирует — : it_(it)
1202 Пустое тело функции.
```

<a id="sym-1717507"></a>

## boost::parser::detail::text::no_op_repacker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 20 · function

```
T boost::parser::detail::text::no_op_repacker::operator ()(T x) const
```

AST · строки 20–23

```
22 Возвращает x
```

<a id="sym-1717508"></a>

## boost::parser::detail::text::detail::repacker::repacker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 37 · prototype

```
boost::parser::detail::text::detail::repacker::repacker()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717509"></a>

## boost::parser::detail::text::detail::repacker::repacker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 41 · function

```
boost::parser::detail::text::detail::repacker::repacker(I first,S last,Then then)
```

Границы Ctags · строки 41–48

```
48 Пустое тело функции.
```

<a id="sym-1717510"></a>

## boost::parser::detail::text::detail::repacker::repacker

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 52 · function

```
boost::parser::detail::text::detail::repacker::repacker(S last,Then then)
```

Границы Ctags · строки 52–58

```
58 Пустое тело функции.
```

<a id="sym-1717511"></a>

## boost::parser::detail::text::detail::repacker::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 60 · function

```
auto boost::parser::detail::text::detail::repacker::operator ()(I it) const
```

AST · строки 60–67

```
62 Если (Bidi)
63   Возвращает then(RepackedIterator(*first, it, last))
64 Иначе
65   Возвращает then(RepackedIterator(it, last))
```

<a id="sym-1717512"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 76 · prototype

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl(I first,S last,Repack repack)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717517)

<a id="sym-1717513"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 85 · prototype

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl(utf_iterator<FromFormat,ToFormat,I,S,ErrorHandler> first,utf_iterator<FromFormat,ToFormat,I,S,ErrorHandler> last,Repack repack)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717518)

<a id="sym-1717514"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 97 · prototype

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl(utf_iterator<FromFormat,ToFormat,I,S,ErrorHandler> first,S last,Repack repack)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717519)

<a id="sym-1717515"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 104 · function

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel(I first,S last,Repack repack)
```

Возвращает результат detail::unpack_iterator_and_sentinel_impl с аргументами  first, last, repack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–108

```
106 Возвращает detail::unpack_iterator_and_sentinel_impl( first, last, repack)
```

<a id="sym-1717516"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_cpo::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 122 · function

```
requires std::forward_iterator<I> auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_cpo::operator ()(I first,S last,Repack repack=Repack ()) const
```

Возвращает результат unpack_iterator_and_sentinel с аргументами first, last, repack. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает unpack_iterator_and_sentinel(first, last, repack)
```

<a id="sym-1717517"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 153 · function

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl(I first,S last,Repack repack)
```

AST с фрагментами · строки 153–184

```
155 Операция — using value_type = detail::iter_value_t<I>;
156 Фрагмент с неоднозначным синтаксисом — if constexpr ( std::is_same_v<value_type, char> #if defined(__cpp_char8_t) || std::is_same_v<value_type, char8_t> #endif ) { return unpack_result<format::utf8, I, S, Repack>{ first, last, repack}; } else if constexpr ( #if defined(_MSC_VER) std::is_same_v<value_type, wchar_t> || #endif std::is_same_v<value_type, char16_t>) { return unpack_result<format::utf16, I, S, Repack>{ first, last, repack}; } else if constexpr ( #if !defined(_MSC_VER) std::is_same_v<value_type, wchar_t> || #endif std::is_same_v<value_type, char32_t>) { return unpack_result<format::utf32, I, S, Repack>{ first, last, repack}; } else { static_assert( std::is_same_v<Repack, no_such_type>, "Unpacked iterator is not a utf_iter!"); return 0; }
```

<a id="sym-1717518"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 200 · function

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl(utf_iterator<FromFormat,ToFormat,I,S,ErrorHandler> first,utf_iterator<FromFormat,ToFormat,I,S,ErrorHandler> last,Repack repack)
```

AST с фрагментами · строки 200–231

```
205 Операция — using iterator = utf_iterator<FromFormat, ToFormat, I, S, ErrorHandler>;
206 Фрагмент с неоднозначным синтаксисом — if constexpr ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS std::bidirectional_iterator<I> #else std::is_base_of_v< std::bidirectional_iterator_tag, typename std::iterator_traits<I>::iterator_category> #endif ) { return boost::parser::detail::text::unpack_iterator_and_sentinel( first.base(), last.base(), repacker< iterator, decltype(first.begin()), decltype(first.end()), Repack, true>(first.begin(), first.end(), repack)); } else { return boost::parser::detail::text::unpack_iterator_and_sentinel( first.base(), last.base(), repacker<iterator, int, decltype(first.end()), Repack, false>( first.end(), repack)); }
```

<a id="sym-1717519"></a>

## boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/unpack.hpp, строка 240 · function

```
auto boost::parser::detail::text::detail::unpack_iterator_and_sentinel_impl(utf_iterator<FromFormat,ToFormat,I,S,ErrorHandler> first,S last,Repack repack)
```

AST с фрагментами · строки 240–270

```
245 Операция — using iterator = utf_iterator<FromFormat, ToFormat, I, S, ErrorHandler>;
246 Фрагмент с неоднозначным синтаксисом — if constexpr ( #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS std::bidirectional_iterator<I> #else std::is_base_of_v< std::bidirectional_iterator_tag, typename std::iterator_traits<I>::iterator_category> #endif ) { return boost::parser::detail::text::unpack_iterator_and_sentinel( first.base(), last, repacker< iterator, decltype(first.begin()), decltype(first.end()), Repack, true>(first.begin(), first.end(), repack)); } else { return boost::parser::detail::text::unpack_iterator_and_sentinel( first.base(), last, repacker<iterator, int, S, Repack, false>(last, repack)); }
```

<a id="sym-1717520"></a>

## boost::parser::detail::text::detail::format_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/utf.hpp, строка 23 · function

```
format boost::parser::detail::text::detail::format_of()
```

AST с фрагментами · строки 23–42

```
25 Фрагмент с неоднозначным синтаксисом — if constexpr ( std::is_same_v<T, char> #if defined(__cpp_char8_t) || std::is_same_v<T, char8_t> #endif ) { return format::utf8; } else if ( std::is_same_v<T, char16_t> #ifdef _MSC_VER || std::is_same_v<T, wchar_t> #endif ) { return format::utf16; } else { return format::utf32; }
```

<a id="sym-1717521"></a>

## boost::parser::detail::basic_debugbuf::~basic_debugbuf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 18 · function

```
boost::parser::detail::basic_debugbuf::~basic_debugbuf()
```

Передаёт управление sync_impl без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает sync_impl()
```

<a id="sym-1717522"></a>

## boost::parser::detail::basic_debugbuf::sync_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 21 · function

```
int boost::parser::detail::basic_debugbuf::sync_impl()
```

AST · строки 21–26

```
23 Вызывает output_debug_string(this->str().c_str())
24 Вызывает this->str(std::basic_string<CharT>())
25 Возвращает 0
```

<a id="sym-1717523"></a>

## boost::parser::detail::basic_debugbuf::sync

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 28 · function

```
int boost::parser::detail::basic_debugbuf::sync()
```

Возвращает результат sync_impl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает sync_impl()
```

<a id="sym-1717524"></a>

## boost::parser::detail::basic_debugbuf::output_debug_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 30 · prototype

```
void boost::parser::detail::basic_debugbuf::output_debug_string(const CharT * text)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 23](symbols-1718.md#sym-1717522)

<a id="sym-1717525"></a>

## boost::parser::detail::basic_debugbuf::output_debug_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 34 · function

```
void boost::parser::detail::basic_debugbuf::output_debug_string(const char * text)
```

AST · строки 34–60

```
38 Объявляет — std::wstring dest;
39 Объявляет — int convert_result = MultiByteToWideChar( CP_UTF8, 0, text, static_cast<int>(std::strlen(text)), nullptr, 0);
41 Если (convert_result <= 0)
43   Вызывает ::OutputDebugStringA(text)
44 Иначе
45   Вызывает dest.resize(convert_result + 10)
46   Записывает в convert_result значение MultiByteToWideChar( CP_UTF8, 0, text, static_cast<int>(std::strlen(text)), dest.data(), static_cast<int>(dest.size()))
53   Если (convert_result <= 0)
55     Вызывает ::OutputDebugStringA(text)
56   Иначе
57     Вызывает ::OutputDebugStringW(dest.c_str())
```

<a id="sym-1717526"></a>

## boost::parser::detail::basic_debug_ostream::basic_debug_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 66 · function

```
boost::parser::detail::basic_debug_ostream::basic_debug_ostream()
```

AST · строки 66–69

```
66 Инициализирует — : std::basic_ostream<CharT, TraitsT>( new basic_debugbuf<CharT, TraitsT>())
69 Пустое тело функции.
```

<a id="sym-1717527"></a>

## boost::parser::detail::basic_debug_ostream::~basic_debug_ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/vs_output_stream.hpp, строка 70 · function

```
boost::parser::detail::basic_debug_ostream::~basic_debug_ostream()
```

AST · строки 70–70

```
70 Операция — delete this->rdbuf()
```

<a id="sym-1717528"></a>

## boost::parser::find_line_position

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 36 · function

```
line_position<Iter> boost::parser::find_line_position(Iter first,Iter it)
```

AST · строки 36–57

```
38 Объявляет — bool prev_cr = false;
39 Объявляет — auto retval = line_position<Iter>{first, 0, 0};
40 Цикл — for (Iter pos = first; pos != it; ++pos)
41   Объявляет — auto const c = *pos;
42   Объявляет — bool const found = (c & detail::eol_cp_mask) == c && std::find(detail::eol_cps.begin(), detail::eol_cps.end(), c) != detail::eol_cps.end();
46   Если (found)
47     Записывает в retval.line_start значение std::next(pos)
48     Записывает в retval.column_number значение 0
49   Иначе
50     Операция — ++retval.column_number
52   Если (found && (!prev_cr || c != 0x000a))
53     Операция — ++retval.line_number
54   Записывает в prev_cr значение c == 0x000d
56 Возвращает retval
```

<a id="sym-1717529"></a>

## boost::parser::find_line_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 62 · function

```
Iter boost::parser::find_line_end(Iter it,Sentinel last)
```

AST · строки 62–70

```
64 Возвращает parser::detail::text::find_if(it, last, [](auto c) { return (c & detail::eol_cp_mask) == c && std::find( detail::eol_cps.begin(), detail::eol_cps.end(), c) != detail::eol_cps.end(); })
```

<a id="sym-1717530"></a>

## boost::parser::find_line_end::__anonf36234ea0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 64 · function

```
boost::parser::find_line_end::__anonf36234ea0102(auto c)
```

Лямбда AST · строки 64–69

```
64 Захват лямбды — []
65 Возвращает (c & detail::eol_cp_mask) == c && std::find( detail::eol_cps.begin(), detail::eol_cps.end(), c) != detail::eol_cps.end()
```

<a id="sym-1717531"></a>

## boost::parser::write_formatted_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 73 · function

```
std::ostream & boost::parser::write_formatted_message(std::ostream & os,std::string_view filename,Iter first,Iter it,Sentinel last,std::string_view message,int64_t preferred_max_line_length,int64_t max_after_caret)
```

Границы Ctags · строки 73–114

```
83 Если (!filename.empty())
84   Операция — os << filename << ':'
85 Объявляет — auto const position = parser::find_line_position(first, it);
86 Операция — os << (position.line_number + 1) << ':' << position.column_number << ": " << message << " here"
88 Если (it == last)
89   Операция — os << " (end of input)"
90 Операция — os << ":\n"
92 Объявляет — std::string underlining(std::distance(position.line_start, it), ' ');
93 Вызывает detail::trace_input(os, position.line_start, it, false, 1u << 31)
94 Если (it == last)
95   Операция — os << '\n' << underlining << "^\n"
96   Вызывает os.rdbuf()->pubsync()
97   Возвращает os
100 Обновляет underlining операцией += с '^'
102 Объявляет — int64_t const limit = (std::max)( preferred_max_line_length, (int64_t)underlining.size() + max_after_caret);
106 Объявляет — int64_t i = (int64_t)underlining.size();
107 Объявляет — auto const line_end = parser::find_line_end(std::next(it), last);
108 Вызывает detail::trace_input(os, it, line_end, false, limit - i)
110 Операция — os << '\n' << underlining << '\n'
111 Вызывает os.rdbuf()->pubsync()
113 Возвращает os
```

<a id="sym-1717532"></a>

## boost::parser::write_formatted_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 118 · function

```
std::ostream & boost::parser::write_formatted_message(std::ostream & os,std::wstring_view filename,Iter first,Iter it,Sentinel last,std::string_view message,int64_t preferred_max_line_length,int64_t max_after_caret)
```

Границы Ctags · строки 118–139

```
128 Объявляет — auto const r = filename | parser::detail::text::as_utf8;
129 Объявляет — std::string s(r.begin(), r.end());
130 Возвращает parser::write_formatted_message( os, s, first, it, last, message, preferred_max_line_length, max_after_caret)
```

<a id="sym-1717533"></a>

## boost::parser::write_formatted_expectation_failure_error_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 143 · function

```
std::ostream & boost::parser::write_formatted_expectation_failure_error_message(std::ostream & os,std::string_view filename,Iter first,Sentinel last,parse_error<Iter> const & e,int64_t preferred_max_line_length,int64_t max_after_caret)
```

Границы Ctags · строки 143–163

```
152 Объявляет — std::string message = "error: Expected ";
153 Обновляет message операцией += с e.what()
154 Возвращает parser::write_formatted_message( os, filename, first, e.iter, last, message, preferred_max_line_length, max_after_caret)
```

<a id="sym-1717534"></a>

## boost::parser::write_formatted_expectation_failure_error_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 167 · function

```
std::ostream & boost::parser::write_formatted_expectation_failure_error_message(std::ostream & os,std::wstring_view filename,Iter first,Sentinel last,parse_error<Iter> const & e,int64_t preferred_max_line_length,int64_t max_after_caret)
```

Границы Ctags · строки 167–180

```
176 Объявляет — auto const r = filename | parser::detail::text::as_utf8;
177 Объявляет — std::string s(r.begin(), r.end());
178 Возвращает parser::write_formatted_expectation_failure_error_message( os, s, first, last, e, preferred_max_line_length, max_after_caret)
```

<a id="sym-1717535"></a>

## boost::parser::callback_error_handler::callback_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 191 · function

```
boost::parser::callback_error_handler::callback_error_handler()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1717536"></a>

## boost::parser::callback_error_handler::callback_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 192 · function

```
boost::parser::callback_error_handler::callback_error_handler(callback_type error,callback_type warning=callback_type ())
```

AST · строки 192–195

```
193 Инициализирует — : error_(error), warning_(warning)
195 Пустое тело функции.
```

<a id="sym-1717537"></a>

## boost::parser::callback_error_handler::callback_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 196 · function

```
boost::parser::callback_error_handler::callback_error_handler(std::string_view filename,callback_type error,callback_type warning=callback_type ())
```

AST · строки 196–201

```
199 Инициализирует — : error_(error), warning_(warning), filename_(filename)
201 Пустое тело функции.
```

<a id="sym-1717538"></a>

## boost::parser::callback_error_handler::callback_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 204 · function

```
boost::parser::callback_error_handler::callback_error_handler(std::wstring_view filename,callback_type error,callback_type warning=callback_type ())
```

AST · строки 204–212

```
207 Инициализирует — : error_(error), warning_(warning)
210 Объявляет — auto const r = filename | parser::detail::text::as_utf8;
211 Вызывает filename_.assign(r.begin(), r.end())
```

<a id="sym-1717539"></a>

## boost::parser::callback_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 216 · function

```
error_handler_result boost::parser::callback_error_handler::operator ()(Iter first,Sentinel last,parse_error<Iter> const & e) const
```

AST · строки 216–225

```
218 Если (error_)
219   Объявляет — std::stringstream ss;
220   Вызывает parser::write_formatted_expectation_failure_error_message( ss, filename_, first, last, e)
222   Вызывает error_(ss.str())
224 Возвращает error_handler_result::fail
```

<a id="sym-1717540"></a>

## boost::parser::callback_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 228 · function

```
void boost::parser::callback_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context,Iter it) const
```

AST · строки 228–247

```
234 Объявляет — callback_type const & cb = kind == diagnostic_kind::error ? error_ : warning_;
236 Если (!cb)
237   Завершает вызов без значения
238 Объявляет — std::stringstream ss;
239 Вызывает parser::write_formatted_message( ss, filename_, parser::_begin(context), it, parser::_end(context), message)
246 Вызывает cb(ss.str())
```

<a id="sym-1717541"></a>

## boost::parser::callback_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 250 · function

```
void boost::parser::callback_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context) const
```

AST · строки 250–256

```
255 Вызывает diagnose(kind, message, context, parser::_where(context).begin())
```

<a id="sym-1717542"></a>

## boost::parser::rethrow_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 269 · function

```
error_handler_result boost::parser::rethrow_error_handler::operator ()(Iter first,Sentinel last,parse_error<Iter> const & e) const
```

AST · строки 269–272

```
271 Возвращает error_handler_result::rethrow
```

<a id="sym-1717543"></a>

## boost::parser::rethrow_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 275 · function

```
void boost::parser::rethrow_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context,Iter it) const
```

AST · строки 275–280

```
280 Пустое тело функции.
```

<a id="sym-1717544"></a>

## boost::parser::rethrow_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 283 · function

```
void boost::parser::rethrow_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context) const
```

AST · строки 283–287

```
287 Пустое тело функции.
```

<a id="sym-1717545"></a>

## boost::parser::vs_output_error_handler::vs_output_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 295 · function

```
boost::parser::vs_output_error_handler::vs_output_error_handler()
```

AST · строки 295–297

```
295 Инициализирует — : stream_error_handler{"", detail::vs_cout, detail::vs_cout}
297 Пустое тело функции.
```

<a id="sym-1717546"></a>

## boost::parser::vs_output_error_handler::vs_output_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 299 · function

```
boost::parser::vs_output_error_handler::vs_output_error_handler(std::string_view filename)
```

AST · строки 299–301

```
299 Инициализирует — : stream_error_handler{filename, detail::vs_cout, detail::vs_cout}
301 Пустое тело функции.
```

<a id="sym-1717547"></a>

## boost::parser::vs_output_error_handler::vs_output_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 303 · function

```
boost::parser::vs_output_error_handler::vs_output_error_handler(std::wstring_view filename)
```

AST · строки 303–305

```
303 Инициализирует — : stream_error_handler{filename, detail::vs_cout, detail::vs_cout}
305 Пустое тело функции.
```

<a id="sym-1717548"></a>

## boost::parser::default_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 313 · function

```
error_handler_result boost::parser::default_error_handler::operator ()(Iter first,Sentinel last,parse_error<Iter> const & e) const
```

AST · строки 313–319

```
316 Вызывает parser::write_formatted_expectation_failure_error_message( std::cerr, "", first, last, e)
318 Возвращает error_handler_result::fail
```

<a id="sym-1717549"></a>

## boost::parser::default_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 322 · function

```
void boost::parser::default_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context,Iter it) const
```

AST · строки 322–335

```
328 Вызывает parser::write_formatted_message( std::cerr, "", parser::_begin(context), it, parser::_end(context), message)
```

<a id="sym-1717550"></a>

## boost::parser::default_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 338 · function

```
void boost::parser::default_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context) const
```

AST · строки 338–344

```
343 Вызывает diagnose(kind, message, context, parser::_where(context).begin())
```

<a id="sym-1717551"></a>

## boost::parser::stream_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 347 · function

```
error_handler_result boost::parser::stream_error_handler::operator ()(Iter first,Sentinel last,parse_error<Iter> const & e) const
```

AST · строки 347–356

```
350 Объявляет — std::ostream * os = err_os_;
351 Если (!os)
352   Записывает в os значение &std::cerr
353 Вызывает parser::write_formatted_expectation_failure_error_message( *os, filename_, first, last, e)
355 Возвращает error_handler_result::fail
```

<a id="sym-1717552"></a>

## boost::parser::stream_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 359 · function

```
void boost::parser::stream_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context,Iter it) const
```

AST · строки 359–375

```
365 Объявляет — std::ostream * os = kind == diagnostic_kind::error ? err_os_ : warn_os_;
366 Если (!os)
367   Записывает в os значение &std::cerr
368 Вызывает parser::write_formatted_message( *os, filename_, parser::_begin(context), it, parser::_end(context), message)
```

<a id="sym-1717553"></a>

## boost::parser::stream_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling.hpp, строка 378 · function

```
void boost::parser::stream_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context) const
```

AST · строки 378–384

```
383 Вызывает diagnose(kind, message, context, parser::_where(context).begin())
```

<a id="sym-1717554"></a>

## boost::parser::parse_error::parse_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 27 · function

```
boost::parser::parse_error::parse_error(Iter it,std::string const & msg)
```

AST · строки 27–29

```
27 Инициализирует — : runtime_error(msg), iter(it)
29 Пустое тело функции.
```

<a id="sym-1717555"></a>

## boost::parser::write_formatted_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 47 · prototype

```
std::ostream & boost::parser::write_formatted_message(std::ostream & os,std::string_view filename,Iter first,Iter it,Sentinel last,std::string_view message,int64_t preferred_max_line_length=80,int64_t max_after_caret=40)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717531)

Комментарий исходника

```
Writes a formatted message (meaning prefixed with the file name, line,
and column number) to `os`.
```

<a id="sym-1717556"></a>

## boost::parser::write_formatted_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 61 · prototype

```
std::ostream & boost::parser::write_formatted_message(std::ostream & os,std::wstring_view filename,Iter first,Iter it,Sentinel last,std::string_view message,int64_t preferred_max_line_length=80,int64_t max_after_caret=40)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717532)

Комментарий исходника

```
Writes a formatted message (meaning prefixed with the file name, line,
and column number) to `os`.  This overload is Windows-only.
```

<a id="sym-1717557"></a>

## boost::parser::write_formatted_expectation_failure_error_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 75 · prototype

```
std::ostream & boost::parser::write_formatted_expectation_failure_error_message(std::ostream & os,std::string_view filename,Iter first,Sentinel last,parse_error<Iter> const & e,int64_t preferred_max_line_length=80,int64_t max_after_caret=40)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717533)

Комментарий исходника

```
Writes a formatted parse-expectation failure (meaning prefixed with
the file name, line, and column number) to `os`.
```

<a id="sym-1717558"></a>

## boost::parser::write_formatted_expectation_failure_error_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 89 · prototype

```
std::ostream & boost::parser::write_formatted_expectation_failure_error_message(std::ostream & os,std::wstring_view filename,Iter first,Sentinel last,parse_error<Iter> const & e,int64_t preferred_max_line_length=80,int64_t max_after_caret=40)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717534)

Комментарий исходника

```
Writes a formatted parse-expectation failure (meaning prefixed with
the file name, line, and column number) to `os`.  This overload is
Windows-only.
```

<a id="sym-1717559"></a>

## boost::parser::default_error_handler::default_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 110 · prototype

```
boost::parser::default_error_handler::default_error_handler()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717560"></a>

## boost::parser::default_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 116 · prototype

```
error_handler_result boost::parser::default_error_handler::operator ()(Iter first,Sentinel last,parse_error<Iter> const & e) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717548)

Комментарий исходника

```
Handles a `parse_error` exception thrown during parsing.  A
formatted parse-expectation failure is printed to `std::cerr`.
Always returns `error_handler_result::fail`.
```

<a id="sym-1717561"></a>

## boost::parser::default_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 125 · prototype

```
void boost::parser::default_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context,Iter it) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717549)

Комментарий исходника

```
[ error_handler_api_1
```

<a id="sym-1717562"></a>

## boost::parser::default_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 137 · prototype

```
void boost::parser::default_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717550)

Комментарий исходника

```
[ error_handler_api_2
```

<a id="sym-1717563"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 149 · function

```
boost::parser::stream_error_handler::stream_error_handler()
```

AST · строки 149–149

```
149 Инициализирует — : err_os_(&std::cerr), warn_os_(err_os_)
149 Пустое тело функции.
```

<a id="sym-1717564"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 150 · function

```
boost::parser::stream_error_handler::stream_error_handler(std::string_view filename)
```

AST · строки 150–152

```
150 Инициализирует — : filename_(filename), err_os_(&std::cerr), warn_os_(err_os_)
152 Пустое тело функции.
```

<a id="sym-1717565"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 153 · function

```
boost::parser::stream_error_handler::stream_error_handler(std::string_view filename,std::ostream & errors)
```

AST · строки 153–155

```
153 Инициализирует — : filename_(filename), err_os_(&errors), warn_os_(&errors)
155 Пустое тело функции.
```

<a id="sym-1717566"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 156 · function

```
boost::parser::stream_error_handler::stream_error_handler(std::string_view filename,std::ostream & errors,std::ostream & warnings)
```

AST · строки 156–161

```
159 Инициализирует — : filename_(filename), err_os_(&errors), warn_os_(&warnings)
161 Пустое тело функции.
```

<a id="sym-1717567"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 164 · function

```
boost::parser::stream_error_handler::stream_error_handler(std::wstring_view filename)
```

AST · строки 164–169

```
164 Инициализирует — : err_os_(&std::cerr), warn_os_(err_os_)
167 Объявляет — auto const r = filename | detail::text::as_utf8;
168 Вызывает filename_.assign(r.begin(), r.end())
```

<a id="sym-1717568"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 171 · function

```
boost::parser::stream_error_handler::stream_error_handler(std::wstring_view filename,std::ostream & errors)
```

AST · строки 171–177

```
172 Инициализирует — : err_os_(&errors), warn_os_(&errors)
175 Объявляет — auto const r = filename | detail::text::as_utf8;
176 Вызывает filename_.assign(r.begin(), r.end())
```

<a id="sym-1717569"></a>

## boost::parser::stream_error_handler::stream_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 179 · function

```
boost::parser::stream_error_handler::stream_error_handler(std::wstring_view filename,std::ostream & errors,std::ostream & warnings)
```

AST · строки 179–187

```
182 Инициализирует — : err_os_(&errors), warn_os_(&warnings)
185 Объявляет — auto const r = filename | detail::text::as_utf8;
186 Вызывает filename_.assign(r.begin(), r.end())
```

<a id="sym-1717570"></a>

## boost::parser::stream_error_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 196 · prototype

```
error_handler_result boost::parser::stream_error_handler::operator ()(Iter first,Sentinel last,parse_error<Iter> const & e) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717551)

<a id="sym-1717571"></a>

## boost::parser::stream_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 205 · prototype

```
void boost::parser::stream_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context,Iter it) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717552)

Комментарий исходника

```
Let `std::ostream * s = kind == diagnostic_kind::error : err_os_ :
warn_os_`; prints `message` to `*s` when `s` is non-null, or
`std::cerr` otherwise.  The diagnostic is printed with the given
`kind`, indicating the location as being at `it`.  This must be
called within a parser semantic action, providing the parse
context.
```

<a id="sym-1717572"></a>

## boost::parser::stream_error_handler::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/error_handling_fwd.hpp, строка 217 · prototype

```
void boost::parser::stream_error_handler::diagnose(diagnostic_kind kind,std::string_view message,Context const & context) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717553)

Комментарий исходника

```
Let `std::ostream * s = kind == diagnostic_kind::error : err_os_ :
warn_os_`; prints `message` to `*s` when `s` is non-null, or
`std::cerr` otherwise.  The diagnostic is printed with the given
`kind`, at no particular location.  This must be called within a
parser semantic action, providing the parse context.
```

<a id="sym-1717573"></a>

## boost::parser::none::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 43 · prototype

```
boost::parser::none::none()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717574"></a>

## boost::parser::none::none

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 48 · function

```
boost::parser::none::none(T const &)
```

Передаёт управление fail без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает fail()
```

<a id="sym-1717575"></a>

## boost::parser::none::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 53 · function

```
none & boost::parser::none::operator =(T const &)
```

Границы Ctags · строки 53–57

```
55 Вызывает fail()
56 Возвращает *this
```

<a id="sym-1717576"></a>

## boost::parser::none::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 59 · function

```
boost::parser::none::operator T() const
```

Границы Ctags · строки 59–63

```
61 Вызывает fail()
62 Возвращает T{}
```

<a id="sym-1717577"></a>

## boost::parser::none::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 66 · function

```
none boost::parser::none::operator +() const
```

AST · строки 66–70

```
68 Вызывает fail()
69 Возвращает none{}
```

<a id="sym-1717578"></a>

## boost::parser::none::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 71 · function

```
none boost::parser::none::operator -() const
```

AST · строки 71–75

```
73 Вызывает fail()
74 Возвращает none{}
```

<a id="sym-1717579"></a>

## boost::parser::none::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 76 · function

```
none boost::parser::none::operator *() const
```

AST · строки 76–80

```
78 Вызывает fail()
79 Возвращает none{}
```

<a id="sym-1717580"></a>

## boost::parser::none::operator ~

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 81 · function

```
none boost::parser::none::operator ~() const
```

AST · строки 81–85

```
83 Вызывает fail()
84 Возвращает none{}
```

<a id="sym-1717581"></a>

## boost::parser::none::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 86 · function

```
none boost::parser::none::operator &() const
```

AST · строки 86–90

```
88 Вызывает fail()
89 Возвращает none{}
```

<a id="sym-1717582"></a>

## boost::parser::none::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 91 · function

```
none boost::parser::none::operator !() const
```

AST · строки 91–95

```
93 Вызывает fail()
94 Возвращает none{}
```

<a id="sym-1717583"></a>

## boost::parser::none::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 96 · function

```
none boost::parser::none::operator ++()
```

AST · строки 96–100

```
98 Вызывает fail()
99 Возвращает none{}
```

<a id="sym-1717584"></a>

## boost::parser::none::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 101 · function

```
none & boost::parser::none::operator ++(int)
```

Границы Ctags · строки 101–105

```
103 Вызывает fail()
104 Возвращает *this
```

<a id="sym-1717585"></a>

## boost::parser::none::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 106 · function

```
none boost::parser::none::operator --()
```

AST · строки 106–110

```
108 Вызывает fail()
109 Возвращает none{}
```

<a id="sym-1717586"></a>

## boost::parser::none::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 111 · function

```
none boost::parser::none::operator --(int)
```

AST · строки 111–115

```
113 Вызывает fail()
114 Возвращает *this
```

<a id="sym-1717587"></a>

## boost::parser::none::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 119 · function

```
none boost::parser::none::operator <<(T const &) const
```

AST · строки 119–123

```
121 Вызывает fail()
122 Возвращает none{}
```

<a id="sym-1717588"></a>

## boost::parser::none::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 125 · function

```
none boost::parser::none::operator >>(T const &) const
```

AST · строки 125–129

```
127 Вызывает fail()
128 Возвращает none{}
```

<a id="sym-1717589"></a>

## boost::parser::none::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 131 · function

```
none boost::parser::none::operator *(T const &) const
```

AST · строки 131–135

```
133 Вызывает fail()
134 Возвращает none{}
```

<a id="sym-1717590"></a>

## boost::parser::none::operator /

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 137 · function

```
none boost::parser::none::operator /(T const &) const
```

AST · строки 137–141

```
139 Вызывает fail()
140 Возвращает none{}
```

<a id="sym-1717591"></a>

## boost::parser::none::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 143 · function

```
none boost::parser::none::operator %(T const &) const
```

AST · строки 143–147

```
145 Вызывает fail()
146 Возвращает none{}
```

<a id="sym-1717592"></a>

## boost::parser::none::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 149 · function

```
none boost::parser::none::operator +(T const &) const
```

AST · строки 149–153

```
151 Вызывает fail()
152 Возвращает none{}
```

<a id="sym-1717593"></a>

## boost::parser::none::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 155 · function

```
none boost::parser::none::operator -(T const &) const
```

AST · строки 155–159

```
157 Вызывает fail()
158 Возвращает none{}
```

<a id="sym-1717594"></a>

## boost::parser::none::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 161 · function

```
none boost::parser::none::operator <(T const &) const
```

AST · строки 161–165

```
163 Вызывает fail()
164 Возвращает none{}
```

<a id="sym-1717595"></a>

## boost::parser::none::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 167 · function

```
none boost::parser::none::operator >(T const &) const
```

AST · строки 167–171

```
169 Вызывает fail()
170 Возвращает none{}
```

<a id="sym-1717596"></a>

## boost::parser::none::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 173 · function

```
none boost::parser::none::operator <=(T const &) const
```

AST · строки 173–177

```
175 Вызывает fail()
176 Возвращает none{}
```

<a id="sym-1717597"></a>

## boost::parser::none::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 179 · function

```
none boost::parser::none::operator >=(T const &) const
```

AST · строки 179–183

```
181 Вызывает fail()
182 Возвращает none{}
```

<a id="sym-1717598"></a>

## boost::parser::none::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 185 · function

```
none boost::parser::none::operator ==(T const &) const
```

AST · строки 185–189

```
187 Вызывает fail()
188 Возвращает none{}
```

<a id="sym-1717599"></a>

## boost::parser::none::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 191 · function

```
none boost::parser::none::operator !=(T const &) const
```

AST · строки 191–195

```
193 Вызывает fail()
194 Возвращает none{}
```

<a id="sym-1717600"></a>

## boost::parser::none::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 197 · function

```
none boost::parser::none::operator ||(T const &) const
```

AST · строки 197–201

```
199 Вызывает fail()
200 Возвращает none{}
```

<a id="sym-1717601"></a>

## boost::parser::none::operator &&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 203 · function

```
none boost::parser::none::operator &&(T const &) const
```

AST · строки 203–207

```
205 Вызывает fail()
206 Возвращает none{}
```

<a id="sym-1717602"></a>

## boost::parser::none::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 209 · function

```
none boost::parser::none::operator &(T const &) const
```

AST · строки 209–213

```
211 Вызывает fail()
212 Возвращает none{}
```

<a id="sym-1717603"></a>

## boost::parser::none::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 215 · function

```
none boost::parser::none::operator |(T const &) const
```

AST · строки 215–219

```
217 Вызывает fail()
218 Возвращает none{}
```

<a id="sym-1717604"></a>

## boost::parser::none::operator ^

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 221 · function

```
none boost::parser::none::operator ^(T const &) const
```

AST · строки 221–225

```
223 Вызывает fail()
224 Возвращает none{}
```

<a id="sym-1717605"></a>

## boost::parser::none::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 227 · function

```
none boost::parser::none::operator ,(T const &) const
```

AST · строки 227–231

```
229 Вызывает fail()
230 Возвращает none{}
```

<a id="sym-1717606"></a>

## boost::parser::none::operator ->*

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 233 · function

```
none boost::parser::none::operator ->*(T const &) const
```

AST · строки 233–237

```
235 Вызывает fail()
236 Возвращает none{}
```

<a id="sym-1717607"></a>

## boost::parser::none::operator <<=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 239 · function

```
none boost::parser::none::operator <<=(T const &)
```

AST · строки 239–243

```
241 Вызывает fail()
242 Возвращает none{}
```

<a id="sym-1717608"></a>

## boost::parser::none::operator >>=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 245 · function

```
none boost::parser::none::operator >>=(T const &)
```

AST · строки 245–249

```
247 Вызывает fail()
248 Возвращает none{}
```

<a id="sym-1717609"></a>

## boost::parser::none::operator *=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 251 · function

```
none boost::parser::none::operator *=(T const &)
```

AST · строки 251–255

```
253 Вызывает fail()
254 Возвращает none{}
```

<a id="sym-1717610"></a>

## boost::parser::none::operator /=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 257 · function

```
none boost::parser::none::operator /=(T const &)
```

AST · строки 257–261

```
259 Вызывает fail()
260 Возвращает none{}
```

<a id="sym-1717611"></a>

## boost::parser::none::operator %=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 263 · function

```
none boost::parser::none::operator %=(T const &)
```

AST · строки 263–267

```
265 Вызывает fail()
266 Возвращает none{}
```

<a id="sym-1717612"></a>

## boost::parser::none::operator +=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 269 · function

```
none boost::parser::none::operator +=(T const &)
```

AST · строки 269–273

```
271 Вызывает fail()
272 Возвращает none{}
```

<a id="sym-1717613"></a>

## boost::parser::none::operator -=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 275 · function

```
none boost::parser::none::operator -=(T const &)
```

AST · строки 275–279

```
277 Вызывает fail()
278 Возвращает none{}
```

<a id="sym-1717614"></a>

## boost::parser::none::operator &=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 281 · function

```
none boost::parser::none::operator &=(T const &)
```

AST · строки 281–285

```
283 Вызывает fail()
284 Возвращает none{}
```

<a id="sym-1717615"></a>

## boost::parser::none::operator |=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 287 · function

```
none boost::parser::none::operator |=(T const &)
```

AST · строки 287–291

```
289 Вызывает fail()
290 Возвращает none{}
```

<a id="sym-1717616"></a>

## boost::parser::none::operator ^=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 293 · function

```
none boost::parser::none::operator ^=(T const &)
```

AST · строки 293–297

```
295 Вызывает fail()
296 Возвращает none{}
```

<a id="sym-1717617"></a>

## boost::parser::none::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 299 · function

```
none boost::parser::none::operator [](T const &) const
```

AST · строки 299–303

```
301 Вызывает fail()
302 Возвращает none{}
```

<a id="sym-1717618"></a>

## boost::parser::none::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 307 · function

```
none boost::parser::none::operator ()(Args const &...) const
```

AST · строки 307–311

```
309 Вызывает fail()
310 Возвращает none{}
```

<a id="sym-1717619"></a>

## boost::parser::none::fail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 313 · function

```
void boost::parser::none::fail() const
```

Передаёт управление BOOST_PARSER_DEBUG_ASSERT с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 313–323

```
322 Вызывает BOOST_PARSER_DEBUG_ASSERT(false)
```

<a id="sym-1717620"></a>

## boost::parser::detail::nope::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 385 · function

```
nope & boost::parser::detail::nope::operator =(T const &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 385–388

```
387 Возвращает *this
```

<a id="sym-1717621"></a>

## boost::parser::detail::nope::operator std::nullopt_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 390 · function

```
boost::parser::detail::nope::operator std::nullopt_t() const
```

Границы Ctags · строки 390–390

```
390 Возвращает std::nullopt
```

<a id="sym-1717622"></a>

## boost::parser::detail::nope::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 393 · function

```
bool boost::parser::detail::nope::operator ()(Context const &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 393–396

```
395 Возвращает true
```

<a id="sym-1717623"></a>

## boost::parser::detail::nope::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 398 · function

```
nope boost::parser::detail::nope::operator *() const
```

AST · строки 398–398

```
398 Возвращает nope{}
```

<a id="sym-1717624"></a>

## boost::parser::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 400 · function

```
bool boost::parser::detail::operator ==(nope,nope)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 400–400

```
400 Возвращает true
```

<a id="sym-1717625"></a>

## boost::parser::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 401 · function

```
bool boost::parser::detail::operator !=(nope,nope)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-1717626"></a>

## boost::parser::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 404 · function

```
bool boost::parser::detail::operator ==(T,nope)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 404–407

```
406 Возвращает false
```

<a id="sym-1717627"></a>

## boost::parser::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 409 · function

```
bool boost::parser::detail::operator !=(T,nope)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 409–412

```
411 Возвращает false
```

<a id="sym-1717628"></a>

## boost::parser::detail::parse_context::parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 446 · prototype

```
boost::parser::detail::parse_context::parse_context()
```

Явное объявление · строки 446–446

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717629"></a>

## boost::parser::detail::parse_context::parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 447 · prototype

```
boost::parser::detail::parse_context::parse_context(parse_context const &)
```

Явное объявление · строки 447–447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1717630"></a>

## boost::parser::detail::parse_context::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 448 · prototype

```
parse_context & boost::parser::detail::parse_context::operator =(parse_context const &)
```

Явное объявление · строки 448–448

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1717631"></a>

## boost::parser::detail::parse_context::nope_or_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 473 · function

```
auto boost::parser::detail::parse_context::nope_or_address(T & x)
```

AST · строки 473–479

```
475 Если (std::is_same_v<std::remove_const_t<T>, nope>)
476   Возвращает nope{}
477 Иначе
478   Возвращает std::addressof(x)
```

<a id="sym-1717632"></a>

## boost::parser::detail::parse_context::other_or_address

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 482 · function

```
auto boost::parser::detail::parse_context::other_or_address(T other,U & x)
```

AST · строки 482–488

```
484 Если (std::is_same_v<std::remove_const_t<U>, nope>)
485   Возвращает other
486 Иначе
487   Возвращает std::addressof(x)
```

<a id="sym-1717633"></a>

## boost::parser::detail::parse_context::parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 490 · function

```
boost::parser::detail::parse_context::parse_context(std::bool_constant<DoTrace>,std::bool_constant<UseCallbacks>,I & first,S last,bool & success,int & indent,ErrorHandler const & error_handler,GlobalState & globals,symbol_table_tries_t & symbol_table_tries,pending_symbol_table_operations_t & pending_symbol_table_operations)
```

AST · строки 490–511

```
501 Инициализирует — : first_(first), last_(last), pass_(std::addressof(success)), trace_indent_(std::addressof(indent)), symbol_table_tries_(std::addressof(symbol_table_tries)), pending_symbol_table_operations_( std::addressof(pending_symbol_table_operations)), error_handler_(std::addressof(error_handler)), globals_(nope_or_address(globals))
511 Пустое тело функции.
```

<a id="sym-1717634"></a>

## boost::parser::detail::parse_context::parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 514 · function

```
boost::parser::detail::parse_context::parse_context(std::bool_constant<DoTrace>,std::bool_constant<UseCallbacks>,I & first,S last,bool & success,int & indent,ErrorHandler const & error_handler,Callbacks const & callbacks,GlobalState & globals,symbol_table_tries_t & symbol_table_tries,pending_symbol_table_operations_t & pending_symbol_table_operations)
```

AST · строки 514–537

```
526 Инициализирует — : first_(first), last_(last), pass_(std::addressof(success)), trace_indent_(std::addressof(indent)), symbol_table_tries_(std::addressof(symbol_table_tries)), pending_symbol_table_operations_( std::addressof(pending_symbol_table_operations)), error_handler_(std::addressof(error_handler)), globals_(nope_or_address(globals)), callbacks_(std::addressof(callbacks))
537 Пустое тело функции.
```

<a id="sym-1717635"></a>

## boost::parser::detail::parse_context::parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 549 · function

```
boost::parser::detail::parse_context::parse_context(parse_context<DoTrace,UseCallbacks,I,S,ErrorHandler,GlobalState,Callbacks,Attr,OldVal,OldRuleTag,OldRuleLocals,OldRuleParams> const & other,NewRuleTag * tag_ptr,NewVal & value,NewRuleLocals & locals,NewRuleParams const & params)
```

AST · строки 549–591

```
566 Инициализирует — : first_(other.first_), last_(other.last_), pass_(other.pass_), trace_indent_(other.trace_indent_), symbol_table_tries_(other.symbol_table_tries_), pending_symbol_table_operations_( other.pending_symbol_table_operations_), error_handler_(other.error_handler_), globals_(other.globals_), callbacks_(other.callbacks_), attr_(other.attr_), no_case_depth_(other.no_case_depth_)
580 Если ( std::is_same_v<OldRuleTag, NewRuleTag> && !std::is_same_v<OldRuleTag, void>)
583   Записывает в val_ значение other.val_
584   Записывает в locals_ значение other.locals_
585   Записывает в params_ значение other.params_
586 Иначе
587   Записывает в val_ значение other_or_address(other.val_, value)
588   Записывает в locals_ значение other_or_address(other.locals_, locals)
589   Записывает в params_ значение other_or_address(other.params_, params)
```

<a id="sym-1717636"></a>

## boost::parser::detail::parse_context::parse_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 595 · function

```
boost::parser::detail::parse_context::parse_context(parse_context<DoTrace,UseCallbacks,I,S,ErrorHandler,GlobalState,Callbacks,OldAttr,Val,RuleTag,RuleLocals,RuleParams,OldWhere> const & other,Attr & attr,Where const & where)
```

AST · строки 595–628

```
611 Инициализирует — : first_(other.first_), last_(other.last_), pass_(other.pass_), trace_indent_(other.trace_indent_), symbol_table_tries_(other.symbol_table_tries_), pending_symbol_table_operations_( other.pending_symbol_table_operations_), error_handler_(other.error_handler_), globals_(other.globals_), callbacks_(other.callbacks_), attr_(nope_or_address(attr)), val_(other.val_), locals_(other.locals_), params_(other.params_), where_(nope_or_address(where)), no_case_depth_(other.no_case_depth_)
628 Пустое тело функции.
```

<a id="sym-1717637"></a>

## boost::parser::detail::make_action_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 646 · function

```
auto boost::parser::detail::make_action_context(parse_context<DoTrace,UseCallbacks,I,S,ErrorHandler,GlobalState,Callbacks,OldAttr,Val,RuleTag,RuleLocals,RuleParams> const & context,Attr & attr,Where const & where)
```

AST · строки 646–678

```
663 Операция — using result_type = parse_context< DoTrace, UseCallbacks, I, S, ErrorHandler, GlobalState, Callbacks, Attr, Val, RuleTag, RuleLocals, RuleParams, Where>;
677 Возвращает result_type(context, attr, where)
```

<a id="sym-1717638"></a>

## boost::parser::detail::make_rule_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 697 · function

```
auto boost::parser::detail::make_rule_context(parse_context<DoTrace,UseCallbacks,I,S,ErrorHandler,GlobalState,Callbacks,Attr,Val,RuleTag,RuleLocals,RuleParams> const & context,NewRuleTag * tag_ptr,NewVal & value,NewRuleLocals & locals,NewRuleParams const & params)
```

AST · строки 697–736

```
716 Операция — using result_type = parse_context< DoTrace, UseCallbacks, I, S, ErrorHandler, GlobalState, Callbacks, Attr, std::conditional_t<std::is_same_v<NewVal, nope>, Val, NewVal>, NewRuleTag, std::conditional_t< std::is_same_v<NewRuleLocals, nope>, RuleLocals, NewRuleLocals>, std::conditional_t< std::is_same_v<NewRuleParams, nope>, RuleParams, NewRuleParams>>;
735 Возвращает result_type(context, tag_ptr, value, locals, params)
```

<a id="sym-1717639"></a>

## boost::parser::detail::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 744 · function

```
auto boost::parser::detail::make_context(Iter first,Sentinel last,bool & success,int & indent,ErrorHandler const & error_handler,nope & n,symbol_table_tries_t & symbol_table_tries,pending_symbol_table_operations_t & pending_symbol_table_operations)
```

Возвращает результат parse_context с аргументами  std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, n, symbol_table_tries, pending_symbol_table_operations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 744–766

```
755 Возвращает parse_context( std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, n, symbol_table_tries, pending_symbol_table_operations)
```

<a id="sym-1717640"></a>

## boost::parser::detail::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 775 · function

```
auto boost::parser::detail::make_context(Iter first,Sentinel last,bool & success,int & indent,ErrorHandler const & error_handler,GlobalState & globals,symbol_table_tries_t & symbol_table_tries,pending_symbol_table_operations_t & pending_symbol_table_operations)
```

Возвращает результат parse_context с аргументами  std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, globals, symbol_table_tries, pending_symbol_table_operations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–797

```
786 Возвращает parse_context( std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, globals, symbol_table_tries, pending_symbol_table_operations)
```

<a id="sym-1717641"></a>

## boost::parser::detail::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 806 · function

```
auto boost::parser::detail::make_context(Iter first,Sentinel last,bool & success,int & indent,ErrorHandler const & error_handler,Callbacks const & callbacks,nope & n,symbol_table_tries_t & symbol_table_tries,pending_symbol_table_operations_t & pending_symbol_table_operations)
```

Возвращает результат parse_context с аргументами  std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, callbacks, n, symbol_table_tries, pending_symbol_table_operations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 806–830

```
818 Возвращает parse_context( std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, callbacks, n, symbol_table_tries, pending_symbol_table_operations)
```

<a id="sym-1717642"></a>

## boost::parser::detail::make_context

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 840 · function

```
auto boost::parser::detail::make_context(Iter first,Sentinel last,bool & success,int & indent,ErrorHandler const & error_handler,Callbacks const & callbacks,GlobalState & globals,symbol_table_tries_t & symbol_table_tries,pending_symbol_table_operations_t & pending_symbol_table_operations)
```

Возвращает результат parse_context с аргументами  std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, callbacks, globals, symbol_table_tries, pending_symbol_table_operations. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 840–864

```
852 Возвращает parse_context( std::bool_constant<DoTrace>{}, std::bool_constant<UseCallbacks>{}, first, last, success, indent, error_handler, callbacks, globals, symbol_table_tries, pending_symbol_table_operations)
```

<a id="sym-1717643"></a>

## boost::parser::detail::param_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 871 · function

```
decltype(auto) boost::parser::detail::param_t::operator ()(Context const & context) const
```

AST · строки 871–874

```
873 Возвращает parser::get(parser::_params(context), llong<I>{})
```

<a id="sym-1717644"></a>

## boost::parser::detail::resolve_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 887 · function

```
auto boost::parser::detail::resolve_impl::call(Context const &,T const & x)
```

AST · строки 887–887

```
887 Возвращает x
```

<a id="sym-1717645"></a>

## boost::parser::detail::resolve_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 893 · function

```
auto boost::parser::detail::resolve_impl::call(Context const & context,T const & x)
```

Возвращает результат x с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 893–896

```
895 Возвращает x(context)
```

<a id="sym-1717646"></a>

## boost::parser::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 900 · function

```
auto boost::parser::detail::resolve(Context const & context,T const & x)
```

AST · строки 900–903

```
902 Возвращает resolve_impl<Context, T>::call(context, x)
```

<a id="sym-1717647"></a>

## boost::parser::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 906 · function

```
auto boost::parser::detail::resolve(Context const &,nope n)
```

AST · строки 906–909

```
908 Возвращает n
```

<a id="sym-1717648"></a>

## boost::parser::detail::resolve_rule_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 914 · function

```
auto boost::parser::detail::resolve_rule_params(Context const & context,ParamsTuple const & params)
```

AST · строки 914–919

```
916 Возвращает detail::hl::transform(params, [&](auto const & x) { return detail::resolve(context, x); })
```

<a id="sym-1717649"></a>

## boost::parser::detail::resolve_rule_params::__anone2b47ce90102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 916 · function

```
boost::parser::detail::resolve_rule_params::__anone2b47ce90102(auto const & x)
```

Лямбда AST · строки 916–918

```
916 Захват лямбды — [&]
917 Возвращает detail::resolve(context, x)
```

<a id="sym-1717650"></a>

## boost::parser::detail::resolve_rule_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 922 · function

```
nope boost::parser::detail::resolve_rule_params(Context const & context,nope)
```

AST · строки 922–925

```
924 Возвращает {}
```

<a id="sym-1717651"></a>

## boost::parser::detail::make_locals_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 928 · function

```
LocalsType boost::parser::detail::make_locals_impl(Context const & context,std::true_type)
```

Возвращает результат LocalsType с аргументами context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает LocalsType(context)
```

<a id="sym-1717652"></a>

## boost::parser::detail::make_locals_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 934 · function

```
LocalsType boost::parser::detail::make_locals_impl(Context const & context,std::false_type)
```

Возвращает результат LocalsType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 934–937

```
936 Возвращает LocalsType()
```

<a id="sym-1717653"></a>

## boost::parser::detail::make_locals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 940 · function

```
LocalsType boost::parser::detail::make_locals(Context const & context)
```

AST с фрагментами · строки 940–946

```
942 Возвращает detail::make_locals_impl<LocalsType>( context, typename std::is_convertible<Context const &, LocalsType>:: type{})
```

<a id="sym-1717654"></a>

## boost::parser::detail::_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 950 · function

```
decltype(auto) boost::parser::detail::_indent(Context const & context)
```

AST · строки 950–953

```
952 Возвращает *context.trace_indent_
```

<a id="sym-1717655"></a>

## boost::parser::detail::_callbacks

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 956 · function

```
decltype(auto) boost::parser::detail::_callbacks(Context const & context)
```

AST · строки 956–959

```
958 Возвращает *context.callbacks_
```

<a id="sym-1717656"></a>

## boost::parser::detail::make_sequence_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1241 · function

```
auto boost::parser::detail::make_sequence_of()
```

AST · строки 1241–1251

```
1243 Если ( std::is_same_v<T, char> || std::is_same_v<T, char32_t>)
1245   Возвращает std::string{}
1246 Иначе
1246   Если (std::is_same_v<T, nope>)
1247     Возвращает nope{}
1248   Иначе
1249     Возвращает std::vector<T>{}
```

<a id="sym-1717657"></a>

## boost::parser::detail::wrapper::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1300 · function

```
bool boost::parser::detail::wrapper::operator ==(wrapper) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1300–1300

```
1300 Возвращает true
```

<a id="sym-1717658"></a>

## boost::parser::detail::wrap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1306 · function

```
auto boost::parser::detail::wrap::operator ()(T type) const
```

AST · строки 1306–1309

```
1308 Возвращает wrapper<T>{}
```

<a id="sym-1717659"></a>

## boost::parser::detail::unwrap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1315 · function

```
auto boost::parser::detail::unwrap::operator ()(T wrapped_type) const
```

AST с фрагментами · строки 1315–1318

```
1317 Возвращает typename T::type{}
```

<a id="sym-1717660"></a>

## boost::parser::detail::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1322 · function

```
void boost::parser::detail::insert(Container & c,T && x)
```

AST · строки 1322–1329

```
1324 Если (is_detected_v<has_push_back, Container>)
1325   Вызывает c.push_back((T &&) x)
1326 Иначе
1327   Вызывает c.insert((T &&) x)
```

<a id="sym-1717661"></a>

## boost::parser::detail::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1332 · function

```
void boost::parser::detail::insert(Container & c,I first,I last)
```

AST · строки 1332–1338

```
1334 Вызывает std::for_each(first, last, [&](auto && x) { using type = decltype(x); insert(c, (type &&) x); })
```

<a id="sym-1717662"></a>

## boost::parser::detail::insert::__anone2b47ce90202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1334 · function

```
boost::parser::detail::insert::__anone2b47ce90202(auto && x)
```

Лямбда AST · строки 1334–1337

```
1334 Захват лямбды — [&]
1335 Операция — using type = decltype(x);
1336 Вызывает insert(c, (type &&) x)
```

<a id="sym-1717663"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1353 · function

```
void boost::parser::detail::append(Container & c,T && x,bool gen_attrs)
```

AST · строки 1353–1364

```
1355 Если (!gen_attrs)
1356   Завершает вызов без значения
1357 Если (needs_transcoding_to_utf8<Container, T>)
1358   Объявляет — char32_t cps[1] = {(char32_t)x};
1359   Объявляет — auto const r = cps | text::as_utf8;
1360   Вызывает c.insert(c.end(), r.begin(), r.end())
1361 Иначе
1362   Вызывает detail::insert(c, std::move(x))
```

<a id="sym-1717664"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1367 · function

```
void boost::parser::detail::append(std::optional<Container> & c,T && x,bool gen_attrs)
```

AST · строки 1367–1374

```
1369 Если (!gen_attrs)
1370   Завершает вызов без значения
1371 Если (!c)
1372   Записывает в c значение Container()
1373 Возвращает detail::append(*c, (T &&) x, gen_attrs)
```

<a id="sym-1717665"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1377 · function

```
void boost::parser::detail::append(Container & c,nope &&,bool)
```

AST · строки 1377–1378

```
1378 Пустое тело функции.
```

<a id="sym-1717666"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1381 · function

```
void boost::parser::detail::append(nope &,T &&,bool)
```

AST · строки 1381–1382

```
1382 Пустое тело функции.
```

<a id="sym-1717667"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1384 · function

```
void boost::parser::detail::append(nope &,nope &&,bool)
```

AST · строки 1384–1384

```
1384 Пустое тело функции.
```

<a id="sym-1717668"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1387 · function

```
void boost::parser::detail::append(Container & c,Iter first,Sentinel last,bool gen_attrs)
```

AST · строки 1387–1400

```
1389 Если (!gen_attrs)
1390   Завершает вызов без значения
1391 Если (needs_transcoding_to_utf8< Container, iter_value_t<Iter>>)
1394   Объявляет — auto const r = BOOST_PARSER_SUBRANGE(first, last) | text::as_utf8;
1396   Вызывает c.insert(c.end(), r.begin(), r.end())
1397 Иначе
1398   Вызывает detail::insert(c, first, last)
```

<a id="sym-1717669"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1403 · function

```
void boost::parser::detail::append(std::optional<Container> & c,Iter first,Sentinel last,bool gen_attrs)
```

AST · строки 1403–1414

```
1409 Если (!gen_attrs)
1410   Завершает вызов без значения
1411 Если (!c)
1412   Записывает в c значение Container()
1413 Возвращает detail::append(*c, first, last, gen_attrs)
```

<a id="sym-1717670"></a>

## boost::parser::detail::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1417 · function

```
void boost::parser::detail::append(nope &,Iter first,Sentinel last,bool gen_attrs)
```

AST · строки 1417–1418

```
1418 Пустое тело функции.
```

<a id="sym-1717671"></a>

## boost::parser::detail::default_flags

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1420 · function

```
flags boost::parser::detail::default_flags()
```

AST · строки 1420–1424

```
1422 Возвращает flags( uint32_t(flags::gen_attrs) | uint32_t(flags::use_skip))
```

<a id="sym-1717672"></a>

## boost::parser::detail::enable_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1425 · function

```
flags boost::parser::detail::enable_skip(flags f)
```

AST · строки 1425–1428

```
1427 Возвращает flags(uint32_t(f) | uint32_t(flags::use_skip))
```

<a id="sym-1717673"></a>

## boost::parser::detail::disable_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1429 · function

```
flags boost::parser::detail::disable_skip(flags f)
```

AST · строки 1429–1432

```
1431 Возвращает flags(uint32_t(f) & ~uint32_t(flags::use_skip))
```

<a id="sym-1717674"></a>

## boost::parser::detail::enable_attrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1433 · function

```
flags boost::parser::detail::enable_attrs(flags f)
```

AST · строки 1433–1436

```
1435 Возвращает flags(uint32_t(f) | uint32_t(flags::gen_attrs))
```

<a id="sym-1717675"></a>

## boost::parser::detail::disable_attrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1437 · function

```
flags boost::parser::detail::disable_attrs(flags f)
```

AST · строки 1437–1440

```
1439 Возвращает flags(uint32_t(f) & ~uint32_t(flags::gen_attrs))
```

<a id="sym-1717676"></a>

## boost::parser::detail::enable_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1441 · function

```
flags boost::parser::detail::enable_trace(flags f)
```

AST · строки 1441–1444

```
1443 Возвращает flags(uint32_t(f) | uint32_t(flags::trace))
```

<a id="sym-1717677"></a>

## boost::parser::detail::disable_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1445 · function

```
flags boost::parser::detail::disable_trace(flags f)
```

AST · строки 1445–1448

```
1447 Возвращает flags(uint32_t(f) & ~uint32_t(flags::trace))
```

<a id="sym-1717678"></a>

## boost::parser::detail::set_in_apply_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1449 · function

```
flags boost::parser::detail::set_in_apply_parser(flags f)
```

AST · строки 1449–1452

```
1451 Возвращает flags(uint32_t(f) | uint32_t(flags::in_apply_parser))
```

<a id="sym-1717679"></a>

## boost::parser::detail::gen_attrs

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1453 · function

```
bool boost::parser::detail::gen_attrs(flags f)
```

AST · строки 1453–1457

```
1455 Возвращает (uint32_t(f) & uint32_t(flags::gen_attrs)) == uint32_t(flags::gen_attrs)
```

<a id="sym-1717680"></a>

## boost::parser::detail::use_skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1458 · function

```
bool boost::parser::detail::use_skip(flags f)
```

AST · строки 1458–1462

```
1460 Возвращает (uint32_t(f) & uint32_t(flags::use_skip)) == uint32_t(flags::use_skip)
```

<a id="sym-1717681"></a>

## boost::parser::detail::in_apply_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1463 · function

```
bool boost::parser::detail::in_apply_parser(flags f)
```

AST · строки 1463–1467

```
1465 Возвращает (uint32_t(f) & uint32_t(flags::in_apply_parser)) == uint32_t(flags::in_apply_parser)
```

<a id="sym-1717682"></a>

## boost::parser::detail::skip_skipper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1479 · function

```
nope boost::parser::detail::skip_skipper::operator ()(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,flags flags,bool & success) const
```

AST · строки 1479–1488

```
1487 Возвращает {}
```

<a id="sym-1717683"></a>

## boost::parser::detail::skip_skipper::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1496 · function

```
void boost::parser::detail::skip_skipper::operator ()(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,flags flags,bool & success,Attribute & retval) const
```

AST · строки 1496–1504

```
1504 Пустое тело функции.
```

<a id="sym-1717684"></a>

## boost::parser::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1509 · function

```
void boost::parser::detail::skip(Iter & first,Sentinel last,null_parser const & skip_,flags f)
```

AST · строки 1509–1510

```
1510 Пустое тело функции.
```

<a id="sym-1717685"></a>

## boost::parser::detail::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1514 · function

```
void boost::parser::detail::skip(Iter & first,Sentinel last,SkipParser const & skip_,flags f)
```

AST · строки 1514–1542

```
1516 Если (!detail::use_skip(f))
1517   Завершает вызов без значения
1518 Объявляет — bool success = true;
1519 Объявляет — int indent = 0;
1520 Объявляет — rethrow_error_handler eh;
1521 Объявляет — nope n;
1522 Объявляет — symbol_table_tries_t symbol_table_tries;
1523 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
1524 Объявляет — auto const context = detail::make_context<false, false>( first, last, success, indent, eh, n, symbol_table_tries, pending_symbol_table_operations);
1533 Цикл с условием — while (success)
1534   Вызывает skip_( first, last, context, skip_skipper{}, detail::disable_trace(detail::disable_skip(f)), success)
```

<a id="sym-1717686"></a>

## boost::parser::detail::make_parse_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1547 · function

```
std::optional<T> boost::parser::detail::make_parse_result(T & x,bool success)
```

AST · строки 1547–1553

```
1549 Объявляет — std::optional<T> retval;
1550 Если (success)
1551   Записывает в retval значение x
1552 Возвращает retval
```

<a id="sym-1717687"></a>

## boost::parser::detail::make_parse_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1555 · function

```
bool boost::parser::detail::make_parse_result(nope &,bool success)
```

AST · строки 1555–1555

```
1555 Возвращает success
```

<a id="sym-1717688"></a>

## boost::parser::detail::make_parse_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1556 · function

```
bool boost::parser::detail::make_parse_result(none &,bool success)
```

AST · строки 1556–1556

```
1556 Возвращает success
```

<a id="sym-1717689"></a>

## boost::parser::detail::no_case_iter::no_case_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1573 · function

```
boost::parser::detail::no_case_iter::no_case_iter()
```

AST · строки 1573–1573

```
1573 Инициализирует — : it_(), last_(), idx_(0), last_idx_()
1573 Пустое тело функции.
```

<a id="sym-1717690"></a>

## boost::parser::detail::no_case_iter::no_case_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1574 · function

```
boost::parser::detail::no_case_iter::no_case_iter(I it,S last)
```

AST · строки 1574–1578

```
1574 Инициализирует — : it_(it), last_(last), idx_(0), last_idx_(0)
1577 Вызывает fold()
```

<a id="sym-1717691"></a>

## boost::parser::detail::no_case_iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1580 · function

```
char32_t boost::parser::detail::no_case_iter::operator *() const
```

Возвращает результат индексирования folded_ значением idx_. Проверка допустимости индекса внутри оператора [] зависит от типа folded_.

AST · строки 1580–1580

```
1580 Возвращает folded_[idx_]
```

<a id="sym-1717692"></a>

## boost::parser::detail::no_case_iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1581 · function

```
no_case_iter & boost::parser::detail::no_case_iter::operator ++()
```

Границы Ctags · строки 1581–1589

```
1583 Операция — ++idx_
1584 Если (last_idx_ <= idx_)
1585   Операция — ++it_
1586   Вызывает fold()
1588 Возвращает *this
```

<a id="sym-1717693"></a>

## boost::parser::detail::no_case_iter::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1590 · function

```
I boost::parser::detail::no_case_iter::base() const
```

AST · строки 1590–1590

```
1590 Возвращает it_
```

<a id="sym-1717694"></a>

## boost::parser::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1591 · function

```
bool boost::parser::detail::operator ==(no_case_iter lhs,S rhs)
```

Результат определяет оператор == для левого операнда lhs.it_ и правого операнда rhs.

AST · строки 1591–1594

```
1593 Возвращает lhs.it_ == rhs
```

<a id="sym-1717695"></a>

## boost::parser::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1595 · function

```
bool boost::parser::detail::operator ==(no_case_iter lhs,no_case_iter rhs)
```

AST · строки 1595–1598

```
1597 Возвращает lhs.it_ == rhs.it_ && lhs.idx_ == rhs.idx_
```

<a id="sym-1717696"></a>

## boost::parser::detail::no_case_iter::fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1607 · function

```
void boost::parser::detail::no_case_iter::fold()
```

AST · строки 1607–1618

```
1609 Записывает в idx_ значение 0
1610 Если (it_ == last_)
1611   Записывает в folded_[0] значение 0
1612   Записывает в last_idx_ значение 1
1613   Завершает вызов без значения
1615 Объявляет — auto const folded_last = detail::case_fold(*it_, folded_.begin());
1617 Записывает в last_idx_ значение int(folded_last - folded_.begin())
```

<a id="sym-1717697"></a>

## boost::parser::detail::case_fold_view::case_fold_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1633 · function

```
boost::parser::detail::case_fold_view::case_fold_view(V base)
```

AST · строки 1633–1633

```
1633 Инициализирует — : base_(std::move(base))
1633 Пустое тело функции.
```

<a id="sym-1717698"></a>

## boost::parser::detail::case_fold_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1635 · function

```
iterator boost::parser::detail::case_fold_view::begin() const
```

AST · строки 1635–1639

```
1637 Возвращает iterator( text::detail::begin(base_), text::detail::end(base_))
```

<a id="sym-1717699"></a>

## boost::parser::detail::case_fold_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1640 · function

```
auto boost::parser::detail::case_fold_view::end() const
```

Возвращает результат text::detail::end с аргументами base_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1640–1640

```
1640 Возвращает text::detail::end(base_)
```

<a id="sym-1717700"></a>

## boost::parser::detail::apply_symbol_table_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1657 · function

```
void boost::parser::detail::apply_symbol_table_operations(std::vector<std::pair<std::string,T>> & initial_elements,std::vector<symbol_table_operation<T>> & pending_operations)
```

AST · строки 1657–1693

```
1661 Объявляет — auto lower_bound = [&initial_elements](std::string const & str) { return std::lower_bound( initial_elements.begin(), initial_elements.end(), str, [](auto const & a, auto b) { return a.first < b; }); };
1671 Перебор — for (auto & op : pending_operations)
1672   Если (op.kind_ == symbol_table_op::insert)
1673     Объявляет — auto it = lower_bound(op.key_);
1674     Если (it == initial_elements.end() || it->first != op.key_)
1676       Вызывает initial_elements.insert( it, std::pair<std::string, T>( std::move(op.key_), std::move(*op.value_)))
1680     Иначе
1681       Записывает в it->second значение std::move(*op.value_)
1683   Иначе
1683     Если (op.kind_ == symbol_table_op::erase)
1684       Объявляет — auto it = lower_bound(op.key_);
1685       Если (it != initial_elements.end() && it->first == op.key_)
1686         Вызывает initial_elements.erase(it)
1687     Иначе
1688       Вызывает initial_elements.clear()
1692 Вызывает pending_operations.clear()
```

<a id="sym-1717701"></a>

## boost::parser::detail::apply_symbol_table_operations::__anone2b47ce90402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1661 · function

```
boost::parser::detail::apply_symbol_table_operations::__anone2b47ce90402(std::string const & str)
```

Лямбда AST · строки 1661–1669

```
1661 Захват лямбды — [&initial_elements]
1662 Возвращает std::lower_bound( initial_elements.begin(), initial_elements.end(), str, [](auto const & a, auto b) { return a.first < b; })
```

<a id="sym-1717702"></a>

## boost::parser::detail::apply_symbol_table_operations::__anone2b47ce90402::__anone2b47ce90502

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1666 · function

```
boost::parser::detail::apply_symbol_table_operations::__anone2b47ce90402::__anone2b47ce90502(auto const & a, auto b)
```

Лямбда AST · строки 1666–1668

```
1666 Захват лямбды — []
1667 Возвращает a.first < b
```

<a id="sym-1717703"></a>

## boost::parser::detail::get_trie

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1696 · function

```
auto boost::parser::detail::get_trie(Context const & context,symbol_parser<T> const & sym_parser)
```

AST · строки 1696–1734

```
1699 Операция — using trie_t = text::trie_map<std::vector<char32_t>, T>;
1700 Операция — using result_type = std::pair<trie_t &, bool>;
1701 Объявляет — symbol_table_tries_t & symbol_table_tries = *context.symbol_table_tries_;
1704 Объявляет — auto & [any, has_case_folded] = symbol_table_tries[(void *)&sym_parser.ref()];
1707 Объявляет — bool const needs_case_folded = context.no_case_depth_;
1709 Если (!any.has_value())
1710   Записывает в any значение trie_t{}
1711   Записывает в has_case_folded значение false
1712   Объявляет — trie_t & trie = *std::any_cast<trie_t>(&any);
1713   Перебор — for (auto const & e : sym_parser.initial_elements())
1714     Вызывает trie.insert(e.first | text::as_utf32, e.second)
1715     Если (needs_case_folded)
1716       Вызывает trie.insert( case_fold_view(e.first | text::as_utf32), e.second)
1718       Записывает в has_case_folded значение true
1721   Возвращает result_type(trie, has_case_folded)
1722 Иначе
1723   Объявляет — trie_t & trie = *std::any_cast<trie_t>(&any);
1724   Если (needs_case_folded && !has_case_folded)
1725     Объявляет — trie_t new_trie = trie;
1726     Перебор — for (auto && [key, value] : trie)
1727       Вызывает new_trie.insert( case_fold_view(key | text::as_utf32), value)
1730     Вызывает std::swap(new_trie, trie)
1732   Возвращает result_type(trie, has_case_folded)
```

<a id="sym-1717704"></a>

## boost::parser::detail::get_pending_symtab_ops

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1737 · function

```
decltype(auto) boost::parser::detail::get_pending_symtab_ops(Context const & context,symbol_parser<T> const & sym_parser)
```

AST · строки 1737–1758

```
1740 Объявляет — void const * ptr = static_cast<void const *>(&sym_parser);
1741 Объявляет — auto & entry = (*context.pending_symbol_table_operations_)[ptr];
1742 Объявляет — std::vector<detail::symbol_table_operation<T>> * retval = nullptr;
1743 Если (entry.visit_)
1744   Записывает в retval значение std::any_cast< std::vector<detail::symbol_table_operation<T>>>( &entry.ops_)
1747 Иначе
1748   Записывает в entry.ops_ значение std::vector<detail::symbol_table_operation<T>>{}
1749   Записывает в retval значение std::any_cast< std::vector<detail::symbol_table_operation<T>>>( &entry.ops_)
1752   Записывает в entry.visit_ значение [&sym_parser, ops_ptr = retval] { detail::apply_symbol_table_operations( sym_parser.initial_elements_, *ops_ptr); }
1757 Возвращает *retval
```

<a id="sym-1717705"></a>

## boost::parser::detail::get_pending_symtab_ops::__anone2b47ce90602

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1752 · function

```
boost::parser::detail::get_pending_symtab_ops::__anone2b47ce90602
```

Лямбда AST · строки 1752–1755

```
1752 Захват лямбды — [&sym_parser, ops_ptr = retval]
1753 Вызывает detail::apply_symbol_table_operations( sym_parser.initial_elements_, *ops_ptr)
```

<a id="sym-1717706"></a>

## boost::parser::detail::char_range::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1783 · function

```
bool boost::parser::detail::char_range::contains(T c_,Context const & context) const
```

AST · строки 1783–1826

```
1785 Если (SortedUTF32)
1786   Возвращает std::binary_search(chars_.begin(), chars_.end(), c_)
1789 Если (context.no_case_depth_)
1790   Объявляет — case_fold_array_t folded;
1791   Объявляет — auto folded_last = detail::case_fold(c_, folded.begin());
1792   Если (std::is_same_v<T, char32_t>)
1793     Объявляет — auto const cps = chars_ | text::as_utf32;
1794     Объявляет — auto chars_first = no_case_iter(cps.begin(), cps.end());
1795     Объявляет — auto chars_last = cps.end();
1796     Объявляет — auto result = text::search( chars_first, chars_last, folded.begin(), folded_last);
1801     Возвращает !result.empty()
1802   Иначе
1803     Объявляет — auto chars_first = no_case_iter(chars_.begin(), chars_.end());
1805     Объявляет — auto chars_last = chars_.end();
1806     Объявляет — auto result = text::search( chars_first, chars_last, folded.begin(), folded_last);
1811     Возвращает !result.empty()
1813 Иначе
1814   Если (std::is_same_v<T, char32_t>)
1815     Объявляет — auto const cps = chars_ | text::as_utf32;
1816     Возвращает text::find(cps.begin(), cps.end(), c_) != cps.end()
1818   Иначе
1819     Операция — using element_type = remove_cv_ref_t<decltype(*chars_.begin())>;
1821     Объявляет — element_type const c = c_;
1822     Возвращает text::find(chars_.begin(), chars_.end(), c) != chars_.end()
```

<a id="sym-1717707"></a>

## boost::parser::detail::make_char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1832 · function

```
auto boost::parser::detail::make_char_range(Iter first,Sentinel last)
```

AST · строки 1832–1836

```
1834 Возвращает char_range<Iter, Sentinel, SortedUTF32>{ BOOST_PARSER_SUBRANGE<Iter, Sentinel>{first, last}}
```

<a id="sym-1717708"></a>

## boost::parser::detail::make_char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1839 · function

```
auto boost::parser::detail::make_char_range(R && r)
```

AST · строки 1839–1848

```
1841 Если (std::is_pointer_v<remove_cv_ref_t<R>>)
1842   Возвращает detail::make_char_range<SortedUTF32>( r, text::null_sentinel)
1844 Иначе
1845   Возвращает detail::make_char_range<SortedUTF32>( text::detail::begin(r), text::detail::end(r))
```

<a id="sym-1717709"></a>

## boost::parser::detail::no_case_aware_compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1851 · function

```
auto boost::parser::detail::no_case_aware_compare(Context const & context)
```

AST · строки 1851–1864

```
1853 Возвращает [no_case = context.no_case_depth_](char32_t a, char32_t b) { if (no_case) { case_fold_array_t folded_a = {0, 0, 0}; detail::case_fold(a, folded_a.begin()); case_fold_array_t folded_b = {0, 0, 0}; detail::case_fold(b, folded_b.begin()); return Equal ? folded_a == folded_b : folded_a < folded_b; } else { return Equal ? a == b : a < b; } }
```

<a id="sym-1717710"></a>

## boost::parser::detail::no_case_aware_compare::__anone2b47ce90702

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1853 · function

```
boost::parser::detail::no_case_aware_compare::__anone2b47ce90702(char32_t a, char32_t b)
```

Лямбда AST · строки 1853–1863

```
1853 Захват лямбды — [no_case = context.no_case_depth_]
1854 Если (no_case)
1855   Объявляет — case_fold_array_t folded_a = {0, 0, 0};
1856   Вызывает detail::case_fold(a, folded_a.begin())
1857   Объявляет — case_fold_array_t folded_b = {0, 0, 0};
1858   Вызывает detail::case_fold(b, folded_b.begin())
1859   Возвращает Equal ? folded_a == folded_b : folded_a < folded_b
1860 Иначе
1861   Возвращает Equal ? a == b : a < b
```

<a id="sym-1717711"></a>

## boost::parser::detail::unequal_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1882 · function

```
bool boost::parser::detail::unequal_impl::call(Context const & context,CharType c,Expected const & expected)
```

AST · строки 1882–1895

```
1884 Объявляет — auto resolved = detail::resolve(context, expected);
1885 Если (is_detected_v< eq_comparable, CharType, decltype(resolved)>)
1889   Объявляет — auto const compare = detail::no_case_aware_compare<true>(context);
1891   Возвращает !compare(c, resolved)
1892 Иначе
1893   Возвращает !resolved.contains(c, context)
```

<a id="sym-1717712"></a>

## boost::parser::detail::unequal_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1902 · function

```
bool boost::parser::detail::unequal_impl::call(Context const & context,CharType c,Expected expected)
```

AST · строки 1902–1907

```
1905 Возвращает !detail::no_case_aware_compare<true>(context)( c, expected)
```

<a id="sym-1717713"></a>

## boost::parser::detail::unequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1911 · function

```
bool boost::parser::detail::unequal(Context const & context,CharType c,Expected expected)
```

AST · строки 1911–1915

```
1913 Возвращает unequal_impl<Context, CharType, Expected>::call( context, c, expected)
```

<a id="sym-1717714"></a>

## boost::parser::detail::unequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1922 · function

```
bool boost::parser::detail::unequal(Context const & context,CharType c,char_pair<LoType,HiType> const & expected)
```

AST · строки 1922–1939

```
1927 Объявляет — auto const less = detail::no_case_aware_compare<false>(context);
1929 Объявляет — auto lo = detail::resolve(context, expected.lo_);
1930 Если (less(c, lo))
1931   Возвращает true
1934 Объявляет — auto hi = detail::resolve(context, expected.hi_);
1935 Если (less(hi, c))
1936   Возвращает true
1938 Возвращает false
```

<a id="sym-1717715"></a>

## boost::parser::detail::unequal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1942 · function

```
bool boost::parser::detail::unequal(Context const &,CharType,nope)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1942–1945

```
1944 Возвращает false
```

<a id="sym-1717716"></a>

## boost::parser::detail::make_from_tuple_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1953 · function

```
decltype(T (parser::get (std::move (tup),llong<Is>{})...)) boost::parser::detail::make_from_tuple_impl(Tuple && tup,std::integer_sequence<int,Is...>)
```

AST · строки 1953–1957

```
1956 Возвращает T(parser::get(std::move(tup), llong<Is>{})...)
```

<a id="sym-1717717"></a>

## boost::parser::detail::make_from_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1960 · function

```
decltype(detail::make_from_tuple_impl<T> (std::move (tup),std::make_integer_sequence<int,tuple_size_<tuple<Args...>>> ())) boost::parser::detail::make_from_tuple(tuple<Args...> && tup)
```

AST · строки 1960–1968

```
1965 Возвращает detail::make_from_tuple_impl<T>( std::move(tup), std::make_integer_sequence<int, tuple_size_<tuple<Args...>>>())
```

<a id="sym-1717718"></a>

## boost::parser::detail::move_back_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 1981 · function

```
void boost::parser::detail::move_back_impl(Container & c,U && x)
```

AST · строки 1981–2025

```
1983 Операция — using just_t = range_value_t<Container>;
1984 Операция — using just_u = remove_cv_ref_t<U>;
1985 Если (needs_transcoding_to_utf8<Container, U>)
1986   Объявляет — char32_t cps[1] = {(char32_t)x};
1987   Объявляет — auto const r = cps | text::as_utf8;
1988   Вызывает c.insert(c.end(), r.begin(), r.end())
1989 Иначе
1989   Если (std::is_convertible_v<just_u &&, just_t>)
1990     Вызывает detail::insert(c, std::move(x))
1991   Иначе
1991     Если ( !is_tuple<just_t>::value && is_tuple<just_u>::value && std::is_aggregate_v<just_t> && !is_detected_v<insertable, Container, just_u &&> && is_struct_assignable_v<just_t, just_u>)
1996       Объявляет — auto int_seq = std::make_integer_sequence<int, tuple_size_<just_u>>();
1998       Вызывает detail::insert( c, detail::tuple_to_aggregate<just_t>(std::move(x), int_seq))
2001     Иначе
2001       Если ( is_tuple<just_t>::value && !is_tuple<just_u>::value && std::is_aggregate_v<just_u> && !is_detected_v<insertable, Container, just_u &&> && is_tuple_assignable_v<just_t, just_u>)
2006         Объявляет — just_t t;
2007         Объявляет — auto tie = detail::tie_aggregate(x);
2008         Вызывает detail::aggregate_to_tuple( t, tie, std::make_integer_sequence<int, tuple_size_<just_t>>())
2012         Вызывает detail::insert(c, std::move(t))
2013       Иначе
2013         Если (is_constructible_from_tuple_v< just_t, just_u>)
2016           Вызывает detail::insert( c, detail::make_from_tuple<just_t>(std::move(x)))
2018         Иначе
2019           Операция — static_assert( sizeof(U) && false, "Could not insert value into container, by: just inserting " "it; doing tuple -> aggregate or aggregate -> tuple " "conversions; or tuple -> class type construction.");
```

<a id="sym-1717719"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2028 · function

```
void boost::parser::detail::move_back(Container & c,T && x,bool gen_attrs)
```

AST · строки 2028–2033

```
2030 Если (!gen_attrs)
2031   Завершает вызов без значения
2032 Вызывает detail::move_back_impl(c, std::move(x))
```

<a id="sym-1717720"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2036 · function

```
void boost::parser::detail::move_back(Container & c,Container & x,bool gen_attrs)
```

AST · строки 2036–2041

```
2038 Если (!gen_attrs)
2039   Завершает вызов без значения
2040 Вызывает c.insert(c.end(), x.begin(), x.end())
```

<a id="sym-1717721"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2045 · function

```
void boost::parser::detail::move_back(Container & c,std::optional<Container> && x,bool gen_attrs)
```

AST · строки 2045–2050

```
2047 Если (!gen_attrs || !x)
2048   Завершает вызов без значения
2049 Вызывает c.insert(c.end(), x->begin(), x->end())
```

<a id="sym-1717722"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2054 · function

```
void boost::parser::detail::move_back(Container & c,std::optional<T> & x,bool gen_attrs)
```

AST · строки 2054–2059

```
2056 Если (!gen_attrs || !x)
2057   Завершает вызов без значения
2058 Вызывает detail::move_back_impl(c, std::move(*x))
```

<a id="sym-1717723"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2066 · function

```
void boost::parser::detail::move_back(Container & c,std::optional<T> && x,bool gen_attrs)
```

AST · строки 2066–2071

```
2068 Если (!gen_attrs || !x)
2069   Завершает вызов без значения
2070 Вызывает detail::move_back_impl(c, std::move(*x))
```

<a id="sym-1717724"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2073 · function

```
void boost::parser::detail::move_back(nope,nope,bool gen_attrs)
```

AST · строки 2073–2073

```
2073 Пустое тело функции.
```

<a id="sym-1717725"></a>

## boost::parser::detail::move_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2076 · function

```
void boost::parser::detail::move_back(Container & c,nope,bool gen_attrs)
```

AST · строки 2076–2077

```
2077 Пустое тело функции.
```

<a id="sym-1717726"></a>

## boost::parser::detail::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2087 · function

```
void boost::parser::detail::assign(T & t,U && u)
```

AST · строки 2087–2131

```
2089 Операция — using just_t = remove_cv_ref_t<T>;
2090 Операция — using just_u = remove_cv_ref_t<U>;
2091 Если (is_move_assignable_v<just_u, just_t>)
2092   Операция — static_assert( (!std::is_same_v<just_t, std::string> || !std::is_arithmetic_v<just_u>), "std::string is assignable from a char.  Due to implicit " "conversions among arithmetic types, any arithmetic type " "(like int or double) is assignable to std::string.  This " "is almost certainly not what you meant to write, so " "Boost.Parser disallows it.  If you want to do this, write " "a semantic action and do it explicitly.");
2101   Записывает в t значение std::move(u)
2102 Иначе
2102   Если ( !is_tuple<just_t>::value && is_tuple<just_u>::value && std::is_aggregate_v<just_t> && !std::is_convertible_v<just_u &&, just_t> && is_struct_assignable_v<just_t, just_u>)
2107     Объявляет — auto int_seq = std::make_integer_sequence<int, tuple_size_<just_u>>();
2109     Записывает в t значение detail::tuple_to_aggregate<just_t>(std::move(u), int_seq)
2110   Иначе
2110     Если ( is_tuple<just_t>::value && !is_tuple<just_u>::value && std::is_aggregate_v<just_u> && !std::is_convertible_v<just_u &&, just_t> && is_tuple_assignable_v<just_t, just_u>)
2115       Объявляет — auto tie = detail::tie_aggregate(u);
2116       Вызывает detail::aggregate_to_tuple( t, tie, std::make_integer_sequence<int, tuple_size_<just_t>>())
2120     Иначе
2120       Если (is_constructible_from_tuple_v< just_t, just_u>)
2123         Записывает в t значение detail::make_from_tuple<just_t>(std::move(u))
2124       Иначе
2125         Операция — static_assert( sizeof(T) && false, "Could not assign value, by: just assigning it; doing tuple " "-> aggregate or aggregate -> tuple conversions; or tuple " "-> class type construction.");
```

<a id="sym-1717727"></a>

## boost::parser::detail::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2134 · function

```
void boost::parser::detail::assign(T &,nope)
```

AST · строки 2134–2135

```
2135 Пустое тело функции.
```

<a id="sym-1717728"></a>

## boost::parser::detail::assign_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2138 · function

```
void boost::parser::detail::assign_copy(T & t,U const & u)
```

Выполняет присваивание t из u. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2138–2141

```
2140 Записывает в t значение u
```

<a id="sym-1717729"></a>

## boost::parser::detail::assign_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2144 · function

```
void boost::parser::detail::assign_copy(T &,nope)
```

AST · строки 2144–2145

```
2145 Пустое тело функции.
```

<a id="sym-1717730"></a>

## boost::parser::detail::apply_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2154 · function

```
void boost::parser::detail::apply_parser(Parser const & parser,Iter & first,Sentinel last,Context const & context,SkipParser const & skip,flags flags,bool & success,std::optional<std::variant<T...>> & retval)
```

AST · строки 2154–2178

```
2164 Операция — using attr_t = decltype(parser.call( first, last, context, skip, flags, success));
2166 Если (std::is_same< attr_t, std::optional<std::variant<T...>>>{})
2169   Вызывает parser.call(first, last, context, skip, flags, success, retval)
2170 Иначе
2170   Если (is_nope_v<attr_t>)
2171     Вызывает parser.call(first, last, context, skip, flags, success)
2172   Иначе
2173     Объявляет — auto attr = parser.call(first, last, context, skip, flags, success);
2175     Если (success)
2176       Вызывает detail::assign(retval, std::variant<T...>(std::move(attr)))
```

<a id="sym-1717731"></a>

## boost::parser::detail::apply_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2187 · function

```
void boost::parser::detail::apply_parser(Parser const & parser,Iter & first,Sentinel last,Context const & context,SkipParser const & skip,flags flags,bool & success,std::variant<T...> & retval)
```

AST · строки 2187–2200

```
2197 Объявляет — auto attr = parser.call(first, last, context, skip, flags, success);
2198 Если (success)
2199   Вызывает detail::assign(retval, std::move(attr))
```

<a id="sym-1717732"></a>

## boost::parser::detail::apply_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2209 · function

```
void boost::parser::detail::apply_parser(Parser const & parser,Iter & first,Sentinel last,Context const & context,SkipParser const & skip,flags flags,bool & success,std::optional<T> & retval)
```

AST · строки 2209–2222

```
2219 Объявляет — auto attr = parser.call(first, last, context, skip, flags, success);
2220 Если (success)
2221   Вызывает detail::assign(retval, std::move(attr))
```

<a id="sym-1717733"></a>

## boost::parser::detail::apply_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2231 · function

```
void boost::parser::detail::apply_parser(Parser const & parser,Iter & first,Sentinel last,Context const & context,SkipParser const & skip,flags flags,bool & success,Attribute & retval)
```

Передаёт управление parser.call с аргументами first, last, context, skip, flags, success, retval. Сам вызов записан как отдельная инструкция.

AST · строки 2231–2242

```
2241 Вызывает parser.call(first, last, context, skip, flags, success, retval)
```

<a id="sym-1717734"></a>

## boost::parser::detail::has_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2249 · prototype

```
auto boost::parser::detail::has_attribute(Iter first,Sentinel last,Parser parser)
```

[Разбор связанной реализации](symbols-1719.md#sym-1718072)

<a id="sym-1717735"></a>

## boost::parser::detail::scoped_base_assign::scoped_base_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2254 · function

```
boost::parser::detail::scoped_base_assign::scoped_base_assign(BaseIter & base,Iter & it)
```

AST · строки 2254–2256

```
2254 Инициализирует — : base_(base), it_(it)
2256 Пустое тело функции.
```

<a id="sym-1717736"></a>

## boost::parser::detail::scoped_base_assign::~scoped_base_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2257 · function

```
boost::parser::detail::scoped_base_assign::~scoped_base_assign()
```

AST · строки 2257–2257

```
2257 Записывает в base_ значение it_.base()
```

<a id="sym-1717737"></a>

## boost::parser::detail::scoped_apply_pending_symbol_table_operations::scoped_apply_pending_symbol_table_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2279 · function

```
boost::parser::detail::scoped_apply_pending_symbol_table_operations::scoped_apply_pending_symbol_table_operations(pending_symbol_table_operations_t & pending_ops)
```

AST · строки 2279–2282

```
2280 Инициализирует — : pending_ops_(pending_ops)
2282 Пустое тело функции.
```

<a id="sym-1717738"></a>

## boost::parser::detail::scoped_apply_pending_symbol_table_operations::~scoped_apply_pending_symbol_table_operations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2284 · function

```
boost::parser::detail::scoped_apply_pending_symbol_table_operations::~scoped_apply_pending_symbol_table_operations()
```

AST · строки 2284–2289

```
2286 Перебор — for (auto & [_, entry] : pending_ops_)
2287   Вызывает entry.visit_()
```

<a id="sym-1717739"></a>

## boost::parser::detail::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2301 · function

```
bool boost::parser::detail::parse_impl(Iter & first,Sentinel last,Parser const & parser,ErrorHandler const & error_handler,Attr & attr)
```

AST · строки 2301–2346

```
2308 Объявляет — auto const initial_first = first;
2309 Объявляет — bool success = true;
2310 Объявляет — int trace_indent = 0;
2311 Объявляет — detail::symbol_table_tries_t symbol_table_tries;
2312 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
2313 Объявляет — scoped_apply_pending_symbol_table_operations apply_pending( pending_symbol_table_operations);
2315 Объявляет — auto context = detail::make_context<Debug, false>( first, last, success, trace_indent, error_handler, parser.globals_, symbol_table_tries, pending_symbol_table_operations);
2324 Объявляет — auto const flags = Debug ? detail::enable_trace(detail::flags::gen_attrs) : detail::flags::gen_attrs;
2327 Защищённый блок — try
2328   Вызывает parser( first, last, context, detail::null_parser{}, flags, success, attr)
2336   Если (Debug)
2337     Вызывает detail::final_trace(context, flags, attr)
2338   Возвращает success
2339   Обработчик исключения — catch (parse_error<Iter> const & e)
2340     Если (error_handler(initial_first, last, e) == error_handler_result::rethrow)
2342       Выбрасывает исключение — throw;
2344     Возвращает false
```

<a id="sym-1717740"></a>

## boost::parser::detail::parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2354 · function

```
auto boost::parser::detail::parse_impl(Iter & first,Sentinel last,Parser const & parser,ErrorHandler const & error_handler)
```

AST · строки 2354–2401

```
2360 Объявляет — auto const initial_first = first;
2361 Объявляет — bool success = true;
2362 Объявляет — int trace_indent = 0;
2363 Объявляет — detail::symbol_table_tries_t symbol_table_tries;
2364 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
2365 Объявляет — scoped_apply_pending_symbol_table_operations apply_pending( pending_symbol_table_operations);
2367 Объявляет — auto context = detail::make_context<Debug, false>( first, last, success, trace_indent, error_handler, parser.globals_, symbol_table_tries, pending_symbol_table_operations);
2376 Объявляет — auto const flags = Debug ? detail::enable_trace(detail::flags::gen_attrs) : detail::flags::gen_attrs;
2379 Операция — using attr_t = typename detail::attribute_impl< BOOST_PARSER_SUBRANGE<std::remove_const_t<Iter>, Sentinel>, Parser>::type;
2382 Защищённый блок — try
2383   Объявляет — attr_t attr_ = parser( first, last, context, detail::null_parser{}, flags, success);
2390   Если (Debug)
2391     Вызывает detail::final_trace(context, flags, nope{})
2392   Возвращает detail::make_parse_result(attr_, success)
2393   Обработчик исключения — catch (parse_error<Iter> const & e)
2394     Если (error_handler(initial_first, last, e) == error_handler_result::rethrow)
2396       Выбрасывает исключение — throw;
2398     Объявляет — attr_t attr_{};
2399     Возвращает detail::make_parse_result(attr_, false)
```

<a id="sym-1717741"></a>

## boost::parser::detail::callback_parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2410 · function

```
bool boost::parser::detail::callback_parse_impl(Iter & first,Sentinel last,Parser const & parser,ErrorHandler const & error_handler,Callbacks const & callbacks)
```

AST · строки 2410–2455

```
2417 Объявляет — auto const initial_first = first;
2418 Объявляет — bool success = true;
2419 Объявляет — int trace_indent = 0;
2420 Объявляет — detail::symbol_table_tries_t symbol_table_tries;
2421 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
2422 Объявляет — scoped_apply_pending_symbol_table_operations apply_pending( pending_symbol_table_operations);
2424 Объявляет — auto context = detail::make_context<Debug, true>( first, last, success, trace_indent, error_handler, callbacks, parser.globals_, symbol_table_tries, pending_symbol_table_operations);
2434 Объявляет — auto const flags = Debug ? detail::enable_trace(detail::flags::gen_attrs) : detail::flags::gen_attrs;
2437 Защищённый блок — try
2438   Вызывает parser( first, last, context, detail::null_parser{}, flags, success)
2445   Если (Debug)
2446     Вызывает detail::final_trace(context, flags, nope{})
2447   Возвращает success
2448   Обработчик исключения — catch (parse_error<Iter> const & e)
2449     Если (error_handler(initial_first, last, e) == error_handler_result::rethrow)
2451       Выбрасывает исключение — throw;
2453     Возвращает false
```

<a id="sym-1717742"></a>

## boost::parser::detail::skip_parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2465 · function

```
bool boost::parser::detail::skip_parse_impl(Iter & first,Sentinel last,Parser const & parser,SkipParser const & skip,ErrorHandler const & error_handler,Attr & attr)
```

AST · строки 2465–2506

```
2473 Объявляет — auto const initial_first = first;
2474 Объявляет — bool success = true;
2475 Объявляет — int trace_indent = 0;
2476 Объявляет — detail::symbol_table_tries_t symbol_table_tries;
2477 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
2478 Объявляет — scoped_apply_pending_symbol_table_operations apply_pending( pending_symbol_table_operations);
2480 Объявляет — auto context = detail::make_context<Debug, false>( first, last, success, trace_indent, error_handler, parser.globals_, symbol_table_tries, pending_symbol_table_operations);
2489 Объявляет — auto const flags = Debug ? detail::enable_trace(detail::default_flags()) : detail::default_flags();
2492 Вызывает detail::skip(first, last, skip, flags)
2493 Защищённый блок — try
2494   Вызывает parser(first, last, context, skip, flags, success, attr)
2495   Вызывает detail::skip(first, last, skip, flags)
2496   Если (Debug)
2497     Вызывает detail::final_trace(context, flags, attr)
2498   Возвращает success
2499   Обработчик исключения — catch (parse_error<Iter> const & e)
2500     Если (error_handler(initial_first, last, e) == error_handler_result::rethrow)
2502       Выбрасывает исключение — throw;
2504     Возвращает false
```

<a id="sym-1717743"></a>

## boost::parser::detail::skip_parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2515 · function

```
auto boost::parser::detail::skip_parse_impl(Iter & first,Sentinel last,Parser const & parser,SkipParser const & skip,ErrorHandler const & error_handler)
```

AST · строки 2515–2560

```
2522 Объявляет — auto const initial_first = first;
2523 Объявляет — bool success = true;
2524 Объявляет — int trace_indent = 0;
2525 Объявляет — detail::symbol_table_tries_t symbol_table_tries;
2526 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
2527 Объявляет — scoped_apply_pending_symbol_table_operations apply_pending( pending_symbol_table_operations);
2529 Объявляет — auto context = detail::make_context<Debug, false>( first, last, success, trace_indent, error_handler, parser.globals_, symbol_table_tries, pending_symbol_table_operations);
2538 Объявляет — auto const flags = Debug ? detail::enable_trace(detail::default_flags()) : detail::default_flags();
2541 Вызывает detail::skip(first, last, skip, flags)
2542 Операция — using attr_t = typename detail::attribute_impl< BOOST_PARSER_SUBRANGE<std::remove_const_t<Iter>, Sentinel>, Parser>::type;
2545 Защищённый блок — try
2546   Объявляет — attr_t attr_ = parser(first, last, context, skip, flags, success);
2548   Вызывает detail::skip(first, last, skip, flags)
2549   Если (Debug)
2550     Вызывает detail::final_trace(context, flags, nope{})
2551   Возвращает detail::make_parse_result(attr_, success)
2552   Обработчик исключения — catch (parse_error<Iter> const & e)
2553     Если (error_handler(initial_first, last, e) == error_handler_result::rethrow)
2555       Выбрасывает исключение — throw;
2557     Объявляет — attr_t attr_{};
2558     Возвращает detail::make_parse_result(attr_, false)
```

<a id="sym-1717744"></a>

## boost::parser::detail::callback_skip_parse_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2570 · function

```
bool boost::parser::detail::callback_skip_parse_impl(Iter & first,Sentinel last,Parser const & parser,SkipParser const & skip,ErrorHandler const & error_handler,Callbacks const & callbacks)
```

AST · строки 2570–2612

```
2578 Объявляет — auto const initial_first = first;
2579 Объявляет — bool success = true;
2580 Объявляет — int trace_indent = 0;
2581 Объявляет — detail::symbol_table_tries_t symbol_table_tries;
2582 Объявляет — pending_symbol_table_operations_t pending_symbol_table_operations;
2583 Объявляет — scoped_apply_pending_symbol_table_operations apply_pending( pending_symbol_table_operations);
2585 Объявляет — auto context = detail::make_context<Debug, true>( first, last, success, trace_indent, error_handler, callbacks, parser.globals_, symbol_table_tries, pending_symbol_table_operations);
2595 Объявляет — auto const flags = Debug ? detail::enable_trace(detail::default_flags()) : detail::default_flags();
2598 Вызывает detail::skip(first, last, skip, flags)
2599 Защищённый блок — try
2600   Вызывает parser(first, last, context, skip, flags, success)
2601   Вызывает detail::skip(first, last, skip, flags)
2602   Если (Debug)
2603     Вызывает detail::final_trace(context, flags, nope{})
2604   Возвращает success
2605   Обработчик исключения — catch (parse_error<Iter> const & e)
2606     Если (error_handler(initial_first, last, e) == error_handler_result::rethrow)
2608       Выбрасывает исключение — throw;
2610     Возвращает false
```

<a id="sym-1717745"></a>

## boost::parser::detail::make_input_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2615 · function

```
auto boost::parser::detail::make_input_subrange(R && r)
```

AST · строки 2615–2649

```
2617 Операция — using r_t = remove_cv_ref_t<R>;
2618 Если (std::is_pointer_v<r_t>)
2619   Операция — using value_type = iter_value_t<r_t>;
2620   Если (std::is_same_v<value_type, char>)
2621     Возвращает BOOST_PARSER_SUBRANGE(r, text::null_sentinel)
2622   Иначе
2623     Возвращает r | text::as_utf32
2625 Иначе
2626   Операция — using value_type = range_value_t<r_t>;
2627   Если (text::detail::is_bounded_array_v<r_t>)
2628     Если (std::is_same_v<value_type, char>)
2629       Объявляет — auto first = detail::text::detail::begin(r);
2630       Объявляет — auto last = detail::text::detail::end(r);
2631       Если (first != last && !*std::prev(last))
2632         Операция — --last
2633       Возвращает BOOST_PARSER_SUBRANGE(first, last)
2634     Иначе
2635       Возвращает r | text::as_utf32
2637   Иначе
2638     Если ( std::is_same_v<value_type, char> && !is_utf8_view<r_t>::value)
2641       Возвращает BOOST_PARSER_SUBRANGE( detail::text::detail::begin(r), detail::text::detail::end(r))
2644     Иначе
2645       Возвращает r | text::as_utf32
```

<a id="sym-1717746"></a>

## boost::parser::detail::make_view_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2652 · function

```
auto boost::parser::detail::make_view_begin(R & r)
```

AST · строки 2652–2659

```
2654 Если (std::is_pointer_v<std::decay_t<R>>)
2655   Возвращает r
2656 Иначе
2657   Возвращает detail::text::detail::begin(r)
```

<a id="sym-1717747"></a>

## boost::parser::detail::make_view_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2662 · function

```
auto boost::parser::detail::make_view_end(R & r)
```

AST · строки 2662–2669

```
2664 Если (std::is_pointer_v<std::decay_t<R>>)
2665   Возвращает text::null_sentinel
2666 Иначе
2667   Возвращает detail::text::detail::end(r)
```

<a id="sym-1717748"></a>

## boost::parser::detail::mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2677 · function

```
std::pair<Iter1,Iter2> boost::parser::detail::mismatch(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2,Pred pred)
```

AST · строки 2677–2691

```
2684 Объявляет — std::pair<Iter1, Iter2> retval{first1, first2};
2685 Цикл с условием — while (retval.first != last1 && retval.second != last2 && pred(*retval.first, *retval.second))
2687   Операция — ++retval.first
2688   Операция — ++retval.second
2690 Возвращает retval
```

<a id="sym-1717749"></a>

## boost::parser::detail::no_case_aware_string_mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2698 · function

```
std::pair<Iter1,Iter2> boost::parser::detail::no_case_aware_string_mismatch(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2,bool no_case)
```

AST · строки 2698–2716

```
2705 Если (no_case)
2706   Объявляет — auto it1 = no_case_iter(first1, last1);
2707   Объявляет — auto it2 = no_case_iter(first2, last2);
2708   Объявляет — auto const mismatch = detail::mismatch( it1, last1, it2, last2, std::equal_to<char32_t>{});
2710   Возвращает std::pair<Iter1, Iter2>{ mismatch.first.base(), mismatch.second.base()}
2712 Иначе
2713   Возвращает detail::mismatch( first1, last1, first2, last2, std::equal_to<char32_t>{})
```

<a id="sym-1717750"></a>

## boost::parser::detail::if_full_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2720 · function

```
std::optional<T> boost::parser::detail::if_full_parse(I & first,S last,std::optional<T> retval)
```

AST · строки 2720–2725

```
2722 Если (first != last)
2723   Записывает в retval значение std::nullopt
2724 Возвращает retval
```

<a id="sym-1717751"></a>

## boost::parser::detail::if_full_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2727 · function

```
bool boost::parser::detail::if_full_parse(I & first,S last,bool retval)
```

AST · строки 2727–2732

```
2729 Если (first != last)
2730   Записывает в retval значение false
2731 Возвращает retval
```

<a id="sym-1717752"></a>

## boost::parser::detail::is_struct_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2737 · prototype

```
auto boost::parser::detail::is_struct_compatible()
```

[Разбор связанной реализации](symbols-1718.md#sym-1717754)

Комментарий исходника

```
The notion of comaptibility is that, given a parser with the
Attribute Tuple, we can parse into Struct instead.
```

<a id="sym-1717753"></a>

## boost::parser::detail::element_compatibility::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2742 · function

```
auto boost::parser::detail::element_compatibility::operator ()(T result,U x) const
```

AST · строки 2742–2774

```
2744 Операция — using struct_elem = remove_cv_ref_t<decltype(parser::get(x, llong<0>{}))>;
2746 Операция — using tuple_elem = remove_cv_ref_t<decltype(parser::get(x, llong<1>{}))>;
2748 Если (!T::value)
2749   Возвращает std::false_type{}
2750 Иначе
2750   Если ( is_optional_v<struct_elem> && is_optional_v<tuple_elem>)
2752     Операция — using struct_opt_type = optional_type<struct_elem>;
2753     Операция — using tuple_opt_type = optional_type<tuple_elem>;
2754     Операция — using retval_t = decltype((*this)( result, detail::hl::make_tuple( std::declval<struct_opt_type &>(), std::declval<tuple_opt_type &>())));
2759     Возвращает retval_t{}
2760   Иначе
2760     Если (std::is_convertible_v< tuple_elem &&, struct_elem>)
2763       Возвращает std::true_type{}
2764     Иначе
2764       Если ( container<struct_elem> && container<tuple_elem>)
2766         Возвращает detail::is_struct_compatible< range_value_t<struct_elem>, range_value_t<tuple_elem>>()
2769       Иначе
2770         Возвращает std::bool_constant<detail::is_struct_compatible< struct_elem, tuple_elem>()>{}
```

<a id="sym-1717754"></a>

## boost::parser::detail::is_struct_compatible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2778 · function

```
auto boost::parser::detail::is_struct_compatible()
```

AST · строки 2778–2793

```
2780 Если ( !std::is_aggregate_v<T> || struct_arity_v<T> != tuple_size_<U>)
2783   Возвращает std::false_type{}
2784 Иначе
2785   Операция — using result_t = decltype(detail::hl::fold_left( detail::hl::zip( detail::tie_aggregate(std::declval<T &>()), std::declval<U &>()), std::true_type{}, element_compatibility{}));
2791   Возвращает result_t{}
```

<a id="sym-1717755"></a>

## boost::parser::detail::parser_attr_or_container_value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2800 · function

```
auto boost::parser::detail::parser_attr_or_container_value_type()
```

AST · строки 2800–2811

```
2802 Если (is_nope_v<ParserAttr>)
2803   Возвращает nope{}
2804 Иначе
2805   Операция — using value_type = range_value_t<GivenContainerAttr>;
2806   Возвращает std::conditional_t< std::is_convertible_v<ParserAttr, value_type>, ParserAttr, value_type>{}
```

<a id="sym-1717756"></a>

## boost::parser::detail::tuple_or_struct_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2819 · function

```
auto boost::parser::detail::tuple_or_struct_size(T && x)
```

AST · строки 2819–2826

```
2821 Если (is_tuple<remove_cv_ref_t<T>>{})
2822   Возвращает hl::size(x)
2823 Иначе
2824   Возвращает llong<struct_arity_v<remove_cv_ref_t<T>>>{}
```

<a id="sym-1717757"></a>

## boost::parser::detail::attr_reset::attr_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2831 · function

```
boost::parser::detail::attr_reset::attr_reset(T & x)
```

AST · строки 2831–2831

```
2831 Инициализирует — : x_(std::addressof(x))
2831 Пустое тело функции.
```

<a id="sym-1717758"></a>

## boost::parser::detail::attr_reset::attr_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2832 · prototype

```
boost::parser::detail::attr_reset::attr_reset(attr_reset const &)
```

Явное объявление · строки 2832–2832

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1717759"></a>

## boost::parser::detail::attr_reset::attr_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2833 · prototype

```
boost::parser::detail::attr_reset::attr_reset(attr_reset &&)
```

Явное объявление · строки 2833–2833

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1717760"></a>

## boost::parser::detail::attr_reset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2834 · prototype

```
attr_reset & boost::parser::detail::attr_reset::operator =(attr_reset const &)
```

Явное объявление · строки 2834–2834

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1717761"></a>

## boost::parser::detail::attr_reset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2835 · prototype

```
attr_reset & boost::parser::detail::attr_reset::operator =(attr_reset &&)
```

Явное объявление · строки 2835–2835

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1717762"></a>

## boost::parser::detail::attr_reset::~attr_reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2836 · function

```
boost::parser::detail::attr_reset::~attr_reset()
```

AST · строки 2836–2840

```
2838 Если (x_)
2839   Записывает в *x_ значение T()
```

<a id="sym-1717763"></a>

## boost::parser::detail::attr_reset::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2842 · function

```
bool boost::parser::detail::attr_reset::operator =(bool b)
```

AST · строки 2842–2847

```
2844 Если (b)
2845   Записывает в x_ значение nullptr
2846 Возвращает b
```

<a id="sym-1717764"></a>

## boost::parser::_val

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2859 · function

```
std::conditional_t<detail::is_nope_v<decltype(* context.val_) >,none,decltype(* context.val_) > boost::parser::_val(Context const & context)
```

AST · строки 2859–2868

```
2864 Если (detail::is_nope_v<decltype(*context.val_)>)
2865   Возвращает none{}
2866 Иначе
2867   Возвращает *context.val_
```

<a id="sym-1717765"></a>

## boost::parser::_attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2871 · function

```
decltype(auto) boost::parser::_attr(Context const & context)
```

AST · строки 2871–2877

```
2873 Если (detail::is_nope_v<decltype(*context.attr_)>)
2874   Возвращает none{}
2875 Иначе
2876   Возвращает *context.attr_
```

<a id="sym-1717766"></a>

## boost::parser::_where

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2880 · function

```
decltype(auto) boost::parser::_where(Context const & context)
```

AST · строки 2880–2883

```
2882 Возвращает *context.where_
```

<a id="sym-1717767"></a>

## boost::parser::_begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2886 · function

```
decltype(auto) boost::parser::_begin(Context const & context)
```

AST · строки 2886–2889

```
2888 Возвращает context.first_
```

<a id="sym-1717768"></a>

## boost::parser::_end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2892 · function

```
decltype(auto) boost::parser::_end(Context const & context)
```

AST · строки 2892–2895

```
2894 Возвращает context.last_
```

<a id="sym-1717769"></a>

## boost::parser::_pass

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2898 · function

```
decltype(auto) boost::parser::_pass(Context const & context)
```

AST · строки 2898–2901

```
2900 Возвращает *context.pass_
```

<a id="sym-1717770"></a>

## boost::parser::_locals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2904 · function

```
decltype(auto) boost::parser::_locals(Context const & context)
```

AST · строки 2904–2910

```
2906 Если (detail::is_nope_v<decltype(*context.locals_)>)
2907   Возвращает none{}
2908 Иначе
2909   Возвращает *context.locals_
```

<a id="sym-1717771"></a>

## boost::parser::_params

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2913 · function

```
decltype(auto) boost::parser::_params(Context const & context)
```

AST · строки 2913–2919

```
2915 Если (detail::is_nope_v<decltype(*context.params_)>)
2916   Возвращает none{}
2917 Иначе
2918   Возвращает *context.params_
```

<a id="sym-1717772"></a>

## boost::parser::_globals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2922 · function

```
decltype(auto) boost::parser::_globals(Context const & context)
```

AST · строки 2922–2928

```
2924 Если (detail::is_nope_v<decltype(*context.globals_)>)
2925   Возвращает none{}
2926 Иначе
2927   Возвращает *context.globals_
```

<a id="sym-1717773"></a>

## boost::parser::_no_case

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2931 · function

```
decltype(auto) boost::parser::_no_case(Context const & context)
```

AST · строки 2931–2934

```
2933 Возвращает context.no_case_depth_
```

<a id="sym-1717774"></a>

## boost::parser::_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2937 · function

```
decltype(auto) boost::parser::_error_handler(Context const & context)
```

AST · строки 2937–2940

```
2939 Возвращает *context.error_handler_
```

<a id="sym-1717775"></a>

## boost::parser::_report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2948 · function

```
void boost::parser::_report_error(Context const & context,std::string_view message,I location)
```

Возвращает результат context.error_handler_->diagnose с аргументами  diagnostic_kind::error, message, context, location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2948–2952

```
2950 Возвращает context.error_handler_->diagnose( diagnostic_kind::error, message, context, location)
```

<a id="sym-1717776"></a>

## boost::parser::_report_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2955 · function

```
void boost::parser::_report_error(Context const & context,std::string_view message)
```

Возвращает результат context.error_handler_->diagnose с аргументами  diagnostic_kind::error, message, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2955–2959

```
2957 Возвращает context.error_handler_->diagnose( diagnostic_kind::error, message, context)
```

<a id="sym-1717777"></a>

## boost::parser::_report_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2966 · function

```
void boost::parser::_report_warning(Context const & context,std::string_view message,I location)
```

Возвращает результат context.error_handler_->diagnose с аргументами  diagnostic_kind::warning, message, context, location. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2966–2971

```
2969 Возвращает context.error_handler_->diagnose( diagnostic_kind::warning, message, context, location)
```

<a id="sym-1717778"></a>

## boost::parser::_report_warning

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 2974 · function

```
void boost::parser::_report_warning(Context const & context,std::string_view message)
```

Возвращает результат context.error_handler_->diagnose с аргументами  diagnostic_kind::warning, message, context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2974–2978

```
2976 Возвращает context.error_handler_->diagnose( diagnostic_kind::warning, message, context)
```

<a id="sym-1717779"></a>

## boost::parser::repeat_parser::repeat_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3002 · function

```
boost::parser::repeat_parser::repeat_parser(Parser parser,MinType _min,MaxType _max,DelimiterParser delimiter_parser=DelimiterParser{})
```

AST · строки 3002–3011

```
3006 Инициализирует — : parser_(parser), delimiter_parser_(delimiter_parser), min_(_min), max_(_max)
3011 Пустое тело функции.
```

<a id="sym-1717780"></a>

## boost::parser::repeat_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3018 · function

```
auto boost::parser::repeat_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 3018–3031

```
3026 Операция — using attr_t = decltype(parser_.call( first, last, context, skip, flags, success));
3028 Объявляет — auto retval = detail::make_sequence_of<attr_t>();
3029 Вызывает call(first, last, context, skip, flags, success, retval)
3030 Возвращает retval
```

<a id="sym-1717781"></a>

## boost::parser::repeat_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3039 · function

```
void boost::parser::repeat_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 3039–3133

```
3048 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, detail::in_apply_parser(flags) ? detail::disable_trace(flags) : flags, retval);
3057 Если (detail::is_optional_v<Attribute>)
3058   Объявляет — detail::optional_type<Attribute> attr;
3059   Вызывает detail::apply_parser( *this, first, last, context, skip, detail::set_in_apply_parser(flags), success, attr)
3068   Если (success)
3069     Записывает в retval значение std::move(attr)
3070 Иначе
3071   Операция — using attr_t = detail::parser_attr_or_container_value_type_v< decltype(parser_.call( first, last, context, skip, flags, success)), Attribute>;
3076   Объявляет — int64_t count = 0;
3078   Цикл — for (int64_t end = detail::resolve(context, min_); count != end; ++count)
3080     Вызывает detail::skip(first, last, skip, flags)
3081     Объявляет — attr_t attr{};
3082     Вызывает parser_.call( first, last, context, skip, flags, success, attr)
3084     Если (!success)
3085       Вызывает detail::assign(retval, Attribute())
3086       Завершает вызов без значения
3088     Вызывает detail::move_back( retval, std::move(attr), detail::gen_attrs(flags))
3092   Объявляет — int64_t const end = detail::resolve(context, max_);
3096   Вызывает BOOST_PARSER_DEBUG_ASSERT( !detail::is_unconditional_eps<Parser>{} || end < Inf)
3099   Цикл — for (; count != end; ++count)
3100     Объявляет — auto const prev_first = first;
3104     Если (!detail::is_nope_v<DelimiterParser>)
3105       Вызывает detail::skip(first, last, skip, flags)
3106       Вызывает delimiter_parser_.call( first, last, context, skip, detail::disable_attrs(flags), success)
3113       Если (!success)
3114         Записывает в success значение true
3115         Записывает в first значение prev_first
3116         Выходит из ближайшего цикла или switch — break;
3120     Вызывает detail::skip(first, last, skip, flags)
3121     Объявляет — attr_t attr{};
3122     Вызывает parser_.call( first, last, context, skip, flags, success, attr)
3124     Если (!success)
3125       Записывает в success значение true
3126       Записывает в first значение prev_first
3127       Выходит из ближайшего цикла или switch — break;
3129     Вызывает detail::move_back( retval, std::move(attr), detail::gen_attrs(flags))
```

<a id="sym-1717782"></a>

## boost::parser::zero_plus_parser::zero_plus_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3145 · function

```
boost::parser::zero_plus_parser::zero_plus_parser(Parser parser)
```

AST · строки 3145–3147

```
3145 Инициализирует — : repeat_parser<Parser>(parser, 0, Inf)
3147 Пустое тело функции.
```

<a id="sym-1717783"></a>

## boost::parser::one_plus_parser::one_plus_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3153 · function

```
boost::parser::one_plus_parser::one_plus_parser(Parser parser)
```

AST · строки 3153–3155

```
3153 Инициализирует — : repeat_parser<Parser>(parser, 1, Inf)
3155 Пустое тело функции.
```

<a id="sym-1717784"></a>

## boost::parser::delimited_seq_parser::delimited_seq_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3161 · function

```
boost::parser::delimited_seq_parser::delimited_seq_parser(Parser parser,DelimiterParser delimiter_parser)
```

AST · строки 3161–3165

```
3162 Инициализирует — : repeat_parser<Parser, DelimiterParser>( parser, 1, Inf, delimiter_parser)
3165 Пустое тело функции.
```

<a id="sym-1717785"></a>

## boost::parser::opt_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3179 · function

```
auto boost::parser::opt_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 3179–3192

```
3187 Операция — using attr_t = decltype(parser_.call( first, last, context, skip, flags, success));
3189 Объявляет — detail::optional_of<attr_t> retval;
3190 Вызывает call(first, last, context, skip, flags, success, retval)
3191 Возвращает retval
```

<a id="sym-1717786"></a>

## boost::parser::opt_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3202 · function

```
void boost::parser::opt_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 3202–3232

```
3212 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
3217 Вызывает detail::skip(first, last, skip, flags)
3221 Если (!detail::gen_attrs(flags))
3222   Вызывает parser_.call(first, last, context, skip, flags, success)
3223   Записывает в success значение true
3224   Завершает вызов без значения
3229 Вызывает parser_.call(first, last, context, skip, flags, success, retval)
3230 Записывает в success значение true
```

<a id="sym-1717787"></a>

## boost::parser::or_parser::or_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3243 · function

```
boost::parser::or_parser::or_parser(ParserTuple parsers)
```

AST · строки 3243–3243

```
3243 Инициализирует — : parsers_(parsers)
3243 Пустое тело функции.
```

<a id="sym-1717788"></a>

## boost::parser::or_parser::use_parser_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3255 · function

```
auto boost::parser::or_parser::use_parser_t::operator ()(Parser const & parser) const
```

AST · строки 3255–3266

```
3257 Вызывает detail::skip(first_, last_, skip_, flags_)
3258 Записывает в success_ значение true
3259 Возвращает parser.call( first_, last_, context_, skip_, flags_, success_)
```

<a id="sym-1717789"></a>

## boost::parser::or_parser::use_parser_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3269 · function

```
void boost::parser::or_parser::use_parser_t::operator ()(Parser const & parser,Attribute & retval) const
```

AST · строки 3269–3283

```
3271 Вызывает detail::skip(first_, last_, skip_, flags_)
3272 Записывает в success_ значение true
3274 Вызывает detail::apply_parser( parser, first_, last_, context_, skip_, flags_, success_, retval)
```

<a id="sym-1717790"></a>

## boost::parser::or_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3300 · function

```
auto boost::parser::or_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 3300–3357

```
3308 Объявляет — use_parser_t<Iter, Sentinel, Context, SkipParser> const use_parser{ first, last, context, skip, flags, success};
3312 Операция — using all_types = decltype(detail::hl::transform(parsers_, use_parser));
3316 Операция — using all_types_wrapped = decltype(detail::hl::transform(all_types{}, detail::wrap{}));
3323 Объявляет — auto append_unique = [](auto result, auto x) { using x_type = typename decltype(x)::type; if constexpr (detail::is_nope_v<x_type>) { return detail::hl::make_pair( detail::hl::first(result), std::true_type{}); } else if constexpr (detail::hl::contains( detail::hl::first(result), x)) { return result; } else { return detail::hl::make_pair( detail::hl::append(detail::hl::first(result), x), detail::hl::second(result)); } };
3337 Операция — using wrapped_unique_types = decltype(detail::hl::fold_left( all_types_wrapped{}, detail::hl::make_pair(tuple<>{}, std::false_type{}), append_unique));
3343 Операция — using unwrapped_types = decltype(detail::hl::make_pair( detail::hl::transform( detail::hl::first(wrapped_unique_types{}), detail::unwrap{}), detail::hl::second(wrapped_unique_types{})));
3352 Операция — using result_t = detail::to_hana_tuple_or_type_t<unwrapped_types>;
3354 Объявляет — result_t retval{};
3355 Вызывает call(first, last, context, skip, flags, success, retval)
3356 Возвращает retval
```

<a id="sym-1717791"></a>

## boost::parser::or_parser::call::__anone2b47ce90802

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3323 · function

```
boost::parser::or_parser::call::__anone2b47ce90802(auto result, auto x)
```

Лямбда AST · строки 3323–3336

```
3323 Захват лямбды — []
3324 Операция — using x_type = typename decltype(x)::type;
3325 Если (detail::is_nope_v<x_type>)
3326   Возвращает detail::hl::make_pair( detail::hl::first(result), std::true_type{})
3328 Иначе
3328   Если (detail::hl::contains( detail::hl::first(result), x))
3330     Возвращает result
3331   Иначе
3332     Возвращает detail::hl::make_pair( detail::hl::append(detail::hl::first(result), x), detail::hl::second(result))
```

<a id="sym-1717792"></a>

## boost::parser::or_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3365 · function

```
void boost::parser::or_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 3365–3402

```
3374 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
3377 Объявляет — use_parser_t<Iter, Sentinel, Context, SkipParser> const use_parser{ first, last, context, skip, flags, success};
3380 Объявляет — bool done = false;
3381 Объявляет — auto try_parser = [prev_first = first, use_parser, &success, flags, &retval, &done](auto const & parser) { if (done) return; if (detail::gen_attrs(flags)) use_parser(parser, retval); else use_parser(parser); if (success) done = true; else use_parser.first_ = prev_first; };
3398 Вызывает detail::hl::for_each(parsers_, try_parser)
3400 Если (!done)
3401   Записывает в success значение false
```

<a id="sym-1717793"></a>

## boost::parser::or_parser::call::__anone2b47ce90902

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3386 · function

```
boost::parser::or_parser::call::__anone2b47ce90902(auto const & parser)
```

Лямбда AST · строки 3386–3397

```
3381 Захват лямбды — [prev_first = first, use_parser, &success, flags, &retval, &done]
3387 Если (done)
3388   Завершает вызов без значения
3389 Если (detail::gen_attrs(flags))
3390   Вызывает use_parser(parser, retval)
3391 Иначе
3392   Вызывает use_parser(parser)
3393 Если (success)
3394   Записывает в done значение true
3395 Иначе
3396   Записывает в use_parser.first_ значение prev_first
```

<a id="sym-1717794"></a>

## boost::parser::or_parser::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3407 · prototype

```
auto boost::parser::or_parser::prepend(parser_interface<Parser> parser) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717919)

<a id="sym-1717795"></a>

## boost::parser::or_parser::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3409 · prototype

```
auto boost::parser::or_parser::append(parser_interface<Parser> parser) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717920)

<a id="sym-1717796"></a>

## boost::parser::perm_parser::perm_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3419 · function

```
boost::parser::perm_parser::perm_parser(ParserTuple parsers)
```

AST · строки 3419–3419

```
3419 Инициализирует — : parsers_(parsers)
3419 Пустое тело функции.
```

<a id="sym-1717797"></a>

## boost::parser::perm_parser::perm_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3420 · function

```
boost::parser::perm_parser::perm_parser(ParserTuple parsers,DelimiterParser delimiter_parser)
```

AST · строки 3420–3423

```
3421 Инициализирует — : parsers_(parsers), delimiter_parser_(delimiter_parser)
3423 Пустое тело функции.
```

<a id="sym-1717798"></a>

## boost::parser::perm_parser::use_parser_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3435 · function

```
auto boost::parser::perm_parser::use_parser_t::operator ()(Parser const & parser) const
```

AST · строки 3435–3446

```
3437 Вызывает detail::skip(first_, last_, skip_, flags_)
3438 Записывает в success_ значение true
3439 Возвращает parser.call( first_, last_, context_, skip_, flags_, success_)
```

<a id="sym-1717799"></a>

## boost::parser::perm_parser::use_parser_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3449 · function

```
void boost::parser::perm_parser::use_parser_t::operator ()(Parser const & parser,Attribute & retval) const
```

AST · строки 3449–3463

```
3451 Вызывает detail::skip(first_, last_, skip_, flags_)
3452 Записывает в success_ значение true
3454 Вызывает detail::apply_parser( parser, first_, last_, context_, skip_, flags_, success_, retval)
```

<a id="sym-1717800"></a>

## boost::parser::perm_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3480 · function

```
auto boost::parser::perm_parser::call(Iter & first_,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 3480–3515

```
3488 Объявляет — Iter first = first_;
3490 Объявляет — use_parser_t<Iter, Sentinel, Context, SkipParser> const use_parser{ first, last, context, skip, flags, success};
3492 Операция — using result_t = decltype(detail::hl::transform(parsers_, use_parser));
3494 Объявляет — result_t retval{};
3496 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first_, last, context, flags, retval);
3499 Вызывает call_impl( first, last, context, skip, flags, success, retval, std::make_integer_sequence< int, detail::tuple_size_<ParserTuple>>{})
3511 Если (success)
3512   Записывает в first_ значение first
3514 Возвращает retval
```

<a id="sym-1717801"></a>

## boost::parser::perm_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3523 · function

```
void boost::parser::perm_parser::call(Iter & first_,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 3523–3613

```
3532 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first_, last, context, flags, retval);
3535 Объявляет — Iter first = first_;
3536 Объявляет — use_parser_t<Iter, Sentinel, Context, SkipParser> const use_parser{ first, last, context, skip, flags, success};
3538 Операция — using result_t = decltype(detail::hl::transform(parsers_, use_parser));
3541 Объявляет — constexpr auto indices = std:: make_integer_sequence<int, detail::tuple_size_<ParserTuple>>{};
3544 Если (detail::is_optional_v<Attribute>)
3545   Объявляет — typename Attribute::value_type attr;
3546   Вызывает call(first, last, context, skip, flags, success, attr)
3547   Если (success)
3548     Вызывает detail::assign(retval, std::move(attr))
3549 Иначе
3549   Если ( detail::is_tuple<Attribute>{} || detail::is_struct_compatible_v<Attribute, result_t>)
3552     Вызывает call_impl( first, last, context, skip, flags, success, retval, indices)
3562     Если (!success)
3563       Вызывает detail::assign(retval, Attribute())
3564   Иначе
3564     Если (detail::is_constructible_from_tuple_v< Attribute, result_t>)
3567       Объявляет — result_t temp_retval{};
3568       Вызывает call_impl( first, last, context, skip, flags, success, temp_retval, indices)
3578       Если (success && detail::gen_attrs(flags))
3579         Вызывает detail::assign( retval, detail::make_from_tuple<Attribute>( std::move(temp_retval)))
3584     Иначе
3585       Ветка препроцессора — #if 0 // TODO Seems incompatible with this parser.
3587         Объявляет — tuple<Attribute> temp_retval{};
3588         Вызывает call_impl( first, last, context, skip, flags, success, temp_retval, indices)
3598         Если (success && detail::gen_attrs(flags))
3599           Вызывает detail::assign( retval, std::move(detail::hl::front(temp_retval)))
3602         Ветка препроцессора — #else
3603           Операция — static_assert( std::is_same_v<Attribute, void> && false, "It looks like you passed an attribute to this permutation " "parser that is not capable of taking the number, or the " "types of values compatible with the ones it produces.");
3611 Если (success)
3612   Записывает в first_ значение first
```

<a id="sym-1717802"></a>

## boost::parser::perm_parser::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3622 · function

```
void boost::parser::perm_parser::call_impl(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,tuple<Ts...> & retval,std::integer_sequence<int,Is...>) const
```

AST · строки 3622–3674

```
3632 Объявляет — std::array<bool, sizeof...(Ts)> used_parsers = {{}};
3636 Объявляет — auto parse_into = [&](int i, auto const & parser, auto & x) { if (used_parsers[i]) return false; detail::skip(first, last, skip, flags); parser.call(first, last, context, skip, flags, success, x); if (success) { used_parsers[i] = true; return true; } success = true; return false; };
3650 Объявляет — bool first_iteration = true;
3651 Объявляет — auto parsed_one = [&](auto) { if constexpr (!detail::is_nope_v<DelimiterParser>) { if (!first_iteration) { detail::skip(first, last, skip, flags); bool local_success = true; delimiter_parser_.call( first, last, context, skip, flags, local_success); if (!local_success) return false; } first_iteration = false; } return ( parse_into( Is, parser::get(parsers_, llong<Is>{}), parser::get(retval, llong<Is>{})) || ...); };
3670 Записывает в success значение (parsed_one(Is) && ...)
3672 Если (!success)
3673   Записывает в retval значение tuple<Ts...>{}
```

<a id="sym-1717803"></a>

## boost::parser::perm_parser::call_impl::__anone2b47ce90a02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3636 · function

```
boost::parser::perm_parser::call_impl::__anone2b47ce90a02(int i, auto const & parser, auto & x)
```

Лямбда AST · строки 3636–3647

```
3636 Захват лямбды — [&]
3637 Если (used_parsers[i])
3638   Возвращает false
3639 Вызывает detail::skip(first, last, skip, flags)
3640 Вызывает parser.call(first, last, context, skip, flags, success, x)
3641 Если (success)
3642   Записывает в used_parsers[i] значение true
3643   Возвращает true
3645 Записывает в success значение true
3646 Возвращает false
```

<a id="sym-1717804"></a>

## boost::parser::perm_parser::call_impl::__anone2b47ce90b02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3651 · function

```
boost::parser::perm_parser::call_impl::__anone2b47ce90b02(auto)
```

Лямбда AST · строки 3651–3669

```
3651 Захват лямбды — [&]
3652 Если (!detail::is_nope_v<DelimiterParser>)
3653   Если (!first_iteration)
3654     Вызывает detail::skip(first, last, skip, flags)
3655     Объявляет — bool local_success = true;
3656     Вызывает delimiter_parser_.call( first, last, context, skip, flags, local_success)
3658     Если (!local_success)
3659       Возвращает false
3661   Записывает в first_iteration значение false
3663 Возвращает ( parse_into( Is, parser::get(parsers_, llong<Is>{}), parser::get(retval, llong<Is>{})) || ...)
```

<a id="sym-1717805"></a>

## boost::parser::perm_parser::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3679 · prototype

```
auto boost::parser::perm_parser::prepend(parser_interface<Parser> parser) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717921)

<a id="sym-1717806"></a>

## boost::parser::perm_parser::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3681 · prototype

```
auto boost::parser::perm_parser::append(parser_interface<Parser> parser) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717922)

<a id="sym-1717807"></a>

## boost::parser::detail::make_default_combining_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3692 · function

```
auto boost::parser::detail::make_default_combining_impl(std::integer_sequence<int,I...>)
```

AST · строки 3692–3695

```
3694 Возвращает hl::make_tuple(((void)I, llong<N>{})...)
```

<a id="sym-1717808"></a>

## boost::parser::detail::make_default_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3697 · function

```
auto boost::parser::detail::make_default_combining(Tuple<Args...>)
```

AST · строки 3697–3701

```
3699 Возвращает detail::make_default_combining_impl<0>( std::make_integer_sequence<int, sizeof...(Args)>())
```

<a id="sym-1717809"></a>

## boost::parser::detail::dummy_use_parser_t::dummy_use_parser_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3718 · function

```
boost::parser::detail::dummy_use_parser_t::dummy_use_parser_t(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success)
```

AST · строки 3718–3731

```
3724 Инициализирует — : first_(first), last_(last), context_(context), skip_(skip), flags_(flags), success_(success)
3731 Пустое тело функции.
```

<a id="sym-1717810"></a>

## boost::parser::detail::dummy_use_parser_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3733 · function

```
auto boost::parser::detail::dummy_use_parser_t::operator ()(Parser const & parser) const
```

Возвращает результат parser.call с аргументами  first_, last_, context_, skip_, flags_, success_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3733–3742

```
3735 Возвращает parser.call( first_, last_, context_, skip_, flags_, success_)
```

<a id="sym-1717811"></a>

## boost::parser::detail::static_assert_merge_attributes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3752 · prototype

```
void boost::parser::detail::static_assert_merge_attributes(tuple<Args...> parsers)
```

[Разбор связанной реализации](symbols-1719.md#sym-1718073)

<a id="sym-1717812"></a>

## boost::parser::detail::make_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3758 · function

```
auto boost::parser::detail::make_combining(tuple<Args...> parsers)
```

AST · строки 3758–3770

```
3760 Если (std::is_same_v<CombiningGroups, merge_t>)
3761   Вызывает detail::static_assert_merge_attributes(parsers)
3762   Возвращает detail::make_default_combining_impl<1>( std::make_integer_sequence<int, sizeof...(Args)>())
3764 Иначе
3764   Если (std::is_same_v<CombiningGroups, separate_t>)
3765     Возвращает detail::make_default_combining_impl<-1>( std::make_integer_sequence<int, sizeof...(Args)>())
3767   Иначе
3768     Возвращает CombiningGroups{}
```

<a id="sym-1717813"></a>

## boost::parser::detail::max_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3778 · function

```
auto boost::parser::detail::max_::operator ()(T x,U y) const
```

AST · строки 3778–3784

```
3780 Если (T::value < U::value)
3781   Возвращает y
3782 Иначе
3783   Возвращает x
```

<a id="sym-1717814"></a>

## boost::parser::detail::adjust_combining_groups::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3790 · function

```
auto boost::parser::detail::adjust_combining_groups::operator ()(T result,U x) const
```

AST · строки 3790–3796

```
3792 Если (U::value <= 0)
3793   Возвращает hl::append(result, x)
3794 Иначе
3795   Возвращает hl::append(result, llong<MaxGroupIdx + U::value>{})
```

<a id="sym-1717815"></a>

## boost::parser::detail::make_combined_combining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3799 · function

```
auto boost::parser::detail::make_combined_combining(Tuple1 lhs,Tuple2 rhs)
```

AST · строки 3799–3807

```
3801 Объявляет — auto max_group_idx = detail::hl::fold_left(lhs, llong<0>{}, max_{});
3802 Объявляет — auto rhs_adjusted = detail::hl::fold_left( rhs, tuple<>{}, adjust_combining_groups<decltype(max_group_idx)::value>{});
3806 Возвращает hl::concat(lhs, rhs_adjusted)
```

<a id="sym-1717816"></a>

## boost::parser::seq_parser::seq_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3836 · function

```
boost::parser::seq_parser::seq_parser(ParserTuple parsers)
```

AST · строки 3836–3836

```
3836 Инициализирует — : parsers_(parsers)
3836 Пустое тело функции.
```

<a id="sym-1717817"></a>

## boost::parser::seq_parser::combine::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 3844 · function

```
auto boost::parser::seq_parser::combine::operator ()(T result_merging_indices_and_prev_group,U x_and_group) const
```

AST · строки 3844–4007

```
3847 Объявляет — using namespace literals;
3848 Объявляет — using detail::merge_wrap;
3849 Объявляет — using detail::merge_kind;
3851 Объявляет — auto x = parser::get(x_and_group, 0_c);
3852 Объявляет — auto group = parser::get(x_and_group, 1_c);
3854 Объявляет — auto result = parser::get(result_merging_indices_and_prev_group, 0_c);
3856 Операция — using result_back_type = typename std::decay_t<decltype(detail::hl::back( result))>::type;
3859 Операция — using unwrapped_optional_result_back_type = detail::unwrapped_optional_t<result_back_type>;
3862 Объявляет — auto merging = parser::get(result_merging_indices_and_prev_group, 1_c);
3864 Объявляет — auto indices = parser::get(result_merging_indices_and_prev_group, 2_c);
3866 Объявляет — auto prev_group = parser::get(result_merging_indices_and_prev_group, 3_c);
3869 Операция — using x_type = typename decltype(x)::type;
3870 Операция — using unwrapped_optional_x_type = detail::unwrapped_optional_t<x_type>;
3873 Если (detail::is_nope_v<x_type>)
3874   Если ( !detail::is_nope_v<result_back_type> && 0 < decltype(group)::value && decltype(group)::value != decltype(prev_group)::value)
3884     Возвращает detail::hl::make_tuple( detail::hl::append(result, x), detail::hl::append( merging, merge_wrap<merge_kind::second_pass_detect>), detail::hl::append( indices, detail::hl::size(result)), group)
3892   Иначе
3894     Возвращает detail::hl::make_tuple( result, detail::hl::append( merging, merge_wrap<merge_kind::second_pass_detect>), detail::hl::append( indices, detail::hl::size_minus_one(result)), prev_group)
3903 Иначе
3903   Если (detail::is_nope_v<result_back_type>)
3905     Объявляет — constexpr auto merge = 0 < decltype(group)::value ? merge_kind::group : (decltype(group)::value == -1 ? merge_kind::singleton : merge_kind::second_pass_detect);
3911     Возвращает detail::hl::make_tuple( detail::hl::append(detail::hl::drop_back(result), x), detail::hl::append(merging, merge_wrap<merge>), detail::hl::append( indices, detail::hl::size_minus_one(result)), group)
3917   Иначе
3917     Если (0 < decltype(group)::value)
3918       Если ( decltype(prev_group)::value == decltype(group)::value)
3920         Возвращает detail::hl::make_tuple( result, detail::hl::append( merging, merge_wrap<merge_kind::group>), detail::hl::append( indices, detail::hl::size_minus_one(result)), group)
3927       Иначе
3928         Возвращает detail::hl::make_tuple( detail::hl::append(result, x), detail::hl::append( merging, merge_wrap<merge_kind::group>), detail::hl::append( indices, detail::hl::size(result)), group)
3936     Иначе
3936       Если ( decltype(group)::value == -1 || decltype(group)::value != decltype(prev_group)::value)
3939         Объявляет — constexpr auto merge = decltype(group)::value == -1 ? merge_kind::singleton : merge_kind::second_pass_detect;
3942         Возвращает detail::hl::make_tuple( detail::hl::append(result, x), detail::hl::append(merging, merge_wrap<merge>), detail::hl::append(indices, detail::hl::size(result)), group)
3947       Иначе
3947         Если ( detail::is_char_type_v<result_back_type> && (detail::is_char_type_v<x_type> || detail::is_char_type_v<unwrapped_optional_x_type>))
3952           Возвращает detail::hl::make_tuple( detail::hl::append( detail::hl::drop_back(result), detail::wrapper<std::string>{}), detail::hl::append( detail::hl::append( detail::hl::drop_front(merging), merge_wrap<merge_kind::second_pass_detect>), merge_wrap<merge_kind::second_pass_detect>), detail::hl::append( indices, detail::hl::size_minus_one(result)), group)
3964         Иначе
3964           Если ( detail:: container_and_value_type<result_back_type, x_type> || detail::container_and_value_type< result_back_type, unwrapped_optional_x_type>)
3972             Возвращает detail::hl::make_tuple( result, detail::hl::append( merging, merge_wrap<merge_kind::second_pass_detect>), detail::hl::append( indices, detail::hl::size_minus_one(result)), group)
3980           Иначе
3980             Если ( detail:: container_and_value_type<x_type, result_back_type> || detail::container_and_value_type< x_type, unwrapped_optional_result_back_type>)
3988               Возвращает detail::hl::make_tuple( detail::hl::append(detail::hl::drop_back(result), x), detail::hl::append( detail::hl::append( detail::hl::drop_front(merging), merge_wrap<merge_kind::second_pass_detect>), merge_wrap<merge_kind::second_pass_detect>), detail::hl::append( indices, detail::hl::size_minus_one(result)), group)
3998             Иначе
4000               Возвращает detail::hl::make_tuple( detail::hl::append(result, x), detail::hl::append( merging, merge_wrap<merge_kind::second_pass_detect>), detail::hl::append(indices, detail::hl::size(result)), group)
```

<a id="sym-1717818"></a>

## boost::parser::seq_parser::find_merged::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4013 · function

```
auto boost::parser::seq_parser::find_merged::operator ()(T final_types_and_result,U x_index_and_prev_merged) const
```

AST · строки 4013–4051

```
4016 Объявляет — using namespace literals;
4017 Объявляет — using detail::merge_wrap;
4018 Объявляет — using detail::merge_kind;
4020 Объявляет — auto final_types = parser::get(final_types_and_result, 0_c);
4021 Объявляет — auto result = parser::get(final_types_and_result, 1_c);
4023 Объявляет — auto x_type_wrapper = parser::get(x_index_and_prev_merged, 0_c);
4024 Объявляет — auto index = parser::get(x_index_and_prev_merged, 1_c);
4025 Объявляет — auto prev_merged = parser::get(x_index_and_prev_merged, 2_c);
4027 Объявляет — auto type_at_index_wrapper = parser::get(final_types, index);
4028 Операция — using x_type = typename decltype(x_type_wrapper)::type;
4029 Операция — using type_at_index = typename decltype(type_at_index_wrapper)::type;
4031 Если ( decltype(prev_merged)::kind == merge_kind::second_pass_detect)
4034   Если ( !std::is_same_v<x_type, type_at_index> && container<type_at_index>)
4037     Возвращает detail::hl::make_tuple( final_types, detail::hl::append( result, merge_wrap<merge_kind::merged>))
4041   Иначе
4042     Возвращает detail::hl::make_tuple( final_types, detail::hl::append( result, merge_wrap<merge_kind::singleton>))
4047 Иначе
4048   Возвращает detail::hl::make_tuple( final_types, detail::hl::append(result, prev_merged))
```

<a id="sym-1717819"></a>

## boost::parser::seq_parser::merging_from_group

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4056 · function

```
auto boost::parser::seq_parser::merging_from_group(integral_constant<long long,I>)
```

AST · строки 4056–4066

```
4058 Объявляет — using detail::merge_wrap;
4059 Объявляет — using detail::merge_kind;
4060 Если (0 < I)
4061   Возвращает merge_wrap<merge_kind::group>
4062 Иначе
4062   Если (I == -1)
4063     Возвращает merge_wrap<merge_kind::singleton>
4064   Иначе
4065     Возвращает merge_wrap<merge_kind::second_pass_detect>
```

<a id="sym-1717820"></a>

## boost::parser::seq_parser::make_temp_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4076 · function

```
auto boost::parser::seq_parser::make_temp_result(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4076–4138

```
4084 Объявляет — using namespace literals;
4086 Объявляет — detail:: dummy_use_parser_t<Iter, Sentinel, Context, SkipParser> const dummy_use_parser( first, last, context, skip, flags, success);
4092 Операция — using all_types = decltype(detail::hl::transform(parsers_, dummy_use_parser));
4096 Операция — using all_types_wrapped = decltype(detail::hl::transform(all_types{}, detail::wrap{}));
4099 Операция — using combining_groups = detail::combining_t<ParserTuple, CombiningGroups>;
4101 Объявляет — constexpr auto first_group = detail::hl::front(combining_groups{});
4106 Объявляет — constexpr auto combine_start = detail::hl::make_tuple( detail::hl::make_tuple(detail::hl::front(all_types_wrapped{})), detail::hl::make_tuple(merging_from_group(first_group)), tuple<llong<0>>{}, first_group);
4111 Операция — using combined_types = decltype(detail::hl::fold_left( detail::hl::zip( detail::hl::drop_front(all_types_wrapped{}), detail::hl::drop_front(combining_groups{})), combine_start, combine{}));
4119 Объявляет — constexpr auto result_type_wrapped = parser::get(combined_types{}, 0_c);
4121 Операция — using result_type = decltype(detail::hl::transform( result_type_wrapped, detail::unwrap{}));
4124 Операция — using indices = decltype(parser::get(combined_types{}, 2_c));
4125 Операция — using first_pass_merged = decltype(parser::get(combined_types{}, 1_c));
4128 Объявляет — constexpr auto find_merged_start = detail::hl::make_tuple(result_type_wrapped, tuple<>{});
4130 Операция — using merged = decltype(detail::hl::fold_left( detail::hl::zip( all_types_wrapped{}, indices{}, first_pass_merged{}), find_merged_start, find_merged{}));
4136 Возвращает detail::hl::make_tuple( result_type{}, indices{}, parser::get(merged{}, 1_c))
```

<a id="sym-1717821"></a>

## boost::parser::seq_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4145 · function

```
auto boost::parser::seq_parser::call(Iter & first_,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4145–4195

```
4153 Объявляет — Iter first = first_;
4155 Объявляет — auto temp_result = make_temp_result(first, last, context, skip, flags, success);
4158 Объявляет — std::decay_t<decltype(parser::get(temp_result, llong<0>{}))> retval{};
4161 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first_, last, context, detail::in_apply_parser(flags) ? detail::disable_trace(flags) : flags, retval);
4170 Объявляет — std::decay_t<decltype(parser::get(temp_result, llong<1>{}))> indices;
4172 Объявляет — std::decay_t<decltype(parser::get(temp_result, llong<2>{}))> merged;
4174 Вызывает call_impl( first, last, context, skip, flags, success, retval, indices, merged)
4185 Если (success)
4186   Записывает в first_ значение first
4189 Если (detail::hl::size(retval) == llong<1>{})
4190   Объявляет — using namespace literals;
4191   Возвращает parser::get(retval, 0_c)
4192 Иначе
4193   Возвращает retval
```

<a id="sym-1717822"></a>

## boost::parser::seq_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4203 · function

```
void boost::parser::seq_parser::call(Iter & first_,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4203–4306

```
4212 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first_, last, context, detail::in_apply_parser(flags) ? detail::disable_trace(flags) : flags, retval);
4221 Объявляет — Iter first = first_;
4223 Объявляет — auto temp_result = make_temp_result(first, last, context, skip, flags, success);
4225 Операция — using temp_result_attr_t = std::decay_t<decltype(parser::get(temp_result, llong<0>{}))>;
4227 Объявляет — std::decay_t<decltype(parser::get(temp_result, llong<1>{}))> indices;
4229 Объявляет — std::decay_t<decltype(parser::get(temp_result, llong<2>{}))> merged;
4231 Объявляет — auto max_ = [](auto result, auto x) { if constexpr (decltype(result)::value < decltype(x)::value) { return x; } else { return result; } };
4238 Операция — using max_index_t = decltype(detail::hl::fold_left(indices, llong<0>{}, max_));
4241 Если (detail::is_optional_v<Attribute>)
4242   Объявляет — typename Attribute::value_type attr;
4243   Вызывает call(first, last, context, skip, flags, success, attr)
4244   Если (success)
4245     Вызывает detail::assign(retval, std::move(attr))
4246 Иначе
4246   Если ( detail::is_tuple<Attribute>{} || detail::is_struct_compatible_v<Attribute, temp_result_attr_t>)
4249     Вызывает call_impl( first, last, context, skip, flags, success, retval, indices, merged)
4260     Если (!success)
4261       Вызывает detail::assign(retval, Attribute())
4262   Иначе
4262     Если ( 0 < max_index_t::value && detail::is_constructible_from_tuple_v< Attribute, temp_result_attr_t>)
4266       Объявляет — temp_result_attr_t temp_retval{};
4267       Вызывает call_impl( first, last, context, skip, flags, success, temp_retval, indices, merged)
4278       Если (success && detail::gen_attrs(flags))
4279         Вызывает detail::assign( retval, detail::make_from_tuple<Attribute>( std::move(temp_retval)))
4284     Иначе
4286       Объявляет — tuple<Attribute> temp_retval{};
4287       Вызывает call_impl( first, last, context, skip, flags, success, temp_retval, indices, merged)
4298       Если (success && detail::gen_attrs(flags))
4299         Вызывает detail::assign( retval, std::move(detail::hl::front(temp_retval)))
4304 Если (success)
4305   Записывает в first_ значение first
```

<a id="sym-1717823"></a>

## boost::parser::seq_parser::call::__anone2b47ce90c02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4231 · function

```
boost::parser::seq_parser::call::__anone2b47ce90c02(auto result, auto x)
```

Лямбда AST · строки 4231–4237

```
4231 Захват лямбды — []
4232 Если (decltype(result)::value < decltype(x)::value)
4233   Возвращает x
4234 Иначе
4235   Возвращает result
```

<a id="sym-1717824"></a>

## boost::parser::seq_parser::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4319 · function

```
void boost::parser::seq_parser::call_impl(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval,Indices const & indices,Merged const & merged) const
```

AST · строки 4319–4441

```
4330 Объявляет — using detail::merge_wrap;
4331 Объявляет — using detail::merge_kind;
4333 Операция — static_assert( detail::is_tuple<Attribute>{} || std::is_aggregate_v<Attribute>, "");
4337 Объявляет — auto use_parser = [&first, last, &context, &skip, flags_ = flags, &success, &retval](auto const & parser_index_merged_and_backtrack) { auto flags = flags_; using namespace literals; detail::skip(first, last, skip, flags); if (!success) // Someone earlier already failed... return; auto const & parser = parser::get(parser_index_merged_and_backtrack, 0_c); auto merge_kind_t_ = parser::get(parser_index_merged_and_backtrack, 2_c); constexpr bool was_merged_into_adjacent_container = decltype(merge_kind_t_)::kind == merge_kind::merged; constexpr bool is_in_a_group = decltype(merge_kind_t_)::kind == merge_kind::group; bool const can_backtrack = parser::get(parser_index_merged_and_backtrack, 3_c); if (!detail::gen_attrs(flags)) { parser.call(first, last, context, skip, flags, success); if (!success && !can_backtrack) { std::stringstream oss; detail::print_parser(context, parser, oss); throw parse_error<Iter>(first, oss.str()); } return; } auto const tuple_idx = parser::get(parser_index_merged_and_backtrack, 1_c); auto const tuple_size = detail::tuple_or_struct_size(retval); static_assert( decltype(tuple_idx)::value < decltype(tuple_size)::value, "Looks like you're trying to write some attribute into an " "out-of-bounds position in a tuple/struct.  In other " "words, the attribute you're parsing into does not match " "the default attribute used by this parser.  This may be " "because you passed an out-param to parse() at the top " "level that is not compatible with the attribute type " "generated by the parser you passed to parse()."); if constexpr (!(decltype(tuple_idx)::value < decltype(tuple_size)::value)) { [[maybe_unused]] detail::print_type<Attribute> _; } auto & out = parser::get(retval, tuple_idx); using attr_t = decltype(parser.call( first, last, context, skip, flags, success)); constexpr bool out_container = container<std::decay_t<decltype(out)>>; constexpr bool attr_container = container<attr_t>; if constexpr ( (out_container == attr_container && !was_merged_into_adjacent_container) || is_in_a_group) { parser.call( first, last, context, skip, flags, success, out); if (!success) { if (!can_backtrack) { std::stringstream oss; detail::print_parser(context, parser, oss); throw parse_error<Iter>(first, oss.str()); } out = std::decay_t<decltype(out)>(); return; } } else { attr_t x = parser.call(first, last, context, skip, flags, success); if (!success) { if (!can_backtrack) { std::stringstream oss; detail::print_parser(context, parser, oss); throw parse_error<Iter>(first, oss.str()); } return; } using just_x = attr_t; using just_out = detail::remove_cv_ref_t<decltype(out)>; if constexpr ( (!out_container || !std::is_same_v<just_x, just_out>) && std::is_assignable_v<just_out &, just_x &&> && (!std::is_same_v<just_out, std::string> || !std::is_integral_v<just_x>)) { detail::assign(out, std::move(x)); } else { detail::move_back( out, std::move(x), detail::gen_attrs(flags)); } } };
4438 Объявляет — auto const parsers_and_indices = detail::hl::zip(parsers_, indices, merged, backtracking{});
4440 Вызывает detail::hl::for_each(parsers_and_indices, use_parser)
```

<a id="sym-1717825"></a>

## boost::parser::seq_parser::call_impl::__anone2b47ce90d02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4344 · function

```
boost::parser::seq_parser::call_impl::__anone2b47ce90d02(auto const & parser_index_merged_and_backtrack)
```

Лямбда AST · строки 4344–4436

```
4337 Захват лямбды — [&first, last, &context, &skip, flags_ = flags, &success, &retval]
4345 Объявляет — auto flags = flags_;
4346 Объявляет — using namespace literals;
4347 Вызывает detail::skip(first, last, skip, flags)
4348 Если (!success)
4349   Завершает вызов без значения
4351 Объявляет — auto const & parser = parser::get(parser_index_merged_and_backtrack, 0_c);
4353 Объявляет — auto merge_kind_t_ = parser::get(parser_index_merged_and_backtrack, 2_c);
4355 Объявляет — constexpr bool was_merged_into_adjacent_container = decltype(merge_kind_t_)::kind == merge_kind::merged;
4357 Объявляет — constexpr bool is_in_a_group = decltype(merge_kind_t_)::kind == merge_kind::group;
4359 Объявляет — bool const can_backtrack = parser::get(parser_index_merged_and_backtrack, 3_c);
4362 Если (!detail::gen_attrs(flags))
4363   Вызывает parser.call(first, last, context, skip, flags, success)
4364   Если (!success && !can_backtrack)
4365     Объявляет — std::stringstream oss;
4366     Вызывает detail::print_parser(context, parser, oss)
4367     Выбрасывает исключение — throw parse_error<Iter>(first, oss.str());
4369   Завершает вызов без значения
4372 Объявляет — auto const tuple_idx = parser::get(parser_index_merged_and_backtrack, 1_c);
4374 Объявляет — auto const tuple_size = detail::tuple_or_struct_size(retval);
4375 Операция — static_assert( decltype(tuple_idx)::value < decltype(tuple_size)::value, "Looks like you're trying to write some attribute into an " "out-of-bounds position in a tuple/struct.  In other " "words, the attribute you're parsing into does not match " "the default attribute used by this parser.  This may be " "because you passed an out-param to parse() at the top " "level that is not compatible with the attribute type " "generated by the parser you passed to parse().");
4384 Если (!(decltype(tuple_idx)::value < decltype(tuple_size)::value))
4386   Объявляет — [[maybe_unused]] detail::print_type<Attribute> _;
4388 Объявляет — auto & out = parser::get(retval, tuple_idx);
4390 Операция — using attr_t = decltype(parser.call( first, last, context, skip, flags, success));
4392 Объявляет — constexpr bool out_container = container<std::decay_t<decltype(out)>>;
4394 Объявляет — constexpr bool attr_container = container<attr_t>;
4396 Если ( (out_container == attr_container && !was_merged_into_adjacent_container) || is_in_a_group)
4400   Вызывает parser.call( first, last, context, skip, flags, success, out)
4402   Если (!success)
4403     Если (!can_backtrack)
4404       Объявляет — std::stringstream oss;
4405       Вызывает detail::print_parser(context, parser, oss)
4406       Выбрасывает исключение — throw parse_error<Iter>(first, oss.str());
4408     Записывает в out значение std::decay_t<decltype(out)>()
4409     Завершает вызов без значения
4411 Иначе
4412   Объявляет — attr_t x = parser.call(first, last, context, skip, flags, success);
4414   Если (!success)
4415     Если (!can_backtrack)
4416       Объявляет — std::stringstream oss;
4417       Вызывает detail::print_parser(context, parser, oss)
4418       Выбрасывает исключение — throw parse_error<Iter>(first, oss.str());
4420     Завершает вызов без значения
4422   Операция — using just_x = attr_t;
4423   Операция — using just_out = detail::remove_cv_ref_t<decltype(out)>;
4424   Если ( (!out_container || !std::is_same_v<just_x, just_out>) && std::is_assignable_v<just_out &, just_x &&> && (!std::is_same_v<just_out, std::string> || !std::is_integral_v<just_x>))
4430     Вызывает detail::assign(out, std::move(x))
4431   Иначе
4432     Вызывает detail::move_back( out, std::move(x), detail::gen_attrs(flags))
```

<a id="sym-1717826"></a>

## boost::parser::seq_parser::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4444 · prototype

```
auto boost::parser::seq_parser::prepend(parser_interface<Parser> parser) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717923)

<a id="sym-1717827"></a>

## boost::parser::seq_parser::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4446 · prototype

```
auto boost::parser::seq_parser::append(parser_interface<Parser> parser) const
```

[Разбор связанной реализации](symbols-1718.md#sym-1717924)

<a id="sym-1717828"></a>

## boost::parser::detail::action_assignable_to_val_direct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4468 · function

```
auto boost::parser::detail::action_assignable_to_val_direct()
```

AST · строки 4468–4488

```
4470 Если (is_nope_v<decltype(*std::declval<Context>().val_)>)
4471   Возвращает false
4472 Иначе
4472   Если (!is_detected_v< action_direct_call_expr, Action, Attribute>)
4476     Возвращает false
4477   Иначе
4477     Если (std::is_same_v< action_direct_call_expr<Action, Attribute>, void>)
4480       Возвращает false
4481     Иначе
4482       Возвращает is_detected_v< action_assignable_to_val_direct_expr, Action, Attribute, Context>
```

<a id="sym-1717829"></a>

## boost::parser::detail::action_assignable_to_val_apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4491 · function

```
auto boost::parser::detail::action_assignable_to_val_apply()
```

AST · строки 4491–4515

```
4493 Если (is_nope_v<decltype(*std::declval<Context>().val_)>)
4494   Возвращает false
4495 Иначе
4495   Если (!is_tuple<remove_cv_ref_t<Attribute>>{})
4496     Возвращает false
4497   Иначе
4497     Если (tuple_size_<remove_cv_ref_t<Attribute>> < 2)
4498       Возвращает false
4499     Иначе
4499       Если (!is_detected_v< action_apply_call_expr, Action, Attribute>)
4503         Возвращает false
4504       Иначе
4504         Если (std::is_same_v< action_apply_call_expr<Action, Attribute>, void>)
4507           Возвращает false
4508         Иначе
4509           Возвращает is_detected_v< action_assignable_to_val_apply_expr, Action, Attribute, Context>
```

<a id="sym-1717830"></a>

## boost::parser::action_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4533 · function

```
detail::nope boost::parser::action_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4533–4544

```
4541 Объявляет — detail::nope retval;
4542 Вызывает call(first, last, context, skip, flags, success, retval)
4543 Возвращает retval
```

<a id="sym-1717831"></a>

## boost::parser::action_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4552 · function

```
void boost::parser::action_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4552–4605

```
4561 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4564 Объявляет — auto const initial_first = first;
4565 Объявляет — auto attr = parser_.call( first, last, context, skip, detail::enable_attrs(flags), success);
4573 Если (!success)
4574   Завершает вызов без значения
4576 Если (detail::action_assignable_to_val_apply< decltype(action_) &, decltype(attr), decltype(context)>())
4580   Записывает в _val(context) значение detail::hl::apply(action_, std::move(attr))
4581 Иначе
4582   Объявляет — BOOST_PARSER_SUBRANGE const where(initial_first, first);
4583   Объявляет — auto const action_context = detail::make_action_context(context, attr, where);
4585   Если (detail::action_assignable_to_val_direct< decltype(action_) &, decltype(action_context) &, decltype(action_context) &>())
4589     Записывает в _val(action_context) значение action_(action_context)
4590   Иначе
4590     Если (std::is_same_v< decltype(action_(action_context)), void>)
4593       Вызывает action_(action_context)
4594     Иначе
4602       Объявляет — [[maybe_unused]] none n = action_(action_context);
```

<a id="sym-1717832"></a>

## boost::parser::transform_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4619 · function

```
auto boost::parser::transform_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST с фрагментами · строки 4619–4635

```
4627 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, detail::global_nope);
4629 Объявляет — auto attr = parser_.call(first, last, context, skip, flags, success);
4631 Если (success && detail::gen_attrs(flags))
4632   Возвращает f_(std::move(attr))
4633 Иначе
4634   Возвращает decltype(f_(std::move(attr))){}
```

<a id="sym-1717833"></a>

## boost::parser::transform_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4643 · function

```
void boost::parser::transform_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4643–4658

```
4652 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4654 Объявляет — auto attr = parser_.call(first, last, context, skip, flags, success);
4656 Если (success && detail::gen_attrs(flags))
4657   Вызывает detail::assign(retval, f_(std::move(attr)))
```

<a id="sym-1717834"></a>

## boost::parser::omit_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4672 · function

```
detail::nope boost::parser::omit_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4672–4691

```
4680 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, detail::global_nope);
4683 Вызывает parser_.call( first, last, context, skip, detail::disable_attrs(flags), success)
4690 Возвращает {}
```

<a id="sym-1717835"></a>

## boost::parser::omit_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4699 · function

```
void boost::parser::omit_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4699–4718

```
4708 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4711 Вызывает parser_.call( first, last, context, skip, detail::disable_attrs(flags), success)
```

<a id="sym-1717836"></a>

## boost::parser::raw_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4731 · function

```
BOOST_PARSER_SUBRANGE<Iter> boost::parser::raw_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4731–4742

```
4739 Объявляет — BOOST_PARSER_SUBRANGE<Iter> retval;
4740 Вызывает call(first, last, context, skip, flags, success, retval)
4741 Возвращает retval
```

<a id="sym-1717837"></a>

## boost::parser::raw_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4750 · function

```
void boost::parser::raw_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4750–4773

```
4759 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4762 Объявляет — auto const initial_first = first;
4763 Вызывает parser_.call( first, last, context, skip, detail::disable_attrs(flags), success)
4770 Если (success && detail::gen_attrs(flags))
4771   Вызывает detail::assign( retval, BOOST_PARSER_SUBRANGE<Iter>(initial_first, first))
```

<a id="sym-1717838"></a>

## boost::parser::string_view_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4787 · function

```
auto boost::parser::string_view_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4787–4807

```
4795 Объявляет — auto r = parser::detail::text::unpack_iterator_and_sentinel(first, last);
4797 Операция — static_assert( std::contiguous_iterator<decltype(r.first)>, "string_view_parser and the string_view[] directive that uses " "it requires that the underlying char sequence being parsed be " "a contiguous range.  If you're seeing this static_assert, you " "have not met this contract.");
4803 Операция — using char_type = detail::remove_cv_ref_t<decltype(*r.first)>;
4804 Объявляет — std::basic_string_view<char_type> retval;
4805 Вызывает call(first, last, context, skip, flags, success, retval)
4806 Возвращает retval
```

<a id="sym-1717839"></a>

## boost::parser::string_view_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4815 · function

```
void boost::parser::string_view_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4815–4856

```
4824 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4827 Объявляет — auto const initial_first = first;
4828 Вызывает parser_.call( first, last, context, skip, detail::disable_attrs(flags), success)
4836 Если (!success || !detail::gen_attrs(flags))
4837   Завершает вызов без значения
4839 Объявляет — auto r = parser::detail::text::unpack_iterator_and_sentinel( initial_first, first);
4841 Операция — static_assert( std::contiguous_iterator<decltype(r.first)>, "string_view_parser and the string_view[] directive that uses " "it requires that the underlying char sequence being parsed be " "a contiguous range.  If you're seeing this static_assert, you " "have not met this contract.");
4847 Операция — using char_type = detail::remove_cv_ref_t<decltype(*r.first)>;
4848 Если (initial_first == first)
4849   Вызывает detail::assign(retval, std::basic_string_view<char_type>{})
4850 Иначе
4851   Вызывает detail::assign( retval, std::basic_string_view<char_type>{ &*r.first, std::size_t(r.last - r.first)})
```

<a id="sym-1717840"></a>

## boost::parser::lexeme_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4870 · function

```
auto boost::parser::lexeme_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4870–4883

```
4878 Операция — using attr_t = decltype(parser_.call( first, last, context, skip, flags, success));
4880 Объявляет — attr_t retval{};
4881 Вызывает call(first, last, context, skip, flags, success, retval)
4882 Возвращает retval
```

<a id="sym-1717841"></a>

## boost::parser::lexeme_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4891 · function

```
void boost::parser::lexeme_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4891–4911

```
4900 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4903 Вызывает parser_.call( first, last, context, skip, detail::disable_skip(flags), success, retval)
```

<a id="sym-1717842"></a>

## boost::parser::no_case_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4924 · function

```
auto boost::parser::no_case_parser::call(Iter & first,Sentinel last,Context const & context_,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 4924–4940

```
4932 Объявляет — auto context = context_;
4933 Операция — ++context.no_case_depth_
4935 Операция — using attr_t = decltype(parser_.call( first, last, context, skip, flags, success));
4937 Объявляет — attr_t retval{};
4938 Вызывает call(first, last, context, skip, flags, success, retval)
4939 Возвращает retval
```

<a id="sym-1717843"></a>

## boost::parser::no_case_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4948 · function

```
void boost::parser::no_case_parser::call(Iter & first,Sentinel last,Context const & context_,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4948–4964

```
4957 Объявляет — auto context = context_;
4958 Операция — ++context.no_case_depth_
4960 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
4963 Вызывает parser_.call(first, last, context, skip, flags, success, retval)
```

<a id="sym-1717844"></a>

## boost::parser::skip_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4977 · function

```
auto boost::parser::skip_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser_ const & skip,detail::flags flags,bool & success) const
```

AST · строки 4977–4990

```
4985 Операция — using attr_t = decltype(parser_.call( first, last, context, skip, flags, success));
4987 Объявляет — attr_t retval{};
4988 Вызывает call(first, last, context, skip, flags, success, retval)
4989 Возвращает retval
```

<a id="sym-1717845"></a>

## boost::parser::skip_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 4998 · function

```
void boost::parser::skip_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser_ const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 4998–5029

```
5007 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
5010 Если (detail::is_nope_v<SkipParser>)
5011   Вызывает parser_.call( first, last, context, skip, detail::enable_skip(flags), success, retval)
5019 Иначе
5020   Вызывает parser_.call( first, last, context, skip_parser_, detail::enable_skip(flags), success, retval)
```

<a id="sym-1717846"></a>

## boost::parser::expect_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5043 · function

```
detail::nope boost::parser::expect_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 5043–5054

```
5051 Объявляет — detail::nope retval;
5052 Вызывает call(first, last, context, skip, flags, success, retval)
5053 Возвращает retval
```

<a id="sym-1717847"></a>

## boost::parser::expect_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5062 · function

```
void boost::parser::expect_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 5062–5084

```
5071 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
5074 Объявляет — auto first_copy = first;
5075 Вызывает parser_.call( first_copy, last, context, skip, detail::disable_attrs(flags), success)
5082 Если (FailOnMatch)
5083   Записывает в success значение !success
```

<a id="sym-1717848"></a>

## boost::parser::symbol_parser::symbol_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5092 · function

```
boost::parser::symbol_parser::symbol_parser()
```

AST · строки 5092–5092

```
5092 Инициализирует — : copied_from_(nullptr)
5092 Пустое тело функции.
```

<a id="sym-1717849"></a>

## boost::parser::symbol_parser::symbol_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5093 · function

```
boost::parser::symbol_parser::symbol_parser(std::string_view diagnostic_text)
```

AST · строки 5093–5095

```
5093 Инициализирует — : copied_from_(nullptr), diagnostic_text_(diagnostic_text)
5095 Пустое тело функции.
```

<a id="sym-1717850"></a>

## boost::parser::symbol_parser::symbol_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5096 · function

```
boost::parser::symbol_parser::symbol_parser(symbol_parser const & other)
```

AST · строки 5096–5100

```
5096 Инициализирует — : initial_elements_(other.initial_elements_), copied_from_(other.copied_from_ ? other.copied_from_ : &other), diagnostic_text_(other.diagnostic_text_)
5100 Пустое тело функции.
```

<a id="sym-1717851"></a>

## boost::parser::symbol_parser::symbol_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5101 · function

```
boost::parser::symbol_parser::symbol_parser(symbol_parser && other)
```

AST · строки 5101–5105

```
5101 Инициализирует — : initial_elements_(std::move(other.initial_elements_)), copied_from_(other.copied_from_), diagnostic_text_(other.diagnostic_text_)
5105 Пустое тело функции.
```

<a id="sym-1717852"></a>

## boost::parser::symbol_parser::insert_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5112 · function

```
void boost::parser::symbol_parser::insert_for_next_parse(Context const & context,std::string_view str,T x)
```

AST · строки 5112–5121

```
5115 Объявляет — auto & pending_ops = detail::get_pending_symtab_ops(context, ref());
5117 Вызывает pending_ops.push_back(detail::symbol_table_operation<T>{ std::string(str), std::move(x), detail::symbol_table_op::insert})
```

<a id="sym-1717853"></a>

## boost::parser::symbol_parser::erase_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5128 · function

```
void boost::parser::symbol_parser::erase_for_next_parse(Context const & context,std::string_view str)
```

AST · строки 5128–5136

```
5130 Объявляет — auto & pending_ops = detail::get_pending_symtab_ops(context, ref());
5132 Вызывает pending_ops.push_back(detail::symbol_table_operation<T>{ std::string(str), std::nullopt, detail::symbol_table_op::erase})
```

<a id="sym-1717854"></a>

## boost::parser::symbol_parser::clear_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5141 · function

```
void boost::parser::symbol_parser::clear_for_next_parse(Context const & context)
```

AST · строки 5141–5147

```
5143 Объявляет — auto & pending_ops = detail::get_pending_symtab_ops(context, ref());
5145 Вызывает pending_ops.push_back(detail::symbol_table_operation<T>{ {}, std::nullopt, detail::symbol_table_op::clear})
```

<a id="sym-1717855"></a>

## boost::parser::symbol_parser::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5155 · function

```
parser::detail::text::optional_ref<T> boost::parser::symbol_parser::find(Context const & context,std::string_view str) const
```

AST · строки 5155–5164

```
5157 Объявляет — auto [trie, has_case_folded] = detail::get_trie(context, ref());
5158 Если (context.no_case_depth_)
5159   Возвращает trie[detail::case_fold_view( str | detail::text::as_utf32)]
5161 Иначе
5162   Возвращает trie[str | detail::text::as_utf32]
```

<a id="sym-1717856"></a>

## boost::parser::symbol_parser::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5170 · function

```
void boost::parser::symbol_parser::insert(Context const & context,std::string_view str,T && x) const
```

AST · строки 5170–5180

```
5172 Объявляет — auto [trie, has_case_folded] = detail::get_trie(context, ref());
5173 Если (context.no_case_depth_)
5174   Вызывает trie.insert( detail::case_fold_view(str | detail::text::as_utf32), std::move(x))
5177 Иначе
5178   Вызывает trie.insert(str | detail::text::as_utf32, std::move(x))
```

<a id="sym-1717857"></a>

## boost::parser::symbol_parser::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5185 · function

```
void boost::parser::symbol_parser::erase(Context const & context,std::string_view str) const
```

AST · строки 5185–5194

```
5187 Объявляет — auto [trie, has_case_folded] = detail::get_trie(context, ref());
5188 Если (context.no_case_depth_)
5189   Вызывает trie.erase( detail::case_fold_view(str | detail::text::as_utf32))
5191 Иначе
5192   Вызывает trie.erase(str | detail::text::as_utf32)
```

<a id="sym-1717858"></a>

## boost::parser::symbol_parser::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5199 · function

```
void boost::parser::symbol_parser::clear(Context const & context) const
```

AST · строки 5199–5203

```
5201 Объявляет — auto [trie, _] = detail::get_trie(context, ref());
5202 Вызывает trie.clear()
```

<a id="sym-1717859"></a>

## boost::parser::symbol_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5210 · function

```
T boost::parser::symbol_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 5210–5221

```
5218 Объявляет — T retval{};
5219 Вызывает call(first, last, context, skip, flags, success, retval)
5220 Возвращает retval
```

<a id="sym-1717860"></a>

## boost::parser::symbol_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5229 · function

```
void boost::parser::symbol_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 5229–5252

```
5238 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
5241 Объявляет — auto [trie, _0] = detail::get_trie(context, ref());
5242 Объявляет — auto const lookup = context.no_case_depth_ ? trie.longest_match(detail::case_fold_view( BOOST_PARSER_SUBRANGE(first, last))) : trie.longest_match(first, last);
5246 Если (lookup.match)
5247   Вызывает std::advance(first, lookup.size)
5248   Вызывает detail::assign(retval, T{*trie[lookup]})
5249 Иначе
5250   Записывает в success значение false
```

<a id="sym-1717861"></a>

## boost::parser::symbol_parser::ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5257 · function

```
symbol_parser const & boost::parser::symbol_parser::ref() const
```

Границы Ctags · строки 5257–5262

```
5259 Если (copied_from_)
5260   Возвращает *copied_from_
5261 Возвращает *this
```

<a id="sym-1717862"></a>

## boost::parser::symbol_parser::initial_elements

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5264 · function

```
std::vector<std::pair<std::string,T>> & boost::parser::symbol_parser::initial_elements() const
```

AST · строки 5264–5267

```
5266 Возвращает ref().initial_elements_
```

<a id="sym-1717863"></a>

## boost::parser::rule_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5293 · function

```
std::conditional_t<detail::in_recursion<Context,tag_type>,detail::nope,attr_type> boost::parser::rule_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 5293–5384

```
5301 Объявляет — constexpr bool in_recursion = detail::in_recursion<Context, tag_type>;
5304 Если (in_recursion)
5305   Записывает в flags значение detail::disable_attrs(flags)
5307 Объявляет — attr_type retval{};
5308 Объявляет — locals_type locals = detail::make_locals<locals_type>(context);
5309 Объявляет — auto params = detail::resolve_rule_params(context, params_);
5310 Объявляет — tag_type * const tag_ptr = nullptr;
5311 Объявляет — auto const rule_context = detail::make_rule_context( context, tag_ptr, retval, locals, params);
5313 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, rule_context, flags, retval);
5316 Объявляет — bool dont_assign = false;
5317 Если (in_recursion)
5321   Вызывает parse_rule( tag_ptr, first, last, rule_context, skip, flags, success, dont_assign, retval)
5331 Иначе
5332   Объявляет — auto attr = parse_rule( tag_ptr, first, last, rule_context, skip, flags, success, dont_assign);
5341   Если (success && !dont_assign)
5342     Если (!detail::is_nope_v<decltype(attr)>)
5343       Вызывает detail::assign(retval, attr)
5347 Если ( CanUseCallbacks && Context::use_callbacks && !in_recursion)
5349   Если (!success)
5350     Возвращает attr_type{}
5352   Объявляет — auto const & callbacks = _callbacks(context);
5354   Если (detail::is_nope_v<attr_type>)
5355     Операция — static_assert( detail::is_invocable_v<decltype(callbacks), tag_type>, "For rules without attributes, Callbacks must be a " "struct with overloads of the form void(tag_type).  If " "you're seeing an error here, you probably have not " "met this contract.");
5361     Вызывает callbacks(tag_type{})
5362   Иначе
5363     Операция — static_assert( detail::is_invocable_v< decltype(callbacks), tag_type, decltype(std::move(retval))>, "For rules with attributes, Callbacks must be a struct " "with overloads of the form void(tag_type, attr_type). " "If you're seeing an error here, you probably have not " "met this contract.");
5372     Вызывает callbacks(tag_type{}, std::move(retval))
5375   Возвращает attr_type{}
5376 Иначе
5377   Если (!success && !in_recursion)
5378     Вызывает detail::assign(retval, attr_type())
5379   Если (in_recursion)
5380     Возвращает detail::nope{}
5381   Иначе
5382     Возвращает retval
```

<a id="sym-1717864"></a>

## boost::parser::rule_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5392 · function

```
void boost::parser::rule_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute_ & retval) const
```

AST · строки 5392–5408

```
5401 Если (CanUseCallbacks && Context::use_callbacks)
5402   Вызывает call(first, last, context, skip, flags, success)
5403 Иначе
5404   Объявляет — auto attr = call(first, last, context, skip, flags, success);
5405   Если (success)
5406     Вызывает detail::assign(retval, std::move(attr))
```

<a id="sym-1717865"></a>

## boost::parser::parser_interface::parser_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5425 · function

```
boost::parser::parser_interface::parser_interface()
```

AST · строки 5425–5425

```
5425 Инициализирует — : parser_()
5425 Пустое тело функции.
```

<a id="sym-1717866"></a>

## boost::parser::parser_interface::parser_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5426 · function

```
boost::parser::parser_interface::parser_interface(parser_type p)
```

AST · строки 5426–5426

```
5426 Инициализирует — : parser_(std::move(p))
5426 Пустое тело функции.
```

<a id="sym-1717867"></a>

## boost::parser::parser_interface::parser_interface

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5427 · function

```
boost::parser::parser_interface::parser_interface(parser_type p,global_state_type gs,error_handler_type eh)
```

AST · строки 5427–5430

```
5428 Инициализирует — : parser_(p), globals_(gs), error_handler_(eh)
5430 Пустое тело функции.
```

<a id="sym-1717868"></a>

## boost::parser::parser_interface::operator !

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5435 · function

```
auto boost::parser::parser_interface::operator !() const
```

AST · строки 5435–5439

```
5437 Возвращает parser::parser_interface{ expect_parser<parser_type, true>{parser_}}
```

<a id="sym-1717869"></a>

## boost::parser::parser_interface::operator &

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5444 · function

```
auto boost::parser::parser_interface::operator &() const
```

AST · строки 5444–5448

```
5446 Возвращает parser::parser_interface{ expect_parser<parser_type, false>{parser_}}
```

<a id="sym-1717870"></a>

## boost::parser::parser_interface::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5452 · function

```
auto boost::parser::parser_interface::operator *() const
```

AST · строки 5452–5464

```
5454 Если (detail::is_zero_plus_p<parser_type>{})
5455   Возвращает *this
5456 Иначе
5456   Если (detail::is_one_plus_p<parser_type>{})
5457     Операция — using inner_parser = decltype(parser_type::parser_);
5458     Возвращает parser::parser_interface{ zero_plus_parser<inner_parser>(parser_.parser_)}
5460   Иначе
5461     Возвращает parser::parser_interface{ zero_plus_parser<parser_type>(parser_)}
```

<a id="sym-1717871"></a>

## boost::parser::parser_interface::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5468 · function

```
auto boost::parser::parser_interface::operator +() const
```

AST · строки 5468–5480

```
5470 Если (detail::is_zero_plus_p<parser_type>{})
5471   Операция — using inner_parser = decltype(parser_type::parser_);
5472   Возвращает parser::parser_interface{ zero_plus_parser<inner_parser>(parser_.parser_)}
5474 Иначе
5474   Если (detail::is_one_plus_p<parser_type>{})
5475     Возвращает *this
5476   Иначе
5477     Возвращает parser::parser_interface{ one_plus_parser<parser_type>(parser_)}
```

<a id="sym-1717872"></a>

## boost::parser::parser_interface::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5484 · function

```
auto boost::parser::parser_interface::operator -() const
```

AST · строки 5484–5487

```
5486 Возвращает parser::parser_interface{opt_parser<parser_type>{parser_}}
```

<a id="sym-1717873"></a>

## boost::parser::parser_interface::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5493 · function

```
auto boost::parser::parser_interface::operator >>(parser_interface<ParserType2> rhs) const
```

AST · строки 5493–5507

```
5495 Если (detail::is_seq_p<parser_type>{})
5496   Возвращает parser_.template append<true>(rhs)
5497 Иначе
5497   Если (detail::is_seq_p<ParserType2>{})
5498     Возвращает rhs.parser_.template prepend<true>(*this)
5499   Иначе
5500     Операция — using parser_t = seq_parser< tuple<parser_type, ParserType2>, tuple<std::true_type, std::true_type>, tuple<llong<0>, llong<0>>>;
5504     Возвращает parser::parser_interface{parser_t{ tuple<parser_type, ParserType2>{parser_, rhs.parser_}}}
```

<a id="sym-1717874"></a>

## boost::parser::parser_interface::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5511 · prototype

```
auto boost::parser::parser_interface::operator >>(char rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718018)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to a
`seq_parser` containing `parser_` followed by `lit(rhs)`.
```

<a id="sym-1717875"></a>

## boost::parser::parser_interface::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5515 · prototype

```
auto boost::parser::parser_interface::operator >>(char32_t rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718019)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to a
`seq_parser` containing `parser_` followed by `lit(rhs)`.
```

<a id="sym-1717876"></a>

## boost::parser::parser_interface::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5527 · prototype

```
auto boost::parser::parser_interface::operator >>(R && r) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718020)

<a id="sym-1717877"></a>

## boost::parser::parser_interface::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5536 · function

```
auto boost::parser::parser_interface::operator >(parser_interface<ParserType2> rhs) const
```

AST · строки 5536–5550

```
5538 Если (detail::is_seq_p<parser_type>{})
5539   Возвращает parser_.template append<false>(rhs)
5540 Иначе
5540   Если (detail::is_seq_p<ParserType2>{})
5541     Возвращает rhs.parser_.template prepend<false>(*this)
5542   Иначе
5543     Операция — using parser_t = seq_parser< tuple<parser_type, ParserType2>, tuple<std::true_type, std::false_type>, tuple<llong<0>, llong<0>>>;
5547     Возвращает parser::parser_interface{parser_t{ tuple<parser_type, ParserType2>{parser_, rhs.parser_}}}
```

<a id="sym-1717878"></a>

## boost::parser::parser_interface::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5556 · prototype

```
auto boost::parser::parser_interface::operator >(char rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718024)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to a
`seq_parser` containing `parser_` followed by `lit(rhs)`.  No
back-tracking is allowed after `parser_` succeeds; if `lit(rhs)`
fails after `parser_` succeeds, the top-level parse fails.
```

<a id="sym-1717879"></a>

## boost::parser::parser_interface::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5562 · prototype

```
auto boost::parser::parser_interface::operator >(char32_t rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718025)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to a
`seq_parser` containing `parser_` followed by `lit(rhs)`.  No
back-tracking is allowed after `parser_` succeeds; if `lit(rhs)`
fails after `parser_` succeeds, the top-level parse fails.
```

<a id="sym-1717880"></a>

## boost::parser::parser_interface::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5576 · prototype

```
auto boost::parser::parser_interface::operator >(R && r) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718026)

<a id="sym-1717881"></a>

## boost::parser::parser_interface::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5582 · function

```
auto boost::parser::parser_interface::operator |(parser_interface<ParserType2> rhs) const
```

AST · строки 5582–5604

```
5584 Если (detail::is_or_p<parser_type>{})
5585   Возвращает parser_.append(rhs)
5586 Иначе
5586   Если (detail::is_or_p<ParserType2>{})
5587     Возвращает rhs.parser_.prepend(*this)
5588   Иначе
5598     Вызывает BOOST_PARSER_ASSERT( !detail::is_unconditional_eps<parser_type>{})
5600     Возвращает parser::parser_interface{ or_parser<tuple<parser_type, ParserType2>>{ tuple<parser_type, ParserType2>{parser_, rhs.parser_}}}
```

<a id="sym-1717882"></a>

## boost::parser::parser_interface::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5612 · function

```
auto boost::parser::parser_interface::operator ||(parser_interface<ParserType2> rhs) const
```

AST · строки 5612–5628

```
5617 Вызывает BOOST_PARSER_ASSERT(!detail::is_eps_p<parser_type>{})
5618 Вызывает BOOST_PARSER_ASSERT(!detail::is_eps_p<ParserType2>{})
5619 Если (detail::is_perm_p<parser_type>{})
5620   Возвращает parser_.append(rhs)
5621 Иначе
5621   Если (detail::is_perm_p<ParserType2>{})
5622     Возвращает rhs.parser_.prepend(*this)
5623   Иначе
5624     Возвращает parser::parser_interface{ perm_parser<tuple<parser_type, ParserType2>, detail::nope>{ tuple<parser_type, ParserType2>{parser_, rhs.parser_}}}
```

<a id="sym-1717883"></a>

## boost::parser::parser_interface::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5632 · prototype

```
auto boost::parser::parser_interface::operator |(char rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718030)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to an
`or_parser` containing `parser_` followed by `lit(rhs)`.
```

<a id="sym-1717884"></a>

## boost::parser::parser_interface::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5636 · prototype

```
auto boost::parser::parser_interface::operator |(char32_t rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718031)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to an
`or_parser` containing `parser_` followed by `lit(rhs)`.
```

<a id="sym-1717885"></a>

## boost::parser::parser_interface::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5648 · prototype

```
auto boost::parser::parser_interface::operator |(R && r) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718032)

<a id="sym-1717886"></a>

## boost::parser::parser_interface::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5654 · function

```
auto boost::parser::parser_interface::operator -(parser_interface<ParserType2> rhs) const
```

AST · строки 5654–5657

```
5656 Возвращает !rhs >> *this
```

<a id="sym-1717887"></a>

## boost::parser::parser_interface::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5661 · prototype

```
auto boost::parser::parser_interface::operator -(char rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718036)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to
`!lit(rhs) >> *this`.
```

<a id="sym-1717888"></a>

## boost::parser::parser_interface::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5665 · prototype

```
auto boost::parser::parser_interface::operator -(char32_t rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718037)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to
`!lit(rhs) >> *this`.
```

<a id="sym-1717889"></a>

## boost::parser::parser_interface::operator -

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5677 · prototype

```
auto boost::parser::parser_interface::operator -(R && r) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718038)

<a id="sym-1717890"></a>

## boost::parser::parser_interface::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5683 · function

```
auto boost::parser::parser_interface::operator %(parser_interface<ParserType2> rhs) const
```

AST · строки 5683–5688

```
5685 Возвращает parser::parser_interface{ delimited_seq_parser<parser_type, ParserType2>( parser_, rhs.parser_)}
```

<a id="sym-1717891"></a>

## boost::parser::parser_interface::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5692 · prototype

```
auto boost::parser::parser_interface::operator %(char rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718042)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to an
`delimited_seq_parser` containing `parser_` and `lit(rhs)`.
```

<a id="sym-1717892"></a>

## boost::parser::parser_interface::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5696 · prototype

```
auto boost::parser::parser_interface::operator %(char32_t rhs) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718043)

Комментарий исходника

```
Returns a `parser_interface` containing a parser equivalent to an
`delimited_seq_parser` containing `parser_` and `lit(rhs)`.
```

<a id="sym-1717893"></a>

## boost::parser::parser_interface::operator %

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5708 · prototype

```
auto boost::parser::parser_interface::operator %(R && r) const
```

[Разбор связанной реализации](symbols-1719.md#sym-1718044)

<a id="sym-1717894"></a>

## boost::parser::parser_interface::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5714 · function

```
auto boost::parser::parser_interface::operator [](Action action) const
```

AST · строки 5714–5718

```
5716 Операция — using action_parser_t = action_parser<parser_type, Action>;
5717 Возвращает parser::parser_interface{action_parser_t{parser_, action}}
```

<a id="sym-1717895"></a>

## boost::parser::parser_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5728 · function

```
auto boost::parser::parser_interface::operator ()(Arg && arg,Args &&...args) const
```

AST · строки 5728–5733

```
5732 Возвращает parser_((Arg &&) arg, (Args &&) args...)
```

<a id="sym-1717896"></a>

## boost::parser::parser_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5744 · function

```
auto boost::parser::parser_interface::operator ()(Iter & first,Sentinel last,Context const & context,SkipParserType const & skip,detail::flags flags,bool & success) const
```

Возвращает результат parser_.call с аргументами first, last, context, skip, flags, success. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5744–5753

```
5752 Возвращает parser_.call(first, last, context, skip, flags, success)
```

<a id="sym-1717897"></a>

## boost::parser::parser_interface::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5763 · function

```
void boost::parser::parser_interface::operator ()(Iter & first,Sentinel last,Context const & context,SkipParserType const & skip,detail::flags flags,bool & success,Attribute & attr) const
```

Передаёт управление parser_.call с аргументами first, last, context, skip, flags, success, attr. Сам вызов записан как отдельная инструкция.

AST · строки 5763–5773

```
5772 Вызывает parser_.call(first, last, context, skip, flags, success, attr)
```

<a id="sym-1717898"></a>

## boost::parser::with_globals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5788 · function

```
auto boost::parser::with_globals(parser_interface<Parser,detail::nope,ErrorHandler> const & parser,GlobalState & globals)
```

AST · строки 5788–5794

```
5792 Возвращает parser_interface<Parser, GlobalState &, ErrorHandler>{ parser.parser_, globals, parser.error_handler_}
```

<a id="sym-1717899"></a>

## boost::parser::with_error_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5800 · function

```
auto boost::parser::with_error_handler(parser_interface<Parser,GlobalState,default_error_handler> const & parser,ErrorHandler & error_handler)
```

AST · строки 5800–5807

```
5805 Возвращает parser_interface<Parser, GlobalState, ErrorHandler &>{ parser.parser_, parser.globals_, error_handler}
```

<a id="sym-1717900"></a>

## boost::parser::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5820 · function

```
boost::parser::symbols::symbols()
```

AST · строки 5820–5820

```
5820 Пустое тело функции.
```

<a id="sym-1717901"></a>

## boost::parser::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5821 · function

```
boost::parser::symbols::symbols(char const * diagnostic_text)
```

AST · строки 5821–5824

```
5821 Инициализирует — : parser_interface<symbol_parser<T>>( symbol_parser<T>(diagnostic_text))
5824 Пустое тело функции.
```

<a id="sym-1717902"></a>

## boost::parser::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5825 · function

```
boost::parser::symbols::symbols(std::initializer_list<std::pair<std::string_view,T>> il)
```

AST · строки 5825–5830

```
5827 Вызывает this->parser_.initial_elements_.resize(il.size())
5828 Вызывает std::copy(il.begin(), il.end(), this->parser_.initial_elements_.begin())
```

<a id="sym-1717903"></a>

## boost::parser::symbols::symbols

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5831 · function

```
boost::parser::symbols::symbols(char const * diagnostic_text,std::initializer_list<std::pair<std::string_view,T>> il)
```

AST · строки 5831–5840

```
5833 Инициализирует — : parser_interface<symbol_parser<T>>( symbol_parser<T>(diagnostic_text))
5837 Вызывает this->parser_.initial_elements_.resize(il.size())
5838 Вызывает std::copy(il.begin(), il.end(), this->parser_.initial_elements_.begin())
```

<a id="sym-1717904"></a>

## boost::parser::symbols::insert_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5846 · function

```
void boost::parser::symbols::insert_for_next_parse(std::string_view str,T x)
```

AST · строки 5846–5850

```
5848 Вызывает this->parser_.initial_elements_.push_back( std::pair(std::string(str), std::move(x)))
```

<a id="sym-1717905"></a>

## boost::parser::symbols::erase_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5856 · function

```
void boost::parser::symbols::erase_for_next_parse(std::string_view str)
```

AST · строки 5856–5863

```
5858 Объявляет — auto it = std::find_if( this->parser_.initial_elements_.begin(), this->parser_.initial_elements_.end(), [str](auto const & x) { return x.first == str; });
5862 Вызывает this->parser_.initial_elements_.erase(it)
```

<a id="sym-1717906"></a>

## boost::parser::symbols::erase_for_next_parse::__anone2b47ce90e02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5861 · function

```
boost::parser::symbols::erase_for_next_parse::__anone2b47ce90e02(auto const & x)
```

Лямбда AST · строки 5861–5861

```
5861 Захват лямбды — [str]
5861 Возвращает x.first == str
```

<a id="sym-1717907"></a>

## boost::parser::symbols::clear_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5867 · function

```
void boost::parser::symbols::clear_for_next_parse()
```

Передаёт управление this->parser_.initial_elements_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5867–5867

```
5867 Вызывает this->parser_.initial_elements_.clear()
```

<a id="sym-1717908"></a>

## boost::parser::symbols::insert_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5874 · function

```
void boost::parser::symbols::insert_for_next_parse(Context const & context,std::string_view str,T x)
```

AST · строки 5874–5878

```
5877 Вызывает this->parser_.insert_for_next_parse(context, str, std::move(x))
```

<a id="sym-1717909"></a>

## boost::parser::symbols::erase_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5885 · function

```
void boost::parser::symbols::erase_for_next_parse(Context const & context,std::string_view str)
```

Передаёт управление this->parser_.erase_for_next_parse с аргументами context, str. Сам вызов записан как отдельная инструкция.

AST · строки 5885–5888

```
5887 Вызывает this->parser_.erase_for_next_parse(context, str)
```

<a id="sym-1717910"></a>

## boost::parser::symbols::clear_for_next_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5893 · function

```
void boost::parser::symbols::clear_for_next_parse(Context const & context)
```

Передаёт управление this->parser_.clear_for_next_parse с аргументами context. Сам вызов записан как отдельная инструкция.

AST · строки 5893–5896

```
5895 Вызывает this->parser_.clear_for_next_parse(context)
```

<a id="sym-1717911"></a>

## boost::parser::symbols::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5904 · function

```
parser::detail::text::optional_ref<T> boost::parser::symbols::find(Context const & context,std::string_view str) const
```

Возвращает результат this->parser_.find с аргументами context, str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5904–5907

```
5906 Возвращает this->parser_.find(context, str)
```

<a id="sym-1717912"></a>

## boost::parser::symbols::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5913 · function

```
void boost::parser::symbols::insert(Context const & context,std::string_view str,T x) const
```

AST · строки 5913–5916

```
5915 Вызывает this->parser_.insert(context, str, std::move(x))
```

<a id="sym-1717913"></a>

## boost::parser::symbols::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5921 · function

```
void boost::parser::symbols::erase(Context const & context,std::string_view str) const
```

Передаёт управление this->parser_.erase с аргументами context, str. Сам вызов записан как отдельная инструкция.

AST · строки 5921–5924

```
5923 Вызывает this->parser_.erase(context, str)
```

<a id="sym-1717914"></a>

## boost::parser::symbols::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5929 · function

```
void boost::parser::symbols::clear(Context const & context) const
```

Передаёт управление this->parser_.clear с аргументами context. Сам вызов записан как отдельная инструкция.

AST · строки 5929–5932

```
5931 Вызывает this->parser_.clear(context)
```

<a id="sym-1717915"></a>

## boost::parser::rule::rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5950 · function

```
boost::parser::rule::rule(char const * diagnostic_text)
```

Выполняет присваивание this->parser_.diagnostic_text_ из diagnostic_text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5950–5953

```
5952 Записывает в this->parser_.diagnostic_text_ значение diagnostic_text
```

<a id="sym-1717916"></a>

## boost::parser::rule::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5956 · function

```
auto boost::parser::rule::with(T && x,Ts &&...xs) const
```

AST · строки 5956–5975

```
5958 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<ParamsTuple> && "If you're seeing this, you tried to chain calls on a rule, " "like 'rule.with(foo).with(bar)'.  Quit it!'"))
5962 Операция — using params_tuple_type = decltype(detail::hl::make_tuple( static_cast<T &&>(x), static_cast<Ts &&>(xs)...));
5964 Операция — using rule_parser_type = rule_parser< false, TagType, Attribute, LocalState, params_tuple_type>;
5970 Операция — using result_type = parser_interface<rule_parser_type>;
5971 Возвращает result_type{rule_parser_type{ this->parser_.diagnostic_text_, detail::hl::make_tuple( static_cast<T &&>(x), static_cast<Ts &&>(xs)...)}}
```

<a id="sym-1717917"></a>

## boost::parser::callback_rule::callback_rule

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5987 · function

```
boost::parser::callback_rule::callback_rule(char const * diagnostic_text)
```

Выполняет присваивание this->parser_.diagnostic_text_ из diagnostic_text. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 5987–5990

```
5989 Записывает в this->parser_.diagnostic_text_ значение diagnostic_text
```

<a id="sym-1717918"></a>

## boost::parser::callback_rule::with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 5993 · function

```
auto boost::parser::callback_rule::with(T && x,Ts &&...xs) const
```

AST · строки 5993–6012

```
5995 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<ParamsTuple> && "If you're seeing this, you tried to chain calls on a " "callback_rule, like 'rule.with(foo).with(bar)'.  Quit it!'"))
5999 Операция — using params_tuple_type = decltype(detail::hl::make_tuple( static_cast<T &&>(x), static_cast<Ts &&>(xs)...));
6001 Операция — using rule_parser_type = rule_parser< true, TagType, Attribute, LocalState, params_tuple_type>;
6007 Операция — using result_type = parser_interface<rule_parser_type>;
6008 Возвращает result_type{rule_parser_type{ this->parser_.diagnostic_text_, detail::hl::make_tuple( static_cast<T &&>(x), static_cast<Ts &&>(xs)...)}}
```

<a id="sym-1717919"></a>

## boost::parser::or_parser::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6095 · function

```
auto boost::parser::or_parser::prepend(parser_interface<Parser> parser) const
```

AST · строки 6095–6111

```
6107 Вызывает BOOST_PARSER_ASSERT(!detail::is_unconditional_eps<Parser>{})
6108 Возвращает parser_interface{ or_parser<decltype(detail::hl::prepend(parsers_, parser.parser_))>{ detail::hl::prepend(parsers_, parser.parser_)}}
```

<a id="sym-1717920"></a>

## boost::parser::or_parser::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6115 · function

```
auto boost::parser::or_parser::append(parser_interface<Parser> parser) const
```

AST · строки 6115–6138

```
6127 Вызывает BOOST_PARSER_ASSERT(!detail::is_unconditional_eps_v<decltype( detail::hl::back(parsers_))>)
6129 Если (detail::is_or_p<Parser>{})
6130   Возвращает parser_interface{or_parser<decltype( detail::hl::concat(parsers_, parser.parser_.parsers_))>{ detail::hl::concat(parsers_, parser.parser_.parsers_)}}
6133 Иначе
6134   Возвращает parser_interface{or_parser<decltype( detail::hl::append(parsers_, parser.parser_))>{ detail::hl::append(parsers_, parser.parser_)}}
```

<a id="sym-1717921"></a>

## boost::parser::perm_parser::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6142 · function

```
auto boost::parser::perm_parser::prepend(parser_interface<Parser> parser) const
```

AST · строки 6142–6152

```
6148 Вызывает BOOST_PARSER_ASSERT(!detail::is_eps_p<Parser>{})
6149 Возвращает parser_interface{perm_parser< decltype(detail::hl::prepend(parsers_, parser.parser_)), detail::nope>{detail::hl::prepend(parsers_, parser.parser_)}}
```

<a id="sym-1717922"></a>

## boost::parser::perm_parser::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6156 · function

```
auto boost::parser::perm_parser::append(parser_interface<Parser> parser) const
```

AST · строки 6156–6173

```
6162 Вызывает BOOST_PARSER_ASSERT(!detail::is_eps_p<Parser>{})
6163 Если (detail::is_perm_p<Parser>{})
6164   Возвращает parser_interface{perm_parser< decltype(detail::hl::concat(parsers_, parser.parser_.parsers_)), detail::nope>{ detail::hl::concat(parsers_, parser.parser_.parsers_)}}
6168 Иначе
6169   Возвращает parser_interface{perm_parser< decltype(detail::hl::append(parsers_, parser.parser_)), detail::nope>{detail::hl::append(parsers_, parser.parser_)}}
```

<a id="sym-1717923"></a>

## boost::parser::seq_parser::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6181 · function

```
auto boost::parser::seq_parser::prepend(parser_interface<Parser> parser) const
```

AST · строки 6181–6199

```
6184 Операция — using combining_groups = detail::combining_t<ParserTuple, CombiningGroups>;
6186 Операция — using final_combining_groups = decltype(detail::hl::prepend(combining_groups{}, llong<0>{}));
6188 Операция — using backtracking = decltype(detail::hl::prepend( detail::hl::prepend( detail::hl::drop_front(BacktrackingTuple{}), std::bool_constant<AllowBacktracking>{}), std::true_type{}));
6193 Операция — using parser_t = seq_parser< decltype(detail::hl::prepend(parsers_, parser.parser_)), backtracking, final_combining_groups>;
6197 Возвращает parser_interface{ parser_t{detail::hl::prepend(parsers_, parser.parser_)}}
```

<a id="sym-1717924"></a>

## boost::parser::seq_parser::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6207 · function

```
auto boost::parser::seq_parser::append(parser_interface<Parser> parser) const
```

AST с фрагментами · строки 6207–6241

```
6210 Операция — using combining_groups = detail::combining_t<ParserTuple, CombiningGroups>;
6212 Если (detail::is_seq_p<Parser>{})
6213   Операция — using parser_combining_groups = detail::combining_t< decltype(parser.parser_.parsers_), typename Parser::combining_groups>;
6216   Операция — using final_combining_groups = detail:: combined_combining_t<combining_groups, parser_combining_groups>;
6218   Операция — using rhs_backtracking = decltype(detail::hl::prepend( detail::hl::drop_front(typename Parser::backtracking{}), std::bool_constant<AllowBacktracking>{}));
6221   Операция — using backtracking = decltype(detail::hl::concat( BacktrackingTuple{}, rhs_backtracking{}));
6223   Операция — using parser_t = seq_parser< decltype(detail::hl::concat(parsers_, parser.parser_.parsers_)), backtracking, final_combining_groups>;
6227   Возвращает parser_interface{parser_t{ detail::hl::concat(parsers_, parser.parser_.parsers_)}}
6229 Иначе
6230   Операция — using final_combining_groups = decltype(detail::hl::append(combining_groups{}, llong<0>{}));
6232   Операция — using backtracking = decltype(detail::hl::append( BacktrackingTuple{}, std::bool_constant<AllowBacktracking>{}));
6234   Операция — using parser_t = seq_parser< decltype(detail::hl::append(parsers_, parser.parser_)), backtracking, final_combining_groups>;
6238   Возвращает parser_interface{ parser_t{detail::hl::append(parsers_, parser.parser_)}}
```

<a id="sym-1717925"></a>

## boost::parser::directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6255 · function

```
auto boost::parser::directive::operator [](parser_interface<Parser2> rhs) const
```

AST · строки 6255–6258

```
6257 Возвращает parser_interface{Parser<Parser2>{rhs.parser_}}
```

<a id="sym-1717926"></a>

## boost::parser::repeat_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6294 · function

```
auto boost::parser::repeat_directive::operator [](parser_interface<Parser2> rhs) const
```

AST · строки 6294–6300

```
6296 Операция — using repeat_parser_type = repeat_parser<Parser2, detail::nope, MinType, MaxType>;
6298 Возвращает parser_interface{ repeat_parser_type{rhs.parser_, min_, max_}}
```

<a id="sym-1717927"></a>

## boost::parser::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6310 · function

```
repeat_directive<T,T> boost::parser::repeat(T n)
```

AST · строки 6310–6313

```
6312 Возвращает repeat_directive<T, T>{n, n}
```

<a id="sym-1717928"></a>

## boost::parser::repeat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6321 · function

```
repeat_directive<MinType,MaxType> boost::parser::repeat(MinType min_,MaxType max_)
```

AST · строки 6321–6324

```
6323 Возвращает repeat_directive<MinType, MaxType>{min_, max_}
```

<a id="sym-1717929"></a>

## boost::parser::delimiter_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6334 · function

```
auto boost::parser::delimiter_directive::operator [](parser_interface<perm_parser<ParserTuple,DelimiterParser2>> rhs) const
```

AST · строки 6334–6341

```
6338 Операция — using parser_type = perm_parser<ParserTuple, DelimiterParser>;
6339 Возвращает parser_interface{ parser_type{rhs.parser_.parsers_, delimiter_parser_}}
```

<a id="sym-1717930"></a>

## boost::parser::delimiter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6351 · function

```
delimiter_directive<DelimiterParser> boost::parser::delimiter(parser_interface<DelimiterParser> delimiter_parser)
```

AST · строки 6351–6354

```
6353 Возвращает delimiter_directive<DelimiterParser>{delimiter_parser.parser_}
```

<a id="sym-1717931"></a>

## boost::parser::skip_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6365 · function

```
auto boost::parser::skip_directive::operator [](parser_interface<Parser> rhs) const
```

AST · строки 6365–6369

```
6367 Возвращает parser_interface{ skip_parser<Parser, SkipParser>{rhs.parser_, skip_parser_}}
```

<a id="sym-1717932"></a>

## boost::parser::skip_directive::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6374 · function

```
auto boost::parser::skip_directive::operator ()(parser_interface<SkipParser2> skip_parser) const
```

AST · строки 6374–6381

```
6376 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<SkipParser> && "If you're seeing this, you tried to chain calls on skip, " "like 'skip(foo)(bar)'.  Quit it!'"))
6380 Возвращает skip_directive<parser_interface<SkipParser2>>{skip_parser}
```

<a id="sym-1717933"></a>

## boost::parser::merge_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6401 · function

```
auto boost::parser::merge_directive::operator [](parser_interface<seq_parser<ParserTuple,BacktrackingTuple,CombiningGroups>> rhs) const
```

AST · строки 6401–6408

```
6405 Возвращает parser_interface{ seq_parser<ParserTuple, BacktrackingTuple, detail::merge_t>{ rhs.parser_.parsers_}}
```

<a id="sym-1717934"></a>

## boost::parser::separate_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6429 · function

```
auto boost::parser::separate_directive::operator [](parser_interface<seq_parser<ParserTuple,BacktrackingTuple,CombiningGroups>> rhs) const
```

AST · строки 6429–6436

```
6433 Возвращает parser_interface{ seq_parser<ParserTuple, BacktrackingTuple, detail::separate_t>{ rhs.parser_.parsers_}}
```

<a id="sym-1717935"></a>

## boost::parser::transform_directive::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6454 · function

```
auto boost::parser::transform_directive::operator [](parser_interface<Parser> rhs) const
```

AST · строки 6454–6458

```
6456 Возвращает parser_interface{ transform_parser<Parser, F>{rhs.parser_, f_}}
```

<a id="sym-1717936"></a>

## boost::parser::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6466 · function

```
auto boost::parser::transform(F f)
```

AST · строки 6466–6469

```
6468 Возвращает transform_directive<F>{std::move(f)}
```

<a id="sym-1717937"></a>

## boost::parser::eps_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6484 · function

```
detail::nope boost::parser::eps_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 6484–6503

```
6492 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, detail::global_nope);
6494 Объявляет — BOOST_PARSER_SUBRANGE const where(first, first);
6495 Объявляет — auto const predicate_context = detail::make_action_context( context, detail::global_nope, where);
6501 Записывает в success значение pred_(predicate_context)
6502 Возвращает {}
```

<a id="sym-1717938"></a>

## boost::parser::eps_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6511 · function

```
void boost::parser::eps_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 6511–6530

```
6520 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
6522 Объявляет — BOOST_PARSER_SUBRANGE const where(first, first);
6523 Объявляет — auto const predicate_context = detail::make_action_context( context, detail::global_nope, where);
6529 Записывает в success значение pred_(predicate_context)
```

<a id="sym-1717939"></a>

## boost::parser::eps_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6535 · function

```
auto boost::parser::eps_parser::operator ()(Predicate2 pred) const
```

AST · строки 6535–6542

```
6537 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<Predicate> && "If you're seeing this, you tried to chain calls on eps, " "like 'eps(foo)(bar)'.  Quit it!'"))
6541 Возвращает parser_interface{eps_parser<Predicate2>{std::move(pred)}}
```

<a id="sym-1717940"></a>

## boost::parser::eoi_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6563 · function

```
detail::nope boost::parser::eoi_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 6563–6576

```
6571 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, detail::global_nope);
6573 Если (first != last)
6574   Записывает в success значение false
6575 Возвращает {}
```

<a id="sym-1717941"></a>

## boost::parser::eoi_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6584 · function

```
void boost::parser::eoi_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 6584–6597

```
6593 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
6595 Если (first != last)
6596   Записывает в success значение false
```

<a id="sym-1717942"></a>

## boost::parser::attr_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6615 · function

```
auto boost::parser::attr_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const &,detail::flags flags,bool &) const
```

AST · строки 6615–6626

```
6623 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, detail::global_nope);
6625 Возвращает detail::resolve(context, attr_)
```

<a id="sym-1717943"></a>

## boost::parser::attr_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6634 · function

```
void boost::parser::attr_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute_ & retval) const
```

AST · строки 6634–6647

```
6643 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
6645 Если (detail::gen_attrs(flags))
6646   Вызывает detail::assign_copy(retval, detail::resolve(context, attr_))
```

<a id="sym-1717944"></a>

## boost::parser::attr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6657 · function

```
auto boost::parser::attr(Attribute a)
```

AST · строки 6657–6660

```
6659 Возвращает parser_interface{attr_parser<Attribute>{std::move(a)}}
```

<a id="sym-1717945"></a>

## boost::parser::char_parser::char_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6667 · function

```
boost::parser::char_parser::char_parser()
```

AST · строки 6667–6667

```
6667 Пустое тело функции.
```

<a id="sym-1717946"></a>

## boost::parser::char_parser::char_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6668 · function

```
boost::parser::char_parser::char_parser(Expected expected)
```

AST · строки 6668–6668

```
6668 Инициализирует — : expected_(expected)
6668 Пустое тело функции.
```

<a id="sym-1717947"></a>

## boost::parser::char_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6681 · function

```
attribute_type<decltype(* first) > boost::parser::char_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 6681–6692

```
6689 Объявляет — attribute_type<decltype(*first)> retval{};
6690 Вызывает call(first, last, context, skip, flags, success, retval)
6691 Возвращает retval
```

<a id="sym-1717948"></a>

## boost::parser::char_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6700 · function

```
void boost::parser::char_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 6700–6723

```
6709 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
6712 Если (first == last)
6713   Записывает в success значение false
6714   Завершает вызов без значения
6716 Объявляет — attribute_type<decltype(*first)> const x = *first;
6717 Если (detail::unequal(context, x, expected_))
6718   Записывает в success значение false
6719   Завершает вызов без значения
6721 Вызывает detail::assign(retval, x)
6722 Операция — ++first
```

<a id="sym-1717949"></a>

## boost::parser::char_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6738 · function

```
requires (!parsable_range_like<T>)auto boost::parser::char_parser::operator ()(T x) const
```

AST · строки 6738–6746

```
6740 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<Expected> && "If you're seeing this, you tried to chain calls on char_, " "like 'char_('a')('b')'.  Quit it!'"))
6744 Возвращает parser_interface{ char_parser<T, AttributeType>{std::move(x)}}
```

<a id="sym-1717950"></a>

## boost::parser::char_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6751 · function

```
auto boost::parser::char_parser::operator ()(LoType lo,HiType hi) const
```

AST · строки 6751–6761

```
6753 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<Expected> && "If you're seeing this, you tried to chain calls on char_, " "like 'char_('a', 'b')('c', 'd')'.  Quit it!'"))
6757 Операция — using char_pair_t = detail::char_pair<LoType, HiType>;
6758 Операция — using char_parser_t = char_parser<char_pair_t, AttributeType>;
6759 Возвращает parser_interface( char_parser_t(char_pair_t{std::move(lo), std::move(hi)}))
```

<a id="sym-1717951"></a>

## boost::parser::char_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6777 · function

```
auto boost::parser::char_parser::operator ()(R && r) const
```

AST · строки 6777–6793

```
6779 Вызывает BOOST_PARSER_ASSERT( ((!std::is_rvalue_reference_v<R &&> || !detail::is_range<detail::remove_cv_ref_t<R>>) && "It looks like you tried to pass an rvalue range to " "char_().  Don't do that, or you'll end up with dangling " "references."))
6785 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<Expected> && "If you're seeing this, you tried to chain calls on char_, " "like 'char_(char-set)(char-set)'.  Quit it!'"))
6789 Объявляет — auto chars = detail::make_char_range<false>(r);
6790 Операция — using char_range_t = decltype(chars);
6791 Операция — using char_parser_t = char_parser<char_range_t, AttributeType>;
6792 Возвращает parser_interface(char_parser_t(chars))
```

<a id="sym-1717952"></a>

## boost::parser::char_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6813 · function

```
requires std::same_as<std::ranges::range_value_t<R>,char32_t> auto boost::parser::char_parser::operator ()(sorted_t,R && r) const
```

AST · строки 6813–6829

```
6815 Вызывает BOOST_PARSER_ASSERT( ((!std::is_rvalue_reference_v<R &&> || !detail::is_range<detail::remove_cv_ref_t<R>>) && "It looks like you tried to pass an rvalue range to " "char_().  Don't do that, or you'll end up with dangling " "references."))
6821 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<Expected> && "If you're seeing this, you tried to chain calls on char_, " "like 'char_(char-set)(char-set)'.  Quit it!'"))
6825 Объявляет — auto chars = detail::make_char_range<true>(r);
6826 Операция — using char_range_t = decltype(chars);
6827 Операция — using char_parser_t = char_parser<char_range_t, AttributeType>;
6828 Возвращает parser_interface(char_parser_t(chars))
```

<a id="sym-1717953"></a>

## boost::parser::digit_parser::digit_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6836 · function

```
boost::parser::digit_parser::digit_parser()
```

AST · строки 6836–6836

```
6836 Пустое тело функции.
```

<a id="sym-1717954"></a>

## boost::parser::digit_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6846 · function

```
attribute_type<decltype(* first) > boost::parser::digit_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 6846–6857

```
6854 Объявляет — attribute_type<decltype(*first)> retval{};
6855 Вызывает call(first, last, context, skip, flags, success, retval)
6856 Возвращает retval
```

<a id="sym-1717955"></a>

## boost::parser::digit_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6865 · function

```
void boost::parser::digit_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 6865–6896

```
6874 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
6877 Если (first == last)
6878   Записывает в success значение false
6879   Завершает вызов без значения
6881 Объявляет — attribute_type<decltype(*first)> const x = *first;
6882 Объявляет — char32_t const x_cmp = x;
6883 Если (x_cmp < U'\x0100' && (x_cmp < U'0' || U'9' < x_cmp))
6884   Записывает в success значение false
6885   Завершает вызов без значения
6887 Объявляет — char32_t const * it = std::upper_bound( std::begin(zero_cps) + 1, std::end(zero_cps), x_cmp);
6889 Если (it == std::begin(zero_cps) || x_cmp < *(it - 1) || *(it - 1) + 9 < x_cmp)
6891   Записывает в success значение false
6892   Завершает вызов без значения
6894 Вызывает detail::assign(retval, x)
6895 Операция — ++first
```

<a id="sym-1717956"></a>

## boost::parser::char_set_parser::char_set_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6976 · function

```
BOOST_PARSER_ALGO_CONSTEXPR boost::parser::char_set_parser::char_set_parser()
```

AST · строки 6976–6987

```
6978 Объявляет — auto const & chars = detail::char_set<Tag>::chars;
6979 Объявляет — auto const first = std::begin(chars);
6980 Объявляет — auto const last = std::end(chars);
6981 Объявляет — auto it = std::upper_bound(first, last, 0x100, [](auto x, auto y){ using common_t = std::common_type_t<decltype(x), decltype(x)>; return (common_t)x < (common_t)y; });
6985 Если (it != last)
6986   Записывает в one_byte_offset_ значение int(it - first)
```

<a id="sym-1717957"></a>

## boost::parser::char_set_parser::char_set_parser::__anone2b47ce90f02

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6981 · function

```
boost::parser::char_set_parser::char_set_parser::__anone2b47ce90f02(auto x, auto y)
```

Лямбда AST · строки 6981–6984

```
6981 Захват лямбды — []
6982 Операция — using common_t = std::common_type_t<decltype(x), decltype(x)>;
6983 Возвращает (common_t)x < (common_t)y
```

<a id="sym-1717958"></a>

## boost::parser::char_set_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 6997 · function

```
attribute_type<decltype(* first) > boost::parser::char_set_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 6997–7008

```
7005 Объявляет — attribute_type<decltype(*first)> retval{};
7006 Вызывает call(first, last, context, skip, flags, success, retval)
7007 Возвращает retval
```

<a id="sym-1717959"></a>

## boost::parser::char_set_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7016 · function

```
void boost::parser::char_set_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7016–7059

```
7025 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7028 Если (first == last)
7029   Записывает в success значение false
7030   Завершает вызов без значения
7033 Объявляет — auto const & chars = detail::char_set<Tag>::chars;
7034 Объявляет — attribute_type<decltype(*first)> const x = *first;
7035 Объявляет — uint32_t const x_cmp = x;
7036 Если (x_cmp < U'\x0100')
7037   Объявляет — uint32_t const * it = std::lower_bound( std::begin(chars), std::begin(chars) + one_byte_offset_, x_cmp);
7041   Если (it != std::end(chars) && *it == x_cmp)
7042     Вызывает detail::assign(retval, x_cmp)
7043     Операция — ++first
7044   Иначе
7045     Записывает в success значение false
7047   Завершает вызов без значения
7050 Объявляет — uint32_t const * it = std::lower_bound( std::begin(chars) + one_byte_offset_, std::end(chars), x_cmp);
7052 Если (it != std::end(chars) && *it == x_cmp)
7053   Вызывает detail::assign(retval, x_cmp)
7054   Операция — ++first
7055   Завершает вызов без значения
7058 Записывает в success значение false
```

<a id="sym-1717960"></a>

## boost::parser::char_subrange_parser::char_subrange_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7067 · function

```
boost::parser::char_subrange_parser::char_subrange_parser()
```

AST · строки 7067–7067

```
7067 Пустое тело функции.
```

<a id="sym-1717961"></a>

## boost::parser::char_subrange_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7077 · function

```
attribute_type<decltype(* first) > boost::parser::char_subrange_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 7077–7088

```
7085 Объявляет — attribute_type<decltype(*first)> retval{};
7086 Вызывает call(first, last, context, skip, flags, success, retval)
7087 Возвращает retval
```

<a id="sym-1717962"></a>

## boost::parser::char_subrange_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7096 · function

```
void boost::parser::char_subrange_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7096–7123

```
7105 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7108 Если (first == last)
7109   Записывает в success значение false
7110   Завершает вызов без значения
7112 Объявляет — attribute_type<decltype(*first)> const x = *first;
7113 Объявляет — char32_t const x_cmp = x;
7114 Записывает в success значение false
7115 Перебор — for (auto subrange : detail::char_subranges<Tag>::ranges)
7116   Если (subrange.lo_ <= x_cmp && x_cmp <= subrange.hi_)
7117     Записывает в success значение true
7118     Вызывает detail::assign(retval, x)
7119     Операция — ++first
7120     Завершает вызов без значения
```

<a id="sym-1717963"></a>

## boost::parser::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7164 · function

```
auto boost::parser::lit(char c)
```

AST · строки 7164–7164

```
7164 Возвращает omit[char_(c)]
```

<a id="sym-1717964"></a>

## boost::parser::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7168 · function

```
auto boost::parser::lit(char8_t c)
```

AST · строки 7168–7168

```
7168 Возвращает omit[char_(c)]
```

<a id="sym-1717965"></a>

## boost::parser::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7172 · function

```
auto boost::parser::lit(char32_t c)
```

AST · строки 7172–7172

```
7172 Возвращает omit[char_(c)]
```

<a id="sym-1717966"></a>

## boost::parser::string_parser::string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7179 · function

```
boost::parser::string_parser::string_parser()
```

AST · строки 7179–7179

```
7179 Инициализирует — : expected_first_(), expected_last_()
7179 Пустое тело функции.
```

<a id="sym-1717967"></a>

## boost::parser::string_parser::string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7189 · function

```
boost::parser::string_parser::string_parser(R && r)
```

AST · строки 7189–7192

```
7189 Инициализирует — : expected_first_(detail::make_view_begin(r)), expected_last_(detail::make_view_end(r))
7192 Пустое тело функции.
```

<a id="sym-1717968"></a>

## boost::parser::string_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7199 · function

```
std::string boost::parser::string_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 7199–7210

```
7207 Объявляет — std::string retval;
7208 Вызывает call(first, last, context, skip, flags, success, retval)
7209 Возвращает retval
```

<a id="sym-1717969"></a>

## boost::parser::string_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7218 · function

```
void boost::parser::string_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7218–7274

```
7227 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7230 Если (first == last)
7231   Записывает в success значение false
7232   Завершает вызов без значения
7235 Если (std::is_same_v< detail::remove_cv_ref_t<decltype(*first)>, char32_t>)
7238   Объявляет — auto const cps = BOOST_PARSER_SUBRANGE(expected_first_, expected_last_) | detail::text::as_utf32;
7242   Объявляет — auto const mismatch = detail::no_case_aware_string_mismatch( first, last, cps.begin(), cps.end(), context.no_case_depth_);
7248   Если (mismatch.second != cps.end())
7249     Записывает в success значение false
7250     Завершает вызов без значения
7253   Вызывает detail::append( retval, first, mismatch.first, detail::gen_attrs(flags))
7256   Записывает в first значение mismatch.first
7257 Иначе
7258   Объявляет — auto const mismatch = detail::no_case_aware_string_mismatch( first, last, expected_first_, expected_last_, context.no_case_depth_);
7264   Если (mismatch.second != expected_last_)
7265     Записывает в success значение false
7266     Завершает вызов без значения
7269   Вызывает detail::append( retval, first, mismatch.first, detail::gen_attrs(flags))
7272   Записывает в first значение mismatch.first
```

<a id="sym-1717970"></a>

## boost::parser::string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7285 · prototype

```
boost::parser::string_parser(R r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1717971"></a>

## boost::parser::string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7298 · function

```
auto boost::parser::string(R && str)
```

AST · строки 7298–7301

```
7300 Возвращает parser_interface{string_parser(str)}
```

<a id="sym-1717972"></a>

## boost::parser::quoted_string_parser::quoted_string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7306 · function

```
boost::parser::quoted_string_parser::quoted_string_parser()
```

AST · строки 7306–7306

```
7306 Инициализирует — : chs_(), ch_('"')
7306 Пустое тело функции.
```

<a id="sym-1717973"></a>

## boost::parser::quoted_string_parser::quoted_string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7316 · function

```
boost::parser::quoted_string_parser::quoted_string_parser(R && r,parser_interface<CharParser> char_p=parser_interface{CharParser()})
```

AST · строки 7316–7323

```
7319 Инициализирует — : chs_((R &&)r), char_p_(char_p), ch_(0)
7322 Вызывает BOOST_PARSER_DEBUG_ASSERT(r.begin() != r.end())
```

<a id="sym-1717974"></a>

## boost::parser::quoted_string_parser::quoted_string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7333 · function

```
boost::parser::quoted_string_parser::quoted_string_parser(R && r,Escapes escapes,parser_interface<CharParser> char_p=parser_interface{CharParser()})
```

AST · строки 7333–7341

```
7337 Инициализирует — : chs_((R &&)r), escapes_(escapes), char_p_(char_p), ch_(0)
7340 Вызывает BOOST_PARSER_DEBUG_ASSERT(r.begin() != r.end())
```

<a id="sym-1717975"></a>

## boost::parser::quoted_string_parser::quoted_string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7343 · function

```
boost::parser::quoted_string_parser::quoted_string_parser(char32_t cp,parser_interface<CharParser> char_p=parser_interface{CharParser()})
```

AST · строки 7343–7348

```
7346 Инициализирует — : chs_(), char_p_(char_p), ch_(cp)
7348 Пустое тело функции.
```

<a id="sym-1717976"></a>

## boost::parser::quoted_string_parser::quoted_string_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7350 · function

```
boost::parser::quoted_string_parser::quoted_string_parser(char32_t cp,Escapes escapes,parser_interface<CharParser> char_p=parser_interface{CharParser()})
```

AST · строки 7350–7356

```
7354 Инициализирует — : chs_(), escapes_(escapes), char_p_(char_p), ch_(cp)
7356 Пустое тело функции.
```

<a id="sym-1717977"></a>

## boost::parser::quoted_string_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7363 · function

```
std::string boost::parser::quoted_string_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 7363–7374

```
7371 Объявляет — std::string retval;
7372 Вызывает call(first, last, context, skip, flags, success, retval)
7373 Возвращает retval
```

<a id="sym-1717978"></a>

## boost::parser::quoted_string_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7382 · function

```
void boost::parser::quoted_string_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7382–7465

```
7391 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7394 Если (first == last)
7395   Записывает в success значение false
7396   Завершает вызов без значения
7399 Объявляет — auto const prev_first = first;
7401 Объявляет — auto append = [&retval, gen_attrs = detail::gen_attrs(flags)](auto & ctx) { detail::move_back(retval, _attr(ctx), gen_attrs); };
7406 Объявляет — auto quote_ch = [&]() { if constexpr (detail::is_nope_v<Quotes>) { detail::remove_cv_ref_t<decltype(*first)> curr = *first; if ((char32_t)curr == ch_) ++first; else success = false; return ch_; } else { detail::remove_cv_ref_t<decltype(*first)> const ch = *first; bool found = false; if constexpr (std:: is_same_v<decltype(ch), char32_t const>) { auto r = chs_ | detail::text::as_utf32; found = detail::text::find(r.begin(), r.end(), ch) != r.end(); } else { found = detail::text::find( chs_.begin(), chs_.end(), ch) != chs_.end(); } if (found) ++first; else success = false; return ch; } };
7434 Объявляет — auto const ch = quote_ch();
7435 Если (!success)
7436   Завершает вызов без значения
7438 Объявляет — decltype(ch) const backslash_and_delim[] = {'\\', ch};
7439 Объявляет — auto const back_delim = char_(backslash_and_delim);
7441 Объявляет — auto make_parser = [&]() { if constexpr (detail::is_nope_v<Escapes>) { return *((lit('\\') >> back_delim) | (char_p_ - back_delim))[append] > ch; } else { return *((lit('\\') >> back_delim)[append] | (lit('\\') >> parser_interface(escapes_))[append] | (char_p_ - back_delim)[append]) > ch; } };
7452 Объявляет — auto const p = make_parser();
7453 Вызывает p.parser_.call( first, last, context, skip, detail::disable_skip(flags), success)
7461 Если (!success)
7462   Записывает в retval значение Attribute()
7463   Записывает в first значение prev_first
```

<a id="sym-1717979"></a>

## boost::parser::quoted_string_parser::call::__anone2b47ce91002

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7402 · function

```
boost::parser::quoted_string_parser::call::__anone2b47ce91002(auto & ctx)
```

Лямбда AST · строки 7402–7404

```
7401 Захват лямбды — [&retval, gen_attrs = detail::gen_attrs(flags)]
7403 Вызывает detail::move_back(retval, _attr(ctx), gen_attrs)
```

<a id="sym-1717980"></a>

## boost::parser::quoted_string_parser::call::__anone2b47ce91102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7406 · function

```
boost::parser::quoted_string_parser::call::__anone2b47ce91102()
```

Лямбда AST · строки 7406–7432

```
7406 Захват лямбды — [&]
7407 Если (detail::is_nope_v<Quotes>)
7408   Объявляет — detail::remove_cv_ref_t<decltype(*first)> curr = *first;
7409   Если ((char32_t)curr == ch_)
7410     Операция — ++first
7411   Иначе
7412     Записывает в success значение false
7413   Возвращает ch_
7414 Иначе
7415   Объявляет — detail::remove_cv_ref_t<decltype(*first)> const ch = *first;
7416   Объявляет — bool found = false;
7417   Если (std:: is_same_v<decltype(ch), char32_t const>)
7419     Объявляет — auto r = chs_ | detail::text::as_utf32;
7420     Записывает в found значение detail::text::find(r.begin(), r.end(), ch) != r.end()
7422   Иначе
7423     Записывает в found значение detail::text::find( chs_.begin(), chs_.end(), ch) != chs_.end()
7426   Если (found)
7427     Операция — ++first
7428   Иначе
7429     Записывает в success значение false
7430   Возвращает ch
```

<a id="sym-1717981"></a>

## boost::parser::quoted_string_parser::call::__anone2b47ce91202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7441 · function

```
boost::parser::quoted_string_parser::call::__anone2b47ce91202()
```

Лямбда AST · строки 7441–7450

```
7441 Захват лямбды — [&]
7442 Если (detail::is_nope_v<Escapes>)
7443   Возвращает *((lit('\\') >> back_delim) | (char_p_ - back_delim))[append] > ch
7445 Иначе
7446   Возвращает *((lit('\\') >> back_delim)[append] | (lit('\\') >> parser_interface(escapes_))[append] | (char_p_ - back_delim)[append]) > ch
```

<a id="sym-1717982"></a>

## boost::parser::quoted_string_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7480 · function

```
requires (!parsable_range_like<T>)auto boost::parser::quoted_string_parser::operator ()(T x,parser_interface<Parser> char_p=char_) const
```

AST · строки 7480–7492

```
7482 Если (!detail::is_nope_v<Quotes>)
7483   Вызывает BOOST_PARSER_ASSERT( (chs_.empty() && ch_ == '"' && "If you're seeing this, you tried to chain calls on " "quoted_string, like 'quoted_string('\"')('\\'')'.  Quit " "it!'"))
7489 Возвращает parser_interface( quoted_string_parser<detail::nope, detail::nope, Parser>( std::move(x), char_p))
```

<a id="sym-1717983"></a>

## boost::parser::quoted_string_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7512 · function

```
auto boost::parser::quoted_string_parser::operator ()(R && r,parser_interface<Parser> char_p=char_) const
```

AST · строки 7512–7537

```
7515 Вызывает BOOST_PARSER_ASSERT((( !std::is_rvalue_reference_v<R &&> || !detail::is_range<detail::remove_cv_ref_t< R>>)&&"It looks like you tried to pass an rvalue range to " "quoted_string().  Don't do that, or you'll end up " "with dangling references."))
7521 Если (!detail::is_nope_v<Quotes>)
7522   Вызывает BOOST_PARSER_ASSERT( (chs_.empty() && ch_ == '"' && "If you're seeing this, you tried to chain calls on " "quoted_string, like " "'quoted_string(char-range)(char-range)'.  Quit it!'"))
7528 Возвращает parser_interface( quoted_string_parser< decltype(BOOST_PARSER_SUBRANGE( detail::make_view_begin(r), detail::make_view_end(r))), detail::nope, Parser>( BOOST_PARSER_SUBRANGE( detail::make_view_begin(r), detail::make_view_end(r)), char_p))
```

<a id="sym-1717984"></a>

## boost::parser::quoted_string_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7558 · function

```
requires (!parsable_range_like<T>)auto boost::parser::quoted_string_parser::operator ()(T x,symbols<U> const & escapes,parser_interface<Parser> char_p=char_) const
```

AST · строки 7558–7575

```
7563 Если (!detail::is_nope_v<Quotes>)
7564   Вызывает BOOST_PARSER_ASSERT( (chs_.empty() && ch_ == '"' && "If you're seeing this, you tried to chain calls on " "quoted_string, like 'quoted_string('\"')('\\'')'.  Quit " "it!'"))
7570 Объявляет — auto symbols = symbol_parser(escapes.parser_);
7571 Объявляет — auto parser = quoted_string_parser<detail::nope, decltype(symbols), Parser>( char32_t(x), symbols, char_p);
7574 Возвращает parser_interface(parser)
```

<a id="sym-1717985"></a>

## boost::parser::quoted_string_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7600 · function

```
auto boost::parser::quoted_string_parser::operator ()(R && r,symbols<T> const & escapes,parser_interface<Parser> char_p=char_) const
```

AST · строки 7600–7626

```
7605 Вызывает BOOST_PARSER_ASSERT((( !std::is_rvalue_reference_v<R &&> || !detail::is_range<detail::remove_cv_ref_t< R>>)&&"It looks like you tried to pass an rvalue range to " "quoted_string().  Don't do that, or you'll end up " "with dangling references."))
7611 Если (!detail::is_nope_v<Quotes>)
7612   Вызывает BOOST_PARSER_ASSERT( (chs_.empty() && ch_ == '"' && "If you're seeing this, you tried to chain calls on " "quoted_string, like " "'quoted_string(char-range)(char-range)'.  Quit it!'"))
7618 Объявляет — auto symbols = symbol_parser(escapes.parser_);
7619 Объявляет — auto quotes = BOOST_PARSER_SUBRANGE( detail::make_view_begin(r), detail::make_view_end(r));
7621 Объявляет — auto parser = quoted_string_parser< decltype(quotes), decltype(symbols), Parser>(quotes, symbols, char_p);
7625 Возвращает parser_interface(parser)
```

<a id="sym-1717986"></a>

## boost::parser::lit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7661 · function

```
auto boost::parser::lit(R && str)
```

AST · строки 7661–7664

```
7663 Возвращает omit[parser::string(str)]
```

<a id="sym-1717987"></a>

## boost::parser::ws_parser::ws_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7671 · function

```
boost::parser::ws_parser::ws_parser()
```

AST · строки 7671–7671

```
7671 Пустое тело функции.
```

<a id="sym-1717988"></a>

## boost::parser::ws_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7680 · function

```
detail::nope boost::parser::ws_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 7680–7691

```
7688 Объявляет — detail::nope nope;
7689 Вызывает call(first, last, context, skip, flags, success, nope)
7690 Возвращает {}
```

<a id="sym-1717989"></a>

## boost::parser::ws_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7699 · function

```
void boost::parser::ws_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7699–7772

```
7708 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7711 Если (first == last)
7712   Записывает в success значение false
7713   Завершает вызов без значения
7715 Объявляет — int const x = *first;
7716 Если (NewlinesOnly)
7717   Если (x == 0x000a)
7718     Операция — ++first
7719     Завершает вызов без значения
7721   Если (x == 0x000d)
7722     Операция — ++first
7723     Если (first != last && *first == 0x000a)
7724       Операция — ++first
7725     Завершает вызов без значения
7727   Если (0x000b == x || x == 0x000c || x == 0x0085 || x == 0x2028 || x == 0x2029)
7729     Операция — ++first
7730     Завершает вызов без значения
7732   Записывает в success значение false
7733 Иначе
7733   Если (NoNewlines)
7734     Если (x == 0x0020)
7735       Операция — ++first
7736       Завершает вызов без значения
7738     Если (x == 0x0009)
7739       Операция — ++first
7740       Завершает вызов без значения
7742     Если (x == 0x00a0 || x == 0x1680 || (0x2000 <= x && x <= 0x200a) || x == 0x202F || x == 0x205F || x == 0x3000)
7745       Операция — ++first
7746       Завершает вызов без значения
7748     Записывает в success значение false
7749   Иначе
7750     Если (x == 0x0020 || x == 0x000a)
7751       Операция — ++first
7752       Завершает вызов без значения
7754     Если (x == 0x000d)
7755       Операция — ++first
7756       Если (first != last && *first == 0x000a)
7757         Операция — ++first
7758       Завершает вызов без значения
7760     Если (0x0009 <= x && x <= 0x000c)
7761       Операция — ++first
7762       Завершает вызов без значения
7764     Если (x == 0x0085 || x == 0x00a0 || x == 0x1680 || (0x2000 <= x && x <= 0x200a) || x == 0x2028 || x == 0x2029 || x == 0x202F || x == 0x205F || x == 0x3000)
7767       Операция — ++first
7768       Завершает вызов без значения
7770     Записывает в success значение false
```

<a id="sym-1717990"></a>

## boost::parser::bool_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7847 · function

```
bool boost::parser::bool_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 7847–7858

```
7855 Объявляет — bool retval{};
7856 Вызывает call(first, last, context, skip, flags, success, retval)
7857 Возвращает retval
```

<a id="sym-1717991"></a>

## boost::parser::bool_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7866 · function

```
void boost::parser::bool_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7866–7902

```
7875 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7878 Объявляет — auto compare = [no_case = context.no_case_depth_](char32_t a, char32_t b) { if (no_case && 0x41 <= b && b < 0x5b) b += 0x20; return a == b; };
7887 Объявляет — char const t[] = "true";
7888 Если (detail::mismatch(t, t + 4, first, last, compare).first == t + 4)
7890   Вызывает std::advance(first, 4)
7891   Вызывает detail::assign(retval, true)
7892   Завершает вызов без значения
7894 Объявляет — char const f[] = "false";
7895 Если (detail::mismatch(f, f + 5, first, last, compare).first == f + 5)
7897   Вызывает std::advance(first, 5)
7898   Вызывает detail::assign(retval, false)
7899   Завершает вызов без значения
7901 Записывает в success значение false
```

<a id="sym-1717992"></a>

## boost::parser::bool_parser::call::__anone2b47ce91302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7879 · function

```
boost::parser::bool_parser::call::__anone2b47ce91302(char32_t a, char32_t b)
```

Лямбда AST · строки 7879–7883

```
7879 Захват лямбды — [no_case = context.no_case_depth_]
7880 Если (no_case && 0x41 <= b && b < 0x5b)
7881   Обновляет b операцией += с 0x20
7882 Возвращает a == b
```

<a id="sym-1717993"></a>

## boost::parser::uint_parser::uint_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7923 · function

```
boost::parser::uint_parser::uint_parser()
```

AST · строки 7923–7923

```
7923 Пустое тело функции.
```

<a id="sym-1717994"></a>

## boost::parser::uint_parser::uint_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7924 · function

```
boost::parser::uint_parser::uint_parser(Expected expected)
```

AST · строки 7924–7925

```
7924 Инициализирует — : expected_(expected)
7925 Пустое тело функции.
```

<a id="sym-1717995"></a>

## boost::parser::uint_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7932 · function

```
T boost::parser::uint_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 7932–7943

```
7940 Объявляет — T retval{};
7941 Вызывает call(first, last, context, skip, flags, success, retval)
7942 Возвращает retval
```

<a id="sym-1717996"></a>

## boost::parser::uint_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7951 · function

```
void boost::parser::uint_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success,Attribute & retval) const
```

AST · строки 7951–7971

```
7960 Объявляет — [[maybe_unused]] auto _ = detail::scoped_trace( *this, first, last, context, flags, retval);
7962 Объявляет — T attr = 0;
7963 Объявляет — auto const initial = first;
7964 Записывает в success значение detail::numeric::parse_int<false, Radix, MinDigits, MaxDigits>( first, last, attr)
7967 Если (first == initial || attr != detail::resolve(context, expected_))
7968   Записывает в success значение false
7969 Если (success)
7970   Вызывает detail::assign(retval, attr)
```

<a id="sym-1717997"></a>

## boost::parser::uint_parser::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 7976 · function

```
auto boost::parser::uint_parser::operator ()(Expected2 expected) const
```

AST · строки 7976–7985

```
7978 Вызывает BOOST_PARSER_ASSERT( (detail::is_nope_v<Expected> && "If you're seeing this, you tried to chain calls on this " "parser, like 'uint_(2)(3)'.  Quit it!'"))
7982 Операция — using parser_t = uint_parser<T, Radix, MinDigits, MaxDigits, Expected2>;
7984 Возвращает parser_interface{parser_t{expected}}
```

<a id="sym-1717998"></a>

## boost::parser::int_parser::int_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 8035 · function

```
boost::parser::int_parser::int_parser()
```

AST · строки 8035–8035

```
8035 Пустое тело функции.
```

<a id="sym-1717999"></a>

## boost::parser::int_parser::int_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 8036 · function

```
boost::parser::int_parser::int_parser(Expected expected)
```

AST · строки 8036–8037

```
8036 Инициализирует — : expected_(expected)
8037 Пустое тело функции.
```

<a id="sym-1718000"></a>

## boost::parser::int_parser::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/parser.hpp, строка 8044 · function

```
T boost::parser::int_parser::call(Iter & first,Sentinel last,Context const & context,SkipParser const & skip,detail::flags flags,bool & success) const
```

AST · строки 8044–8055

```
8052 Объявляет — T retval{};
8053 Вызывает call(first, last, context, skip, flags, success, retval)
8054 Возвращает retval
```

