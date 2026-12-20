# Записи 620001–621000

[По модулям](README.md) · [Предыдущий том](symbols-0620.md) · [Следующий том](symbols-0622.md)

<a id="sym-620001"></a>

## json_pointer::pop_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 159 · function

```
void json_pointer::pop_back()
```

AST · строки 159–167

```
161 Если (JSON_HEDLEY_UNLIKELY(empty()))
163   Вызывает JSON_THROW(detail::out_of_range::create(405, "JSON pointer has no parent", nullptr))
166 Вызывает reference_tokens.pop_back()
```

<a id="sym-620002"></a>

## json_pointer::back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 171 · function

```
const string_t & json_pointer::back() const
```

Границы Ctags · строки 171–179

```
173 Если (JSON_HEDLEY_UNLIKELY(empty()))
175   Вызывает JSON_THROW(detail::out_of_range::create(405, "JSON pointer has no parent", nullptr))
178 Возвращает reference_tokens.back()
```

<a id="sym-620003"></a>

## json_pointer::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 183 · function

```
void json_pointer::push_back(const string_t & token)
```

Передаёт управление reference_tokens.push_back с аргументами token. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает reference_tokens.push_back(token)
```

<a id="sym-620004"></a>

## json_pointer::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 190 · function

```
void json_pointer::push_back(string_t && token)
```

AST · строки 190–193

```
192 Вызывает reference_tokens.push_back(std::move(token))
```

<a id="sym-620005"></a>

## json_pointer::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 197 · function

```
bool json_pointer::empty() const
```

Возвращает результат reference_tokens.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает reference_tokens.empty()
```

<a id="sym-620006"></a>

## json_pointer::array_index

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 214 · function

```
BasicJsonType::size_type json_pointer::array_index(const string_t & s)
```

AST · строки 214–249

```
216 Операция — using size_type = typename BasicJsonType::size_type;
219 Если (JSON_HEDLEY_UNLIKELY(s.size() > 1 && s[0] == '0'))
221   Вызывает JSON_THROW(detail::parse_error::create(106, 0, detail::concat("array index '", s, "' must not begin with '0'"), nullptr))
225 Если (JSON_HEDLEY_UNLIKELY(s.size() > 1 && !(s[0] >= '1' && s[0] <= '9')))
227   Вызывает JSON_THROW(detail::parse_error::create(109, 0, detail::concat("array index '", s, "' is not a number"), nullptr))
230 Объявляет — const char* p = s.c_str();
231 Объявляет — char* p_end = nullptr;
232 Записывает в errno значение 0
233 Объявляет — unsigned long long res = std::strtoull(p, &p_end, 10);
234 Если (p == p_end // invalid input or empty string || errno == ERANGE // out of range || JSON_HEDLEY_UNLIKELY(static_cast<std::size_t>(p_end - p) != s.size()))
238   Вызывает JSON_THROW(detail::out_of_range::create(404, detail::concat("unresolved reference token '", s, "'"), nullptr))
243 Если (res >= static_cast<unsigned long long>((std::numeric_limits<size_type>::max)()))
245   Вызывает JSON_THROW(detail::out_of_range::create(410, detail::concat("array index ", s, " exceeds size_type"), nullptr))
248 Возвращает static_cast<size_type>(res)
```

<a id="sym-620007"></a>

## json_pointer::get_and_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 274 · function

```
BasicJsonType & json_pointer::get_and_create(BasicJsonType & j) const
```

Границы Ctags с фрагментами · строки 274–332

```
276 Объявляет — auto* result = &j;
280 Перебор — for (const auto& reference_token : reference_tokens)
282   Выбор ветви — switch (result->type())
284     Ветка detail::value_t::null
286       Если (reference_token == "0")
289         Записывает в result значение &result->operator[](0)
291       Иначе
294         Записывает в result значение &result->operator[](reference_token)
296       Выходит из ближайшего цикла или switch — break;
299     Ветка detail::value_t::object
302       Записывает в result значение &result->operator[](reference_token)
303       Выходит из ближайшего цикла или switch — break;
306     Ветка detail::value_t::array
309       Записывает в result значение &result->operator[](array_index<BasicJsonType>(reference_token))
310       Выходит из ближайшего цикла или switch — break;
319     Ветка detail::value_t::string
320     Ветка detail::value_t::boolean
321     Ветка detail::value_t::number_integer
322     Ветка detail::value_t::number_unsigned
323     Ветка detail::value_t::number_float
324     Ветка detail::value_t::binary
325     Ветка detail::value_t::discarded
326     Ветка default
327       Вызывает JSON_THROW(detail::type_error::create(313, "invalid value to unflatten", &j))
331 Возвращает *result
```

<a id="sym-620008"></a>

## json_pointer::get_unchecked

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 354 · function

```
BasicJsonType & json_pointer::get_unchecked(BasicJsonType * ptr) const
```

Границы Ctags с фрагментами · строки 354–413

```
356 Перебор — for (const auto& reference_token : reference_tokens)
359   Если (ptr->is_null())
362     Объявляет — const bool nums = std::all_of(reference_token.begin(), reference_token.end(), [](const unsigned char x) { return std::isdigit(x); });
370     Записывает в *ptr значение (nums || reference_token == "-") ? detail::value_t::array : detail::value_t::object
375   Выбор ветви — switch (ptr->type())
377     Ветка detail::value_t::object
380       Записывает в ptr значение &ptr->operator[](reference_token)
381       Выходит из ближайшего цикла или switch — break;
384     Ветка detail::value_t::array
386       Если (reference_token == "-")
389         Записывает в ptr значение &ptr->operator[](ptr->m_value.array->size())
391       Иначе
394         Записывает в ptr значение &ptr->operator[](array_index<BasicJsonType>(reference_token))
396       Выходит из ближайшего цикла или switch — break;
399     Ветка detail::value_t::null
400     Ветка detail::value_t::string
401     Ветка detail::value_t::boolean
402     Ветка detail::value_t::number_integer
403     Ветка detail::value_t::number_unsigned
404     Ветка detail::value_t::number_float
405     Ветка detail::value_t::binary
406     Ветка detail::value_t::discarded
407     Ветка default
408       Вызывает JSON_THROW(detail::out_of_range::create(404, detail::concat("unresolved reference token '", reference_token, "'"), ptr))
412 Возвращает *ptr
```

<a id="sym-620009"></a>

## json_pointer::get_unchecked::__anon89181c820202

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 365 · function

```
json_pointer::get_unchecked::__anon89181c820202(const unsigned char x)
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — []
366 Возвращает std::isdigit(x)
```

<a id="sym-620010"></a>

## json_pointer::get_checked

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 422 · function

```
BasicJsonType & json_pointer::get_checked(BasicJsonType * ptr) const
```

Границы Ctags · строки 422–464

```
424 Перебор — for (const auto& reference_token : reference_tokens)
426   Выбор ветви — switch (ptr->type())
428     Ветка detail::value_t::object
431       Записывает в ptr значение &ptr->at(reference_token)
432       Выходит из ближайшего цикла или switch — break;
435     Ветка detail::value_t::array
437       Если (JSON_HEDLEY_UNLIKELY(reference_token == "-"))
440         Вызывает JSON_THROW(detail::out_of_range::create(402, detail::concat( "array index '-' (", std::to_string(ptr->m_value.array->size()), ") is out of range"), ptr))
446       Записывает в ptr значение &ptr->at(array_index<BasicJsonType>(reference_token))
447       Выходит из ближайшего цикла или switch — break;
450     Ветка detail::value_t::null
451     Ветка detail::value_t::string
452     Ветка detail::value_t::boolean
453     Ветка detail::value_t::number_integer
454     Ветка detail::value_t::number_unsigned
455     Ветка detail::value_t::number_float
456     Ветка detail::value_t::binary
457     Ветка detail::value_t::discarded
458     Ветка default
459       Вызывает JSON_THROW(detail::out_of_range::create(404, detail::concat("unresolved reference token '", reference_token, "'"), ptr))
463 Возвращает *ptr
```

<a id="sym-620011"></a>

## json_pointer::get_unchecked

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 480 · function

```
const BasicJsonType & json_pointer::get_unchecked(const BasicJsonType * ptr) const
```

Границы Ctags с фрагментами · строки 480–520

```
482 Перебор — for (const auto& reference_token : reference_tokens)
484   Выбор ветви — switch (ptr->type())
486     Ветка detail::value_t::object
489       Записывает в ptr значение &ptr->operator[](reference_token)
490       Выходит из ближайшего цикла или switch — break;
493     Ветка detail::value_t::array
495       Если (JSON_HEDLEY_UNLIKELY(reference_token == "-"))
498         Вызывает JSON_THROW(detail::out_of_range::create(402, detail::concat("array index '-' (", std::to_string(ptr->m_value.array->size()), ") is out of range"), ptr))
502       Записывает в ptr значение &ptr->operator[](array_index<BasicJsonType>(reference_token))
503       Выходит из ближайшего цикла или switch — break;
506     Ветка detail::value_t::null
507     Ветка detail::value_t::string
508     Ветка detail::value_t::boolean
509     Ветка detail::value_t::number_integer
510     Ветка detail::value_t::number_unsigned
511     Ветка detail::value_t::number_float
512     Ветка detail::value_t::binary
513     Ветка detail::value_t::discarded
514     Ветка default
515       Вызывает JSON_THROW(detail::out_of_range::create(404, detail::concat("unresolved reference token '", reference_token, "'"), ptr))
519 Возвращает *ptr
```

<a id="sym-620012"></a>

## json_pointer::get_checked

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 529 · function

```
const BasicJsonType & json_pointer::get_checked(const BasicJsonType * ptr) const
```

Границы Ctags · строки 529–571

```
531 Перебор — for (const auto& reference_token : reference_tokens)
533   Выбор ветви — switch (ptr->type())
535     Ветка detail::value_t::object
538       Записывает в ptr значение &ptr->at(reference_token)
539       Выходит из ближайшего цикла или switch — break;
542     Ветка detail::value_t::array
544       Если (JSON_HEDLEY_UNLIKELY(reference_token == "-"))
547         Вызывает JSON_THROW(detail::out_of_range::create(402, detail::concat( "array index '-' (", std::to_string(ptr->m_value.array->size()), ") is out of range"), ptr))
553       Записывает в ptr значение &ptr->at(array_index<BasicJsonType>(reference_token))
554       Выходит из ближайшего цикла или switch — break;
557     Ветка detail::value_t::null
558     Ветка detail::value_t::string
559     Ветка detail::value_t::boolean
560     Ветка detail::value_t::number_integer
561     Ветка detail::value_t::number_unsigned
562     Ветка detail::value_t::number_float
563     Ветка detail::value_t::binary
564     Ветка detail::value_t::discarded
565     Ветка default
566       Вызывает JSON_THROW(detail::out_of_range::create(404, detail::concat("unresolved reference token '", reference_token, "'"), ptr))
570 Возвращает *ptr
```

<a id="sym-620013"></a>

## json_pointer::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 578 · function

```
bool json_pointer::contains(const BasicJsonType * ptr) const
```

AST с фрагментами · строки 578–655

```
580 Перебор — for (const auto& reference_token : reference_tokens)
582   Выбор ветви — switch (ptr->type())
584     Ветка detail::value_t::object
586       Если (!ptr->contains(reference_token))
589         Возвращает false
592       Записывает в ptr значение &ptr->operator[](reference_token)
593       Выходит из ближайшего цикла или switch — break;
596     Ветка detail::value_t::array
598       Если (JSON_HEDLEY_UNLIKELY(reference_token == "-"))
601         Возвращает false
603       Если (JSON_HEDLEY_UNLIKELY(reference_token.size() == 1 && !("0" <= reference_token && reference_token <= "9")))
606         Возвращает false
608       Если (JSON_HEDLEY_UNLIKELY(reference_token.size() > 1))
610         Если (JSON_HEDLEY_UNLIKELY(!('1' <= reference_token[0] && reference_token[0] <= '9')))
613           Возвращает false
615         Цикл — for (std::size_t i = 1; i < reference_token.size(); i++)
617           Если (JSON_HEDLEY_UNLIKELY(!('0' <= reference_token[i] && reference_token[i] <= '9')))
620             Возвращает false
625       Объявляет — const auto idx = array_index<BasicJsonType>(reference_token);
626       Если (idx >= ptr->size())
629         Возвращает false
632       Записывает в ptr значение &ptr->operator[](idx)
633       Выходит из ближайшего цикла или switch — break;
636     Ветка detail::value_t::null
637     Ветка detail::value_t::string
638     Ветка detail::value_t::boolean
639     Ветка detail::value_t::number_integer
640     Ветка detail::value_t::number_unsigned
641     Ветка detail::value_t::number_float
642     Ветка detail::value_t::binary
643     Ветка detail::value_t::discarded
644     Ветка default
648       Возвращает false
654 Возвращает true
```

<a id="sym-620014"></a>

## json_pointer::split

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 666 · function

```
std::vector<string_t> json_pointer::split(const string_t & reference_string)
```

AST · строки 666–724

```
668 Объявляет — std::vector<string_t> result;
671 Если (reference_string.empty())
673   Возвращает result
677 Если (JSON_HEDLEY_UNLIKELY(reference_string[0] != '/'))
679   Вызывает JSON_THROW(detail::parse_error::create(107, 1, detail::concat("JSON pointer must be empty or begin with '/' - was: '", reference_string, "'"), nullptr))
685 Цикл — for ( // search for the first slash after the first character std::size_t slash = reference_string.find_first_of('/', 1), // set the beginning of the first reference token start = 1; // we can stop if start == 0 (if slash == string_t::npos) start != 0; // set the beginning of the next reference token // (will eventually be 0 if slash == string_t::npos) start = (slash == string_t::npos) ? 0 : slash + 1, // find next slash slash = reference_string.find_first_of('/', start))
700   Объявляет — auto reference_token = reference_string.substr(start, slash - start);
703   Цикл — for (std::size_t pos = reference_token.find_first_of('~'); pos != string_t::npos; pos = reference_token.find_first_of('~', pos + 1))
707     Вызывает JSON_ASSERT(reference_token[pos] == '~')
710     Если (JSON_HEDLEY_UNLIKELY(pos == reference_token.size() - 1 || (reference_token[pos + 1] != '0' && reference_token[pos + 1] != '1')))
714       Вызывает JSON_THROW(detail::parse_error::create(108, 0, "escape character '~' must be followed with '0' or '1'", nullptr))
719   Вызывает detail::unescape(reference_token)
720   Вызывает result.push_back(reference_token)
723 Возвращает result
```

<a id="sym-620015"></a>

## json_pointer::flatten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 735 · function

```
void json_pointer::flatten(const string_t & reference_string,const BasicJsonType & value,BasicJsonType & result)
```

AST с фрагментами · строки 735–793

```
739 Выбор ветви — switch (value.type())
741   Ветка detail::value_t::array
743     Если (value.m_value.array->empty())
746       Записывает в result[reference_string] значение nullptr
748     Иначе
751       Цикл — for (std::size_t i = 0; i < value.m_value.array->size(); ++i)
753         Вызывает flatten(detail::concat(reference_string, '/', std::to_string(i)), value.m_value.array->operator[](i), result)
757     Выходит из ближайшего цикла или switch — break;
760   Ветка detail::value_t::object
762     Если (value.m_value.object->empty())
765       Записывает в result[reference_string] значение nullptr
767     Иначе
770       Перебор — for (const auto& element : *value.m_value.object)
772         Вызывает flatten(detail::concat(reference_string, '/', detail::escape(element.first)), element.second, result)
775     Выходит из ближайшего цикла или switch — break;
778   Ветка detail::value_t::null
779   Ветка detail::value_t::string
780   Ветка detail::value_t::boolean
781   Ветка detail::value_t::number_integer
782   Ветка detail::value_t::number_unsigned
783   Ветка detail::value_t::number_float
784   Ветка detail::value_t::binary
785   Ветка detail::value_t::discarded
786   Ветка default
789     Записывает в result[reference_string] значение value
790     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620016"></a>

## json_pointer::unflatten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 807 · function

```
BasicJsonType json_pointer::unflatten(const BasicJsonType & value)
```

AST · строки 807–832

```
809 Если (JSON_HEDLEY_UNLIKELY(!value.is_object()))
811   Вызывает JSON_THROW(detail::type_error::create(314, "only objects can be unflattened", &value))
814 Объявляет — BasicJsonType result;
817 Перебор — for (const auto& element : *value.m_value.object)
819   Если (JSON_HEDLEY_UNLIKELY(!element.second.is_primitive()))
821     Вызывает JSON_THROW(detail::type_error::create(315, "values in object must be primitive", &element.second))
828   Записывает в json_pointer(element.first).get_and_create(result) значение element.second
831 Возвращает result
```

<a id="sym-620017"></a>

## json_pointer::convert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 835 · function

```
json_pointer<string_t> json_pointer::convert() const
```

AST · строки 835–840

```
837 Объявляет — json_pointer<string_t> result;
838 Записывает в result.reference_tokens значение reference_tokens
839 Возвращает result
```

<a id="sym-620018"></a>

## json_pointer::convert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 842 · function

```
json_pointer<string_t> json_pointer::convert()
```

AST · строки 842–847

```
844 Объявляет — json_pointer<string_t> result;
845 Записывает в result.reference_tokens значение std::move(reference_tokens)
846 Возвращает result
```

<a id="sym-620019"></a>

## json_pointer::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 854 · function

```
bool json_pointer::operator ==(const json_pointer<RefStringTypeRhs> & rhs) const
```

Результат определяет оператор == для левого операнда reference_tokens и правого операнда rhs.reference_tokens.

AST · строки 854–857

```
856 Возвращает reference_tokens == rhs.reference_tokens
```

<a id="sym-620020"></a>

## json_pointer::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 862 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.2,operator==(json_pointer))bool json_pointer::operator ==(const string_t & rhs) const
```

AST · строки 862–865

```
864 Возвращает *this == json_pointer(rhs)
```

<a id="sym-620021"></a>

## json_pointer::operator <=>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 869 · function

```
std::strong_ordering json_pointer::operator <=>(const json_pointer<RefStringTypeRhs> & rhs) const
```

AST · строки 869–872

```
871 Возвращает reference_tokens <=> rhs.reference_tokens
```

<a id="sym-620022"></a>

## operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 931 · function

```
bool operator ==(const json_pointer<RefStringTypeLhs> & lhs,const json_pointer<RefStringTypeRhs> & rhs)
```

Результат определяет оператор == для левого операнда lhs.reference_tokens и правого операнда rhs.reference_tokens.

AST · строки 931–935

```
934 Возвращает lhs.reference_tokens == rhs.reference_tokens
```

<a id="sym-620023"></a>

## operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 940 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.2,operator==(json_pointer,json_pointer))bool operator ==(const json_pointer<RefStringTypeLhs> & lhs,const StringType & rhs)
```

AST · строки 940–944

```
943 Возвращает lhs == json_pointer<RefStringTypeLhs>(rhs)
```

<a id="sym-620024"></a>

## operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 949 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.2,operator==(json_pointer,json_pointer))bool operator ==(const StringType & lhs,const json_pointer<RefStringTypeRhs> & rhs)
```

AST · строки 949–953

```
952 Возвращает json_pointer<RefStringTypeRhs>(lhs) == rhs
```

<a id="sym-620025"></a>

## operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 956 · function

```
bool operator !=(const json_pointer<RefStringTypeLhs> & lhs,const json_pointer<RefStringTypeRhs> & rhs)
```

AST · строки 956–960

```
959 Возвращает !(lhs == rhs)
```

<a id="sym-620026"></a>

## operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 965 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.2,operator!=(json_pointer,json_pointer))bool operator !=(const json_pointer<RefStringTypeLhs> & lhs,const StringType & rhs)
```

AST · строки 965–969

```
968 Возвращает !(lhs == rhs)
```

<a id="sym-620027"></a>

## operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 974 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.2,operator!=(json_pointer,json_pointer))bool operator !=(const StringType & lhs,const json_pointer<RefStringTypeRhs> & rhs)
```

AST · строки 974–978

```
977 Возвращает !(lhs == rhs)
```

<a id="sym-620028"></a>

## operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_pointer.hpp, строка 981 · function

```
bool operator <(const json_pointer<RefStringTypeLhs> & lhs,const json_pointer<RefStringTypeRhs> & rhs)
```

Результат определяет оператор < для левого операнда lhs.reference_tokens и правого операнда rhs.reference_tokens.

AST · строки 981–985

```
984 Возвращает lhs.reference_tokens < rhs.reference_tokens
```

<a id="sym-620029"></a>

## detail::json_ref::json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 27 · function

```
detail::json_ref::json_ref(value_type && value)
```

AST · строки 27–29

```
28 Инициализирует — : owned_value(std::move(value))
29 Пустое тело функции.
```

<a id="sym-620030"></a>

## detail::json_ref::json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 31 · function

```
detail::json_ref::json_ref(const value_type & value)
```

AST · строки 31–33

```
32 Инициализирует — : value_ref(&value)
33 Пустое тело функции.
```

<a id="sym-620031"></a>

## detail::json_ref::json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 35 · function

```
detail::json_ref::json_ref(std::initializer_list<json_ref> init)
```

AST · строки 35–37

```
36 Инициализирует — : owned_value(init)
37 Пустое тело функции.
```

<a id="sym-620032"></a>

## detail::json_ref::json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 42 · function

```
detail::json_ref::json_ref(Args &&...args)
```

AST · строки 42–44

```
43 Инициализирует — : owned_value(std::forward<Args>(args)...)
44 Пустое тело функции.
```

<a id="sym-620033"></a>

## detail::json_ref::json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 47 · prototype

```
detail::json_ref::json_ref(json_ref &&)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620034"></a>

## detail::json_ref::json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 48 · prototype

```
detail::json_ref::json_ref(const json_ref &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620035"></a>

## detail::json_ref::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 49 · prototype

```
json_ref & detail::json_ref::operator =(const json_ref &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620036"></a>

## detail::json_ref::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 50 · prototype

```
json_ref & detail::json_ref::operator =(json_ref &&)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620037"></a>

## detail::json_ref::~json_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 51 · prototype

```
detail::json_ref::~json_ref()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620038"></a>

## detail::json_ref::moved_or_copied

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 53 · function

```
value_type detail::json_ref::moved_or_copied() const
```

AST · строки 53–60

```
55 Если (value_ref == nullptr)
57   Возвращает std::move(owned_value)
59 Возвращает *value_ref
```

<a id="sym-620039"></a>

## detail::json_ref::operator *

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 62 · function

```
value_type const & detail::json_ref::operator *() const
```

Границы Ctags · строки 62–65

```
64 Возвращает value_ref ? *value_ref : owned_value
```

<a id="sym-620040"></a>

## detail::json_ref::operator ->

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/json_ref.hpp, строка 67 · function

```
value_type const * detail::json_ref::operator ->() const
```

AST · строки 67–70

```
69 Возвращает &** this
```

<a id="sym-620041"></a>

## NLOHMANN_CAN_CALL_STD_FUNC_IMPL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/call_std/begin.hpp, строка 15 · prototype

```
NLOHMANN_JSON_NAMESPACE_BEGIN NLOHMANN_CAN_CALL_STD_FUNC_IMPL(begin)
```

[Одноимённые определения макроса](macros.md#macro-1583)

<a id="sym-620042"></a>

## NLOHMANN_CAN_CALL_STD_FUNC_IMPL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/call_std/end.hpp, строка 15 · prototype

```
NLOHMANN_JSON_NAMESPACE_BEGIN NLOHMANN_CAN_CALL_STD_FUNC_IMPL(end)
```

[Одноимённые определения макроса](macros.md#macro-1583)

<a id="sym-620043"></a>

## detail::integer_sequence::size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/cpp_future.hpp, строка 68 · function

```
std::size_t detail::integer_sequence::size()
```

AST · строки 68–71

```
70 Возвращает sizeof...(Ints)
```

<a id="sym-620044"></a>

## detail::make_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/cpp_future.hpp, строка 165 · function

```
std::array<T,sizeof...(Args)> detail::make_array(Args &&...args)
```

AST · строки 165–168

```
167 Возвращает std::array<T, sizeof...(Args)> {{static_cast<T>(std::forward<Args>(args))...}}
```

<a id="sym-620045"></a>

## detail::nonesuch::nonesuch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/detected.hpp, строка 22 · prototype

```
detail::nonesuch::nonesuch()
```

Явное объявление · строки 22–22

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620046"></a>

## detail::nonesuch::~nonesuch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/detected.hpp, строка 23 · prototype

```
detail::nonesuch::~nonesuch()
```

Явное объявление · строки 23–23

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620047"></a>

## detail::nonesuch::nonesuch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/detected.hpp, строка 24 · prototype

```
detail::nonesuch::nonesuch(nonesuch const &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620048"></a>

## detail::nonesuch::nonesuch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/detected.hpp, строка 25 · prototype

```
detail::nonesuch::nonesuch(nonesuch const &&)
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620049"></a>

## detail::nonesuch::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/detected.hpp, строка 26 · prototype

```
void detail::nonesuch::operator =(nonesuch const &)
```

Явное объявление · строки 26–26

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620050"></a>

## detail::nonesuch::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/detected.hpp, строка 27 · prototype

```
void detail::nonesuch::operator =(nonesuch &&)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620051"></a>

## detail::is_ordered_map::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 573 · prototype

```
one detail::is_ordered_map::test(decltype(& C::capacity) )
```

Реализация для этой записи пока не установлена.

<a id="sym-620052"></a>

## detail::is_ordered_map::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 574 · prototype

```
two detail::is_ordered_map::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-620053"></a>

## detail::conditional_static_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 581 · function

```
T detail::conditional_static_cast(U value)
```

AST · строки 581–584

```
583 Возвращает static_cast<T>(value)
```

<a id="sym-620054"></a>

## detail::conditional_static_cast

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 587 · function

```
T detail::conditional_static_cast(U value)
```

AST · строки 587–590

```
589 Возвращает value
```

<a id="sym-620055"></a>

## detail::value_in_range_of_impl2::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 619 · function

```
bool detail::value_in_range_of_impl2::test(T val)
```

AST · строки 619–623

```
621 Операция — using CommonType = typename std::common_type<OfType, T>::type;
622 Возвращает static_cast<CommonType>(val) <= static_cast<CommonType>((std::numeric_limits<OfType>::max)())
```

<a id="sym-620056"></a>

## detail::value_in_range_of_impl2::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 629 · function

```
bool detail::value_in_range_of_impl2::test(T val)
```

AST · строки 629–633

```
631 Операция — using CommonType = typename std::common_type<OfType, T>::type;
632 Возвращает static_cast<CommonType>(val) <= static_cast<CommonType>((std::numeric_limits<OfType>::max)())
```

<a id="sym-620057"></a>

## detail::value_in_range_of_impl2::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 639 · function

```
bool detail::value_in_range_of_impl2::test(T val)
```

AST · строки 639–643

```
641 Операция — using CommonType = typename std::common_type<OfType, T>::type;
642 Возвращает val >= 0 && static_cast<CommonType>(val) <= static_cast<CommonType>((std::numeric_limits<OfType>::max)())
```

<a id="sym-620058"></a>

## detail::value_in_range_of_impl2::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 650 · function

```
bool detail::value_in_range_of_impl2::test(T val)
```

AST · строки 650–655

```
652 Операция — using CommonType = typename std::common_type<OfType, T>::type;
653 Возвращает static_cast<CommonType>(val) >= static_cast<CommonType>((std::numeric_limits<OfType>::min)()) && static_cast<CommonType>(val) <= static_cast<CommonType>((std::numeric_limits<OfType>::max)())
```

<a id="sym-620059"></a>

## detail::value_in_range_of_impl1::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 666 · function

```
bool detail::value_in_range_of_impl1::test(T val)
```

AST · строки 666–669

```
668 Возвращает value_in_range_of_impl2<OfType, T>::test(val)
```

<a id="sym-620060"></a>

## detail::value_in_range_of_impl1::test

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 675 · function

```
bool detail::value_in_range_of_impl1::test(T)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 675–678

```
677 Возвращает true
```

<a id="sym-620061"></a>

## detail::value_in_range_of

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 682 · function

```
bool detail::value_in_range_of(T val)
```

AST · строки 682–685

```
684 Возвращает value_in_range_of_impl1<OfType, T>::test(val)
```

<a id="sym-620062"></a>

## detail::impl::is_c_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 698 · function

```
bool detail::impl::is_c_string()
```

AST · строки 698–707

```
700 Операция — using TUnExt = typename std::remove_extent<T>::type;
701 Операция — using TUnCVExt = typename std::remove_cv<TUnExt>::type;
702 Операция — using TUnPtr = typename std::remove_pointer<T>::type;
703 Операция — using TUnCVPtr = typename std::remove_cv<TUnPtr>::type;
704 Возвращает (std::is_array<T>::value && std::is_same<TUnCVExt, char>::value) || (std::is_pointer<T>::value && std::is_same<TUnCVPtr, char>::value)
```

<a id="sym-620063"></a>

## detail::impl::is_transparent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/meta/type_traits.hpp, строка 726 · function

```
bool detail::impl::is_transparent()
```

AST · строки 726–729

```
728 Возвращает is_detected<detect_is_transparent, T>::value
```

<a id="sym-620064"></a>

## detail::binary_writer::binary_writer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 51 · function

```
detail::binary_writer::binary_writer(output_adapter_t<CharType> adapter)
```

AST · строки 51–54

```
51 Инициализирует — : oa(std::move(adapter))
53 Вызывает JSON_ASSERT(oa)
```

<a id="sym-620065"></a>

## detail::binary_writer::write_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 60 · function

```
void detail::binary_writer::write_bson(const BasicJsonType & j)
```

AST · строки 60–84

```
62 Выбор ветви — switch (j.type())
64   Ветка value_t::object
66     Вызывает write_bson_object(*j.m_value.object)
67     Выходит из ближайшего цикла или switch — break;
70   Ветка value_t::null
71   Ветка value_t::array
72   Ветка value_t::string
73   Ветка value_t::boolean
74   Ветка value_t::number_integer
75   Ветка value_t::number_unsigned
76   Ветка value_t::number_float
77   Ветка value_t::binary
78   Ветка value_t::discarded
79   Ветка default
81     Вызывает JSON_THROW(type_error::create(317, concat("to serialize to BSON, top-level type must be object, but is ", j.type_name()), &j))
```

<a id="sym-620066"></a>

## detail::binary_writer::write_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 89 · function

```
void detail::binary_writer::write_cbor(const BasicJsonType & j)
```

AST · строки 89–408

```
91 Выбор ветви — switch (j.type())
93   Ветка value_t::null
95     Вызывает oa->write_character(to_char_type(0xF6))
96     Выходит из ближайшего цикла или switch — break;
99   Ветка value_t::boolean
101     Вызывает oa->write_character(j.m_value.boolean ? to_char_type(0xF5) : to_char_type(0xF4))
104     Выходит из ближайшего цикла или switch — break;
107   Ветка value_t::number_integer
109     Если (j.m_value.number_integer >= 0)
114       Если (j.m_value.number_integer <= 0x17)
116         Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_integer))
118       Иначе
118         Если (j.m_value.number_integer <= (std::numeric_limits<std::uint8_t>::max)())
120           Вызывает oa->write_character(to_char_type(0x18))
121           Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_integer))
123         Иначе
123           Если (j.m_value.number_integer <= (std::numeric_limits<std::uint16_t>::max)())
125             Вызывает oa->write_character(to_char_type(0x19))
126             Вызывает write_number(static_cast<std::uint16_t>(j.m_value.number_integer))
128           Иначе
128             Если (j.m_value.number_integer <= (std::numeric_limits<std::uint32_t>::max)())
130               Вызывает oa->write_character(to_char_type(0x1A))
131               Вызывает write_number(static_cast<std::uint32_t>(j.m_value.number_integer))
133             Иначе
135               Вызывает oa->write_character(to_char_type(0x1B))
136               Вызывает write_number(static_cast<std::uint64_t>(j.m_value.number_integer))
139     Иначе
143       Объявляет — const auto positive_number = -1 - j.m_value.number_integer;
144       Если (j.m_value.number_integer >= -24)
146         Вызывает write_number(static_cast<std::uint8_t>(0x20 + positive_number))
148       Иначе
148         Если (positive_number <= (std::numeric_limits<std::uint8_t>::max)())
150           Вызывает oa->write_character(to_char_type(0x38))
151           Вызывает write_number(static_cast<std::uint8_t>(positive_number))
153         Иначе
153           Если (positive_number <= (std::numeric_limits<std::uint16_t>::max)())
155             Вызывает oa->write_character(to_char_type(0x39))
156             Вызывает write_number(static_cast<std::uint16_t>(positive_number))
158           Иначе
158             Если (positive_number <= (std::numeric_limits<std::uint32_t>::max)())
160               Вызывает oa->write_character(to_char_type(0x3A))
161               Вызывает write_number(static_cast<std::uint32_t>(positive_number))
163             Иначе
165               Вызывает oa->write_character(to_char_type(0x3B))
166               Вызывает write_number(static_cast<std::uint64_t>(positive_number))
169     Выходит из ближайшего цикла или switch — break;
172   Ветка value_t::number_unsigned
174     Если (j.m_value.number_unsigned <= 0x17)
176       Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_unsigned))
178     Иначе
178       Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint8_t>::max)())
180         Вызывает oa->write_character(to_char_type(0x18))
181         Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_unsigned))
183       Иначе
183         Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint16_t>::max)())
185           Вызывает oa->write_character(to_char_type(0x19))
186           Вызывает write_number(static_cast<std::uint16_t>(j.m_value.number_unsigned))
188         Иначе
188           Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint32_t>::max)())
190             Вызывает oa->write_character(to_char_type(0x1A))
191             Вызывает write_number(static_cast<std::uint32_t>(j.m_value.number_unsigned))
193           Иначе
195             Вызывает oa->write_character(to_char_type(0x1B))
196             Вызывает write_number(static_cast<std::uint64_t>(j.m_value.number_unsigned))
198     Выходит из ближайшего цикла или switch — break;
201   Ветка value_t::number_float
203     Если (std::isnan(j.m_value.number_float))
206       Вызывает oa->write_character(to_char_type(0xF9))
207       Вызывает oa->write_character(to_char_type(0x7E))
208       Вызывает oa->write_character(to_char_type(0x00))
210     Иначе
210       Если (std::isinf(j.m_value.number_float))
213         Вызывает oa->write_character(to_char_type(0xf9))
214         Вызывает oa->write_character(j.m_value.number_float > 0 ? to_char_type(0x7C) : to_char_type(0xFC))
215         Вызывает oa->write_character(to_char_type(0x00))
217       Иначе
219         Вызывает write_compact_float(j.m_value.number_float, detail::input_format_t::cbor)
221     Выходит из ближайшего цикла или switch — break;
224   Ветка value_t::string
227     Объявляет — const auto N = j.m_value.string->size();
228     Если (N <= 0x17)
230       Вызывает write_number(static_cast<std::uint8_t>(0x60 + N))
232     Иначе
232       Если (N <= (std::numeric_limits<std::uint8_t>::max)())
234         Вызывает oa->write_character(to_char_type(0x78))
235         Вызывает write_number(static_cast<std::uint8_t>(N))
237       Иначе
237         Если (N <= (std::numeric_limits<std::uint16_t>::max)())
239           Вызывает oa->write_character(to_char_type(0x79))
240           Вызывает write_number(static_cast<std::uint16_t>(N))
242         Иначе
242           Если (N <= (std::numeric_limits<std::uint32_t>::max)())
244             Вызывает oa->write_character(to_char_type(0x7A))
245             Вызывает write_number(static_cast<std::uint32_t>(N))
248           Иначе
248             Если (N <= (std::numeric_limits<std::uint64_t>::max)())
250               Вызывает oa->write_character(to_char_type(0x7B))
251               Вызывает write_number(static_cast<std::uint64_t>(N))
256     Вызывает oa->write_characters( reinterpret_cast<const CharType*>(j.m_value.string->c_str()), j.m_value.string->size())
259     Выходит из ближайшего цикла или switch — break;
262   Ветка value_t::array
265     Объявляет — const auto N = j.m_value.array->size();
266     Если (N <= 0x17)
268       Вызывает write_number(static_cast<std::uint8_t>(0x80 + N))
270     Иначе
270       Если (N <= (std::numeric_limits<std::uint8_t>::max)())
272         Вызывает oa->write_character(to_char_type(0x98))
273         Вызывает write_number(static_cast<std::uint8_t>(N))
275       Иначе
275         Если (N <= (std::numeric_limits<std::uint16_t>::max)())
277           Вызывает oa->write_character(to_char_type(0x99))
278           Вызывает write_number(static_cast<std::uint16_t>(N))
280         Иначе
280           Если (N <= (std::numeric_limits<std::uint32_t>::max)())
282             Вызывает oa->write_character(to_char_type(0x9A))
283             Вызывает write_number(static_cast<std::uint32_t>(N))
286           Иначе
286             Если (N <= (std::numeric_limits<std::uint64_t>::max)())
288               Вызывает oa->write_character(to_char_type(0x9B))
289               Вызывает write_number(static_cast<std::uint64_t>(N))
294     Перебор — for (const auto& el : *j.m_value.array)
296       Вызывает write_cbor(el)
298     Выходит из ближайшего цикла или switch — break;
301   Ветка value_t::binary
303     Если (j.m_value.binary->has_subtype())
305       Если (j.m_value.binary->subtype() <= (std::numeric_limits<std::uint8_t>::max)())
307         Вызывает write_number(static_cast<std::uint8_t>(0xd8))
308         Вызывает write_number(static_cast<std::uint8_t>(j.m_value.binary->subtype()))
310       Иначе
310         Если (j.m_value.binary->subtype() <= (std::numeric_limits<std::uint16_t>::max)())
312           Вызывает write_number(static_cast<std::uint8_t>(0xd9))
313           Вызывает write_number(static_cast<std::uint16_t>(j.m_value.binary->subtype()))
315         Иначе
315           Если (j.m_value.binary->subtype() <= (std::numeric_limits<std::uint32_t>::max)())
317             Вызывает write_number(static_cast<std::uint8_t>(0xda))
318             Вызывает write_number(static_cast<std::uint32_t>(j.m_value.binary->subtype()))
320           Иначе
320             Если (j.m_value.binary->subtype() <= (std::numeric_limits<std::uint64_t>::max)())
322               Вызывает write_number(static_cast<std::uint8_t>(0xdb))
323               Вызывает write_number(static_cast<std::uint64_t>(j.m_value.binary->subtype()))
328     Объявляет — const auto N = j.m_value.binary->size();
329     Если (N <= 0x17)
331       Вызывает write_number(static_cast<std::uint8_t>(0x40 + N))
333     Иначе
333       Если (N <= (std::numeric_limits<std::uint8_t>::max)())
335         Вызывает oa->write_character(to_char_type(0x58))
336         Вызывает write_number(static_cast<std::uint8_t>(N))
338       Иначе
338         Если (N <= (std::numeric_limits<std::uint16_t>::max)())
340           Вызывает oa->write_character(to_char_type(0x59))
341           Вызывает write_number(static_cast<std::uint16_t>(N))
343         Иначе
343           Если (N <= (std::numeric_limits<std::uint32_t>::max)())
345             Вызывает oa->write_character(to_char_type(0x5A))
346             Вызывает write_number(static_cast<std::uint32_t>(N))
349           Иначе
349             Если (N <= (std::numeric_limits<std::uint64_t>::max)())
351               Вызывает oa->write_character(to_char_type(0x5B))
352               Вызывает write_number(static_cast<std::uint64_t>(N))
357     Вызывает oa->write_characters( reinterpret_cast<const CharType*>(j.m_value.binary->data()), N)
361     Выходит из ближайшего цикла или switch — break;
364   Ветка value_t::object
367     Объявляет — const auto N = j.m_value.object->size();
368     Если (N <= 0x17)
370       Вызывает write_number(static_cast<std::uint8_t>(0xA0 + N))
372     Иначе
372       Если (N <= (std::numeric_limits<std::uint8_t>::max)())
374         Вызывает oa->write_character(to_char_type(0xB8))
375         Вызывает write_number(static_cast<std::uint8_t>(N))
377       Иначе
377         Если (N <= (std::numeric_limits<std::uint16_t>::max)())
379           Вызывает oa->write_character(to_char_type(0xB9))
380           Вызывает write_number(static_cast<std::uint16_t>(N))
382         Иначе
382           Если (N <= (std::numeric_limits<std::uint32_t>::max)())
384             Вызывает oa->write_character(to_char_type(0xBA))
385             Вызывает write_number(static_cast<std::uint32_t>(N))
388           Иначе
388             Если (N <= (std::numeric_limits<std::uint64_t>::max)())
390               Вызывает oa->write_character(to_char_type(0xBB))
391               Вызывает write_number(static_cast<std::uint64_t>(N))
396     Перебор — for (const auto& el : *j.m_value.object)
398       Вызывает write_cbor(el.first)
399       Вызывает write_cbor(el.second)
401     Выходит из ближайшего цикла или switch — break;
404   Ветка value_t::discarded
405   Ветка default
406     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620067"></a>

## detail::binary_writer::write_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 413 · function

```
void detail::binary_writer::write_msgpack(const BasicJsonType & j)
```

AST · строки 413–730

```
415 Выбор ветви — switch (j.type())
417   Ветка value_t::null
419     Вызывает oa->write_character(to_char_type(0xC0))
420     Выходит из ближайшего цикла или switch — break;
423   Ветка value_t::boolean
425     Вызывает oa->write_character(j.m_value.boolean ? to_char_type(0xC3) : to_char_type(0xC2))
428     Выходит из ближайшего цикла или switch — break;
431   Ветка value_t::number_integer
433     Если (j.m_value.number_integer >= 0)
438       Если (j.m_value.number_unsigned < 128)
441         Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_integer))
443       Иначе
443         Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint8_t>::max)())
446           Вызывает oa->write_character(to_char_type(0xCC))
447           Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_integer))
449         Иначе
449           Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint16_t>::max)())
452             Вызывает oa->write_character(to_char_type(0xCD))
453             Вызывает write_number(static_cast<std::uint16_t>(j.m_value.number_integer))
455           Иначе
455             Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint32_t>::max)())
458               Вызывает oa->write_character(to_char_type(0xCE))
459               Вызывает write_number(static_cast<std::uint32_t>(j.m_value.number_integer))
461             Иначе
461               Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint64_t>::max)())
464                 Вызывает oa->write_character(to_char_type(0xCF))
465                 Вызывает write_number(static_cast<std::uint64_t>(j.m_value.number_integer))
468     Иначе
470       Если (j.m_value.number_integer >= -32)
473         Вызывает write_number(static_cast<std::int8_t>(j.m_value.number_integer))
475       Иначе
475         Если (j.m_value.number_integer >= (std::numeric_limits<std::int8_t>::min)() && j.m_value.number_integer <= (std::numeric_limits<std::int8_t>::max)())
479           Вызывает oa->write_character(to_char_type(0xD0))
480           Вызывает write_number(static_cast<std::int8_t>(j.m_value.number_integer))
482         Иначе
482           Если (j.m_value.number_integer >= (std::numeric_limits<std::int16_t>::min)() && j.m_value.number_integer <= (std::numeric_limits<std::int16_t>::max)())
486             Вызывает oa->write_character(to_char_type(0xD1))
487             Вызывает write_number(static_cast<std::int16_t>(j.m_value.number_integer))
489           Иначе
489             Если (j.m_value.number_integer >= (std::numeric_limits<std::int32_t>::min)() && j.m_value.number_integer <= (std::numeric_limits<std::int32_t>::max)())
493               Вызывает oa->write_character(to_char_type(0xD2))
494               Вызывает write_number(static_cast<std::int32_t>(j.m_value.number_integer))
496             Иначе
496               Если (j.m_value.number_integer >= (std::numeric_limits<std::int64_t>::min)() && j.m_value.number_integer <= (std::numeric_limits<std::int64_t>::max)())
500                 Вызывает oa->write_character(to_char_type(0xD3))
501                 Вызывает write_number(static_cast<std::int64_t>(j.m_value.number_integer))
504     Выходит из ближайшего цикла или switch — break;
507   Ветка value_t::number_unsigned
509     Если (j.m_value.number_unsigned < 128)
512       Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_integer))
514     Иначе
514       Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint8_t>::max)())
517         Вызывает oa->write_character(to_char_type(0xCC))
518         Вызывает write_number(static_cast<std::uint8_t>(j.m_value.number_integer))
520       Иначе
520         Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint16_t>::max)())
523           Вызывает oa->write_character(to_char_type(0xCD))
524           Вызывает write_number(static_cast<std::uint16_t>(j.m_value.number_integer))
526         Иначе
526           Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint32_t>::max)())
529             Вызывает oa->write_character(to_char_type(0xCE))
530             Вызывает write_number(static_cast<std::uint32_t>(j.m_value.number_integer))
532           Иначе
532             Если (j.m_value.number_unsigned <= (std::numeric_limits<std::uint64_t>::max)())
535               Вызывает oa->write_character(to_char_type(0xCF))
536               Вызывает write_number(static_cast<std::uint64_t>(j.m_value.number_integer))
538     Выходит из ближайшего цикла или switch — break;
541   Ветка value_t::number_float
543     Вызывает write_compact_float(j.m_value.number_float, detail::input_format_t::msgpack)
544     Выходит из ближайшего цикла или switch — break;
547   Ветка value_t::string
550     Объявляет — const auto N = j.m_value.string->size();
551     Если (N <= 31)
554       Вызывает write_number(static_cast<std::uint8_t>(0xA0 | N))
556     Иначе
556       Если (N <= (std::numeric_limits<std::uint8_t>::max)())
559         Вызывает oa->write_character(to_char_type(0xD9))
560         Вызывает write_number(static_cast<std::uint8_t>(N))
562       Иначе
562         Если (N <= (std::numeric_limits<std::uint16_t>::max)())
565           Вызывает oa->write_character(to_char_type(0xDA))
566           Вызывает write_number(static_cast<std::uint16_t>(N))
568         Иначе
568           Если (N <= (std::numeric_limits<std::uint32_t>::max)())
571             Вызывает oa->write_character(to_char_type(0xDB))
572             Вызывает write_number(static_cast<std::uint32_t>(N))
576     Вызывает oa->write_characters( reinterpret_cast<const CharType*>(j.m_value.string->c_str()), j.m_value.string->size())
579     Выходит из ближайшего цикла или switch — break;
582   Ветка value_t::array
585     Объявляет — const auto N = j.m_value.array->size();
586     Если (N <= 15)
589       Вызывает write_number(static_cast<std::uint8_t>(0x90 | N))
591     Иначе
591       Если (N <= (std::numeric_limits<std::uint16_t>::max)())
594         Вызывает oa->write_character(to_char_type(0xDC))
595         Вызывает write_number(static_cast<std::uint16_t>(N))
597       Иначе
597         Если (N <= (std::numeric_limits<std::uint32_t>::max)())
600           Вызывает oa->write_character(to_char_type(0xDD))
601           Вызывает write_number(static_cast<std::uint32_t>(N))
605     Перебор — for (const auto& el : *j.m_value.array)
607       Вызывает write_msgpack(el)
609     Выходит из ближайшего цикла или switch — break;
612   Ветка value_t::binary
616     Объявляет — const bool use_ext = j.m_value.binary->has_subtype();
619     Объявляет — const auto N = j.m_value.binary->size();
620     Если (N <= (std::numeric_limits<std::uint8_t>::max)())
622       Объявляет — std::uint8_t output_type{};
623       Объявляет — bool fixed = true;
624       Если (use_ext)
626         Выбор ветви — switch (N)
628           Ветка 1
629             Записывает в output_type значение 0xD4
630             Выходит из ближайшего цикла или switch — break;
631           Ветка 2
632             Записывает в output_type значение 0xD5
633             Выходит из ближайшего цикла или switch — break;
634           Ветка 4
635             Записывает в output_type значение 0xD6
636             Выходит из ближайшего цикла или switch — break;
637           Ветка 8
638             Записывает в output_type значение 0xD7
639             Выходит из ближайшего цикла или switch — break;
640           Ветка 16
641             Записывает в output_type значение 0xD8
642             Выходит из ближайшего цикла или switch — break;
643           Ветка default
644             Записывает в output_type значение 0xC7
645             Записывает в fixed значение false
646             Выходит из ближайшего цикла или switch — break;
650       Иначе
652         Записывает в output_type значение 0xC4
653         Записывает в fixed значение false
656       Вызывает oa->write_character(to_char_type(output_type))
657       Если (!fixed)
659         Вызывает write_number(static_cast<std::uint8_t>(N))
662     Иначе
662       Если (N <= (std::numeric_limits<std::uint16_t>::max)())
664         Объявляет — std::uint8_t output_type = use_ext ? 0xC8 // ext 16 : 0xC5;
668         Вызывает oa->write_character(to_char_type(output_type))
669         Вызывает write_number(static_cast<std::uint16_t>(N))
671       Иначе
671         Если (N <= (std::numeric_limits<std::uint32_t>::max)())
673           Объявляет — std::uint8_t output_type = use_ext ? 0xC9 // ext 32 : 0xC6;
677           Вызывает oa->write_character(to_char_type(output_type))
678           Вызывает write_number(static_cast<std::uint32_t>(N))
682     Если (use_ext)
684       Вызывает write_number(static_cast<std::int8_t>(j.m_value.binary->subtype()))
688     Вызывает oa->write_characters( reinterpret_cast<const CharType*>(j.m_value.binary->data()), N)
692     Выходит из ближайшего цикла или switch — break;
695   Ветка value_t::object
698     Объявляет — const auto N = j.m_value.object->size();
699     Если (N <= 15)
702       Вызывает write_number(static_cast<std::uint8_t>(0x80 | (N & 0xF)))
704     Иначе
704       Если (N <= (std::numeric_limits<std::uint16_t>::max)())
707         Вызывает oa->write_character(to_char_type(0xDE))
708         Вызывает write_number(static_cast<std::uint16_t>(N))
710       Иначе
710         Если (N <= (std::numeric_limits<std::uint32_t>::max)())
713           Вызывает oa->write_character(to_char_type(0xDF))
714           Вызывает write_number(static_cast<std::uint32_t>(N))
718     Перебор — for (const auto& el : *j.m_value.object)
720       Вызывает write_msgpack(el.first)
721       Вызывает write_msgpack(el.second)
723     Выходит из ближайшего цикла или switch — break;
726   Ветка value_t::discarded
727   Ветка default
728     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620068"></a>

## detail::binary_writer::write_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 739 · function

```
void detail::binary_writer::write_ubjson(const BasicJsonType & j,const bool use_count,const bool use_type,const bool add_prefix=true,const bool use_bjdata=false)
```

AST · строки 739–949

```
743 Выбор ветви — switch (j.type())
745   Ветка value_t::null
747     Если (add_prefix)
749       Вызывает oa->write_character(to_char_type('Z'))
751     Выходит из ближайшего цикла или switch — break;
754   Ветка value_t::boolean
756     Если (add_prefix)
758       Вызывает oa->write_character(j.m_value.boolean ? to_char_type('T') : to_char_type('F'))
762     Выходит из ближайшего цикла или switch — break;
765   Ветка value_t::number_integer
767     Вызывает write_number_with_ubjson_prefix(j.m_value.number_integer, add_prefix, use_bjdata)
768     Выходит из ближайшего цикла или switch — break;
771   Ветка value_t::number_unsigned
773     Вызывает write_number_with_ubjson_prefix(j.m_value.number_unsigned, add_prefix, use_bjdata)
774     Выходит из ближайшего цикла или switch — break;
777   Ветка value_t::number_float
779     Вызывает write_number_with_ubjson_prefix(j.m_value.number_float, add_prefix, use_bjdata)
780     Выходит из ближайшего цикла или switch — break;
783   Ветка value_t::string
785     Если (add_prefix)
787       Вызывает oa->write_character(to_char_type('S'))
789     Вызывает write_number_with_ubjson_prefix(j.m_value.string->size(), true, use_bjdata)
790     Вызывает oa->write_characters( reinterpret_cast<const CharType*>(j.m_value.string->c_str()), j.m_value.string->size())
793     Выходит из ближайшего цикла или switch — break;
796   Ветка value_t::array
798     Если (add_prefix)
800       Вызывает oa->write_character(to_char_type('['))
803     Объявляет — bool prefix_required = true;
804     Если (use_type && !j.m_value.array->empty())
806       Вызывает JSON_ASSERT(use_count)
807       Объявляет — const CharType first_prefix = ubjson_prefix(j.front(), use_bjdata);
808       Объявляет — const bool same_prefix = std::all_of(j.begin() + 1, j.end(), [this, first_prefix, use_bjdata](const BasicJsonType & v) { return ubjson_prefix(v, use_bjdata) == first_prefix; });
814       Объявляет — std::vector<CharType> bjdx = {'[', '{', 'S', 'H', 'T', 'F', 'N', 'Z'};
816       Если (same_prefix && !(use_bjdata && std::find(bjdx.begin(), bjdx.end(), first_prefix) != bjdx.end()))
818         Записывает в prefix_required значение false
819         Вызывает oa->write_character(to_char_type('$'))
820         Вызывает oa->write_character(first_prefix)
824     Если (use_count)
826       Вызывает oa->write_character(to_char_type('#'))
827       Вызывает write_number_with_ubjson_prefix(j.m_value.array->size(), true, use_bjdata)
830     Перебор — for (const auto& el : *j.m_value.array)
832       Вызывает write_ubjson(el, use_count, use_type, prefix_required, use_bjdata)
835     Если (!use_count)
837       Вызывает oa->write_character(to_char_type(']'))
840     Выходит из ближайшего цикла или switch — break;
843   Ветка value_t::binary
845     Если (add_prefix)
847       Вызывает oa->write_character(to_char_type('['))
850     Если (use_type && !j.m_value.binary->empty())
852       Вызывает JSON_ASSERT(use_count)
853       Вызывает oa->write_character(to_char_type('$'))
854       Вызывает oa->write_character('U')
857     Если (use_count)
859       Вызывает oa->write_character(to_char_type('#'))
860       Вызывает write_number_with_ubjson_prefix(j.m_value.binary->size(), true, use_bjdata)
863     Если (use_type)
865       Вызывает oa->write_characters( reinterpret_cast<const CharType*>(j.m_value.binary->data()), j.m_value.binary->size())
869     Иначе
871       Цикл — for (size_t i = 0; i < j.m_value.binary->size(); ++i)
873         Вызывает oa->write_character(to_char_type('U'))
874         Вызывает oa->write_character(j.m_value.binary->data()[i])
878     Если (!use_count)
880       Вызывает oa->write_character(to_char_type(']'))
883     Выходит из ближайшего цикла или switch — break;
886   Ветка value_t::object
888     Если (use_bjdata && j.m_value.object->size() == 3 && j.m_value.object->find("_ArrayType_") != j.m_value.object->end() && j.m_value.object->find("_ArraySize_") != j.m_value.object->end() && j.m_value.object->find("_ArrayData_") != j.m_value.object->end())
890       Если (!write_bjdata_ndarray(*j.m_value.object, use_count, use_type))
892         Выходит из ближайшего цикла или switch — break;
896     Если (add_prefix)
898       Вызывает oa->write_character(to_char_type('{'))
901     Объявляет — bool prefix_required = true;
902     Если (use_type && !j.m_value.object->empty())
904       Вызывает JSON_ASSERT(use_count)
905       Объявляет — const CharType first_prefix = ubjson_prefix(j.front(), use_bjdata);
906       Объявляет — const bool same_prefix = std::all_of(j.begin(), j.end(), [this, first_prefix, use_bjdata](const BasicJsonType & v) { return ubjson_prefix(v, use_bjdata) == first_prefix; });
912       Объявляет — std::vector<CharType> bjdx = {'[', '{', 'S', 'H', 'T', 'F', 'N', 'Z'};
914       Если (same_prefix && !(use_bjdata && std::find(bjdx.begin(), bjdx.end(), first_prefix) != bjdx.end()))
916         Записывает в prefix_required значение false
917         Вызывает oa->write_character(to_char_type('$'))
918         Вызывает oa->write_character(first_prefix)
922     Если (use_count)
924       Вызывает oa->write_character(to_char_type('#'))
925       Вызывает write_number_with_ubjson_prefix(j.m_value.object->size(), true, use_bjdata)
928     Перебор — for (const auto& el : *j.m_value.object)
930       Вызывает write_number_with_ubjson_prefix(el.first.size(), true, use_bjdata)
931       Вызывает oa->write_characters( reinterpret_cast<const CharType*>(el.first.c_str()), el.first.size())
934       Вызывает write_ubjson(el.second, use_count, use_type, prefix_required, use_bjdata)
937     Если (!use_count)
939       Вызывает oa->write_character(to_char_type('}'))
942     Выходит из ближайшего цикла или switch — break;
945   Ветка value_t::discarded
946   Ветка default
947     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620069"></a>

## detail::binary_writer::write_ubjson::__anon8f1dc2a90102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 810 · function

```
detail::binary_writer::write_ubjson::__anon8f1dc2a90102(const BasicJsonType & v)
```

Лямбда AST · строки 810–812

```
809 Захват лямбды — [this, first_prefix, use_bjdata]
811 Возвращает ubjson_prefix(v, use_bjdata) == first_prefix
```

<a id="sym-620070"></a>

## detail::binary_writer::write_ubjson::__anon8f1dc2a90202

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 908 · function

```
detail::binary_writer::write_ubjson::__anon8f1dc2a90202(const BasicJsonType & v)
```

Лямбда AST · строки 908–910

```
907 Захват лямбды — [this, first_prefix, use_bjdata]
909 Возвращает ubjson_prefix(v, use_bjdata) == first_prefix
```

<a id="sym-620071"></a>

## detail::binary_writer::calc_bson_entry_header_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 960 · function

```
std::size_t detail::binary_writer::calc_bson_entry_header_size(const string_t & name,const BasicJsonType & j)
```

AST · строки 960–970

```
962 Объявляет — const auto it = name.find(static_cast<typename string_t::value_type>(0));
963 Если (JSON_HEDLEY_UNLIKELY(it != BasicJsonType::string_t::npos))
965   Вызывает JSON_THROW(out_of_range::create(409, concat("BSON key cannot contain code point U+0000 (at byte ", std::to_string(it), ")"), &j))
966   Вызывает static_cast<void>(j)
969 Возвращает /*id*/ 1ul + name.size() + /*zero-terminator*/1u
```

<a id="sym-620072"></a>

## detail::binary_writer::write_bson_entry_header

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 975 · function

```
void detail::binary_writer::write_bson_entry_header(const string_t & name,const std::uint8_t element_type)
```

AST · строки 975–982

```
978 Вызывает oa->write_character(to_char_type(element_type))
979 Вызывает oa->write_characters( reinterpret_cast<const CharType*>(name.c_str()), name.size() + 1u)
```

<a id="sym-620073"></a>

## detail::binary_writer::write_bson_boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 987 · function

```
void detail::binary_writer::write_bson_boolean(const string_t & name,const bool value)
```

AST · строки 987–992

```
990 Вызывает write_bson_entry_header(name, 0x08)
991 Вызывает oa->write_character(value ? to_char_type(0x01) : to_char_type(0x00))
```

<a id="sym-620074"></a>

## detail::binary_writer::write_bson_double

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 997 · function

```
void detail::binary_writer::write_bson_double(const string_t & name,const double value)
```

AST · строки 997–1002

```
1000 Вызывает write_bson_entry_header(name, 0x01)
1001 Вызывает write_number<double>(value, true)
```

<a id="sym-620075"></a>

## detail::binary_writer::calc_bson_string_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1007 · function

```
std::size_t detail::binary_writer::calc_bson_string_size(const string_t & value)
```

AST · строки 1007–1010

```
1009 Возвращает sizeof(std::int32_t) + value.size() + 1ul
```

<a id="sym-620076"></a>

## detail::binary_writer::write_bson_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1015 · function

```
void detail::binary_writer::write_bson_string(const string_t & name,const string_t & value)
```

AST · строки 1015–1024

```
1018 Вызывает write_bson_entry_header(name, 0x02)
1020 Вызывает write_number<std::int32_t>(static_cast<std::int32_t>(value.size() + 1ul), true)
1021 Вызывает oa->write_characters( reinterpret_cast<const CharType*>(value.c_str()), value.size() + 1)
```

<a id="sym-620077"></a>

## detail::binary_writer::write_bson_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1029 · function

```
void detail::binary_writer::write_bson_null(const string_t & name)
```

Передаёт управление write_bson_entry_header с аргументами name, 0x0A. Сам вызов записан как отдельная инструкция.

AST · строки 1029–1032

```
1031 Вызывает write_bson_entry_header(name, 0x0A)
```

<a id="sym-620078"></a>

## detail::binary_writer::calc_bson_integer_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1037 · function

```
std::size_t detail::binary_writer::calc_bson_integer_size(const std::int64_t value)
```

AST · строки 1037–1042

```
1039 Возвращает (std::numeric_limits<std::int32_t>::min)() <= value && value <= (std::numeric_limits<std::int32_t>::max)() ? sizeof(std::int32_t) : sizeof(std::int64_t)
```

<a id="sym-620079"></a>

## detail::binary_writer::write_bson_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1047 · function

```
void detail::binary_writer::write_bson_integer(const string_t & name,const std::int64_t value)
```

AST · строки 1047–1060

```
1050 Если ((std::numeric_limits<std::int32_t>::min)() <= value && value <= (std::numeric_limits<std::int32_t>::max)())
1052   Вызывает write_bson_entry_header(name, 0x10)
1053   Вызывает write_number<std::int32_t>(static_cast<std::int32_t>(value), true)
1055 Иначе
1057   Вызывает write_bson_entry_header(name, 0x12)
1058   Вызывает write_number<std::int64_t>(static_cast<std::int64_t>(value), true)
```

<a id="sym-620080"></a>

## detail::binary_writer::calc_bson_unsigned_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1065 · function

```
std::size_t detail::binary_writer::calc_bson_unsigned_size(const std::uint64_t value)
```

AST · строки 1065–1070

```
1067 Возвращает (value <= static_cast<std::uint64_t>((std::numeric_limits<std::int32_t>::max)())) ? sizeof(std::int32_t) : sizeof(std::int64_t)
```

<a id="sym-620081"></a>

## detail::binary_writer::write_bson_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1075 · function

```
void detail::binary_writer::write_bson_unsigned(const string_t & name,const BasicJsonType & j)
```

AST · строки 1075–1092

```
1078 Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::int32_t>::max)()))
1080   Вызывает write_bson_entry_header(name, 0x10 /* int32 */)
1081   Вызывает write_number<std::int32_t>(static_cast<std::int32_t>(j.m_value.number_unsigned), true)
1083 Иначе
1083   Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::int64_t>::max)()))
1085     Вызывает write_bson_entry_header(name, 0x12 /* int64 */)
1086     Вызывает write_number<std::int64_t>(static_cast<std::int64_t>(j.m_value.number_unsigned), true)
1088   Иначе
1090     Вызывает JSON_THROW(out_of_range::create(407, concat("integer number ", std::to_string(j.m_value.number_unsigned), " cannot be represented by BSON as it does not fit int64"), &j))
```

<a id="sym-620082"></a>

## detail::binary_writer::write_bson_object_entry

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1097 · function

```
void detail::binary_writer::write_bson_object_entry(const string_t & name,const typename BasicJsonType::object_t & value)
```

AST · строки 1097–1102

```
1100 Вызывает write_bson_entry_header(name, 0x03)
1101 Вызывает write_bson_object(value)
```

<a id="sym-620083"></a>

## detail::binary_writer::calc_bson_array_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1107 · function

```
std::size_t detail::binary_writer::calc_bson_array_size(const typename BasicJsonType::array_t & value)
```

AST · строки 1107–1117

```
1109 Объявляет — std::size_t array_index = 0ul;
1111 Объявляет — const std::size_t embedded_document_size = std::accumulate(std::begin(value), std::end(value), static_cast<std::size_t>(0), [&array_index](std::size_t result, const typename BasicJsonType::array_t::value_type & el) { return result + calc_bson_element_size(std::to_string(array_index++), el); });
1116 Возвращает sizeof(std::int32_t) + embedded_document_size + 1ul
```

<a id="sym-620084"></a>

## detail::binary_writer::calc_bson_array_size::__anon8f1dc2a90302

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1112 · function

```
detail::binary_writer::calc_bson_array_size::__anon8f1dc2a90302(std::size_t result, const typename BasicJsonType::array_t::value_type & el)
```

Лямбда AST · строки 1112–1114

```
1111 Захват лямбды — [&array_index]
1113 Возвращает result + calc_bson_element_size(std::to_string(array_index++), el)
```

<a id="sym-620085"></a>

## detail::binary_writer::calc_bson_binary_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1122 · function

```
std::size_t detail::binary_writer::calc_bson_binary_size(const typename BasicJsonType::binary_t & value)
```

AST · строки 1122–1125

```
1124 Возвращает sizeof(std::int32_t) + value.size() + 1ul
```

<a id="sym-620086"></a>

## detail::binary_writer::write_bson_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1130 · function

```
void detail::binary_writer::write_bson_array(const string_t & name,const typename BasicJsonType::array_t & value)
```

AST · строки 1130–1144

```
1133 Вызывает write_bson_entry_header(name, 0x04)
1134 Вызывает write_number<std::int32_t>(static_cast<std::int32_t>(calc_bson_array_size(value)), true)
1136 Объявляет — std::size_t array_index = 0ul;
1138 Перебор — for (const auto& el : value)
1140   Вызывает write_bson_element(std::to_string(array_index++), el)
1143 Вызывает oa->write_character(to_char_type(0x00))
```

<a id="sym-620087"></a>

## detail::binary_writer::write_bson_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1149 · function

```
void detail::binary_writer::write_bson_binary(const string_t & name,const binary_t & value)
```

AST · строки 1149–1158

```
1152 Вызывает write_bson_entry_header(name, 0x05)
1154 Вызывает write_number<std::int32_t>(static_cast<std::int32_t>(value.size()), true)
1155 Вызывает write_number(value.has_subtype() ? static_cast<std::uint8_t>(value.subtype()) : static_cast<std::uint8_t>(0x00))
1157 Вызывает oa->write_characters(reinterpret_cast<const CharType*>(value.data()), value.size())
```

<a id="sym-620088"></a>

## detail::binary_writer::calc_bson_element_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1164 · function

```
std::size_t detail::binary_writer::calc_bson_element_size(const string_t & name,const BasicJsonType & j)
```

AST · строки 1164–1204

```
1167 Объявляет — const auto header_size = calc_bson_entry_header_size(name, j);
1168 Выбор ветви — switch (j.type())
1170   Ветка value_t::object
1171     Возвращает header_size + calc_bson_object_size(*j.m_value.object)
1173   Ветка value_t::array
1174     Возвращает header_size + calc_bson_array_size(*j.m_value.array)
1176   Ветка value_t::binary
1177     Возвращает header_size + calc_bson_binary_size(*j.m_value.binary)
1179   Ветка value_t::boolean
1180     Возвращает header_size + 1ul
1182   Ветка value_t::number_float
1183     Возвращает header_size + 8ul
1185   Ветка value_t::number_integer
1186     Возвращает header_size + calc_bson_integer_size(j.m_value.number_integer)
1188   Ветка value_t::number_unsigned
1189     Возвращает header_size + calc_bson_unsigned_size(j.m_value.number_unsigned)
1191   Ветка value_t::string
1192     Возвращает header_size + calc_bson_string_size(*j.m_value.string)
1194   Ветка value_t::null
1195     Возвращает header_size + 0ul
1198   Ветка value_t::discarded
1199   Ветка default
1200     Вызывает JSON_ASSERT(false)
1201     Возвращает 0ul
```

<a id="sym-620089"></a>

## detail::binary_writer::write_bson_element

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1212 · function

```
void detail::binary_writer::write_bson_element(const string_t & name,const BasicJsonType & j)
```

AST · строки 1212–1251

```
1215 Выбор ветви — switch (j.type())
1217   Ветка value_t::object
1218     Возвращает write_bson_object_entry(name, *j.m_value.object)
1220   Ветка value_t::array
1221     Возвращает write_bson_array(name, *j.m_value.array)
1223   Ветка value_t::binary
1224     Возвращает write_bson_binary(name, *j.m_value.binary)
1226   Ветка value_t::boolean
1227     Возвращает write_bson_boolean(name, j.m_value.boolean)
1229   Ветка value_t::number_float
1230     Возвращает write_bson_double(name, j.m_value.number_float)
1232   Ветка value_t::number_integer
1233     Возвращает write_bson_integer(name, j.m_value.number_integer)
1235   Ветка value_t::number_unsigned
1236     Возвращает write_bson_unsigned(name, j)
1238   Ветка value_t::string
1239     Возвращает write_bson_string(name, *j.m_value.string)
1241   Ветка value_t::null
1242     Возвращает write_bson_null(name)
1245   Ветка value_t::discarded
1246   Ветка default
1247     Вызывает JSON_ASSERT(false)
1248     Завершает вызов без значения
```

<a id="sym-620090"></a>

## detail::binary_writer::calc_bson_object_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1259 · function

```
std::size_t detail::binary_writer::calc_bson_object_size(const typename BasicJsonType::object_t & value)
```

AST · строки 1259–1268

```
1261 Объявляет — std::size_t document_size = std::accumulate(value.begin(), value.end(), static_cast<std::size_t>(0), [](size_t result, const typename BasicJsonType::object_t::value_type & el) { return result += calc_bson_element_size(el.first, el.second); });
1267 Возвращает sizeof(std::int32_t) + document_size + 1ul
```

<a id="sym-620091"></a>

## detail::binary_writer::calc_bson_object_size::__anon8f1dc2a90402

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1263 · function

```
detail::binary_writer::calc_bson_object_size::__anon8f1dc2a90402(size_t result, const typename BasicJsonType::object_t::value_type & el)
```

Лямбда AST · строки 1263–1265

```
1262 Захват лямбды — []
1264 Возвращает result += calc_bson_element_size(el.first, el.second)
```

<a id="sym-620092"></a>

## detail::binary_writer::write_bson_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1274 · function

```
void detail::binary_writer::write_bson_object(const typename BasicJsonType::object_t & value)
```

AST · строки 1274–1284

```
1276 Вызывает write_number<std::int32_t>(static_cast<std::int32_t>(calc_bson_object_size(value)), true)
1278 Перебор — for (const auto& el : value)
1280   Вызывает write_bson_element(el.first, el.second)
1283 Вызывает oa->write_character(to_char_type(0x00))
```

<a id="sym-620093"></a>

## detail::binary_writer::get_cbor_float_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1290 · function

```
CharType detail::binary_writer::get_cbor_float_prefix(float)
```

Возвращает результат to_char_type с аргументами 0xFA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1290–1293

```
1292 Возвращает to_char_type(0xFA)
```

<a id="sym-620094"></a>

## detail::binary_writer::get_cbor_float_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1295 · function

```
CharType detail::binary_writer::get_cbor_float_prefix(double)
```

Возвращает результат to_char_type с аргументами 0xFB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1295–1298

```
1297 Возвращает to_char_type(0xFB)
```

<a id="sym-620095"></a>

## detail::binary_writer::get_msgpack_float_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1304 · function

```
CharType detail::binary_writer::get_msgpack_float_prefix(float)
```

Возвращает результат to_char_type с аргументами 0xCA. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1307

```
1306 Возвращает to_char_type(0xCA)
```

<a id="sym-620096"></a>

## detail::binary_writer::get_msgpack_float_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1309 · function

```
CharType detail::binary_writer::get_msgpack_float_prefix(double)
```

Возвращает результат to_char_type с аргументами 0xCB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1312

```
1311 Возвращает to_char_type(0xCB)
```

<a id="sym-620097"></a>

## detail::binary_writer::write_number_with_ubjson_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1321 · function

```
void detail::binary_writer::write_number_with_ubjson_prefix(const NumberType n,const bool add_prefix,const bool use_bjdata)
```

AST · строки 1321–1330

```
1325 Если (add_prefix)
1327   Вызывает oa->write_character(get_ubjson_float_prefix(n))
1329 Вызывает write_number(n, use_bjdata)
```

<a id="sym-620098"></a>

## detail::binary_writer::write_number_with_ubjson_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1335 · function

```
void detail::binary_writer::write_number_with_ubjson_prefix(const NumberType n,const bool add_prefix,const bool use_bjdata)
```

AST · строки 1335–1417

```
1339 Если (n <= static_cast<std::uint64_t>((std::numeric_limits<std::int8_t>::max)()))
1341   Если (add_prefix)
1343     Вызывает oa->write_character(to_char_type('i'))
1345   Вызывает write_number(static_cast<std::uint8_t>(n), use_bjdata)
1347 Иначе
1347   Если (n <= (std::numeric_limits<std::uint8_t>::max)())
1349     Если (add_prefix)
1351       Вызывает oa->write_character(to_char_type('U'))
1353     Вызывает write_number(static_cast<std::uint8_t>(n), use_bjdata)
1355   Иначе
1355     Если (n <= static_cast<std::uint64_t>((std::numeric_limits<std::int16_t>::max)()))
1357       Если (add_prefix)
1359         Вызывает oa->write_character(to_char_type('I'))
1361       Вызывает write_number(static_cast<std::int16_t>(n), use_bjdata)
1363     Иначе
1363       Если (use_bjdata && n <= static_cast<uint64_t>((std::numeric_limits<uint16_t>::max)()))
1365         Если (add_prefix)
1367           Вызывает oa->write_character(to_char_type('u'))
1369         Вызывает write_number(static_cast<std::uint16_t>(n), use_bjdata)
1371       Иначе
1371         Если (n <= static_cast<std::uint64_t>((std::numeric_limits<std::int32_t>::max)()))
1373           Если (add_prefix)
1375             Вызывает oa->write_character(to_char_type('l'))
1377           Вызывает write_number(static_cast<std::int32_t>(n), use_bjdata)
1379         Иначе
1379           Если (use_bjdata && n <= static_cast<uint64_t>((std::numeric_limits<uint32_t>::max)()))
1381             Если (add_prefix)
1383               Вызывает oa->write_character(to_char_type('m'))
1385             Вызывает write_number(static_cast<std::uint32_t>(n), use_bjdata)
1387           Иначе
1387             Если (n <= static_cast<std::uint64_t>((std::numeric_limits<std::int64_t>::max)()))
1389               Если (add_prefix)
1391                 Вызывает oa->write_character(to_char_type('L'))
1393               Вызывает write_number(static_cast<std::int64_t>(n), use_bjdata)
1395             Иначе
1395               Если (use_bjdata && n <= (std::numeric_limits<uint64_t>::max)())
1397                 Если (add_prefix)
1399                   Вызывает oa->write_character(to_char_type('M'))
1401                 Вызывает write_number(static_cast<std::uint64_t>(n), use_bjdata)
1403               Иначе
1405                 Если (add_prefix)
1407                   Вызывает oa->write_character(to_char_type('H'))
1410                 Объявляет — const auto number = BasicJsonType(n).dump();
1411                 Вызывает write_number_with_ubjson_prefix(number.size(), true, use_bjdata)
1412                 Цикл — for (std::size_t i = 0; i < number.size(); ++i)
1414                   Вызывает oa->write_character(to_char_type(static_cast<std::uint8_t>(number[i])))
```

<a id="sym-620099"></a>

## detail::binary_writer::write_number_with_ubjson_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1423 · function

```
void detail::binary_writer::write_number_with_ubjson_prefix(const NumberType n,const bool add_prefix,const bool use_bjdata)
```

AST · строки 1423–1499

```
1427 Если ((std::numeric_limits<std::int8_t>::min)() <= n && n <= (std::numeric_limits<std::int8_t>::max)())
1429   Если (add_prefix)
1431     Вызывает oa->write_character(to_char_type('i'))
1433   Вызывает write_number(static_cast<std::int8_t>(n), use_bjdata)
1435 Иначе
1435   Если (static_cast<std::int64_t>((std::numeric_limits<std::uint8_t>::min)()) <= n && n <= static_cast<std::int64_t>((std::numeric_limits<std::uint8_t>::max)()))
1437     Если (add_prefix)
1439       Вызывает oa->write_character(to_char_type('U'))
1441     Вызывает write_number(static_cast<std::uint8_t>(n), use_bjdata)
1443   Иначе
1443     Если ((std::numeric_limits<std::int16_t>::min)() <= n && n <= (std::numeric_limits<std::int16_t>::max)())
1445       Если (add_prefix)
1447         Вызывает oa->write_character(to_char_type('I'))
1449       Вызывает write_number(static_cast<std::int16_t>(n), use_bjdata)
1451     Иначе
1451       Если (use_bjdata && (static_cast<std::int64_t>((std::numeric_limits<std::uint16_t>::min)()) <= n && n <= static_cast<std::int64_t>((std::numeric_limits<std::uint16_t>::max)())))
1453         Если (add_prefix)
1455           Вызывает oa->write_character(to_char_type('u'))
1457         Вызывает write_number(static_cast<uint16_t>(n), use_bjdata)
1459       Иначе
1459         Если ((std::numeric_limits<std::int32_t>::min)() <= n && n <= (std::numeric_limits<std::int32_t>::max)())
1461           Если (add_prefix)
1463             Вызывает oa->write_character(to_char_type('l'))
1465           Вызывает write_number(static_cast<std::int32_t>(n), use_bjdata)
1467         Иначе
1467           Если (use_bjdata && (static_cast<std::int64_t>((std::numeric_limits<std::uint32_t>::min)()) <= n && n <= static_cast<std::int64_t>((std::numeric_limits<std::uint32_t>::max)())))
1469             Если (add_prefix)
1471               Вызывает oa->write_character(to_char_type('m'))
1473             Вызывает write_number(static_cast<uint32_t>(n), use_bjdata)
1475           Иначе
1475             Если ((std::numeric_limits<std::int64_t>::min)() <= n && n <= (std::numeric_limits<std::int64_t>::max)())
1477               Если (add_prefix)
1479                 Вызывает oa->write_character(to_char_type('L'))
1481               Вызывает write_number(static_cast<std::int64_t>(n), use_bjdata)
1484             Иначе
1486               Если (add_prefix)
1488                 Вызывает oa->write_character(to_char_type('H'))
1491               Объявляет — const auto number = BasicJsonType(n).dump();
1492               Вызывает write_number_with_ubjson_prefix(number.size(), true, use_bjdata)
1493               Цикл — for (std::size_t i = 0; i < number.size(); ++i)
1495                 Вызывает oa->write_character(to_char_type(static_cast<std::uint8_t>(number[i])))
```

<a id="sym-620100"></a>

## detail::binary_writer::ubjson_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1504 · function

```
CharType detail::binary_writer::ubjson_prefix(const BasicJsonType & j,const bool use_bjdata) const
```

AST · строки 1504–1603

```
1506 Выбор ветви — switch (j.type())
1508   Ветка value_t::null
1509     Возвращает 'Z'
1511   Ветка value_t::boolean
1512     Возвращает j.m_value.boolean ? 'T' : 'F'
1514   Ветка value_t::number_integer
1516     Если ((std::numeric_limits<std::int8_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::int8_t>::max)())
1518       Возвращает 'i'
1520     Если ((std::numeric_limits<std::uint8_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::uint8_t>::max)())
1522       Возвращает 'U'
1524     Если ((std::numeric_limits<std::int16_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::int16_t>::max)())
1526       Возвращает 'I'
1528     Если (use_bjdata && ((std::numeric_limits<std::uint16_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::uint16_t>::max)()))
1530       Возвращает 'u'
1532     Если ((std::numeric_limits<std::int32_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::int32_t>::max)())
1534       Возвращает 'l'
1536     Если (use_bjdata && ((std::numeric_limits<std::uint32_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::uint32_t>::max)()))
1538       Возвращает 'm'
1540     Если ((std::numeric_limits<std::int64_t>::min)() <= j.m_value.number_integer && j.m_value.number_integer <= (std::numeric_limits<std::int64_t>::max)())
1542       Возвращает 'L'
1545     Возвращает 'H'
1548   Ветка value_t::number_unsigned
1550     Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::int8_t>::max)()))
1552       Возвращает 'i'
1554     Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::uint8_t>::max)()))
1556       Возвращает 'U'
1558     Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::int16_t>::max)()))
1560       Возвращает 'I'
1562     Если (use_bjdata && j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::uint16_t>::max)()))
1564       Возвращает 'u'
1566     Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::int32_t>::max)()))
1568       Возвращает 'l'
1570     Если (use_bjdata && j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::uint32_t>::max)()))
1572       Возвращает 'm'
1574     Если (j.m_value.number_unsigned <= static_cast<std::uint64_t>((std::numeric_limits<std::int64_t>::max)()))
1576       Возвращает 'L'
1578     Если (use_bjdata && j.m_value.number_unsigned <= (std::numeric_limits<std::uint64_t>::max)())
1580       Возвращает 'M'
1583     Возвращает 'H'
1586   Ветка value_t::number_float
1587     Возвращает get_ubjson_float_prefix(j.m_value.number_float)
1589   Ветка value_t::string
1590     Возвращает 'S'
1592   Ветка value_t::array
1593   Ветка value_t::binary
1594     Возвращает '['
1596   Ветка value_t::object
1597     Возвращает '{'
1599   Ветка value_t::discarded
1600   Ветка default
1601     Возвращает 'N'
```

<a id="sym-620101"></a>

## detail::binary_writer::get_ubjson_float_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1605 · function

```
CharType detail::binary_writer::get_ubjson_float_prefix(float)
```

AST · строки 1605–1608

```
1607 Возвращает 'd'
```

<a id="sym-620102"></a>

## detail::binary_writer::get_ubjson_float_prefix

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1610 · function

```
CharType detail::binary_writer::get_ubjson_float_prefix(double)
```

AST · строки 1610–1613

```
1612 Возвращает 'D'
```

<a id="sym-620103"></a>

## detail::binary_writer::write_bjdata_ndarray

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1618 · function

```
bool detail::binary_writer::write_bjdata_ndarray(const typename BasicJsonType::object_t & value,const bool use_count,const bool use_type)
```

AST · строки 1618–1725

```
1620 Объявляет — std::map<string_t, CharType> bjdtype = {{"uint8", 'U'}, {"int8", 'i'}, {"uint16", 'u'}, {"int16", 'I'}, {"uint32", 'm'}, {"int32", 'l'}, {"uint64", 'M'}, {"int64", 'L'}, {"single", 'd'}, {"double", 'D'}, {"char", 'C'} };
1624 Объявляет — string_t key = "_ArrayType_";
1625 Объявляет — auto it = bjdtype.find(static_cast<string_t>(value.at(key)));
1626 Если (it == bjdtype.end())
1628   Возвращает true
1630 Объявляет — CharType dtype = it->second;
1632 Записывает в key значение "_ArraySize_"
1633 Объявляет — std::size_t len = (value.at(key).empty() ? 0 : 1);
1634 Перебор — for (const auto& el : value.at(key))
1636   Обновляет len операцией *= с static_cast<std::size_t>(el.m_value.number_unsigned)
1639 Записывает в key значение "_ArrayData_"
1640 Если (value.at(key).size() != len)
1642   Возвращает true
1645 Вызывает oa->write_character('[')
1646 Вызывает oa->write_character('$')
1647 Вызывает oa->write_character(dtype)
1648 Вызывает oa->write_character('#')
1650 Записывает в key значение "_ArraySize_"
1651 Вызывает write_ubjson(value.at(key), use_count, use_type, true, true)
1653 Записывает в key значение "_ArrayData_"
1654 Если (dtype == 'U' || dtype == 'C')
1656   Перебор — for (const auto& el : value.at(key))
1658     Вызывает write_number(static_cast<std::uint8_t>(el.m_value.number_unsigned), true)
1661 Иначе
1661   Если (dtype == 'i')
1663     Перебор — for (const auto& el : value.at(key))
1665       Вызывает write_number(static_cast<std::int8_t>(el.m_value.number_integer), true)
1668   Иначе
1668     Если (dtype == 'u')
1670       Перебор — for (const auto& el : value.at(key))
1672         Вызывает write_number(static_cast<std::uint16_t>(el.m_value.number_unsigned), true)
1675     Иначе
1675       Если (dtype == 'I')
1677         Перебор — for (const auto& el : value.at(key))
1679           Вызывает write_number(static_cast<std::int16_t>(el.m_value.number_integer), true)
1682       Иначе
1682         Если (dtype == 'm')
1684           Перебор — for (const auto& el : value.at(key))
1686             Вызывает write_number(static_cast<std::uint32_t>(el.m_value.number_unsigned), true)
1689         Иначе
1689           Если (dtype == 'l')
1691             Перебор — for (const auto& el : value.at(key))
1693               Вызывает write_number(static_cast<std::int32_t>(el.m_value.number_integer), true)
1696           Иначе
1696             Если (dtype == 'M')
1698               Перебор — for (const auto& el : value.at(key))
1700                 Вызывает write_number(static_cast<std::uint64_t>(el.m_value.number_unsigned), true)
1703             Иначе
1703               Если (dtype == 'L')
1705                 Перебор — for (const auto& el : value.at(key))
1707                   Вызывает write_number(static_cast<std::int64_t>(el.m_value.number_integer), true)
1710               Иначе
1710                 Если (dtype == 'd')
1712                   Перебор — for (const auto& el : value.at(key))
1714                     Вызывает write_number(static_cast<float>(el.m_value.number_float), true)
1717                 Иначе
1717                   Если (dtype == 'D')
1719                     Перебор — for (const auto& el : value.at(key))
1721                       Вызывает write_number(static_cast<double>(el.m_value.number_float), true)
1724 Возвращает false
```

<a id="sym-620104"></a>

## detail::binary_writer::write_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1745 · function

```
void detail::binary_writer::write_number(const NumberType n,const bool OutputIsLittleEndian=false)
```

AST · строки 1745–1759

```
1748 Объявляет — std::array<CharType, sizeof(NumberType)> vec{};
1749 Вызывает std::memcpy(vec.data(), &n, sizeof(NumberType))
1752 Если (is_little_endian != OutputIsLittleEndian)
1755   Вызывает std::reverse(vec.begin(), vec.end())
1758 Вызывает oa->write_characters(vec.data(), sizeof(NumberType))
```

<a id="sym-620105"></a>

## detail::binary_writer::write_compact_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1761 · function

```
void detail::binary_writer::write_compact_float(const number_float_t n,detail::input_format_t format)
```

AST · строки 1761–1786

```
1763 Ветка препроцессора — #ifdef __GNUC__
1764   Операция — #pragma GCC diagnostic push
1765   Операция — #pragma GCC diagnostic ignored "-Wfloat-equal"
1767 Если (static_cast<double>(n) >= static_cast<double>(std::numeric_limits<float>::lowest()) && static_cast<double>(n) <= static_cast<double>((std::numeric_limits<float>::max)()) && static_cast<double>(static_cast<float>(n)) == static_cast<double>(n))
1771   Вызывает oa->write_character(format == detail::input_format_t::cbor ? get_cbor_float_prefix(static_cast<float>(n)) : get_msgpack_float_prefix(static_cast<float>(n)))
1774   Вызывает write_number(static_cast<float>(n))
1776 Иначе
1778   Вызывает oa->write_character(format == detail::input_format_t::cbor ? get_cbor_float_prefix(n) : get_msgpack_float_prefix(n))
1781   Вызывает write_number(n)
1783 Ветка препроцессора — #ifdef __GNUC__
1784   Операция — #pragma GCC diagnostic pop
```

<a id="sym-620106"></a>

## detail::binary_writer::to_char_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1795 · function

```
CharType detail::binary_writer::to_char_type(std::uint8_t x)
```

AST · строки 1795–1798

```
1797 Возвращает *reinterpret_cast<char*>(&x)
```

<a id="sym-620107"></a>

## detail::binary_writer::to_char_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1802 · function

```
CharType detail::binary_writer::to_char_type(std::uint8_t x)
```

AST · строки 1802–1809

```
1804 Операция — static_assert(sizeof(std::uint8_t) == sizeof(CharType), "size of CharType must be equal to std::uint8_t");
1805 Операция — static_assert(std::is_trivial<CharType>::value, "CharType must be trivial");
1806 Объявляет — CharType result;
1807 Вызывает std::memcpy(&result, &x, sizeof(x))
1808 Возвращает result
```

<a id="sym-620108"></a>

## detail::binary_writer::to_char_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1813 · function

```
CharType detail::binary_writer::to_char_type(std::uint8_t x)
```

AST · строки 1813–1816

```
1815 Возвращает x
```

<a id="sym-620109"></a>

## detail::binary_writer::to_char_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/binary_writer.hpp, строка 1824 · function

```
CharType detail::binary_writer::to_char_type(InputCharType x)
```

AST · строки 1824–1827

```
1826 Возвращает x
```

<a id="sym-620110"></a>

## detail::output_adapter_protocol::write_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 32 · prototype

```
void detail::output_adapter_protocol::write_character(CharType c)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620111"></a>

## detail::output_adapter_protocol::write_characters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 33 · prototype

```
void detail::output_adapter_protocol::write_characters(const CharType * s,std::size_t length)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620112"></a>

## detail::output_adapter_protocol::~output_adapter_protocol

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 34 · prototype

```
detail::output_adapter_protocol::~output_adapter_protocol()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620113"></a>

## detail::output_adapter_protocol::output_adapter_protocol

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 36 · prototype

```
detail::output_adapter_protocol::output_adapter_protocol()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620114"></a>

## detail::output_adapter_protocol::output_adapter_protocol

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 37 · prototype

```
detail::output_adapter_protocol::output_adapter_protocol(const output_adapter_protocol &)
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620115"></a>

## detail::output_adapter_protocol::output_adapter_protocol

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 38 · prototype

```
detail::output_adapter_protocol::output_adapter_protocol(output_adapter_protocol &&)
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620116"></a>

## detail::output_adapter_protocol::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 39 · prototype

```
output_adapter_protocol & detail::output_adapter_protocol::operator =(const output_adapter_protocol &)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-620117"></a>

## detail::output_adapter_protocol::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 40 · prototype

```
output_adapter_protocol & detail::output_adapter_protocol::operator =(output_adapter_protocol &&)
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-620118"></a>

## detail::output_vector_adapter::output_vector_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 52 · function

```
detail::output_vector_adapter::output_vector_adapter(std::vector<CharType,AllocatorType> & vec)
```

AST · строки 52–54

```
53 Инициализирует — : v(vec)
54 Пустое тело функции.
```

<a id="sym-620119"></a>

## detail::output_vector_adapter::write_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 56 · function

```
void detail::output_vector_adapter::write_character(CharType c)
```

Передаёт управление v.push_back с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает v.push_back(c)
```

<a id="sym-620120"></a>

## detail::output_vector_adapter::write_characters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 62 · function

```
JSON_HEDLEY_NON_NULL (2)void detail::output_vector_adapter::write_characters(const CharType * s,std::size_t length)
```

AST · строки 62–65

```
64 Вызывает v.insert(v.end(), s, s + length)
```

<a id="sym-620121"></a>

## detail::output_stream_adapter::output_stream_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 77 · function

```
detail::output_stream_adapter::output_stream_adapter(std::basic_ostream<CharType> & s)
```

AST · строки 77–79

```
78 Инициализирует — : stream(s)
79 Пустое тело функции.
```

<a id="sym-620122"></a>

## detail::output_stream_adapter::write_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 81 · function

```
void detail::output_stream_adapter::write_character(CharType c)
```

Передаёт управление stream.put с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает stream.put(c)
```

<a id="sym-620123"></a>

## detail::output_stream_adapter::write_characters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 87 · function

```
JSON_HEDLEY_NON_NULL (2)void detail::output_stream_adapter::write_characters(const CharType * s,std::size_t length)
```

AST · строки 87–90

```
89 Вызывает stream.write(s, static_cast<std::streamsize>(length))
```

<a id="sym-620124"></a>

## detail::output_string_adapter::output_string_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 102 · function

```
detail::output_string_adapter::output_string_adapter(StringType & s)
```

AST · строки 102–104

```
103 Инициализирует — : str(s)
104 Пустое тело функции.
```

<a id="sym-620125"></a>

## detail::output_string_adapter::write_character

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 106 · function

```
void detail::output_string_adapter::write_character(CharType c)
```

Передаёт управление str.push_back с аргументами c. Сам вызов записан как отдельная инструкция.

AST · строки 106–109

```
108 Вызывает str.push_back(c)
```

<a id="sym-620126"></a>

## detail::output_string_adapter::write_characters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 112 · function

```
JSON_HEDLEY_NON_NULL (2)void detail::output_string_adapter::write_characters(const CharType * s,std::size_t length)
```

Передаёт управление str.append с аргументами s, length. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает str.append(s, length)
```

<a id="sym-620127"></a>

## detail::output_adapter::output_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 126 · function

```
detail::output_adapter::output_adapter(std::vector<CharType,AllocatorType> & vec)
```

AST · строки 126–127

```
127 Инициализирует — : oa(std::make_shared<output_vector_adapter<CharType, AllocatorType>>(vec))
127 Пустое тело функции.
```

<a id="sym-620128"></a>

## detail::output_adapter::output_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 130 · function

```
detail::output_adapter::output_adapter(std::basic_ostream<CharType> & s)
```

AST · строки 130–131

```
131 Инициализирует — : oa(std::make_shared<output_stream_adapter<CharType>>(s))
131 Пустое тело функции.
```

<a id="sym-620129"></a>

## detail::output_adapter::output_adapter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 134 · function

```
detail::output_adapter::output_adapter(StringType & s)
```

AST · строки 134–135

```
135 Инициализирует — : oa(std::make_shared<output_string_adapter<CharType, StringType>>(s))
135 Пустое тело функции.
```

<a id="sym-620130"></a>

## detail::output_adapter::operator output_adapter_t<CharType>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/output_adapters.hpp, строка 137 · function

```
detail::output_adapter::operator output_adapter_t<CharType>()
```

Границы Ctags · строки 137–140

```
139 Возвращает oa
```

<a id="sym-620131"></a>

## detail::serializer::serializer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 67 · function

```
detail::serializer::serializer(output_adapter_t<char> s,const char ichar,error_handler_t error_handler_=error_handler_t::strict)
```

AST · строки 67–76

```
69 Инициализирует — : o(std::move(s)) , loc(std::localeconv()) , thousands_sep(loc->thousands_sep == nullptr ? '\0' : std::char_traits<char>::to_char_type(* (loc->thousands_sep))) , decimal_point(loc->decimal_point == nullptr ? '\0' : std::char_traits<char>::to_char_type(* (loc->decimal_point))) , indent_char(ichar) , indent_string(512, indent_char) , error_handler(error_handler_)
76 Пустое тело функции.
```

<a id="sym-620132"></a>

## detail::serializer::serializer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 79 · prototype

```
detail::serializer::serializer(const serializer &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620133"></a>

## detail::serializer::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 80 · prototype

```
serializer & detail::serializer::operator =(const serializer &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620134"></a>

## detail::serializer::serializer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 81 · prototype

```
detail::serializer::serializer(serializer &&)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-620135"></a>

## detail::serializer::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 82 · prototype

```
serializer & detail::serializer::operator =(serializer &&)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620136"></a>

## detail::serializer::~serializer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 83 · prototype

```
detail::serializer::~serializer()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620137"></a>

## detail::serializer::dump

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 107 · function

```
void detail::serializer::dump(const BasicJsonType & val,const bool pretty_print,const bool ensure_ascii,const unsigned int indent_step,const unsigned int current_indent=0)
```

AST · строки 107–374

```
113 Выбор ветви — switch (val.m_type)
115   Ветка value_t::object
117     Если (val.m_value.object->empty())
119       Вызывает o->write_characters("{}", 2)
120       Завершает вызов без значения
123     Если (pretty_print)
125       Вызывает o->write_characters("{\n", 2)
128       Объявляет — const auto new_indent = current_indent + indent_step;
129       Если (JSON_HEDLEY_UNLIKELY(indent_string.size() < new_indent))
131         Вызывает indent_string.resize(indent_string.size() * 2, ' ')
135       Объявляет — auto i = val.m_value.object->cbegin();
136       Цикл — for (std::size_t cnt = 0; cnt < val.m_value.object->size() - 1; ++cnt, ++i)
138         Вызывает o->write_characters(indent_string.c_str(), new_indent)
139         Вызывает o->write_character('\"')
140         Вызывает dump_escaped(i->first, ensure_ascii)
141         Вызывает o->write_characters("\": ", 3)
142         Вызывает dump(i->second, true, ensure_ascii, indent_step, new_indent)
143         Вызывает o->write_characters(",\n", 2)
147       Вызывает JSON_ASSERT(i != val.m_value.object->cend())
148       Вызывает JSON_ASSERT(std::next(i) == val.m_value.object->cend())
149       Вызывает o->write_characters(indent_string.c_str(), new_indent)
150       Вызывает o->write_character('\"')
151       Вызывает dump_escaped(i->first, ensure_ascii)
152       Вызывает o->write_characters("\": ", 3)
153       Вызывает dump(i->second, true, ensure_ascii, indent_step, new_indent)
155       Вызывает o->write_character('\n')
156       Вызывает o->write_characters(indent_string.c_str(), current_indent)
157       Вызывает o->write_character('}')
159     Иначе
161       Вызывает o->write_character('{')
164       Объявляет — auto i = val.m_value.object->cbegin();
165       Цикл — for (std::size_t cnt = 0; cnt < val.m_value.object->size() - 1; ++cnt, ++i)
167         Вызывает o->write_character('\"')
168         Вызывает dump_escaped(i->first, ensure_ascii)
169         Вызывает o->write_characters("\":", 2)
170         Вызывает dump(i->second, false, ensure_ascii, indent_step, current_indent)
171         Вызывает o->write_character(',')
175       Вызывает JSON_ASSERT(i != val.m_value.object->cend())
176       Вызывает JSON_ASSERT(std::next(i) == val.m_value.object->cend())
177       Вызывает o->write_character('\"')
178       Вызывает dump_escaped(i->first, ensure_ascii)
179       Вызывает o->write_characters("\":", 2)
180       Вызывает dump(i->second, false, ensure_ascii, indent_step, current_indent)
182       Вызывает o->write_character('}')
185     Завершает вызов без значения
188   Ветка value_t::array
190     Если (val.m_value.array->empty())
192       Вызывает o->write_characters("[]", 2)
193       Завершает вызов без значения
196     Если (pretty_print)
198       Вызывает o->write_characters("[\n", 2)
201       Объявляет — const auto new_indent = current_indent + indent_step;
202       Если (JSON_HEDLEY_UNLIKELY(indent_string.size() < new_indent))
204         Вызывает indent_string.resize(indent_string.size() * 2, ' ')
208       Цикл — for (auto i = val.m_value.array->cbegin(); i != val.m_value.array->cend() - 1; ++i)
211         Вызывает o->write_characters(indent_string.c_str(), new_indent)
212         Вызывает dump(*i, true, ensure_ascii, indent_step, new_indent)
213         Вызывает o->write_characters(",\n", 2)
217       Вызывает JSON_ASSERT(!val.m_value.array->empty())
218       Вызывает o->write_characters(indent_string.c_str(), new_indent)
219       Вызывает dump(val.m_value.array->back(), true, ensure_ascii, indent_step, new_indent)
221       Вызывает o->write_character('\n')
222       Вызывает o->write_characters(indent_string.c_str(), current_indent)
223       Вызывает o->write_character(']')
225     Иначе
227       Вызывает o->write_character('[')
230       Цикл — for (auto i = val.m_value.array->cbegin(); i != val.m_value.array->cend() - 1; ++i)
233         Вызывает dump(*i, false, ensure_ascii, indent_step, current_indent)
234         Вызывает o->write_character(',')
238       Вызывает JSON_ASSERT(!val.m_value.array->empty())
239       Вызывает dump(val.m_value.array->back(), false, ensure_ascii, indent_step, current_indent)
241       Вызывает o->write_character(']')
244     Завершает вызов без значения
247   Ветка value_t::string
249     Вызывает o->write_character('\"')
250     Вызывает dump_escaped(*val.m_value.string, ensure_ascii)
251     Вызывает o->write_character('\"')
252     Завершает вызов без значения
255   Ветка value_t::binary
257     Если (pretty_print)
259       Вызывает o->write_characters("{\n", 2)
262       Объявляет — const auto new_indent = current_indent + indent_step;
263       Если (JSON_HEDLEY_UNLIKELY(indent_string.size() < new_indent))
265         Вызывает indent_string.resize(indent_string.size() * 2, ' ')
268       Вызывает o->write_characters(indent_string.c_str(), new_indent)
270       Вызывает o->write_characters("\"bytes\": [", 10)
272       Если (!val.m_value.binary->empty())
274         Цикл — for (auto i = val.m_value.binary->cbegin(); i != val.m_value.binary->cend() - 1; ++i)
277           Вызывает dump_integer(*i)
278           Вызывает o->write_characters(", ", 2)
280         Вызывает dump_integer(val.m_value.binary->back())
283       Вызывает o->write_characters("],\n", 3)
284       Вызывает o->write_characters(indent_string.c_str(), new_indent)
286       Вызывает o->write_characters("\"subtype\": ", 11)
287       Если (val.m_value.binary->has_subtype())
289         Вызывает dump_integer(val.m_value.binary->subtype())
291       Иначе
293         Вызывает o->write_characters("null", 4)
295       Вызывает o->write_character('\n')
296       Вызывает o->write_characters(indent_string.c_str(), current_indent)
297       Вызывает o->write_character('}')
299     Иначе
301       Вызывает o->write_characters("{\"bytes\":[", 10)
303       Если (!val.m_value.binary->empty())
305         Цикл — for (auto i = val.m_value.binary->cbegin(); i != val.m_value.binary->cend() - 1; ++i)
308           Вызывает dump_integer(*i)
309           Вызывает o->write_character(',')
311         Вызывает dump_integer(val.m_value.binary->back())
314       Вызывает o->write_characters("],\"subtype\":", 12)
315       Если (val.m_value.binary->has_subtype())
317         Вызывает dump_integer(val.m_value.binary->subtype())
318         Вызывает o->write_character('}')
320       Иначе
322         Вызывает o->write_characters("null}", 5)
325     Завершает вызов без значения
328   Ветка value_t::boolean
330     Если (val.m_value.boolean)
332       Вызывает o->write_characters("true", 4)
334     Иначе
336       Вызывает o->write_characters("false", 5)
338     Завершает вызов без значения
341   Ветка value_t::number_integer
343     Вызывает dump_integer(val.m_value.number_integer)
344     Завершает вызов без значения
347   Ветка value_t::number_unsigned
349     Вызывает dump_integer(val.m_value.number_unsigned)
350     Завершает вызов без значения
353   Ветка value_t::number_float
355     Вызывает dump_float(val.m_value.number_float)
356     Завершает вызов без значения
359   Ветка value_t::discarded
361     Вызывает o->write_characters("<discarded>", 11)
362     Завершает вызов без значения
365   Ветка value_t::null
367     Вызывает o->write_characters("null", 4)
368     Завершает вызов без значения
371   Ветка default
372     Вызывает JSON_ASSERT(false)
```

<a id="sym-620138"></a>

## detail::serializer::count_digits

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 646 · function

```
unsigned int detail::serializer::count_digits(number_unsigned_t x)
```

AST · строки 646–670

```
648 Объявляет — unsigned int n_digits = 1;
649 Цикл — for (;;)
651   Если (x < 10)
653     Возвращает n_digits
655   Если (x < 100)
657     Возвращает n_digits + 1
659   Если (x < 1000)
661     Возвращает n_digits + 2
663   Если (x < 10000)
665     Возвращает n_digits + 3
667   Записывает в x значение x / 10000u
668   Обновляет n_digits операцией += с 4
```

<a id="sym-620139"></a>

## detail::serializer::hex_bytes

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 677 · function

```
std::string detail::serializer::hex_bytes(std::uint8_t byte)
```

AST · строки 677–684

```
679 Объявляет — std::string result = "FF";
680 Объявляет — constexpr const char* nibble_to_hex = "0123456789ABCDEF";
681 Записывает в result[0] значение nibble_to_hex[byte / 16]
682 Записывает в result[1] значение nibble_to_hex[byte % 16]
683 Возвращает result
```

<a id="sym-620140"></a>

## detail::serializer::is_negative_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 688 · function

```
bool detail::serializer::is_negative_number(NumberType x)
```

Результат определяет оператор < для левого операнда x и правого операнда 0.

AST · строки 688–691

```
690 Возвращает x < 0
```

<a id="sym-620141"></a>

## detail::serializer::is_negative_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 694 · function

```
bool detail::serializer::is_negative_number(NumberType)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 694–697

```
696 Возвращает false
```

<a id="sym-620142"></a>

## detail::serializer::dump_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 714 · function

```
void detail::serializer::dump_integer(NumberType x)
```

AST · строки 714–789

```
716 Объявляет — static constexpr std::array<std::array<char, 2>, 100> digits_to_99 { { {{'0', '0'}}, {{'0', '1'}}, {{'0', '2'}}, {{'0', '3'}}, {{'0', '4'}}, {{'0', '5'}}, {{'0', '6'}}, {{'0', '7'}}, {{'0', '8'}}, {{'0', '9'}}, {{'1', '0'}}, {{'1', '1'}}, {{'1', '2'}}, {{'1', '3'}}, {{'1', '4'}}, {{'1', '5'}}, {{'1', '6'}}, {{'1', '7'}}, {{'1', '8'}}, {{'1', '9'}}, {{'2', '0'}}, {{'2', '1'}}, {{'2', '2'}}, {{'2', '3'}}, {{'2', '4'}}, {{'2', '5'}}, {{'2', '6'}}, {{'2', '7'}}, {{'2', '8'}}, {{'2', '9'}}, {{'3', '0'}}, {{'3', '1'}}, {{'3', '2'}}, {{'3', '3'}}, {{'3', '4'}}, {{'3', '5'}}, {{'3', '6'}}, {{'3', '7'}}, {{'3', '8'}}, {{'3', '9'}}, {{'4', '0'}}, {{'4', '1'}}, {{'4', '2'}}, {{'4', '3'}}, {{'4', '4'}}, {{'4', '5'}}, {{'4', '6'}}, {{'4', '7'}}, {{'4', '8'}}, {{'4', '9'}}, {{'5', '0'}}, {{'5', '1'}}, {{'5', '2'}}, {{'5', '3'}}, {{'5', '4'}}, {{'5', '5'}}, {{'5', '6'}}, {{'5', '7'}}, {{'5', '8'}}, {{'5', '9'}}, {{'6', '0'}}, {{'6', '1'}}, {{'6', '2'}}, {{'6', '3'}}, {{'6', '4'}}, {{'6', '5'}}, {{'6', '6'}}, {{'6', '7'}}, {{'6', '8'}}, {{'6', '9'}}, {{'7', '0'}}, {{'7', '1'}}, {{'7', '2'}}, {{'7', '3'}}, {{'7', '4'}}, {{'7', '5'}}, {{'7', '6'}}, {{'7', '7'}}, {{'7', '8'}}, {{'7', '9'}}, {{'8', '0'}}, {{'8', '1'}}, {{'8', '2'}}, {{'8', '3'}}, {{'8', '4'}}, {{'8', '5'}}, {{'8', '6'}}, {{'8', '7'}}, {{'8', '8'}}, {{'8', '9'}}, {{'9', '0'}}, {{'9', '1'}}, {{'9', '2'}}, {{'9', '3'}}, {{'9', '4'}}, {{'9', '5'}}, {{'9', '6'}}, {{'9', '7'}}, {{'9', '8'}}, {{'9', '9'}}, } };
733 Если (x == 0)
735   Вызывает o->write_character('0')
736   Завершает вызов без значения
740 Объявляет — auto buffer_ptr = number_buffer.begin();
742 Объявляет — number_unsigned_t abs_value;
744 Объявляет — unsigned int n_chars{};
746 Если (is_negative_number(x))
748   Записывает в *buffer_ptr значение '-'
749   Записывает в abs_value значение remove_sign(static_cast<number_integer_t>(x))
752   Записывает в n_chars значение 1 + count_digits(abs_value)
754 Иначе
756   Записывает в abs_value значение static_cast<number_unsigned_t>(x)
757   Записывает в n_chars значение count_digits(abs_value)
761 Вызывает JSON_ASSERT(n_chars < number_buffer.size() - 1)
765 Обновляет buffer_ptr операцией += с n_chars
769 Цикл с условием — while (abs_value >= 100)
771   Объявляет — const auto digits_index = static_cast<unsigned>((abs_value % 100));
772   Обновляет abs_value операцией /= с 100
773   Записывает в *(--buffer_ptr) значение digits_to_99[digits_index][1]
774   Записывает в *(--buffer_ptr) значение digits_to_99[digits_index][0]
777 Если (abs_value >= 10)
779   Объявляет — const auto digits_index = static_cast<unsigned>(abs_value);
780   Записывает в *(--buffer_ptr) значение digits_to_99[digits_index][1]
781   Записывает в *(--buffer_ptr) значение digits_to_99[digits_index][0]
783 Иначе
785   Записывает в *(--buffer_ptr) значение static_cast<char>('0' + abs_value)
788 Вызывает o->write_characters(number_buffer.data(), n_chars)
```

<a id="sym-620143"></a>

## detail::serializer::dump_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 799 · function

```
void detail::serializer::dump_float(number_float_t x)
```

AST · строки 799–818

```
802 Если (!std::isfinite(x))
804   Вызывает o->write_characters("null", 4)
805   Завершает вызов без значения
813 Объявляет — static constexpr bool is_ieee_single_or_double = (std::numeric_limits<number_float_t>::is_iec559 && std::numeric_limits<number_float_t>::digits == 24 && std::numeric_limits<number_float_t>::max_exponent == 128) || (std::numeric_limits<number_float_t>::is_iec559 && std::numeric_limits<number_float_t>::digits == 53 && std::numeric_limits<number_float_t>::max_exponent == 1024);
817 Вызывает dump_float(x, std::integral_constant<bool, is_ieee_single_or_double>())
```

<a id="sym-620144"></a>

## detail::serializer::dump_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 820 · function

```
void detail::serializer::dump_float(number_float_t x,std::true_type)
```

AST · строки 820–826

```
822 Объявляет — auto* begin = number_buffer.data();
823 Объявляет — auto* end = ::nlohmann::detail::to_chars(begin, begin + number_buffer.size(), x);
825 Вызывает o->write_characters(begin, static_cast<size_t>(end - begin))
```

<a id="sym-620145"></a>

## detail::serializer::dump_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 828 · function

```
void detail::serializer::dump_float(number_float_t x,std::false_type)
```

AST · строки 828–877

```
831 Объявляет — static constexpr auto d = std::numeric_limits<number_float_t>::max_digits10;
835 Объявляет — std::ptrdiff_t len = (std::snprintf)(number_buffer.data(), number_buffer.size(), "%.*g", d, x);
838 Вызывает JSON_ASSERT(len > 0)
840 Вызывает JSON_ASSERT(static_cast<std::size_t>(len) < number_buffer.size())
843 Если (thousands_sep != '\0')
846   Объявляет — const auto end = std::remove(number_buffer.begin(), number_buffer.begin() + len, thousands_sep);
847   Вызывает std::fill(end, number_buffer.end(), '\0')
848   Вызывает JSON_ASSERT((end - number_buffer.begin()) <= len)
849   Записывает в len значение (end - number_buffer.begin())
853 Если (decimal_point != '\0' && decimal_point != '.')
856   Объявляет — const auto dec_pos = std::find(number_buffer.begin(), number_buffer.end(), decimal_point);
857   Если (dec_pos != number_buffer.end())
859     Записывает в *dec_pos значение '.'
863 Вызывает o->write_characters(number_buffer.data(), static_cast<std::size_t>(len))
866 Объявляет — const bool value_is_int_like = std::none_of(number_buffer.begin(), number_buffer.begin() + len + 1, [](char c) { return c == '.' || c == 'e'; });
873 Если (value_is_int_like)
875   Вызывает o->write_characters(".0", 2)
```

<a id="sym-620146"></a>

## detail::serializer::dump_float::__anonfb2a77a20102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 869 · function

```
detail::serializer::dump_float::__anonfb2a77a20102(char c)
```

Лямбда AST · строки 869–871

```
868 Захват лямбды — []
870 Возвращает c == '.' || c == 'e'
```

<a id="sym-620147"></a>

## detail::serializer::decode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 900 · function

```
std::uint8_t detail::serializer::decode(std::uint8_t & state,std::uint32_t & codep,const std::uint8_t byte)
```

AST · строки 900–933

```
902 Объявляет — static const std::array<std::uint8_t, 400> utf8d = { { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 00..1F 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 20..3F 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 40..5F 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 60..7F 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, 9, // 80..9F 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, // A0..BF 8, 8, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, // C0..DF 0xA, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x3, 0x4, 0x3, 0x3, // E0..EF 0xB, 0x6, 0x6, 0x6, 0x5, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8, 0x8, // F0..FF 0x0, 0x1, 0x2, 0x3, 0x5, 0x8, 0x7, 0x1, 0x1, 0x1, 0x4, 0x6, 0x1, 0x1, 0x1, 0x1, // s0..s0 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 1, // s1..s2 1, 2, 1, 1, 1, 1, 1, 2, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, // s3..s4 1, 2, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 3, 1, 3, 1, 1, 1, 1, 1, 1, // s5..s6 1, 3, 1, 1, 1, 1, 1, 3, 1, 3, 1, 1, 1, 1, 1, 1, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 // s7..s8 } };
922 Вызывает JSON_ASSERT(byte < utf8d.size())
923 Объявляет — const std::uint8_t type = utf8d[byte];
925 Записывает в codep значение (state != UTF8_ACCEPT) ? (byte & 0x3fu) | (codep << 6u) : (0xFFu >> type) & (byte)
929 Объявляет — std::size_t index = 256u + static_cast<size_t>(state) * 16u + static_cast<size_t>(type);
930 Вызывает JSON_ASSERT(index < 400)
931 Записывает в state значение utf8d[index]
932 Возвращает state
```

<a id="sym-620148"></a>

## detail::serializer::remove_sign

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 940 · function

```
number_unsigned_t detail::serializer::remove_sign(number_unsigned_t x)
```

AST · строки 940–944

```
942 Вызывает JSON_ASSERT(false)
943 Возвращает x
```

<a id="sym-620149"></a>

## detail::serializer::remove_sign

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/output/serializer.hpp, строка 955 · function

```
number_unsigned_t detail::serializer::remove_sign(number_integer_t x)
```

AST · строки 955–959

```
957 Вызывает JSON_ASSERT(x < 0 && x < (std::numeric_limits<number_integer_t>::max)())
958 Возвращает static_cast<number_unsigned_t>(-(x + 1)) + 1
```

<a id="sym-620150"></a>

## detail::concat_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 22 · function

```
std::size_t detail::concat_length()
```

AST · строки 22–25

```
24 Возвращает 0
```

<a id="sym-620151"></a>

## detail::concat_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 28 · prototype

```
std::size_t detail::concat_length(const char * cstr,Args &&...rest)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0621.md#sym-620154) · [вариант 2](symbols-0624.md#sym-623102) · [вариант 3](symbols-0627.md#sym-626050) · [вариант 4](symbols-0629.md#sym-628998) · [вариант 5](symbols-0632.md#sym-631946)

<a id="sym-620152"></a>

## detail::concat_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 31 · prototype

```
std::size_t detail::concat_length(const StringType & str,Args &&...rest)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0621.md#sym-620155) · [вариант 2](symbols-0624.md#sym-623103) · [вариант 3](symbols-0627.md#sym-626051) · [вариант 4](symbols-0629.md#sym-628999) · [вариант 5](symbols-0632.md#sym-631947)

<a id="sym-620153"></a>

## detail::concat_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 34 · function

```
std::size_t detail::concat_length(const char,Args &&...rest)
```

AST · строки 34–37

```
36 Возвращает 1 + concat_length(std::forward<Args>(rest)...)
```

<a id="sym-620154"></a>

## detail::concat_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 40 · function

```
std::size_t detail::concat_length(const char * cstr,Args &&...rest)
```

AST · строки 40–44

```
43 Возвращает ::strlen(cstr) + concat_length(std::forward<Args>(rest)...)
```

<a id="sym-620155"></a>

## detail::concat_length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 47 · function

```
std::size_t detail::concat_length(const StringType & str,Args &&...rest)
```

AST · строки 47–50

```
49 Возвращает str.size() + concat_length(std::forward<Args>(rest)...)
```

<a id="sym-620156"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 53 · function

```
void detail::concat_into(OutStringType &)
```

AST · строки 53–54

```
54 Пустое тело функции.
```

<a id="sym-620157"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 83 · prototype

```
void detail::concat_into(OutStringType & out,Arg && arg,Args &&...rest)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0621.md#sym-620160) · [вариант 2](symbols-0621.md#sym-620161) · [вариант 3](symbols-0624.md#sym-623108) · [вариант 4](symbols-0624.md#sym-623109) · [вариант 5](symbols-0627.md#sym-626056) · [вариант 6](symbols-0627.md#sym-626057) · [вариант 7](symbols-0630.md#sym-629004) · [вариант 8](symbols-0630.md#sym-629005) · [вариант 9](symbols-0632.md#sym-631952) · [вариант 10](symbols-0632.md#sym-631953)

Употребления имени в той же области · [строка 141](symbols-0621.md#sym-620164) · [строка 141](symbols-0624.md#sym-623112) · [строка 141](symbols-0627.md#sym-626060) · [строка 141](symbols-0630.md#sym-629008)

<a id="sym-620158"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 89 · prototype

```
void detail::concat_into(OutStringType & out,const Arg & arg,Args &&...rest)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0621.md#sym-620162) · [вариант 2](symbols-0621.md#sym-620163) · [вариант 3](symbols-0624.md#sym-623110) · [вариант 4](symbols-0624.md#sym-623111) · [вариант 5](symbols-0627.md#sym-626058) · [вариант 6](symbols-0627.md#sym-626059) · [вариант 7](symbols-0630.md#sym-629006) · [вариант 8](symbols-0630.md#sym-629007) · [вариант 9](symbols-0632.md#sym-631954) · [вариант 10](symbols-0632.md#sym-631955)

Употребления имени в той же области · [строка 141](symbols-0621.md#sym-620164) · [строка 141](symbols-0624.md#sym-623112) · [строка 141](symbols-0627.md#sym-626060) · [строка 141](symbols-0630.md#sym-629008)

<a id="sym-620159"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 96 · prototype

```
void detail::concat_into(OutStringType & out,const Arg & arg,Args &&...rest)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0621.md#sym-620162) · [вариант 2](symbols-0621.md#sym-620163) · [вариант 3](symbols-0624.md#sym-623110) · [вариант 4](symbols-0624.md#sym-623111) · [вариант 5](symbols-0627.md#sym-626058) · [вариант 6](symbols-0627.md#sym-626059) · [вариант 7](symbols-0630.md#sym-629006) · [вариант 8](symbols-0630.md#sym-629007) · [вариант 9](symbols-0632.md#sym-631954) · [вариант 10](symbols-0632.md#sym-631955)

Употребления имени в той же области · [строка 141](symbols-0621.md#sym-620164) · [строка 141](symbols-0624.md#sym-623112) · [строка 141](symbols-0627.md#sym-626060) · [строка 141](symbols-0630.md#sym-629008)

<a id="sym-620160"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 100 · function

```
void detail::concat_into(OutStringType & out,Arg && arg,Args &&...rest)
```

AST · строки 100–104

```
102 Вызывает out.append(std::forward<Arg>(arg))
103 Вызывает concat_into(out, std::forward<Args>(rest)...)
```

<a id="sym-620161"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 109 · function

```
void detail::concat_into(OutStringType & out,Arg && arg,Args &&...rest)
```

AST · строки 109–113

```
111 Обновляет out операцией += с std::forward<Arg>(arg)
112 Вызывает concat_into(out, std::forward<Args>(rest)...)
```

<a id="sym-620162"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 119 · function

```
void detail::concat_into(OutStringType & out,const Arg & arg,Args &&...rest)
```

AST · строки 119–123

```
121 Вызывает out.append(arg.begin(), arg.end())
122 Вызывает concat_into(out, std::forward<Args>(rest)...)
```

<a id="sym-620163"></a>

## detail::concat_into

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 130 · function

```
void detail::concat_into(OutStringType & out,const Arg & arg,Args &&...rest)
```

AST · строки 130–134

```
132 Вызывает out.append(arg.data(), arg.size())
133 Вызывает concat_into(out, std::forward<Args>(rest)...)
```

<a id="sym-620164"></a>

## detail::concat

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_concat.hpp, строка 137 · function

```
OutStringType detail::concat(Args &&...args)
```

AST · строки 137–143

```
139 Объявляет — OutStringType str;
140 Вызывает str.reserve(concat_length(std::forward<Args>(args)...))
141 Вызывает concat_into(str, std::forward<Args>(args)...)
142 Возвращает str
```

<a id="sym-620165"></a>

## detail::replace_substring

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_escape.hpp, строка 31 · function

```
void detail::replace_substring(StringType & s,const StringType & f,const StringType & t)
```

AST · строки 31–40

```
34 Вызывает JSON_ASSERT(!f.empty())
35 Цикл — for (auto pos = s.find(f); // find first occurrence of f pos != StringType::npos; // make sure f was found s.replace(pos, f.size(), t), // replace with t, and pos = s.find(f, pos + t.size())) // find next occurrence of f
```

<a id="sym-620166"></a>

## detail::escape

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_escape.hpp, строка 50 · function

```
StringType detail::escape(StringType s)
```

AST · строки 50–55

```
52 Вызывает replace_substring(s, StringType{"~"}, StringType{"~0"})
53 Вызывает replace_substring(s, StringType{"/"}, StringType{"~1"})
54 Возвращает s
```

<a id="sym-620167"></a>

## detail::unescape

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/string_escape.hpp, строка 65 · function

```
void detail::unescape(StringType & s)
```

AST · строки 65–69

```
67 Вызывает replace_substring(s, StringType{"~1"}, StringType{"/"})
68 Вызывает replace_substring(s, StringType{"~0"}, StringType{"~"})
```

<a id="sym-620168"></a>

## detail::operator <=>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/value_t.hpp, строка 81 · function

```
std::partial_ordering detail::operator <=>(const value_t lhs,const value_t rhs)
```

Границы Ctags · строки 81–104

```
86 Объявляет — static constexpr std::array<std::uint8_t, 9> order = {{ 0 /* null */, 3 /* object */, 4 /* array */, 5 /* string */, 1 /* boolean */, 2 /* integer */, 2 /* unsigned */, 2 /* float */, 6 /* binary */ } };
93 Объявляет — const auto l_index = static_cast<std::size_t>(lhs);
94 Объявляет — const auto r_index = static_cast<std::size_t>(rhs);
95 Ветка препроцессора — #if JSON_HAS_THREE_WAY_COMPARISON
96   Если (l_index < order.size() && r_index < order.size())
98     Возвращает order[l_index] <=> order[r_index]
100   Возвращает std::partial_ordering::unordered
101   Ветка препроцессора — #else
102     Возвращает l_index < order.size() && r_index < order.size() && order[l_index] < order[r_index]
```

<a id="sym-620169"></a>

## detail::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/detail/value_t.hpp, строка 111 · function

```
bool detail::operator <(const value_t lhs,const value_t rhs)
```

Возвращает результат std::is_lt с аргументами lhs <=> rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает std::is_lt(lhs <=> rhs)
```

<a id="sym-620170"></a>

## basic_json::parser

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 128 · function

```
::nlohmann::detail::parser<basic_json,InputAdapterType> basic_json::parser(InputAdapterType adapter,detail::parser_callback_t<basic_json> cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 128–137

```
135 Возвращает ::nlohmann::detail::parser<basic_json, InputAdapterType>(std::move(adapter), std::move(cb), allow_exceptions, ignore_comments)
```

<a id="sym-620171"></a>

## basic_json::get_allocator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 238 · function

```
allocator_type basic_json::get_allocator()
```

Возвращает результат allocator_type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает allocator_type()
```

<a id="sym-620172"></a>

## basic_json::meta

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 246 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::meta()
```

AST с фрагментами · строки 246–307

```
248 Объявляет — basic_json result;
250 Записывает в result["copyright"] значение "(C) 2013-2022 Niels Lohmann"
251 Записывает в result["name"] значение "JSON for Modern C++"
252 Записывает в result["url"] значение "https://github.com/nlohmann/json"
253 Записывает в result["version"]["string"] значение detail::concat(std::to_string(NLOHMANN_JSON_VERSION_MAJOR), '.', std::to_string(NLOHMANN_JSON_VERSION_MINOR), '.', std::to_string(NLOHMANN_JSON_VERSION_PATCH))
257 Записывает в result["version"]["major"] значение NLOHMANN_JSON_VERSION_MAJOR
258 Записывает в result["version"]["minor"] значение NLOHMANN_JSON_VERSION_MINOR
259 Записывает в result["version"]["patch"] значение NLOHMANN_JSON_VERSION_PATCH
261 Ветка препроцессора — #ifdef _WIN32
262   Записывает в result["platform"] значение "win32"
263   Ветка препроцессора — #elif defined __linux__
264     Записывает в result["platform"] значение "linux"
265     Ветка препроцессора — #elif defined __APPLE__
266       Записывает в result["platform"] значение "apple"
267       Ветка препроцессора — #elif defined __unix__
268         Записывает в result["platform"] значение "unix"
269         Ветка препроцессора — #else
270           Записывает в result["platform"] значение "unknown"
273 Ветка препроцессора — #if defined(__ICC) || defined(__INTEL_COMPILER)
274   Записывает в result["compiler"] значение {{"family", "icc"}, {"version", __INTEL_COMPILER}}
275   Ветка препроцессора — #elif defined(__clang__)
276     Записывает в result["compiler"] значение {{"family", "clang"}, {"version", __clang_version__}}
277     Ветка препроцессора — #elif defined(__GNUC__) || defined(__GNUG__)
278       Записывает в result["compiler"] значение {{"family", "gcc"}, {"version", detail::concat( std::to_string(__GNUC__), '.', std::to_string(__GNUC_MINOR__), '.', std::to_string(__GNUC_PATCHLEVEL__)) } }
284       Ветка препроцессора — #elif defined(__HP_cc) || defined(__HP_aCC)
285         Записывает в result["compiler"] значение "hp"
286         Ветка препроцессора — #elif defined(__IBMCPP__)
287           Записывает в result["compiler"] значение {{"family", "ilecpp"}, {"version", __IBMCPP__}}
288           Ветка препроцессора — #elif defined(_MSC_VER)
289             Записывает в result["compiler"] значение {{"family", "msvc"}, {"version", _MSC_VER}}
290             Ветка препроцессора — #elif defined(__PGI)
291               Записывает в result["compiler"] значение {{"family", "pgcpp"}, {"version", __PGI}}
292               Ветка препроцессора — #elif defined(__SUNPRO_CC)
293                 Записывает в result["compiler"] значение {{"family", "sunpro"}, {"version", __SUNPRO_CC}}
294                 Ветка препроцессора — #else
295                   Записывает в result["compiler"] значение {{"family", "unknown"}, {"version", "unknown"}}
299 Ветка препроцессора — #if defined(_MSVC_LANG)
300   Записывает в result["compiler"]["c++"] значение std::to_string(_MSVC_LANG)
301   Ветка препроцессора — #elif defined(__cplusplus)
302     Записывает в result["compiler"]["c++"] значение std::to_string(__cplusplus)
303     Ветка препроцессора — #else
304       Записывает в result["compiler"]["c++"] значение "unknown"
306 Возвращает result
```

<a id="sym-620173"></a>

## basic_json::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 378 · function

```
JSON_HEDLEY_RETURNS_NON_NULL T * basic_json::create(Args &&...args)
```

AST · строки 378–391

```
380 Объявляет — AllocatorType<T> alloc;
381 Операция — using AllocatorTraits = std::allocator_traits<AllocatorType<T>>;
383 Объявляет — auto deleter = [&](T * obj) { AllocatorTraits::deallocate(alloc, obj, 1); };
387 Объявляет — std::unique_ptr<T, decltype(deleter)> obj(AllocatorTraits::allocate(alloc, 1), deleter);
388 Вызывает AllocatorTraits::construct(alloc, obj.get(), std::forward<Args>(args)...)
389 Вызывает JSON_ASSERT(obj != nullptr)
390 Возвращает obj.release()
```

<a id="sym-620174"></a>

## basic_json::create::__anon87690a600102

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 384 · function

```
basic_json::create::__anon87690a600102(T * obj)
```

Лямбда AST · строки 384–386

```
383 Захват лямбды — [&]
385 Вызывает AllocatorTraits::deallocate(alloc, obj, 1)
```

<a id="sym-620175"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 443 · prototype

```
basic_json::json_value::json_value()
```

Явное объявление · строки 443–443

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-620176"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 445 · function

```
basic_json::json_value::json_value(boolean_t v)
```

AST · строки 445–445

```
445 Инициализирует — : boolean(v)
445 Пустое тело функции.
```

<a id="sym-620177"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 447 · function

```
basic_json::json_value::json_value(number_integer_t v)
```

AST · строки 447–447

```
447 Инициализирует — : number_integer(v)
447 Пустое тело функции.
```

<a id="sym-620178"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 449 · function

```
basic_json::json_value::json_value(number_unsigned_t v)
```

AST · строки 449–449

```
449 Инициализирует — : number_unsigned(v)
449 Пустое тело функции.
```

<a id="sym-620179"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 451 · function

```
basic_json::json_value::json_value(number_float_t v)
```

AST · строки 451–451

```
451 Инициализирует — : number_float(v)
451 Пустое тело функции.
```

<a id="sym-620180"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 453 · function

```
basic_json::json_value::json_value(value_t t)
```

AST · строки 453–522

```
455 Выбор ветви — switch (t)
457   Ветка value_t::object
459     Записывает в object значение create<object_t>()
460     Выходит из ближайшего цикла или switch — break;
463   Ветка value_t::array
465     Записывает в array значение create<array_t>()
466     Выходит из ближайшего цикла или switch — break;
469   Ветка value_t::string
471     Записывает в string значение create<string_t>("")
472     Выходит из ближайшего цикла или switch — break;
475   Ветка value_t::binary
477     Записывает в binary значение create<binary_t>()
478     Выходит из ближайшего цикла или switch — break;
481   Ветка value_t::boolean
483     Записывает в boolean значение static_cast<boolean_t>(false)
484     Выходит из ближайшего цикла или switch — break;
487   Ветка value_t::number_integer
489     Записывает в number_integer значение static_cast<number_integer_t>(0)
490     Выходит из ближайшего цикла или switch — break;
493   Ветка value_t::number_unsigned
495     Записывает в number_unsigned значение static_cast<number_unsigned_t>(0)
496     Выходит из ближайшего цикла или switch — break;
499   Ветка value_t::number_float
501     Записывает в number_float значение static_cast<number_float_t>(0.0)
502     Выходит из ближайшего цикла или switch — break;
505   Ветка value_t::null
507     Записывает в object значение nullptr
508     Выходит из ближайшего цикла или switch — break;
511   Ветка value_t::discarded
512   Ветка default
514     Записывает в object значение nullptr
515     Если (JSON_HEDLEY_UNLIKELY(t == value_t::null))
517       Вызывает JSON_THROW(other_error::create(500, "961c151d2e87f2686a955a9be24d316f1362bf21 3.11.2", nullptr))
519     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620181"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 525 · function

```
basic_json::json_value::json_value(const string_t & value)
```

AST · строки 525–525

```
525 Инициализирует — : string(create<string_t>(value))
525 Пустое тело функции.
```

<a id="sym-620182"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 528 · function

```
basic_json::json_value::json_value(string_t && value)
```

AST · строки 528–528

```
528 Инициализирует — : string(create<string_t>(std::move(value)))
528 Пустое тело функции.
```

<a id="sym-620183"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 531 · function

```
basic_json::json_value::json_value(const object_t & value)
```

AST · строки 531–531

```
531 Инициализирует — : object(create<object_t>(value))
531 Пустое тело функции.
```

<a id="sym-620184"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 534 · function

```
basic_json::json_value::json_value(object_t && value)
```

AST · строки 534–534

```
534 Инициализирует — : object(create<object_t>(std::move(value)))
534 Пустое тело функции.
```

<a id="sym-620185"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 537 · function

```
basic_json::json_value::json_value(const array_t & value)
```

AST · строки 537–537

```
537 Инициализирует — : array(create<array_t>(value))
537 Пустое тело функции.
```

<a id="sym-620186"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 540 · function

```
basic_json::json_value::json_value(array_t && value)
```

AST · строки 540–540

```
540 Инициализирует — : array(create<array_t>(std::move(value)))
540 Пустое тело функции.
```

<a id="sym-620187"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 543 · function

```
basic_json::json_value::json_value(const typename binary_t::container_type & value)
```

AST · строки 543–543

```
543 Инициализирует — : binary(create<binary_t>(value))
543 Пустое тело функции.
```

<a id="sym-620188"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 546 · function

```
basic_json::json_value::json_value(typename binary_t::container_type && value)
```

AST · строки 546–546

```
546 Инициализирует — : binary(create<binary_t>(std::move(value)))
546 Пустое тело функции.
```

<a id="sym-620189"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 549 · function

```
basic_json::json_value::json_value(const binary_t & value)
```

AST · строки 549–549

```
549 Инициализирует — : binary(create<binary_t>(value))
549 Пустое тело функции.
```

<a id="sym-620190"></a>

## basic_json::json_value::json_value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 552 · function

```
basic_json::json_value::json_value(binary_t && value)
```

AST · строки 552–552

```
552 Инициализирует — : binary(create<binary_t>(std::move(value)))
552 Пустое тело функции.
```

<a id="sym-620191"></a>

## basic_json::json_value::destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 554 · function

```
void basic_json::json_value::destroy(value_t t)
```

AST · строки 554–650

```
556 Если (t == value_t::array || t == value_t::object)
559   Объявляет — std::vector<basic_json> stack;
562   Если (t == value_t::array)
564     Вызывает stack.reserve(array->size())
565     Вызывает std::move(array->begin(), array->end(), std::back_inserter(stack))
567   Иначе
569     Вызывает stack.reserve(object->size())
570     Перебор — for (auto&& it : *object)
572       Вызывает stack.push_back(std::move(it.second))
576   Цикл с условием — while (!stack.empty())
579     Объявляет — basic_json current_item(std::move(stack.back()));
580     Вызывает stack.pop_back()
584     Если (current_item.is_array())
586       Вызывает std::move(current_item.m_value.array->begin(), current_item.m_value.array->end(), std::back_inserter(stack))
588       Вызывает current_item.m_value.array->clear()
590     Иначе
590       Если (current_item.is_object())
592         Перебор — for (auto&& it : *current_item.m_value.object)
594           Вызывает stack.push_back(std::move(it.second))
597         Вызывает current_item.m_value.object->clear()
605 Выбор ветви — switch (t)
607   Ветка value_t::object
609     Объявляет — AllocatorType<object_t> alloc;
610     Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, object)
611     Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, object, 1)
612     Выходит из ближайшего цикла или switch — break;
615   Ветка value_t::array
617     Объявляет — AllocatorType<array_t> alloc;
618     Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, array)
619     Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, array, 1)
620     Выходит из ближайшего цикла или switch — break;
623   Ветка value_t::string
625     Объявляет — AllocatorType<string_t> alloc;
626     Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, string)
627     Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, string, 1)
628     Выходит из ближайшего цикла или switch — break;
631   Ветка value_t::binary
633     Объявляет — AllocatorType<binary_t> alloc;
634     Вызывает std::allocator_traits<decltype(alloc)>::destroy(alloc, binary)
635     Вызывает std::allocator_traits<decltype(alloc)>::deallocate(alloc, binary, 1)
636     Выходит из ближайшего цикла или switch — break;
639   Ветка value_t::null
640   Ветка value_t::boolean
641   Ветка value_t::number_integer
642   Ветка value_t::number_unsigned
643   Ветка value_t::number_float
644   Ветка value_t::discarded
645   Ветка default
647     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620192"></a>

## basic_json::assert_invariant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 672 · function

```
void basic_json::assert_invariant(bool check_parents=true) const
```

AST с фрагментами · строки 672–691

```
674 Вызывает JSON_ASSERT(m_type != value_t::object || m_value.object != nullptr)
675 Вызывает JSON_ASSERT(m_type != value_t::array || m_value.array != nullptr)
676 Вызывает JSON_ASSERT(m_type != value_t::string || m_value.string != nullptr)
677 Вызывает JSON_ASSERT(m_type != value_t::binary || m_value.binary != nullptr)
679 Ветка препроцессора — #if JSON_DIAGNOSTICS
680   Операция — JSON_TRY { // cppcheck-suppress assertWithSideEffect JSON_ASSERT(!check_parents || !is_structured() || std::all_of(begin(), end(), [this](const basic_json & j) { return j.m_parent == this; })); }
688   Вложенное определение — JSON_CATCH(...) {}
690 Вызывает static_cast<void>(check_parents)
```

<a id="sym-620193"></a>

## basic_json::assert_invariant::__anon87690a600202

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 684 · function

```
basic_json::assert_invariant::__anon87690a600202()
```

Лямбда AST · строки 684–686

```
683 Захват лямбды — [this]
685 Возвращает j.m_parent == this
```

<a id="sym-620194"></a>

## basic_json::set_parents

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 693 · function

```
void basic_json::set_parents()
```

AST · строки 693–728

```
695 Ветка препроцессора — #if JSON_DIAGNOSTICS
696   Выбор ветви — switch (m_type)
698     Ветка value_t::array
700       Перебор — for (auto& element : *m_value.array)
702         Записывает в element.m_parent значение this
704       Выходит из ближайшего цикла или switch — break;
707     Ветка value_t::object
709       Перебор — for (auto& element : *m_value.object)
711         Записывает в element.second.m_parent значение this
713       Выходит из ближайшего цикла или switch — break;
716     Ветка value_t::null
717     Ветка value_t::string
718     Ветка value_t::boolean
719     Ветка value_t::number_integer
720     Ветка value_t::number_unsigned
721     Ветка value_t::number_float
722     Ветка value_t::binary
723     Ветка value_t::discarded
724     Ветка default
725       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-620195"></a>

## basic_json::set_parents

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 730 · function

```
iterator basic_json::set_parents(iterator it,typename iterator::difference_type count_set_parents)
```

AST · строки 730–741

```
732 Ветка препроцессора — #if JSON_DIAGNOSTICS
733   Цикл — for (typename iterator::difference_type i = 0; i < count_set_parents; ++i)
735     Записывает в (it + i)->m_parent значение this
737   Ветка препроцессора — #else
738     Вызывает static_cast<void>(count_set_parents)
740 Возвращает it
```

<a id="sym-620196"></a>

## basic_json::set_parent

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 743 · function

```
reference basic_json::set_parent(reference j,std::size_t old_capacity=static_cast<std::size_t> (-1))
```

AST · строки 743–779

```
745 Ветка препроцессора — #if JSON_DIAGNOSTICS
746   Если (old_capacity != static_cast<std::size_t>(-1))
749     Вызывает JSON_ASSERT(type() == value_t::array)
750     Если (JSON_HEDLEY_UNLIKELY(m_value.array->capacity() != old_capacity))
753       Вызывает set_parents()
754       Возвращает j
760   Ветка препроцессора — #ifdef JSON_HEDLEY_MSVC_VERSION
761     Операция — #pragma warning(push )
762     Операция — #pragma warning(disable : 4127) // ignore warning to replace if with if constexpr
764   Если (detail::is_ordered_map<object_t>::value)
766     Вызывает set_parents()
767     Возвращает j
769   Ветка препроцессора — #ifdef JSON_HEDLEY_MSVC_VERSION
770     Операция — #pragma warning( pop )
773   Записывает в j.m_parent значение this
774   Ветка препроцессора — #else
775     Вызывает static_cast<void>(j)
776     Вызывает static_cast<void>(old_capacity)
778 Возвращает j
```

<a id="sym-620197"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 805 · function

```
basic_json::basic_json(const value_t v)
```

AST · строки 805–809

```
806 Инициализирует — : m_type(v), m_value(v)
808 Вызывает assert_invariant()
```

<a id="sym-620198"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 813 · function

```
basic_json::basic_json(std::nullptr_t=nullptr)
```

AST · строки 813–817

```
814 Инициализирует — : basic_json(value_t::null)
816 Вызывает assert_invariant()
```

<a id="sym-620199"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 825 · function

```
basic_json::basic_json(CompatibleType && val)
```

AST · строки 825–832

```
829 Вызывает JSONSerializer<U>::to_json(*this, std::forward<CompatibleType>(val))
830 Вызывает set_parents()
831 Вызывает assert_invariant()
```

<a id="sym-620200"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 839 · function

```
basic_json::basic_json(const BasicJsonType & val)
```

AST · строки 839–888

```
841 Операция — using other_boolean_t = typename BasicJsonType::boolean_t;
842 Операция — using other_number_float_t = typename BasicJsonType::number_float_t;
843 Операция — using other_number_integer_t = typename BasicJsonType::number_integer_t;
844 Операция — using other_number_unsigned_t = typename BasicJsonType::number_unsigned_t;
845 Операция — using other_string_t = typename BasicJsonType::string_t;
846 Операция — using other_object_t = typename BasicJsonType::object_t;
847 Операция — using other_array_t = typename BasicJsonType::array_t;
848 Операция — using other_binary_t = typename BasicJsonType::binary_t;
850 Выбор ветви — switch (val.type())
852   Ветка value_t::boolean
853     Вызывает JSONSerializer<other_boolean_t>::to_json(*this, val.template get<other_boolean_t>())
854     Выходит из ближайшего цикла или switch — break;
855   Ветка value_t::number_float
856     Вызывает JSONSerializer<other_number_float_t>::to_json(*this, val.template get<other_number_float_t>())
857     Выходит из ближайшего цикла или switch — break;
858   Ветка value_t::number_integer
859     Вызывает JSONSerializer<other_number_integer_t>::to_json(*this, val.template get<other_number_integer_t>())
860     Выходит из ближайшего цикла или switch — break;
861   Ветка value_t::number_unsigned
862     Вызывает JSONSerializer<other_number_unsigned_t>::to_json(*this, val.template get<other_number_unsigned_t>())
863     Выходит из ближайшего цикла или switch — break;
864   Ветка value_t::string
865     Вызывает JSONSerializer<other_string_t>::to_json(*this, val.template get_ref<const other_string_t&>())
866     Выходит из ближайшего цикла или switch — break;
867   Ветка value_t::object
868     Вызывает JSONSerializer<other_object_t>::to_json(*this, val.template get_ref<const other_object_t&>())
869     Выходит из ближайшего цикла или switch — break;
870   Ветка value_t::array
871     Вызывает JSONSerializer<other_array_t>::to_json(*this, val.template get_ref<const other_array_t&>())
872     Выходит из ближайшего цикла или switch — break;
873   Ветка value_t::binary
874     Вызывает JSONSerializer<other_binary_t>::to_json(*this, val.template get_ref<const other_binary_t&>())
875     Выходит из ближайшего цикла или switch — break;
876   Ветка value_t::null
877     Записывает в *this значение nullptr
878     Выходит из ближайшего цикла или switch — break;
879   Ветка value_t::discarded
880     Записывает в m_type значение value_t::discarded
881     Выходит из ближайшего цикла или switch — break;
882   Ветка default
883     Вызывает JSON_ASSERT(false)
885 Вызывает JSON_ASSERT(m_type == val.type())
886 Вызывает set_parents()
887 Вызывает assert_invariant()
```

<a id="sym-620201"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 892 · function

```
basic_json::basic_json(initializer_list_t init,bool type_deduction=true,value_t manual_type=value_t::array)
```

AST · строки 892–943

```
898 Объявляет — bool is_an_object = std::all_of(init.begin(), init.end(), [](const detail::json_ref<basic_json>& element_ref) { return element_ref->is_array() && element_ref->size() == 2 && (*element_ref)[0].is_string(); });
905 Если (!type_deduction)
908   Если (manual_type == value_t::array)
910     Записывает в is_an_object значение false
914   Если (JSON_HEDLEY_UNLIKELY(manual_type == value_t::object && !is_an_object))
916     Вызывает JSON_THROW(type_error::create(301, "cannot create object from initializer list", nullptr))
920 Если (is_an_object)
923   Записывает в m_type значение value_t::object
924   Записывает в m_value значение value_t::object
926   Перебор — for (auto& element_ref : init)
928     Объявляет — auto element = element_ref.moved_or_copied();
929     Вызывает m_value.object->emplace( std::move(*((*element.m_value.array)[0].m_value.string)), std::move((*element.m_value.array)[1]))
934 Иначе
937   Записывает в m_type значение value_t::array
938   Записывает в m_value.array значение create<array_t>(init.begin(), init.end())
941 Вызывает set_parents()
942 Вызывает assert_invariant()
```

<a id="sym-620202"></a>

## basic_json::basic_json::__anon87690a600302

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 900 · function

```
basic_json::basic_json::__anon87690a600302(const detail::json_ref<basic_json>& element_ref)
```

Лямбда AST · строки 900–902

```
899 Захват лямбды — []
901 Возвращает element_ref->is_array() && element_ref->size() == 2 && (*element_ref)[0].is_string()
```

<a id="sym-620203"></a>

## basic_json::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 948 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::binary(const typename binary_t::container_type & init)
```

AST · строки 948–954

```
950 Объявляет — auto res = basic_json();
951 Записывает в res.m_type значение value_t::binary
952 Записывает в res.m_value значение init
953 Возвращает res
```

<a id="sym-620204"></a>

## basic_json::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 959 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::binary(const typename binary_t::container_type & init,typename binary_t::subtype_type subtype)
```

AST · строки 959–965

```
961 Объявляет — auto res = basic_json();
962 Записывает в res.m_type значение value_t::binary
963 Записывает в res.m_value значение binary_t(init, subtype)
964 Возвращает res
```

<a id="sym-620205"></a>

## basic_json::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 970 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::binary(typename binary_t::container_type && init)
```

AST · строки 970–976

```
972 Объявляет — auto res = basic_json();
973 Записывает в res.m_type значение value_t::binary
974 Записывает в res.m_value значение std::move(init)
975 Возвращает res
```

<a id="sym-620206"></a>

## basic_json::binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 981 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::binary(typename binary_t::container_type && init,typename binary_t::subtype_type subtype)
```

AST · строки 981–987

```
983 Объявляет — auto res = basic_json();
984 Записывает в res.m_type значение value_t::binary
985 Записывает в res.m_value значение binary_t(std::move(init), subtype)
986 Возвращает res
```

<a id="sym-620207"></a>

## basic_json::array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 992 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::array(initializer_list_t init={})
```

Возвращает результат basic_json с аргументами init, false, value_t::array. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает basic_json(init, false, value_t::array)
```

<a id="sym-620208"></a>

## basic_json::object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1000 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::object(initializer_list_t init={})
```

Возвращает результат basic_json с аргументами init, false, value_t::object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1000–1003

```
1002 Возвращает basic_json(init, false, value_t::object)
```

<a id="sym-620209"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1007 · function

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

<a id="sym-620210"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1020 · function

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

<a id="sym-620211"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1130 · function

```
basic_json::basic_json(const JsonRef & ref)
```

AST · строки 1130–1130

```
1130 Инициализирует — : basic_json(ref.moved_or_copied())
1130 Пустое тело функции.
```

<a id="sym-620212"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1134 · function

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

<a id="sym-620213"></a>

## basic_json::basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1202 · function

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

<a id="sym-620214"></a>

## basic_json::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1219 · function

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

<a id="sym-620215"></a>

## basic_json::~basic_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1240 · function

```
basic_json::~basic_json()
```

AST · строки 1240–1244

```
1242 Вызывает assert_invariant(false)
1243 Вызывает m_value.destroy(m_type)
```

<a id="sym-620216"></a>

## basic_json::dump

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1259 · function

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

<a id="sym-620217"></a>

## basic_json::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1281 · function

```
value_t basic_json::type() const
```

AST · строки 1281–1284

```
1283 Возвращает m_type
```

<a id="sym-620218"></a>

## basic_json::is_primitive

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1288 · function

```
bool basic_json::is_primitive() const
```

AST · строки 1288–1291

```
1290 Возвращает is_null() || is_string() || is_boolean() || is_number() || is_binary()
```

<a id="sym-620219"></a>

## basic_json::is_structured

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1295 · function

```
bool basic_json::is_structured() const
```

AST · строки 1295–1298

```
1297 Возвращает is_array() || is_object()
```

<a id="sym-620220"></a>

## basic_json::is_null

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1302 · function

```
bool basic_json::is_null() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::null.

AST · строки 1302–1305

```
1304 Возвращает m_type == value_t::null
```

<a id="sym-620221"></a>

## basic_json::is_boolean

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1309 · function

```
bool basic_json::is_boolean() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::boolean.

AST · строки 1309–1312

```
1311 Возвращает m_type == value_t::boolean
```

<a id="sym-620222"></a>

## basic_json::is_number

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1316 · function

```
bool basic_json::is_number() const
```

AST · строки 1316–1319

```
1318 Возвращает is_number_integer() || is_number_float()
```

<a id="sym-620223"></a>

## basic_json::is_number_integer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1323 · function

```
bool basic_json::is_number_integer() const
```

AST · строки 1323–1326

```
1325 Возвращает m_type == value_t::number_integer || m_type == value_t::number_unsigned
```

<a id="sym-620224"></a>

## basic_json::is_number_unsigned

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1330 · function

```
bool basic_json::is_number_unsigned() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::number_unsigned.

AST · строки 1330–1333

```
1332 Возвращает m_type == value_t::number_unsigned
```

<a id="sym-620225"></a>

## basic_json::is_number_float

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1337 · function

```
bool basic_json::is_number_float() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::number_float.

AST · строки 1337–1340

```
1339 Возвращает m_type == value_t::number_float
```

<a id="sym-620226"></a>

## basic_json::is_object

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1344 · function

```
bool basic_json::is_object() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::object.

AST · строки 1344–1347

```
1346 Возвращает m_type == value_t::object
```

<a id="sym-620227"></a>

## basic_json::is_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1351 · function

```
bool basic_json::is_array() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::array.

AST · строки 1351–1354

```
1353 Возвращает m_type == value_t::array
```

<a id="sym-620228"></a>

## basic_json::is_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1358 · function

```
bool basic_json::is_string() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::string.

AST · строки 1358–1361

```
1360 Возвращает m_type == value_t::string
```

<a id="sym-620229"></a>

## basic_json::is_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1365 · function

```
bool basic_json::is_binary() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::binary.

AST · строки 1365–1368

```
1367 Возвращает m_type == value_t::binary
```

<a id="sym-620230"></a>

## basic_json::is_discarded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1372 · function

```
bool basic_json::is_discarded() const
```

Результат определяет оператор == для левого операнда m_type и правого операнда value_t::discarded.

AST · строки 1372–1375

```
1374 Возвращает m_type == value_t::discarded
```

<a id="sym-620231"></a>

## basic_json::operator value_t

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1379 · function

```
basic_json::operator value_t() const
```

Границы Ctags · строки 1379–1382

```
1381 Возвращает m_type
```

<a id="sym-620232"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1392 · function

```
boolean_t basic_json::get_impl(boolean_t *) const
```

AST · строки 1392–1400

```
1394 Если (JSON_HEDLEY_LIKELY(is_boolean()))
1396   Возвращает m_value.boolean
1399 Вызывает JSON_THROW(type_error::create(302, detail::concat("type must be boolean, but is ", type_name()), this))
```

<a id="sym-620233"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1403 · function

```
object_t * basic_json::get_impl_ptr(object_t *)
```

AST · строки 1403–1406

```
1405 Возвращает is_object() ? m_value.object : nullptr
```

<a id="sym-620234"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1409 · function

```
const object_t * basic_json::get_impl_ptr(const object_t *) const
```

AST · строки 1409–1412

```
1411 Возвращает is_object() ? m_value.object : nullptr
```

<a id="sym-620235"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1415 · function

```
array_t * basic_json::get_impl_ptr(array_t *)
```

AST · строки 1415–1418

```
1417 Возвращает is_array() ? m_value.array : nullptr
```

<a id="sym-620236"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1421 · function

```
const array_t * basic_json::get_impl_ptr(const array_t *) const
```

AST · строки 1421–1424

```
1423 Возвращает is_array() ? m_value.array : nullptr
```

<a id="sym-620237"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1427 · function

```
string_t * basic_json::get_impl_ptr(string_t *)
```

AST · строки 1427–1430

```
1429 Возвращает is_string() ? m_value.string : nullptr
```

<a id="sym-620238"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1433 · function

```
const string_t * basic_json::get_impl_ptr(const string_t *) const
```

AST · строки 1433–1436

```
1435 Возвращает is_string() ? m_value.string : nullptr
```

<a id="sym-620239"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1439 · function

```
boolean_t * basic_json::get_impl_ptr(boolean_t *)
```

AST · строки 1439–1442

```
1441 Возвращает is_boolean() ? &m_value.boolean : nullptr
```

<a id="sym-620240"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1445 · function

```
const boolean_t * basic_json::get_impl_ptr(const boolean_t *) const
```

AST · строки 1445–1448

```
1447 Возвращает is_boolean() ? &m_value.boolean : nullptr
```

<a id="sym-620241"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1451 · function

```
number_integer_t * basic_json::get_impl_ptr(number_integer_t *)
```

AST · строки 1451–1454

```
1453 Возвращает is_number_integer() ? &m_value.number_integer : nullptr
```

<a id="sym-620242"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1457 · function

```
const number_integer_t * basic_json::get_impl_ptr(const number_integer_t *) const
```

AST · строки 1457–1460

```
1459 Возвращает is_number_integer() ? &m_value.number_integer : nullptr
```

<a id="sym-620243"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1463 · function

```
number_unsigned_t * basic_json::get_impl_ptr(number_unsigned_t *)
```

AST · строки 1463–1466

```
1465 Возвращает is_number_unsigned() ? &m_value.number_unsigned : nullptr
```

<a id="sym-620244"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1469 · function

```
const number_unsigned_t * basic_json::get_impl_ptr(const number_unsigned_t *) const
```

AST · строки 1469–1472

```
1471 Возвращает is_number_unsigned() ? &m_value.number_unsigned : nullptr
```

<a id="sym-620245"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1475 · function

```
number_float_t * basic_json::get_impl_ptr(number_float_t *)
```

AST · строки 1475–1478

```
1477 Возвращает is_number_float() ? &m_value.number_float : nullptr
```

<a id="sym-620246"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1481 · function

```
const number_float_t * basic_json::get_impl_ptr(const number_float_t *) const
```

AST · строки 1481–1484

```
1483 Возвращает is_number_float() ? &m_value.number_float : nullptr
```

<a id="sym-620247"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1487 · function

```
binary_t * basic_json::get_impl_ptr(binary_t *)
```

AST · строки 1487–1490

```
1489 Возвращает is_binary() ? m_value.binary : nullptr
```

<a id="sym-620248"></a>

## basic_json::get_impl_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1493 · function

```
const binary_t * basic_json::get_impl_ptr(const binary_t *) const
```

AST · строки 1493–1496

```
1495 Возвращает is_binary() ? m_value.binary : nullptr
```

<a id="sym-620249"></a>

## basic_json::get_ref_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1510 · function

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

<a id="sym-620250"></a>

## basic_json::get_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1532 · function

```
auto basic_json::get_ptr()
```

AST · строки 1532–1536

```
1535 Возвращает get_impl_ptr(static_cast<PointerType>(nullptr))
```

<a id="sym-620251"></a>

## basic_json::get_ptr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1543 · function

```
auto basic_json::get_ptr() const
```

AST · строки 1543–1547

```
1546 Возвращает get_impl_ptr(static_cast<PointerType>(nullptr))
```

<a id="sym-620252"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1593 · function

```
ValueType basic_json::get_impl(detail::priority_tag<0>) const
```

AST · строки 1593–1599

```
1596 Объявляет — auto ret = ValueType();
1597 Вызывает JSONSerializer<ValueType>::from_json(*this, ret)
1598 Возвращает ret
```

<a id="sym-620253"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1635 · function

```
ValueType basic_json::get_impl(detail::priority_tag<1>) const
```

AST · строки 1635–1639

```
1638 Возвращает JSONSerializer<ValueType>::from_json(*this)
```

<a id="sym-620254"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1660 · function

```
BasicJsonType basic_json::get_impl(detail::priority_tag<2>) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 1660–1663

```
1662 Возвращает *this
```

<a id="sym-620255"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1683 · function

```
basic_json basic_json::get_impl(detail::priority_tag<3>) const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 1683–1686

```
1685 Возвращает *this
```

<a id="sym-620256"></a>

## basic_json::get_impl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1696 · function

```
auto basic_json::get_impl(detail::priority_tag<4>) const
```

AST · строки 1696–1701

```
1700 Возвращает get_ptr<PointerType>()
```

<a id="sym-620257"></a>

## basic_json::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1731 · function

```
auto basic_json::get() const
```

AST · строки 1731–1741

```
1738 Операция — static_assert(!std::is_reference<ValueTypeCV>::value, "get() cannot be used with reference types, you might want to use get_ref()");
1740 Возвращает get_impl<ValueType>(detail::priority_tag<4> {})
```

<a id="sym-620258"></a>

## basic_json::get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1772 · function

```
auto basic_json::get()
```

AST · строки 1772–1776

```
1775 Возвращает get_ptr<PointerType>()
```

<a id="sym-620259"></a>

## basic_json::get_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1785 · function

```
ValueType & basic_json::get_to(ValueType & v) const
```

Границы Ctags · строки 1785–1790

```
1788 Вызывает JSONSerializer<ValueType>::from_json(*this, v)
1789 Возвращает v
```

<a id="sym-620260"></a>

## basic_json::get_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1798 · function

```
ValueType & basic_json::get_to(ValueType & v) const
```

Границы Ctags · строки 1798–1802

```
1800 Записывает в v значение *this
1801 Возвращает v
```

<a id="sym-620261"></a>

## basic_json::get_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1809 · function

```
Array basic_json::get_to(T (& v)[N]) const
```

AST · строки 1809–1815

```
1813 Вызывает JSONSerializer<Array>::from_json(*this, v)
1814 Возвращает v
```

<a id="sym-620262"></a>

## basic_json::get_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1821 · function

```
ReferenceType basic_json::get_ref()
```

AST · строки 1821–1825

```
1824 Возвращает get_ref_impl<ReferenceType>(*this)
```

<a id="sym-620263"></a>

## basic_json::get_ref

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1832 · function

```
ReferenceType basic_json::get_ref() const
```

AST · строки 1832–1836

```
1835 Возвращает get_ref_impl<ReferenceType>(*this)
```

<a id="sym-620264"></a>

## basic_json::operator ValueType

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1883 · function

```
JSON_EXPLICIT basic_json::operator ValueType() const
```

Границы Ctags · строки 1883–1887

```
1886 Возвращает get<ValueType>()
```

<a id="sym-620265"></a>

## basic_json::get_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1891 · function

```
binary_t & basic_json::get_binary()
```

Границы Ctags · строки 1891–1899

```
1893 Если (!is_binary())
1895   Вызывает JSON_THROW(type_error::create(302, detail::concat("type must be binary, but is ", type_name()), this))
1898 Возвращает *get_ptr<binary_t*>()
```

<a id="sym-620266"></a>

## basic_json::get_binary

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1903 · function

```
const binary_t & basic_json::get_binary() const
```

Границы Ctags · строки 1903–1911

```
1905 Если (!is_binary())
1907   Вызывает JSON_THROW(type_error::create(302, detail::concat("type must be binary, but is ", type_name()), this))
1910 Возвращает *get_ptr<const binary_t*>()
```

<a id="sym-620267"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1926 · function

```
reference basic_json::at(size_type idx)
```

AST с фрагментами · строки 1926–1945

```
1929 Если (JSON_HEDLEY_LIKELY(is_array()))
1931   Операция — JSON_TRY { return set_parent(m_value.array->at(idx))
1935 Вложенное определение — JSON_CATCH (std::out_of_range&)
```

<a id="sym-620268"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1949 · function

```
const_reference basic_json::at(size_type idx) const
```

AST с фрагментами · строки 1949–1968

```
1952 Если (JSON_HEDLEY_LIKELY(is_array()))
1954   Операция — JSON_TRY { return m_value.array->at(idx)
1958 Вложенное определение — JSON_CATCH (std::out_of_range&)
```

<a id="sym-620269"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1972 · function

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

<a id="sym-620270"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 1992 · function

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

<a id="sym-620271"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2010 · function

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

<a id="sym-620272"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2030 · function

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

<a id="sym-620273"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2048 · function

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

<a id="sym-620274"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2094 · function

```
const_reference basic_json::operator [](size_type idx) const
```

AST с фрагментами · строки 2094–2103

```
2097 Если (JSON_HEDLEY_LIKELY(is_array()))
2099   Возвращает m_value.array->operator[](idx)
2102 Вызывает JSON_THROW(type_error::create(305, detail::concat("cannot use operator[] with a numeric argument with ", type_name()), this))
```

<a id="sym-620275"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2107 · function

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

<a id="sym-620276"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2129 · function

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

<a id="sym-620277"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2145 · function

```
reference basic_json::operator [](T * key)
```

AST с фрагментами · строки 2145–2148

```
2147 Возвращает operator[](typename object_t::key_type(key))
```

<a id="sym-620278"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2151 · function

```
const_reference basic_json::operator [](T * key) const
```

AST с фрагментами · строки 2151–2154

```
2153 Возвращает operator[](typename object_t::key_type(key))
```

<a id="sym-620279"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2160 · function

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

<a id="sym-620280"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2184 · function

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

<a id="sym-620281"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2214 · function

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

<a id="sym-620282"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2239 · function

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

<a id="sym-620283"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2265 · function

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

<a id="sym-620284"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2292 · function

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

<a id="sym-620285"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2315 · function

```
ValueType basic_json::value(const json_pointer & ptr,const ValueType & default_value) const
```

AST с фрагментами · строки 2315–2332

```
2318 Если (JSON_HEDLEY_LIKELY(is_object()))
2321   Операция — JSON_TRY { return ptr.get_checked(this).template get<ValueType>()
2325 Вложенное определение — JSON_INTERNAL_CATCH (out_of_range&)
```

<a id="sym-620286"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2340 · function

```
ReturnType basic_json::value(const json_pointer & ptr,ValueType && default_value) const
```

AST с фрагментами · строки 2340–2357

```
2343 Если (JSON_HEDLEY_LIKELY(is_object()))
2346   Операция — JSON_TRY { return ptr.get_checked(this).template get<ReturnType>()
2350 Вложенное определение — JSON_INTERNAL_CATCH (out_of_range&)
```

<a id="sym-620287"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2364 · function

```
basic_json::value(const::nlohmann::json_pointer<BasicJsonType> & ptr,const ValueType & default_value) const
```

AST · строки 2364–2367

```
2366 Возвращает value(ptr.convert(), default_value)
```

<a id="sym-620288"></a>

## basic_json::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2375 · function

```
basic_json::value(const::nlohmann::json_pointer<BasicJsonType> & ptr,ValueType && default_value) const
```

AST · строки 2375–2378

```
2377 Возвращает value(ptr.convert(), std::forward<ValueType>(default_value))
```

<a id="sym-620289"></a>

## basic_json::front

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2382 · function

```
reference basic_json::front()
```

AST · строки 2382–2385

```
2384 Возвращает *begin()
```

<a id="sym-620290"></a>

## basic_json::front

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2389 · function

```
const_reference basic_json::front() const
```

AST · строки 2389–2392

```
2391 Возвращает *cbegin()
```

<a id="sym-620291"></a>

## basic_json::back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2396 · function

```
reference basic_json::back()
```

AST · строки 2396–2401

```
2398 Объявляет — auto tmp = end();
2399 Операция — --tmp
2400 Возвращает *tmp
```

<a id="sym-620292"></a>

## basic_json::back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2405 · function

```
const_reference basic_json::back() const
```

AST · строки 2405–2410

```
2407 Объявляет — auto tmp = cend();
2408 Операция — --tmp
2409 Возвращает *tmp
```

<a id="sym-620293"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2417 · function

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

<a id="sym-620294"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2487 · function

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

<a id="sym-620295"></a>

## basic_json::erase_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2558 · function

```
size_type basic_json::erase_internal(KeyType && key)
```

AST · строки 2558–2567

```
2561 Если (JSON_HEDLEY_UNLIKELY(!is_object()))
2563   Вызывает JSON_THROW(type_error::create(307, detail::concat("cannot use erase() with ", type_name()), this))
2566 Возвращает m_value.object->erase(std::forward<KeyType>(key))
```

<a id="sym-620296"></a>

## basic_json::erase_internal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2571 · function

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

<a id="sym-620297"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2592 · function

```
size_type basic_json::erase(const typename object_t::key_type & key)
```

Возвращает результат erase_internal с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2592–2597

```
2596 Возвращает erase_internal(key)
```

<a id="sym-620298"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2603 · function

```
size_type basic_json::erase(KeyType && key)
```

AST · строки 2603–2606

```
2605 Возвращает erase_internal(std::forward<KeyType>(key))
```

<a id="sym-620299"></a>

## basic_json::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2610 · function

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

<a id="sym-620300"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2640 · function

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

<a id="sym-620301"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2654 · function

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

<a id="sym-620302"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2670 · function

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

<a id="sym-620303"></a>

## basic_json::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2686 · function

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

<a id="sym-620304"></a>

## basic_json::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2700 · function

```
size_type basic_json::count(const typename object_t::key_type & key) const
```

AST · строки 2700–2704

```
2703 Возвращает is_object() ? m_value.object->count(key) : 0
```

<a id="sym-620305"></a>

## basic_json::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2710 · function

```
size_type basic_json::count(KeyType && key) const
```

AST · строки 2710–2714

```
2713 Возвращает is_object() ? m_value.object->count(std::forward<KeyType>(key)) : 0
```

<a id="sym-620306"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2718 · function

```
bool basic_json::contains(const typename object_t::key_type & key) const
```

AST · строки 2718–2721

```
2720 Возвращает is_object() && m_value.object->find(key) != m_value.object->end()
```

<a id="sym-620307"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2727 · function

```
bool basic_json::contains(KeyType && key) const
```

AST · строки 2727–2730

```
2729 Возвращает is_object() && m_value.object->find(std::forward<KeyType>(key)) != m_value.object->end()
```

<a id="sym-620308"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2734 · function

```
bool basic_json::contains(const json_pointer & ptr) const
```

Возвращает результат ptr.contains с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2734–2737

```
2736 Возвращает ptr.contains(this)
```

<a id="sym-620309"></a>

## basic_json::contains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2741 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,basic_json::json_pointer or nlohmann::json_pointer<basic_json::string_t>)bool basic_json::contains(const typename::nlohmann::json_pointer<BasicJsonType> & ptr) const
```

Возвращает результат ptr.contains с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2741–2744

```
2743 Возвращает ptr.contains(this)
```

<a id="sym-620310"></a>

## basic_json::begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2758 · function

```
iterator basic_json::begin()
```

AST · строки 2758–2763

```
2760 Объявляет — iterator result(this);
2761 Вызывает result.set_begin()
2762 Возвращает result
```

<a id="sym-620311"></a>

## basic_json::begin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2767 · function

```
const_iterator basic_json::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2767–2770

```
2769 Возвращает cbegin()
```

<a id="sym-620312"></a>

## basic_json::cbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2774 · function

```
const_iterator basic_json::cbegin() const
```

AST · строки 2774–2779

```
2776 Объявляет — const_iterator result(this);
2777 Вызывает result.set_begin()
2778 Возвращает result
```

<a id="sym-620313"></a>

## basic_json::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2783 · function

```
iterator basic_json::end()
```

AST · строки 2783–2788

```
2785 Объявляет — iterator result(this);
2786 Вызывает result.set_end()
2787 Возвращает result
```

<a id="sym-620314"></a>

## basic_json::end

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2792 · function

```
const_iterator basic_json::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2792–2795

```
2794 Возвращает cend()
```

<a id="sym-620315"></a>

## basic_json::cend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2799 · function

```
const_iterator basic_json::cend() const
```

AST · строки 2799–2804

```
2801 Объявляет — const_iterator result(this);
2802 Вызывает result.set_end()
2803 Возвращает result
```

<a id="sym-620316"></a>

## basic_json::rbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2808 · function

```
reverse_iterator basic_json::rbegin()
```

AST · строки 2808–2811

```
2810 Возвращает reverse_iterator(end())
```

<a id="sym-620317"></a>

## basic_json::rbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2815 · function

```
const_reverse_iterator basic_json::rbegin() const
```

Возвращает результат crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2815–2818

```
2817 Возвращает crbegin()
```

<a id="sym-620318"></a>

## basic_json::rend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2822 · function

```
reverse_iterator basic_json::rend()
```

AST · строки 2822–2825

```
2824 Возвращает reverse_iterator(begin())
```

<a id="sym-620319"></a>

## basic_json::rend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2829 · function

```
const_reverse_iterator basic_json::rend() const
```

Возвращает результат crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2829–2832

```
2831 Возвращает crend()
```

<a id="sym-620320"></a>

## basic_json::crbegin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2836 · function

```
const_reverse_iterator basic_json::crbegin() const
```

AST · строки 2836–2839

```
2838 Возвращает const_reverse_iterator(cend())
```

<a id="sym-620321"></a>

## basic_json::crend

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2843 · function

```
const_reverse_iterator basic_json::crend() const
```

AST · строки 2843–2846

```
2845 Возвращает const_reverse_iterator(cbegin())
```

<a id="sym-620322"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2854 · function

```
basic_json::items()
```

Возвращает результат ref.items без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2854–2858

```
2857 Возвращает ref.items()
```

<a id="sym-620323"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2865 · function

```
basic_json::items()
```

Возвращает результат ref.items без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2865–2869

```
2868 Возвращает ref.items()
```

<a id="sym-620324"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2873 · function

```
iteration_proxy<iterator> basic_json::items()
```

AST · строки 2873–2876

```
2875 Возвращает iteration_proxy<iterator>(*this)
```

<a id="sym-620325"></a>

## basic_json::items

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2880 · function

```
iteration_proxy<const_iterator> basic_json::items() const
```

AST · строки 2880–2883

```
2882 Возвращает iteration_proxy<const_iterator>(*this)
```

<a id="sym-620326"></a>

## basic_json::empty

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2897 · function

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

<a id="sym-620327"></a>

## basic_json::size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2936 · function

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

<a id="sym-620328"></a>

## basic_json::max_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 2975 · function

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

<a id="sym-620329"></a>

## basic_json::clear

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3019 · function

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

<a id="sym-620330"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3080 · function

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

<a id="sym-620331"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3105 · function

```
reference basic_json::operator +=(basic_json && val)
```

AST · строки 3105–3109

```
3107 Вызывает push_back(std::move(val))
3108 Возвращает *this
```

<a id="sym-620332"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3113 · function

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

<a id="sym-620333"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3137 · function

```
reference basic_json::operator +=(const basic_json & val)
```

AST · строки 3137–3141

```
3139 Вызывает push_back(val)
3140 Возвращает *this
```

<a id="sym-620334"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3145 · function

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

<a id="sym-620335"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3168 · function

```
reference basic_json::operator +=(const typename object_t::value_type & val)
```

AST · строки 3168–3172

```
3170 Вызывает push_back(val)
3171 Возвращает *this
```

<a id="sym-620336"></a>

## basic_json::push_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3176 · function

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

<a id="sym-620337"></a>

## basic_json::operator +=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3192 · function

```
reference basic_json::operator +=(initializer_list_t init)
```

AST · строки 3192–3196

```
3194 Вызывает push_back(init)
3195 Возвращает *this
```

<a id="sym-620338"></a>

## basic_json::emplace_back

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3201 · function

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

<a id="sym-620339"></a>

## basic_json::emplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3226 · function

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

<a id="sym-620340"></a>

## basic_json::insert_iterator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3258 · function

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

<a id="sym-620341"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3277 · function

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

<a id="sym-620342"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3297 · function

```
iterator basic_json::insert(const_iterator pos,basic_json && val)
```

Возвращает результат insert с аргументами pos, val. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3297–3300

```
3299 Возвращает insert(pos, val)
```

<a id="sym-620343"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3304 · function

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

<a id="sym-620344"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3324 · function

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

<a id="sym-620345"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3355 · function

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

<a id="sym-620346"></a>

## basic_json::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3375 · function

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

<a id="sym-620347"></a>

## basic_json::update

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3400 · function

```
void basic_json::update(const_reference j,bool merge_objects=false)
```

AST · строки 3400–3403

```
3402 Вызывает update(j.begin(), j.end(), merge_objects)
```

<a id="sym-620348"></a>

## basic_json::update

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3407 · function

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

<a id="sym-620349"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3454 · function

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

<a id="sym-620350"></a>

## swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3471 · function

```
void swap(reference left,reference right)
```

Передаёт управление left.swap с аргументами right. Сам вызов записан как отдельная инструкция.

AST · строки 3471–3479

```
3478 Вызывает left.swap(right)
```

<a id="sym-620351"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3483 · function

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

<a id="sym-620352"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3499 · function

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

<a id="sym-620353"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3515 · function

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

<a id="sym-620354"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3531 · function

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

<a id="sym-620355"></a>

## basic_json::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3547 · function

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

<a id="sym-620356"></a>

## basic_json::compares_unordered

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3665 · function

```
bool basic_json::compares_unordered(const_reference rhs,bool inverse=false) const
```

Возвращает результат compares_unordered с аргументами *this, rhs, inverse. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3665–3668

```
3667 Возвращает compares_unordered(*this, rhs, inverse)
```

<a id="sym-620357"></a>

## basic_json::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3674 · function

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

<a id="sym-620358"></a>

## basic_json::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3691 · function

```
requires std::is_scalar_v<ScalarType> bool basic_json::operator ==(ScalarType rhs) const
```

AST · строки 3691–3694

```
3693 Возвращает *this == basic_json(rhs)
```

<a id="sym-620359"></a>

## basic_json::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3698 · function

```
bool basic_json::operator !=(const_reference rhs) const
```

AST · строки 3698–3705

```
3700 Если (compares_unordered(rhs, true))
3702   Возвращает false
3704 Возвращает !operator==(rhs)
```

<a id="sym-620360"></a>

## basic_json::operator <=>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3709 · function

```
std::partial_ordering basic_json::operator <=>(const_reference rhs) const
```

AST с фрагментами · строки 3709–3718

```
3711 Объявляет — const_reference lhs = *this;
3714 Фрагмент с неоднозначным синтаксисом — JSON_IMPLEMENT_OPERATOR(<=>, // *NOPAD* std::partial_ordering::equivalent, std::partial_ordering::unordered, lhs_type <=> rhs_type)
```

<a id="sym-620361"></a>

## basic_json::operator <=>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3724 · function

```
requires std::is_scalar_v<ScalarType> std::partial_ordering basic_json::operator <=>(ScalarType rhs) const
```

AST · строки 3724–3727

```
3726 Возвращает *this <=> basic_json(rhs)
```

<a id="sym-620362"></a>

## basic_json::operator <=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3736 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,undef JSON_USE_LEGACY_DISCARDED_VALUE_COMPARISON)bool basic_json::operator <=(const_reference rhs) const
```

AST · строки 3736–3743

```
3738 Если (compares_unordered(rhs, true))
3740   Возвращает false
3742 Возвращает !(rhs < *this)
```

<a id="sym-620363"></a>

## basic_json::operator <=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3749 · function

```
requires std::is_scalar_v<ScalarType> bool basic_json::operator <=(ScalarType rhs) const
```

AST · строки 3749–3752

```
3751 Возвращает *this <= basic_json(rhs)
```

<a id="sym-620364"></a>

## basic_json::operator >=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3757 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.11.0,undef JSON_USE_LEGACY_DISCARDED_VALUE_COMPARISON)bool basic_json::operator >=(const_reference rhs) const
```

AST · строки 3757–3764

```
3759 Если (compares_unordered(rhs, true))
3761   Возвращает false
3763 Возвращает !(*this < rhs)
```

<a id="sym-620365"></a>

## basic_json::operator >=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3770 · function

```
requires std::is_scalar_v<ScalarType> bool basic_json::operator >=(ScalarType rhs) const
```

AST · строки 3770–3773

```
3772 Возвращает *this >= basic_json(rhs)
```

<a id="sym-620366"></a>

## operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3967 · function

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

<a id="sym-620367"></a>

## operator >>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 3989 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.0.0,operator<<(std::ostream &,const basic_json &))std::ostream & operator >>(const basic_json & j,std::ostream & o)
```

Границы Ctags · строки 3989–3992

```
3991 Возвращает o << j
```

<a id="sym-620368"></a>

## basic_json::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4008 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::parse(InputType && i,const parser_callback_t cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 4008–4016

```
4013 Объявляет — basic_json result;
4014 Вызывает parser(detail::input_adapter(std::forward<InputType>(i)), cb, allow_exceptions, ignore_comments).parse(true, result)
4015 Возвращает result
```

<a id="sym-620369"></a>

## basic_json::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4022 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT basic_json basic_json::parse(IteratorType first,IteratorType last,const parser_callback_t cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 4022–4031

```
4028 Объявляет — basic_json result;
4029 Вызывает parser(detail::input_adapter(std::move(first), std::move(last)), cb, allow_exceptions, ignore_comments).parse(true, result)
4030 Возвращает result
```

<a id="sym-620370"></a>

## basic_json::parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4035 · function

```
basic_json::parse(detail::span_input_adapter && i,const parser_callback_t cb=nullptr,const bool allow_exceptions=true,const bool ignore_comments=false)
```

AST · строки 4035–4043

```
4040 Объявляет — basic_json result;
4041 Вызывает parser(i.get(), cb, allow_exceptions, ignore_comments).parse(true, result)
4042 Возвращает result
```

<a id="sym-620371"></a>

## basic_json::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4048 · function

```
bool basic_json::accept(InputType && i,const bool ignore_comments=false)
```

AST · строки 4048–4052

```
4051 Возвращает parser(detail::input_adapter(std::forward<InputType>(i)), nullptr, false, ignore_comments).accept(true)
```

<a id="sym-620372"></a>

## basic_json::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4057 · function

```
bool basic_json::accept(IteratorType first,IteratorType last,const bool ignore_comments=false)
```

AST · строки 4057–4061

```
4060 Возвращает parser(detail::input_adapter(std::move(first), std::move(last)), nullptr, false, ignore_comments).accept(true)
```

<a id="sym-620373"></a>

## basic_json::accept

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4065 · function

```
JSON_HEDLEY_WARN_UNUSED_RESULT JSON_HEDLEY_DEPRECATED_FOR (3.8.0,accept (ptr,ptr+len))bool basic_json::accept(detail::span_input_adapter && i,const bool ignore_comments=false)
```

AST · строки 4065–4069

```
4068 Возвращает parser(i.get(), nullptr, false, ignore_comments).accept(true)
```

<a id="sym-620374"></a>

## basic_json::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4075 · function

```
JSON_HEDLEY_NON_NULL (2)bool basic_json::sax_parse(InputType && i,SAX * sax,input_format_t format=input_format_t::json,const bool strict=true,const bool ignore_comments=false)
```

AST · строки 4075–4084

```
4080 Объявляет — auto ia = detail::input_adapter(std::forward<InputType>(i));
4081 Возвращает format == input_format_t::json ? parser(std::move(ia), nullptr, true, ignore_comments).sax_parse(sax, strict) : detail::binary_reader<basic_json, decltype(ia), SAX>(std::move(ia), format).sax_parse(format, sax, strict)
```

<a id="sym-620375"></a>

## basic_json::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4090 · function

```
JSON_HEDLEY_NON_NULL (3)bool basic_json::sax_parse(IteratorType first,IteratorType last,SAX * sax,input_format_t format=input_format_t::json,const bool strict=true,const bool ignore_comments=false)
```

AST · строки 4090–4099

```
4095 Объявляет — auto ia = detail::input_adapter(std::move(first), std::move(last));
4096 Возвращает format == input_format_t::json ? parser(std::move(ia), nullptr, true, ignore_comments).sax_parse(sax, strict) : detail::binary_reader<basic_json, decltype(ia), SAX>(std::move(ia), format).sax_parse(format, sax, strict)
```

<a id="sym-620376"></a>

## basic_json::sax_parse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4109 · function

```
basic_json::sax_parse(detail::span_input_adapter && i,SAX * sax,input_format_t format=input_format_t::json,const bool strict=true,const bool ignore_comments=false)
```

AST · строки 4109–4120

```
4114 Объявляет — auto ia = i.get();
4115 Возвращает format == input_format_t::json // NOLINTNEXTLINE(hicpp-move-const-arg,performance-move-const-arg) ? parser(std::move(ia), nullptr, true, ignore_comments).sax_parse(sax, strict) // NOLINTNEXTLINE(hicpp-move-const-arg,performance-move-const-arg) : detail::binary_reader<basic_json, decltype(ia), SAX>(std::move(ia), format).sax_parse(format, sax, strict)
```

<a id="sym-620377"></a>

## operator <<

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4129 · function

```
JSON_HEDLEY_DEPRECATED_FOR (3.0.0,operator>> (std::istream &,basic_json &))std::istream & operator <<(basic_json & j,std::istream & i)
```

Границы Ctags · строки 4129–4132

```
4131 Возвращает operator>>(i, j)
```

<a id="sym-620378"></a>

## operator >>

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4136 · function

```
std::istream & operator >>(std::istream & i,basic_json & j)
```

Границы Ctags · строки 4136–4140

```
4138 Вызывает parser(detail::input_adapter(i)).parse(false, j)
4139 Возвращает i
```

<a id="sym-620379"></a>

## basic_json::type_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4151 · function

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

<a id="sym-620380"></a>

## basic_json::to_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4204 · function

```
std::vector<std::uint8_t> basic_json::to_cbor(const basic_json & j)
```

AST · строки 4204–4209

```
4206 Объявляет — std::vector<std::uint8_t> result;
4207 Вызывает to_cbor(j, result)
4208 Возвращает result
```

<a id="sym-620381"></a>

## basic_json::to_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4213 · function

```
void basic_json::to_cbor(const basic_json & j,detail::output_adapter<std::uint8_t> o)
```

AST · строки 4213–4216

```
4215 Вызывает binary_writer<std::uint8_t>(o).write_cbor(j)
```

<a id="sym-620382"></a>

## basic_json::to_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4220 · function

```
void basic_json::to_cbor(const basic_json & j,detail::output_adapter<char> o)
```

AST · строки 4220–4223

```
4222 Вызывает binary_writer<char>(o).write_cbor(j)
```

<a id="sym-620383"></a>

## basic_json::to_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4227 · function

```
std::vector<std::uint8_t> basic_json::to_msgpack(const basic_json & j)
```

AST · строки 4227–4232

```
4229 Объявляет — std::vector<std::uint8_t> result;
4230 Вызывает to_msgpack(j, result)
4231 Возвращает result
```

<a id="sym-620384"></a>

## basic_json::to_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4236 · function

```
void basic_json::to_msgpack(const basic_json & j,detail::output_adapter<std::uint8_t> o)
```

AST · строки 4236–4239

```
4238 Вызывает binary_writer<std::uint8_t>(o).write_msgpack(j)
```

<a id="sym-620385"></a>

## basic_json::to_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4243 · function

```
void basic_json::to_msgpack(const basic_json & j,detail::output_adapter<char> o)
```

AST · строки 4243–4246

```
4245 Вызывает binary_writer<char>(o).write_msgpack(j)
```

<a id="sym-620386"></a>

## basic_json::to_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4250 · function

```
std::vector<std::uint8_t> basic_json::to_ubjson(const basic_json & j,const bool use_size=false,const bool use_type=false)
```

AST · строки 4250–4257

```
4254 Объявляет — std::vector<std::uint8_t> result;
4255 Вызывает to_ubjson(j, result, use_size, use_type)
4256 Возвращает result
```

<a id="sym-620387"></a>

## basic_json::to_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4261 · function

```
void basic_json::to_ubjson(const basic_json & j,detail::output_adapter<std::uint8_t> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4261–4265

```
4264 Вызывает binary_writer<std::uint8_t>(o).write_ubjson(j, use_size, use_type)
```

<a id="sym-620388"></a>

## basic_json::to_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4269 · function

```
void basic_json::to_ubjson(const basic_json & j,detail::output_adapter<char> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4269–4273

```
4272 Вызывает binary_writer<char>(o).write_ubjson(j, use_size, use_type)
```

<a id="sym-620389"></a>

## basic_json::to_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4277 · function

```
std::vector<std::uint8_t> basic_json::to_bjdata(const basic_json & j,const bool use_size=false,const bool use_type=false)
```

AST · строки 4277–4284

```
4281 Объявляет — std::vector<std::uint8_t> result;
4282 Вызывает to_bjdata(j, result, use_size, use_type)
4283 Возвращает result
```

<a id="sym-620390"></a>

## basic_json::to_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4288 · function

```
void basic_json::to_bjdata(const basic_json & j,detail::output_adapter<std::uint8_t> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4288–4292

```
4291 Вызывает binary_writer<std::uint8_t>(o).write_ubjson(j, use_size, use_type, true, true)
```

<a id="sym-620391"></a>

## basic_json::to_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4296 · function

```
void basic_json::to_bjdata(const basic_json & j,detail::output_adapter<char> o,const bool use_size=false,const bool use_type=false)
```

AST · строки 4296–4300

```
4299 Вызывает binary_writer<char>(o).write_ubjson(j, use_size, use_type, true, true)
```

<a id="sym-620392"></a>

## basic_json::to_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4304 · function

```
std::vector<std::uint8_t> basic_json::to_bson(const basic_json & j)
```

AST · строки 4304–4309

```
4306 Объявляет — std::vector<std::uint8_t> result;
4307 Вызывает to_bson(j, result)
4308 Возвращает result
```

<a id="sym-620393"></a>

## basic_json::to_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4313 · function

```
void basic_json::to_bson(const basic_json & j,detail::output_adapter<std::uint8_t> o)
```

AST · строки 4313–4316

```
4315 Вызывает binary_writer<std::uint8_t>(o).write_bson(j)
```

<a id="sym-620394"></a>

## basic_json::to_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4320 · function

```
void basic_json::to_bson(const basic_json & j,detail::output_adapter<char> o)
```

AST · строки 4320–4323

```
4322 Вызывает binary_writer<char>(o).write_bson(j)
```

<a id="sym-620395"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4329 · function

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

<a id="sym-620396"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4345 · function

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

<a id="sym-620397"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4360 · function

```
basic_json::from_cbor(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true,const cbor_tag_handler_t tag_handler=cbor_tag_handler_t::error)
```

Возвращает результат from_cbor с аргументами ptr, ptr + len, strict, allow_exceptions, tag_handler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4360–4366

```
4365 Возвращает from_cbor(ptr, ptr + len, strict, allow_exceptions, tag_handler)
```

<a id="sym-620398"></a>

## basic_json::from_cbor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4371 · function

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

<a id="sym-620399"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4388 · function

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

<a id="sym-620400"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4403 · function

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

<a id="sym-620401"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4417 · function

```
basic_json::from_msgpack(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true)
```

Возвращает результат from_msgpack с аргументами ptr, ptr + len, strict, allow_exceptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4417–4422

```
4421 Возвращает from_msgpack(ptr, ptr + len, strict, allow_exceptions)
```

<a id="sym-620402"></a>

## basic_json::from_msgpack

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4426 · function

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

<a id="sym-620403"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4442 · function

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

<a id="sym-620404"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4457 · function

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

<a id="sym-620405"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4471 · function

```
basic_json::from_ubjson(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true)
```

Возвращает результат from_ubjson с аргументами ptr, ptr + len, strict, allow_exceptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4471–4476

```
4475 Возвращает from_ubjson(ptr, ptr + len, strict, allow_exceptions)
```

<a id="sym-620406"></a>

## basic_json::from_ubjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4480 · function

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

<a id="sym-620407"></a>

## basic_json::from_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4497 · function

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

<a id="sym-620408"></a>

## basic_json::from_bjdata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4512 · function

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

<a id="sym-620409"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4527 · function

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

<a id="sym-620410"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4542 · function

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

<a id="sym-620411"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4556 · function

```
basic_json::from_bson(const T * ptr,std::size_t len,const bool strict=true,const bool allow_exceptions=true)
```

Возвращает результат from_bson с аргументами ptr, ptr + len, strict, allow_exceptions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4556–4561

```
4560 Возвращает from_bson(ptr, ptr + len, strict, allow_exceptions)
```

<a id="sym-620412"></a>

## basic_json::from_bson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4565 · function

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

<a id="sym-620413"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4587 · function

```
reference basic_json::operator [](const json_pointer & ptr)
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4587–4590

```
4589 Возвращает ptr.get_unchecked(this)
```

<a id="sym-620414"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4594 · function

```
basic_json::operator [](const::nlohmann::json_pointer<BasicJsonType> & ptr)
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4594–4597

```
4596 Возвращает ptr.get_unchecked(this)
```

<a id="sym-620415"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4601 · function

```
const_reference basic_json::operator [](const json_pointer & ptr) const
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4601–4604

```
4603 Возвращает ptr.get_unchecked(this)
```

<a id="sym-620416"></a>

## basic_json::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4608 · function

```
basic_json::operator [](const::nlohmann::json_pointer<BasicJsonType> & ptr) const
```

Возвращает результат ptr.get_unchecked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4608–4611

```
4610 Возвращает ptr.get_unchecked(this)
```

<a id="sym-620417"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4615 · function

```
reference basic_json::at(const json_pointer & ptr)
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4615–4618

```
4617 Возвращает ptr.get_checked(this)
```

<a id="sym-620418"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4622 · function

```
basic_json::at(const::nlohmann::json_pointer<BasicJsonType> & ptr)
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4622–4625

```
4624 Возвращает ptr.get_checked(this)
```

<a id="sym-620419"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4629 · function

```
const_reference basic_json::at(const json_pointer & ptr) const
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4629–4632

```
4631 Возвращает ptr.get_checked(this)
```

<a id="sym-620420"></a>

## basic_json::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4636 · function

```
basic_json::at(const::nlohmann::json_pointer<BasicJsonType> & ptr) const
```

Возвращает результат ptr.get_checked с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4636–4639

```
4638 Возвращает ptr.get_checked(this)
```

<a id="sym-620421"></a>

## basic_json::flatten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4643 · function

```
basic_json basic_json::flatten() const
```

AST · строки 4643–4648

```
4645 Объявляет — basic_json result(value_t::object);
4646 Вызывает json_pointer::flatten("", *this, result)
4647 Возвращает result
```

<a id="sym-620422"></a>

## basic_json::unflatten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4652 · function

```
basic_json basic_json::unflatten() const
```

Возвращает результат json_pointer::unflatten с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4652–4655

```
4654 Возвращает json_pointer::unflatten(*this)
```

<a id="sym-620423"></a>

## basic_json::patch_inplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4668 · function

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

<a id="sym-620424"></a>

## basic_json::patch_inplace::__anon87690a600402

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4675 · function

```
basic_json::patch_inplace::__anon87690a600402(const std::string & op)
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

<a id="sym-620425"></a>

## basic_json::patch_inplace::__anon87690a600502

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4706 · function

```
basic_json::patch_inplace::__anon87690a600502(json_pointer & ptr, basic_json val)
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

<a id="sym-620426"></a>

## basic_json::patch_inplace::__anon87690a600602

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4774 · function

```
basic_json::patch_inplace::__anon87690a600602(json_pointer & ptr)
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

<a id="sym-620427"></a>

## basic_json::patch_inplace::__anon87690a600702

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4814 · function

```
basic_json & basic_json::patch_inplace::__anon87690a600702(const std::string & op, const std::string & member, bool string_type)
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

<a id="sym-620428"></a>

## basic_json::patch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4939 · function

```
basic_json basic_json::patch(const basic_json & json_patch) const
```

AST · строки 4939–4944

```
4941 Объявляет — basic_json result = *this;
4942 Вызывает result.patch_inplace(json_patch)
4943 Возвращает result
```

<a id="sym-620429"></a>

## basic_json::diff

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 4949 · function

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

<a id="sym-620430"></a>

## basic_json::merge_patch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5091 · function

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

<a id="sym-620431"></a>

## to_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5123 · function

```
NLOHMANN_BASIC_JSON_TPL_DECLARATION std::string to_string(const NLOHMANN_BASIC_JSON_TPL & j)
```

Возвращает результат j.dump без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5123–5126

```
5125 Возвращает j.dump()
```

<a id="sym-620432"></a>

## literals::json_literals::operator ""_json

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5136 · function

```
literals::json_literals::operator ""_json(const char * s,std::size_t n)
```

Возвращает результат nlohmann::json::parse с аргументами s, s + n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5136–5139

```
5138 Возвращает nlohmann::json::parse(s, s + n)
```

<a id="sym-620433"></a>

## literals::json_literals::operator ""_json_pointer

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5144 · function

```
literals::json_literals::operator ""_json_pointer(const char * s,std::size_t n)
```

AST · строки 5144–5147

```
5146 Возвращает nlohmann::json::json_pointer(std::string(s, n))
```

<a id="sym-620434"></a>

## std::hash::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5165 · function

```
std::size_t std::hash::operator ()(const nlohmann::NLOHMANN_BASIC_JSON_TPL & j) const
```

Возвращает результат nlohmann::detail::hash с аргументами j. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5165–5168

```
5167 Возвращает nlohmann::detail::hash(j)
```

<a id="sym-620435"></a>

## std::less::operator ()

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5179 · function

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

<a id="sym-620436"></a>

## std::swap

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/json.hpp, строка 5196 · function

```
NLOHMANN_BASIC_JSON_TPL_DECLARATION void std::swap(nlohmann::NLOHMANN_BASIC_JSON_TPL & j1,nlohmann::NLOHMANN_BASIC_JSON_TPL & j2)
```

Передаёт управление j1.swap с аргументами j2. Сам вызов записан как отдельная инструкция.

AST · строки 5196–5201

```
5200 Вызывает j1.swap(j2)
```

<a id="sym-620437"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 46 · function

```
ordered_map::ordered_map()
```

AST · строки 46–46

```
46 Инициализирует — : Container{}
46 Пустое тело функции.
```

<a id="sym-620438"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 47 · function

```
ordered_map::ordered_map(const Allocator & alloc)
```

AST · строки 47–47

```
47 Инициализирует — : Container{alloc}
47 Пустое тело функции.
```

<a id="sym-620439"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 49 · function

```
ordered_map::ordered_map(It first,It last,const Allocator & alloc=Allocator ())
```

AST · строки 49–50

```
50 Инициализирует — : Container{first, last, alloc}
50 Пустое тело функции.
```

<a id="sym-620440"></a>

## ordered_map::ordered_map

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 51 · function

```
ordered_map::ordered_map(std::initializer_list<value_type> init,const Allocator & alloc=Allocator ())
```

AST · строки 51–52

```
52 Инициализирует — : Container{init, alloc}
52 Пустое тело функции.
```

<a id="sym-620441"></a>

## ordered_map::emplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 54 · function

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

<a id="sym-620442"></a>

## ordered_map::emplace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 69 · function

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

<a id="sym-620443"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 82 · function

```
T & ordered_map::operator [](const key_type & key)
```

Границы Ctags · строки 82–85

```
84 Возвращает emplace(key, T{}).first->second
```

<a id="sym-620444"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 89 · function

```
T & ordered_map::operator [](KeyType && key)
```

Границы Ctags · строки 89–92

```
91 Возвращает emplace(std::forward<KeyType>(key), T{}).first->second
```

<a id="sym-620445"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 94 · function

```
const T & ordered_map::operator [](const key_type & key) const
```

Возвращает результат at с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–97

```
96 Возвращает at(key)
```

<a id="sym-620446"></a>

## ordered_map::operator []

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 101 · function

```
const T & ordered_map::operator [](KeyType && key) const
```

Границы Ctags · строки 101–104

```
103 Возвращает at(std::forward<KeyType>(key))
```

<a id="sym-620447"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 106 · function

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

<a id="sym-620448"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 121 · function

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

<a id="sym-620449"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 134 · function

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

<a id="sym-620450"></a>

## ordered_map::at

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 149 · function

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

<a id="sym-620451"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 162 · function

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

<a id="sym-620452"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 183 · function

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

<a id="sym-620453"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 202 · function

```
iterator ordered_map::erase(iterator pos)
```

AST · строки 202–205

```
204 Возвращает erase(pos, std::next(pos))
```

<a id="sym-620454"></a>

## ordered_map::erase

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 207 · function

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

<a id="sym-620455"></a>

## ordered_map::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 260 · function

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

<a id="sym-620456"></a>

## ordered_map::count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 274 · function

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

<a id="sym-620457"></a>

## ordered_map::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 286 · function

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

<a id="sym-620458"></a>

## ordered_map::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 300 · function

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

<a id="sym-620459"></a>

## ordered_map::find

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 312 · function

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

<a id="sym-620460"></a>

## ordered_map::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 324 · function

```
std::pair<iterator,bool> ordered_map::insert(value_type && value)
```

AST · строки 324–327

```
326 Возвращает emplace(value.first, std::move(value.second))
```

<a id="sym-620461"></a>

## ordered_map::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 329 · function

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

<a id="sym-620462"></a>

## ordered_map::insert

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/nlohmann/ordered_map.hpp, строка 347 · function

```
void ordered_map::insert(InputIt first,InputIt last)
```

AST · строки 347–353

```
349 Цикл — for (auto it = first; it != last; ++it)
351   Вызывает insert(*it)
```

<a id="sym-620463"></a>

## proj_context_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 378 · prototype

```
PJ_CONTEXT PROJ_DLL * proj_context_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-620464"></a>

## proj_context_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 379 · prototype

```
PJ_CONTEXT PROJ_DLL * proj_context_destroy(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620465"></a>

## proj_context_clone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 380 · prototype

```
PJ_CONTEXT PROJ_DLL * proj_context_clone(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620466"></a>

## proj_context_set_file_finder

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 386 · prototype

```
void PROJ_DLL proj_context_set_file_finder(PJ_CONTEXT * ctx,proj_file_finder finder,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-620467"></a>

## proj_context_set_search_paths

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 387 · prototype

```
void PROJ_DLL proj_context_set_search_paths(PJ_CONTEXT * ctx,int count_paths,const char * const * paths)
```

Реализация для этой записи пока не установлена.

<a id="sym-620468"></a>

## proj_context_set_ca_bundle_path

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 388 · prototype

```
void PROJ_DLL proj_context_set_ca_bundle_path(PJ_CONTEXT * ctx,const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-620469"></a>

## proj_context_use_proj4_init_rules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 390 · prototype

```
void PROJ_DLL proj_context_use_proj4_init_rules(PJ_CONTEXT * ctx,int enable)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620470"></a>

## proj_context_get_use_proj4_init_rules

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 391 · prototype

```
int PROJ_DLL proj_context_get_use_proj4_init_rules(PJ_CONTEXT * ctx,int from_legacy_code_path)
```

Реализация для этой записи пока не установлена.

<a id="sym-620471"></a>

## proj_context_set_fileapi

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 449 · prototype

```
int PROJ_DLL proj_context_set_fileapi(PJ_CONTEXT * ctx,const PROJ_FILE_API * fileapi,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-620472"></a>

## proj_context_set_sqlite3_vfs_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 452 · prototype

```
void PROJ_DLL proj_context_set_sqlite3_vfs_name(PJ_CONTEXT * ctx,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-620473"></a>

## proj_context_set_network_callbacks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 519 · prototype

```
int PROJ_DLL proj_context_set_network_callbacks(PJ_CONTEXT * ctx,proj_network_open_cbk_type open_cbk,proj_network_close_cbk_type close_cbk,proj_network_get_header_value_cbk_type get_header_value_cbk,proj_network_read_range_type read_range_cbk,void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-620474"></a>

## proj_context_set_enable_network

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 527 · prototype

```
int PROJ_DLL proj_context_set_enable_network(PJ_CONTEXT * ctx,int enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-620475"></a>

## proj_context_is_network_enabled

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 530 · prototype

```
int PROJ_DLL proj_context_is_network_enabled(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620476"></a>

## proj_context_set_url_endpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 532 · prototype

```
void PROJ_DLL proj_context_set_url_endpoint(PJ_CONTEXT * ctx,const char * url)
```

Реализация для этой записи пока не установлена.

<a id="sym-620477"></a>

## proj_context_get_url_endpoint

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 534 · prototype

```
const char PROJ_DLL * proj_context_get_url_endpoint(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620478"></a>

## proj_context_get_user_writable_directory

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 536 · prototype

```
const char PROJ_DLL * proj_context_get_user_writable_directory(PJ_CONTEXT * ctx,int create)
```

Реализация для этой записи пока не установлена.

<a id="sym-620479"></a>

## proj_grid_cache_set_enable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 538 · prototype

```
void PROJ_DLL proj_grid_cache_set_enable(PJ_CONTEXT * ctx,int enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-620480"></a>

## proj_grid_cache_set_filename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 540 · prototype

```
void PROJ_DLL proj_grid_cache_set_filename(PJ_CONTEXT * ctx,const char * fullname)
```

Реализация для этой записи пока не установлена.

<a id="sym-620481"></a>

## proj_grid_cache_set_max_size

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 542 · prototype

```
void PROJ_DLL proj_grid_cache_set_max_size(PJ_CONTEXT * ctx,int max_size_MB)
```

Реализация для этой записи пока не установлена.

<a id="sym-620482"></a>

## proj_grid_cache_set_ttl

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 544 · prototype

```
void PROJ_DLL proj_grid_cache_set_ttl(PJ_CONTEXT * ctx,int ttl_seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-620483"></a>

## proj_grid_cache_clear

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 546 · prototype

```
void PROJ_DLL proj_grid_cache_clear(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620484"></a>

## proj_is_download_needed

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 548 · prototype

```
int PROJ_DLL proj_is_download_needed(PJ_CONTEXT * ctx,const char * url_or_filename,int ignore_ttl_setting)
```

Реализация для этой записи пока не установлена.

<a id="sym-620485"></a>

## proj_download_file

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 551 · prototype

```
int PROJ_DLL proj_download_file(PJ_CONTEXT * ctx,const char * url_or_filename,int ignore_ttl_setting,int (* progress_cbk)(PJ_CONTEXT *,double pct,void * user_data),void * user_data)
```

Реализация для этой записи пока не установлена.

<a id="sym-620486"></a>

## proj_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 560 · prototype

```
PJ PROJ_DLL * proj_create(PJ_CONTEXT * ctx,const char * definition)
```

Комментарий исходника

```
Manage the transformation definition object PJ
```

<a id="sym-620487"></a>

## proj_create_argv

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 561 · prototype

```
PJ PROJ_DLL * proj_create_argv(PJ_CONTEXT * ctx,int argc,char ** argv)
```

Реализация для этой записи пока не установлена.

<a id="sym-620488"></a>

## proj_create_crs_to_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 562 · prototype

```
PJ PROJ_DLL * proj_create_crs_to_crs(PJ_CONTEXT * ctx,const char * source_crs,const char * target_crs,PJ_AREA * area)
```

Реализация для этой записи пока не установлена.

<a id="sym-620489"></a>

## proj_create_crs_to_crs_from_pj

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 563 · prototype

```
PJ PROJ_DLL * proj_create_crs_to_crs_from_pj(PJ_CONTEXT * ctx,const PJ * source_crs,const PJ * target_crs,PJ_AREA * area,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620490"></a>

## proj_normalize_for_visualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 569 · prototype

```
PJ PROJ_DLL * proj_normalize_for_visualization(PJ_CONTEXT * ctx,const PJ * obj)
```

Комментарий исходника

```
! @endcond
```

<a id="sym-620491"></a>

## proj_assign_context

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 571 · prototype

```
void PROJ_DLL proj_assign_context(PJ * pj,PJ_CONTEXT * ctx)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620492"></a>

## proj_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 572 · prototype

```
PJ PROJ_DLL * proj_destroy(PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-620493"></a>

## proj_area_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 575 · prototype

```
PJ_AREA PROJ_DLL * proj_area_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-620494"></a>

## proj_area_set_bbox

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 576 · prototype

```
void PROJ_DLL proj_area_set_bbox(PJ_AREA * area,double west_lon_degree,double south_lat_degree,double east_lon_degree,double north_lat_degree)
```

Реализация для этой записи пока не установлена.

<a id="sym-620495"></a>

## proj_area_set_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 581 · prototype

```
void PROJ_DLL proj_area_set_name(PJ_AREA * area,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-620496"></a>

## proj_area_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 582 · prototype

```
void PROJ_DLL proj_area_destroy(PJ_AREA * area)
```

Реализация для этой записи пока не установлена.

<a id="sym-620497"></a>

## proj_angular_input

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 593 · prototype

```
int PROJ_DLL proj_angular_input(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-620498"></a>

## proj_angular_output

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 594 · prototype

```
int PROJ_DLL proj_angular_output(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-620499"></a>

## proj_degree_input

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 596 · prototype

```
int PROJ_DLL proj_degree_input(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-620500"></a>

## proj_degree_output

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 597 · prototype

```
int PROJ_DLL proj_degree_output(PJ * P,enum PJ_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-620501"></a>

## proj_trans

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 599 · prototype

```
PJ_COORD PROJ_DLL proj_trans(PJ * P,PJ_DIRECTION direction,PJ_COORD coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-620502"></a>

## proj_trans_get_last_used_operation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 600 · prototype

```
PJ PROJ_DLL * proj_trans_get_last_used_operation(PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-620503"></a>

## proj_trans_array

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 601 · prototype

```
int PROJ_DLL proj_trans_array(PJ * P,PJ_DIRECTION direction,size_t n,PJ_COORD * coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-620504"></a>

## proj_trans_generic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 602 · prototype

```
size_t PROJ_DLL proj_trans_generic(PJ * P,PJ_DIRECTION direction,double * x,size_t sx,size_t nx,double * y,size_t sy,size_t ny,double * z,size_t sz,size_t nz,double * t,size_t st,size_t nt)
```

Реализация для этой записи пока не установлена.

<a id="sym-620505"></a>

## proj_trans_bounds

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 611 · prototype

```
int PROJ_DLL proj_trans_bounds(PJ_CONTEXT * context,PJ * P,PJ_DIRECTION direction,double xmin,double ymin,double xmax,double ymax,double * out_xmin,double * out_ymin,double * out_xmax,double * out_ymax,int densify_pts)
```

Комментарий исходника

```
! @endcond
```

<a id="sym-620506"></a>

## proj_coord

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 628 · prototype

```
PJ_COORD PROJ_DLL proj_coord(double x,double y,double z,double t)
```

Комментарий исходника

```
Initializers
```

<a id="sym-620507"></a>

## proj_roundtrip

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 631 · prototype

```
double PROJ_DLL proj_roundtrip(PJ * P,PJ_DIRECTION direction,int n,PJ_COORD * coord)
```

Комментарий исходника

```
Measure internal consistency - in forward or inverse direction
```

<a id="sym-620508"></a>

## proj_lp_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 634 · prototype

```
double PROJ_DLL proj_lp_dist(const PJ * P,PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Geodesic distance between two points with angular 2D coordinates
```

<a id="sym-620509"></a>

## proj_lpz_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 637 · prototype

```
double PROJ_DLL proj_lpz_dist(const PJ * P,PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
The geodesic distance AND the vertical offset
```

<a id="sym-620510"></a>

## proj_xy_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 640 · prototype

```
double PROJ_DLL proj_xy_dist(PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Euclidean distance between two points with linear 2D coordinates
```

<a id="sym-620511"></a>

## proj_xyz_dist

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 643 · prototype

```
double PROJ_DLL proj_xyz_dist(PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Euclidean distance between two points with linear 3D coordinates
```

<a id="sym-620512"></a>

## proj_geod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 646 · prototype

```
PJ_COORD PROJ_DLL proj_geod(const PJ * P,PJ_COORD a,PJ_COORD b)
```

Комментарий исходника

```
Geodesic distance (in meter) + fwd and rev azimuth between two points on the ellipsoid
```

<a id="sym-620513"></a>

## proj_context_errno

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 677 · prototype

```
int PROJ_DLL proj_context_errno(PJ_CONTEXT * ctx)
```

Комментарий исходника

```
Set or read error level
```

<a id="sym-620514"></a>

## proj_errno

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 678 · prototype

```
int PROJ_DLL proj_errno(const PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-620515"></a>

## proj_errno_set

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 679 · prototype

```
int PROJ_DLL proj_errno_set(const PJ * P,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-620516"></a>

## proj_errno_reset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 680 · prototype

```
int PROJ_DLL proj_errno_reset(const PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-620517"></a>

## proj_errno_restore

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 681 · prototype

```
int PROJ_DLL proj_errno_restore(const PJ * P,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-620518"></a>

## proj_errno_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 682 · prototype

```
const char PROJ_DLL * proj_errno_string(int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-620519"></a>

## proj_context_errno_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 683 · prototype

```
const char PROJ_DLL * proj_context_errno_string(PJ_CONTEXT * ctx,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-620520"></a>

## proj_log_level

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 685 · prototype

```
PJ_LOG_LEVEL PROJ_DLL proj_log_level(PJ_CONTEXT * ctx,PJ_LOG_LEVEL log_level)
```

Реализация для этой записи пока не установлена.

<a id="sym-620521"></a>

## proj_log_func

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 686 · prototype

```
void PROJ_DLL proj_log_func(PJ_CONTEXT * ctx,void * app_data,PJ_LOG_FUNCTION logf)
```

Реализация для этой записи пока не установлена.

<a id="sym-620522"></a>

## proj_factors

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 689 · prototype

```
PJ_FACTORS PROJ_DLL proj_factors(PJ * P,PJ_COORD lp)
```

Комментарий исходника

```
Scaling and angular distortion factors
```

<a id="sym-620523"></a>

## proj_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 692 · prototype

```
PJ_INFO PROJ_DLL proj_info(void)
```

Комментарий исходника

```
Info functions - get information about various PROJ.4 entities
```

<a id="sym-620524"></a>

## proj_pj_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 693 · prototype

```
PJ_PROJ_INFO PROJ_DLL proj_pj_info(PJ * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-620525"></a>

## proj_grid_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 694 · prototype

```
PJ_GRID_INFO PROJ_DLL proj_grid_info(const char * gridname)
```

Реализация для этой записи пока не установлена.

<a id="sym-620526"></a>

## proj_init_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 695 · prototype

```
PJ_INIT_INFO PROJ_DLL proj_init_info(const char * initname)
```

Реализация для этой записи пока не установлена.

<a id="sym-620527"></a>

## proj_list_operations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 699 · prototype

```
const PJ_OPERATIONS PROJ_DLL * proj_list_operations(void)
```

Комментарий исходника

```
Get lists of operations, ellipsoids, units and prime meridians.
```

<a id="sym-620528"></a>

## proj_list_ellps

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 700 · prototype

```
const PJ_ELLPS PROJ_DLL * proj_list_ellps(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-620529"></a>

## proj_list_prime_meridians

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 703 · prototype

```
const PJ_PRIME_MERIDIANS PROJ_DLL * proj_list_prime_meridians(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-620530"></a>

## proj_torad

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 708 · prototype

```
double PROJ_DLL proj_torad(double angle_in_degrees)
```

Комментарий исходника

```
angular units expected by classical proj, and by Charles Karney's geodesics subsystem
```

<a id="sym-620531"></a>

## proj_todeg

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 709 · prototype

```
double PROJ_DLL proj_todeg(double angle_in_radians)
```

Реализация для этой записи пока не установлена.

<a id="sym-620532"></a>

## proj_dmstor

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 711 · prototype

```
double PROJ_DLL proj_dmstor(const char * is,char ** rs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620533"></a>

## proj_rtodms

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 712 · prototype

```
char PROJ_DLL * proj_rtodms(char * s,double r,int pos,int neg)
```

Реализация для этой записи пока не установлена.

<a id="sym-620534"></a>

## proj_cleanup

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 714 · prototype

```
void PROJ_DLL proj_cleanup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-620535"></a>

## proj_string_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1094 · prototype

```
void PROJ_DLL proj_string_list_destroy(PROJ_STRING_LIST list)
```

Реализация для этой записи пока не установлена.

<a id="sym-620536"></a>

## proj_context_set_autoclose_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1096 · prototype

```
void PROJ_DLL proj_context_set_autoclose_database(PJ_CONTEXT * ctx,int autoclose)
```

Реализация для этой записи пока не установлена.

<a id="sym-620537"></a>

## proj_context_set_database_path

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1099 · prototype

```
int PROJ_DLL proj_context_set_database_path(PJ_CONTEXT * ctx,const char * dbPath,const char * const * auxDbPaths,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620538"></a>

## proj_context_get_database_path

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1104 · prototype

```
const char PROJ_DLL * proj_context_get_database_path(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620539"></a>

## proj_context_get_database_metadata

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1106 · prototype

```
const char PROJ_DLL * proj_context_get_database_metadata(PJ_CONTEXT * ctx,const char * key)
```

Реализация для этой записи пока не установлена.

<a id="sym-620540"></a>

## proj_context_get_database_structure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1109 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_context_get_database_structure(PJ_CONTEXT * ctx,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620541"></a>

## proj_context_guess_wkt_dialect

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1113 · prototype

```
PJ_GUESSED_WKT_DIALECT PROJ_DLL proj_context_guess_wkt_dialect(PJ_CONTEXT * ctx,const char * wkt)
```

Реализация для этой записи пока не установлена.

<a id="sym-620542"></a>

## proj_create_from_wkt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1116 · prototype

```
PJ PROJ_DLL * proj_create_from_wkt(PJ_CONTEXT * ctx,const char * wkt,const char * const * options,PROJ_STRING_LIST * out_warnings,PROJ_STRING_LIST * out_grammar_errors)
```

Реализация для этой записи пока не установлена.

<a id="sym-620543"></a>

## proj_create_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1121 · prototype

```
PJ PROJ_DLL * proj_create_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * code,PJ_CATEGORY category,int usePROJAlternativeGridNames,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620544"></a>

## proj_uom_get_info_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1128 · prototype

```
int PROJ_DLL proj_uom_get_info_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * code,const char ** out_name,double * out_conv_factor,const char ** out_category)
```

Реализация для этой записи пока не установлена.

<a id="sym-620545"></a>

## proj_grid_get_info_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1135 · prototype

```
int PROJ_DLL proj_grid_get_info_from_database(PJ_CONTEXT * ctx,const char * grid_name,const char ** out_full_name,const char ** out_package_name,const char ** out_url,int * out_direct_download,int * out_open_license,int * out_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-620546"></a>

## proj_clone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1144 · prototype

```
PJ PROJ_DLL * proj_clone(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620547"></a>

## proj_create_from_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1146 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_create_from_name(PJ_CONTEXT * ctx,const char * auth_name,const char * searchedName,const PJ_TYPE * types,size_t typesCount,int approximateMatch,size_t limitResultCount,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620548"></a>

## proj_get_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1155 · prototype

```
PJ_TYPE PROJ_DLL proj_get_type(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620549"></a>

## proj_is_deprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1157 · prototype

```
int PROJ_DLL proj_is_deprecated(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620550"></a>

## proj_get_non_deprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1159 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_get_non_deprecated(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620551"></a>

## proj_is_equivalent_to

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1162 · prototype

```
int PROJ_DLL proj_is_equivalent_to(const PJ * obj,const PJ * other,PJ_COMPARISON_CRITERION criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-620552"></a>

## proj_is_equivalent_to_with_ctx

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1165 · prototype

```
int PROJ_DLL proj_is_equivalent_to_with_ctx(PJ_CONTEXT * ctx,const PJ * obj,const PJ * other,PJ_COMPARISON_CRITERION criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-620553"></a>

## proj_is_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1169 · prototype

```
int PROJ_DLL proj_is_crs(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620554"></a>

## proj_get_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1171 · prototype

```
const char PROJ_DLL * proj_get_name(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620555"></a>

## proj_get_id_auth_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1173 · prototype

```
const char PROJ_DLL * proj_get_id_auth_name(const PJ * obj,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-620556"></a>

## proj_get_id_code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1175 · prototype

```
const char PROJ_DLL * proj_get_id_code(const PJ * obj,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-620557"></a>

## proj_get_remarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1177 · prototype

```
const char PROJ_DLL * proj_get_remarks(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620558"></a>

## proj_get_scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1179 · prototype

```
const char PROJ_DLL * proj_get_scope(const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620559"></a>

## proj_get_area_of_use

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1181 · prototype

```
int PROJ_DLL proj_get_area_of_use(PJ_CONTEXT * ctx,const PJ * obj,double * out_west_lon_degree,double * out_south_lat_degree,double * out_east_lon_degree,double * out_north_lat_degree,const char ** out_area_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-620560"></a>

## proj_as_wkt

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1189 · prototype

```
const char PROJ_DLL * proj_as_wkt(PJ_CONTEXT * ctx,const PJ * obj,PJ_WKT_TYPE type,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620561"></a>

## proj_as_proj_string

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1193 · prototype

```
const char PROJ_DLL * proj_as_proj_string(PJ_CONTEXT * ctx,const PJ * obj,PJ_PROJ_STRING_TYPE type,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620562"></a>

## proj_as_projjson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1198 · prototype

```
const char PROJ_DLL * proj_as_projjson(PJ_CONTEXT * ctx,const PJ * obj,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620563"></a>

## proj_get_source_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1202 · prototype

```
PJ PROJ_DLL * proj_get_source_crs(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620564"></a>

## proj_get_target_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1205 · prototype

```
PJ PROJ_DLL * proj_get_target_crs(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620565"></a>

## proj_identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1208 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_identify(PJ_CONTEXT * ctx,const PJ * obj,const char * auth_name,const char * const * options,int ** out_confidence)
```

Реализация для этой записи пока не установлена.

<a id="sym-620566"></a>

## proj_get_geoid_models_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1214 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_geoid_models_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * code,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620567"></a>

## proj_int_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1220 · prototype

```
void PROJ_DLL proj_int_list_destroy(int * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-620568"></a>

## proj_get_authorities_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1224 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_authorities_from_database(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620569"></a>

## proj_get_codes_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1226 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_codes_from_database(PJ_CONTEXT * ctx,const char * auth_name,PJ_TYPE type,int allow_deprecated)
```

Реализация для этой записи пока не установлена.

<a id="sym-620570"></a>

## proj_get_celestial_body_list_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1231 · prototype

```
PROJ_CELESTIAL_BODY_INFO PROJ_DLL ** proj_get_celestial_body_list_from_database(PJ_CONTEXT * ctx,const char * auth_name,int * out_result_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-620571"></a>

## proj_celestial_body_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1236 · prototype

```
void PROJ_DLL proj_celestial_body_list_destroy(PROJ_CELESTIAL_BODY_INFO ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-620572"></a>

## proj_get_crs_list_parameters_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1238 · prototype

```
PROJ_CRS_LIST_PARAMETERS PROJ_DLL * proj_get_crs_list_parameters_create(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-620573"></a>

## proj_get_crs_list_parameters_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1240 · prototype

```
void PROJ_DLL proj_get_crs_list_parameters_destroy(PROJ_CRS_LIST_PARAMETERS * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-620574"></a>

## proj_get_crs_info_list_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1243 · prototype

```
PROJ_CRS_INFO PROJ_DLL ** proj_get_crs_info_list_from_database(PJ_CONTEXT * ctx,const char * auth_name,const PROJ_CRS_LIST_PARAMETERS * params,int * out_result_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-620575"></a>

## proj_crs_info_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1249 · prototype

```
void PROJ_DLL proj_crs_info_list_destroy(PROJ_CRS_INFO ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-620576"></a>

## proj_get_units_from_database

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1251 · prototype

```
PROJ_UNIT_INFO PROJ_DLL ** proj_get_units_from_database(PJ_CONTEXT * ctx,const char * auth_name,const char * category,int allow_deprecated,int * out_result_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-620577"></a>

## proj_unit_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1258 · prototype

```
void PROJ_DLL proj_unit_list_destroy(PROJ_UNIT_INFO ** list)
```

Реализация для этой записи пока не установлена.

<a id="sym-620578"></a>

## proj_insert_object_session_create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1265 · prototype

```
PJ_INSERT_SESSION PROJ_DLL * proj_insert_object_session_create(PJ_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620579"></a>

## proj_insert_object_session_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1267 · prototype

```
void PROJ_DLL proj_insert_object_session_destroy(PJ_CONTEXT * ctx,PJ_INSERT_SESSION * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-620580"></a>

## proj_get_insert_statements

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1270 · prototype

```
PROJ_STRING_LIST PROJ_DLL proj_get_insert_statements(PJ_CONTEXT * ctx,PJ_INSERT_SESSION * session,const PJ * object,const char * authority,const char * code,int numeric_codes,const char * const * allowed_authorities,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620581"></a>

## proj_suggests_code_for

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1279 · prototype

```
char PROJ_DLL * proj_suggests_code_for(PJ_CONTEXT * ctx,const PJ * object,const char * authority,int numeric_code,const char * const * options)
```

Реализация для этой записи пока не установлена.

<a id="sym-620582"></a>

## proj_string_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1285 · prototype

```
void PROJ_DLL proj_string_destroy(char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-620583"></a>

## proj_create_operation_factory_context

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1292 · prototype

```
PJ_OPERATION_FACTORY_CONTEXT PROJ_DLL * proj_create_operation_factory_context(PJ_CONTEXT * ctx,const char * authority)
```

Реализация для этой записи пока не установлена.

<a id="sym-620584"></a>

## proj_operation_factory_context_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1296 · prototype

```
void PROJ_DLL proj_operation_factory_context_destroy(PJ_OPERATION_FACTORY_CONTEXT * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-620585"></a>

## proj_operation_factory_context_set_desired_accuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1299 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_desired_accuracy(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,double accuracy)
```

Реализация для этой записи пока не установлена.

<a id="sym-620586"></a>

## proj_operation_factory_context_set_area_of_interest

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1304 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_area_of_interest(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,double west_lon_degree,double south_lat_degree,double east_lon_degree,double north_lat_degree)
```

Реализация для этой записи пока не установлена.

<a id="sym-620587"></a>

## proj_operation_factory_context_set_area_of_interest_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1312 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_area_of_interest_name(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,const char * area_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-620588"></a>

## proj_operation_factory_context_set_crs_extent_use

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1317 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_crs_extent_use(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_CRS_EXTENT_USE use)
```

Реализация для этой записи пока не установлена.

<a id="sym-620589"></a>

## proj_operation_factory_context_set_spatial_criterion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1322 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_spatial_criterion(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_SPATIAL_CRITERION criterion)
```

Реализация для этой записи пока не установлена.

<a id="sym-620590"></a>

## proj_operation_factory_context_set_grid_availability_use

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1328 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_grid_availability_use(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_GRID_AVAILABILITY_USE use)
```

Реализация для этой записи пока не установлена.

<a id="sym-620591"></a>

## proj_operation_factory_context_set_use_proj_alternative_grid_names

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1333 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_use_proj_alternative_grid_names(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,int usePROJNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-620592"></a>

## proj_operation_factory_context_set_allow_use_intermediate_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1338 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_allow_use_intermediate_crs(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,PROJ_INTERMEDIATE_CRS_USE use)
```

Реализация для этой записи пока не установлена.

<a id="sym-620593"></a>

## proj_operation_factory_context_set_allowed_intermediate_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1343 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_allowed_intermediate_crs(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,const char * const * list_of_auth_name_codes)
```

Реализация для этой записи пока не установлена.

<a id="sym-620594"></a>

## proj_operation_factory_context_set_discard_superseded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1348 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_discard_superseded(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,int discard)
```

Реализация для этой записи пока не установлена.

<a id="sym-620595"></a>

## proj_operation_factory_context_set_allow_ballpark_transformations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1353 · prototype

```
void PROJ_DLL proj_operation_factory_context_set_allow_ballpark_transformations(PJ_CONTEXT * ctx,PJ_OPERATION_FACTORY_CONTEXT * factory_ctx,int allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-620596"></a>

## proj_create_operations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1361 · prototype

```
PJ_OBJ_LIST PROJ_DLL * proj_create_operations(PJ_CONTEXT * ctx,const PJ * source_crs,const PJ * target_crs,const PJ_OPERATION_FACTORY_CONTEXT * operationContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-620597"></a>

## proj_list_get_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1367 · prototype

```
int PROJ_DLL proj_list_get_count(const PJ_OBJ_LIST * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-620598"></a>

## proj_list_get

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1369 · prototype

```
PJ PROJ_DLL * proj_list_get(PJ_CONTEXT * ctx,const PJ_OBJ_LIST * result,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-620599"></a>

## proj_list_destroy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1373 · prototype

```
void PROJ_DLL proj_list_destroy(PJ_OBJ_LIST * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-620600"></a>

## proj_get_suggested_operation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1375 · prototype

```
int PROJ_DLL proj_get_suggested_operation(PJ_CONTEXT * ctx,PJ_OBJ_LIST * operations,PJ_DIRECTION direction,PJ_COORD coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-620601"></a>

## proj_crs_is_derived

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1382 · prototype

```
int PROJ_DLL proj_crs_is_derived(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620602"></a>

## proj_crs_get_geodetic_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1384 · prototype

```
PJ PROJ_DLL * proj_crs_get_geodetic_crs(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620603"></a>

## proj_crs_get_horizontal_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1386 · prototype

```
PJ PROJ_DLL * proj_crs_get_horizontal_datum(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620604"></a>

## proj_crs_get_sub_crs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1388 · prototype

```
PJ PROJ_DLL * proj_crs_get_sub_crs(PJ_CONTEXT * ctx,const PJ * crs,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-620605"></a>

## proj_crs_get_datum

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1390 · prototype

```
PJ PROJ_DLL * proj_crs_get_datum(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620606"></a>

## proj_crs_get_datum_ensemble

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1392 · prototype

```
PJ PROJ_DLL * proj_crs_get_datum_ensemble(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620607"></a>

## proj_crs_get_datum_forced

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1394 · prototype

```
PJ PROJ_DLL * proj_crs_get_datum_forced(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620608"></a>

## proj_datum_ensemble_get_member_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1396 · prototype

```
int PROJ_DLL proj_datum_ensemble_get_member_count(PJ_CONTEXT * ctx,const PJ * datum_ensemble)
```

Реализация для этой записи пока не установлена.

<a id="sym-620609"></a>

## proj_datum_ensemble_get_accuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1399 · prototype

```
double PROJ_DLL proj_datum_ensemble_get_accuracy(PJ_CONTEXT * ctx,const PJ * datum_ensemble)
```

Реализация для этой записи пока не установлена.

<a id="sym-620610"></a>

## proj_datum_ensemble_get_member

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1402 · prototype

```
PJ PROJ_DLL * proj_datum_ensemble_get_member(PJ_CONTEXT * ctx,const PJ * datum_ensemble,int member_index)
```

Реализация для этой записи пока не установлена.

<a id="sym-620611"></a>

## proj_dynamic_datum_get_frame_reference_epoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1406 · prototype

```
double PROJ_DLL proj_dynamic_datum_get_frame_reference_epoch(PJ_CONTEXT * ctx,const PJ * datum)
```

Реализация для этой записи пока не установлена.

<a id="sym-620612"></a>

## proj_crs_get_coordinate_system

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1409 · prototype

```
PJ PROJ_DLL * proj_crs_get_coordinate_system(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620613"></a>

## proj_cs_get_type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1411 · prototype

```
PJ_COORDINATE_SYSTEM_TYPE PROJ_DLL proj_cs_get_type(PJ_CONTEXT * ctx,const PJ * cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620614"></a>

## proj_cs_get_axis_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1414 · prototype

```
int PROJ_DLL proj_cs_get_axis_count(PJ_CONTEXT * ctx,const PJ * cs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620615"></a>

## proj_cs_get_axis_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1417 · prototype

```
int PROJ_DLL proj_cs_get_axis_info(PJ_CONTEXT * ctx,const PJ * cs,int index,const char ** out_name,const char ** out_abbrev,const char ** out_direction,double * out_unit_conv_factor,const char ** out_unit_name,const char ** out_unit_auth_name,const char ** out_unit_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-620616"></a>

## proj_get_ellipsoid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1427 · prototype

```
PJ PROJ_DLL * proj_get_ellipsoid(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620617"></a>

## proj_ellipsoid_get_parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1430 · prototype

```
int PROJ_DLL proj_ellipsoid_get_parameters(PJ_CONTEXT * ctx,const PJ * ellipsoid,double * out_semi_major_metre,double * out_semi_minor_metre,int * out_is_semi_minor_computed,double * out_inv_flattening)
```

Реализация для этой записи пока не установлена.

<a id="sym-620618"></a>

## proj_get_celestial_body_name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1437 · prototype

```
const char PROJ_DLL * proj_get_celestial_body_name(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620619"></a>

## proj_get_prime_meridian

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1439 · prototype

```
PJ PROJ_DLL * proj_get_prime_meridian(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620620"></a>

## proj_prime_meridian_get_parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1442 · prototype

```
int PROJ_DLL proj_prime_meridian_get_parameters(PJ_CONTEXT * ctx,const PJ * prime_meridian,double * out_longitude,double * out_unit_conv_factor,const char ** out_unit_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-620621"></a>

## proj_crs_get_coordoperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1448 · prototype

```
PJ PROJ_DLL * proj_crs_get_coordoperation(PJ_CONTEXT * ctx,const PJ * crs)
```

Реализация для этой записи пока не установлена.

<a id="sym-620622"></a>

## proj_coordoperation_get_method_info

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1451 · prototype

```
int PROJ_DLL proj_coordoperation_get_method_info(PJ_CONTEXT * ctx,const PJ * coordoperation,const char ** out_method_name,const char ** out_method_auth_name,const char ** out_method_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-620623"></a>

## proj_coordoperation_is_instantiable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1457 · prototype

```
int PROJ_DLL proj_coordoperation_is_instantiable(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-620624"></a>

## proj_coordoperation_has_ballpark_transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1460 · prototype

```
int PROJ_DLL proj_coordoperation_has_ballpark_transformation(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-620625"></a>

## proj_coordoperation_get_param_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1463 · prototype

```
int PROJ_DLL proj_coordoperation_get_param_count(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-620626"></a>

## proj_coordoperation_get_param_index

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1466 · prototype

```
int PROJ_DLL proj_coordoperation_get_param_index(PJ_CONTEXT * ctx,const PJ * coordoperation,const char * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-620627"></a>

## proj_coordoperation_get_param

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1470 · prototype

```
int PROJ_DLL proj_coordoperation_get_param(PJ_CONTEXT * ctx,const PJ * coordoperation,int index,const char ** out_name,const char ** out_auth_name,const char ** out_code,double * out_value,const char ** out_value_string,double * out_unit_conv_factor,const char ** out_unit_name,const char ** out_unit_auth_name,const char ** out_unit_code,const char ** out_unit_category)
```

Реализация для этой записи пока не установлена.

<a id="sym-620628"></a>

## proj_coordoperation_get_grid_used_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1484 · prototype

```
int PROJ_DLL proj_coordoperation_get_grid_used_count(PJ_CONTEXT * ctx,const PJ * coordoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-620629"></a>

## proj_coordoperation_get_grid_used

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1487 · prototype

```
int PROJ_DLL proj_coordoperation_get_grid_used(PJ_CONTEXT * ctx,const PJ * coordoperation,int index,const char ** out_short_name,const char ** out_full_name,const char ** out_package_name,const char ** out_url,int * out_direct_download,int * out_open_license,int * out_available)
```

Реализация для этой записи пока не установлена.

<a id="sym-620630"></a>

## proj_coordoperation_get_accuracy

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1498 · prototype

```
double PROJ_DLL proj_coordoperation_get_accuracy(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620631"></a>

## proj_coordoperation_get_towgs84_values

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1501 · prototype

```
int PROJ_DLL proj_coordoperation_get_towgs84_values(PJ_CONTEXT * ctx,const PJ * coordoperation,double * out_values,int value_count,int emit_error_if_incompatible)
```

Реализация для этой записи пока не установлена.

<a id="sym-620632"></a>

## proj_coordoperation_create_inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1507 · prototype

```
PJ PROJ_DLL * proj_coordoperation_create_inverse(PJ_CONTEXT * ctx,const PJ * obj)
```

Реализация для этой записи пока не установлена.

<a id="sym-620633"></a>

## proj_concatoperation_get_step_count

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1510 · prototype

```
int PROJ_DLL proj_concatoperation_get_step_count(PJ_CONTEXT * ctx,const PJ * concatoperation)
```

Реализация для этой записи пока не установлена.

<a id="sym-620634"></a>

## proj_concatoperation_get_step

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj.h, строка 1513 · prototype

```
PJ PROJ_DLL * proj_concatoperation_get_step(PJ_CONTEXT * ctx,const PJ * concatoperation,int i_step)
```

Реализация для этой записи пока не установлена.

<a id="sym-620635"></a>

## common::UnitOfMeasure::UnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 80 · prototype

```
PROJ_DLL common::UnitOfMeasure::UnitOfMeasure(const std::string & nameIn=std::string (),double toSIIn=1.0,Type typeIn=Type::UNKNOWN,const std::string & codeSpaceIn=std::string (),const std::string & codeIn=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-620636"></a>

## common::UnitOfMeasure::UnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 87 · prototype

```
PROJ_DLL common::UnitOfMeasure::UnitOfMeasure(const UnitOfMeasure & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620637"></a>

## common::UnitOfMeasure::~UnitOfMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 88 · prototype

```
PROJ_DLL common::UnitOfMeasure::~UnitOfMeasure()
```

Реализация для этой записи пока не установлена.

<a id="sym-620638"></a>

## common::UnitOfMeasure::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 89 · prototype

```
PROJ_DLL UnitOfMeasure & common::UnitOfMeasure::operator =(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620639"></a>

## common::UnitOfMeasure::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 90 · prototype

```
PROJ_DLL UnitOfMeasure & common::UnitOfMeasure::operator =(UnitOfMeasure && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620640"></a>

## common::UnitOfMeasure::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 91 · prototype

```
PROJ_INTERNAL UnitOfMeasureNNPtr common::UnitOfMeasure::create(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620641"></a>

## common::UnitOfMeasure::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 94 · prototype

```
PROJ_DLL const std::string & common::UnitOfMeasure::name()
```

Реализация для этой записи пока не установлена.

<a id="sym-620642"></a>

## common::UnitOfMeasure::conversionToSI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 95 · prototype

```
PROJ_DLL double common::UnitOfMeasure::conversionToSI()
```

Реализация для этой записи пока не установлена.

<a id="sym-620643"></a>

## common::UnitOfMeasure::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 96 · prototype

```
PROJ_DLL Type common::UnitOfMeasure::type()
```

Реализация для этой записи пока не установлена.

<a id="sym-620644"></a>

## common::UnitOfMeasure::codeSpace

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 98 · prototype

```
PROJ_DLL const std::string & common::UnitOfMeasure::codeSpace()
```

Реализация для этой записи пока не установлена.

<a id="sym-620645"></a>

## common::UnitOfMeasure::code

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 99 · prototype

```
PROJ_DLL const std::string & common::UnitOfMeasure::code()
```

Реализация для этой записи пока не установлена.

<a id="sym-620646"></a>

## common::UnitOfMeasure::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 101 · prototype

```
PROJ_DLL bool common::UnitOfMeasure::operator ==(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620647"></a>

## common::UnitOfMeasure::operator !=

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 102 · prototype

```
PROJ_DLL bool common::UnitOfMeasure::operator !=(const UnitOfMeasure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620648"></a>

## common::UnitOfMeasure::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 105 · prototype

```
PROJ_INTERNAL void common::UnitOfMeasure::_exportToWKT(io::WKTFormatter * formatter,const std::string & unitType=std::string ()) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620649"></a>

## common::UnitOfMeasure::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 109 · prototype

```
PROJ_INTERNAL void common::UnitOfMeasure::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620650"></a>

## common::UnitOfMeasure::exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 112 · prototype

```
PROJ_INTERNAL std::string common::UnitOfMeasure::exportToPROJString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620651"></a>

## common::UnitOfMeasure::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 115 · prototype

```
PROJ_INTERNAL bool common::UnitOfMeasure::_isEquivalentTo(const UnitOfMeasure & other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620652"></a>

## common::Measure::Measure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 152 · prototype

```
PROJ_DLL common::Measure::Measure(double valueIn=0.0,const UnitOfMeasure & unitIn=UnitOfMeasure ())
```

Комментарий исходника

```
cppcheck-suppress noExplicitConstructor
```

<a id="sym-620653"></a>

## common::Measure::Measure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 156 · prototype

```
PROJ_DLL common::Measure::Measure(const Measure & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620654"></a>

## common::Measure::~Measure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 157 · prototype

```
PROJ_DLL common::Measure::~Measure()
```

Реализация для этой записи пока не установлена.

<a id="sym-620655"></a>

## common::Measure::unit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 160 · prototype

```
PROJ_DLL const UnitOfMeasure & common::Measure::unit()
```

Реализация для этой записи пока не установлена.

<a id="sym-620656"></a>

## common::Measure::getSIValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 161 · prototype

```
PROJ_DLL double common::Measure::getSIValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-620657"></a>

## common::Measure::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 162 · prototype

```
PROJ_DLL double common::Measure::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-620658"></a>

## common::Measure::convertToUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 165 · prototype

```
PROJ_DLL double common::Measure::convertToUnit(const UnitOfMeasure & otherUnit)
```

Реализация для этой записи пока не установлена.

<a id="sym-620659"></a>

## common::Measure::operator ==

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 167 · prototype

```
PROJ_DLL bool common::Measure::operator ==(const Measure & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620660"></a>

## common::Measure::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 173 · prototype

```
PROJ_INTERNAL bool common::Measure::_isEquivalentTo(const Measure & other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,double maxRelativeError=DEFAULT_MAX_REL_ERROR) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620661"></a>

## common::Measure::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 180 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Measure & common::Measure::operator =(const Measure &)
```

Явное объявление · строки 180–180

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620662"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 188 · prototype

```
PROJ_DLL common::Scale::Scale(double valueIn=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-620663"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 189 · prototype

```
PROJ_DLL common::Scale::Scale(double valueIn,const UnitOfMeasure & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620664"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 192 · function

```
common::Scale::Scale(const Measure & other)
```

AST · строки 192–192

```
192 Инициализирует — : Scale(other.value(), other.unit())
192 Пустое тело функции.
```

<a id="sym-620665"></a>

## common::Scale::Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 193 · prototype

```
PROJ_DLL common::Scale::Scale(const Scale & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620666"></a>

## common::Scale::~Scale

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 194 · prototype

```
PROJ_DLL common::Scale::~Scale()
```

Реализация для этой записи пока не установлена.

<a id="sym-620667"></a>

## common::Scale::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 198 · prototype

```
common::Scale::PROJ_FRIEND_OPTIONAL(Scale)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-620668"></a>

## common::Scale::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 199 · prototype

```
Scale & common::Scale::operator =(const Scale &)
```

Явное объявление · строки 199–199

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620669"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 207 · prototype

```
PROJ_DLL common::Angle::Angle(double valueIn=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-620670"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 208 · prototype

```
PROJ_DLL common::Angle::Angle(double valueIn,const UnitOfMeasure & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620671"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 211 · function

```
common::Angle::Angle(const Measure & other)
```

AST · строки 211–211

```
211 Инициализирует — : Angle(other.value(), other.unit())
211 Пустое тело функции.
```

<a id="sym-620672"></a>

## common::Angle::Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 212 · prototype

```
PROJ_DLL common::Angle::Angle(const Angle & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620673"></a>

## common::Angle::~Angle

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 213 · prototype

```
PROJ_DLL common::Angle::~Angle()
```

Реализация для этой записи пока не установлена.

<a id="sym-620674"></a>

## common::Angle::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 217 · prototype

```
common::Angle::PROJ_FRIEND_OPTIONAL(Angle)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-620675"></a>

## common::Angle::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 218 · prototype

```
Angle & common::Angle::operator =(const Angle &)
```

Явное объявление · строки 218–218

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620676"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 226 · prototype

```
PROJ_DLL common::Length::Length(double valueIn=0.0)
```

Реализация для этой записи пока не установлена.

<a id="sym-620677"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 227 · prototype

```
PROJ_DLL common::Length::Length(double valueIn,const UnitOfMeasure & unitIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620678"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 230 · function

```
common::Length::Length(const Measure & other)
```

AST · строки 230–231

```
231 Инициализирует — : Length(other.value(), other.unit())
231 Пустое тело функции.
```

<a id="sym-620679"></a>

## common::Length::Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 232 · prototype

```
PROJ_DLL common::Length::Length(const Length & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620680"></a>

## common::Length::~Length

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 233 · prototype

```
PROJ_DLL common::Length::~Length()
```

Реализация для этой записи пока не установлена.

<a id="sym-620681"></a>

## common::Length::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 237 · prototype

```
common::Length::PROJ_FRIEND_OPTIONAL(Length)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-620682"></a>

## common::Length::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 238 · prototype

```
Length & common::Length::operator =(const Length &)
```

Явное объявление · строки 238–238

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620683"></a>

## common::DateTime::DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 248 · prototype

```
PROJ_DLL common::DateTime::DateTime(const DateTime & other)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620684"></a>

## common::DateTime::~DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 249 · prototype

```
PROJ_DLL common::DateTime::~DateTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-620685"></a>

## common::DateTime::isISO_8601

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 252 · prototype

```
PROJ_DLL bool common::DateTime::isISO_8601() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620686"></a>

## common::DateTime::toString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 253 · prototype

```
PROJ_DLL std::string common::DateTime::toString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620687"></a>

## common::DateTime::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 256 · prototype

```
PROJ_DLL DateTime common::DateTime::create(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-620688"></a>

## common::DateTime::DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 259 · prototype

```
common::DateTime::DateTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-620689"></a>

## common::DateTime::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 260 · prototype

```
common::DateTime::PROJ_FRIEND_OPTIONAL(DateTime)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-620690"></a>

## common::DateTime::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 261 · prototype

```
DateTime & common::DateTime::operator =(const DateTime & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620691"></a>

## common::DateTime::DateTime

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 264 · prototype

```
common::DateTime::DateTime(const std::string & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-620692"></a>

## common::DataEpoch::DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 275 · prototype

```
PROJ_DLL common::DataEpoch::DataEpoch(const Measure & coordinateEpochIn)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620693"></a>

## common::DataEpoch::DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 276 · prototype

```
PROJ_DLL common::DataEpoch::DataEpoch(const DataEpoch & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620694"></a>

## common::DataEpoch::~DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 277 · prototype

```
PROJ_DLL common::DataEpoch::~DataEpoch()
```

Реализация для этой записи пока не установлена.

<a id="sym-620695"></a>

## common::DataEpoch::coordinateEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 280 · prototype

```
PROJ_DLL const Measure & common::DataEpoch::coordinateEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620696"></a>

## common::DataEpoch::DataEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 283 · prototype

```
common::DataEpoch::DataEpoch()
```

Реализация для этой записи пока не установлена.

<a id="sym-620697"></a>

## common::DataEpoch::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 284 · prototype

```
common::DataEpoch::PROJ_FRIEND_OPTIONAL(DataEpoch)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-620698"></a>

## common::DataEpoch::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 287 · prototype

```
DataEpoch & common::DataEpoch::operator =(const DataEpoch & other)
```

Явное объявление · строки 287–287

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620699"></a>

## common::IdentifiedObject::~IdentifiedObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 309 · prototype

```
PROJ_DLL common::IdentifiedObject::~IdentifiedObject()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620700"></a>

## common::IdentifiedObject::name

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 319 · prototype

```
PROJ_DLL const metadata::IdentifierNNPtr & common::IdentifiedObject::name()
```

Комментарий исходника

```
in practice only name().description() is used
```

<a id="sym-620701"></a>

## common::IdentifiedObject::nameStr

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 320 · prototype

```
PROJ_DLL const std::string & common::IdentifiedObject::nameStr()
```

Реализация для этой записи пока не установлена.

<a id="sym-620702"></a>

## common::IdentifiedObject::identifiers

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 322 · prototype

```
PROJ_DLL const std::vector<metadata::IdentifierNNPtr> & common::IdentifiedObject::identifiers()
```

Реализация для этой записи пока не установлена.

<a id="sym-620703"></a>

## common::IdentifiedObject::aliases

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 324 · prototype

```
PROJ_DLL const std::vector<util::GenericNameNNPtr> & common::IdentifiedObject::aliases()
```

Реализация для этой записи пока не установлена.

<a id="sym-620704"></a>

## common::IdentifiedObject::remarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 325 · prototype

```
PROJ_DLL const std::string & common::IdentifiedObject::remarks()
```

Реализация для этой записи пока не установлена.

<a id="sym-620705"></a>

## common::IdentifiedObject::isDeprecated

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 328 · prototype

```
PROJ_DLL bool common::IdentifiedObject::isDeprecated()
```

Комментарий исходника

```
from Apache SIS AbstractIdentifiedObject
```

<a id="sym-620706"></a>

## common::IdentifiedObject::alias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 331 · prototype

```
PROJ_DLL std::string common::IdentifiedObject::alias()
```

Комментарий исходника

```
Non-standard
```

<a id="sym-620707"></a>

## common::IdentifiedObject::getEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 332 · prototype

```
PROJ_DLL int common::IdentifiedObject::getEPSGCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-620708"></a>

## common::IdentifiedObject::formatID

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 339 · prototype

```
PROJ_INTERNAL void common::IdentifiedObject::formatID(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620709"></a>

## common::IdentifiedObject::formatRemarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 341 · prototype

```
PROJ_INTERNAL void common::IdentifiedObject::formatRemarks(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620710"></a>

## common::IdentifiedObject::formatRemarks

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 343 · prototype

```
PROJ_INTERNAL void common::IdentifiedObject::formatRemarks(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620711"></a>

## common::IdentifiedObject::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 345 · prototype

```
PROJ_INTERNAL bool common::IdentifiedObject::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620712"></a>

## common::IdentifiedObject::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 351 · prototype

```
PROJ_INTERNAL bool common::IdentifiedObject::_isEquivalentTo(const IdentifiedObject * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-620713"></a>

## common::IdentifiedObject::PROJ_FRIEND_OPTIONAL

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 359 · prototype

```
common::IdentifiedObject::PROJ_FRIEND_OPTIONAL(IdentifiedObject)
```

[Одноимённые определения макроса](macros.md#macro-1659)

<a id="sym-620714"></a>

## common::IdentifiedObject::IdentifiedObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 361 · prototype

```
INLINED_MAKE_SHARED common::IdentifiedObject::IdentifiedObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-620715"></a>

## common::IdentifiedObject::IdentifiedObject

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 362 · prototype

```
common::IdentifiedObject::IdentifiedObject(const IdentifiedObject & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620716"></a>

## common::IdentifiedObject::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 364 · prototype

```
void common::IdentifiedObject::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620717"></a>

## common::IdentifiedObject::hasEquivalentNameToUsingAlias

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 367 · prototype

```
bool common::IdentifiedObject::hasEquivalentNameToUsingAlias(const IdentifiedObject * other,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620718"></a>

## common::IdentifiedObject::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 373 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA IdentifiedObject & common::IdentifiedObject::operator =(const IdentifiedObject & other)
```

Явное объявление · строки 373–373

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620719"></a>

## common::ObjectDomain::~ObjectDomain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 392 · prototype

```
PROJ_DLL common::ObjectDomain::~ObjectDomain()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620720"></a>

## common::ObjectDomain::scope

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 398 · prototype

```
PROJ_DLL const util::optional<std::string> & common::ObjectDomain::scope()
```

Комментарий исходника

```
In ISO_19111:2018, scope and domain are compulsory, but in WKT2:2015,
they
are not necessarily both specified
```

<a id="sym-620721"></a>

## common::ObjectDomain::domainOfValidity

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 399 · prototype

```
PROJ_DLL const metadata::ExtentPtr & common::ObjectDomain::domainOfValidity()
```

Реализация для этой записи пока не установлена.

<a id="sym-620722"></a>

## common::ObjectDomain::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 402 · prototype

```
PROJ_DLL ObjectDomainNNPtr common::ObjectDomain::create(const util::optional<std::string> & scopeIn,const metadata::ExtentPtr & extent)
```

Реализация для этой записи пока не установлена.

<a id="sym-620723"></a>

## common::ObjectDomain::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 411 · prototype

```
PROJ_INTERNAL void common::ObjectDomain::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620724"></a>

## common::ObjectDomain::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 414 · prototype

```
bool common::ObjectDomain::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620725"></a>

## common::ObjectDomain::ObjectDomain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 423 · prototype

```
common::ObjectDomain::ObjectDomain(const util::optional<std::string> & scopeIn,const metadata::ExtentPtr & extent)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620726"></a>

## common::ObjectDomain::ObjectDomain

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 427 · prototype

```
common::ObjectDomain::ObjectDomain(const ObjectDomain & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620727"></a>

## common::ObjectDomain::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 432 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ObjectDomain & common::ObjectDomain::operator =(const ObjectDomain & other)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620728"></a>

## common::ObjectUsage::~ObjectUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 450 · prototype

```
PROJ_DLL common::ObjectUsage::~ObjectUsage()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620729"></a>

## common::ObjectUsage::domains

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 453 · prototype

```
PROJ_DLL const std::vector<ObjectDomainNNPtr> & common::ObjectUsage::domains()
```

Реализация для этой записи пока не установлена.

<a id="sym-620730"></a>

## common::ObjectUsage::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 461 · prototype

```
bool common::ObjectUsage::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620731"></a>

## common::ObjectUsage::ObjectUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 469 · prototype

```
common::ObjectUsage::ObjectUsage()
```

Реализация для этой записи пока не установлена.

<a id="sym-620732"></a>

## common::ObjectUsage::ObjectUsage

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 470 · prototype

```
common::ObjectUsage::ObjectUsage(const ObjectUsage & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620733"></a>

## common::ObjectUsage::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 471 · prototype

```
void common::ObjectUsage::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620734"></a>

## common::ObjectUsage::baseExportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 474 · prototype

```
void common::ObjectUsage::baseExportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620735"></a>

## common::ObjectUsage::baseExportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 477 · prototype

```
void common::ObjectUsage::baseExportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620736"></a>

## common::ObjectUsage::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/common.hpp, строка 482 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ObjectUsage & common::ObjectUsage::operator =(const ObjectUsage & other)
```

Явное объявление · строки 482–482

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620737"></a>

## operation::GridDescription::operator <

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 77 · function

```
bool operation::GridDescription::operator <(const GridDescription & other) const
```

Результат определяет оператор < для левого операнда shortName и правого операнда other.shortName.

AST · строки 77–79

```
78 Возвращает shortName < other.shortName
```

<a id="sym-620738"></a>

## operation::GridDescription::GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 81 · prototype

```
PROJ_DLL operation::GridDescription::GridDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-620739"></a>

## operation::GridDescription::~GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 82 · prototype

```
PROJ_DLL operation::GridDescription::~GridDescription()
```

Реализация для этой записи пока не установлена.

<a id="sym-620740"></a>

## operation::GridDescription::GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 83 · prototype

```
PROJ_DLL operation::GridDescription::GridDescription(const GridDescription &)
```

Реализация для этой записи пока не установлена.

<a id="sym-620741"></a>

## operation::GridDescription::GridDescription

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 84 · prototype

```
PROJ_DLL operation::GridDescription::GridDescription(GridDescription &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-620742"></a>

## operation::CoordinateOperation::~CoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 129 · prototype

```
PROJ_DLL operation::CoordinateOperation::~CoordinateOperation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620743"></a>

## operation::CoordinateOperation::operationVersion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 132 · prototype

```
PROJ_DLL const util::optional<std::string> & operation::CoordinateOperation::operationVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620744"></a>

## operation::CoordinateOperation::coordinateOperationAccuracies

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 134 · prototype

```
PROJ_DLL const std::vector<metadata::PositionalAccuracyNNPtr> & operation::CoordinateOperation::coordinateOperationAccuracies() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620745"></a>

## operation::CoordinateOperation::sourceCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 136 · prototype

```
PROJ_DLL const crs::CRSPtr operation::CoordinateOperation::sourceCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620746"></a>

## operation::CoordinateOperation::targetCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 137 · prototype

```
PROJ_DLL const crs::CRSPtr operation::CoordinateOperation::targetCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620747"></a>

## operation::CoordinateOperation::interpolationCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 138 · prototype

```
PROJ_DLL const crs::CRSPtr & operation::CoordinateOperation::interpolationCRS() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620748"></a>

## operation::CoordinateOperation::sourceCoordinateEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 140 · prototype

```
PROJ_DLL const util::optional<common::DataEpoch> & operation::CoordinateOperation::sourceCoordinateEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620749"></a>

## operation::CoordinateOperation::targetCoordinateEpoch

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 142 · prototype

```
PROJ_DLL const util::optional<common::DataEpoch> & operation::CoordinateOperation::targetCoordinateEpoch() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620750"></a>

## operation::CoordinateOperation::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 149 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::CoordinateOperation::inverse() const
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620751"></a>

## operation::CoordinateOperation::gridsNeeded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 153 · prototype

```
PROJ_DLL std::set<GridDescription> operation::CoordinateOperation::gridsNeeded(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620752"></a>

## operation::CoordinateOperation::isPROJInstantiable

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 157 · prototype

```
PROJ_DLL bool operation::CoordinateOperation::isPROJInstantiable(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620753"></a>

## operation::CoordinateOperation::hasBallparkTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 160 · prototype

```
PROJ_DLL bool operation::CoordinateOperation::hasBallparkTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620754"></a>

## operation::CoordinateOperation::normalizeForVisualization

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 164 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::CoordinateOperation::normalizeForVisualization() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620755"></a>

## operation::CoordinateOperation::CoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 173 · prototype

```
PROJ_INTERNAL operation::CoordinateOperation::CoordinateOperation()
```

Реализация для этой записи пока не установлена.

<a id="sym-620756"></a>

## operation::CoordinateOperation::CoordinateOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 174 · prototype

```
PROJ_INTERNAL operation::CoordinateOperation::CoordinateOperation(const CoordinateOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620757"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 176 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(crs::DerivedCRS)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620758"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 177 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(io::AuthorityFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620759"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 178 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(CoordinateOperationFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620760"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 179 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(ConcatenatedOperation)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620761"></a>

## operation::CoordinateOperation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 180 · prototype

```
operation::CoordinateOperation::PROJ_FRIEND(io::WKTParser)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620762"></a>

## operation::CoordinateOperation::setWeakSourceTargetCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 182 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setWeakSourceTargetCRS(std::weak_ptr<crs::CRS> sourceCRSIn,std::weak_ptr<crs::CRS> targetCRSIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620763"></a>

## operation::CoordinateOperation::setCRSs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 184 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setCRSs(const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620764"></a>

## operation::CoordinateOperation::setInterpolationCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 188 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setInterpolationCRS(const crs::CRSPtr & interpolationCRSIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620765"></a>

## operation::CoordinateOperation::setCRSs

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 189 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setCRSs(const CoordinateOperation * in,bool inverseSourceTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-620766"></a>

## operation::CoordinateOperation::setAccuracies

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 192 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setAccuracies(const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620767"></a>

## operation::CoordinateOperation::setHasBallparkTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 194 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setHasBallparkTransformation(bool b)
```

Реализация для этой записи пока не установлена.

<a id="sym-620768"></a>

## operation::CoordinateOperation::setProperties

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 197 · prototype

```
PROJ_INTERNAL void operation::CoordinateOperation::setProperties(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620769"></a>

## operation::CoordinateOperation::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 200 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::CoordinateOperation::_shallowClone() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620770"></a>

## operation::CoordinateOperation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 204 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA CoordinateOperation & operation::CoordinateOperation::operator =(const CoordinateOperation & other)
```

Явное объявление · строки 204–204

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620771"></a>

## operation::GeneralOperationParameter::~GeneralOperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 217 · prototype

```
PROJ_DLL operation::GeneralOperationParameter::~GeneralOperationParameter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620772"></a>

## operation::GeneralOperationParameter::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 221 · prototype

```
PROJ_INTERNAL bool operation::GeneralOperationParameter::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620773"></a>

## operation::GeneralOperationParameter::GeneralOperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 229 · prototype

```
PROJ_INTERNAL operation::GeneralOperationParameter::GeneralOperationParameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-620774"></a>

## operation::GeneralOperationParameter::GeneralOperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 231 · prototype

```
PROJ_INTERNAL operation::GeneralOperationParameter::GeneralOperationParameter(const GeneralOperationParameter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620775"></a>

## operation::GeneralOperationParameter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 236 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeneralOperationParameter & operation::GeneralOperationParameter::operator =(const GeneralOperationParameter & other)
```

Явное объявление · строки 236–236

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620776"></a>

## operation::OperationParameter::~OperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 262 · prototype

```
PROJ_DLL operation::OperationParameter::~OperationParameter()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620777"></a>

## operation::OperationParameter::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 266 · prototype

```
PROJ_INTERNAL bool operation::OperationParameter::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620778"></a>

## operation::OperationParameter::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 275 · prototype

```
PROJ_DLL OperationParameterNNPtr operation::OperationParameter::create(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620779"></a>

## operation::OperationParameter::getEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 277 · prototype

```
PROJ_DLL int operation::OperationParameter::getEPSGCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-620780"></a>

## operation::OperationParameter::getNameForEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 279 · prototype

```
PROJ_DLL const char * operation::OperationParameter::getNameForEPSGCode(int epsg_code)
```

Реализация для этой записи пока не установлена.

<a id="sym-620781"></a>

## operation::OperationParameter::OperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 282 · prototype

```
PROJ_INTERNAL operation::OperationParameter::OperationParameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-620782"></a>

## operation::OperationParameter::OperationParameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 283 · prototype

```
PROJ_INTERNAL operation::OperationParameter::OperationParameter(const OperationParameter & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620783"></a>

## operation::OperationParameter::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 288 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA OperationParameter & operation::OperationParameter::operator =(const OperationParameter & other)
```

Явное объявление · строки 288–288

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620784"></a>

## operation::OperationParameter::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 291 · prototype

```
PROJ_INTERNAL void operation::OperationParameter::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
cppcheck-suppress functionStatic
```

<a id="sym-620785"></a>

## operation::GeneralParameterValue::~GeneralParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 312 · prototype

```
PROJ_DLL operation::GeneralParameterValue::~GeneralParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620786"></a>

## operation::GeneralParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 314 · prototype

```
PROJ_INTERNAL void operation::GeneralParameterValue::_exportToWKT(io::WKTFormatter * formatter) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620787"></a>

## operation::GeneralParameterValue::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 317 · prototype

```
PROJ_INTERNAL void operation::GeneralParameterValue::_exportToJSON(io::JSONFormatter * formatter) const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620788"></a>

## operation::GeneralParameterValue::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 320 · prototype

```
PROJ_INTERNAL bool operation::GeneralParameterValue::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620789"></a>

## operation::GeneralParameterValue::GeneralParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 329 · prototype

```
PROJ_INTERNAL operation::GeneralParameterValue::GeneralParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620790"></a>

## operation::GeneralParameterValue::GeneralParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 330 · prototype

```
PROJ_INTERNAL operation::GeneralParameterValue::GeneralParameterValue(const GeneralParameterValue & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620791"></a>

## operation::GeneralParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 334 · prototype

```
PROJ_INTERNAL void operation::GeneralParameterValue::_exportToWKT(io::WKTFormatter * formatter,const MethodMapping * mapping) const
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-620792"></a>

## operation::GeneralParameterValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 342 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA GeneralParameterValue & operation::GeneralParameterValue::operator =(const GeneralParameterValue & other)
```

Явное объявление · строки 342–342

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620793"></a>

## operation::ParameterValue::~ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 383 · prototype

```
PROJ_DLL operation::ParameterValue::~ParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620794"></a>

## operation::ParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 385 · prototype

```
PROJ_INTERNAL void operation::ParameterValue::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620795"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 390 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(const common::Measure & measureIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620796"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 391 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(const char * stringValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620797"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 393 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(const std::string & stringValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620798"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 394 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(int integerValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620799"></a>

## operation::ParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 395 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::create(bool booleanValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620800"></a>

## operation::ParameterValue::createFilename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 397 · prototype

```
PROJ_DLL ParameterValueNNPtr operation::ParameterValue::createFilename(const std::string & stringValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620801"></a>

## operation::ParameterValue::type

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 399 · prototype

```
PROJ_DLL const Type & operation::ParameterValue::type()
```

Реализация для этой записи пока не установлена.

<a id="sym-620802"></a>

## operation::ParameterValue::value

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 400 · prototype

```
PROJ_DLL const common::Measure & operation::ParameterValue::value()
```

Реализация для этой записи пока не установлена.

<a id="sym-620803"></a>

## operation::ParameterValue::stringValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 401 · prototype

```
PROJ_DLL const std::string & operation::ParameterValue::stringValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-620804"></a>

## operation::ParameterValue::valueFile

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 402 · prototype

```
PROJ_DLL const std::string & operation::ParameterValue::valueFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-620805"></a>

## operation::ParameterValue::integerValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 403 · prototype

```
PROJ_DLL int operation::ParameterValue::integerValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-620806"></a>

## operation::ParameterValue::booleanValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 404 · prototype

```
PROJ_DLL bool operation::ParameterValue::booleanValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-620807"></a>

## operation::ParameterValue::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 407 · prototype

```
PROJ_INTERNAL bool operation::ParameterValue::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620808"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 415 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(const common::Measure & measureIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620809"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 416 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(const std::string & stringValueIn,Type typeIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620810"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 418 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(int integerValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620811"></a>

## operation::ParameterValue::ParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 419 · prototype

```
PROJ_INTERNAL operation::ParameterValue::ParameterValue(bool booleanValueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620812"></a>

## operation::ParameterValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 423 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA ParameterValue & operation::ParameterValue::operator =(const ParameterValue & other)
```

Явное объявление · строки 423–423

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620813"></a>

## operation::OperationParameterValue::~OperationParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 445 · prototype

```
PROJ_DLL operation::OperationParameterValue::~OperationParameterValue()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620814"></a>

## operation::OperationParameterValue::parameter

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 448 · prototype

```
PROJ_DLL const OperationParameterNNPtr & operation::OperationParameterValue::parameter()
```

Реализация для этой записи пока не установлена.

<a id="sym-620815"></a>

## operation::OperationParameterValue::parameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 449 · prototype

```
PROJ_DLL const ParameterValueNNPtr & operation::OperationParameterValue::parameterValue()
```

Реализация для этой записи пока не установлена.

<a id="sym-620816"></a>

## operation::OperationParameterValue::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 452 · prototype

```
PROJ_DLL OperationParameterValueNNPtr operation::OperationParameterValue::create(const OperationParameterNNPtr & parameterIn,const ParameterValueNNPtr & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620817"></a>

## operation::OperationParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 462 · prototype

```
PROJ_INTERNAL void operation::OperationParameterValue::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620818"></a>

## operation::OperationParameterValue::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 465 · prototype

```
PROJ_INTERNAL void operation::OperationParameterValue::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620819"></a>

## operation::OperationParameterValue::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 468 · prototype

```
PROJ_INTERNAL bool operation::OperationParameterValue::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620820"></a>

## operation::OperationParameterValue::OperationParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 477 · prototype

```
PROJ_INTERNAL operation::OperationParameterValue::OperationParameterValue(const OperationParameterNNPtr & parameterIn,const ParameterValueNNPtr & valueIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620821"></a>

## operation::OperationParameterValue::OperationParameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 479 · prototype

```
PROJ_INTERNAL operation::OperationParameterValue::OperationParameterValue(const OperationParameterValue & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620822"></a>

## operation::OperationParameterValue::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 482 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL void operation::OperationParameterValue::_exportToWKT(io::WKTFormatter * formatter,const MethodMapping * mapping) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620823"></a>

## operation::OperationParameterValue::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 489 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA OperationParameterValue & operation::OperationParameterValue::operator =(const OperationParameterValue & other)
```

Явное объявление · строки 489–489

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620824"></a>

## operation::OperationMethod::~OperationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 512 · prototype

```
PROJ_DLL operation::OperationMethod::~OperationMethod()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620825"></a>

## operation::OperationMethod::formula

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 515 · prototype

```
PROJ_DLL const util::optional<std::string> & operation::OperationMethod::formula()
```

Реализация для этой записи пока не установлена.

<a id="sym-620826"></a>

## operation::OperationMethod::formulaCitation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 517 · prototype

```
PROJ_DLL const util::optional<metadata::Citation> & operation::OperationMethod::formulaCitation()
```

Реализация для этой записи пока не установлена.

<a id="sym-620827"></a>

## operation::OperationMethod::parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 519 · prototype

```
PROJ_DLL const std::vector<GeneralOperationParameterNNPtr> & operation::OperationMethod::parameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-620828"></a>

## operation::OperationMethod::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 522 · prototype

```
PROJ_DLL OperationMethodNNPtr operation::OperationMethod::create(const util::PropertyMap & properties,const std::vector<GeneralOperationParameterNNPtr> & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-620829"></a>

## operation::OperationMethod::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 526 · prototype

```
PROJ_DLL OperationMethodNNPtr operation::OperationMethod::create(const util::PropertyMap & properties,const std::vector<OperationParameterNNPtr> & parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-620830"></a>

## operation::OperationMethod::getEPSGCode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 529 · prototype

```
PROJ_DLL int operation::OperationMethod::getEPSGCode()
```

Реализация для этой записи пока не установлена.

<a id="sym-620831"></a>

## operation::OperationMethod::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 532 · prototype

```
PROJ_INTERNAL void operation::OperationMethod::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620832"></a>

## operation::OperationMethod::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 535 · prototype

```
PROJ_INTERNAL void operation::OperationMethod::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620833"></a>

## operation::OperationMethod::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 538 · prototype

```
PROJ_INTERNAL bool operation::OperationMethod::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620834"></a>

## operation::OperationMethod::OperationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 546 · prototype

```
PROJ_INTERNAL operation::OperationMethod::OperationMethod()
```

Реализация для этой записи пока не установлена.

<a id="sym-620835"></a>

## operation::OperationMethod::OperationMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 547 · prototype

```
PROJ_INTERNAL operation::OperationMethod::OperationMethod(const OperationMethod & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620836"></a>

## operation::OperationMethod::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 553 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA OperationMethod & operation::OperationMethod::operator =(const OperationMethod & other)
```

Явное объявление · строки 553–553

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620837"></a>

## operation::InvalidOperation::InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 564 · prototype

```
PROJ_INTERNAL operation::InvalidOperation::InvalidOperation(const char * message)
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620838"></a>

## operation::InvalidOperation::InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 565 · prototype

```
PROJ_INTERNAL operation::InvalidOperation::InvalidOperation(const std::string & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-620839"></a>

## operation::InvalidOperation::InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 566 · prototype

```
PROJ_DLL operation::InvalidOperation::InvalidOperation(const InvalidOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620840"></a>

## operation::InvalidOperation::~InvalidOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 567 · prototype

```
PROJ_DLL operation::InvalidOperation::~InvalidOperation()
```

Реализация для этой записи пока не установлена.

<a id="sym-620841"></a>

## operation::SingleOperation::~SingleOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 587 · prototype

```
PROJ_DLL operation::SingleOperation::~SingleOperation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620842"></a>

## operation::SingleOperation::parameterValues

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 591 · prototype

```
PROJ_DLL const std::vector<GeneralParameterValueNNPtr> & operation::SingleOperation::parameterValues()
```

Реализация для этой записи пока не установлена.

<a id="sym-620843"></a>

## operation::SingleOperation::method

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 592 · prototype

```
PROJ_DLL const OperationMethodNNPtr & operation::SingleOperation::method()
```

Реализация для этой записи пока не установлена.

<a id="sym-620844"></a>

## operation::SingleOperation::parameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 595 · prototype

```
PROJ_DLL const ParameterValuePtr & operation::SingleOperation::parameterValue(const std::string & paramName,int epsg_code=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620845"></a>

## operation::SingleOperation::parameterValue

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 599 · prototype

```
PROJ_DLL const ParameterValuePtr & operation::SingleOperation::parameterValue(int epsg_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620846"></a>

## operation::SingleOperation::parameterValueMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 602 · prototype

```
PROJ_DLL const common::Measure & operation::SingleOperation::parameterValueMeasure(const std::string & paramName,int epsg_code=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620847"></a>

## operation::SingleOperation::parameterValueMeasure

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 606 · prototype

```
PROJ_DLL const common::Measure & operation::SingleOperation::parameterValueMeasure(int epsg_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620848"></a>

## operation::SingleOperation::createPROJBased

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 608 · prototype

```
PROJ_DLL SingleOperationNNPtr operation::SingleOperation::createPROJBased(const util::PropertyMap & properties,const std::string & PROJString,const crs::CRSPtr & sourceCRS,const crs::CRSPtr & targetCRS,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies=std::vector<metadata::PositionalAccuracyNNPtr> ())
```

Реализация для этой записи пока не установлена.

<a id="sym-620849"></a>

## operation::SingleOperation::gridsNeeded

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 615 · prototype

```
PROJ_DLL std::set<GridDescription> operation::SingleOperation::gridsNeeded(const io::DatabaseContextPtr & databaseContext,bool considerKnownGridsAsAvailable) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620850"></a>

## operation::SingleOperation::validateParameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 618 · prototype

```
PROJ_DLL std::list<std::string> operation::SingleOperation::validateParameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620851"></a>

## operation::SingleOperation::substitutePROJAlternativeGridNames

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 620 · prototype

```
PROJ_DLL TransformationNNPtr operation::SingleOperation::substitutePROJAlternativeGridNames(io::DatabaseContextNNPtr databaseContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620852"></a>

## operation::SingleOperation::parameterValueNumeric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 631 · prototype

```
PROJ_INTERNAL double operation::SingleOperation::parameterValueNumeric(const char * param_name,const common::UnitOfMeasure & targetUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620853"></a>

## operation::SingleOperation::parameterValueNumericAsSI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 636 · prototype

```
PROJ_INTERNAL double operation::SingleOperation::parameterValueNumericAsSI(int epsg_code) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620854"></a>

## operation::SingleOperation::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 638 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion=util::IComparable::Criterion::STRICT,const io::DatabaseContextPtr & dbContext=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620855"></a>

## operation::SingleOperation::isLongitudeRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 644 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::isLongitudeRotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620856"></a>

## operation::SingleOperation::SingleOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 649 · prototype

```
PROJ_INTERNAL operation::SingleOperation::SingleOperation(const OperationMethodNNPtr & methodIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-620857"></a>

## operation::SingleOperation::SingleOperation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 651 · prototype

```
PROJ_INTERNAL operation::SingleOperation::SingleOperation(const SingleOperation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620858"></a>

## operation::SingleOperation::setParameterValues

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 654 · prototype

```
PROJ_INTERNAL void operation::SingleOperation::setParameterValues(const std::vector<GeneralParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-620859"></a>

## operation::SingleOperation::exportTransformationToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 657 · prototype

```
PROJ_INTERNAL void operation::SingleOperation::exportTransformationToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620860"></a>

## operation::SingleOperation::exportToPROJStringGeneric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 660 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::exportToPROJStringGeneric(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620861"></a>

## operation::SingleOperation::_isEquivalentTo

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 662 · prototype

```
PROJ_INTERNAL bool operation::SingleOperation::_isEquivalentTo(const util::IComparable * other,util::IComparable::Criterion criterion,const io::DatabaseContextPtr & dbContext,bool inOtherDirection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620862"></a>

## operation::SingleOperation::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 669 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA SingleOperation & operation::SingleOperation::operator =(const SingleOperation & other)
```

Явное объявление · строки 669–669

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620863"></a>

## operation::Conversion::~Conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 886 · prototype

```
PROJ_DLL operation::Conversion::~Conversion()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620864"></a>

## operation::Conversion::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 889 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::Conversion::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620865"></a>

## operation::Conversion::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 892 · prototype

```
PROJ_INTERNAL void operation::Conversion::_exportToWKT(io::WKTFormatter * formatter) const
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620866"></a>

## operation::Conversion::isUTM

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 896 · prototype

```
PROJ_DLL bool operation::Conversion::isUTM(int & zone,bool & north) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620867"></a>

## operation::Conversion::identify

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 898 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::identify() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620868"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 901 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & properties,const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-620869"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 907 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & propertiesConversion,const util::PropertyMap & propertiesOperationMethod,const std::vector<OperationParameterNNPtr> & parameters,const std::vector<ParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-620870"></a>

## operation::Conversion::createUTM

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 914 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createUTM(const util::PropertyMap & properties,int zone,bool north)
```

Реализация для этой записи пока не установлена.

<a id="sym-620871"></a>

## operation::Conversion::createTransverseMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 916 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTransverseMercator(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620872"></a>

## operation::Conversion::createGaussSchreiberTransverseMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 922 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGaussSchreiberTransverseMercator(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620873"></a>

## operation::Conversion::createTransverseMercatorSouthOriented

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 928 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTransverseMercatorSouthOriented(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620874"></a>

## operation::Conversion::createTwoPointEquidistant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 935 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTwoPointEquidistant(const util::PropertyMap & properties,const common::Angle & latitudeFirstPoint,const common::Angle & longitudeFirstPoint,const common::Angle & latitudeSecondPoint,const common::Angle & longitudeSeconPoint,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620875"></a>

## operation::Conversion::createTunisiaMappingGrid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 943 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createTunisiaMappingGrid(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620876"></a>

## operation::Conversion::createAlbersEqualArea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 949 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAlbersEqualArea(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-620877"></a>

## operation::Conversion::createLambertConicConformal_1SP

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 957 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_1SP(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620878"></a>

## operation::Conversion::createLambertConicConformal_2SP

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 964 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_2SP(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-620879"></a>

## operation::Conversion::createLambertConicConformal_2SP_Michigan

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 972 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_2SP_Michigan(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin,const common::Scale & ellipsoidScalingFactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-620880"></a>

## operation::Conversion::createLambertConicConformal_2SP_Belgium

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 982 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertConicConformal_2SP_Belgium(const util::PropertyMap & properties,const common::Angle & latitudeFalseOrigin,const common::Angle & longitudeFalseOrigin,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & eastingFalseOrigin,const common::Length & northingFalseOrigin)
```

Реализация для этой записи пока не установлена.

<a id="sym-620881"></a>

## operation::Conversion::createAzimuthalEquidistant

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 992 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAzimuthalEquidistant(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620882"></a>

## operation::Conversion::createGuamProjection

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 999 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGuamProjection(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620883"></a>

## operation::Conversion::createBonne

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1006 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createBonne(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620884"></a>

## operation::Conversion::createLambertCylindricalEqualAreaSpherical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1012 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertCylindricalEqualAreaSpherical(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620885"></a>

## operation::Conversion::createLambertCylindricalEqualArea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1019 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertCylindricalEqualArea(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620886"></a>

## operation::Conversion::createCassiniSoldner

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1026 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createCassiniSoldner(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620887"></a>

## operation::Conversion::createEquidistantConic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1032 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEquidistantConic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620888"></a>

## operation::Conversion::createEckertI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1041 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620889"></a>

## operation::Conversion::createEckertII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1047 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620890"></a>

## operation::Conversion::createEckertIII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1053 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertIII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620891"></a>

## operation::Conversion::createEckertIV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1059 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertIV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620892"></a>

## operation::Conversion::createEckertV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1065 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620893"></a>

## operation::Conversion::createEckertVI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1071 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEckertVI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620894"></a>

## operation::Conversion::createEquidistantCylindrical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1077 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEquidistantCylindrical(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620895"></a>

## operation::Conversion::createEquidistantCylindricalSpherical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1083 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEquidistantCylindricalSpherical(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620896"></a>

## operation::Conversion::createGall

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1091 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGall(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620897"></a>

## operation::Conversion::createGoodeHomolosine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1097 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGoodeHomolosine(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620898"></a>

## operation::Conversion::createInterruptedGoodeHomolosine

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1103 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createInterruptedGoodeHomolosine(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620899"></a>

## operation::Conversion::createGeostationarySatelliteSweepX

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1108 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeostationarySatelliteSweepX(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & height,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620900"></a>

## operation::Conversion::createGeostationarySatelliteSweepY

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1113 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeostationarySatelliteSweepY(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & height,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620901"></a>

## operation::Conversion::createGnomonic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1118 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGnomonic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620902"></a>

## operation::Conversion::createHotineObliqueMercatorVariantA

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1123 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHotineObliqueMercatorVariantA(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeProjectionCentre,const common::Angle & azimuthInitialLine,const common::Angle & angleFromRectifiedToSkrewGrid,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620903"></a>

## operation::Conversion::createHotineObliqueMercatorVariantB

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1132 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHotineObliqueMercatorVariantB(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeProjectionCentre,const common::Angle & azimuthInitialLine,const common::Angle & angleFromRectifiedToSkrewGrid,const common::Scale & scale,const common::Length & eastingProjectionCentre,const common::Length & northingProjectionCentre)
```

Реализация для этой записи пока не установлена.

<a id="sym-620904"></a>

## operation::Conversion::createHotineObliqueMercatorTwoPointNaturalOrigin

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1143 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHotineObliqueMercatorTwoPointNaturalOrigin(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & latitudePoint1,const common::Angle & longitudePoint1,const common::Angle & latitudePoint2,const common::Angle & longitudePoint2,const common::Scale & scale,const common::Length & eastingProjectionCentre,const common::Length & northingProjectionCentre)
```

Реализация для этой записи пока не установлена.

<a id="sym-620905"></a>

## operation::Conversion::createLabordeObliqueMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1154 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLabordeObliqueMercator(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeProjectionCentre,const common::Angle & azimuthInitialLine,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620906"></a>

## operation::Conversion::createInternationalMapWorldPolyconic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1162 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createInternationalMapWorldPolyconic(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Angle & latitudeFirstParallel,const common::Angle & latitudeSecondParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620907"></a>

## operation::Conversion::createKrovakNorthOriented

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1169 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createKrovakNorthOriented(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeOfOrigin,const common::Angle & colatitudeConeAxis,const common::Angle & latitudePseudoStandardParallel,const common::Scale & scaleFactorPseudoStandardParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620908"></a>

## operation::Conversion::createKrovak

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1180 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createKrovak(const util::PropertyMap & properties,const common::Angle & latitudeProjectionCentre,const common::Angle & longitudeOfOrigin,const common::Angle & colatitudeConeAxis,const common::Angle & latitudePseudoStandardParallel,const common::Scale & scaleFactorPseudoStandardParallel,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620909"></a>

## operation::Conversion::createLambertAzimuthalEqualArea

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1190 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createLambertAzimuthalEqualArea(const util::PropertyMap & properties,const common::Angle & latitudeNatOrigin,const common::Angle & longitudeNatOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620910"></a>

## operation::Conversion::createMillerCylindrical

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1197 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMillerCylindrical(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620911"></a>

## operation::Conversion::createMercatorVariantA

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1202 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMercatorVariantA(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620912"></a>

## operation::Conversion::createMercatorVariantB

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1209 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMercatorVariantB(const util::PropertyMap & properties,const common::Angle & latitudeFirstParallel,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620913"></a>

## operation::Conversion::createPopularVisualisationPseudoMercator

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1215 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPopularVisualisationPseudoMercator(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620914"></a>

## operation::Conversion::createMollweide

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1221 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createMollweide(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620915"></a>

## operation::Conversion::createNewZealandMappingGrid

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1226 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createNewZealandMappingGrid(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620916"></a>

## operation::Conversion::createObliqueStereographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1231 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createObliqueStereographic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620917"></a>

## operation::Conversion::createOrthographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1237 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createOrthographic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620918"></a>

## operation::Conversion::createAmericanPolyconic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1242 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAmericanPolyconic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620919"></a>

## operation::Conversion::createPolarStereographicVariantA

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1247 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPolarStereographicVariantA(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620920"></a>

## operation::Conversion::createPolarStereographicVariantB

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1253 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPolarStereographicVariantB(const util::PropertyMap & properties,const common::Angle & latitudeStandardParallel,const common::Angle & longitudeOfOrigin,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620921"></a>

## operation::Conversion::createRobinson

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1261 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createRobinson(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620922"></a>

## operation::Conversion::createSinusoidal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1267 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createSinusoidal(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620923"></a>

## operation::Conversion::createStereographic

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1272 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createStereographic(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Scale & scale,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620924"></a>

## operation::Conversion::createVanDerGrinten

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1279 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createVanDerGrinten(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620925"></a>

## operation::Conversion::createWagnerI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1285 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620926"></a>

## operation::Conversion::createWagnerII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1291 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620927"></a>

## operation::Conversion::createWagnerIII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1297 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerIII(const util::PropertyMap & properties,const common::Angle & latitudeTrueScale,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620928"></a>

## operation::Conversion::createWagnerIV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1304 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerIV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620929"></a>

## operation::Conversion::createWagnerV

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1310 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerV(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620930"></a>

## operation::Conversion::createWagnerVI

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1316 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerVI(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620931"></a>

## operation::Conversion::createWagnerVII

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1322 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createWagnerVII(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620932"></a>

## operation::Conversion::createQuadrilateralizedSphericalCube

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1327 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createQuadrilateralizedSphericalCube(const util::PropertyMap & properties,const common::Angle & centerLat,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620933"></a>

## operation::Conversion::createSphericalCrossTrackHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1332 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createSphericalCrossTrackHeight(const util::PropertyMap & properties,const common::Angle & pegPointLat,const common::Angle & pegPointLong,const common::Angle & pegPointHeading,const common::Length & pegPointHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-620934"></a>

## operation::Conversion::createEqualEarth

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1338 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createEqualEarth(const util::PropertyMap & properties,const common::Angle & centerLong,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620935"></a>

## operation::Conversion::createVerticalPerspective

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1344 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createVerticalPerspective(const util::PropertyMap & properties,const common::Angle & topoOriginLat,const common::Angle & topoOriginLong,const common::Length & topoOriginHeight,const common::Length & viewPointHeight,const common::Length & falseEasting,const common::Length & falseNorthing)
```

Реализация для этой записи пока не установлена.

<a id="sym-620936"></a>

## operation::Conversion::createPoleRotationGRIBConvention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1352 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPoleRotationGRIBConvention(const util::PropertyMap & properties,const common::Angle & southPoleLatInUnrotatedCRS,const common::Angle & southPoleLongInUnrotatedCRS,const common::Angle & axisRotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-620937"></a>

## operation::Conversion::createPoleRotationNetCDFCFConvention

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1358 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createPoleRotationNetCDFCFConvention(const util::PropertyMap & properties,const common::Angle & gridNorthPoleLatitude,const common::Angle & gridNorthPoleLongitude,const common::Angle & northPoleGridLongitude)
```

Реализация для этой записи пока не установлена.

<a id="sym-620938"></a>

## operation::Conversion::createChangeVerticalUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1365 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createChangeVerticalUnit(const util::PropertyMap & properties,const common::Scale & factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-620939"></a>

## operation::Conversion::createChangeVerticalUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1369 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createChangeVerticalUnit(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620940"></a>

## operation::Conversion::createHeightDepthReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1372 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createHeightDepthReversal(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620941"></a>

## operation::Conversion::createAxisOrderReversal

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1374 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createAxisOrderReversal(bool is3D)
```

Реализация для этой записи пока не установлена.

<a id="sym-620942"></a>

## operation::Conversion::createGeographicGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1377 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographicGeocentric(const util::PropertyMap & properties)
```

Реализация для этой записи пока не установлена.

<a id="sym-620943"></a>

## operation::Conversion::createGeographic2DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1380 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographic2DOffsets(const util::PropertyMap & properties,const common::Angle & offsetLat,const common::Angle & offsetLon)
```

Реализация для этой записи пока не установлена.

<a id="sym-620944"></a>

## operation::Conversion::createGeographic3DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1384 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographic3DOffsets(const util::PropertyMap & properties,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-620945"></a>

## operation::Conversion::createGeographic2DWithHeightOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1388 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createGeographic2DWithHeightOffsets(const util::PropertyMap & properties,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-620946"></a>

## operation::Conversion::createVerticalOffset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1393 · prototype

```
PROJ_DLL ConversionNNPtr operation::Conversion::createVerticalOffset(const util::PropertyMap & properties,const common::Length & offsetHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-620947"></a>

## operation::Conversion::convertToOtherMethod

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1396 · prototype

```
PROJ_DLL ConversionPtr operation::Conversion::convertToOtherMethod(int targetEPSGCode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620948"></a>

## operation::Conversion::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1404 · prototype

```
PROJ_INTERNAL void operation::Conversion::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620949"></a>

## operation::Conversion::getESRIMethodName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1407 · prototype

```
PROJ_INTERNAL const char * operation::Conversion::getESRIMethodName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620950"></a>

## operation::Conversion::getWKT1GDALMethodName

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1409 · prototype

```
PROJ_INTERNAL const char * operation::Conversion::getWKT1GDALMethodName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620951"></a>

## operation::Conversion::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1411 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620952"></a>

## operation::Conversion::alterParametersLinearUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1413 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::alterParametersLinearUnit(const common::UnitOfMeasure & unit,bool convertToNewUnit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620953"></a>

## operation::Conversion::createGeographicGeocentric

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1417 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::createGeographicGeocentric(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-620954"></a>

## operation::Conversion::createGeographicGeocentricLatitude

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1421 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::createGeographicGeocentricLatitude(const crs::CRSNNPtr & sourceCRS,const crs::CRSNNPtr & targetCRS)
```

Реализация для этой записи пока не установлена.

<a id="sym-620955"></a>

## operation::Conversion::Conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1428 · prototype

```
PROJ_INTERNAL operation::Conversion::Conversion(const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-620956"></a>

## operation::Conversion::Conversion

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1430 · prototype

```
PROJ_INTERNAL operation::Conversion::Conversion(const Conversion & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620957"></a>

## operation::Conversion::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1433 · prototype

```
INLINED_MAKE_SHARED operation::Conversion::PROJ_FRIEND(crs::ProjectedCRS)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620958"></a>

## operation::Conversion::addWKTExtensionNode

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1434 · prototype

```
PROJ_INTERNAL bool operation::Conversion::addWKTExtensionNode(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620959"></a>

## operation::Conversion::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1436 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::Conversion::_shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620960"></a>

## operation::Conversion::operator =

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1440 · prototype

```
PROJ_OPAQUE_PRIVATE_DATA Conversion & operation::Conversion::operator =(const Conversion & other)
```

Явное объявление · строки 1440–1440

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-620961"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1443 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & properties,int method_epsg_code,const std::vector<ParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-620962"></a>

## operation::Conversion::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1447 · prototype

```
PROJ_INTERNAL ConversionNNPtr operation::Conversion::create(const util::PropertyMap & properties,const char * method_wkt2_name,const std::vector<ParameterValueNNPtr> & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-620963"></a>

## operation::Transformation::~Transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1470 · prototype

```
PROJ_DLL operation::Transformation::~Transformation()
```

Комментарий исходника

```
! @cond Doxygen_Suppress
```

<a id="sym-620964"></a>

## operation::Transformation::sourceCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1473 · prototype

```
PROJ_DLL const crs::CRSNNPtr & operation::Transformation::sourceCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-620965"></a>

## operation::Transformation::targetCRS

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1474 · prototype

```
PROJ_DLL const crs::CRSNNPtr & operation::Transformation::targetCRS()
```

Реализация для этой записи пока не установлена.

<a id="sym-620966"></a>

## operation::Transformation::inverse

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1476 · prototype

```
PROJ_DLL CoordinateOperationNNPtr operation::Transformation::inverse() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620967"></a>

## operation::Transformation::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1479 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::create(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620968"></a>

## operation::Transformation::create

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1488 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::create(const util::PropertyMap & propertiesTransformation,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const util::PropertyMap & propertiesOperationMethod,const std::vector<OperationParameterNNPtr> & parameters,const std::vector<ParameterValueNNPtr> & values,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620969"></a>

## operation::Transformation::createGeocentricTranslations

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1497 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeocentricTranslations(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620970"></a>

## operation::Transformation::createPositionVector

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1503 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createPositionVector(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620971"></a>

## operation::Transformation::createCoordinateFrameRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1511 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createCoordinateFrameRotation(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620972"></a>

## operation::Transformation::createTimeDependentPositionVector

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1519 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createTimeDependentPositionVector(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,double rateTranslationX,double rateTranslationY,double rateTranslationZ,double rateRotationX,double rateRotationY,double rateRotationZ,double rateScaleDifference,double referenceEpochYear,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620973"></a>

## operation::Transformation::createTimeDependentCoordinateFrameRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1532 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createTimeDependentCoordinateFrameRotation(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double rotationXArcSecond,double rotationYArcSecond,double rotationZArcSecond,double scaleDifferencePPM,double rateTranslationX,double rateTranslationY,double rateTranslationZ,double rateRotationX,double rateRotationY,double rateRotationZ,double rateScaleDifference,double referenceEpochYear,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620974"></a>

## operation::Transformation::createTOWGS84

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1544 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createTOWGS84(const crs::CRSNNPtr & sourceCRSIn,const std::vector<double> & TOWGS84Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-620975"></a>

## operation::Transformation::createNTv2

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1548 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createNTv2(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const std::string & filename,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620976"></a>

## operation::Transformation::createMolodensky

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1553 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createMolodensky(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double semiMajorAxisDifferenceMetre,double flattingDifference,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620977"></a>

## operation::Transformation::createAbridgedMolodensky

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1560 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createAbridgedMolodensky(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,double translationXMetre,double translationYMetre,double translationZMetre,double semiMajorAxisDifferenceMetre,double flattingDifference,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620978"></a>

## operation::Transformation::createGravityRelatedHeightToGeographic3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1568 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGravityRelatedHeightToGeographic3D(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const std::string & filename,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620979"></a>

## operation::Transformation::createVERTCON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1574 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createVERTCON(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const std::string & filename,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620980"></a>

## operation::Transformation::createLongitudeRotation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1579 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createLongitudeRotation(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-620981"></a>

## operation::Transformation::createGeographic2DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1583 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeographic2DOffsets(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offsetLat,const common::Angle & offsetLon,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620982"></a>

## operation::Transformation::createGeographic3DOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1589 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeographic3DOffsets(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620983"></a>

## operation::Transformation::createGeographic2DWithHeightOffsets

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1595 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createGeographic2DWithHeightOffsets(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Angle & offsetLat,const common::Angle & offsetLon,const common::Length & offsetHeight,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620984"></a>

## operation::Transformation::createVerticalOffset

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1601 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createVerticalOffset(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Length & offsetHeight,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620985"></a>

## operation::Transformation::createChangeVerticalUnit

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1606 · prototype

```
PROJ_DLL TransformationNNPtr operation::Transformation::createChangeVerticalUnit(const util::PropertyMap & properties,const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const common::Scale & factor,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620986"></a>

## operation::Transformation::getTOWGS84Parameters

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1617 · prototype

```
PROJ_FOR_TEST std::vector<double> operation::Transformation::getTOWGS84Parameters() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620987"></a>

## operation::Transformation::getHeightToGeographic3DFilename

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1619 · prototype

```
PROJ_INTERNAL const std::string & operation::Transformation::getHeightToGeographic3DFilename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620988"></a>

## operation::Transformation::_exportToWKT

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1621 · prototype

```
PROJ_INTERNAL void operation::Transformation::_exportToWKT(io::WKTFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620989"></a>

## operation::Transformation::_exportToJSON

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1624 · prototype

```
PROJ_INTERNAL void operation::Transformation::_exportToJSON(io::JSONFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620990"></a>

## operation::Transformation::shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1627 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::shallowClone() const
```

Реализация для этой записи пока не установлена.

<a id="sym-620991"></a>

## operation::Transformation::promoteTo3D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1630 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::promoteTo3D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620992"></a>

## operation::Transformation::demoteTo2D

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1634 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::demoteTo2D(const std::string & newName,const io::DatabaseContextPtr & dbContext) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620993"></a>

## operation::Transformation::isGeographic3DToGravityRelatedHeight

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1638 · prototype

```
PROJ_INTERNAL bool operation::Transformation::isGeographic3DToGravityRelatedHeight(const OperationMethodNNPtr & method,bool allowInverse)
```

Реализация для этой записи пока не установлена.

<a id="sym-620994"></a>

## operation::Transformation::Transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1643 · prototype

```
PROJ_INTERNAL operation::Transformation::Transformation(const crs::CRSNNPtr & sourceCRSIn,const crs::CRSNNPtr & targetCRSIn,const crs::CRSPtr & interpolationCRSIn,const OperationMethodNNPtr & methodIn,const std::vector<GeneralParameterValueNNPtr> & values,const std::vector<metadata::PositionalAccuracyNNPtr> & accuracies)
```

Реализация для этой записи пока не установлена.

<a id="sym-620995"></a>

## operation::Transformation::Transformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1649 · prototype

```
PROJ_INTERNAL operation::Transformation::Transformation(const Transformation & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-620996"></a>

## operation::Transformation::_exportToPROJString

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1652 · prototype

```
INLINED_MAKE_SHARED PROJ_INTERNAL void operation::Transformation::_exportToPROJString(io::PROJStringFormatter * formatter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-620997"></a>

## operation::Transformation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1655 · prototype

```
operation::Transformation::PROJ_FRIEND(CoordinateOperationFactory)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620998"></a>

## operation::Transformation::PROJ_FRIEND

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1656 · prototype

```
operation::Transformation::PROJ_FRIEND(SingleOperation)
```

[Одноимённые определения макроса](macros.md#macro-1658)

<a id="sym-620999"></a>

## operation::Transformation::inverseAsTransformation

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1657 · prototype

```
PROJ_INTERNAL TransformationNNPtr operation::Transformation::inverseAsTransformation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-621000"></a>

## operation::Transformation::_shallowClone

Plugins/Runtime/GeoReferencing/Source/ThirdParty/vcpkg-installed/arm64-android/include/proj/coordinateoperation.hpp, строка 1659 · prototype

```
PROJ_INTERNAL CoordinateOperationNNPtr operation::Transformation::_shallowClone() const
```

Реализация для этой записи пока не установлена.

