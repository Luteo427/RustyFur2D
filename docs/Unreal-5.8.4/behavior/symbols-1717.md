# Записи 1716001–1717000

[По модулям](README.md) · [Предыдущий том](symbols-1716.md) · [Следующий том](symbols-1718.md)

<a id="sym-1716001"></a>

## status_code::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 584 · prototype

```
status_code & status_code::operator =(status_code &&)
```

Явное объявление · строки 584–584

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716002"></a>

## status_code::~status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 585 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 status_code::~status_code()
```

AST · строки 585–592

```
587 Если (nullptr != this->_domain)
589   Объявляет — status_code_domain::payload_info_t info{sizeof(value_type), sizeof(status_code), alignof(status_code)};
590   Вызывает this->_domain->_do_erased_destroy(*this, info)
```

<a id="sym-1716003"></a>

## status_code::clone

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 595 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 status_code status_code::clone() const
```

AST · строки 595–607

```
597 Если (nullptr == this->_domain)
599   Возвращает {}
601 Объявляет — status_code x;
602 Если (!this->_domain->_do_erased_copy(x, *this, this->_domain->payload_info()))
604   Вызывает abort()
606 Возвращает x
```

<a id="sym-1716004"></a>

## status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TPRED

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 613 · function

```
status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TPRED(detail::domain_value_type_erasure_is_safe<detail::erased<ErasedType>,DomainType>::value)
```

Границы Ctags · строки 613–618

```
617 Пустое тело функции.
```

<a id="sym-1716005"></a>

## status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 621 · function

```
class:DomainType status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TREQUIRES(BOOST_OUTCOME_SYSTEM_ERROR2_TPRED (detail::domain_value_type_erasure_is_safe<detail::erased<ErasedType>,DomainType>::value))
```

Границы Ctags · строки 621–630

```
625 Объявляет — alignas(alignof(typename DomainType::value_type)) char buffer[sizeof(typename DomainType::value_type)];
626 Операция — new(buffer) typename DomainType::value_type(static_cast<status_code<DomainType> &&>(v).value())
628 Операция — (void) buffer
629 Записывает в v._domain значение nullptr
```

<a id="sym-1716006"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 640 · function

```
status_code::status_code(T && v,Args &&...args)
```

AST · строки 640–643

```
641 Инициализирует — : status_code(make_status_code(static_cast<T &&>(v), static_cast<Args &&>(args)...))
642 Пустое тело функции.
```

<a id="sym-1716007"></a>

## status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 646 · function

```
status_code::BOOST_OUTCOME_SYSTEM_ERROR2_TEMPLATE(class Enum,class QuickStatusCodeType=typename quick_status_code_from_enum<Enum>::code_type)
```

Границы Ctags · строки 646–652

```
651 Пустое тело функции.
```

<a id="sym-1716008"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 657 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 status_code::status_code(in_place_t,const status_code<void> & v)
```

AST · строки 657–670

```
658 Инициализирует — : _base(typename _base::_value_type_constructor{}, v._domain_ptr(), value_type{})
660 Объявляет — status_code_domain::payload_info_t info{sizeof(value_type), sizeof(status_code), alignof(status_code)};
661 Если (this->_domain->_do_erased_copy(*this, v, info))
663   Завершает вызов без значения
665 Операция — struct _ final : public std::exception { virtual const char *what() const noexcept override { return "status_code: source domain's erased copy function returned failure or refusal"; } }
669 Выбрасывает исключение — throw _{};
```

<a id="sym-1716009"></a>

## status_code::status_code::_::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 667 · function

```
const char * status_code::status_code::_::what() const
```

AST · строки 667–667

```
667 Возвращает "status_code: source domain's erased copy function returned failure or refusal"
```

<a id="sym-1716010"></a>

## status_code::status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 674 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 status_code::status_code(std::nothrow_t,const status_code<void> & v)
```

Границы Ctags с фрагментами · строки 674–694

```
677 Ветка препроцессора — #if defined(_CPPUNWIND) || defined(__EXCEPTIONS) || defined(BOOST_OUTCOME_STANDARDESE_IS_IN_THE_HOUSE)
678   Фрагмент с неоднозначным синтаксисом — try
681 Объявляет — status_code_domain::payload_info_t info{sizeof(value_type), sizeof(status_code), alignof(status_code)};
682 Если (this->_domain->_do_erased_copy(*this, v, info))
684   Завершает вызов без значения
686 Записывает в this->_domain значение nullptr
688 Ветка препроцессора — #if defined(_CPPUNWIND) || defined(__EXCEPTIONS) || defined(BOOST_OUTCOME_STANDARDESE_IS_IN_THE_HOUSE)
689   Вложенное определение — catch(...)
```

<a id="sym-1716011"></a>

## status_code::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 698 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 void status_code::clear()
```

AST · строки 698–698

```
698 Записывает в *this значение status_code()
```

<a id="sym-1716012"></a>

## status_code::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code.hpp, строка 700 · function

```
value_type status_code::value() const
```

AST · строки 700–700

```
700 Возвращает this->_value
```

<a id="sym-1716013"></a>

## detail::parse_hex_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 74 · function

```
unsigned long long detail::parse_hex_byte(char c)
```

AST · строки 74–80

```
76 Возвращает ('0' <= c && c <= '9') ? (c - '0') : ('a' <= c && c <= 'f') ? (10 + c - 'a') : ('A' <= c && c <= 'F') ? (10 + c - 'A') : BOOST_OUTCOME_SYSTEM_ERROR2_FAIL_CONSTEXPR("Invalid character in UUID")
```

<a id="sym-1716014"></a>

## detail::parse_uuid2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 81 · function

```
unsigned long long detail::parse_uuid2(const char * s)
```

AST · строки 81–92

```
83 Возвращает ((parse_hex_byte(s[0]) << 0) | (parse_hex_byte(s[1]) << 4) | (parse_hex_byte(s[2]) << 8) | (parse_hex_byte(s[3]) << 12) | (parse_hex_byte(s[4]) << 16) | (parse_hex_byte(s[5]) << 20) | (parse_hex_byte(s[6]) << 24) | (parse_hex_byte(s[7]) << 28) | (parse_hex_byte(s[9]) << 32) | (parse_hex_byte(s[10]) << 36) | (parse_hex_byte(s[11]) << 40) | (parse_hex_byte(s[12]) << 44) | (parse_hex_byte(s[14]) << 48) | (parse_hex_byte(s[15]) << 52) | (parse_hex_byte(s[16]) << 56) | (parse_hex_byte(s[17]) << 60)) // ^ // ((parse_hex_byte(s[19]) << 0) | (parse_hex_byte(s[20]) << 4) | (parse_hex_byte(s[21]) << 8) | (parse_hex_byte(s[22]) << 12) | (parse_hex_byte(s[24]) << 16) | (parse_hex_byte(s[25]) << 20) | (parse_hex_byte(s[26]) << 24) | (parse_hex_byte(s[27]) << 28) | (parse_hex_byte(s[28]) << 32) | (parse_hex_byte(s[29]) << 36) | (parse_hex_byte(s[30]) << 40) | (parse_hex_byte(s[31]) << 44) | (parse_hex_byte(s[32]) << 48) | (parse_hex_byte(s[33]) << 52) | (parse_hex_byte(s[34]) << 56) | (parse_hex_byte(s[35]) << 60))
```

<a id="sym-1716015"></a>

## detail::parse_uuid_from_array

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 93 · function

```
unsigned long long detail::parse_uuid_from_array(const char (& uuid)[N])
```

AST · строки 93–96

```
95 Возвращает (N == 37) ? parse_uuid2(uuid) : ((N == 39) ? parse_uuid2(uuid + 1) : BOOST_OUTCOME_SYSTEM_ERROR2_FAIL_CONSTEXPR("UUID does not have correct length"))
```

<a id="sym-1716016"></a>

## detail::parse_uuid_from_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 97 · function

```
unsigned long long detail::parse_uuid_from_pointer(const char * uuid)
```

AST · строки 97–100

```
99 Возвращает (N == 36) ? parse_uuid2(uuid) : ((N == 38) ? parse_uuid2(uuid + 1) : BOOST_OUTCOME_SYSTEM_ERROR2_FAIL_CONSTEXPR("UUID does not have correct length"))
```

<a id="sym-1716017"></a>

## status_code_domain::string_ref::_checking_string_thunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 155 · function

```
void status_code_domain::string_ref::_checking_string_thunk(string_ref * dest,const string_ref * src,_thunk_op)
```

AST · строки 155–162

```
157 Операция — (void) dest
158 Операция — (void) src
159 Вызывает assert(dest->_thunk == _checking_string_thunk)
160 Вызывает assert(src == nullptr || src->_thunk == _checking_string_thunk)
```

<a id="sym-1716018"></a>

## status_code_domain::string_ref::string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 173 · function

```
status_code_domain::string_ref::string_ref(_thunk_spec thunk)
```

AST · строки 173–176

```
174 Инициализирует — : _thunk(thunk)
175 Пустое тело функции.
```

<a id="sym-1716019"></a>

## status_code_domain::string_ref::string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 180 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 status_code_domain::string_ref::string_ref(const char * str,size_type len=static_cast<size_type> (-1),void * state0=nullptr,void * state1=nullptr,void * state2=nullptr,_thunk_spec thunk=_checking_string_thunk)
```

Границы Ctags · строки 180–194

```
193 Пустое тело функции.
```

<a id="sym-1716020"></a>

## status_code_domain::string_ref::string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 196 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 status_code_domain::string_ref::string_ref(const string_ref & o)
```

Границы Ctags · строки 196–206

```
202 Если (_thunk != nullptr)
204   Вызывает _thunk(this, &o, _thunk_op::copy)
```

<a id="sym-1716021"></a>

## status_code_domain::string_ref::string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 208 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 status_code_domain::string_ref::string_ref(string_ref && o)
```

Границы Ctags · строки 208–218

```
214 Если (_thunk != nullptr)
216   Вызывает _thunk(this, &o, _thunk_op::move)
```

<a id="sym-1716022"></a>

## status_code_domain::string_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 220 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 string_ref & status_code_domain::string_ref::operator =(const string_ref & o)
```

Границы Ctags · строки 220–242

```
222 Если (this != &o)
224   Ветка препроцессора — #if defined(__cpp_exceptions) || defined(__EXCEPTIONS) || defined(_CPPUNWIND)
225     Объявляет — string_ref temp(static_cast<string_ref &&>(*this));
226     Вызывает this->~string_ref()
227     Защищённый блок — try
229       Операция — new(this) string_ref(o)
231       Обработчик исключения — catch(...)
233         Операция — new(this) string_ref(static_cast<string_ref &&>(temp))
234         Выбрасывает исключение — throw;
236     Ветка препроцессора — #else
237       Вызывает this->~string_ref()
238       Операция — new(this) string_ref(o)
241 Возвращает *this
```

<a id="sym-1716023"></a>

## status_code_domain::string_ref::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 244 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 string_ref & status_code_domain::string_ref::operator =(string_ref && o)
```

Границы Ctags · строки 244–252

```
246 Если (this != &o)
248   Вызывает this->~string_ref()
249   Операция — new(this) string_ref(static_cast<string_ref &&>(o))
251 Возвращает *this
```

<a id="sym-1716024"></a>

## status_code_domain::string_ref::~string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 254 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 status_code_domain::string_ref::~string_ref()
```

AST · строки 254–261

```
256 Если (_thunk != nullptr)
258   Вызывает _thunk(this, nullptr, _thunk_op::destruct)
260 Записывает в _begin значение _end = nullptr
```

<a id="sym-1716025"></a>

## status_code_domain::string_ref::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 264 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NODISCARD bool status_code_domain::string_ref::empty() const
```

Результат определяет оператор == для левого операнда _begin и правого операнда _end.

AST · строки 264–264

```
264 Возвращает _begin == _end
```

<a id="sym-1716026"></a>

## status_code_domain::string_ref::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 266 · function

```
size_type status_code_domain::string_ref::size() const
```

AST · строки 266–266

```
266 Возвращает _end - _begin
```

<a id="sym-1716027"></a>

## status_code_domain::string_ref::c_str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 268 · function

```
const_pointer status_code_domain::string_ref::c_str() const
```

AST · строки 268–268

```
268 Возвращает _begin
```

<a id="sym-1716028"></a>

## status_code_domain::string_ref::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 270 · function

```
const_pointer status_code_domain::string_ref::data() const
```

AST · строки 270–270

```
270 Возвращает _begin
```

<a id="sym-1716029"></a>

## status_code_domain::string_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 272 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 iterator status_code_domain::string_ref::begin()
```

AST · строки 272–272

```
272 Возвращает _begin
```

<a id="sym-1716030"></a>

## status_code_domain::string_ref::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 274 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 const_iterator status_code_domain::string_ref::begin() const
```

AST · строки 274–274

```
274 Возвращает _begin
```

<a id="sym-1716031"></a>

## status_code_domain::string_ref::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 276 · function

```
const_iterator status_code_domain::string_ref::cbegin() const
```

AST · строки 276–276

```
276 Возвращает _begin
```

<a id="sym-1716032"></a>

## status_code_domain::string_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 278 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 iterator status_code_domain::string_ref::end()
```

AST · строки 278–278

```
278 Возвращает _end
```

<a id="sym-1716033"></a>

## status_code_domain::string_ref::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 280 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR14 const_iterator status_code_domain::string_ref::end() const
```

AST · строки 280–280

```
280 Возвращает _end
```

<a id="sym-1716034"></a>

## status_code_domain::string_ref::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 282 · function

```
const_iterator status_code_domain::string_ref::cend() const
```

AST · строки 282–282

```
282 Возвращает _end
```

<a id="sym-1716035"></a>

## status_code_domain::atomic_refcounted_string_ref::_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 293 · function

```
_allocated_msg * & status_code_domain::atomic_refcounted_string_ref::_msg()
```

Границы Ctags · строки 293–293

```
293 Возвращает reinterpret_cast<_allocated_msg *&>(this->_state[0])
```

<a id="sym-1716036"></a>

## status_code_domain::atomic_refcounted_string_ref::_msg

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 294 · function

```
const _allocated_msg * status_code_domain::atomic_refcounted_string_ref::_msg() const
```

AST · строки 294–294

```
294 Возвращает reinterpret_cast<const _allocated_msg *>(this->_state[0])
```

<a id="sym-1716037"></a>

## status_code_domain::atomic_refcounted_string_ref::_refcounted_string_thunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 296 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 void status_code_domain::atomic_refcounted_string_ref::_refcounted_string_thunk(string_ref * _dest,const string_ref * _src,_thunk_op op)
```

AST · строки 296–337

```
298 Объявляет — auto dest = static_cast<atomic_refcounted_string_ref *>(_dest);
299 Объявляет — auto src = static_cast<const atomic_refcounted_string_ref *>(_src);
300 Операция — (void) src
301 Вызывает assert(dest->_thunk == _refcounted_string_thunk)
302 Вызывает assert(src == nullptr || src->_thunk == _refcounted_string_thunk)
303 Выбор ветви — switch(op)
305   Ветка _thunk_op::copy
307     Если (dest->_msg() != nullptr)
309       Объявляет — auto count = dest->_msg()->count.fetch_add(1, std::memory_order_relaxed);
310       Операция — (void) count
311       Вызывает assert(count != 0)
313     Завершает вызов без значения
315   Ветка _thunk_op::move
317     Вызывает assert(src)
318     Объявляет — auto msrc = const_cast<atomic_refcounted_string_ref *>(src);
319     Записывает в msrc->_begin значение msrc->_end = nullptr
320     Записывает в msrc->_state[0] значение msrc->_state[1] = msrc->_state[2] = nullptr
321     Завершает вызов без значения
323   Ветка _thunk_op::destruct
325     Если (dest->_msg() != nullptr)
327       Объявляет — auto count = dest->_msg()->count.fetch_sub(1, std::memory_order_release);
328       Если (count == 1)
330         Вызывает std::atomic_thread_fence(std::memory_order_acquire)
331         Вызывает free((void *) dest->_begin)
332         Операция — delete dest->_msg()
```

<a id="sym-1716038"></a>

## status_code_domain::atomic_refcounted_string_ref::atomic_refcounted_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 341 · function

```
status_code_domain::atomic_refcounted_string_ref::atomic_refcounted_string_ref(const char * str,size_type len=static_cast<size_type> (-1),void * state1=nullptr,void * state2=nullptr)
```

AST · строки 341–352

```
342 Инициализирует — : string_ref(str, len, new(std::nothrow) _allocated_msg, state1, state2, _refcounted_string_thunk)
344 Если (_msg() == nullptr)
346   Вызывает free((void *) this->_begin)
347   Записывает в _msg() значение nullptr
348   Записывает в this->_begin значение "failed to get message from system"
349   Записывает в this->_end значение strchr(this->_begin, 0)
350   Завершает вызов без значения
```

<a id="sym-1716039"></a>

## status_code_domain::status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 363 · function

```
status_code_domain::status_code_domain(unique_id_type id)
```

AST · строки 363–366

```
364 Инициализирует — : _id(id)
365 Пустое тело функции.
```

<a id="sym-1716040"></a>

## status_code_domain::status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 370 · function

```
status_code_domain::status_code_domain(const char (& uuid)[N])
```

AST · строки 370–373

```
371 Инициализирует — : _id(detail::parse_uuid_from_array<N>(uuid))
372 Пустое тело функции.
```

<a id="sym-1716041"></a>

## status_code_domain::status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 379 · function

```
status_code_domain::status_code_domain(const char * uuid,_uuid_size<N>)
```

AST · строки 379–382

```
380 Инициализирует — : _id(detail::parse_uuid_from_pointer<N>(uuid))
381 Пустое тело функции.
```

<a id="sym-1716042"></a>

## status_code_domain::status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 384 · prototype

```
status_code_domain::status_code_domain(const status_code_domain &)
```

Явное объявление · строки 384–384

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716043"></a>

## status_code_domain::status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 386 · prototype

```
status_code_domain::status_code_domain(status_code_domain &&)
```

Явное объявление · строки 386–386

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716044"></a>

## status_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 388 · prototype

```
status_code_domain & status_code_domain::operator =(const status_code_domain &)
```

Явное объявление · строки 388–388

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716045"></a>

## status_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 390 · prototype

```
status_code_domain & status_code_domain::operator =(status_code_domain &&)
```

Явное объявление · строки 390–390

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716046"></a>

## status_code_domain::~status_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 392 · prototype

```
status_code_domain::~status_code_domain()
```

Явное объявление · строки 392–392

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716047"></a>

## status_code_domain::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 396 · function

```
bool status_code_domain::operator ==(const status_code_domain & o) const
```

Результат определяет оператор == для левого операнда _id и правого операнда o._id.

AST · строки 396–396

```
396 Возвращает _id == o._id
```

<a id="sym-1716048"></a>

## status_code_domain::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 398 · function

```
bool status_code_domain::operator !=(const status_code_domain & o) const
```

Результат определяет оператор != для левого операнда _id и правого операнда o._id.

AST · строки 398–398

```
398 Возвращает _id != o._id
```

<a id="sym-1716049"></a>

## status_code_domain::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 400 · function

```
bool status_code_domain::operator <(const status_code_domain & o) const
```

Результат определяет оператор < для левого операнда _id и правого операнда o._id.

AST · строки 400–400

```
400 Возвращает _id < o._id
```

<a id="sym-1716050"></a>

## status_code_domain::id

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 403 · function

```
unique_id_type status_code_domain::id() const
```

AST · строки 403–403

```
403 Возвращает _id
```

<a id="sym-1716051"></a>

## status_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 405 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 string_ref status_code_domain::name() const
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716052"></a>

## status_code_domain::payload_info_t::payload_info_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 413 · prototype

```
status_code_domain::payload_info_t::payload_info_t()
```

Явное объявление · строки 413–413

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716053"></a>

## status_code_domain::payload_info_t::payload_info_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 414 · function

```
status_code_domain::payload_info_t::payload_info_t(size_t _payload_size,size_t _total_size,size_t _total_alignment)
```

AST · строки 414–419

```
415 Инициализирует — : payload_size(_payload_size) , total_size(_total_size) , total_alignment(_total_alignment)
418 Пустое тело функции.
```

<a id="sym-1716054"></a>

## status_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 422 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 payload_info_t status_code_domain::payload_info() const
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716055"></a>

## status_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 426 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 bool status_code_domain::_do_failure(const status_code<void> & code) const
```

Явное объявление · строки 426–426

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716056"></a>

## status_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 428 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 bool status_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716057"></a>

## status_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 430 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 generic_code status_code_domain::_generic_code(const status_code<void> & code) const
```

Явное объявление · строки 430–430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716058"></a>

## status_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 432 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 string_ref status_code_domain::_do_message(const status_code<void> & code) const
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716059"></a>

## status_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 435 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 void status_code_domain::_do_throw_exception(const status_code<void> & code) const
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1716060"></a>

## status_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 438 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void status_code_domain::_do_throw_exception(const status_code<void> &) const
```

Передаёт управление abort без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 438–438

```
438 Вызывает abort()
```

<a id="sym-1716061"></a>

## status_code_domain::_do_erased_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 442 · function

```
bool status_code_domain::_do_erased_copy(status_code<void> & dst,const status_code<void> & src,payload_info_t dstinfo) const
```

AST · строки 442–453

```
445 Объявляет — const auto srcinfo = payload_info();
446 Если (dstinfo.total_size < srcinfo.total_size)
448   Возвращает false
450 Объявляет — const auto tocopy = (dstinfo.total_size > srcinfo.total_size) ? srcinfo.total_size : dstinfo.total_size;
451 Вызывает memcpy(&dst, &src, tocopy)
452 Возвращает true
```

<a id="sym-1716062"></a>

## status_code_domain::_do_erased_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_code_domain.hpp, строка 455 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_CONSTEXPR20 void status_code_domain::_do_erased_destroy(status_code<void> & code,payload_info_t info) const
```

AST · строки 455–459

```
457 Операция — (void) code
458 Операция — (void) info
```

<a id="sym-1716063"></a>

## status_error::status_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 44 · prototype

```
status_error::status_error()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716064"></a>

## status_error::status_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 46 · prototype

```
status_error::status_error(const status_error &)
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716065"></a>

## status_error::status_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 48 · prototype

```
status_error::status_error(status_error &&)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716066"></a>

## status_error::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 50 · prototype

```
status_error & status_error::operator =(const status_error &)
```

Явное объявление · строки 50–50

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716067"></a>

## status_error::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 52 · prototype

```
status_error & status_error::operator =(status_error &&)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716068"></a>

## status_error::~status_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 54 · prototype

```
status_error::~status_error()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716069"></a>

## status_error::_do_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 56 · prototype

```
const status_code<void> & status_error::_do_code() const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716071)

<a id="sym-1716070"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 66 · function

```
const status_code<void> & status_error::code() const
```

Возвращает результат _do_code без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 66–66

```
66 Возвращает _do_code()
```

<a id="sym-1716071"></a>

## status_error::_do_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 76 · function

```
const status_code<void> & status_error::_do_code() const
```

Границы Ctags · строки 76–76

```
76 Возвращает _code
```

<a id="sym-1716072"></a>

## status_error::status_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 85 · function

```
status_error::status_error(status_code<DomainType> code)
```

AST · строки 85–89

```
86 Инициализирует — : _code(static_cast<status_code<DomainType> &&>(code)) , _msgref(_code.message())
88 Пустое тело функции.
```

<a id="sym-1716073"></a>

## status_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 92 · function

```
const char * status_error::what() const
```

Возвращает результат _msgref.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает _msgref.c_str()
```

<a id="sym-1716074"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 95 · function

```
const status_code_type & status_error::code() const
```

Границы Ctags · строки 95–95

```
95 Возвращает _code
```

<a id="sym-1716075"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 97 · function

```
status_code_type & status_error::code()
```

Границы Ctags · строки 97–97

```
97 Возвращает _code
```

<a id="sym-1716076"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 99 · function

```
const status_code_type && status_error::code() const
```

Границы Ctags · строки 99–99

```
99 Возвращает _code
```

<a id="sym-1716077"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 101 · function

```
status_code_type && status_error::code()
```

Границы Ctags · строки 101–101

```
101 Возвращает _code
```

<a id="sym-1716078"></a>

## status_error::_do_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 111 · function

```
const status_code<detail::erased<ErasedType>> & status_error::_do_code() const
```

Границы Ctags · строки 111–111

```
111 Возвращает _code
```

<a id="sym-1716079"></a>

## status_error::status_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 120 · function

```
status_error::status_error(status_code<detail::erased<ErasedType>> code)
```

AST · строки 120–124

```
121 Инициализирует — : _code(static_cast<status_code<detail::erased<ErasedType>> &&>(code)) , _msgref(_code.message())
123 Пустое тело функции.
```

<a id="sym-1716080"></a>

## status_error::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 127 · function

```
const char * status_error::what() const
```

Возвращает результат _msgref.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–127

```
127 Возвращает _msgref.c_str()
```

<a id="sym-1716081"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 130 · function

```
const status_code_type & status_error::code() const
```

Границы Ctags · строки 130–130

```
130 Возвращает _code
```

<a id="sym-1716082"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 132 · function

```
status_code_type & status_error::code()
```

Границы Ctags · строки 132–132

```
132 Возвращает _code
```

<a id="sym-1716083"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 134 · function

```
const status_code_type && status_error::code() const
```

Границы Ctags · строки 134–134

```
134 Возвращает _code
```

<a id="sym-1716084"></a>

## status_error::code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/status_error.hpp, строка 136 · function

```
status_code_type && status_error::code()
```

Границы Ctags · строки 136–136

```
136 Возвращает _code
```

<a id="sym-1716085"></a>

## mixins::mixin::mixin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 51 · prototype

```
mixins::mixin::mixin(std::error_code ec)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716111)

Комментарий исходника

```
! Implicit constructor from a `std::error_code`
```

<a id="sym-1716086"></a>

## mixins::mixin::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 54 · prototype

```
const std::error_category & mixins::mixin::category() const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716112)

Комментарий исходника

```
! Returns the error code category
```

<a id="sym-1716087"></a>

## _std_error_code_domain::_make_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 70 · function

```
_base::string_ref _std_error_code_domain::_make_string_ref(_error_code_type c)
```

AST с фрагментами · строки 70–91

```
72 Ветка препроцессора — #if defined(__cpp_exceptions) || defined(__EXCEPTIONS) || defined(_CPPUNWIND)
73   Фрагмент с неоднозначным синтаксисом — try
76 Объявляет — std::string msg = c.message();
77 Объявляет — auto *p = static_cast<char *>(malloc(msg.size() + 1));
78 Если (p == nullptr)
80   Возвращает _base::string_ref("failed to allocate message")
82 Вызывает memcpy(p, msg.c_str(), msg.size() + 1)
83 Возвращает _base::atomic_refcounted_string_ref(p, msg.size())
85 Ветка препроцессора — #if defined(__cpp_exceptions) || defined(__EXCEPTIONS) || defined(_CPPUNWIND)
86   Вложенное определение — catch(...)
```

<a id="sym-1716088"></a>

## _std_error_code_domain::error_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 99 · function

```
const _error_category_type & _std_error_code_domain::error_category() const
```

Границы Ctags · строки 99–103

```
101 Объявляет — auto ptr = 0x223a160d20de97b4 ^ this->id();
102 Возвращает *reinterpret_cast<const _error_category_type *>(ptr)
```

<a id="sym-1716089"></a>

## _std_error_code_domain::_std_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 106 · function

```
_std_error_code_domain::_std_error_code_domain(const _error_category_type & category)
```

AST · строки 106–112

```
107 Инициализирует — : _base(0x223a160d20de97b4 ^ reinterpret_cast<_base::unique_id_type>(&category)) , _name("std_error_code_domain(")
110 Вызывает _name.append(category.name())
111 Вызывает _name.push_back(')')
```

<a id="sym-1716090"></a>

## _std_error_code_domain::_std_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 113 · prototype

```
_std_error_code_domain::_std_error_code_domain(const _std_error_code_domain &)
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716091"></a>

## _std_error_code_domain::_std_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 114 · prototype

```
_std_error_code_domain::_std_error_code_domain(_std_error_code_domain &&)
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716092"></a>

## _std_error_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 115 · prototype

```
_std_error_code_domain & _std_error_code_domain::operator =(const _std_error_code_domain &)
```

Явное объявление · строки 115–115

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716093"></a>

## _std_error_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 116 · prototype

```
_std_error_code_domain & _std_error_code_domain::operator =(_std_error_code_domain &&)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716094"></a>

## _std_error_code_domain::~_std_error_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 117 · prototype

```
_std_error_code_domain::~_std_error_code_domain()
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716095"></a>

## _std_error_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 119 · prototype

```
const _std_error_code_domain * _std_error_code_domain::get(_error_code_type ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716096"></a>

## _std_error_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 121 · function

```
string_ref _std_error_code_domain::name() const
```

AST · строки 121–121

```
121 Возвращает string_ref(_name.c_str(), _name.size())
```

<a id="sym-1716097"></a>

## _std_error_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 123 · function

```
payload_info_t _std_error_code_domain::payload_info() const
```

AST · строки 123–127

```
125 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1716098"></a>

## _std_error_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 130 · prototype

```
bool _std_error_code_domain::_do_failure(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716114)

<a id="sym-1716099"></a>

## _std_error_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 131 · prototype

```
bool _std_error_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716115)

<a id="sym-1716100"></a>

## _std_error_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 132 · prototype

```
generic_code _std_error_code_domain::_generic_code(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716116)

<a id="sym-1716101"></a>

## _std_error_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 133 · prototype

```
string_ref _std_error_code_domain::_do_message(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716117)

<a id="sym-1716102"></a>

## _std_error_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 135 · prototype

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _std_error_code_domain::_do_throw_exception(const status_code<void> & code) const
```

[Разбор связанной реализации](symbols-1717.md#sym-1716118)

<a id="sym-1716103"></a>

## detail::std_error_code_domain_from_category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 141 · function

```
_std_error_code_domain * detail::std_error_code_domain_from_category(const std::error_category & category)
```

AST · строки 141–197

```
143 Объявляет — static constexpr size_t max_items = 64;
144 Объявляет — static struct storage_t { std::atomic<unsigned> _lock; union item_t { int _init; _std_error_code_domain domain; constexpr item_t() : _init(0) { } ~item_t() {} } items[max_items]; size_t count{0}; void lock() { while(_lock.exchange(1, std::memory_order_acquire) != 0) ; } void unlock() { _lock.store(0, std::memory_order_release); } storage_t() {} ~storage_t() { lock(); for(size_t n = 0; n < count; n++) { items[n].domain.~_std_error_code_domain(); } unlock(); } _std_error_code_domain *add(const std::error_category &category) { _std_error_code_domain *ret = nullptr; lock(); for(size_t n = 0; n < count; n++) { if(items[n].domain.error_category() == category) { ret = &items[n].domain; break; } } if(ret == nullptr && count < max_items) { ret = new(std::addressof(items[count++].domain)) _std_error_code_domain(category); } unlock(); return ret; } } storage;
196 Возвращает storage.add(category)
```

<a id="sym-1716104"></a>

## detail::std_error_code_domain_from_category::storage_t::item_t::item_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 151 · function

```
detail::std_error_code_domain_from_category::storage_t::item_t::item_t()
```

AST · строки 151–154

```
152 Инициализирует — : _init(0)
153 Пустое тело функции.
```

<a id="sym-1716105"></a>

## detail::std_error_code_domain_from_category::storage_t::item_t::~item_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 155 · function

```
detail::std_error_code_domain_from_category::storage_t::item_t::~item_t()
```

AST · строки 155–155

```
155 Пустое тело функции.
```

<a id="sym-1716106"></a>

## detail::std_error_code_domain_from_category::storage_t::lock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 159 · function

```
void detail::std_error_code_domain_from_category::storage_t::lock()
```

AST · строки 159–163

```
161 Цикл с условием — while(_lock.exchange(1, std::memory_order_acquire) != 0)
162   Операция — ;
```

<a id="sym-1716107"></a>

## detail::std_error_code_domain_from_category::storage_t::unlock

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 164 · function

```
void detail::std_error_code_domain_from_category::storage_t::unlock()
```

Передаёт управление _lock.store с аргументами 0, std::memory_order_release. Сам вызов записан как отдельная инструкция.

AST · строки 164–164

```
164 Вызывает _lock.store(0, std::memory_order_release)
```

<a id="sym-1716108"></a>

## detail::std_error_code_domain_from_category::storage_t::storage_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 166 · function

```
detail::std_error_code_domain_from_category::storage_t::storage_t()
```

AST · строки 166–166

```
166 Пустое тело функции.
```

<a id="sym-1716109"></a>

## detail::std_error_code_domain_from_category::storage_t::~storage_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 167 · function

```
detail::std_error_code_domain_from_category::storage_t::~storage_t()
```

AST · строки 167–175

```
169 Вызывает lock()
170 Цикл — for(size_t n = 0; n < count; n++)
172   Вызывает items[n].domain.~_std_error_code_domain()
174 Вызывает unlock()
```

<a id="sym-1716110"></a>

## detail::std_error_code_domain_from_category::storage_t::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 176 · function

```
_std_error_code_domain * detail::std_error_code_domain_from_category::storage_t::add(const std::error_category & category)
```

AST · строки 176–194

```
178 Объявляет — _std_error_code_domain *ret = nullptr;
179 Вызывает lock()
180 Цикл — for(size_t n = 0; n < count; n++)
182   Если (items[n].domain.error_category() == category)
184     Записывает в ret значение &items[n].domain
185     Выходит из ближайшего цикла или switch — break;
188 Если (ret == nullptr && count < max_items)
190   Записывает в ret значение new(std::addressof(items[count++].domain)) _std_error_code_domain(category)
192 Вызывает unlock()
193 Возвращает ret
```

<a id="sym-1716111"></a>

## mixins::mixin::mixin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 203 · function

```
mixins::mixin::mixin(std::error_code ec)
```

AST · строки 203–206

```
204 Инициализирует — : Base(typename Base::_value_type_constructor{}, _std_error_code_domain::get(ec), ec.value())
205 Пустое тело функции.
```

<a id="sym-1716112"></a>

## mixins::mixin::category

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 208 · function

```
const std::error_category & mixins::mixin::category() const
```

Границы Ctags · строки 208–212

```
210 Объявляет — const auto &domain = static_cast<const _std_error_code_domain &>(this->domain());
211 Возвращает domain.error_category()
```

<a id="sym-1716113"></a>

## _std_error_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 215 · function

```
const _std_error_code_domain * _std_error_code_domain::get(std::error_code ec)
```

AST · строки 215–224

```
217 Объявляет — auto *p = detail::std_error_code_domain_from_category(ec.category());
218 Вызывает assert(p != nullptr)
219 Если (p == nullptr)
221   Вызывает abort()
223 Возвращает p
```

<a id="sym-1716114"></a>

## _std_error_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 227 · function

```
bool _std_error_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 227–231

```
229 Вызывает assert(code.domain() == *this)
230 Возвращает static_cast<const std_error_code &>(code).value() != 0
```

<a id="sym-1716115"></a>

## _std_error_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 233 · function

```
bool _std_error_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 233–271

```
235 Вызывает assert(code1.domain() == *this)
236 Объявляет — const auto &c1 = static_cast<const std_error_code &>(code1);
237 Объявляет — const auto &cat1 = c1.category();
239 Если (code2.domain() == *this)
241   Объявляет — const auto &c2 = static_cast<const std_error_code &>(code2);
242   Объявляет — const auto &cat2 = c2.category();
244   Если (cat1 == cat2)
246     Возвращает c1.value() == c2.value()
249   Возвращает false
252 Если (cat1 == std::generic_category())
255   Объявляет — generic_code _c1(static_cast<errc>(c1.value()));
256   Возвращает _c1 == code2
259 Если (cat1 == std::system_category())
262   Ветка препроцессора — #ifdef _WIN32
263     Объявляет — win32_code _c1((win32::DWORD) c1.value());
264     Возвращает _c1 == code2
265     Ветка препроцессора — #elif !defined(BOOST_OUTCOME_SYSTEM_ERROR2_NOT_POSIX)
266       Объявляет — posix_code _c1(c1.value());
267       Возвращает _c1 == code2
270 Возвращает false
```

<a id="sym-1716116"></a>

## _std_error_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 273 · function

```
generic_code _std_error_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 273–290

```
275 Вызывает assert(code.domain() == *this)
276 Объявляет — const auto &c = static_cast<const std_error_code &>(code);
278 Объявляет — std::error_condition cond(c.category().default_error_condition(c.value()));
279 Если (cond.category() == std::generic_category())
281   Возвращает generic_code(static_cast<errc>(cond.value()))
283 Ветка препроцессора — #if !defined(BOOST_OUTCOME_SYSTEM_ERROR2_NOT_POSIX) && !defined(_WIN32)
284   Если (cond.category() == std::system_category())
286     Возвращает generic_code(static_cast<errc>(cond.value()))
289 Возвращает errc::unknown
```

<a id="sym-1716117"></a>

## _std_error_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 292 · function

```
_std_error_code_domain::string_ref _std_error_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 292–297

```
294 Вызывает assert(code.domain() == *this)
295 Объявляет — const auto &c = static_cast<const std_error_code &>(code);
296 Возвращает _make_string_ref(_error_code_type(c.value(), c.category()))
```

<a id="sym-1716118"></a>

## _std_error_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 300 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _std_error_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 300–305

```
302 Вызывает assert(code.domain() == *this)
303 Объявляет — const auto &c = static_cast<const std_error_code &>(code);
304 Выбрасывает исключение — throw std::system_error(std::error_code(c.value(), c.category()));
```

<a id="sym-1716119"></a>

## std::make_status_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/std_error_code.hpp, строка 315 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::std_error_code std::make_status_code(error_code c)
```

Возвращает результат BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::std_error_code с аргументами c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::std_error_code(c)
```

<a id="sym-1716120"></a>

## system_code_from_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/system_code_from_exception.hpp, строка 47 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE_BEGIN system_code system_code_from_exception(std::exception_ptr && ep=std::current_exception (),system_code not_matched=generic_code (errc::resource_unavailable_try_again))
```

AST · строки 47–153

```
50 Если (!ep)
52   Возвращает generic_code(errc::success)
54 Защищённый блок — try
56   Защищённый блок — try
58     Вызывает std::rethrow_exception(ep)
60     Обработчик исключения — catch(const status_error<void> &e)
62       Защищённый блок — try
64         Объявляет — system_code erased(in_place, e.code());
65         Если (!erased.empty())
67           Возвращает erased
70         Обработчик исключения — catch(...)
75       Выбрасывает исключение — throw;
77     Обработчик исключения — catch(...)
79       Выбрасывает исключение — throw;
82   Обработчик исключения — catch(const std::invalid_argument & /*unused*/)
84     Записывает в ep значение std::exception_ptr()
85     Возвращает generic_code(errc::invalid_argument)
87   Обработчик исключения — catch(const std::domain_error & /*unused*/)
89     Записывает в ep значение std::exception_ptr()
90     Возвращает generic_code(errc::argument_out_of_domain)
92   Обработчик исключения — catch(const std::length_error & /*unused*/)
94     Записывает в ep значение std::exception_ptr()
95     Возвращает generic_code(errc::argument_list_too_long)
97   Обработчик исключения — catch(const std::out_of_range & /*unused*/)
99     Записывает в ep значение std::exception_ptr()
100     Возвращает generic_code(errc::result_out_of_range)
102   Обработчик исключения — catch(const std::logic_error & /*unused*/) /* base class for this group */
104     Записывает в ep значение std::exception_ptr()
105     Возвращает generic_code(errc::invalid_argument)
107   Обработчик исключения — catch(const std::system_error &e) /* also catches ios::failure */
109     Записывает в ep значение std::exception_ptr()
110     Если (e.code().category() == std::generic_category())
112       Возвращает generic_code(static_cast<errc>(static_cast<int>(e.code().value())))
114     Если (e.code().category() == std::system_category())
116       Ветка препроцессора — #ifdef _WIN32
117         Возвращает win32_code(e.code().value())
118         Ветка препроцессора — #else
119           Ветка препроцессора — #ifndef BOOST_OUTCOME_SYSTEM_ERROR2_NOT_POSIX
120             Возвращает posix_code(e.code().value())
121             Ветка препроцессора — #else
122               Возвращает generic_code(static_cast<errc>(e.code().value()))
129   Обработчик исключения — catch(const std::overflow_error & /*unused*/)
131     Записывает в ep значение std::exception_ptr()
132     Возвращает generic_code(errc::value_too_large)
134   Обработчик исключения — catch(const std::range_error & /*unused*/)
136     Записывает в ep значение std::exception_ptr()
137     Возвращает generic_code(errc::result_out_of_range)
139   Обработчик исключения — catch(const std::runtime_error & /*unused*/) /* base class for this group */
141     Записывает в ep значение std::exception_ptr()
142     Возвращает generic_code(errc::resource_unavailable_try_again)
144   Обработчик исключения — catch(const std::bad_alloc & /*unused*/)
146     Записывает в ep значение std::exception_ptr()
147     Возвращает generic_code(errc::not_enough_memory)
149   Обработчик исключения — catch(...)
152 Возвращает not_matched
```

<a id="sym-1716121"></a>

## win32::GetLastError

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 57 · prototype

```
DWORD __stdcall win32::GetLastError()
```

Комментарий исходника

```
Used to retrieve the current Win32 error code
```

<a id="sym-1716122"></a>

## win32::FormatMessageW

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 59 · prototype

```
DWORD __stdcall win32::FormatMessageW(DWORD dwFlags,const void * lpSource,DWORD dwMessageId,DWORD dwLanguageId,wchar_t * lpBuffer,DWORD nSize,void * Arguments)
```

Комментарий исходника

```
Used to retrieve a locale-specific message string for some error code
```

<a id="sym-1716123"></a>

## win32::WideCharToMultiByte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 62 · prototype

```
int __stdcall win32::WideCharToMultiByte(unsigned int CodePage,DWORD dwFlags,const wchar_t * lpWideCharStr,int cchWideChar,char * lpMultiByteStr,int cbMultiByte,const char * lpDefaultChar,int * lpUsedDefaultChar)
```

Комментарий исходника

```
Converts UTF-16 message string to UTF-8
```

<a id="sym-1716124"></a>

## mixins::mixin::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 100 · prototype

```
win32_code mixins::mixin::current()
```

[Разбор связанной реализации](symbols-1717.md#sym-1716142)

Комментарий исходника

```
! Returns a `win32_code` for the current value of `GetLastError()`.
```

<a id="sym-1716125"></a>

## _win32_code_domain::_win32_code_to_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 111 · function

```
int _win32_code_domain::_win32_code_to_errno(win32::DWORD c)
```

AST · строки 111–120

```
113 Выбор ветви — switch(c)
115   Ветка 0
116     Возвращает 0
117   Операция — #include "detail/win32_code_to_generic_code.ipp"
119 Возвращает -1
```

<a id="sym-1716126"></a>

## _win32_code_domain::_make_string_ref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 122 · function

```
_base::string_ref _win32_code_domain::_make_string_ref(win32::DWORD c)
```

AST · строки 122–159

```
124 Объявляет — wchar_t buffer[32768];
125 Объявляет — win32::DWORD wlen = win32::FormatMessageW(0x00001000 /*FORMAT_MESSAGE_FROM_SYSTEM*/ | 0x00000200 /*FORMAT_MESSAGE_IGNORE_INSERTS*/, nullptr, c, 0, buffer, 32768, nullptr);
127 Объявляет — size_t allocation = wlen + (wlen >> 1);
128 Объявляет — win32::DWORD bytes;
129 Если (wlen == 0)
131   Возвращает _base::string_ref("failed to get message from system")
133 Цикл — for(;;)
135   Объявляет — auto *p = static_cast<char *>(malloc(allocation));
136   Если (p == nullptr)
138     Возвращает _base::string_ref("failed to get message from system")
140   Записывает в bytes значение win32::WideCharToMultiByte(65001 /*CP_UTF8*/, 0, buffer, (int) (wlen + 1), p, (int) allocation, nullptr, nullptr)
141   Если (bytes != 0)
143     Объявляет — char *end = strchr(p, 0);
144     Цикл с условием — while(end[-1] == 10 || end[-1] == 13)
146       Операция — --end
148     Записывает в *end значение 0
149     Возвращает _base::atomic_refcounted_string_ref(p, end - p)
151   Вызывает free(p)
152   Если (win32::GetLastError() == 0x7a /*ERROR_INSUFFICIENT_BUFFER*/)
154     Обновляет allocation операцией += с allocation >> 2
155     Переходит к следующей итерации — continue;
157   Возвращает _base::string_ref("failed to get message from system")
```

<a id="sym-1716127"></a>

## _win32_code_domain::_win32_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 168 · function

```
_win32_code_domain::_win32_code_domain(typename _base::unique_id_type id=0x8cd18ee72d680f1b)
```

AST · строки 168–171

```
169 Инициализирует — : _base(id)
170 Пустое тело функции.
```

<a id="sym-1716128"></a>

## _win32_code_domain::_win32_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 172 · prototype

```
_win32_code_domain::_win32_code_domain(const _win32_code_domain &)
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716129"></a>

## _win32_code_domain::_win32_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 173 · prototype

```
_win32_code_domain::_win32_code_domain(_win32_code_domain &&)
```

Явное объявление · строки 173–173

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716130"></a>

## _win32_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 174 · prototype

```
_win32_code_domain & _win32_code_domain::operator =(const _win32_code_domain &)
```

Явное объявление · строки 174–174

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716131"></a>

## _win32_code_domain::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 175 · prototype

```
_win32_code_domain & _win32_code_domain::operator =(_win32_code_domain &&)
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716132"></a>

## _win32_code_domain::~_win32_code_domain

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 176 · prototype

```
_win32_code_domain::~_win32_code_domain()
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716133"></a>

## _win32_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 179 · prototype

```
const _win32_code_domain & _win32_code_domain::get()
```

[Разбор связанной реализации](symbols-1717.md#sym-1716141)

Комментарий исходника

```
! Constexpr singleton getter. Returns the constexpr win32_code_domain variable.
```

<a id="sym-1716134"></a>

## _win32_code_domain::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 181 · function

```
string_ref _win32_code_domain::name() const
```

Возвращает результат string_ref с аргументами "win32 domain". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает string_ref("win32 domain")
```

<a id="sym-1716135"></a>

## _win32_code_domain::payload_info

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 183 · function

```
payload_info_t _win32_code_domain::payload_info() const
```

AST · строки 183–187

```
185 Возвращает {sizeof(value_type), sizeof(status_code_domain *) + sizeof(value_type), (alignof(value_type) > alignof(status_code_domain *)) ? alignof(value_type) : alignof(status_code_domain *)}
```

<a id="sym-1716136"></a>

## _win32_code_domain::_do_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 190 · function

```
bool _win32_code_domain::_do_failure(const status_code<void> & code) const
```

AST · строки 190–194

```
192 Вызывает assert(code.domain() == *this)
193 Возвращает static_cast<const win32_code &>(code).value() != 0
```

<a id="sym-1716137"></a>

## _win32_code_domain::_do_equivalent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 195 · function

```
bool _win32_code_domain::_do_equivalent(const status_code<void> & code1,const status_code<void> & code2) const
```

AST · строки 195–213

```
197 Вызывает assert(code1.domain() == *this)
198 Объявляет — const auto &c1 = static_cast<const win32_code &>(code1);
199 Если (code2.domain() == *this)
201   Объявляет — const auto &c2 = static_cast<const win32_code &>(code2);
202   Возвращает c1.value() == c2.value()
204 Если (code2.domain() == generic_code_domain)
206   Объявляет — const auto &c2 = static_cast<const generic_code &>(code2);
207   Если (static_cast<int>(c2.value()) == _win32_code_to_errno(c1.value()))
209     Возвращает true
212 Возвращает false
```

<a id="sym-1716138"></a>

## _win32_code_domain::_generic_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 214 · function

```
generic_code _win32_code_domain::_generic_code(const status_code<void> & code) const
```

AST · строки 214–219

```
216 Вызывает assert(code.domain() == *this)
217 Объявляет — const auto &c = static_cast<const win32_code &>(code);
218 Возвращает generic_code(static_cast<errc>(_win32_code_to_errno(c.value())))
```

<a id="sym-1716139"></a>

## _win32_code_domain::_do_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 220 · function

```
string_ref _win32_code_domain::_do_message(const status_code<void> & code) const
```

AST · строки 220–225

```
222 Вызывает assert(code.domain() == *this)
223 Объявляет — const auto &c = static_cast<const win32_code &>(code);
224 Возвращает _make_string_ref(c.value())
```

<a id="sym-1716140"></a>

## _win32_code_domain::_do_throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 227 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NORETURN void _win32_code_domain::_do_throw_exception(const status_code<void> & code) const
```

AST · строки 227–232

```
229 Вызывает assert(code.domain() == *this)
230 Объявляет — const auto &c = static_cast<const win32_code &>(code);
231 Выбрасывает исключение — throw status_error<_win32_code_domain>(c);
```

<a id="sym-1716141"></a>

## _win32_code_domain::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 238 · function

```
const _win32_code_domain & _win32_code_domain::get()
```

Границы Ctags · строки 238–241

```
240 Возвращает win32_code_domain
```

<a id="sym-1716142"></a>

## mixins::mixin::current

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status-code/win32_code.hpp, строка 245 · function

```
win32_code mixins::mixin::current()
```

AST · строки 245–248

```
247 Возвращает win32_code(win32::GetLastError())
```

<a id="sym-1716143"></a>

## basic_outcome_failure_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 42 · function

```
BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE_BEGIN std::exception_ptr basic_outcome_failure_exception_from_error(const status_code<DomainType> & sc)
```

AST · строки 42–56

```
44 Операция — (void) sc
45 Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
46   Защищённый блок — try
48     Вызывает sc.throw_exception()
50     Обработчик исключения — catch(...)
52       Возвращает std::current_exception()
55 Возвращает {}
```

<a id="sym-1716144"></a>

## experimental::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 86 · function

```
experimental::BOOST_OUTCOME_TEMPLATE(class R,class S,class P,class NoValuePolicy)
```

Границы Ctags · строки 86–104

```
91 Если (v)
93   Возвращает success_type<R>(v.assume_value())
95 Если (v.has_error() && v.has_exception())
97   Возвращает failure_type<S, P>(v.assume_error().clone(), v.assume_exception(), hooks::spare_storage(&v))
99 Если (v.has_exception())
101   Возвращает failure_type<S, P>(in_place_type<P>, v.assume_exception(), hooks::spare_storage(&v))
103 Возвращает failure_type<S, P>(in_place_type<S>, v.assume_error().clone(), hooks::spare_storage(&v))
```

<a id="sym-1716145"></a>

## experimental::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 109 · function

```
experimental::BOOST_OUTCOME_TEMPLATE(class S,class P,class NoValuePolicy)
```

Границы Ctags · строки 109–126

```
113 Если (v)
115   Возвращает success_type<void>()
117 Если (v.has_error() && v.has_exception())
119   Возвращает failure_type<S, P>(v.assume_error().clone(), v.assume_exception(), hooks::spare_storage(&v))
121 Если (v.has_exception())
123   Возвращает failure_type<S, P>(in_place_type<P>, v.assume_exception(), hooks::spare_storage(&v))
125 Возвращает failure_type<S, P>(in_place_type<S>, v.assume_error().clone(), hooks::spare_storage(&v))
```

<a id="sym-1716146"></a>

## experimental::policy::status_code_throw::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 133 · function

```
void experimental::policy::status_code_throw::wide_value_check(Impl && self)
```

AST · строки 133–151

```
135 Если (!base::_has_value(static_cast<Impl &&>(self)))
137   Если (base::_has_exception(static_cast<Impl &&>(self)))
139     Вызывает BOOST_OUTCOME_V2_NAMESPACE::policy::detail::_rethrow_exception<trait::is_exception_ptr_available<E>::value>( base::_exception<T, status_code<DomainType>, E, status_code_throw>(static_cast<Impl &&>(self)))
142   Если (base::_has_error(static_cast<Impl &&>(self)))
144     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
145       Вызывает base::_error(static_cast<Impl &&>(self)).throw_exception()
146       Ветка препроцессора — #else
147         Вызывает BOOST_OUTCOME_THROW_EXCEPTION("wide value check failed")
```

<a id="sym-1716147"></a>

## experimental::policy::status_code_throw::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 152 · function

```
void experimental::policy::status_code_throw::wide_error_check(Impl && self)
```

AST · строки 152–152

```
152 Вызывает _base::narrow_error_check(static_cast<Impl &&>(self))
```

<a id="sym-1716148"></a>

## experimental::policy::status_code_throw::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 153 · function

```
void experimental::policy::status_code_throw::wide_exception_check(Impl && self)
```

AST · строки 153–153

```
153 Вызывает _base::narrow_exception_check(static_cast<Impl &&>(self))
```

<a id="sym-1716149"></a>

## experimental::policy::status_code_throw::status_code_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_outcome.hpp, строка 158 · prototype

```
experimental::policy::status_code_throw::status_code_throw()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716150"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 98 · function

```
void detail::_set_error_is_errno(State & state,const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::generic_code &)
```

Передаёт управление state._status.set_have_error_is_errno с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1716151"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 103 · function

```
void detail::_set_error_is_errno(State & state,const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::posix_code &)
```

Передаёт управление state._status.set_have_error_is_errno с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1716152"></a>

## detail::_set_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 108 · function

```
void detail::_set_error_is_errno(State & state,const BOOST_OUTCOME_SYSTEM_ERROR2_NAMESPACE::errc &)
```

Передаёт управление state._status.set_have_error_is_errno с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 108–111

```
110 Вызывает state._status.set_have_error_is_errno(true)
```

<a id="sym-1716153"></a>

## experimental::policy::status_code_throw::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 132 · function

```
void experimental::policy::status_code_throw::wide_value_check(Impl && self)
```

AST · строки 132–145

```
134 Если (!base::_has_value(static_cast<Impl &&>(self)))
136   Если (base::_has_error(static_cast<Impl &&>(self)))
138     Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
139       Вызывает base::_error(static_cast<Impl &&>(self)).throw_exception()
140       Ветка препроцессора — #else
141         Вызывает BOOST_OUTCOME_THROW_EXCEPTION("wide value check failed")
```

<a id="sym-1716154"></a>

## experimental::policy::status_code_throw::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 146 · function

```
void experimental::policy::status_code_throw::wide_error_check(Impl && self)
```

AST · строки 146–146

```
146 Вызывает _base::narrow_error_check(static_cast<Impl &&>(self))
```

<a id="sym-1716155"></a>

## experimental::policy::status_code_throw::status_code_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 151 · prototype

```
experimental::policy::status_code_throw::status_code_throw()
```

Явное объявление · строки 151–151

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716156"></a>

## experimental::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 175 · function

```
experimental::BOOST_OUTCOME_TEMPLATE(class R,class S,class NoValuePolicy)
```

Границы Ctags · строки 175–184

```
179 Если (v)
181   Возвращает success_type<R>(v.assume_value())
183 Возвращает failure_type<S>(v.assume_error().clone(), hooks::spare_storage(&v))
```

<a id="sym-1716157"></a>

## experimental::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/experimental/status_result.hpp, строка 189 · function

```
experimental::BOOST_OUTCOME_TEMPLATE(class S,class NoValuePolicy)
```

Границы Ctags · строки 189–198

```
193 Если (v)
195   Возвращает success_type<void>()
197 Возвращает failure_type<S>(v.assume_error().clone(), hooks::spare_storage(&v))
```

<a id="sym-1716158"></a>

## detail::lvalueref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 43 · prototype

```
std::add_lvalue_reference<T>::type detail::lvalueref()
```

Реализация для этой записи пока не установлена.

<a id="sym-1716159"></a>

## detail::value_storage_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 45 · function

```
std::ostream & detail::value_storage_out(std::ostream & s,const ValueStorage<T,E> & v)
```

Границы Ctags · строки 45–57

```
47 Операция — s << static_cast<uint16_t>(v._status.status_value) << " " << v._status.spare_storage_value << " "
48 Если (v._status.have_value())
50   Операция — s << v._value
52 Если (v._status.have_error())
54   Операция — s << v._error
56 Возвращает s
```

<a id="sym-1716160"></a>

## detail::value_storage_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 58 · function

```
std::ostream & detail::value_storage_out(std::ostream & s,const ValueStorage<void,E> & v)
```

Границы Ctags · строки 58–66

```
60 Операция — s << static_cast<uint16_t>(v._status.status_value) << " " << v._status.spare_storage_value << " "
61 Если (v._status.have_error())
63   Операция — s << v._error
65 Возвращает s
```

<a id="sym-1716161"></a>

## detail::value_storage_out

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 67 · function

```
std::ostream & detail::value_storage_out(std::ostream & s,const ValueStorage<T,void> & v)
```

Границы Ctags · строки 67–75

```
69 Операция — s << static_cast<uint16_t>(v._status.status_value) << " " << v._status.spare_storage_value << " "
70 Если (v._status.have_value())
72   Операция — s << v._value
74 Возвращает s
```

<a id="sym-1716162"></a>

## detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 77 · function

```
std::ostream & detail::operator <<(std::ostream & s,const value_storage_trivial<T,E> & v)
```

Возвращает результат value_storage_out с аргументами s, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 77–77

```
77 Возвращает value_storage_out(s, v)
```

<a id="sym-1716163"></a>

## detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 78 · function

```
std::ostream & detail::operator <<(std::ostream & s,const value_storage_nontrivial<T,E> & v)
```

Возвращает результат value_storage_out с аргументами s, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–78

```
78 Возвращает value_storage_out(s, v)
```

<a id="sym-1716164"></a>

## detail::value_storage_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 80 · function

```
std::istream & detail::value_storage_in(std::istream & s,ValueStorage<T,E> & v)
```

Границы Ctags · строки 80–100

```
82 Операция — using type = ValueStorage<T, E>;
83 Вызывает v.~type()
84 Операция — new(&v) type
85 Объявляет — uint16_t x, y;
86 Операция — s >> x >> y
87 Записывает в v._status.status_value значение static_cast<detail::status>(x)
88 Записывает в v._status.spare_storage_value значение y
89 Если (v._status.have_value())
91   Операция — new(BOOST_OUTCOME_ADDRESS_OF(v._value)) decltype(v._value)()
92   Операция — s >> v._value
94 Если (v._status.have_error())
96   Операция — new(BOOST_OUTCOME_ADDRESS_OF(v._error)) decltype(v._error)()
97   Операция — s >> v._error
99 Возвращает s
```

<a id="sym-1716165"></a>

## detail::value_storage_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 101 · function

```
std::istream & detail::value_storage_in(std::istream & s,ValueStorage<void,E> & v)
```

Границы Ctags · строки 101–116

```
103 Операция — using type = ValueStorage<void, E>;
104 Вызывает v.~type()
105 Операция — new(&v) type
106 Объявляет — uint16_t x, y;
107 Операция — s >> x >> y
108 Записывает в v._status.status_value значение static_cast<detail::status>(x)
109 Записывает в v._status.spare_storage_value значение y
110 Если (v._status.have_error())
112   Операция — new(BOOST_OUTCOME_ADDRESS_OF(v._error)) decltype(v._error)()
113   Операция — s >> v._error
115 Возвращает s
```

<a id="sym-1716166"></a>

## detail::value_storage_in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 117 · function

```
std::istream & detail::value_storage_in(std::istream & s,ValueStorage<T,void> & v)
```

Границы Ctags · строки 117–132

```
119 Операция — using type = ValueStorage<T, void>;
120 Вызывает v.~type()
121 Операция — new(&v) type
122 Объявляет — uint16_t x, y;
123 Операция — s >> x >> y
124 Записывает в v._status.status_value значение static_cast<detail::status>(x)
125 Записывает в v._status.spare_storage_value значение y
126 Если (v._status.have_value())
128   Операция — new(BOOST_OUTCOME_ADDRESS_OF(v._value)) decltype(v._value)()
129   Операция — s >> v._value
131 Возвращает s
```

<a id="sym-1716167"></a>

## detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 133 · function

```
std::istream & detail::operator >>(std::istream & s,value_storage_trivial<T,E> & v)
```

Возвращает результат value_storage_in с аргументами s, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–133

```
133 Возвращает value_storage_in(s, v)
```

<a id="sym-1716168"></a>

## detail::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 134 · function

```
std::istream & detail::operator >>(std::istream & s,value_storage_nontrivial<T,E> & v)
```

Возвращает результат value_storage_in с аргументами s, v. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–134

```
134 Возвращает value_storage_in(s, v)
```

<a id="sym-1716169"></a>

## detail::safe_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 137 · function

```
detail::safe_message(T &&)
```

AST · строки 137–137

```
137 Возвращает {}
```

<a id="sym-1716170"></a>

## detail::safe_message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 138 · function

```
std::string detail::safe_message(const std::error_code & ec)
```

AST · строки 138–138

```
138 Возвращает " (" + ec.message() + ")"
```

<a id="sym-1716171"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 144 · function

```
BOOST_OUTCOME_TEMPLATE(class R,class S,class P)
```

Границы Ctags · строки 144–154

```
148 Операция — s >> v._iostreams_state()
149 Если (v.has_error())
151   Операция — s >> v.assume_error()
153 Возвращает s
```

<a id="sym-1716172"></a>

## print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 172 · function

```
std::string print(const basic_result<R,S,P> & v)
```

AST · строки 172–184

```
174 Объявляет — std::stringstream s;
175 Если (v.has_value())
177   Операция — s << v.value()
179 Если (v.has_error())
181   Операция — s << v.error() << detail::safe_message(v.error())
183 Возвращает s.str()
```

<a id="sym-1716173"></a>

## print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 188 · function

```
std::string print(const basic_result<void,S,P> & v)
```

AST · строки 188–200

```
190 Объявляет — std::stringstream s;
191 Если (v.has_value())
193   Операция — s << "(+void)"
195 Если (v.has_error())
197   Операция — s << v.error() << detail::safe_message(v.error())
199 Возвращает s.str()
```

<a id="sym-1716174"></a>

## print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 204 · function

```
std::string print(const basic_result<R,void,P> & v)
```

AST · строки 204–216

```
206 Объявляет — std::stringstream s;
207 Если (v.has_value())
209   Операция — s << v.value()
211 Если (v.has_error())
213   Операция — s << "(-void)"
215 Возвращает s.str()
```

<a id="sym-1716175"></a>

## print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 220 · function

```
std::string print(const basic_result<void,void,P> & v)
```

AST · строки 220–232

```
222 Объявляет — std::stringstream s;
223 Если (v.has_value())
225   Операция — s << "(+void)"
227 Если (v.has_error())
229   Операция — s << "(-void)"
231 Возвращает s.str()
```

<a id="sym-1716176"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 237 · function

```
BOOST_OUTCOME_TEMPLATE(class R,class S,class P,class N)
```

Границы Ctags · строки 237–251

```
241 Операция — s >> v._iostreams_state()
242 Если (v.has_error())
244   Операция — s >> v.assume_error()
246 Если (v.has_exception())
248   Операция — s >> v.assume_exception()
250 Возвращает s
```

<a id="sym-1716177"></a>

## print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/iostream_support.hpp, строка 273 · function

```
std::string print(const outcome<R,S,P,N> & v)
```

AST с фрагментами · строки 273–312

```
275 Объявляет — std::stringstream s;
276 Объявляет — int total = static_cast<int>(v.has_value()) + static_cast<int>(v.has_error()) + static_cast<int>(v.has_exception());
277 Если (total > 1)
279   Операция — s << "{ "
281 Операция — s << print(static_cast<const basic_result<R, S, N> &>(static_cast<const detail::basic_result_final<R, S, N> &>(v)))
282 Если (total > 1)
284   Операция — s << ", "
286 Если (v.has_exception())
288   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
289     Защищённый блок — try
291       Вызывает rethrow_exception(v.exception())
293       Обработчик исключения — catch(const std::system_error &e)
295         Операция — s << "std::system_error code " << e.code() << ": " << e.what()
297       Обработчик исключения — catch(const std::exception &e)
299         Операция — s << "std::exception: " << e.what()
301     Фрагмент с неоднозначным синтаксисом — catch(...)
304   Операция — s << "unknown exception"
307 Если (total > 1)
309   Операция — s << " }"
311 Возвращает s.str()
```

<a id="sym-1716178"></a>

## policy::all_narrow::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/all_narrow.hpp, строка 45 · function

```
void policy::all_narrow::wide_value_check(Impl && self)
```

AST · строки 45–45

```
45 Вызывает base::narrow_value_check(static_cast<Impl &&>(self))
```

<a id="sym-1716179"></a>

## policy::all_narrow::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/all_narrow.hpp, строка 46 · function

```
void policy::all_narrow::wide_error_check(Impl && self)
```

AST · строки 46–46

```
46 Вызывает base::narrow_error_check(static_cast<Impl &&>(self))
```

<a id="sym-1716180"></a>

## policy::all_narrow::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/all_narrow.hpp, строка 47 · function

```
void policy::all_narrow::wide_exception_check(Impl && self)
```

AST · строки 47–47

```
47 Вызывает base::narrow_exception_check(static_cast<Impl &&>(self))
```

<a id="sym-1716181"></a>

## hooks::hook_result_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 47 · function

```
void hooks::hook_result_construction(T *,U &&)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1716182"></a>

## hooks::hook_result_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 51 · function

```
void hooks::hook_result_copy_construction(T *,U &&)
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1716183"></a>

## hooks::hook_result_move_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 55 · function

```
void hooks::hook_result_move_construction(T *,U &&)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1716184"></a>

## hooks::hook_result_in_place_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 60 · function

```
void hooks::hook_result_in_place_construction(T *,in_place_type_t<U>,Args &&...)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1716185"></a>

## hooks::hook_outcome_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 66 · function

```
void hooks::hook_outcome_construction(T *,U &&...)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1716186"></a>

## hooks::hook_outcome_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 70 · function

```
void hooks::hook_outcome_copy_construction(T *,U &&)
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-1716187"></a>

## hooks::hook_outcome_move_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 74 · function

```
void hooks::hook_outcome_move_construction(T *,U &&)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-1716188"></a>

## hooks::hook_outcome_in_place_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 79 · function

```
void hooks::hook_outcome_in_place_construction(T *,in_place_type_t<U>,Args &&...)
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1716189"></a>

## policy::base::_silence_unused

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 96 · function

```
void policy::base::_silence_unused(Args &&...)
```

AST · строки 96–96

```
96 Пустое тело функции.
```

<a id="sym-1716190"></a>

## policy::base::_make_ub

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 98 · function

```
void policy::base::_make_ub(Impl && self)
```

AST · строки 98–98

```
98 Возвращает detail::make_ub(static_cast<Impl &&>(self))
```

<a id="sym-1716191"></a>

## policy::base::_has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 99 · function

```
bool policy::base::_has_value(Impl && self)
```

Возвращает результат self._state._status.have_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает self._state._status.have_value()
```

<a id="sym-1716192"></a>

## policy::base::_has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 100 · function

```
bool policy::base::_has_error(Impl && self)
```

Возвращает результат self._state._status.have_error без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает self._state._status.have_error()
```

<a id="sym-1716193"></a>

## policy::base::_has_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 101 · function

```
bool policy::base::_has_exception(Impl && self)
```

Возвращает результат self._state._status.have_exception без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает self._state._status.have_exception()
```

<a id="sym-1716194"></a>

## policy::base::_has_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 102 · function

```
bool policy::base::_has_error_is_errno(Impl && self)
```

Возвращает результат self._state._status.have_error_is_errno без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–102

```
102 Возвращает self._state._status.have_error_is_errno()
```

<a id="sym-1716195"></a>

## policy::base::_set_has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 104 · function

```
void policy::base::_set_has_value(Impl && self,bool v)
```

Передаёт управление self._state._status.set_have_value с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает self._state._status.set_have_value(v)
```

<a id="sym-1716196"></a>

## policy::base::_set_has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 105 · function

```
void policy::base::_set_has_error(Impl && self,bool v)
```

Передаёт управление self._state._status.set_have_error с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает self._state._status.set_have_error(v)
```

<a id="sym-1716197"></a>

## policy::base::_set_has_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 106 · function

```
void policy::base::_set_has_exception(Impl && self,bool v)
```

Передаёт управление self._state._status.set_have_exception с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 106–106

```
106 Вызывает self._state._status.set_have_exception(v)
```

<a id="sym-1716198"></a>

## policy::base::_set_has_error_is_errno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 107 · function

```
void policy::base::_set_has_error_is_errno(Impl && self,bool v)
```

Передаёт управление self._state._status.set_have_error_is_errno с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает self._state._status.set_have_error_is_errno(v)
```

<a id="sym-1716199"></a>

## policy::base::_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 109 · function

```
auto && policy::base::_value(Impl && self)
```

Границы Ctags · строки 109–109

```
109 Возвращает static_cast<Impl &&>(self)._state._value
```

<a id="sym-1716200"></a>

## policy::base::_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 110 · function

```
auto && policy::base::_error(Impl && self)
```

Границы Ctags · строки 110–110

```
110 Возвращает static_cast<Impl &&>(self)._state._error
```

<a id="sym-1716201"></a>

## policy::base::_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 113 · prototype

```
auto && policy::base::_exception(Impl && self)
```

[Разбор связанной реализации](symbols-1716.md#sym-1715322)

<a id="sym-1716202"></a>

## policy::base::on_result_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 115 · function

```
void policy::base::on_result_construction(T * inst,U && v)
```

AST · строки 115–124

```
117 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
118   Объявляет — using namespace hooks;
119   Вызывает hook_result_construction(inst, static_cast<U &&>(v))
120   Ветка препроцессора — #else
121     Операция — (void) inst
122     Операция — (void) v
```

<a id="sym-1716203"></a>

## policy::base::on_result_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 125 · function

```
void policy::base::on_result_copy_construction(T * inst,U && v)
```

AST · строки 125–134

```
127 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
128   Объявляет — using namespace hooks;
129   Вызывает hook_result_copy_construction(inst, static_cast<U &&>(v))
130   Ветка препроцессора — #else
131     Операция — (void) inst
132     Операция — (void) v
```

<a id="sym-1716204"></a>

## policy::base::on_result_move_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 135 · function

```
void policy::base::on_result_move_construction(T * inst,U && v)
```

AST · строки 135–144

```
137 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
138   Объявляет — using namespace hooks;
139   Вызывает hook_result_move_construction(inst, static_cast<U &&>(v))
140   Ветка препроцессора — #else
141     Операция — (void) inst
142     Операция — (void) v
```

<a id="sym-1716205"></a>

## policy::base::on_result_in_place_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 146 · function

```
void policy::base::on_result_in_place_construction(T * inst,in_place_type_t<U> _,Args &&...args)
```

AST · строки 146–156

```
148 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
149   Объявляет — using namespace hooks;
150   Вызывает hook_result_in_place_construction(inst, _, static_cast<Args &&>(args)...)
151   Ветка препроцессора — #else
152     Операция — (void) inst
153     Операция — (void) _
154     Вызывает _silence_unused(static_cast<Args &&>(args)...)
```

<a id="sym-1716206"></a>

## policy::base::on_outcome_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 158 · function

```
void policy::base::on_outcome_construction(T * inst,U &&...args)
```

AST · строки 158–167

```
160 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
161   Объявляет — using namespace hooks;
162   Вызывает hook_outcome_construction(inst, static_cast<U &&>(args)...)
163   Ветка препроцессора — #else
164     Операция — (void) inst
165     Вызывает _silence_unused(static_cast<U &&>(args)...)
```

<a id="sym-1716207"></a>

## policy::base::on_outcome_copy_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 168 · function

```
void policy::base::on_outcome_copy_construction(T * inst,U && v)
```

AST · строки 168–177

```
170 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
171   Объявляет — using namespace hooks;
172   Вызывает hook_outcome_copy_construction(inst, static_cast<U &&>(v))
173   Ветка препроцессора — #else
174     Операция — (void) inst
175     Операция — (void) v
```

<a id="sym-1716208"></a>

## policy::base::on_outcome_move_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 178 · function

```
void policy::base::on_outcome_move_construction(T * inst,U && v)
```

AST · строки 178–187

```
180 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
181   Объявляет — using namespace hooks;
182   Вызывает hook_outcome_move_construction(inst, static_cast<U &&>(v))
183   Ветка препроцессора — #else
184     Операция — (void) inst
185     Операция — (void) v
```

<a id="sym-1716209"></a>

## policy::base::on_outcome_in_place_construction

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 189 · function

```
void policy::base::on_outcome_in_place_construction(T * inst,in_place_type_t<U> _,Args &&...args)
```

AST · строки 189–199

```
191 Ветка препроцессора — #if BOOST_OUTCOME_ENABLE_LEGACY_SUPPORT_FOR < 220
192   Объявляет — using namespace hooks;
193   Вызывает hook_outcome_in_place_construction(inst, _, static_cast<Args &&>(args)...)
194   Ветка препроцессора — #else
195     Операция — (void) inst
196     Операция — (void) _
197     Вызывает _silence_unused(static_cast<Args &&>(args)...)
```

<a id="sym-1716210"></a>

## policy::base::narrow_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 201 · function

```
void policy::base::narrow_value_check(Impl && self)
```

AST · строки 201–207

```
203 Если (!_has_value(self))
205   Вызывает _make_ub(self)
```

<a id="sym-1716211"></a>

## policy::base::narrow_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 208 · function

```
void policy::base::narrow_error_check(Impl && self)
```

AST · строки 208–214

```
210 Если (!_has_error(self))
212   Вызывает _make_ub(self)
```

<a id="sym-1716212"></a>

## policy::base::narrow_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/base.hpp, строка 215 · function

```
void policy::base::narrow_exception_check(Impl && self)
```

AST · строки 215–221

```
217 Если (!_has_exception(self))
219   Вызывает _make_ub(self)
```

<a id="sym-1716213"></a>

## policy::fail_to_compile_observers::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/fail_to_compile_observers.hpp, строка 50 · function

```
void policy::fail_to_compile_observers::wide_value_check(Impl &&)
```

AST с фрагментами · строки 50–50

```
50 Операция — static_assert(!std::is_same<Impl, Impl>::value, BOOST_OUTCOME_FAIL_TO_COMPILE_OBSERVERS_MESSAGE);
```

<a id="sym-1716214"></a>

## policy::fail_to_compile_observers::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/fail_to_compile_observers.hpp, строка 51 · function

```
void policy::fail_to_compile_observers::wide_error_check(Impl &&)
```

AST с фрагментами · строки 51–51

```
51 Операция — static_assert(!std::is_same<Impl, Impl>::value, BOOST_OUTCOME_FAIL_TO_COMPILE_OBSERVERS_MESSAGE);
```

<a id="sym-1716215"></a>

## policy::fail_to_compile_observers::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/fail_to_compile_observers.hpp, строка 52 · function

```
void policy::fail_to_compile_observers::wide_exception_check(Impl &&)
```

AST с фрагментами · строки 52–52

```
52 Операция — static_assert(!std::is_same<Impl, Impl>::value, BOOST_OUTCOME_FAIL_TO_COMPILE_OBSERVERS_MESSAGE);
```

<a id="sym-1716216"></a>

## policy::error_code_throw_as_system_error::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/outcome_error_code_throw_as_system_error.hpp, строка 45 · function

```
void policy::error_code_throw_as_system_error::wide_value_check(Impl && self)
```

AST · строки 45–60

```
47 Если (!base::_has_value(std::forward<Impl>(self)))
49   Если (base::_has_exception(std::forward<Impl>(self)))
51     Операция — detail::_rethrow_exception<trait::is_exception_ptr_available<E>::value>{base::_exception<T, EC, E, error_code_throw_as_system_error>(std::forward<Impl>(self))}
53   Если (base::_has_error(std::forward<Impl>(self)))
56     Вызывает outcome_throw_as_system_error_with_payload(base::_error(std::forward<Impl>(self)))
58   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no value"))
```

<a id="sym-1716217"></a>

## policy::error_code_throw_as_system_error::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/outcome_error_code_throw_as_system_error.hpp, строка 61 · function

```
void policy::error_code_throw_as_system_error::wide_error_check(Impl && self)
```

AST · строки 61–67

```
63 Если (!base::_has_error(std::forward<Impl>(self)))
65   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no error"))
```

<a id="sym-1716218"></a>

## policy::error_code_throw_as_system_error::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/outcome_error_code_throw_as_system_error.hpp, строка 68 · function

```
void policy::error_code_throw_as_system_error::wide_exception_check(Impl && self)
```

AST · строки 68–74

```
70 Если (!base::_has_exception(std::forward<Impl>(self)))
72   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no exception"))
```

<a id="sym-1716219"></a>

## policy::exception_ptr_rethrow::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/outcome_exception_ptr_rethrow.hpp, строка 45 · function

```
void policy::exception_ptr_rethrow::wide_value_check(Impl && self)
```

AST · строки 45–59

```
47 Если (!base::_has_value(std::forward<Impl>(self)))
49   Если (base::_has_exception(std::forward<Impl>(self)))
51     Операция — detail::_rethrow_exception<trait::is_exception_ptr_available<E>::value>{base::_exception<T, EC, E, exception_ptr_rethrow>(std::forward<Impl>(self))}
53   Если (base::_has_error(std::forward<Impl>(self)))
55     Операция — detail::_rethrow_exception<trait::is_exception_ptr_available<EC>::value>{base::_error(std::forward<Impl>(self))}
57   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no value"))
```

<a id="sym-1716220"></a>

## policy::exception_ptr_rethrow::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/outcome_exception_ptr_rethrow.hpp, строка 60 · function

```
void policy::exception_ptr_rethrow::wide_error_check(Impl && self)
```

AST · строки 60–66

```
62 Если (!base::_has_error(std::forward<Impl>(self)))
64   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no error"))
```

<a id="sym-1716221"></a>

## policy::exception_ptr_rethrow::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/outcome_exception_ptr_rethrow.hpp, строка 67 · function

```
void policy::exception_ptr_rethrow::wide_exception_check(Impl && self)
```

AST · строки 67–73

```
69 Если (!base::_has_exception(std::forward<Impl>(self)))
71   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no exception"))
```

<a id="sym-1716222"></a>

## policy::error_code_throw_as_system_error::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/result_error_code_throw_as_system_error.hpp, строка 49 · function

```
void policy::error_code_throw_as_system_error::wide_value_check(Impl && self)
```

AST · строки 49–60

```
51 Если (!base::_has_value(std::forward<Impl>(self)))
53   Если (base::_has_error(std::forward<Impl>(self)))
56     Вызывает outcome_throw_as_system_error_with_payload(base::_error(std::forward<Impl>(self)))
58   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access("no value"))
```

<a id="sym-1716223"></a>

## policy::error_code_throw_as_system_error::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/result_error_code_throw_as_system_error.hpp, строка 61 · function

```
void policy::error_code_throw_as_system_error::wide_error_check(Impl && self)
```

AST · строки 61–67

```
63 Если (!base::_has_error(std::forward<Impl>(self)))
65   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access("no error"))
```

<a id="sym-1716224"></a>

## policy::exception_ptr_rethrow::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/result_exception_ptr_rethrow.hpp, строка 47 · function

```
void policy::exception_ptr_rethrow::wide_value_check(Impl && self)
```

AST · строки 47–58

```
49 Если (!base::_has_value(std::forward<Impl>(self)))
51   Если (base::_has_error(std::forward<Impl>(self)))
54     Вызывает rethrow_exception(policy::exception_ptr(base::_error(std::forward<Impl>(self))))
56   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access("no value"))
```

<a id="sym-1716225"></a>

## policy::exception_ptr_rethrow::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/result_exception_ptr_rethrow.hpp, строка 59 · function

```
void policy::exception_ptr_rethrow::wide_error_check(Impl && self)
```

AST · строки 59–65

```
61 Если (!base::_has_error(std::forward<Impl>(self)))
63   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access("no error"))
```

<a id="sym-1716226"></a>

## policy::terminate::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/terminate.hpp, строка 47 · function

```
void policy::terminate::wide_value_check(Impl && self)
```

AST · строки 47–53

```
49 Если (!base::_has_value(static_cast<Impl &&>(self)))
51   Вызывает std::abort()
```

<a id="sym-1716227"></a>

## policy::terminate::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/terminate.hpp, строка 54 · function

```
void policy::terminate::wide_error_check(Impl && self)
```

AST · строки 54–60

```
56 Если (!base::_has_error(static_cast<Impl &&>(self)))
58   Вызывает std::abort()
```

<a id="sym-1716228"></a>

## policy::terminate::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/terminate.hpp, строка 61 · function

```
void policy::terminate::wide_exception_check(Impl && self)
```

AST · строки 61–67

```
63 Если (!base::_has_exception(static_cast<Impl &&>(self)))
65   Вызывает std::abort()
```

<a id="sym-1716229"></a>

## policy::throw_bad_result_access::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/throw_bad_result_access.hpp, строка 46 · function

```
void policy::throw_bad_result_access::wide_value_check(Impl && self)
```

AST · строки 46–52

```
48 Если (!base::_has_value(std::forward<Impl>(self)))
50   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no value"))
```

<a id="sym-1716230"></a>

## policy::throw_bad_result_access::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/throw_bad_result_access.hpp, строка 53 · function

```
void policy::throw_bad_result_access::wide_error_check(Impl && self)
```

AST · строки 53–59

```
55 Если (!base::_has_error(std::forward<Impl>(self)))
57   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no error"))
```

<a id="sym-1716231"></a>

## policy::throw_bad_result_access::wide_exception_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/throw_bad_result_access.hpp, строка 60 · function

```
void policy::throw_bad_result_access::wide_exception_check(Impl && self)
```

AST · строки 60–66

```
62 Если (!base::_has_exception(std::forward<Impl>(self)))
64   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_outcome_access("no exception"))
```

<a id="sym-1716232"></a>

## policy::throw_bad_result_access::wide_value_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/throw_bad_result_access.hpp, строка 70 · function

```
void policy::throw_bad_result_access::wide_value_check(Impl && self)
```

AST · строки 70–80

```
72 Если (!base::_has_value(std::forward<Impl>(self)))
74   Если (base::_has_error(std::forward<Impl>(self)))
76     Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access_with<EC>(base::_error(std::forward<Impl>(self))))
78   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access("no value"))
```

<a id="sym-1716233"></a>

## policy::throw_bad_result_access::wide_error_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/policy/throw_bad_result_access.hpp, строка 81 · function

```
void policy::throw_bad_result_access::wide_error_check(Impl && self)
```

AST · строки 81–87

```
83 Если (!base::_has_error(std::forward<Impl>(self)))
85   Вызывает BOOST_OUTCOME_THROW_EXCEPTION(bad_result_access("no error"))
```

<a id="sym-1716234"></a>

## std::basic_outcome_failure_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/std_outcome.hpp, строка 41 · function

```
exception_ptr std::basic_outcome_failure_exception_from_error(const error_code & ec)
```

AST · строки 41–41

```
41 Возвращает make_exception_ptr(system_error(ec))
```

<a id="sym-1716235"></a>

## success_type::success_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 50 · prototype

```
success_type::success_type()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716236"></a>

## success_type::success_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 51 · prototype

```
success_type::success_type(const success_type &)
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716237"></a>

## success_type::success_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 52 · prototype

```
success_type::success_type(success_type &&)
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716238"></a>

## success_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 53 · prototype

```
success_type & success_type::operator =(const success_type &)
```

Явное объявление · строки 53–53

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716239"></a>

## success_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 54 · prototype

```
success_type & success_type::operator =(success_type &&)
```

Явное объявление · строки 54–54

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716240"></a>

## success_type::~success_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 55 · prototype

```
success_type::~success_type()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716241"></a>

## success_type::success_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 58 · function

```
success_type::success_type(U && v,uint16_t spare_storage=0)
```

AST · строки 58–62

```
59 Инициализирует — : _value(static_cast<U &&>(v)) // NOLINT , _spare_storage(spare_storage)
61 Пустое тело функции.
```

<a id="sym-1716242"></a>

## success_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 64 · function

```
value_type & success_type::value()
```

Границы Ctags · строки 64–64

```
64 Возвращает _value
```

<a id="sym-1716243"></a>

## success_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 65 · function

```
const value_type & success_type::value() const
```

Границы Ctags · строки 65–65

```
65 Возвращает _value
```

<a id="sym-1716244"></a>

## success_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 66 · function

```
value_type && success_type::value()
```

Границы Ctags · строки 66–66

```
66 Возвращает static_cast<value_type &&>(_value)
```

<a id="sym-1716245"></a>

## success_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 67 · function

```
const value_type && success_type::value() const
```

Границы Ctags · строки 67–67

```
67 Возвращает static_cast<value_type &&>(_value)
```

<a id="sym-1716246"></a>

## success_type::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 69 · function

```
uint16_t success_type::spare_storage() const
```

AST · строки 69–69

```
69 Возвращает _spare_storage
```

<a id="sym-1716247"></a>

## success_type::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 75 · function

```
uint16_t success_type::spare_storage() const
```

AST · строки 75–75

```
75 Возвращает 0
```

<a id="sym-1716248"></a>

## success

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 80 · function

```
success_type<void> success()
```

AST · строки 80–83

```
82 Возвращает success_type<void>{}
```

<a id="sym-1716249"></a>

## BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 88 · function

```
class:T BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (std::is_copy_constructible<T>::value))
```

Границы Ctags · строки 88–92

```
91 Возвращает success_type<std::decay_t<T>>{v, spare_storage}
```

<a id="sym-1716250"></a>

## BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 97 · function

```
class:T BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (std::is_move_constructible<T>::value))
```

Границы Ctags · строки 97–101

```
100 Возвращает success_type<std::decay_t<T>>{static_cast<T &&>(v), spare_storage}
```

<a id="sym-1716251"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 125 · prototype

```
failure_type::failure_type()
```

Явное объявление · строки 125–125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716252"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 126 · prototype

```
failure_type::failure_type(const failure_type &)
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716253"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 127 · prototype

```
failure_type::failure_type(failure_type &&)
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716254"></a>

## failure_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 128 · prototype

```
failure_type & failure_type::operator =(const failure_type &)
```

Явное объявление · строки 128–128

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716255"></a>

## failure_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 129 · prototype

```
failure_type & failure_type::operator =(failure_type &&)
```

Явное объявление · строки 129–129

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716256"></a>

## failure_type::~failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 130 · prototype

```
failure_type::~failure_type()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716257"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 132 · function

```
failure_type::failure_type(U && u,V && v,uint16_t spare_storage=0)
```

AST · строки 132–139

```
133 Инициализирует — : _error(static_cast<U &&>(u)) , _exception(static_cast<V &&>(v)) , _have_error(true) , _have_exception(true) , _spare_storage(spare_storage)
138 Пустое тело функции.
```

<a id="sym-1716258"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 141 · function

```
failure_type::failure_type(in_place_type_t<error_type>,U && u,uint16_t spare_storage=0,error_init_tag=error_init_tag ())
```

AST · строки 141–147

```
142 Инициализирует — : _error(static_cast<U &&>(u)) , _exception() , _have_error(true) , _spare_storage(spare_storage)
146 Пустое тело функции.
```

<a id="sym-1716259"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 149 · function

```
failure_type::failure_type(in_place_type_t<exception_type>,U && u,uint16_t spare_storage=0,exception_init_tag=exception_init_tag ())
```

AST · строки 149–156

```
151 Инициализирует — : _error() , _exception(static_cast<U &&>(u)) , _have_exception(true) , _spare_storage(spare_storage)
155 Пустое тело функции.
```

<a id="sym-1716260"></a>

## failure_type::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 158 · function

```
bool failure_type::has_error() const
```

AST · строки 158–158

```
158 Возвращает _have_error
```

<a id="sym-1716261"></a>

## failure_type::has_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 159 · function

```
bool failure_type::has_exception() const
```

AST · строки 159–159

```
159 Возвращает _have_exception
```

<a id="sym-1716262"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 161 · function

```
error_type & failure_type::error()
```

Границы Ctags · строки 161–161

```
161 Возвращает _error
```

<a id="sym-1716263"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 162 · function

```
const error_type & failure_type::error() const
```

Границы Ctags · строки 162–162

```
162 Возвращает _error
```

<a id="sym-1716264"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 163 · function

```
error_type && failure_type::error()
```

Границы Ctags · строки 163–163

```
163 Возвращает static_cast<error_type &&>(_error)
```

<a id="sym-1716265"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 164 · function

```
const error_type && failure_type::error() const
```

Границы Ctags · строки 164–164

```
164 Возвращает static_cast<error_type &&>(_error)
```

<a id="sym-1716266"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 166 · function

```
exception_type & failure_type::exception()
```

Границы Ctags · строки 166–166

```
166 Возвращает _exception
```

<a id="sym-1716267"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 167 · function

```
const exception_type & failure_type::exception() const
```

Границы Ctags · строки 167–167

```
167 Возвращает _exception
```

<a id="sym-1716268"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 168 · function

```
exception_type && failure_type::exception()
```

Границы Ctags · строки 168–168

```
168 Возвращает static_cast<exception_type &&>(_exception)
```

<a id="sym-1716269"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 169 · function

```
const exception_type && failure_type::exception() const
```

Границы Ctags · строки 169–169

```
169 Возвращает static_cast<exception_type &&>(_exception)
```

<a id="sym-1716270"></a>

## failure_type::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 171 · function

```
uint16_t failure_type::spare_storage() const
```

AST · строки 171–171

```
171 Возвращает _spare_storage
```

<a id="sym-1716271"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 183 · prototype

```
failure_type::failure_type()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716272"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 184 · prototype

```
failure_type::failure_type(const failure_type &)
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716273"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 185 · prototype

```
failure_type::failure_type(failure_type &&)
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716274"></a>

## failure_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 186 · prototype

```
failure_type & failure_type::operator =(const failure_type &)
```

Явное объявление · строки 186–186

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716275"></a>

## failure_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 187 · prototype

```
failure_type & failure_type::operator =(failure_type &&)
```

Явное объявление · строки 187–187

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716276"></a>

## failure_type::~failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 188 · prototype

```
failure_type::~failure_type()
```

Явное объявление · строки 188–188

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716277"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 191 · function

```
failure_type::failure_type(U && u,uint16_t spare_storage=0)
```

AST · строки 191–195

```
192 Инициализирует — : _error(static_cast<U &&>(u)) // NOLINT , _spare_storage(spare_storage)
194 Пустое тело функции.
```

<a id="sym-1716278"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 197 · function

```
error_type & failure_type::error()
```

Границы Ctags · строки 197–197

```
197 Возвращает _error
```

<a id="sym-1716279"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 198 · function

```
const error_type & failure_type::error() const
```

Границы Ctags · строки 198–198

```
198 Возвращает _error
```

<a id="sym-1716280"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 199 · function

```
error_type && failure_type::error()
```

Границы Ctags · строки 199–199

```
199 Возвращает static_cast<error_type &&>(_error)
```

<a id="sym-1716281"></a>

## failure_type::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 200 · function

```
const error_type && failure_type::error() const
```

Границы Ctags · строки 200–200

```
200 Возвращает static_cast<error_type &&>(_error)
```

<a id="sym-1716282"></a>

## failure_type::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 202 · function

```
uint16_t failure_type::spare_storage() const
```

AST · строки 202–202

```
202 Возвращает _spare_storage
```

<a id="sym-1716283"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 214 · prototype

```
failure_type::failure_type()
```

Явное объявление · строки 214–214

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716284"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 215 · prototype

```
failure_type::failure_type(const failure_type &)
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716285"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 216 · prototype

```
failure_type::failure_type(failure_type &&)
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716286"></a>

## failure_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 217 · prototype

```
failure_type & failure_type::operator =(const failure_type &)
```

Явное объявление · строки 217–217

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716287"></a>

## failure_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 218 · prototype

```
failure_type & failure_type::operator =(failure_type &&)
```

Явное объявление · строки 218–218

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716288"></a>

## failure_type::~failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 219 · prototype

```
failure_type::~failure_type()
```

Явное объявление · строки 219–219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716289"></a>

## failure_type::failure_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 222 · function

```
failure_type::failure_type(V && v,uint16_t spare_storage=0)
```

AST · строки 222–226

```
223 Инициализирует — : _exception(static_cast<V &&>(v)) // NOLINT , _spare_storage(spare_storage)
225 Пустое тело функции.
```

<a id="sym-1716290"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 228 · function

```
exception_type & failure_type::exception()
```

Границы Ctags · строки 228–228

```
228 Возвращает _exception
```

<a id="sym-1716291"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 229 · function

```
const exception_type & failure_type::exception() const
```

Границы Ctags · строки 229–229

```
229 Возвращает _exception
```

<a id="sym-1716292"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 230 · function

```
exception_type && failure_type::exception()
```

Границы Ctags · строки 230–230

```
230 Возвращает static_cast<exception_type &&>(_exception)
```

<a id="sym-1716293"></a>

## failure_type::exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 231 · function

```
const exception_type && failure_type::exception() const
```

Границы Ctags · строки 231–231

```
231 Возвращает static_cast<exception_type &&>(_exception)
```

<a id="sym-1716294"></a>

## failure_type::spare_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 233 · function

```
uint16_t failure_type::spare_storage() const
```

AST · строки 233–233

```
233 Возвращает _spare_storage
```

<a id="sym-1716295"></a>

## BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 239 · function

```
class:EC BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (std::is_copy_constructible<EC>::value))
```

Границы Ctags · строки 239–243

```
242 Возвращает failure_type<std::decay_t<EC>>{v, spare_storage}
```

<a id="sym-1716296"></a>

## BOOST_OUTCOME_TREQUIRES

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 248 · function

```
class:EC BOOST_OUTCOME_TREQUIRES(BOOST_OUTCOME_TPRED (std::is_move_constructible<EC>::value))
```

Границы Ctags · строки 248–252

```
251 Возвращает failure_type<std::decay_t<EC>>{static_cast<EC &&>(v), spare_storage}
```

<a id="sym-1716297"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 256 · function

```
BOOST_OUTCOME_TEMPLATE(class EC,class E)
```

Границы Ctags · строки 256–261

```
260 Возвращает failure_type<std::decay_t<EC>, std::decay_t<E>>{v, w, spare_storage}
```

<a id="sym-1716298"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 265 · function

```
BOOST_OUTCOME_TEMPLATE(class EC,class E)
```

Границы Ctags · строки 265–270

```
269 Возвращает failure_type<std::decay_t<EC>, std::decay_t<E>>{v, static_cast<E &&>(w), spare_storage}
```

<a id="sym-1716299"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 274 · function

```
BOOST_OUTCOME_TEMPLATE(class EC,class E)
```

Границы Ctags · строки 274–279

```
278 Возвращает failure_type<std::decay_t<EC>, std::decay_t<E>>{static_cast<EC &&>(v), w, spare_storage}
```

<a id="sym-1716300"></a>

## BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/success_failure.hpp, строка 283 · function

```
BOOST_OUTCOME_TEMPLATE(class EC,class E)
```

Границы Ctags · строки 283–288

```
287 Возвращает failure_type<std::decay_t<EC>, std::decay_t<E>>{static_cast<EC &&>(v), static_cast<E &&>(w), spare_storage}
```

<a id="sym-1716301"></a>

## trait::detail::declval

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/trait.hpp, строка 81 · prototype

```
std::add_rvalue_reference_t<devoid<T>> trait::detail::declval()
```

Реализация для этой записи пока не установлена.

<a id="sym-1716302"></a>

## detail::BOOST_OUTCOME_TEMPLATE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 62 · function

```
detail::BOOST_OUTCOME_TEMPLATE(class T,class R=decltype(std::declval<T> ().as_failure ()) )
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–68

```
67 Возвращает true
```

<a id="sym-1716303"></a>

## detail::has_as_failure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 69 · function

```
bool detail::has_as_failure(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–72

```
71 Возвращает false
```

<a id="sym-1716304"></a>

## detail::has_assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 75 · function

```
detail::has_assume_error(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–78

```
77 Возвращает true
```

<a id="sym-1716305"></a>

## detail::has_assume_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 79 · function

```
bool detail::has_assume_error(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–82

```
81 Возвращает false
```

<a id="sym-1716306"></a>

## detail::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 85 · function

```
detail::has_error(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–88

```
87 Возвращает true
```

<a id="sym-1716307"></a>

## detail::has_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 89 · function

```
bool detail::has_error(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–92

```
91 Возвращает false
```

<a id="sym-1716308"></a>

## detail::has_assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 95 · function

```
detail::has_assume_value(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–98

```
97 Возвращает true
```

<a id="sym-1716309"></a>

## detail::has_assume_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 99 · function

```
bool detail::has_assume_value(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–102

```
101 Возвращает false
```

<a id="sym-1716310"></a>

## detail::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 105 · function

```
detail::has_value(int)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 105–108

```
107 Возвращает true
```

<a id="sym-1716311"></a>

## detail::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 109 · function

```
bool detail::has_value(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–112

```
111 Возвращает false
```

<a id="sym-1716312"></a>

## try_operation_has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 120 · function

```
try_operation_has_value(T && v,detail::has_value_overload={})
```

Возвращает результат v.has_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 120–123

```
122 Возвращает v.has_value()
```

<a id="sym-1716313"></a>

## try_operation_return_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 130 · function

```
try_operation_return_as(T && v,detail::as_failure_overload={})
```

Границы Ctags · строки 130–133

```
132 Возвращает static_cast<T &&>(v).as_failure()
```

<a id="sym-1716314"></a>

## try_operation_return_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 139 · function

```
try_operation_return_as(T && v,detail::assume_error_overload={})
```

Границы Ctags · строки 139–142

```
141 Возвращает failure(static_cast<T &&>(v).assume_error())
```

<a id="sym-1716315"></a>

## try_operation_return_as

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 148 · function

```
try_operation_return_as(T && v,detail::error_overload={})
```

Границы Ctags · строки 148–151

```
150 Возвращает failure(static_cast<T &&>(v).error())
```

<a id="sym-1716316"></a>

## try_operation_extract_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 158 · function

```
try_operation_extract_value(T && v,detail::assume_value_overload={})
```

Границы Ctags · строки 158–161

```
160 Возвращает static_cast<T &&>(v).assume_value()
```

<a id="sym-1716317"></a>

## try_operation_extract_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/try.hpp, строка 167 · function

```
try_operation_extract_value(T && v,detail::value_overload={})
```

Границы Ctags · строки 167–170

```
169 Возвращает static_cast<T &&>(v).value()
```

<a id="sym-1716318"></a>

## error_from_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/utils.hpp, строка 46 · function

```
BOOST_OUTCOME_V2_NAMESPACE_BEGIN std::error_code error_from_exception(std::exception_ptr && ep=std::current_exception (),std::error_code not_matched=std::make_error_code (std::errc::resource_unavailable_try_again))
```

AST · строки 46–110

```
48 Если (!ep)
50   Возвращает {}
52 Защищённый блок — try
54   Вызывает std::rethrow_exception(ep)
56   Обработчик исключения — catch(const std::invalid_argument & /*unused*/)
58     Записывает в ep значение std::exception_ptr()
59     Возвращает std::make_error_code(std::errc::invalid_argument)
61   Обработчик исключения — catch(const std::domain_error & /*unused*/)
63     Записывает в ep значение std::exception_ptr()
64     Возвращает std::make_error_code(std::errc::argument_out_of_domain)
66   Обработчик исключения — catch(const std::length_error & /*unused*/)
68     Записывает в ep значение std::exception_ptr()
69     Возвращает std::make_error_code(std::errc::argument_list_too_long)
71   Обработчик исключения — catch(const std::out_of_range & /*unused*/)
73     Записывает в ep значение std::exception_ptr()
74     Возвращает std::make_error_code(std::errc::result_out_of_range)
76   Обработчик исключения — catch(const std::logic_error & /*unused*/) /* base class for this group */
78     Записывает в ep значение std::exception_ptr()
79     Возвращает std::make_error_code(std::errc::invalid_argument)
81   Обработчик исключения — catch(const std::system_error &e) /* also catches ios::failure */
83     Записывает в ep значение std::exception_ptr()
84     Возвращает e.code()
86   Обработчик исключения — catch(const std::overflow_error & /*unused*/)
88     Записывает в ep значение std::exception_ptr()
89     Возвращает std::make_error_code(std::errc::value_too_large)
91   Обработчик исключения — catch(const std::range_error & /*unused*/)
93     Записывает в ep значение std::exception_ptr()
94     Возвращает std::make_error_code(std::errc::result_out_of_range)
96   Обработчик исключения — catch(const std::runtime_error & /*unused*/) /* base class for this group */
98     Записывает в ep значение std::exception_ptr()
99     Возвращает std::make_error_code(std::errc::resource_unavailable_try_again)
101   Обработчик исключения — catch(const std::bad_alloc & /*unused*/)
103     Записывает в ep значение std::exception_ptr()
104     Возвращает std::make_error_code(std::errc::not_enough_memory)
106   Обработчик исключения — catch(...)
109 Возвращает not_matched
```

<a id="sym-1716319"></a>

## try_throw_std_exception_from_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/outcome/utils.hpp, строка 115 · function

```
void try_throw_std_exception_from_error(std::error_code ec,const std::string & msg=std::string{})
```

AST с фрагментами · строки 115–140

```
117 Если (!ec || (ec.category() != std::generic_category() #ifndef _WIN32 && ec.category() != std::system_category() #endif ))
123   Завершает вызов без значения
125 Выбор ветви — switch(ec.value())
127   Ветка EINVAL
128     Выбрасывает исключение — throw msg.empty() ? std::invalid_argument("invalid argument") : std::invalid_argument(msg);
129   Ветка EDOM
130     Выбрасывает исключение — throw msg.empty() ? std::domain_error("domain error") : std::domain_error(msg);
131   Ветка E2BIG
132     Выбрасывает исключение — throw msg.empty() ? std::length_error("length error") : std::length_error(msg);
133   Ветка ERANGE
134     Выбрасывает исключение — throw msg.empty() ? std::out_of_range("out of range") : std::out_of_range(msg);
135   Ветка EOVERFLOW
136     Выбрасывает исключение — throw msg.empty() ? std::overflow_error("overflow error") : std::overflow_error(msg);
137   Ветка ENOMEM
138     Выбрасывает исключение — throw std::bad_alloc();
```

<a id="sym-1716320"></a>

## boost::parameter::aux::empty_arg_list::empty_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 78 · function

```
BOOST_CONSTEXPR boost::parameter::aux::empty_arg_list::empty_arg_list(Args &&...)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-1716321"></a>

## boost::parameter::aux::empty_arg_list::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 101 · prototype

```
::boost::parameter::aux::no_tag boost::parameter::aux::empty_arg_list::has_key(KW *)
```

Комментарий исходника

```
Terminator for has_key, indicating that the keyword is unique.
```

<a id="sym-1716322"></a>

## boost::parameter::aux::empty_arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 108 · function

```
BOOST_CONSTEXPR Default & boost::parameter::aux::empty_arg_list::operator [](::boost::parameter::aux::default_<K,Default> x) const
```

AST · строки 108–111

```
110 Возвращает x.value
```

<a id="sym-1716323"></a>

## boost::parameter::aux::empty_arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 115 · function

```
BOOST_CONSTEXPR Default && boost::parameter::aux::empty_arg_list::operator [](::boost::parameter::aux::default_r_<K,Default> x) const
```

AST · строки 115–118

```
117 Возвращает ::std::forward<Default>(x.value)
```

<a id="sym-1716324"></a>

## boost::parameter::aux::empty_arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 126 · function

```
BOOST_CONSTEXPR typename::boost::parameter::aux::result_of0<F>::type boost::parameter::aux::empty_arg_list::operator [](BOOST_PARAMETER_lazy_default_fallback<K,F> x) const
```

Возвращает результат x.compute_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает x.compute_default()
```

<a id="sym-1716325"></a>

## boost::parameter::aux::empty_arg_list::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 137 · prototype

```
ParameterRequirements::has_default boost::parameter::aux::empty_arg_list::satisfies(ParameterRequirements *,ArgPack *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716326"></a>

## boost::parameter::aux::arg_list::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 219 · function

```
BOOST_CONSTEXPR boost::parameter::aux::arg_list::arg_list(TaggedArg const & head,Next const & tail)
```

Границы Ctags · строки 219–224

```
223 Пустое тело функции.
```

<a id="sym-1716327"></a>

## boost::parameter::aux::arg_list::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 231 · function

```
BOOST_CONSTEXPR boost::parameter::aux::arg_list::arg_list(::boost::parameter::aux::value_type_is_not_void,A0 && a0)
```

Границы Ctags · строки 231–255

```
254 Пустое тело функции.
```

<a id="sym-1716328"></a>

## boost::parameter::aux::arg_list::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 258 · function

```
BOOST_CONSTEXPR boost::parameter::aux::arg_list::arg_list(::boost::parameter::aux::value_type_is_void,Args &&...args)
```

Границы Ctags · строки 258–283

```
282 Пустое тело функции.
```

<a id="sym-1716329"></a>

## boost::parameter::aux::arg_list::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 286 · function

```
BOOST_CONSTEXPR boost::parameter::aux::arg_list::arg_list(::boost::parameter::aux::value_type_is_not_void,A0 && a0,A1 && a1,Args &&...args)
```

Границы Ctags · строки 286–314

```
313 Пустое тело функции.
```

<a id="sym-1716330"></a>

## boost::parameter::aux::arg_list::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 349 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::arg_list::has_key(key_type *)
```

Комментарий исходника

```
Overload for key_type, so the assert below will fire
if the same keyword is used again.
```

<a id="sym-1716331"></a>

## boost::parameter::aux::arg_list::get_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 391 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get_default(D const &,::boost::mp11::mp_false) const
```

Возвращает результат this->arg.get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–397

```
396 Возвращает this->arg.get_value()
```

<a id="sym-1716332"></a>

## boost::parameter::aux::arg_list::get_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 402 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get_default(D const & d,::boost::mp11::mp_true) const
```

AST · строки 402–412

```
407 Возвращает ( this->arg.get_value() ? this->arg.get_value().get() : this->arg.get_value().construct(d.value) )
```

<a id="sym-1716333"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 416 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::operator [](::boost::parameter::keyword<key_type> const &) const
```

AST с фрагментами · строки 416–430

```
418 Ветка препроцессора — #if !defined(BOOST_NO_CXX14_CONSTEXPR)
419   Ветка препроцессора — #if defined(BOOST_PARAMETER_CAN_USE_MP11)
420     Операция — static_assert(!_holds_maybe::value, "must not hold maybe");
421     Ветка препроцессора — #elif !( \
426       Вызывает BOOST_MPL_ASSERT_NOT((_holds_maybe))
429 Возвращает this->arg.get_value()
```

<a id="sym-1716334"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 434 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::operator [](::boost::parameter::aux::default_<key_type,Default> const & d) const
```

AST · строки 434–439

```
438 Возвращает this->get_default(d, _holds_maybe())
```

<a id="sym-1716335"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 443 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::operator [](::boost::parameter::aux::default_r_<key_type,Default> const & d) const
```

AST · строки 443–448

```
447 Возвращает this->get_default(d, _holds_maybe())
```

<a id="sym-1716336"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 452 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::operator [](BOOST_PARAMETER_lazy_default_fallback<key_type,Default> const &) const
```

AST с фрагментами · строки 452–468

```
456 Ветка препроцессора — #if !defined(BOOST_NO_CXX14_CONSTEXPR)
457   Ветка препроцессора — #if defined(BOOST_PARAMETER_CAN_USE_MP11)
458     Операция — static_assert(!_holds_maybe::value, "must not hold maybe");
459     Ветка препроцессора — #elif !( \
464       Вызывает BOOST_MPL_ASSERT_NOT((_holds_maybe))
467 Возвращает this->arg.get_value()
```

<a id="sym-1716337"></a>

## boost::parameter::aux::arg_list::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 506 · prototype

```
boost::parameter::aux::arg_list::satisfies(::boost::parameter::aux::parameter_requirements<key_type,Predicate,HasDefault> *,ArgPack *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716338"></a>

## boost::parameter::aux::arg_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 526 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::arg_list<::boost::parameter::aux::tagged_argument<KW,T2>,self> boost::parameter::aux::arg_list::operator ,(::boost::parameter::aux::tagged_argument<KW,T2> const & x) const
```

AST · строки 526–534

```
530 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<KW,T2> , self >(x, *this)
```

<a id="sym-1716339"></a>

## boost::parameter::aux::arg_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 541 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::arg_list<::boost::parameter::aux::tagged_argument_rref<KW,T2>,self> boost::parameter::aux::arg_list::operator ,(::boost::parameter::aux::tagged_argument_rref<KW,T2> const & x) const
```

AST · строки 541–549

```
545 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument_rref<KW,T2> , self >(x, *this)
```

<a id="sym-1716340"></a>

## boost::parameter::aux::empty_arg_list::empty_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 571 · function

```
BOOST_CONSTEXPR boost::parameter::aux::empty_arg_list::empty_arg_list()
```

AST · строки 571–573

```
572 Пустое тело функции.
```

<a id="sym-1716341"></a>

## boost::parameter::aux::empty_arg_list::empty_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 577 · function

```
BOOST_CONSTEXPR boost::parameter::aux::empty_arg_list::empty_arg_list(BOOST_PP_ENUM_PARAMS (BOOST_PARAMETER_COMPOSE_MAX_ARITY,::boost::parameter::void_ BOOST_PP_INTERCEPT))
```

AST · строки 577–584

```
583 Пустое тело функции.
```

<a id="sym-1716342"></a>

## boost::parameter::aux::empty_arg_list::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 600 · prototype

```
::boost::parameter::aux::no_tag boost::parameter::aux::empty_arg_list::has_key(KW *)
```

Комментарий исходника

```
Terminator for has_key, indicating that the keyword is unique.
```

<a id="sym-1716343"></a>

## boost::parameter::aux::empty_arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 623 · function

```
BOOST_CONSTEXPR Default & boost::parameter::aux::empty_arg_list::operator [](::boost::parameter::aux::default_<K,Default> x) const
```

AST · строки 623–626

```
625 Возвращает x.value
```

<a id="sym-1716344"></a>

## boost::parameter::aux::empty_arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 634 · function

```
BOOST_CONSTEXPR typename::boost::parameter::aux::result_of0<F>::type boost::parameter::aux::empty_arg_list::operator [](BOOST_PARAMETER_lazy_default_fallback<K,F> x) const
```

Возвращает результат x.compute_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 634–637

```
636 Возвращает x.compute_default()
```

<a id="sym-1716345"></a>

## boost::parameter::aux::empty_arg_list::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 645 · prototype

```
ParameterRequirements::has_default boost::parameter::aux::empty_arg_list::satisfies(ParameterRequirements *,ArgPack *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716346"></a>

## boost::parameter::aux::arg_list::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 713 · function

```
BOOST_CONSTEXPR boost::parameter::aux::arg_list::arg_list(TaggedArg const & head,Next const & tail)
```

Границы Ctags · строки 713–718

```
717 Пустое тело функции.
```

<a id="sym-1716347"></a>

## boost::parameter::aux::arg_list::arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 728 · function

```
BOOST_CONSTEXPR boost::parameter::aux::arg_list::arg_list(BOOST_PP_ENUM_BINARY_PARAMS (BOOST_PARAMETER_COMPOSE_MAX_ARITY,A,& a))
```

Границы Ctags · строки 728–745

```
744 Пустое тело функции.
```

<a id="sym-1716348"></a>

## boost::parameter::aux::arg_list::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 773 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::arg_list::has_key(key_type *)
```

Комментарий исходника

```
Overload for key_type, so the assert below will fire
if the same keyword is used again.
```

<a id="sym-1716349"></a>

## boost::parameter::aux::arg_list::Next::has_key

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 780 · prototype

```
BOOST_MPL_ASSERT_MSG (sizeof ()==sizeof (::boost::parameter::aux::no_tag),duplicate_keyword,(key_type)) boost::parameter::aux::arg_list::Next::has_key(static_cast<key_type * > (BOOST_PARAMETER_AUX_PP_NULLPTR))
```

Реализация для этой записи пока не установлена.

<a id="sym-1716350"></a>

## boost::parameter::aux::arg_list::get_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 813 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get_default(D const &,::boost::mpl::false_) const
```

Возвращает результат this->arg.get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает this->arg.get_value()
```

<a id="sym-1716351"></a>

## boost::parameter::aux::arg_list::get_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 820 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get_default(D const & d,::boost::mpl::true_) const
```

AST · строки 820–827

```
822 Возвращает ( this->arg.get_value() ? this->arg.get_value().get() : this->arg.get_value().construct(d.value) )
```

<a id="sym-1716352"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 863 · function

```
BOOST_CONSTEXPR typename::boost::mpl::apply_wrap3<binding,KW,::boost::parameter::void_,::boost::mpl::true_>::type boost::parameter::aux::arg_list::operator [](::boost::parameter::keyword<KW> const & x) const
```

AST · строки 863–868

```
865 Объявляет — typename ::boost::mpl::apply_wrap1<key_owner,KW>::type const& sublist = *this;
867 Возвращает sublist.get(x)
```

<a id="sym-1716353"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 877 · function

```
BOOST_CONSTEXPR typename::boost::mpl::apply_wrap3<binding,KW,Default &,::boost::mpl::true_>::type boost::parameter::aux::arg_list::operator [](::boost::parameter::aux::default_<KW,Default> const & x) const
```

AST · строки 877–884

```
881 Объявляет — typename ::boost::mpl::apply_wrap1<key_owner,KW>::type const& sublist = *this;
883 Возвращает sublist.get(x)
```

<a id="sym-1716354"></a>

## boost::parameter::aux::arg_list::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 893 · function

```
boost::parameter::aux::arg_list::operator [](BOOST_PARAMETER_lazy_default_fallback<KW,F> const & x) const
```

AST · строки 893–900

```
897 Объявляет — typename ::boost::mpl::apply_wrap1<key_owner,KW>::type const& sublist = *this;
899 Возвращает sublist.get(x)
```

<a id="sym-1716355"></a>

## boost::parameter::aux::arg_list::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 907 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get(::boost::parameter::keyword<key_type> const &) const
```

AST · строки 907–911

```
909 Вызывает BOOST_MPL_ASSERT_NOT((_holds_maybe))
910 Возвращает this->arg.get_value()
```

<a id="sym-1716356"></a>

## boost::parameter::aux::arg_list::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 915 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get(::boost::parameter::aux::default_<key_type,Default> const & d) const
```

AST · строки 915–920

```
919 Возвращает this->get_default(d, _holds_maybe())
```

<a id="sym-1716357"></a>

## boost::parameter::aux::arg_list::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 924 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::arg_list::get(BOOST_PARAMETER_lazy_default_fallback<key_type,Default> const &) const
```

Возвращает результат this->arg.get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 924–929

```
928 Возвращает this->arg.get_value()
```

<a id="sym-1716358"></a>

## boost::parameter::aux::arg_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 1010 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::arg_list<::boost::parameter::aux::tagged_argument<KW,T2>,self> boost::parameter::aux::arg_list::operator ,(::boost::parameter::aux::tagged_argument<KW,T2> const & x) const
```

AST · строки 1010–1018

```
1014 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<KW,T2> , self >(x, *this)
```

<a id="sym-1716359"></a>

## boost::parameter::aux::flat_like_arg_list::flat_like_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 1072 · function

```
BOOST_CONSTEXPR boost::parameter::aux::flat_like_arg_list::flat_like_arg_list(typename _base_type::tagged_arg const & head,typename _base_type::tail_type const & tail)
```

Границы Ctags · строки 1072–1077

```
1076 Пустое тело функции.
```

<a id="sym-1716360"></a>

## boost::parameter::aux::flat_like_arg_list::flat_like_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 1080 · function

```
BOOST_CONSTEXPR boost::parameter::aux::flat_like_arg_list::flat_like_arg_list(Args &&...args)
```

Границы Ctags · строки 1080–1083

```
1082 Пустое тело функции.
```

<a id="sym-1716361"></a>

## boost::parameter::aux::flat_like_arg_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 1098 · function

```
boost::parameter::aux::flat_like_arg_list::operator ,(TaggedArg const & x) const
```

AST · строки 1098–1110

```
1100 Возвращает ::boost::parameter::aux::flat_like_arg_list< ::boost::parameter::aux::flat_like_arg_tuple< typename TaggedArg::base_type::key_type , typename TaggedArg::base_type > , ArgTuples... >( static_cast<typename TaggedArg::base_type const&>(x) , static_cast<_base_type const&>(*this) )
```

<a id="sym-1716362"></a>

## boost::parameter::aux::flat_like_arg_list::flat_like_arg_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 1121 · function

```
BOOST_CONSTEXPR boost::parameter::aux::flat_like_arg_list::flat_like_arg_list(Args &&...args)
```

Границы Ctags · строки 1121–1124

```
1123 Пустое тело функции.
```

<a id="sym-1716363"></a>

## boost::parameter::aux::flat_like_arg_list::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/arg_list.hpp, строка 1138 · function

```
boost::parameter::aux::flat_like_arg_list::operator ,(TaggedArg const & x) const
```

AST · строки 1138–1149

```
1140 Возвращает ::boost::parameter::aux::flat_like_arg_list< ::boost::parameter::aux::flat_like_arg_tuple< typename TaggedArg::base_type::key_type , typename TaggedArg::base_type > >( static_cast<typename TaggedArg::base_type const&>(x) , static_cast<_base_type const&>(*this) )
```

<a id="sym-1716364"></a>

## boost::parameter::aux::as_lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/as_lvalue.hpp, строка 12 · function

```
T const & boost::parameter::aux::as_lvalue(T const & value)
```

Границы Ctags · строки 12–15

```
14 Возвращает value
```

<a id="sym-1716365"></a>

## boost::parameter::aux::as_lvalue

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/as_lvalue.hpp, строка 18 · function

```
T & boost::parameter::aux::as_lvalue(T & value)
```

Границы Ctags · строки 18–21

```
20 Возвращает value
```

<a id="sym-1716366"></a>

## boost::parameter::aux::default_::default_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/default.hpp, строка 17 · function

```
BOOST_CONSTEXPR boost::parameter::aux::default_::default_(Value & x)
```

Границы Ctags · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1716367"></a>

## boost::parameter::aux::lazy_default_base::lazy_default_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/default.hpp, строка 39 · function

```
BOOST_CONSTEXPR boost::parameter::aux::lazy_default_base::lazy_default_base(DefaultComputer & x)
```

Границы Ctags · строки 39–42

```
41 Пустое тело функции.
```

<a id="sym-1716368"></a>

## boost::parameter::aux::lazy_default::lazy_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/default.hpp, строка 51 · function

```
BOOST_CONSTEXPR boost::parameter::aux::lazy_default::lazy_default(DefaultComputer & x)
```

Границы Ctags · строки 51–54

```
53 Пустое тело функции.
```

<a id="sym-1716369"></a>

## boost::parameter::aux::default_r_::default_r_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/default.hpp, строка 89 · function

```
BOOST_CONSTEXPR boost::parameter::aux::default_r_::default_r_(Value && x)
```

Границы Ctags · строки 89–92

```
91 Пустое тело функции.
```

<a id="sym-1716370"></a>

## boost::parameter::aux::default_r_::default_r_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/default.hpp, строка 99 · function

```
BOOST_CONSTEXPR boost::parameter::aux::default_r_::default_r_(default_r_ && x)
```

Границы Ctags · строки 99–102

```
101 Пустое тело функции.
```

<a id="sym-1716371"></a>

## boost::parameter::aux::has_nested_template_fn_impl::_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/has_nested_template_fn.hpp, строка 39 · prototype

```
::boost::parameter::aux::no_tag boost::parameter::aux::has_nested_template_fn_impl::_check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716372"></a>

## boost::parameter::aux::has_nested_template_fn_impl::_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/has_nested_template_fn.hpp, строка 44 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::has_nested_template_fn_impl::_check(::boost::mp11::mp_identity<U> const volatile *,::boost::parameter::aux::has_nested_template_fn_variadic<U::template fn> * =BOOST_PARAMETER_AUX_PP_NULLPTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716373"></a>

## boost::parameter::aux::has_nested_template_fn_impl::_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/has_nested_template_fn.hpp, строка 53 · prototype

```
BOOST_CONSTEXPR::boost::parameter::aux::yes_tag boost::parameter::aux::has_nested_template_fn_impl::_check(::boost::mpl::identity<U> const volatile *,::boost::parameter::aux::has_nested_template_fn_arity_2<U::template fn> * =BOOST_PARAMETER_AUX_PP_NULLPTR)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716374"></a>

## boost::parameter::aux::referent_size::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 25 · prototype

```
boost::parameter::aux::referent_size::BOOST_STATIC_CONSTANT(::std::size_t,value=sizeof (T))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1716375"></a>

## boost::parameter::aux::maybe::maybe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 84 · function

```
boost::parameter::aux::maybe::maybe(T value_)
```

AST · строки 84–86

```
84 Инициализирует — : value(value_), constructed(false)
85 Пустое тело функции.
```

<a id="sym-1716376"></a>

## boost::parameter::aux::maybe::maybe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 88 · function

```
boost::parameter::aux::maybe::maybe()
```

AST · строки 88–90

```
88 Инициализирует — : value(), constructed(false)
89 Пустое тело функции.
```

<a id="sym-1716377"></a>

## boost::parameter::aux::maybe::~maybe

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 92 · function

```
boost::parameter::aux::maybe::~maybe()
```

AST · строки 92–98

```
94 Если (this->constructed)
96   Вызывает this->destroy()
```

<a id="sym-1716378"></a>

## boost::parameter::aux::maybe::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 100 · function

```
reference boost::parameter::aux::maybe::construct(reference value_) const
```

AST · строки 100–103

```
102 Возвращает value_
```

<a id="sym-1716379"></a>

## boost::parameter::aux::maybe::construct2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 106 · function

```
reference boost::parameter::aux::maybe::construct2(U const & value_) const
```

AST · строки 106–113

```
108 Операция — new (this->m_storage.address()) non_cv_value(value_)
109 Записывает в this->constructed значение true
110 Возвращает *reinterpret_cast<non_cv_value*>( this->m_storage.address() )
```

<a id="sym-1716380"></a>

## boost::parameter::aux::maybe::construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 116 · function

```
reference boost::parameter::aux::maybe::construct(U const & value_) const
```

Возвращает результат this->construct2 с аргументами value_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает this->construct2(value_)
```

<a id="sym-1716381"></a>

## boost::parameter::aux::maybe::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 121 · function

```
void boost::parameter::aux::maybe::destroy()
```

AST · строки 121–126

```
123 Вызывает reinterpret_cast<non_cv_value*>( this->m_storage.address() )->~non_cv_value()
```

<a id="sym-1716382"></a>

## boost::parameter::aux::maybe::operator safe_bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 132 · function

```
boost::parameter::aux::maybe::operator safe_bool() const
```

Границы Ctags · строки 132–135

```
134 Возвращает this->value ? &::boost::parameter::aux::maybe<T>::get : 0
```

<a id="sym-1716383"></a>

## boost::parameter::aux::maybe::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/maybe.hpp, строка 137 · function

```
reference boost::parameter::aux::maybe::get() const
```

Возвращает результат this->value.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает this->value.get()
```

<a id="sym-1716384"></a>

## boost::parameter::aux::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 41 · function

```
::boost::parameter::aux::use_default_tag boost::parameter::aux::forward(::boost::parameter::aux::use_default_tag)
```

AST · строки 41–44

```
43 Возвращает ::boost::parameter::aux::use_default_tag()
```

<a id="sym-1716385"></a>

## boost::parameter::aux::cast_convert::_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 203 · function

```
_self::type boost::parameter::aux::cast_convert::_copy(typename::std::remove_const<Target>::type value)
```

AST · строки 203–209

```
208 Возвращает value
```

<a id="sym-1716386"></a>

## boost::parameter::aux::cast_convert::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 212 · function

```
_self::type boost::parameter::aux::cast_convert::evaluate(Source && source)
```

Возвращает результат _self::_copy с аргументами source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает _self::_copy(source)
```

<a id="sym-1716387"></a>

## boost::parameter::aux::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 364 · function

```
::boost::lazy_disable_if<B,::boost::parameter::aux::cast_convert<Source,Target>>::type boost::parameter::aux::forward(Source && source)
```

AST · строки 364–368

```
366 Возвращает ::boost::parameter::aux::cast_convert<Source,Target> ::evaluate(::std::forward<Source>(source))
```

<a id="sym-1716388"></a>

## boost::parameter::aux::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 374 · function

```
::boost::enable_if<B,T const &>::type boost::parameter::aux::forward(T const & t)
```

AST · строки 374–377

```
376 Возвращает t
```

<a id="sym-1716389"></a>

## boost::parameter::aux::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 404 · function

```
boost::parameter::aux::forward(T & t)
```

AST · строки 404–407

```
406 Возвращает t
```

<a id="sym-1716390"></a>

## boost::parameter::aux::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 439 · function

```
boost::parameter::aux::forward(T const && t)
```

AST · строки 439–442

```
441 Возвращает static_cast<T const&&>(t)
```

<a id="sym-1716391"></a>

## boost::parameter::aux::forward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 469 · function

```
boost::parameter::aux::forward(T && t)
```

AST · строки 469–472

```
471 Возвращает ::std::forward<T>(t)
```

<a id="sym-1716392"></a>

## boost::parameter::aux::cast::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 517 · function

```
::boost::parameter::aux::use_default_tag boost::parameter::aux::cast::execute(::boost::parameter::aux::use_default_tag)
```

AST · строки 517–520

```
519 Возвращает ::boost::parameter::aux::use_default_tag()
```

<a id="sym-1716393"></a>

## boost::parameter::aux::cast::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 523 · function

```
U & boost::parameter::aux::cast::execute(U & value)
```

Границы Ctags · строки 523–526

```
525 Возвращает value
```

<a id="sym-1716394"></a>

## boost::parameter::aux::cast_impl::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 599 · function

```
Source & boost::parameter::aux::cast_impl::evaluate(Source & value)
```

Границы Ctags · строки 599–602

```
601 Возвращает value
```

<a id="sym-1716395"></a>

## boost::parameter::aux::cast_convert::_mod_const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 626 · function

```
_self::type boost::parameter::aux::cast_convert::_mod_const(U const & u)
```

AST · строки 626–629

```
628 Возвращает u
```

<a id="sym-1716396"></a>

## boost::parameter::aux::cast_convert::_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 631 · function

```
Target boost::parameter::aux::cast_convert::_copy(Target value)
```

AST · строки 631–634

```
633 Возвращает value
```

<a id="sym-1716397"></a>

## boost::parameter::aux::cast_convert::evaluate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 637 · function

```
_self::type boost::parameter::aux::cast_convert::evaluate(Source & source)
```

AST · строки 637–640

```
639 Возвращает _self::_mod_const(_self::_copy(source))
```

<a id="sym-1716398"></a>

## boost::parameter::aux::cast::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 681 · function

```
::boost::parameter::aux::use_default_tag boost::parameter::aux::cast::execute(::boost::parameter::aux::use_default_tag)
```

AST · строки 681–684

```
683 Возвращает ::boost::parameter::aux::use_default_tag()
```

<a id="sym-1716399"></a>

## boost::parameter::aux::cast::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 689 · function

```
::boost::parameter::aux::cast_impl<Target,U const,Args>::type boost::parameter::aux::cast::execute(U const & value)
```

AST · строки 689–693

```
691 Возвращает ::boost::parameter::aux ::cast_impl<Target,U const,Args>::evaluate(value)
```

<a id="sym-1716400"></a>

## boost::parameter::aux::cast::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/impl/function_cast.hpp, строка 698 · function

```
::boost::parameter::aux::cast_impl<Target,U,Args>::type boost::parameter::aux::cast::execute(U & value)
```

AST · строки 698–702

```
700 Возвращает ::boost::parameter::aux ::cast_impl<Target,U,Args>::evaluate(value)
```

<a id="sym-1716401"></a>

## operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/preprocessor/overloads.hpp, строка 72 · function

```
::boost::mpl::first<typename BOOST_PARAMETER_arg_list (N)::type>::type operator ()(BOOST_PP_ENUM_BINARY_PARAMS (N,A,& a)) const
```

AST с фрагментами · строки 72–86

```
74 Операция — typedef typename BOOST_PARAMETER_arg_list(N)::type result;
75 Операция — typedef typename ::boost::mpl::first<result>::type result_type;
76 Операция — typedef typename ::boost::mpl::second<result>::type error;
77 Вызывает error()
79 Возвращает result_type( BOOST_PP_ENUM(N, BOOST_PARAMETER_arg_pack_init, BOOST_PP_DEC(N)) BOOST_PP_ENUM_TRAILING_PARAMS( BOOST_PP_SUB(BOOST_PARAMETER_COMPOSE_MAX_ARITY, N) , ::boost::parameter::aux::void_reference() BOOST_PP_INTERCEPT ) )
```

<a id="sym-1716402"></a>

## boost::parameter::python::aux::invoker::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/python/invoker.hpp, строка 80 · function

```
R boost::parameter::python::aux::invoker::execute()
```

AST · строки 80–83

```
82 Возвращает M()(boost::type<R>())
```

<a id="sym-1716403"></a>

## boost::parameter::python::aux::member_invoker::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/python/invoker.hpp, строка 89 · function

```
R boost::parameter::python::aux::member_invoker::execute(T & self)
```

AST · строки 89–92

```
91 Возвращает M()(boost::type<R>(), self)
```

<a id="sym-1716404"></a>

## boost::parameter::python::aux::call_invoker::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/python/invoker.hpp, строка 98 · function

```
R boost::parameter::python::aux::call_invoker::execute(T & self)
```

Возвращает результат self без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает self()
```

<a id="sym-1716405"></a>

## boost::parameter::python::aux::init_invoker::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/python/invoker.hpp, строка 107 · function

```
T * boost::parameter::python::aux::init_invoker::execute(T & self)
```

AST · строки 107–110

```
109 Возвращает new T
```

<a id="sym-1716406"></a>

## invoker::execute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/python/invoker_iterate.hpp, строка 62 · function

```
invoker::execute(T & self,BOOST_PP_ENUM_BINARY_PARAMS (N,arg,a))
```

Границы Ctags с фрагментами · строки 62–88

```
70 Фрагмент с неоднозначным синтаксисом — return
71 Ветка препроцессора — #if BOOST_PP_ITERATION_FLAGS() == 1 || BOOST_PP_ITERATION_FLAGS() == 4
72   Фрагмент с неоднозначным синтаксисом — M()( boost::type<R>()
74   Ветка препроцессора — # if BOOST_PP_ITERATION_FLAGS() == 4
75     Фрагмент с неоднозначным синтаксисом — ,
75     Операция — self # endif , BOOST_PP_ENUM_BINARY_PARAMS(N, parameter::keyword<kw, >::get() = a)
79     Ветка препроцессора — #elif BOOST_PP_ITERATION_FLAGS() == 2
80       Вызывает self( BOOST_PP_ENUM_BINARY_PARAMS(N, parameter::keyword<kw, >::get() = a) )
83       Ветка препроцессора — #elif BOOST_PP_ITERATION_FLAGS() == 3
84         Операция — new T( BOOST_PP_ENUM_BINARY_PARAMS(N, parameter::keyword<kw, >::get() = a) )
```

<a id="sym-1716407"></a>

## boost::parameter::aux::tagged_argument::tagged_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 187 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument::tagged_argument(reference x)
```

AST · строки 187–190

```
188 Инициализирует — : value(x)
189 Пустое тело функции.
```

<a id="sym-1716408"></a>

## boost::parameter::aux::tagged_argument::tagged_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 192 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument::tagged_argument(tagged_argument const & copy)
```

Границы Ctags · строки 192–195

```
194 Пустое тело функции.
```

<a id="sym-1716409"></a>

## boost::parameter::aux::tagged_argument::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 232 · function

```
boost::parameter::aux::tagged_argument::operator ,(::boost::parameter::aux::tagged_argument<Keyword2,Arg2> const & x) const
```

AST · строки 232–248

```
237 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword,Arg> , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword2,Arg2> > >( *this , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword2,Arg2> >(x, ::boost::parameter::aux::empty_arg_list()) )
```

<a id="sym-1716410"></a>

## boost::parameter::aux::tagged_argument::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 257 · function

```
boost::parameter::aux::tagged_argument::operator ,(::boost::parameter::aux::tagged_argument_rref<Keyword2,Arg2> const & x) const
```

AST · строки 257–274

```
262 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword,Arg> , boost::parameter::aux::arg_list< boost::parameter::aux::tagged_argument_rref<Keyword2,Arg2> > >( *this , ::boost::parameter::aux::arg_list< ::boost::parameter::aux ::tagged_argument_rref<Keyword2,Arg2> >(x, ::boost::parameter::aux::empty_arg_list()) )
```

<a id="sym-1716411"></a>

## boost::parameter::aux::tagged_argument::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 278 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::get_value() const
```

AST · строки 278–281

```
280 Возвращает this->value
```

<a id="sym-1716412"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 284 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::keyword<Keyword> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает this->get_value()
```

<a id="sym-1716413"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 291 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_<key_type,Default> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–296

```
295 Возвращает this->get_value()
```

<a id="sym-1716414"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 300 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_r_<key_type,Default> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–305

```
304 Возвращает this->get_value()
```

<a id="sym-1716415"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 309 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::lazy_default<key_type,F> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–314

```
313 Возвращает this->get_value()
```

<a id="sym-1716416"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 318 · function

```
BOOST_CONSTEXPR Default & boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_<KW,Default> const & x) const
```

AST · строки 318–323

```
322 Возвращает x.value
```

<a id="sym-1716417"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 327 · function

```
BOOST_CONSTEXPR Default && boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_r_<KW,Default> const & x) const
```

AST · строки 327–332

```
331 Возвращает ::std::forward<Default>(x.value)
```

<a id="sym-1716418"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 337 · function

```
BOOST_CONSTEXPR typename::boost::parameter::aux::result_of0<F>::type boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::lazy_default<KW,F> const & x) const
```

Возвращает результат x.compute_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–342

```
341 Возвращает x.compute_default()
```

<a id="sym-1716419"></a>

## boost::parameter::aux::tagged_argument::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 346 · prototype

```
BOOST_CONSTEXPR typename ParameterRequirements::has_default boost::parameter::aux::tagged_argument::satisfies(ParameterRequirements *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716420"></a>

## boost::parameter::aux::tagged_argument::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 351 · prototype

```
BOOST_CONSTEXPR typename::boost::mpl::apply_wrap1<Predicate,value_type>::type boost::parameter::aux::tagged_argument::satisfies(::boost::parameter::aux::parameter_requirements<key_type,Predicate,HasDefault> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716421"></a>

## boost::parameter::aux::tagged_argument_rref::tagged_argument_rref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 406 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument_rref::tagged_argument_rref(reference x)
```

AST · строки 406–409

```
407 Инициализирует — : value(::std::forward<Arg>(x))
408 Пустое тело функции.
```

<a id="sym-1716422"></a>

## boost::parameter::aux::tagged_argument_rref::tagged_argument_rref

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 411 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument_rref::tagged_argument_rref(tagged_argument_rref const & copy)
```

Границы Ctags · строки 411–415

```
414 Пустое тело функции.
```

<a id="sym-1716423"></a>

## boost::parameter::aux::tagged_argument_rref::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 452 · function

```
boost::parameter::aux::tagged_argument_rref::operator ,(::boost::parameter::aux::tagged_argument<Keyword2,Arg2> const & x) const
```

AST · строки 452–468

```
457 Возвращает boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument_rref<Keyword,Arg> , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword2,Arg2> > >( *this , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword2,Arg2> >(x, ::boost::parameter::aux::empty_arg_list()) )
```

<a id="sym-1716424"></a>

## boost::parameter::aux::tagged_argument_rref::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 477 · function

```
boost::parameter::aux::tagged_argument_rref::operator ,(::boost::parameter::aux::tagged_argument_rref<Keyword2,Arg2> const & x) const
```

AST · строки 477–497

```
482 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument_rref<Keyword,Arg> , ::boost::parameter::aux::arg_list< ::boost::parameter::aux ::tagged_argument_rref<Keyword2,Arg2> > >( *this , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument_rref< Keyword2 , Arg2 > >(x, ::boost::parameter::aux::empty_arg_list()) )
```

<a id="sym-1716425"></a>

## boost::parameter::aux::tagged_argument_rref::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 501 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument_rref::get_value() const
```

AST · строки 501–504

```
503 Возвращает ::std::forward<Arg>(this->value)
```

<a id="sym-1716426"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 507 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::keyword<Keyword> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 507–510

```
509 Возвращает this->get_value()
```

<a id="sym-1716427"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 514 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::aux::default_<key_type,Default> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–519

```
518 Возвращает this->get_value()
```

<a id="sym-1716428"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 523 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::aux::default_r_<key_type,Default> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 523–528

```
527 Возвращает this->get_value()
```

<a id="sym-1716429"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 532 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::aux::lazy_default<key_type,F> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–537

```
536 Возвращает this->get_value()
```

<a id="sym-1716430"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 541 · function

```
BOOST_CONSTEXPR Default & boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::aux::default_<KW,Default> const & x) const
```

AST · строки 541–546

```
545 Возвращает x.value
```

<a id="sym-1716431"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 550 · function

```
BOOST_CONSTEXPR Default && boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::aux::default_r_<KW,Default> const & x) const
```

AST · строки 550–555

```
554 Возвращает ::std::forward<Default>(x.value)
```

<a id="sym-1716432"></a>

## boost::parameter::aux::tagged_argument_rref::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 560 · function

```
BOOST_CONSTEXPR typename::boost::parameter::aux::result_of0<F>::type boost::parameter::aux::tagged_argument_rref::operator [](::boost::parameter::aux::lazy_default<KW,F> const & x) const
```

Возвращает результат x.compute_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–565

```
564 Возвращает x.compute_default()
```

<a id="sym-1716433"></a>

## boost::parameter::aux::tagged_argument_rref::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 569 · prototype

```
BOOST_CONSTEXPR typename ParameterRequirements::has_default boost::parameter::aux::tagged_argument_rref::satisfies(ParameterRequirements *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716434"></a>

## boost::parameter::aux::tagged_argument_rref::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 574 · prototype

```
BOOST_CONSTEXPR typename::boost::mpl::apply_wrap1<Predicate,value_type>::type boost::parameter::aux::tagged_argument_rref::satisfies(::boost::parameter::aux::parameter_requirements<key_type,Predicate,HasDefault> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716435"></a>

## boost::parameter::aux::tagged_argument::tagged_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 641 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument::tagged_argument(reference x)
```

AST · строки 641–644

```
642 Инициализирует — : value(x)
643 Пустое тело функции.
```

<a id="sym-1716436"></a>

## boost::parameter::aux::tagged_argument::tagged_argument

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 646 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument::tagged_argument(tagged_argument const & copy)
```

Границы Ctags · строки 646–649

```
648 Пустое тело функции.
```

<a id="sym-1716437"></a>

## boost::parameter::aux::tagged_argument::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 676 · function

```
boost::parameter::aux::tagged_argument::operator ,(::boost::parameter::aux::tagged_argument<Keyword2,Arg2> const & x) const
```

AST · строки 676–692

```
681 Возвращает ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword,Arg> , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword2,Arg2> > >( *this , ::boost::parameter::aux::arg_list< ::boost::parameter::aux::tagged_argument<Keyword2,Arg2> >(x, ::boost::parameter::aux::empty_arg_list()) )
```

<a id="sym-1716438"></a>

## boost::parameter::aux::tagged_argument::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 695 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::get_value() const
```

AST · строки 695–698

```
697 Возвращает this->value
```

<a id="sym-1716439"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 701 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::keyword<Keyword> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–704

```
703 Возвращает this->get_value()
```

<a id="sym-1716440"></a>

## boost::parameter::aux::tagged_argument::get_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 710 · function

```
BOOST_CONSTEXPR Default & boost::parameter::aux::tagged_argument::get_with_default(::boost::parameter::aux::default_<KW,Default> const & x,int) const
```

AST · строки 710–716

```
715 Возвращает x.value
```

<a id="sym-1716441"></a>

## boost::parameter::aux::tagged_argument::get_with_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 720 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::get_with_default(::boost::parameter::aux::default_<key_type,Default> const &,long) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 720–726

```
725 Возвращает this->get_value()
```

<a id="sym-1716442"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 735 · function

```
BOOST_CONSTEXPR typename::boost::mpl::apply_wrap3<binding,KW,Default &,::boost::mpl::true_>::type boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_<KW,Default> const & x) const
```

Возвращает результат this->get_with_default с аргументами x, 0L. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 735–740

```
739 Возвращает this->get_with_default(x, 0L)
```

<a id="sym-1716443"></a>

## boost::parameter::aux::tagged_argument::get_with_lazy_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 745 · function

```
BOOST_CONSTEXPR typename::boost::parameter::aux::result_of0<F>::type boost::parameter::aux::tagged_argument::get_with_lazy_default(::boost::parameter::aux::lazy_default<KW,F> const & x,int) const
```

Возвращает результат x.compute_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 745–751

```
750 Возвращает x.compute_default()
```

<a id="sym-1716444"></a>

## boost::parameter::aux::tagged_argument::get_with_lazy_default

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 755 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::get_with_lazy_default(::boost::parameter::aux::lazy_default<key_type,F> const &,long) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 755–761

```
760 Возвращает this->get_value()
```

<a id="sym-1716445"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 770 · function

```
boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::lazy_default<KW,F> const & x) const
```

Возвращает результат this->get_with_lazy_default с аргументами x, 0L. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 770–775

```
774 Возвращает this->get_with_lazy_default(x, 0L)
```

<a id="sym-1716446"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 779 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_<key_type,Default> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 779–784

```
783 Возвращает this->get_value()
```

<a id="sym-1716447"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 788 · function

```
BOOST_CONSTEXPR reference boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::lazy_default<key_type,F> const &) const
```

Возвращает результат this->get_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 788–793

```
792 Возвращает this->get_value()
```

<a id="sym-1716448"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 797 · function

```
BOOST_CONSTEXPR Default & boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::default_<KW,Default> const & x) const
```

AST · строки 797–802

```
801 Возвращает x.value
```

<a id="sym-1716449"></a>

## boost::parameter::aux::tagged_argument::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 807 · function

```
BOOST_CONSTEXPR typename::boost::parameter::aux::result_of0<F>::type boost::parameter::aux::tagged_argument::operator [](::boost::parameter::aux::lazy_default<KW,F> const & x) const
```

Возвращает результат x.compute_default без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–812

```
811 Возвращает x.compute_default()
```

<a id="sym-1716450"></a>

## boost::parameter::aux::tagged_argument::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 816 · prototype

```
BOOST_CONSTEXPR typename ParameterRequirements::has_default boost::parameter::aux::tagged_argument::satisfies(ParameterRequirements *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716451"></a>

## boost::parameter::aux::tagged_argument::satisfies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 821 · prototype

```
BOOST_CONSTEXPR typename::boost::mpl::apply_wrap1<Predicate,value_type>::type boost::parameter::aux::tagged_argument::satisfies(::boost::parameter::aux::parameter_requirements<key_type,Predicate,HasDefault> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716452"></a>

## boost::parameter::aux::tagged_argument::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 841 · prototype

```
void boost::parameter::aux::tagged_argument::operator =(type const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716453"></a>

## boost::parameter::aux::tagged_argument_list_of_1::tagged_argument_list_of_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 857 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument_list_of_1::tagged_argument_list_of_1(typename base_type::reference x)
```

AST · строки 857–861

```
859 Инициализирует — : base_type(static_cast<typename base_type::reference>(x))
860 Пустое тело функции.
```

<a id="sym-1716454"></a>

## boost::parameter::aux::tagged_argument_list_of_1::tagged_argument_list_of_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 863 · function

```
BOOST_CONSTEXPR boost::parameter::aux::tagged_argument_list_of_1::tagged_argument_list_of_1(tagged_argument_list_of_1 const & copy)
```

Границы Ctags · строки 863–867

```
866 Пустое тело функции.
```

<a id="sym-1716455"></a>

## boost::parameter::aux::tagged_argument_list_of_1::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/tagged_argument.hpp, строка 881 · function

```
boost::parameter::aux::tagged_argument_list_of_1::operator ,(TA2 const & x) const
```

AST · строки 881–897

```
883 Возвращает boost::parameter::aux::flat_like_arg_list< ::boost::parameter::aux ::flat_like_arg_tuple<typename TaggedArg::key_type,TaggedArg> , ::boost::parameter::aux::flat_like_arg_tuple< typename TA2::base_type::key_type , typename TA2::base_type > >( static_cast<base_type const&>(*this) , ::boost::parameter::aux::arg_list<typename TA2::base_type>( static_cast<typename TA2::base_type const&>(x) , ::boost::parameter::aux::empty_arg_list() ) )
```

<a id="sym-1716456"></a>

## boost::parameter::aux::is_cv_reference_wrapper_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/unwrap_cv_reference.hpp, строка 28 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::is_cv_reference_wrapper_check(::boost::reference_wrapper<U> const volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716457"></a>

## boost::parameter::aux::is_cv_reference_wrapper_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/unwrap_cv_reference.hpp, строка 32 · prototype

```
::boost::parameter::aux::no_tag boost::parameter::aux::is_cv_reference_wrapper_check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716458"></a>

## boost::parameter::aux::is_cv_reference_wrapper_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/unwrap_cv_reference.hpp, строка 45 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::is_cv_reference_wrapper_check(::std::reference_wrapper<U> const volatile *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716459"></a>

## boost::parameter::aux::use_default_tag::use_default_tag

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/use_default_tag.hpp, строка 15 · function

```
boost::parameter::aux::use_default_tag::use_default_tag()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 15–24

```
23 Возвращает *this
```

<a id="sym-1716460"></a>

## boost::parameter::aux::void_reference

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/void.hpp, строка 20 · function

```
::boost::parameter::void_ & boost::parameter::aux::void_reference()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static ::boost::parameter::void_ instance;
23 Возвращает instance
```

<a id="sym-1716461"></a>

## boost::parameter::aux::to_yesno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/yesno.hpp, строка 23 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::to_yesno(::boost::mpl::true_)
```

Комментарий исходника

```
mpl::true_ and mpl::false_ are not distinguishable by sizeof(),
so we pass them through these functions to get a type that is.
```

<a id="sym-1716462"></a>

## boost::parameter::aux::to_yesno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/yesno.hpp, строка 24 · prototype

```
::boost::parameter::aux::no_tag boost::parameter::aux::to_yesno(::boost::mpl::false_)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716463"></a>

## boost::parameter::aux::to_yesno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/yesno.hpp, строка 36 · prototype

```
::boost::parameter::aux::yes_tag boost::parameter::aux::to_yesno(::boost::mp11::mp_true)
```

Комментарий исходника

```
mp11::mp_true and mp11::mp_false are not distinguishable by sizeof(),
so we pass them through these functions to get a type that is.
```

<a id="sym-1716464"></a>

## boost::parameter::aux::to_yesno

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/aux_/yesno.hpp, строка 37 · prototype

```
::boost::parameter::aux::no_tag boost::parameter::aux::to_yesno(::boost::mp11::mp_false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716465"></a>

## boost::parameter::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/compose.hpp, строка 13 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::empty_arg_list boost::parameter::compose()
```

AST · строки 13–16

```
15 Возвращает ::boost::parameter::aux::empty_arg_list()
```

<a id="sym-1716466"></a>

## boost::parameter::compose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/compose.hpp, строка 84 · function

```
BOOST_CONSTEXPR typename::boost::parameter::result_of::compose<TaggedArg0,TaggedArgs...>::type boost::parameter::compose(TaggedArg0 const & arg0,TaggedArgs const &...args)
```

AST · строки 84–92

```
86 Возвращает typename ::boost::parameter::aux ::compose_arg_list<TaggedArg0,TaggedArgs...>::type( ::boost::parameter::aux::value_type_is_not_void() , arg0 , args... )
```

<a id="sym-1716467"></a>

## boost::parameter::keyword::keyword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 54 · function

```
BOOST_CONSTEXPR boost::parameter::keyword::keyword()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-1716468"></a>

## boost::parameter::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 99 · function

```
boost::parameter::keyword::operator =(T const & x) const
```

AST · строки 99–104

```
101 Операция — typedef typename ::boost::parameter::aux ::tag<Tag,T const&>::type result;
103 Возвращает result(x)
```

<a id="sym-1716469"></a>

## boost::parameter::keyword::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 147 · function

```
boost::parameter::keyword::operator |(Default const & d) const
```

AST · строки 147–150

```
149 Возвращает ::boost::parameter::aux::default_<Tag,Default const>(d)
```

<a id="sym-1716470"></a>

## boost::parameter::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 197 · function

```
boost::parameter::keyword::operator =(T & x) const
```

AST · строки 197–202

```
199 Операция — typedef typename ::boost::parameter::aux ::tag<Tag,T&>::type result;
201 Возвращает result(x)
```

<a id="sym-1716471"></a>

## boost::parameter::keyword::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 249 · function

```
boost::parameter::keyword::operator |(Default & d) const
```

AST · строки 249–252

```
251 Возвращает ::boost::parameter::aux::default_<Tag,Default>(d)
```

<a id="sym-1716472"></a>

## boost::parameter::keyword::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 257 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::lazy_default<Tag,Default const> boost::parameter::keyword::operator ||(Default const & d) const
```

AST · строки 257–261

```
259 Возвращает ::boost::parameter::aux ::lazy_default<Tag,Default const>(d)
```

<a id="sym-1716473"></a>

## boost::parameter::keyword::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 266 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::lazy_default<Tag,Default> boost::parameter::keyword::operator ||(Default & d) const
```

AST · строки 266–269

```
268 Возвращает ::boost::parameter::aux::lazy_default<Tag,Default>(d)
```

<a id="sym-1716474"></a>

## boost::parameter::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 312 · function

```
boost::parameter::keyword::operator =(T const && x) const
```

AST · строки 312–317

```
314 Операция — typedef typename ::boost::parameter::aux ::tag<Tag,T const>::type result;
316 Возвращает result(::std::forward<T const>(x))
```

<a id="sym-1716475"></a>

## boost::parameter::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 360 · function

```
boost::parameter::keyword::operator =(T && x) const
```

AST · строки 360–364

```
362 Операция — typedef typename ::boost::parameter::aux::tag<Tag,T>::type result;
363 Возвращает result(::std::forward<T>(x))
```

<a id="sym-1716476"></a>

## boost::parameter::keyword::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 407 · function

```
boost::parameter::keyword::operator |(Default const && d) const
```

AST · строки 407–412

```
409 Возвращает ::boost::parameter::aux::default_r_<Tag,Default const>( ::std::forward<Default const>(d) )
```

<a id="sym-1716477"></a>

## boost::parameter::keyword::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 455 · function

```
boost::parameter::keyword::operator |(Default && d) const
```

AST · строки 455–459

```
457 Возвращает ::boost::parameter::aux ::default_r_<Tag,Default>(::std::forward<Default>(d))
```

<a id="sym-1716478"></a>

## boost::parameter::keyword::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 470 · function

```
::boost::parameter::keyword<Tag> & boost::parameter::keyword::get()
```

Границы Ctags · строки 470–473

```
472 Возвращает const_cast< ::boost::parameter::keyword<Tag>&>(instance)
```

<a id="sym-1716479"></a>

## boost::parameter::keyword::keyword

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 515 · function

```
BOOST_CONSTEXPR boost::parameter::keyword::keyword()
```

AST · строки 515–517

```
516 Пустое тело функции.
```

<a id="sym-1716480"></a>

## boost::parameter::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 546 · function

```
::boost::parameter::aux::tag<Tag,T const &>::type boost::parameter::keyword::operator =(T const & x) const
```

AST · строки 546–551

```
548 Операция — typedef typename ::boost::parameter::aux ::tag<Tag,T const&>::type result;
550 Возвращает result(x)
```

<a id="sym-1716481"></a>

## boost::parameter::keyword::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 580 · function

```
::boost::parameter::aux::default_<Tag,Default const> boost::parameter::keyword::operator |(Default const & d) const
```

AST · строки 580–583

```
582 Возвращает ::boost::parameter::aux::default_<Tag,Default const>(d)
```

<a id="sym-1716482"></a>

## boost::parameter::keyword::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 612 · function

```
::boost::parameter::aux::tag<Tag,T &>::type boost::parameter::keyword::operator =(T & x) const
```

AST · строки 612–617

```
614 Операция — typedef typename ::boost::parameter::aux ::tag<Tag,T&>::type result;
616 Возвращает result(x)
```

<a id="sym-1716483"></a>

## boost::parameter::keyword::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 646 · function

```
::boost::parameter::aux::default_<Tag,Default> boost::parameter::keyword::operator |(Default & d) const
```

AST · строки 646–649

```
648 Возвращает ::boost::parameter::aux::default_<Tag,Default>(d)
```

<a id="sym-1716484"></a>

## boost::parameter::keyword::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 654 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::lazy_default<Tag,Default const> boost::parameter::keyword::operator ||(Default const & d) const
```

AST · строки 654–658

```
656 Возвращает ::boost::parameter::aux ::lazy_default<Tag,Default const>(d)
```

<a id="sym-1716485"></a>

## boost::parameter::keyword::operator ||

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 663 · function

```
BOOST_CONSTEXPR::boost::parameter::aux::lazy_default<Tag,Default> boost::parameter::keyword::operator ||(Default & d) const
```

AST · строки 663–666

```
665 Возвращает ::boost::parameter::aux::lazy_default<Tag,Default>(d)
```

<a id="sym-1716486"></a>

## boost::parameter::keyword::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/keyword.hpp, строка 677 · function

```
::boost::parameter::keyword<Tag> & boost::parameter::keyword::get()
```

Границы Ctags · строки 677–680

```
679 Возвращает const_cast< ::boost::parameter::keyword<Tag>&>(instance)
```

<a id="sym-1716487"></a>

## boost::parameter::aux::arg_list_factory::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/parameters.hpp, строка 41 · function

```
BOOST_CONSTEXPR ArgList boost::parameter::aux::arg_list_factory::reverse(ReversedArgs &&...reversed_args)
```

AST с фрагментами · строки 41–63

```
43 Фрагмент с неоднозначным синтаксисом — return ArgList(
44 Ветка препроцессора — #if defined(BOOST_PARAMETER_CAN_USE_MP11)
45   Операция — ::boost::mp11::mp_if< ::std::is_same< #else typename ::boost::mpl::if_< ::boost::is_same< #endif typename ArgList::tagged_arg::value_type , ::boost::parameter::void_ > , ::boost::parameter::aux::value_type_is_void , ::boost::parameter::aux::value_type_is_not_void #if defined(BOOST_PARAMETER_CAN_USE_MP11) >() #else >::type() #endif , ::std::forward<ReversedArgs>(reversed_args)...
```

<a id="sym-1716488"></a>

## boost::parameter::aux::arg_list_factory::reverse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/parameters.hpp, строка 71 · function

```
BOOST_CONSTEXPR ArgList boost::parameter::aux::arg_list_factory::reverse(A0 && a0,Args &&...args,ReversedArgs &&...reversed_args)
```

AST · строки 71–79

```
73 Возвращает ::boost::parameter::aux ::arg_list_factory<ArgList,Args...>::reverse( ::std::forward<Args>(args)... , ::std::forward<A0>(a0) , ::std::forward<ReversedArgs>(reversed_args)... )
```

<a id="sym-1716489"></a>

## boost::parameter::parameters::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/parameters.hpp, строка 225 · function

```
::boost::parameter::aux::empty_arg_list boost::parameter::parameters::operator ()() const
```

AST · строки 225–228

```
227 Возвращает ::boost::parameter::aux::empty_arg_list()
```

<a id="sym-1716490"></a>

## boost::parameter::parameters::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/parameters.hpp, строка 248 · function

```
boost::parameter::parameters::operator ()(A0 && a0,Args &&...args) const
```

AST · строки 248–276

```
250 Операция — typedef typename ::boost::parameter::aux::make_arg_list< typename ::boost::parameter::aux ::make_parameter_spec_items<parameter_spec,A0,Args...>::type , deduced_list , ::boost::parameter::aux::tag_keyword_arg >::type list_error_pair;
257 Ветка препроцессора — #if defined(BOOST_PARAMETER_CAN_USE_MP11)
258   Операция — using result_type = ::boost::mp11::mp_at_c<list_error_pair,0>;
260   Операция — using error = ::boost::mp11::mp_at_c<list_error_pair,1>;
261   Ветка препроцессора — #else
262     Операция — typedef typename ::boost::mpl ::first<list_error_pair>::type result_type;
265     Операция — typedef typename ::boost::mpl ::second<list_error_pair>::type error;
269 Вызывает error()
271 Возвращает ::boost::parameter::aux ::arg_list_factory<result_type,A0,Args...>::reverse( ::std::forward<A0>(a0) , ::std::forward<Args>(args)... )
```

<a id="sym-1716491"></a>

## boost::parameter::parameters::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/parameters.hpp, строка 480 · function

```
BOOST_PP_REPEAT (BOOST_PARAMETER_MAX_ARITY,BOOST_PARAMETER_forward_typedef,(PS)(parameter_spec))::boost::parameter::aux::empty_arg_list boost::parameter::parameters::operator ()() const
```

AST · строки 480–483

```
482 Возвращает ::boost::parameter::aux::empty_arg_list()
```

<a id="sym-1716492"></a>

## boost::parameter::python::aux::unspecified_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 41 · function

```
PyObject * boost::parameter::python::aux::unspecified_type()
```

AST с фрагментами · строки 41–74

```
43 Объявляет — static PyTypeObject unspecified = { PyVarObject_HEAD_INIT(NULL,0) "Boost.Parameter.Unspecified", /* tp_name */ PyType_Type.tp_basicsize, /* tp_basicsize */ 0, /* tp_itemsize */ 0, /* tp_dealloc */ 0, /* tp_print */ 0, /* tp_getattr */ 0, /* tp_setattr */ 0, /* tp_compare */ 0, /* tp_repr */ 0, /* tp_as_number */ 0, /* tp_as_sequence */ 0, /* tp_as_mapping */ 0, /* tp_hash */ 0, /* tp_call */ 0, /* tp_str */ 0, /* tp_getattro */ 0, /* tp_setattro */ 0, /* tp_as_buffer */ Py_TPFLAGS_DEFAULT, /* tp_flags */ 0, /* tp_doc */ };
67 Если (Py_TYPE(&unspecified) == 0)
69   Записывает в Py_TYPE(&unspecified) значение &PyType_Type
70   Вызывает PyType_Ready(&unspecified)
73 Возвращает (PyObject*)&unspecified
```

<a id="sym-1716493"></a>

## boost::parameter::python::aux::empty_tag_to_python::convert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 80 · function

```
PyObject * boost::parameter::python::aux::empty_tag_to_python::convert(empty_tag)
```

AST · строки 80–83

```
82 Возвращает python_::xincref(unspecified_type())
```

<a id="sym-1716494"></a>

## boost::python::arg_from_python::arg_from_python

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 96 · function

```
boost::python::arg_from_python::arg_from_python(PyObject * p)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_PARAMETER_PYTHON_060209_HPP
```

AST · строки 96–99

```
97 Инициализирует — : arg_from_python<T>(p) , empty(parameter::python::aux::unspecified_type() == p)
99 Пустое тело функции.
```

<a id="sym-1716495"></a>

## boost::python::arg_from_python::convertible

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 101 · function

```
bool boost::python::arg_from_python::convertible() const
```

AST · строки 101–104

```
103 Возвращает empty || arg_from_python<T>::convertible()
```

<a id="sym-1716496"></a>

## boost::python::arg_from_python::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 106 · function

```
parameter::aux::maybe<T> boost::python::arg_from_python::operator ()()
```

AST · строки 106–118

```
108 Если (empty)
110   Возвращает parameter::aux::maybe<T>()
112 Иначе
114   Возвращает parameter::aux::maybe<T>( arg_from_python<T>::operator()() )
```

<a id="sym-1716497"></a>

## boost::parameter::python::aux::no_keywords::operator ,

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 203 · function

```
T const & boost::parameter::python::aux::no_keywords::operator ,(T const & x) const
```

Границы Ctags · строки 203–206

```
205 Возвращает x
```

<a id="sym-1716498"></a>

## boost::parameter::python::aux::def_combination_aux0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 210 · function

```
void boost::parameter::python::aux::def_combination_aux0(Def def,F f,Iter,End,Keywords const & keywords,mpl::false_)
```

AST с фрагментами · строки 210–222

```
213 Операция — typedef typename mpl::deref<Iter>::type spec;
214 Операция — typedef typename spec::keyword kw;
216 Фрагмент с неоднозначным синтаксисом — def_combination_aux( def, f, typename mpl::next<Iter>::type(), End() , ( keywords, boost::python::arg(kw::keyword_name()) ) )
221 Операция — ;
```

<a id="sym-1716499"></a>

## boost::parameter::python::aux::def_combination_aux0

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 225 · function

```
void boost::parameter::python::aux::def_combination_aux0(Def def,F f,Iter,End,Keywords const & keywords,mpl::true_)
```

AST с фрагментами · строки 225–237

```
228 Операция — typedef typename mpl::deref<Iter>::type spec;
229 Операция — typedef typename spec::keyword kw;
231 Фрагмент с неоднозначным синтаксисом — def_combination_aux( def, f, typename mpl::next<Iter>::type(), End() , ( keywords, boost::python::arg(kw::keyword_name()) = empty_tag() ) )
236 Операция — ;
```

<a id="sym-1716500"></a>

## boost::parameter::python::aux::initialize_converter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 239 · function

```
void boost::parameter::python::aux::initialize_converter()
```

AST · строки 239–242

```
241 Объявляет — static python_::to_python_converter<empty_tag, empty_tag_to_python> x;
```

<a id="sym-1716501"></a>

## boost::parameter::python::aux::def_combination_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 245 · function

```
void boost::parameter::python::aux::def_combination_aux(Def def,F f,Iter,End,Keywords const & keywords)
```

AST · строки 245–258

```
248 Операция — typedef typename mpl::deref<Iter>::type spec;
250 Операция — typedef typename mpl::and_< typename spec::optimized_default , mpl::not_<typename spec::required> >::type optimized_default;
255 Вызывает def_combination_aux0( def, f, Iter(), End(), keywords, optimized_default() )
```

<a id="sym-1716502"></a>

## boost::parameter::python::aux::def_combination_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 261 · function

```
void boost::parameter::python::aux::def_combination_aux(Def def,F f,End,End,Keywords const & keywords)
```

Передаёт управление def с аргументами f, keywords. Сам вызов записан как отдельная инструкция.

AST · строки 261–265

```
264 Вызывает def(f, keywords)
```

<a id="sym-1716503"></a>

## boost::parameter::python::aux::def_combination_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 268 · function

```
void boost::parameter::python::aux::def_combination_aux(Def def,F f,End,End,no_keywords const &)
```

Передаёт управление def с аргументами f. Сам вызов записан как отдельная инструкция.

AST · строки 268–272

```
271 Вызывает def(f)
```

<a id="sym-1716504"></a>

## boost::parameter::python::aux::def_combination

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 277 · function

```
void boost::parameter::python::aux::def_combination(Def def,Specs *,Bits,Invoker *)
```

AST с фрагментами · строки 277–299

```
280 Операция — typedef typename mpl::fold< Specs , mpl::pair<mpl::vector0<>, Bits> , combinations_op<mpl::_2, mpl::_1> >::type combination0;
286 Операция — typedef typename combination0::first combination;
288 Операция — typedef typename mpl::apply_wrap1< Invoker, combination >::type invoker;
292 Вызывает def_combination_aux( def , &invoker::execute , typename mpl::begin<combination>::type() , typename mpl::end<combination>::type() , no_keywords() )
```

<a id="sym-1716505"></a>

## boost::parameter::python::aux::def_combinations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 304 · function

```
void boost::parameter::python::aux::def_combinations(Def def,Specs *,Bits,End,Invoker *)
```

AST · строки 304–318

```
307 Вызывает initialize_converter()
309 Вызывает def_combination(def, (Specs*)0, Bits(), (Invoker*)0)
311 Вызывает def_combinations( def , (Specs*)0 , mpl::long_<Bits::value + 1>() , End() , (Invoker*)0 )
```

<a id="sym-1716506"></a>

## boost::parameter::python::aux::def_combinations

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 323 · function

```
void boost::parameter::python::aux::def_combinations(Def,Specs *,End,End,Invoker *)
```

AST · строки 323–325

```
325 Пустое тело функции.
```

<a id="sym-1716507"></a>

## boost::parameter::python::aux::call_policies_as_options::call_policies_as_options

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 332 · function

```
boost::parameter::python::aux::call_policies_as_options::call_policies_as_options(CallPolicies const & call_policies)
```

AST · строки 332–334

```
333 Инициализирует — : call_policies(call_policies)
334 Пустое тело функции.
```

<a id="sym-1716508"></a>

## boost::parameter::python::aux::call_policies_as_options::policies

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 336 · function

```
CallPolicies const & boost::parameter::python::aux::call_policies_as_options::policies() const
```

Границы Ctags · строки 336–339

```
338 Возвращает call_policies
```

<a id="sym-1716509"></a>

## boost::parameter::python::aux::call_policies_as_options::doc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 341 · function

```
char const * boost::parameter::python::aux::call_policies_as_options::doc() const
```

AST · строки 341–344

```
343 Возвращает 0
```

<a id="sym-1716510"></a>

## boost::parameter::python::aux::def_class::def_class

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 352 · function

```
boost::parameter::python::aux::def_class::def_class(Class & cl,char const * name,Options options=Options ())
```

AST · строки 352–356

```
353 Инициализирует — : cl(cl) , name(name) , options(options)
356 Пустое тело функции.
```

<a id="sym-1716511"></a>

## boost::parameter::python::aux::def_class::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 359 · function

```
void boost::parameter::python::aux::def_class::def(F f,not_specified const *) const
```

Передаёт управление cl.def с аргументами name, f. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает cl.def(name, f)
```

<a id="sym-1716512"></a>

## boost::parameter::python::aux::def_class::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 365 · function

```
void boost::parameter::python::aux::def_class::def(F f,void const *) const
```

AST · строки 365–368

```
367 Вызывает cl.def(name, f, options.doc(), options.policies())
```

<a id="sym-1716513"></a>

## boost::parameter::python::aux::def_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 371 · function

```
void boost::parameter::python::aux::def_class::operator ()(F f) const
```

Передаёт управление this->def с аргументами f, &options. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает this->def(f, &options)
```

<a id="sym-1716514"></a>

## boost::parameter::python::aux::def_class::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 377 · function

```
void boost::parameter::python::aux::def_class::def(F f,Keywords const & keywords,not_specified const *) const
```

Передаёт управление cl.def с аргументами name, f, keywords. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает cl.def(name, f, keywords)
```

<a id="sym-1716515"></a>

## boost::parameter::python::aux::def_class::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 383 · function

```
void boost::parameter::python::aux::def_class::def(F f,Keywords const & keywords,void const *) const
```

AST · строки 383–386

```
385 Вызывает cl.def(name, f, keywords, options.doc(), options.policies())
```

<a id="sym-1716516"></a>

## boost::parameter::python::aux::def_class::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 389 · function

```
void boost::parameter::python::aux::def_class::operator ()(F f,Keywords const & keywords) const
```

Передаёт управление this->def с аргументами f, keywords, &options. Сам вызов записан как отдельная инструкция.

AST · строки 389–392

```
391 Вызывает this->def(f, keywords, &options)
```

<a id="sym-1716517"></a>

## boost::parameter::python::aux::def_init::def_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 402 · function

```
boost::parameter::python::aux::def_init::def_init(Class & cl,CallPolicies call_policies=CallPolicies ())
```

AST · строки 402–405

```
403 Инициализирует — : cl(cl) , call_policies(call_policies)
405 Пустое тело функции.
```

<a id="sym-1716518"></a>

## boost::parameter::python::aux::def_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 408 · function

```
void boost::parameter::python::aux::def_init::operator ()(F f) const
```

AST · строки 408–414

```
410 Вызывает cl.def( "__init__" , boost::python::make_constructor(f, call_policies) )
```

<a id="sym-1716519"></a>

## boost::parameter::python::aux::def_init::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 417 · function

```
void boost::parameter::python::aux::def_init::operator ()(F f,Keywords const & keywords) const
```

AST · строки 417–423

```
419 Вызывает cl.def( "__init__" , boost::python::make_constructor(f, call_policies, keywords) )
```

<a id="sym-1716520"></a>

## boost::parameter::python::aux::def_function::def_function

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 431 · function

```
boost::parameter::python::aux::def_function::def_function(char const * name)
```

AST · строки 431–433

```
432 Инициализирует — : name(name)
433 Пустое тело функции.
```

<a id="sym-1716521"></a>

## boost::parameter::python::aux::def_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 436 · function

```
void boost::parameter::python::aux::def_function::operator ()(F f) const
```

Передаёт управление boost::python::def с аргументами name, f. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает boost::python::def(name, f)
```

<a id="sym-1716522"></a>

## boost::parameter::python::aux::def_function::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 442 · function

```
void boost::parameter::python::aux::def_function::operator ()(F f,Keywords const & keywords) const
```

Передаёт управление boost::python::def с аргументами name, f, keywords. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает boost::python::def(name, f, keywords)
```

<a id="sym-1716523"></a>

## boost::parameter::python::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 453 · function

```
void boost::parameter::python::def(char const * name,Signature)
```

AST · строки 453–484

```
455 Операция — typedef mpl::iterator_range< typename mpl::next< typename mpl::begin<Signature>::type >::type , typename mpl::end<Signature>::type > arg_types;
462 Операция — typedef typename mpl::transform< typename M::keywords , arg_types , aux::make_arg_spec<mpl::_1, mpl::_2> , mpl::back_inserter<mpl::vector0<> > >::type arg_specs;
469 Операция — typedef typename mpl::count_if< arg_specs , aux::is_optional<mpl::_1> >::type optional_arity;
474 Операция — typedef typename mpl::front<Signature>::type result_type;
475 Операция — typedef typename mpl::shift_left<mpl::long_<1>, optional_arity>::type upper;
477 Вызывает aux::def_combinations( aux::def_function(name) , (arg_specs*)0 , mpl::long_<0>() , mpl::long_<upper::value>() , (aux::make_invoker<M, result_type>*)0 )
```

<a id="sym-1716524"></a>

## boost::parameter::python::def

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 487 · function

```
void boost::parameter::python::def(Class & cl,char const * name,Signature)
```

AST · строки 487–518

```
489 Операция — typedef mpl::iterator_range< typename mpl::next< typename mpl::begin<Signature>::type >::type , typename mpl::end<Signature>::type > arg_types;
496 Операция — typedef typename mpl::transform< typename M::keywords , arg_types , aux::make_arg_spec<mpl::_1, mpl::_2> , mpl::back_inserter<mpl::vector0<> > >::type arg_specs;
503 Операция — typedef typename mpl::count_if< arg_specs , aux::is_optional<mpl::_1> >::type optional_arity;
508 Операция — typedef typename mpl::front<Signature>::type result_type;
509 Операция — typedef typename mpl::shift_left<mpl::long_<1>, optional_arity>::type upper;
511 Вызывает aux::def_combinations( aux::def_class<Class>(cl, name) , (arg_specs*)0 , mpl::long_<0>() , mpl::long_<upper::value>() , (aux::make_invoker<M, result_type>*)0 )
```

<a id="sym-1716525"></a>

## boost::parameter::python::init::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 585 · function

```
boost::parameter::python::init::init(CallPolicies call_policies=CallPolicies ())
```

AST · строки 585–587

```
586 Инициализирует — : call_policies(call_policies)
587 Пустое тело функции.
```

<a id="sym-1716526"></a>

## boost::parameter::python::init::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 591 · function

```
init<ParameterSpecs,CallPolicies1> boost::parameter::python::init::operator [](CallPolicies1 const & call_policies) const
```

AST · строки 591–594

```
593 Возвращает init<ParameterSpecs, CallPolicies1>(call_policies)
```

<a id="sym-1716527"></a>

## boost::parameter::python::init::visit_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 597 · function

```
void boost::parameter::python::init::visit_aux(Class & cl,mpl::true_) const
```

AST · строки 597–600

```
599 Вызывает cl.def(boost::python::init<>()[call_policies])
```

<a id="sym-1716528"></a>

## boost::parameter::python::init::visit_aux

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 603 · function

```
void boost::parameter::python::init::visit_aux(Class & cl,mpl::false_) const
```

AST · строки 603–625

```
605 Операция — typedef typename mpl::transform< ParameterSpecs , aux::make_kw_spec<mpl::_> , mpl::back_inserter<mpl::vector0<> > >::type arg_specs;
611 Операция — typedef typename mpl::count_if< arg_specs , aux::is_optional<mpl::_> >::type optional_arity;
616 Операция — typedef typename mpl::shift_left<mpl::long_<1>, optional_arity>::type upper;
618 Вызывает aux::def_combinations( aux::def_init<Class, CallPolicies>(cl, call_policies) , (arg_specs*)0 , mpl::long_<0>() , mpl::long_<upper::value>() , (aux::make_init_invoker<typename Class::wrapped_type>*)0 )
```

<a id="sym-1716529"></a>

## boost::parameter::python::init::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 628 · function

```
void boost::parameter::python::init::visit(Class & cl) const
```

AST · строки 628–631

```
630 Вызывает visit_aux(cl, mpl::empty<ParameterSpecs>())
```

<a id="sym-1716530"></a>

## boost::parameter::python::call::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 640 · function

```
boost::parameter::python::call::call(CallPolicies const & call_policies=CallPolicies ())
```

AST · строки 640–642

```
641 Инициализирует — : call_policies(call_policies)
642 Пустое тело функции.
```

<a id="sym-1716531"></a>

## boost::parameter::python::call::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 646 · function

```
call<ParameterSpecs,CallPolicies1> boost::parameter::python::call::operator [](CallPolicies1 const & call_policies) const
```

AST · строки 646–649

```
648 Возвращает call<ParameterSpecs, CallPolicies1>(call_policies)
```

<a id="sym-1716532"></a>

## boost::parameter::python::call::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 652 · function

```
void boost::parameter::python::call::visit(Class & cl) const
```

AST · строки 652–685

```
654 Операция — typedef mpl::iterator_range< typename mpl::next< typename mpl::begin<ParameterSpecs>::type >::type , typename mpl::end<ParameterSpecs>::type > arg_types;
661 Операция — typedef typename mpl::front<ParameterSpecs>::type result_type;
663 Операция — typedef typename mpl::transform< arg_types , aux::make_kw_spec<mpl::_> , mpl::back_inserter<mpl::vector0<> > >::type arg_specs;
669 Операция — typedef typename mpl::count_if< arg_specs , aux::is_optional<mpl::_> >::type optional_arity;
674 Операция — typedef typename mpl::shift_left<mpl::long_<1>, optional_arity>::type upper;
676 Операция — typedef aux::call_policies_as_options<CallPolicies> options;
678 Вызывает aux::def_combinations( aux::def_class<Class, options>(cl, "__call__", options(call_policies)) , (arg_specs*)0 , mpl::long_<0>() , mpl::long_<upper::value>() , (aux::make_call_invoker<typename Class::wrapped_type, result_type>*)0 )
```

<a id="sym-1716533"></a>

## boost::parameter::python::function::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parameter/python.hpp, строка 695 · function

```
void boost::parameter::python::function::visit(Class & cl,char const * name,Options const & options) const
```

AST · строки 695–728

```
697 Операция — typedef mpl::iterator_range< typename mpl::next< typename mpl::begin<ParameterSpecs>::type >::type , typename mpl::end<ParameterSpecs>::type > arg_types;
704 Операция — typedef typename mpl::front<ParameterSpecs>::type result_type;
706 Операция — typedef typename mpl::transform< arg_types , aux::make_kw_spec<mpl::_> , mpl::back_inserter<mpl::vector0<> > >::type arg_specs;
712 Операция — typedef typename mpl::count_if< arg_specs , aux::is_optional<mpl::_> >::type optional_arity;
717 Операция — typedef typename mpl::shift_left<mpl::long_<1>, optional_arity>::type upper;
719 Вызывает aux::def_combinations( aux::def_class<Class, Options>(cl, name, options) , (arg_specs*)0 , mpl::long_<0>() , mpl::long_<upper::value>() , (aux::make_member_invoker< Fwd, result_type, typename Class::wrapped_type >*)0 )
```

<a id="sym-1716534"></a>

## boost::parser::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/concepts.hpp, строка 78 · prototype

```
t. boost::parser::diagnose(kind,message,context,first)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716535"></a>

## boost::parser::diagnose

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/concepts.hpp, строка 79 · prototype

```
t. boost::parser::diagnose(kind,message,context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716536"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 13 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 13–22

```
14 Объявляет — auto & [ _01 ] = x;
17 Возвращает parser::tuple< decltype(_01) & >( _01 )
```

<a id="sym-1716537"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 27 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 27–36

```
28 Объявляет — auto & [ _01, _02 ] = x;
31 Возвращает parser::tuple< decltype(_01) &, decltype(_02) & >( _01, _02 )
```

<a id="sym-1716538"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 41 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 41–50

```
42 Объявляет — auto & [ _01, _02, _03 ] = x;
45 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) & >( _01, _02, _03 )
```

<a id="sym-1716539"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 55 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 55–64

```
56 Объявляет — auto & [ _01, _02, _03, _04 ] = x;
59 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) & >( _01, _02, _03, _04 )
```

<a id="sym-1716540"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 69 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 69–78

```
70 Объявляет — auto & [ _01, _02, _03, _04, _05 ] = x;
73 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) & >( _01, _02, _03, _04, _05 )
```

<a id="sym-1716541"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 83 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 83–93

```
84 Объявляет — auto & [ _01, _02, _03, _04, _05, _06 ] = x;
87 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) & >( _01, _02, _03, _04, _05, _06 )
```

<a id="sym-1716542"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 98 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 98–108

```
99 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07 ] = x;
102 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) & >( _01, _02, _03, _04, _05, _06, _07 )
```

<a id="sym-1716543"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 113 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 113–123

```
114 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08 ] = x;
117 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) & >( _01, _02, _03, _04, _05, _06, _07, _08 )
```

<a id="sym-1716544"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 128 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 128–138

```
129 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09 ] = x;
132 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09 )
```

<a id="sym-1716545"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 143 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 143–153

```
144 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a ] = x;
147 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a )
```

<a id="sym-1716546"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 158 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 158–169

```
159 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b ] = x;
162 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b )
```

<a id="sym-1716547"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 174 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 174–185

```
175 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c ] = x;
178 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c )
```

<a id="sym-1716548"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 190 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 190–201

```
191 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d ] = x;
194 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d )
```

<a id="sym-1716549"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 206 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 206–217

```
207 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e ] = x;
210 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e )
```

<a id="sym-1716550"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 222 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 222–233

```
223 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f ] = x;
226 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f )
```

<a id="sym-1716551"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 238 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 238–252

```
239 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10 ] = x;
243 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10 )
```

<a id="sym-1716552"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 257 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 257–271

```
258 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11 ] = x;
262 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11 )
```

<a id="sym-1716553"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 276 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 276–290

```
277 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12 ] = x;
281 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12 )
```

<a id="sym-1716554"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 295 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 295–309

```
296 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13 ] = x;
300 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13 )
```

<a id="sym-1716555"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 314 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 314–328

```
315 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14 ] = x;
319 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14 )
```

<a id="sym-1716556"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 333 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 333–348

```
334 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15 ] = x;
338 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15 )
```

<a id="sym-1716557"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 353 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 353–368

```
354 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16 ] = x;
358 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16 )
```

<a id="sym-1716558"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 373 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 373–388

```
374 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17 ] = x;
378 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17 )
```

<a id="sym-1716559"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 393 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 393–408

```
394 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18 ] = x;
398 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18 )
```

<a id="sym-1716560"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 413 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 413–428

```
414 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19 ] = x;
418 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19 )
```

<a id="sym-1716561"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 433 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 433–449

```
434 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a ] = x;
438 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a )
```

<a id="sym-1716562"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 454 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 454–470

```
455 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b ] = x;
459 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b )
```

<a id="sym-1716563"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 475 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 475–491

```
476 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c ] = x;
480 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c )
```

<a id="sym-1716564"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 496 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 496–512

```
497 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d ] = x;
501 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d )
```

<a id="sym-1716565"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 517 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 517–533

```
518 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e ] = x;
522 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e )
```

<a id="sym-1716566"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 538 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 538–557

```
539 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f ] = x;
544 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f )
```

<a id="sym-1716567"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 562 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 562–581

```
563 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20 ] = x;
568 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20 )
```

<a id="sym-1716568"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 586 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 586–605

```
587 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21 ] = x;
592 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21 )
```

<a id="sym-1716569"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 610 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 610–629

```
611 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22 ] = x;
616 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22 )
```

<a id="sym-1716570"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 634 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 634–653

```
635 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23 ] = x;
640 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23 )
```

<a id="sym-1716571"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 658 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 658–678

```
659 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24 ] = x;
664 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24 )
```

<a id="sym-1716572"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 683 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 683–703

```
684 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25 ] = x;
689 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25 )
```

<a id="sym-1716573"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 708 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 708–728

```
709 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26 ] = x;
714 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26 )
```

<a id="sym-1716574"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 733 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 733–753

```
734 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27 ] = x;
739 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27 )
```

<a id="sym-1716575"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 758 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 758–778

```
759 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28 ] = x;
764 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28 )
```

<a id="sym-1716576"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 783 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 783–804

```
784 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29 ] = x;
789 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29 )
```

<a id="sym-1716577"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 809 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 809–830

```
810 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a ] = x;
815 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a )
```

<a id="sym-1716578"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 835 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 835–856

```
836 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b ] = x;
841 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b )
```

<a id="sym-1716579"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 861 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 861–882

```
862 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c ] = x;
867 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c )
```

<a id="sym-1716580"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 887 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 887–908

```
888 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d ] = x;
893 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d )
```

<a id="sym-1716581"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 913 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 913–937

```
914 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e ] = x;
920 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e )
```

<a id="sym-1716582"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 942 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 942–966

```
943 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f ] = x;
949 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f )
```

<a id="sym-1716583"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 971 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 971–995

```
972 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30 ] = x;
978 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30 )
```

<a id="sym-1716584"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1000 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1000–1024

```
1001 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31 ] = x;
1007 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31 )
```

<a id="sym-1716585"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1029 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1029–1053

```
1030 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32 ] = x;
1036 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32 )
```

<a id="sym-1716586"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1058 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1058–1083

```
1059 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33 ] = x;
1065 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33 )
```

<a id="sym-1716587"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1088 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1088–1113

```
1089 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34 ] = x;
1095 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34 )
```

<a id="sym-1716588"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1118 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1118–1143

```
1119 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35 ] = x;
1125 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35 )
```

<a id="sym-1716589"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1148 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1148–1173

```
1149 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36 ] = x;
1155 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36 )
```

<a id="sym-1716590"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1178 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1178–1203

```
1179 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37 ] = x;
1185 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37 )
```

<a id="sym-1716591"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1208 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1208–1234

```
1209 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38 ] = x;
1215 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38 )
```

<a id="sym-1716592"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1239 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1239–1265

```
1240 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39 ] = x;
1246 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39 )
```

<a id="sym-1716593"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1270 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1270–1296

```
1271 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a ] = x;
1277 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a )
```

<a id="sym-1716594"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1301 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1301–1327

```
1302 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b ] = x;
1308 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b )
```

<a id="sym-1716595"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1332 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1332–1358

```
1333 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c ] = x;
1339 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c )
```

<a id="sym-1716596"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1363 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1363–1392

```
1364 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d ] = x;
1371 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d )
```

<a id="sym-1716597"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1397 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1397–1426

```
1398 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e ] = x;
1405 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e )
```

<a id="sym-1716598"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1431 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1431–1460

```
1432 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f ] = x;
1439 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f )
```

<a id="sym-1716599"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1465 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1465–1494

```
1466 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40 ] = x;
1473 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40 )
```

<a id="sym-1716600"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1499 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1499–1528

```
1500 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41 ] = x;
1507 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41 )
```

<a id="sym-1716601"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1533 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1533–1563

```
1534 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42 ] = x;
1541 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42 )
```

<a id="sym-1716602"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1568 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1568–1598

```
1569 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43 ] = x;
1576 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43 )
```

<a id="sym-1716603"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1603 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1603–1633

```
1604 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44 ] = x;
1611 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44 )
```

<a id="sym-1716604"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1638 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1638–1668

```
1639 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45 ] = x;
1646 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45 )
```

<a id="sym-1716605"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1673 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1673–1703

```
1674 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46 ] = x;
1681 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46 )
```

<a id="sym-1716606"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1708 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1708–1739

```
1709 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47 ] = x;
1716 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47 )
```

<a id="sym-1716607"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1744 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1744–1775

```
1745 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48 ] = x;
1752 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48 )
```

<a id="sym-1716608"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1780 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1780–1811

```
1781 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49 ] = x;
1788 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49 )
```

<a id="sym-1716609"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1816 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1816–1847

```
1817 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a ] = x;
1824 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a )
```

<a id="sym-1716610"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1852 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1852–1883

```
1853 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b ] = x;
1860 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b )
```

<a id="sym-1716611"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1888 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1888–1922

```
1889 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c ] = x;
1897 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c )
```

<a id="sym-1716612"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1927 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1927–1961

```
1928 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d ] = x;
1936 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d )
```

<a id="sym-1716613"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 1966 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 1966–2000

```
1967 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e ] = x;
1975 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e )
```

<a id="sym-1716614"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2005 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2005–2039

```
2006 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f ] = x;
2014 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f )
```

<a id="sym-1716615"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2044 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2044–2078

```
2045 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50 ] = x;
2053 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50 )
```

<a id="sym-1716616"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2083 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2083–2118

```
2084 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51 ] = x;
2092 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51 )
```

<a id="sym-1716617"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2123 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2123–2158

```
2124 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52 ] = x;
2132 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52 )
```

<a id="sym-1716618"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2163 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2163–2198

```
2164 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53 ] = x;
2172 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53 )
```

<a id="sym-1716619"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2203 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2203–2238

```
2204 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54 ] = x;
2212 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54 )
```

<a id="sym-1716620"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2243 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2243–2278

```
2244 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55 ] = x;
2252 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55 )
```

<a id="sym-1716621"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2283 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2283–2319

```
2284 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56 ] = x;
2292 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56 )
```

<a id="sym-1716622"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2324 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2324–2360

```
2325 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57 ] = x;
2333 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57 )
```

<a id="sym-1716623"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2365 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2365–2401

```
2366 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58 ] = x;
2374 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58 )
```

<a id="sym-1716624"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2406 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2406–2442

```
2407 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59 ] = x;
2415 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59 )
```

<a id="sym-1716625"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2447 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2447–2483

```
2448 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a ] = x;
2456 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a )
```

<a id="sym-1716626"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2488 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2488–2527

```
2489 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b ] = x;
2498 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b )
```

<a id="sym-1716627"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2532 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2532–2571

```
2533 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c ] = x;
2542 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c )
```

<a id="sym-1716628"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2576 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2576–2615

```
2577 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d ] = x;
2586 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d )
```

<a id="sym-1716629"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2620 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2620–2659

```
2621 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e ] = x;
2630 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e )
```

<a id="sym-1716630"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2664 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2664–2703

```
2665 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f ] = x;
2674 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) &, decltype(_5f) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f )
```

<a id="sym-1716631"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2708 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2708–2748

```
2709 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60 ] = x;
2718 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) &, decltype(_5f) &, decltype(_60) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60 )
```

<a id="sym-1716632"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2753 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2753–2793

```
2754 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61 ] = x;
2763 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) &, decltype(_5f) &, decltype(_60) &, decltype(_61) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61 )
```

<a id="sym-1716633"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2798 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2798–2838

```
2799 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61, _62 ] = x;
2808 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) &, decltype(_5f) &, decltype(_60) &, decltype(_61) &, decltype(_62) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61, _62 )
```

<a id="sym-1716634"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2843 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2843–2883

```
2844 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61, _62, _63 ] = x;
2853 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) &, decltype(_5f) &, decltype(_60) &, decltype(_61) &, decltype(_62) &, decltype(_63) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61, _62, _63 )
```

<a id="sym-1716635"></a>

## boost::parser::detail::tie_aggregate_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/aggr_to_tuple_generated.hpp, строка 2888 · function

```
auto boost::parser::detail::tie_aggregate_impl::call(T & x)
```

AST · строки 2888–2928

```
2889 Объявляет — auto & [ _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61, _62, _63, _64 ] = x;
2898 Возвращает parser::tuple< decltype(_01) &, decltype(_02) &, decltype(_03) &, decltype(_04) &, decltype(_05) &, decltype(_06) &, decltype(_07) &, decltype(_08) &, decltype(_09) &, decltype(_0a) &, decltype(_0b) &, decltype(_0c) &, decltype(_0d) &, decltype(_0e) &, decltype(_0f) &, decltype(_10) &, decltype(_11) &, decltype(_12) &, decltype(_13) &, decltype(_14) &, decltype(_15) &, decltype(_16) &, decltype(_17) &, decltype(_18) &, decltype(_19) &, decltype(_1a) &, decltype(_1b) &, decltype(_1c) &, decltype(_1d) &, decltype(_1e) &, decltype(_1f) &, decltype(_20) &, decltype(_21) &, decltype(_22) &, decltype(_23) &, decltype(_24) &, decltype(_25) &, decltype(_26) &, decltype(_27) &, decltype(_28) &, decltype(_29) &, decltype(_2a) &, decltype(_2b) &, decltype(_2c) &, decltype(_2d) &, decltype(_2e) &, decltype(_2f) &, decltype(_30) &, decltype(_31) &, decltype(_32) &, decltype(_33) &, decltype(_34) &, decltype(_35) &, decltype(_36) &, decltype(_37) &, decltype(_38) &, decltype(_39) &, decltype(_3a) &, decltype(_3b) &, decltype(_3c) &, decltype(_3d) &, decltype(_3e) &, decltype(_3f) &, decltype(_40) &, decltype(_41) &, decltype(_42) &, decltype(_43) &, decltype(_44) &, decltype(_45) &, decltype(_46) &, decltype(_47) &, decltype(_48) &, decltype(_49) &, decltype(_4a) &, decltype(_4b) &, decltype(_4c) &, decltype(_4d) &, decltype(_4e) &, decltype(_4f) &, decltype(_50) &, decltype(_51) &, decltype(_52) &, decltype(_53) &, decltype(_54) &, decltype(_55) &, decltype(_56) &, decltype(_57) &, decltype(_58) &, decltype(_59) &, decltype(_5a) &, decltype(_5b) &, decltype(_5c) &, decltype(_5d) &, decltype(_5e) &, decltype(_5f) &, decltype(_60) &, decltype(_61) &, decltype(_62) &, decltype(_63) &, decltype(_64) & >( _01, _02, _03, _04, _05, _06, _07, _08, _09, _0a, _0b, _0c, _0d, _0e, _0f, _10, _11, _12, _13, _14, _15, _16, _17, _18, _19, _1a, _1b, _1c, _1d, _1e, _1f, _20, _21, _22, _23, _24, _25, _26, _27, _28, _29, _2a, _2b, _2c, _2d, _2e, _2f, _30, _31, _32, _33, _34, _35, _36, _37, _38, _39, _3a, _3b, _3c, _3d, _3e, _3f, _40, _41, _42, _43, _44, _45, _46, _47, _48, _49, _4a, _4b, _4c, _4d, _4e, _4f, _50, _51, _52, _53, _54, _55, _56, _57, _58, _59, _5a, _5b, _5c, _5d, _5e, _5f, _60, _61, _62, _63, _64 )
```

<a id="sym-1716636"></a>

## boost::parser::detail::do_short_mapping

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/case_fold.hpp, строка 14 · function

```
std::optional<I> boost::parser::detail::do_short_mapping(short_mapping_range const * first,short_mapping_range const * last,char32_t cp,I out)
```

AST · строки 14–42

```
20 Объявляет — auto it = std::lower_bound( first, last, cp, [](short_mapping_range const & range, char32_t cp) { return range.cp_first_ < cp; });
27 Если (it != first)
28   Объявляет — auto const prev = it - 1;
29   Если (prev->cp_first_ <= cp && cp < prev->cp_last_)
30     Записывает в it значение prev
32 Если (it != last && it->cp_first_ <= cp && cp < it->cp_last_)
33   Объявляет — auto const offset = cp - it->cp_first_;
34   Если (offset % it->stride_ == 0)
35     Записывает в *out++ значение single_mapping_cps[it->first_idx_ + offset / it->stride_]
37     Возвращает out
41 Возвращает std::nullopt
```

<a id="sym-1716637"></a>

## boost::parser::detail::do_short_mapping::__anonecdd0abe0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/case_fold.hpp, строка 24 · function

```
boost::parser::detail::do_short_mapping::__anonecdd0abe0102(short_mapping_range const & range, char32_t cp)
```

Лямбда AST · строки 24–26

```
24 Захват лямбды — []
25 Возвращает range.cp_first_ < cp
```

<a id="sym-1716638"></a>

## boost::parser::detail::case_fold

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/case_fold.hpp, строка 45 · function

```
I boost::parser::detail::case_fold(char32_t cp,I out)
```

AST · строки 45–106

```
48 Если (cp < 0x100)
50   Если (0x41 <= cp && cp < 0x5a)
51     Записывает в *out++ значение cp + 0x20
52     Возвращает out
53   Иначе
53     Если (cp == 0x00DF)
55       Записывает в *out++ значение 0x0073
56       Записывает в *out++ значение 0x0073
57       Возвращает out
58     Иначе
60       Объявляет — auto const first = text::detail::begin(mapping_ranges) + 1;
62       Объявляет — auto const last = text::detail::begin(mapping_ranges) + 7;
63       Если (auto out_opt = do_short_mapping(first, last, cp, out))
64         Возвращает *out_opt
66   Записывает в *out++ значение cp
67   Возвращает out
72 Объявляет — auto const first = text::detail::begin(mapping_ranges);
73 Объявляет — auto const last = text::detail::end(mapping_ranges);
74 Если (auto out_opt = do_short_mapping(first, last, cp, out))
75   Возвращает *out_opt
80 Объявляет — auto const last = detail::text::detail::end(long_mappings);
81 Объявляет — auto const it = std::lower_bound( detail::text::detail::begin(long_mappings), last, cp, [](long_mapping const & mapping, char32_t cp) { return mapping.cp_ < cp; });
88 Если (it != last && it->cp_ == cp)
89   Ветка препроцессора — #if BOOST_PARSER_USE_CONCEPTS
90     Возвращает std::ranges::copy(it->mapping_, text::null_sentinel, out) .out
92     Ветка препроцессора — #else
93       Возвращает std::copy( it->mapping_, std::find( text::detail::begin(it->mapping_), text::detail::end(it->mapping_), 0), out)
104 Записывает в *out++ значение cp
105 Возвращает out
```

<a id="sym-1716639"></a>

## boost::parser::detail::case_fold::__anonecdd0abe0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/case_fold.hpp, строка 85 · function

```
boost::parser::detail::case_fold::__anonecdd0abe0202(long_mapping const & mapping, char32_t cp)
```

Лямбда AST · строки 85–87

```
85 Захват лямбды — []
86 Возвращает mapping.cp_ < cp
```

<a id="sym-1716640"></a>

## boost::parser::detail::hl::forward::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 25 · function

```
decltype(auto) boost::parser::detail::hl::forward::operator ()(T && t)
```

AST · строки 25–28

```
27 Возвращает (T &&) t
```

<a id="sym-1716641"></a>

## boost::parser::detail::hl::make_tuple

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 32 · function

```
auto boost::parser::detail::hl::make_tuple(Args &&...args)
```

AST · строки 32–39

```
34 Ветка препроцессора — #if BOOST_PARSER_USE_STD_TUPLE
35   Возвращает std::make_tuple((Args &&) args...)
36   Ветка препроцессора — #else
37     Возвращает hana::make_tuple((Args &&) args...)
```

<a id="sym-1716642"></a>

## boost::parser::detail::hl::make_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 42 · function

```
auto boost::parser::detail::hl::make_pair(T && t,U && u)
```

AST · строки 42–45

```
44 Возвращает hl::make_tuple((T &&) t, (U &&) u)
```

<a id="sym-1716643"></a>

## boost::parser::detail::hl::concat

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 48 · function

```
auto boost::parser::detail::hl::concat(Tuple1 const & t1,Tuple2 const & t2)
```

AST · строки 48–58

```
50 Ветка препроцессора — #if BOOST_PARSER_USE_STD_TUPLE
51   Возвращает std::tuple_cat(t1, t2)
52   Ветка препроцессора — #else
56     Возвращает hana::insert_range(t1, hana::size(t1), t2)
```

<a id="sym-1716644"></a>

## boost::parser::detail::hl::apply_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 65 · function

```
decltype(((F &&)f)(parser::get ((Tuple &&)t,llong<I>{})...)) boost::parser::detail::hl::apply_impl(F && f,Tuple && t,std::integer_sequence<std::size_t,I...>)
```

AST · строки 65–69

```
68 Возвращает ((F &&) f)(parser::get((Tuple &&) t, llong<I>{})...)
```

<a id="sym-1716645"></a>

## boost::parser::detail::hl::apply

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 75 · function

```
decltype(hl::apply_impl ((F &&)f,(Tuple &&)t,std::make_integer_sequence<std::size_t,tuple_size_<Tuple>>{})) boost::parser::detail::hl::apply(F && f,Tuple && t)
```

AST · строки 75–84

```
80 Возвращает hl::apply_impl( (F &&) f, (Tuple &&) t, std::make_integer_sequence<std::size_t, tuple_size_<Tuple>>{})
```

<a id="sym-1716646"></a>

## boost::parser::detail::hl::for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 90 · function

```
void boost::parser::detail::hl::for_each_impl(Tuple const & t,F && f,std::integer_sequence<std::size_t,I...>)
```

AST · строки 90–95

```
93 Объявляет — int _[] = {0, (f(parser::get(t, llong<I>{})), 0)...};
94 Операция — (void)_
```

<a id="sym-1716647"></a>

## boost::parser::detail::hl::for_each_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 102 · function

```
void boost::parser::detail::hl::for_each_impl(Tuple && t,F && f,std::integer_sequence<std::size_t,I...>)
```

AST · строки 102–106

```
104 Объявляет — int _[] = {0, (f(std::move(parser::get(t, llong<I>{}))), 0)...};
105 Операция — (void)_
```

<a id="sym-1716648"></a>

## boost::parser::detail::hl::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 109 · function

```
void boost::parser::detail::hl::for_each(tuple<Args...> && t,F && f)
```

AST · строки 109–115

```
111 Вызывает hl::for_each_impl( std::move(t), (F &&) f, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716649"></a>

## boost::parser::detail::hl::for_each

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 117 · function

```
void boost::parser::detail::hl::for_each(tuple<Args...> const & t,F && f)
```

AST · строки 117–123

```
119 Вызывает hl::for_each_impl( t, (F &&) f, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716650"></a>

## boost::parser::detail::hl::transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 129 · function

```
auto boost::parser::detail::hl::transform_impl(Tuple const & t,F && f,std::integer_sequence<std::size_t,I...>)
```

AST · строки 129–135

```
132 Возвращает tuple< std::decay_t<decltype(f(parser::get(t, llong<I + offset>{})))>...>{ f(parser::get(t, llong<I + offset>{}))...}
```

<a id="sym-1716651"></a>

## boost::parser::detail::hl::transform_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 142 · function

```
auto  boost::parser::detail::hl::transform_impl(Tuple && t,F && f,std::integer_sequence<std::size_t,I...>)
```

AST · строки 142–148

```
145 Возвращает tuple<std::decay_t<decltype( f(std::move(parser::get(t, llong<I + offset>{}))))>...>{ f(std::move(parser::get(t, llong<I + offset>{})))...}
```

<a id="sym-1716652"></a>

## boost::parser::detail::hl::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 151 · function

```
auto boost::parser::detail::hl::transform(tuple<Args...> && t,F && f)
```

AST · строки 151–157

```
153 Возвращает hl::transform_impl<0>( std::move(t), (F &&) f, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716653"></a>

## boost::parser::detail::hl::transform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 159 · function

```
auto boost::parser::detail::hl::transform(tuple<Args...> const & t,F && f)
```

AST · строки 159–165

```
161 Возвращает hl::transform_impl<0>( t, (F &&) f, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716654"></a>

## boost::parser::detail::hl::fold_left_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 175 · function

```
auto boost::parser::detail::hl::fold_left_dispatch::call(tuple<Args...> const & t,State && s,F const & f)
```

AST · строки 175–179

```
177 Возвращает fold_left_dispatch<I + 1, N>::call( t, f((State &&) s, parser::get(t, llong<I>{})), f)
```

<a id="sym-1716655"></a>

## boost::parser::detail::hl::fold_left_dispatch::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 186 · function

```
auto boost::parser::detail::hl::fold_left_dispatch::call(tuple<Args...> const & t,State && s,F const & f)
```

AST · строки 186–189

```
188 Возвращает (State &&) s
```

<a id="sym-1716656"></a>

## boost::parser::detail::hl::fold_left

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 193 · function

```
auto boost::parser::detail::hl::fold_left(tuple<Args...> const & t,State && s,F const & f)
```

AST · строки 193–197

```
195 Возвращает hl::fold_left_dispatch<0, sizeof...(Args)>::call( t, (State &&) s, (F &&) f)
```

<a id="sym-1716657"></a>

## boost::parser::detail::hl::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 203 · function

```
auto boost::parser::detail::hl::size(tuple<Args...> const & t)
```

AST · строки 203–206

```
205 Возвращает llong<sizeof...(Args)>{}
```

<a id="sym-1716658"></a>

## boost::parser::detail::hl::size_minus_one

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 209 · function

```
auto boost::parser::detail::hl::size_minus_one(tuple<Args...> const & t)
```

AST · строки 209–212

```
211 Возвращает llong<sizeof...(Args) - 1>{}
```

<a id="sym-1716659"></a>

## boost::parser::detail::hl::typesafe_equals::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 223 · function

```
bool boost::parser::detail::hl::typesafe_equals::operator ()(T const & t,U const & u)
```

AST · строки 223–230

```
225 Если (detail::is_detected_v<comparable, T, U>)
226   Возвращает t == u
227 Иначе
228   Возвращает false
```

<a id="sym-1716660"></a>

## boost::parser::detail::hl::contains_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 234 · function

```
bool boost::parser::detail::hl::contains_impl(Tuple const & t,T const & x,std::integer_sequence<std::size_t,I...>)
```

AST · строки 234–240

```
237 Объявляет — typesafe_equals eq;
238 Операция — (void)eq
239 Возвращает (eq(parser::get(t, llong<I>{}), x) || ...)
```

<a id="sym-1716661"></a>

## boost::parser::detail::hl::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 243 · function

```
bool boost::parser::detail::hl::contains(tuple<Args...> const & t,T const & x)
```

AST · строки 243–247

```
245 Возвращает contains_impl( t, x, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716662"></a>

## boost::parser::detail::hl::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 253 · function

```
decltype(auto) boost::parser::detail::hl::front(tuple<Arg,Args...> const & t)
```

Возвращает результат parser::get с аргументами t, llong<0>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает parser::get(t, llong<0>{})
```

<a id="sym-1716663"></a>

## boost::parser::detail::hl::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 258 · function

```
decltype(auto) boost::parser::detail::hl::back(tuple<Arg,Args...> const & t)
```

AST · строки 258–261

```
260 Возвращает parser::get(t, llong<sizeof...(Args)>{})
```

<a id="sym-1716664"></a>

## boost::parser::detail::hl::drop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 267 · function

```
auto boost::parser::detail::hl::drop_front(tuple<Arg,Args...> && t)
```

AST · строки 267–273

```
269 Возвращает hl::transform_impl<1>( std::move(t), forward{}, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716665"></a>

## boost::parser::detail::hl::drop_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 275 · function

```
auto boost::parser::detail::hl::drop_front(tuple<Arg,Args...> const & t)
```

AST · строки 275–281

```
277 Возвращает hl::transform_impl<1>( t, forward{}, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716666"></a>

## boost::parser::detail::hl::drop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 287 · function

```
auto boost::parser::detail::hl::drop_back(tuple<Arg,Args...> && t)
```

AST · строки 287–293

```
289 Возвращает hl::transform_impl<0>( std::move(t), forward{}, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716667"></a>

## boost::parser::detail::hl::drop_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 295 · function

```
auto boost::parser::detail::hl::drop_back(tuple<Arg,Args...> const & t)
```

AST · строки 295–301

```
297 Возвращает hl::transform_impl<0>( t, forward{}, std::make_integer_sequence<std::size_t, sizeof...(Args)>())
```

<a id="sym-1716668"></a>

## boost::parser::detail::hl::first

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 307 · function

```
decltype(auto) boost::parser::detail::hl::first(tuple<T,U> const & t)
```

Возвращает результат parser::get с аргументами t, llong<0>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает parser::get(t, llong<0>{})
```

<a id="sym-1716669"></a>

## boost::parser::detail::hl::second

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 312 · function

```
decltype(auto) boost::parser::detail::hl::second(tuple<T,U> const & t)
```

Возвращает результат parser::get с аргументами t, llong<1>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает parser::get(t, llong<1>{})
```

<a id="sym-1716670"></a>

## boost::parser::detail::hl::make_zip_elem

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 321 · function

```
decltype(auto) boost::parser::detail::hl::make_zip_elem(Tuples const &...ts)
```

AST · строки 321–324

```
323 Возвращает hl::make_tuple(parser::get(ts, llong<I>{})...)
```

<a id="sym-1716671"></a>

## boost::parser::detail::hl::zip_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 327 · function

```
auto boost::parser::detail::hl::zip_impl(std::index_sequence<I...>,Tuples const &...ts)
```

AST · строки 327–330

```
329 Возвращает hl::make_tuple(hl::make_zip_elem<I>(ts...)...)
```

<a id="sym-1716672"></a>

## boost::parser::detail::hl::zip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 341 · function

```
auto boost::parser::detail::hl::zip(Tuple const & t,Tuples const &...ts)
```

AST · строки 341–349

```
343 Возвращает hl::zip_impl( std::make_integer_sequence< std::size_t, tuplesize<std::remove_reference_t<Tuple>>::value>(), t, ts...)
```

<a id="sym-1716673"></a>

## boost::parser::detail::hl::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 355 · function

```
auto boost::parser::detail::hl::append(tuple<Args...> && t,T && x)
```

AST · строки 355–362

```
357 Ветка препроцессора — #if BOOST_PARSER_USE_STD_TUPLE
358   Возвращает std::tuple_cat(std::move(t), std::make_tuple((T &&) x))
359   Ветка препроцессора — #else
360     Возвращает hana::append(std::move(t), (T &&) x)
```

<a id="sym-1716674"></a>

## boost::parser::detail::hl::append

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 364 · function

```
auto boost::parser::detail::hl::append(tuple<Args...> const & t,T && x)
```

AST · строки 364–371

```
366 Ветка препроцессора — #if BOOST_PARSER_USE_STD_TUPLE
367   Возвращает std::tuple_cat(t, std::make_tuple((T &&) x))
368   Ветка препроцессора — #else
369     Возвращает hana::append(t, (T &&) x)
```

<a id="sym-1716675"></a>

## boost::parser::detail::hl::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 377 · function

```
auto boost::parser::detail::hl::prepend(tuple<Args...> && t,T && x)
```

AST · строки 377–384

```
379 Ветка препроцессора — #if BOOST_PARSER_USE_STD_TUPLE
380   Возвращает std::tuple_cat(std::make_tuple((T &&) x), std::move(t))
381   Ветка препроцессора — #else
382     Возвращает hana::prepend(std::move(t), (T &&) x)
```

<a id="sym-1716676"></a>

## boost::parser::detail::hl::prepend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/hl.hpp, строка 386 · function

```
auto boost::parser::detail::hl::prepend(tuple<Args...> const & t,T && x)
```

AST · строки 386–393

```
388 Ветка препроцессора — #if BOOST_PARSER_USE_STD_TUPLE
389   Возвращает std::tuple_cat(std::make_tuple((T &&) x), t)
390   Ветка препроцессора — #else
391     Возвращает hana::prepend(t, (T &&) x)
```

<a id="sym-1716677"></a>

## boost::parser::detail_spirit_x3::cast_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 50 · function

```
TargetChar boost::parser::detail_spirit_x3::cast_char(SourceChar ch)
```

AST · строки 50–72

```
52 Если (std::is_signed_v<TargetChar> != std::is_signed_v<SourceChar>)
54   Если (std::is_signed<SourceChar>::value)
57     Операция — typedef std::make_unsigned_t<SourceChar> USourceChar;
58     Возвращает TargetChar(USourceChar(ch))
60   Иначе
63     Операция — typedef std::make_signed_t<SourceChar> SSourceChar;
64     Возвращает TargetChar(SSourceChar(ch))
67 Иначе
70   Возвращает TargetChar(ch)
```

<a id="sym-1716678"></a>

## boost::parser::detail_spirit_x3::radix_traits::is_valid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 103 · function

```
bool boost::parser::detail_spirit_x3::radix_traits::is_valid(Char ch)
```

AST · строки 103–110

```
105 Если (Radix <= 10)
106   Возвращает (ch >= '0' && ch <= static_cast<Char>('0' + Radix -1))
107 Возвращает (ch >= '0' && ch <= '9') || (ch >= 'a' && ch <= static_cast<Char>('a' + Radix -10 -1)) || (ch >= 'A' && ch <= static_cast<Char>('A' + Radix -10 -1))
```

<a id="sym-1716679"></a>

## boost::parser::detail_spirit_x3::radix_traits::digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 113 · function

```
unsigned boost::parser::detail_spirit_x3::radix_traits::digit(Char ch)
```

AST · строки 113–118

```
115 Если (Radix <= 10 || (ch >= '0' && ch <= '9'))
116   Возвращает ch - '0'
117 Возвращает std::tolower(detail_spirit_x3::cast_char<char>(ch)) - 'a' + 10
```

<a id="sym-1716680"></a>

## boost::parser::detail_spirit_x3::positive_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 126 · function

```
void boost::parser::detail_spirit_x3::positive_accumulator::add(T & n,Char ch,std::false_type)
```

AST · строки 126–130

```
128 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
129 Записывает в n значение n * T(Radix) + T(digit)
```

<a id="sym-1716681"></a>

## boost::parser::detail_spirit_x3::positive_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 133 · function

```
bool boost::parser::detail_spirit_x3::positive_accumulator::add(T & n,Char ch,std::true_type)
```

AST · строки 133–150

```
136 Объявляет — T const max = (std::numeric_limits<T>::max)();
137 Объявляет — T const val = max / Radix;
138 Если (n > val)
139   Возвращает false
141 Объявляет — T tmp = n * Radix;
144 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
145 Если (tmp > max - digit)
146   Возвращает false
148 Записывает в n значение tmp + static_cast<T>(digit)
149 Возвращает true
```

<a id="sym-1716682"></a>

## boost::parser::detail_spirit_x3::negative_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 157 · function

```
void boost::parser::detail_spirit_x3::negative_accumulator::add(T & n,Char ch,std::false_type)
```

AST · строки 157–161

```
159 Объявляет — const int digit = radix_traits<Radix>::digit(ch);
160 Записывает в n значение n * T(Radix) - T(digit)
```

<a id="sym-1716683"></a>

## boost::parser::detail_spirit_x3::negative_accumulator::add

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 164 · function

```
bool boost::parser::detail_spirit_x3::negative_accumulator::add(T & n,Char ch,std::true_type)
```

AST · строки 164–181

```
167 Объявляет — T const min = (std::numeric_limits<T>::min)();
168 Объявляет — T const val = min / T(Radix);
169 Если (n < val)
170   Возвращает false
172 Объявляет — T tmp = n * Radix;
175 Объявляет — int const digit = radix_traits<Radix>::digit(ch);
176 Если (tmp < min + digit)
177   Возвращает false
179 Записывает в n значение tmp - static_cast<T>(digit)
180 Возвращает true
```

<a id="sym-1716684"></a>

## boost::parser::detail_spirit_x3::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 189 · function

```
bool boost::parser::detail_spirit_x3::int_extractor::call(Char ch,std::size_t count,T & n,std::true_type)
```

AST · строки 189–204

```
191 Объявляет — std::size_t constexpr overflow_free = digits_traits<T, Radix>::value - 1;
194 Если (count < overflow_free)
196   Вызывает Accumulator::add(n, ch, std::false_type{})
198 Иначе
200   Если (!Accumulator::add(n, ch, std::true_type{}))
201     Возвращает false
203 Возвращает true
```

<a id="sym-1716685"></a>

## boost::parser::detail_spirit_x3::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 208 · function

```
bool boost::parser::detail_spirit_x3::int_extractor::call(Char ch,std::size_t,T & n,std::false_type)
```

AST · строки 208–213

```
211 Вызывает Accumulator::add(n, ch, std::false_type{})
212 Возвращает true
```

<a id="sym-1716686"></a>

## boost::parser::detail_spirit_x3::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 217 · function

```
bool boost::parser::detail_spirit_x3::int_extractor::call(Char,std::size_t,unused_type,std::false_type)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 217–220

```
219 Возвращает true
```

<a id="sym-1716687"></a>

## boost::parser::detail_spirit_x3::int_extractor::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 224 · function

```
bool boost::parser::detail_spirit_x3::int_extractor::call(Char ch,std::size_t count,T & n)
```

AST · строки 224–234

```
226 Возвращает call(ch, count, n , std::integral_constant<bool, ( (MaxDigits < 0) || (MaxDigits > digits_traits<T, Radix>::value) ) && std::numeric_limits<T>::is_bounded >() )
```

<a id="sym-1716688"></a>

## boost::parser::detail_spirit_x3::check_max_digits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 241 · function

```
bool boost::parser::detail_spirit_x3::check_max_digits::call(std::size_t count)
```

Результат определяет оператор < для левого операнда count и правого операнда MaxDigits.

AST · строки 241–244

```
243 Возвращает count < MaxDigits
```

<a id="sym-1716689"></a>

## boost::parser::detail_spirit_x3::check_max_digits::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 251 · function

```
bool boost::parser::detail_spirit_x3::check_max_digits::call(std::size_t)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 251–254

```
253 Возвращает true
```

<a id="sym-1716690"></a>

## boost::parser::detail_spirit_x3::extract_int_impl::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 266 · function

```
bool boost::parser::detail_spirit_x3::extract_int_impl::parse_main(Iterator & first,Sentinel last,Attribute & attr)
```

AST · строки 266–332

```
271 Операция — typedef radix_traits<Radix> radix_check;
272 Операция — typedef int_extractor<Radix, Accumulator, MaxDigits> extractor;
273 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
276 Объявляет — Iterator it = first;
277 Объявляет — std::size_t leading_zeros = 0;
278 Если (!Accumulate)
281   Цикл с условием — while (it != last && *it == '0' && leading_zeros < MaxDigits)
283     Операция — ++it
284     Операция — ++leading_zeros
288 Операция — typedef Attribute attribute_type;
290 Объявляет — attribute_type val = Accumulate ? attr : attribute_type(0);
291 Объявляет — std::size_t count = 0;
292 Объявляет — char_type ch;
294 Цикл с условием — while (true)
296   Если (!check_max_digits<MaxDigits>::call(count + leading_zeros) || it == last)
298     Выходит из ближайшего цикла или switch — break;
299   Записывает в ch значение *it
300   Если (!radix_check::is_valid(ch) || !extractor::call(ch, count, val))
302     Выходит из ближайшего цикла или switch — break;
303   Операция — ++it
304   Операция — ++count
305   Если (!check_max_digits<MaxDigits>::call(count + leading_zeros) || it == last)
307     Выходит из ближайшего цикла или switch — break;
308   Записывает в ch значение *it
309   Если (!radix_check::is_valid(ch) || !extractor::call(ch, count, val))
311     Выходит из ближайшего цикла или switch — break;
312   Операция — ++it
313   Операция — ++count
314   Если (!check_max_digits<MaxDigits>::call(count + leading_zeros) || it == last)
316     Выходит из ближайшего цикла или switch — break;
317   Записывает в ch значение *it
318   Если (!radix_check::is_valid(ch) || !extractor::call(ch, count, val))
320     Выходит из ближайшего цикла или switch — break;
321   Операция — ++it
322   Операция — ++count
325 Если (count + leading_zeros >= MinDigits)
327   Записывает в attr значение val
328   Записывает в first значение it
329   Возвращает true
331 Возвращает false
```

<a id="sym-1716691"></a>

## boost::parser::detail_spirit_x3::extract_int_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 336 · function

```
bool boost::parser::detail_spirit_x3::extract_int_impl::parse(Iterator & first,Sentinel last,unused_type)
```

AST · строки 336–343

```
341 Объявляет — T n = 0;
342 Возвращает parse_main(first, last, n)
```

<a id="sym-1716692"></a>

## boost::parser::detail_spirit_x3::extract_int_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 347 · function

```
bool boost::parser::detail_spirit_x3::extract_int_impl::parse(Iterator & first,Sentinel last,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–353

```
352 Возвращает parse_main(first, last, attr)
```

<a id="sym-1716693"></a>

## boost::parser::detail_spirit_x3::extract_int_impl::parse_main

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 361 · function

```
bool boost::parser::detail_spirit_x3::extract_int_impl::parse_main(Iterator & first,Sentinel last,Attribute & attr)
```

AST · строки 361–442

```
366 Операция — typedef radix_traits<Radix> radix_check;
367 Операция — typedef int_extractor<Radix, Accumulator, -1> extractor;
368 Операция — typedef typename std::iterator_traits<Iterator>::value_type char_type;
371 Объявляет — Iterator it = first;
372 Объявляет — std::size_t count = 0;
373 Если (!Accumulate)
376   Цикл с условием — while (it != last && *it == '0')
378     Операция — ++it
379     Операция — ++count
382   Если (it == last)
384     Если (count == 0)
385       Возвращает false
386     Записывает в attr значение 0
387     Записывает в first значение it
388     Возвращает true
392 Операция — typedef Attribute attribute_type;
394 Объявляет — attribute_type val = Accumulate ? attr : attribute_type(0);
395 Объявляет — char_type ch = *it;
397 Если (!radix_check::is_valid(ch) || !extractor::call(ch, 0, val))
399   Если (count == 0)
400     Возвращает false
401   Записывает в attr значение val
402   Записывает в first значение it
403   Возвращает true
406 Записывает в count значение 0
407 Операция — ++it
408 Цикл с условием — while (true)
410   Если (it == last)
411     Выходит из ближайшего цикла или switch — break;
412   Записывает в ch значение *it
413   Если (!radix_check::is_valid(ch))
414     Выходит из ближайшего цикла или switch — break;
415   Если (!extractor::call(ch, count, val))
416     Возвращает false
417   Операция — ++it
418   Операция — ++count
419   Если (it == last)
420     Выходит из ближайшего цикла или switch — break;
421   Записывает в ch значение *it
422   Если (!radix_check::is_valid(ch))
423     Выходит из ближайшего цикла или switch — break;
424   Если (!extractor::call(ch, count, val))
425     Возвращает false
426   Операция — ++it
427   Операция — ++count
428   Если (it == last)
429     Выходит из ближайшего цикла или switch — break;
430   Записывает в ch значение *it
431   Если (!radix_check::is_valid(ch))
432     Выходит из ближайшего цикла или switch — break;
433   Если (!extractor::call(ch, count, val))
434     Возвращает false
435   Операция — ++it
436   Операция — ++count
439 Записывает в attr значение val
440 Записывает в first значение it
441 Возвращает true
```

<a id="sym-1716694"></a>

## boost::parser::detail_spirit_x3::extract_int_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 446 · function

```
bool boost::parser::detail_spirit_x3::extract_int_impl::parse(Iterator & first,Sentinel last,unused_type)
```

AST · строки 446–453

```
451 Объявляет — T n = 0;
452 Возвращает parse_main(first, last, n)
```

<a id="sym-1716695"></a>

## boost::parser::detail_spirit_x3::extract_int_impl::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 457 · function

```
bool boost::parser::detail_spirit_x3::extract_int_impl::parse(Iterator & first,Sentinel last,Attribute & attr)
```

Возвращает результат parse_main с аргументами first, last, attr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–463

```
462 Возвращает parse_main(first, last, attr)
```

<a id="sym-1716696"></a>

## boost::parser::detail_spirit_x3::extract_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 474 · function

```
bool boost::parser::detail_spirit_x3::extract_sign(Iterator & first,Sentinel last)
```

AST · строки 474–487

```
476 Операция — (void)last
477 Вызывает BOOST_PARSER_DEBUG_ASSERT(first != last)
480 Объявляет — bool neg = *first == '-';
481 Если (neg || (*first == '+'))
483   Операция — ++first
484   Возвращает neg
486 Возвращает false
```

<a id="sym-1716697"></a>

## boost::parser::detail_spirit_x3::extract_uint::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 502 · function

```
bool boost::parser::detail_spirit_x3::extract_uint::call(Iterator & first,Sentinel last,T & attr)
```

AST · строки 502–523

```
504 Если (first == last)
505   Возвращает false
507 Операция — typedef extract_int_impl< T , Radix , MinDigits , MaxDigits , positive_accumulator<Radix> , Accumulate> extract_type;
516 Объявляет — Iterator save = first;
517 Если (!extract_type::parse(first, last, attr))
519   Записывает в first значение save
520   Возвращает false
522 Возвращает true
```

<a id="sym-1716698"></a>

## boost::parser::detail_spirit_x3::extract_int::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 538 · function

```
bool boost::parser::detail_spirit_x3::extract_int::call(Iterator & first,Sentinel last,T & attr)
```

AST · строки 538–564

```
540 Если (first == last)
541   Возвращает false
543 Операция — typedef extract_int_impl< T, Radix, MinDigits, MaxDigits> extract_pos_type;
547 Операция — typedef extract_int_impl< T, Radix, MinDigits, MaxDigits, negative_accumulator<Radix> > extract_neg_type;
551 Объявляет — Iterator save = first;
552 Объявляет — bool hit = detail_spirit_x3::extract_sign(first, last);
553 Если (hit)
554   Записывает в hit значение extract_neg_type::parse(first, last, attr)
555 Иначе
556   Записывает в hit значение extract_pos_type::parse(first, last, attr)
558 Если (!hit)
560   Записывает в first значение save
561   Возвращает false
563 Возвращает true
```

<a id="sym-1716699"></a>

## boost::parser::detail_spirit_x3::pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 573 · function

```
T boost::parser::detail_spirit_x3::pow10_helper::call(unsigned dim)
```

AST · строки 573–576

```
575 Возвращает std::pow(T(10), T(dim))
```

<a id="sym-1716700"></a>

## boost::parser::detail_spirit_x3::pow10_table::pow10_table

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 585 · function

```
boost::parser::detail_spirit_x3::pow10_table::pow10_table()
```

AST · строки 585–591

```
586 Инициализирует — : exponents()
588 Записывает в exponents[0] значение T(1)
589 Цикл — for (auto i = 1; i != size; ++i)
590   Записывает в exponents[i] значение exponents[i-1] * T(10)
```

<a id="sym-1716701"></a>

## boost::parser::detail_spirit_x3::native_pow10_helper::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 600 · function

```
T boost::parser::detail_spirit_x3::native_pow10_helper::call(unsigned dim)
```

Возвращает результат индексирования table.exponents значением dim. Проверка допустимости индекса внутри оператора [] зависит от типа table.exponents.

AST · строки 600–603

```
602 Возвращает table.exponents[dim]
```

<a id="sym-1716702"></a>

## boost::parser::detail_spirit_x3::pow10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 619 · function

```
T boost::parser::detail_spirit_x3::pow10(unsigned dim)
```

AST · строки 619–622

```
621 Возвращает detail_spirit_x3::pow10_helper<T>::call(dim)
```

<a id="sym-1716703"></a>

## boost::parser::detail_spirit_x3::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 625 · function

```
bool boost::parser::detail_spirit_x3::scale(int exp,T & n)
```

AST · строки 625–658

```
627 Объявляет — constexpr auto max_exp = std::numeric_limits<T>::max_exponent10;
628 Объявляет — constexpr auto min_exp = std::numeric_limits<T>::min_exponent10;
630 Если (exp >= 0)
634   Если (std::is_floating_point_v<T> && exp > max_exp)
635     Возвращает false
636   Обновляет n операцией *= с detail_spirit_x3::pow10<T>(exp)
638 Иначе
640   Если (exp < min_exp)
642     Обновляет n операцией /= с detail_spirit_x3::pow10<T>(-min_exp)
646     Обновляет exp операцией += с -min_exp
647     Если (std::is_floating_point_v<T> && exp < min_exp)
648       Возвращает false
650     Обновляет n операцией /= с detail_spirit_x3::pow10<T>(-exp)
652   Иначе
654     Обновляет n операцией /= с detail_spirit_x3::pow10<T>(-exp)
657 Возвращает true
```

<a id="sym-1716704"></a>

## boost::parser::detail_spirit_x3::scale

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 661 · function

```
bool boost::parser::detail_spirit_x3::scale(int exp,int frac,T & n)
```

Возвращает результат detail_spirit_x3::scale с аргументами exp - frac, n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–664

```
663 Возвращает detail_spirit_x3::scale(exp - frac, n)
```

<a id="sym-1716705"></a>

## boost::parser::detail_spirit_x3::negate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 667 · function

```
T boost::parser::detail_spirit_x3::negate(bool neg,T n)
```

AST · строки 667–670

```
669 Возвращает neg ? -n : n
```

<a id="sym-1716706"></a>

## boost::parser::detail_spirit_x3::extract_real::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 677 · function

```
bool boost::parser::detail_spirit_x3::extract_real::parse(Iterator & first,Sentinel last,Attribute & attr,RealPolicies const & p)
```

AST · строки 677–802

```
680 Если (first == last)
681   Возвращает false
682 Объявляет — Iterator save = first;
686 Объявляет — bool neg = p.parse_sign(first, last);
689 Объявляет — T n = 0;
690 Объявляет — bool got_a_number = p.parse_n(first, last, n);
694 Если (!got_a_number)
697   Если (p.parse_nan(first, last, n) || p.parse_inf(first, last, n))
701     Записывает в attr значение detail_spirit_x3::negate(neg, n)
702     Возвращает true
707   Если (!p.allow_leading_dot)
709     Записывает в first значение save
710     Возвращает false
714 Объявляет — bool e_hit = false;
715 Объявляет — Iterator e_pos;
716 Объявляет — int frac_digits = 0;
719 Если (p.parse_dot(first, last))
724   Объявляет — Iterator savef = first;
725   Если (p.parse_frac_n(first, last, n))
729     Если (!std::is_same_v<T, unused_type>)
730       Записывает в frac_digits значение static_cast<int>(std::distance(savef, first))
732     Вызывает BOOST_PARSER_DEBUG_ASSERT(frac_digits >= 0)
734   Иначе
734     Если (!got_a_number || !p.allow_trailing_dot)
739       Записывает в first значение save
740       Возвращает false
744   Записывает в e_pos значение first
745   Записывает в e_hit значение p.parse_exp(first, last)
747 Иначе
750   Если (!got_a_number)
752     Записывает в first значение save
753     Возвращает false
758   Записывает в e_pos значение first
759   Записывает в e_hit значение p.parse_exp(first, last)
760   Если (p.expect_dot && !e_hit)
762     Записывает в first значение save
763     Возвращает false
767 Если (e_hit)
771   Объявляет — int exp = 0;
772   Если (p.parse_exp_n(first, last, exp))
776     Если (!detail_spirit_x3::scale(exp, frac_digits, n))
777       Возвращает false
779   Иначе
783     Записывает в first значение e_pos
786     Если (!detail_spirit_x3::scale(-frac_digits, n))
787       Возвращает false
790 Иначе
790   Если (frac_digits)
793     Если (!detail_spirit_x3::scale(-frac_digits, n))
794       Возвращает false
798 Записывает в attr значение detail_spirit_x3::negate(neg, n)
801 Возвращает true
```

<a id="sym-1716707"></a>

## boost::parser::detail_spirit_x3::common_type_equal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 812 · function

```
bool boost::parser::detail_spirit_x3::common_type_equal::operator ()(T x,U y)
```

AST · строки 812–816

```
814 Операция — using common_t = std::common_type_t<decltype(x), decltype(y)>;
815 Возвращает (common_t)x == (common_t)y
```

<a id="sym-1716708"></a>

## boost::parser::detail_spirit_x3::string_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 820 · function

```
bool boost::parser::detail_spirit_x3::string_parse(Char const * uc_i,Char const * lc_i,Iterator & first,Sentinel const & last)
```

AST · строки 820–833

```
824 Объявляет — Iterator i = first;
826 Объявляет — common_type_equal eq;
828 Цикл — for (; *uc_i && *lc_i; ++uc_i, ++lc_i, ++i)
829   Если (i == last || (!eq(*uc_i, *i) && !eq(*lc_i, *i)))
830     Возвращает false
831 Записывает в first значение i
832 Возвращает true
```

<a id="sym-1716709"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 852 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_sign(Iterator &,Iterator const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 852–855

```
854 Возвращает false
```

<a id="sym-1716710"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 859 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_n(Iterator & first,Sentinel const & last,Attribute & attr_)
```

AST · строки 859–862

```
861 Возвращает extract_uint<T, 10, 1, -1>::call(first, last, attr_)
```

<a id="sym-1716711"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_dot

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 866 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_dot(Iterator & first,Sentinel const & last)
```

AST · строки 866–872

```
868 Если (first == last || *first != '.')
869   Возвращает false
870 Операция — ++first
871 Возвращает true
```

<a id="sym-1716712"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_frac_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 876 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_frac_n(Iterator & first,Sentinel const & last,Attribute & attr_)
```

AST · строки 876–879

```
878 Возвращает extract_uint<T, 10, 1, -1, true>::call(first, last, attr_)
```

<a id="sym-1716713"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_exp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 883 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_exp(Iterator & first,Sentinel const & last)
```

AST · строки 883–889

```
885 Если (first == last || (*first != 'e' && *first != 'E'))
886   Возвращает false
887 Операция — ++first
888 Возвращает true
```

<a id="sym-1716714"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_exp_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 893 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_exp_n(Iterator & first,Sentinel const & last,int & attr_)
```

AST · строки 893–896

```
895 Возвращает extract_int<int, 10, 1, -1>::call(first, last, attr_)
```

<a id="sym-1716715"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_nan

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 914 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_nan(Iterator & first,Sentinel const & last,Attribute & attr_)
```

AST · строки 914–941

```
916 Если (first == last)
917   Возвращает false
919 Если (*first != 'n' && *first != 'N')
920   Возвращает false
923 Если (detail_spirit_x3::string_parse("nan", "NAN", first, last))
925   Если (first != last && *first == '(')
928     Объявляет — Iterator i = first;
930     Цикл с условием — while (++i != last && *i != ')')
931       Операция — ;
932     Если (i == last)
933       Возвращает false
935     Записывает в first значение ++i
937   Записывает в attr_ значение std::numeric_limits<T>::quiet_NaN()
938   Возвращает true
940 Возвращает false
```

<a id="sym-1716716"></a>

## boost::parser::detail_spirit_x3::ureal_policies::parse_inf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 945 · function

```
bool boost::parser::detail_spirit_x3::ureal_policies::parse_inf(Iterator & first,Sentinel const & last,Attribute & attr_)
```

AST · строки 945–962

```
947 Если (first == last)
948   Возвращает false
950 Если (*first != 'i' && *first != 'I')
951   Возвращает false
954 Если (detail_spirit_x3::string_parse("inf", "INF", first, last))
957   Вызывает detail_spirit_x3::string_parse("inity", "INITY", first, last)
958   Записывает в attr_ значение std::numeric_limits<T>::infinity()
959   Возвращает true
961 Возвращает false
```

<a id="sym-1716717"></a>

## boost::parser::detail_spirit_x3::real_policies::parse_sign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 973 · function

```
bool boost::parser::detail_spirit_x3::real_policies::parse_sign(Iterator & first,Sentinel const & last)
```

Возвращает результат detail_spirit_x3::extract_sign с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 973–976

```
975 Возвращает detail_spirit_x3::extract_sign(first, last)
```

<a id="sym-1716718"></a>

## boost::parser::detail::numeric::BOOST_PARSER_NUMERIC_NS::parse_int

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 1028 · function

```
bool boost::parser::detail::numeric::BOOST_PARSER_NUMERIC_NS::parse_int(I & first,S last,T & attr)
```

AST с фрагментами · строки 1028–1054

```
1030 Если (use_charconv_int<MinDigits, MaxDigits, I, S>)
1031   Ветка препроцессора — #if defined(BOOST_PARSER_HAVE_CHARCONV)
1032     Объявляет — auto unpacked = text::unpack_iterator_and_sentinel(first, last);
1033     Ветка препроцессора — #if defined(BOOST_PARSER_HAVE_STD_CHARCONV)
1034       Объявляет — std::from_chars_result const result = std::from_chars( #else charconv::from_chars_result const result = charconv::from_chars( #endif unpacked.first, unpacked.last, attr, Radix);
1039       Если (result.ec == std::errc())
1040         Записывает в first значение unpacked.repack(result.ptr)
1041         Возвращает true
1043       Возвращает false
1045 Иначе
1045   Если (Signed)
1046     Операция — using extract = detail_spirit_x3:: extract_int<T, Radix, MinDigits, MaxDigits>;
1048     Возвращает extract::call(first, last, attr)
1049   Иначе
1050     Операция — using extract = detail_spirit_x3:: extract_uint<T, Radix, MinDigits, MaxDigits>;
1052     Возвращает extract::call(first, last, attr)
```

<a id="sym-1716719"></a>

## boost::parser::detail::numeric::BOOST_PARSER_NUMERIC_NS::parse_real

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/numeric.hpp, строка 1065 · function

```
bool boost::parser::detail::numeric::BOOST_PARSER_NUMERIC_NS::parse_real(I & first,S last,T & attr)
```

AST с фрагментами · строки 1065–1088

```
1067 Если (use_charconv_real<I, S>)
1068   Ветка препроцессора — #if defined(BOOST_PARSER_HAVE_CHARCONV)
1069     Объявляет — auto unpacked = text::unpack_iterator_and_sentinel(first, last);
1070     Ветка препроцессора — #if defined(BOOST_PARSER_HAVE_STD_CHARCONV)
1071       Объявляет — std::from_chars_result const result = std::from_chars( #else charconv::from_chars_result const result = charconv::from_chars( #endif unpacked.first, unpacked.last, attr);
1076       Если (result.ec == std::errc())
1077         Записывает в first значение unpacked.repack(result.ptr)
1078         Возвращает true
1080       Возвращает false
1082 Иначе
1083   Объявляет — detail_spirit_x3::real_policies<T> policies;
1084   Операция — using extract = detail_spirit_x3:: extract_real<T, detail_spirit_x3::real_policies<T>>;
1086   Возвращает extract::parse(first, last, attr, policies)
```

<a id="sym-1716720"></a>

## boost::parser::detail::_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 27 · prototype

```
decltype(auto) boost::parser::detail::_indent(Context const & context)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717654)

<a id="sym-1716721"></a>

## boost::parser::detail::print_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 30 · function

```
std::ostream & boost::parser::detail::print_char(std::ostream & os,Char c)
```

Границы Ctags с фрагментами · строки 30–46

```
32 Если ( #if defined(__cpp_char8_t)
41   Операция — os << char(c)
42 Иначе
43   Операция — os << c
45 Возвращает os
```

<a id="sym-1716722"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 56 · prototype

```
void boost::parser::detail::print_parser(Context const & context,repeat_parser<Parser,DelimiterParser,MinType,MaxType> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716789)

<a id="sym-1716723"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 63 · prototype

```
void boost::parser::detail::print_parser(Context const & context,opt_parser<Parser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716790)

<a id="sym-1716724"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 70 · prototype

```
void boost::parser::detail::print_parser(Context const & context,or_parser<ParserTuple> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716793)

<a id="sym-1716725"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 77 · prototype

```
void boost::parser::detail::print_parser(Context const & context,perm_parser<ParserTuple,DelimiterParser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716794)

<a id="sym-1716726"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 88 · prototype

```
void boost::parser::detail::print_parser(Context const & context,seq_parser<ParserTuple,BacktrackingTuple,CombiningGroups> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716795)

<a id="sym-1716727"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 96 · prototype

```
void boost::parser::detail::print_parser(Context const & context,action_parser<Parser,Action> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716797)

<a id="sym-1716728"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 103 · prototype

```
void boost::parser::detail::print_parser(Context const & context,transform_parser<Parser,F> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716799)

<a id="sym-1716729"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 110 · prototype

```
void boost::parser::detail::print_parser(Context const & context,omit_parser<Parser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716800)

<a id="sym-1716730"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 117 · prototype

```
void boost::parser::detail::print_parser(Context const & context,raw_parser<Parser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716801)

<a id="sym-1716731"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 125 · prototype

```
void boost::parser::detail::print_parser(Context const & context,string_view_parser<Parser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716802)

<a id="sym-1716732"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 133 · prototype

```
void boost::parser::detail::print_parser(Context const & context,lexeme_parser<Parser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716803)

<a id="sym-1716733"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 140 · prototype

```
void boost::parser::detail::print_parser(Context const & context,no_case_parser<Parser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716804)

<a id="sym-1716734"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 147 · prototype

```
void boost::parser::detail::print_parser(Context const & context,skip_parser<Parser,SkipParser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716805)

<a id="sym-1716735"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 154 · prototype

```
void boost::parser::detail::print_parser(Context const & context,expect_parser<Parser,FailOnMatch> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716806)

<a id="sym-1716736"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 167 · prototype

```
void boost::parser::detail::print_parser(Context const & context,rule_parser<UseCallbacks,Parser,Attribute,LocalState,ParamsTuple> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716807)

<a id="sym-1716737"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 179 · prototype

```
void boost::parser::detail::print_parser(Context const & context,symbol_parser<T> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716809)

<a id="sym-1716738"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 186 · prototype

```
void boost::parser::detail::print_parser(Context const & context,eps_parser<Predicate> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716810)

<a id="sym-1716739"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 193 · prototype

```
void boost::parser::detail::print_parser(Context const & context,eps_parser<nope> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716811)

<a id="sym-1716740"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 200 · prototype

```
void boost::parser::detail::print_parser(Context const & context,eoi_parser const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716812)

<a id="sym-1716741"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 207 · prototype

```
void boost::parser::detail::print_parser(Context const & context,attr_parser<Atribute> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716813)

<a id="sym-1716742"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 214 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_parser<Expected,AttributeType> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716820)

<a id="sym-1716743"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 221 · prototype

```
void boost::parser::detail::print_parser(Context const & context,digit_parser const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716821)

<a id="sym-1716744"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 228 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_subrange_parser<hex_digit_subranges> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716822)

<a id="sym-1716745"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 235 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_subrange_parser<control_subranges> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716823)

<a id="sym-1716746"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 242 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<punct_chars> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716824)

<a id="sym-1716747"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 249 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<symb_chars> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716825)

<a id="sym-1716748"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 256 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<lower_case_chars> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716826)

<a id="sym-1716749"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 263 · prototype

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<upper_case_chars> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716827)

<a id="sym-1716750"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 270 · prototype

```
void boost::parser::detail::print_parser(Context const & context,omit_parser<char_parser<Expected,AttributeType>> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716828)

<a id="sym-1716751"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 277 · prototype

```
void boost::parser::detail::print_parser(Context const & context,string_parser<StrIter,StrSentinel> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716829)

<a id="sym-1716752"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 284 · prototype

```
void boost::parser::detail::print_parser(Context const & context,omit_parser<string_parser<StrIter,StrSentinel>> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716830)

<a id="sym-1716753"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 295 · prototype

```
void boost::parser::detail::print_parser(Context const & context,quoted_string_parser<Quotes,Escapes,CharParser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716831)

<a id="sym-1716754"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 302 · prototype

```
void boost::parser::detail::print_parser(Context const & context,ws_parser<NewlinesOnly,NoNewlines> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716832)

<a id="sym-1716755"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 309 · prototype

```
void boost::parser::detail::print_parser(Context const & context,bool_parser const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716833)

<a id="sym-1716756"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 322 · prototype

```
void boost::parser::detail::print_parser(Context const & context,uint_parser<T,Radix,MinDigits,MaxDigits,Expected> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716834)

<a id="sym-1716757"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 335 · prototype

```
void boost::parser::detail::print_parser(Context const & context,int_parser<T,Radix,MinDigits,MaxDigits,Expected> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716835)

<a id="sym-1716758"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 342 · prototype

```
void boost::parser::detail::print_parser(Context const & context,float_parser<T> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716839)

<a id="sym-1716759"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 349 · prototype

```
void boost::parser::detail::print_parser(Context const & context,float_parser<float> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716840)

<a id="sym-1716760"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 356 · prototype

```
void boost::parser::detail::print_parser(Context const & context,float_parser<double> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716841)

<a id="sym-1716761"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 363 · prototype

```
void boost::parser::detail::print_parser(Context const & context,switch_parser<SwitchValue,OrParser> const & parser,std::ostream & os,int components=0)
```

[Разбор связанной реализации](symbols-1717.md#sym-1716845)

<a id="sym-1716762"></a>

## boost::parser::detail::trace_indent

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 371 · function

```
void boost::parser::detail::trace_indent(std::ostream & os,int indent)
```

AST · строки 371–376

```
373 Цикл — for (int i = 0, end = trace_indent_factor * indent; i != end; ++i)
374   Операция — os << ' '
```

<a id="sym-1716763"></a>

## boost::parser::detail::trace_input_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 381 · function

```
void boost::parser::detail::trace_input_impl::call(std::ostream & os,Iter first_,Sentinel last_,bool quote,int64_t trace_input_cps)
```

AST · строки 381–399

```
388 Объявляет — auto utf8 = BOOST_PARSER_DETAIL_TEXT_SUBRANGE(first_, last_) | text::as_utf8;
389 Объявляет — auto first = utf8.begin();
390 Объявляет — auto last = utf8.end();
391 Если (quote)
392   Операция — os << '"'
393 Цикл — for (int64_t i = 0; i < trace_input_cps && first != last; ++i, ++first)
395   Вызывает detail::print_char(os, *first)
397 Если (quote)
398   Операция — os << '"'
```

<a id="sym-1716764"></a>

## boost::parser::detail::trace_input_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 405 · function

```
void boost::parser::detail::trace_input_impl::call(std::ostream & os,Iter first_,Sentinel last_,bool quote,int64_t trace_input_cps)
```

AST · строки 405–429

```
412 Объявляет — auto r = BOOST_PARSER_DETAIL_TEXT_SUBRANGE(first_, last_);
413 Объявляет — auto r_unpacked = detail::text::unpack_iterator_and_sentinel(first_, last_);
415 Объявляет — auto utf32 = r | text::as_utf32;
416 Объявляет — auto first = utf32.begin();
417 Объявляет — auto const last = utf32.end();
418 Цикл — for (int64_t i = 0; i < trace_input_cps && first != last; ++i)
419   Операция — ++first
421 Если (quote)
422   Операция — os << '"'
423 Объявляет — auto first_repacked = r_unpacked.repack(first.base());
424 Цикл — for (Iter it = first_, end = first_repacked; it != end; ++it)
425   Вызывает detail::print_char(os, *it)
427 Если (quote)
428   Операция — os << '"'
```

<a id="sym-1716765"></a>

## boost::parser::detail::trace_input

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 433 · function

```
void boost::parser::detail::trace_input(std::ostream & os,Iter first,Sentinel last,bool quote=true,int64_t trace_input_cps=8)
```

AST · строки 433–442

```
440 Вызывает trace_input_impl<Iter, Sentinel, sizeof(*first)>::call( os, first, last, quote, trace_input_cps)
```

<a id="sym-1716766"></a>

## boost::parser::detail::trace_begin_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 445 · function

```
void boost::parser::detail::trace_begin_match(std::ostream & os,Iter first,Sentinel last,int indent,std::string_view name)
```

AST · строки 445–456

```
452 Вызывает detail::trace_indent(os, indent)
453 Операция — os << "[begin " << name << "; input="
454 Вызывает detail::trace_input(os, first, last)
455 Операция — os << "]" << std::endl
```

<a id="sym-1716767"></a>

## boost::parser::detail::trace_end_match

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 459 · function

```
void boost::parser::detail::trace_end_match(std::ostream & os,Iter first,Sentinel last,int indent,std::string_view name)
```

AST · строки 459–470

```
466 Вызывает detail::trace_indent(os, indent)
467 Операция — os << "[end " << name << "; input="
468 Вызывает detail::trace_input(os, first, last)
469 Операция — os << "]" << std::endl
```

<a id="sym-1716768"></a>

## boost::parser::detail::trace_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 473 · function

```
void boost::parser::detail::trace_prefix(std::ostream & os,Iter first,Sentinel last,Context const & context,std::string_view name)
```

AST · строки 473–483

```
480 Объявляет — int & indent = detail::_indent(context);
481 Вызывает detail::trace_begin_match(os, first, last, indent, name)
482 Операция — ++indent
```

<a id="sym-1716769"></a>

## boost::parser::detail::trace_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 486 · function

```
void boost::parser::detail::trace_suffix(std::ostream & os,Iter first,Sentinel last,Context const & context,std::string_view name)
```

AST · строки 486–496

```
493 Объявляет — int & indent = detail::_indent(context);
494 Операция — --indent
495 Вызывает detail::trace_end_match(os, first, last, indent, name)
```

<a id="sym-1716770"></a>

## boost::parser::detail::printer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 505 · function

```
std::ostream & boost::parser::detail::printer::operator ()(std::ostream & os,T const &)
```

Границы Ctags · строки 505–508

```
507 Возвращает os << "<<unprintable-value>>"
```

<a id="sym-1716771"></a>

## boost::parser::detail::print_printable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 512 · function

```
void boost::parser::detail::print_printable(std::ostream & os,T const & x)
```

AST · строки 512–515

```
514 Операция — os << x
```

<a id="sym-1716772"></a>

## boost::parser::detail::print_printable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 517 · function

```
void boost::parser::detail::print_printable(std::ostream & os,char c)
```

AST · строки 517–526

```
519 Если (std::isprint(c))
520   Операция — os << "'" << c << "'"
521 Иначе
522   Объявляет — unsigned char c_ = c;
523   Операция — os << "'\\x" << std::hex << std::setfill('0') << (uint32_t)c_ << "'"
```

<a id="sym-1716773"></a>

## boost::parser::detail::print_printable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 528 · function

```
void boost::parser::detail::print_printable(std::ostream & os,char32_t c)
```

AST · строки 528–536

```
530 Если (c < 256)
531   Операция — os << "U"
532   Вызывает detail::print_printable(os, (char)c)
533 Иначе
534   Операция — os << "U'\\U" << std::hex << std::setfill('0') << (int32_t)c << "'"
```

<a id="sym-1716774"></a>

## boost::parser::detail::printer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 541 · function

```
std::ostream & boost::parser::detail::printer::operator ()(std::ostream & os,T const & x)
```

Границы Ctags · строки 541–545

```
543 Вызывает detail::print_printable(os, x)
544 Возвращает os
```

<a id="sym-1716775"></a>

## boost::parser::detail::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 552 · function

```
void boost::parser::detail::print(std::ostream & os,Attribute const & attr)
```

AST · строки 552–576

```
554 Операция — using just_attribute = std::remove_cv_t<std::remove_reference_t<Attribute>>;
556 Если (is_tuple<just_attribute>{})
557   Операция — os << "("
558   Объявляет — bool first = true;
559   Вызывает hl::for_each(attr, [&](auto const & a) { if (!first) os << ", "; detail::print(os, a); first = false; })
565   Операция — os << ")"
566 Иначе
566   Если (is_optional_v<just_attribute>)
567     Если (!attr)
568       Операция — os << "<<empty>>"
569     Иначе
570       Вызывает detail::print(os, *attr)
571   Иначе
571     Если (is_variant_v<just_attribute>)
572       Операция — os << "<<variant>>"
573     Иначе
574       Вызывает printer<just_attribute>{}(os, attr)
```

<a id="sym-1716776"></a>

## boost::parser::detail::print::__anon5620f2690302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 559 · function

```
boost::parser::detail::print::__anon5620f2690302(auto const & a)
```

Лямбда AST · строки 559–564

```
559 Захват лямбды — [&]
560 Если (!first)
561   Операция — os << ", "
562 Вызывает detail::print(os, a)
563 Записывает в first значение false
```

<a id="sym-1716777"></a>

## boost::parser::detail::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 580 · function

```
void boost::parser::detail::print_attribute(std::ostream & os,Attribute const & attr,int indent)
```

AST · строки 580–586

```
582 Вызывает detail::trace_indent(os, indent)
583 Операция — os << "attribute: "
584 Вызывает detail::print(os, attr)
585 Операция — os << "\n"
```

<a id="sym-1716778"></a>

## boost::parser::detail::print_attribute

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 588 · function

```
void boost::parser::detail::print_attribute(std::ostream &,nope const &,int)
```

AST · строки 588–588

```
588 Пустое тело функции.
```

<a id="sym-1716779"></a>

## boost::parser::detail::do_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 590 · function

```
bool boost::parser::detail::do_trace(flags f)
```

AST · строки 590–593

```
592 Возвращает (uint32_t(f) & uint32_t(flags::trace)) == uint32_t(flags::trace)
```

<a id="sym-1716780"></a>

## boost::parser::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 596 · prototype

```
auto boost::parser::detail::resolve(Context const & context,T const & x)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717646)

<a id="sym-1716781"></a>

## boost::parser::detail::resolve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 599 · prototype

```
auto boost::parser::detail::resolve(Context const &,nope n)
```

[Разбор связанной реализации](symbols-1718.md#sym-1717647)

<a id="sym-1716782"></a>

## boost::parser::detail::scoped_trace_t::scoped_trace_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 609 · function

```
boost::parser::detail::scoped_trace_t::scoped_trace_t(std::ostream & os,Iter & first,Sentinel last,Context const & context,flags f,Attribute const & attr,std::string name)
```

AST · строки 609–629

```
616 Инициализирует — : os_(os), initial_first_(first), first_(first), last_(last), context_(context), flags_(f), attr_(attr), name_(std::move(name))
626 Если (!detail::do_trace(flags_))
627   Завершает вызов без значения
628 Вызывает detail::trace_prefix(os, first_, last_, context_, name_)
```

<a id="sym-1716783"></a>

## boost::parser::detail::scoped_trace_t::~scoped_trace_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 631 · function

```
boost::parser::detail::scoped_trace_t::~scoped_trace_t()
```

AST · строки 631–648

```
633 Если (!detail::do_trace(flags_))
634   Завершает вызов без значения
635 Вызывает detail::trace_indent(os_, detail::_indent(context_))
636 Если (*context_.pass_)
637   Операция — os_ << "matched "
638   Вызывает detail::trace_input(os_, initial_first_, first_)
639   Операция — os_ << "\n"
640   Вызывает detail::print_attribute( os_, detail::resolve(context_, attr_), detail::_indent(context_))
644 Иначе
645   Операция — os_ << "no match\n"
647 Вызывает detail::trace_suffix(os_, first_, last_, context_, name_)
```

<a id="sym-1716784"></a>

## boost::parser::detail::scoped_trace_t::scoped_trace_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 667 · function

```
boost::parser::detail::scoped_trace_t::scoped_trace_t()
```

AST · строки 667–667

```
667 Пустое тело функции.
```

<a id="sym-1716785"></a>

## boost::parser::detail::scoped_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 676 · function

```
auto boost::parser::detail::scoped_trace(Parser const & parser,Iter & first,Sentinel last,Context const & context,flags f,Attribute const & attr)
```

AST · строки 676–693

```
684 Если (Context::do_trace)
685   Объявляет — std::stringstream oss;
686   Вызывает detail::print_parser(context, parser, oss)
687   Объявляет — std::ostream & os = BOOST_PARSER_TRACE_OSTREAM;
688   Возвращает scoped_trace_t<true, Iter, Sentinel, Context, Attribute>( os, first, last, context, f, attr, oss.str())
690 Иначе
691   Возвращает scoped_trace_t<false, Iter, Sentinel, Context, Attribute>{}
```

<a id="sym-1716786"></a>

## boost::parser::detail::final_trace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing.hpp, строка 696 · function

```
auto boost::parser::detail::final_trace(Context const & context,flags f,Attribute const & attr)
```

AST · строки 696–710

```
698 Если (!detail::do_trace(f))
699   Завершает вызов без значения
701 Объявляет — std::ostream & os = BOOST_PARSER_TRACE_OSTREAM;
702 Операция — os << "--------------------\n"
703 Если (*context.pass_)
704   Операция — os << "parse succeeded\n"
705   Вызывает detail::print_attribute(os, detail::resolve(context, attr), 0)
706 Иначе
707   Операция — os << "parse failed\n"
709 Операция — os << "--------------------" << std::endl
```

<a id="sym-1716787"></a>

## boost::parser::detail::BOOST_PARSER_TYPE_NAME_NS::type_name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 28 · function

```
auto boost::parser::detail::BOOST_PARSER_TYPE_NAME_NS::type_name()
```

AST · строки 28–35

```
30 Ветка препроцессора — #if BOOST_PARSER_HAVE_BOOST_TYPEINDEX
31   Возвращает typeindex::type_id<T>().pretty_name()
32   Ветка препроцессора — #else
33     Возвращает typeid(T).name()
```

<a id="sym-1716788"></a>

## boost::parser::detail::print_expected

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 85 · function

```
void boost::parser::detail::print_expected(Context const & context,std::ostream & os,Expected expected,bool no_parens=false)
```

AST · строки 85–98

```
91 Если (is_nope_v<Expected>)
92   Завершает вызов без значения
93 Если (!no_parens)
94   Операция — os << "("
95 Вызывает detail::print(os, detail::resolve(context, expected))
96 Если (!no_parens)
97   Операция — os << ")"
```

<a id="sym-1716789"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 106 · function

```
void boost::parser::detail::print_parser(Context const & context,repeat_parser<Parser,DelimiterParser,MinType,MaxType> const & parser,std::ostream & os,int components)
```

AST · строки 106–155

```
112 Если (is_nope_v<DelimiterParser>)
113   Объявляет — auto const min_ = detail::resolve(context, parser.min_);
114   Объявляет — auto const max_ = detail::resolve(context, parser.max_);
115   Объявляет — constexpr bool n_ary_child = n_aray_parser_v<Parser>;
116   Если (min_ == 0 && max_ == Inf)
117     Операция — os << "*"
118     Если (n_ary_child)
119       Операция — os << "("
120     Вызывает detail::print_parser( context, parser.parser_, os, components + 1)
122     Если (n_ary_child)
123       Операция — os << ")"
124   Иначе
124     Если (min_ == 1 && max_ == Inf)
125       Операция — os << "+"
126       Если (n_ary_child)
127         Операция — os << "("
128       Вызывает detail::print_parser( context, parser.parser_, os, components + 1)
130       Если (n_ary_child)
131         Операция — os << ")"
132     Иначе
133       Операция — os << "repeat("
134       Вызывает detail::print(os, min_)
135       Если (min_ == max_)
136         Операция — os << ")["
137       Иначе
138         Операция — os << ", "
139         Если (max_ == unbounded)
140           Операция — os << "Inf"
141         Иначе
142           Вызывает detail::print(os, max_)
143         Операция — os << ")["
145       Вызывает detail::print_parser( context, parser.parser_, os, components + 1)
147       Операция — os << "]"
149 Иначе
150   Вызывает detail::print_parser(context, parser.parser_, os, components + 1)
151   Операция — os << " % "
152   Вызывает detail::print_parser( context, parser.delimiter_parser_, os, components + 2)
```

<a id="sym-1716790"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 158 · function

```
void boost::parser::detail::print_parser(Context const & context,opt_parser<Parser> const & parser,std::ostream & os,int components)
```

AST · строки 158–171

```
164 Операция — os << "-"
165 Объявляет — constexpr bool n_ary_child = n_aray_parser_v<Parser>;
166 Если (n_ary_child)
167   Операция — os << "("
168 Вызывает detail::print_parser(context, parser.parser_, os, components + 1)
169 Если (n_ary_child)
170   Операция — os << ")"
```

<a id="sym-1716791"></a>

## boost::parser::detail::print_or_like_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 174 · function

```
void boost::parser::detail::print_or_like_parser(Context const & context,Parser const & parser,std::ostream & os,int components,std::string_view or_ellipsis,std::string_view ws_or)
```

AST · строки 174–197

```
182 Объявляет — int i = 0;
183 Объявляет — bool printed_ellipsis = false;
184 Вызывает hl::for_each(parser.parsers_, [&](auto const & parser) { if (components == parser_component_limit) { if (!printed_ellipsis) os << or_ellipsis; printed_ellipsis = true; return; } if (i) os << ws_or; detail::print_parser(context, parser, os, components); ++components; ++i; })
```

<a id="sym-1716792"></a>

## boost::parser::detail::print_or_like_parser::__anonf857f4fa0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 184 · function

```
boost::parser::detail::print_or_like_parser::__anonf857f4fa0102(auto const & parser)
```

Лямбда AST · строки 184–196

```
184 Захват лямбды — [&]
185 Если (components == parser_component_limit)
186   Если (!printed_ellipsis)
187     Операция — os << or_ellipsis
188   Записывает в printed_ellipsis значение true
189   Завершает вызов без значения
191 Если (i)
192   Операция — os << ws_or
193 Вызывает detail::print_parser(context, parser, os, components)
194 Операция — ++components
195 Операция — ++i
```

<a id="sym-1716793"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 200 · function

```
void boost::parser::detail::print_parser(Context const & context,or_parser<ParserTuple> const & parser,std::ostream & os,int components)
```

Передаёт управление detail::print_or_like_parser с аргументами  context, parser, os, components, " | ...", " | ". Сам вызов записан как отдельная инструкция.

AST · строки 200–208

```
206 Вызывает detail::print_or_like_parser( context, parser, os, components, " | ...", " | ")
```

<a id="sym-1716794"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 211 · function

```
void boost::parser::detail::print_parser(Context const & context,perm_parser<ParserTuple,DelimiterParser> const & parser,std::ostream & os,int components)
```

AST · строки 211–227

```
217 Если (!is_nope_v<DelimiterParser>)
218   Операция — os << "delimiter("
219   Вызывает detail::print_parser( context, parser.delimiter_parser_, os, components)
221   Операция — os << ")["
223 Вызывает detail::print_or_like_parser( context, parser, os, components, " || ...", " || ")
225 Если (!is_nope_v<DelimiterParser>)
226   Операция — os << "]"
```

<a id="sym-1716795"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 234 · function

```
void boost::parser::detail::print_parser(Context const & context,seq_parser<ParserTuple,BacktrackingTuple,CombiningGroups> const & parser,std::ostream & os,int components)
```

AST · строки 234–274

```
241 Объявляет — int prev_group = 0;
242 Объявляет — int i = 0;
243 Объявляет — bool printed_ellipsis = false;
244 Операция — using combining_groups = detail::combining_t<ParserTuple, CombiningGroups>;
246 Вызывает hl::for_each( hl::zip(parser.parsers_, BacktrackingTuple{}, combining_groups{}), [&](auto const & parser_and_backtrack) { using namespace literals; auto const & parser = parser::get(parser_and_backtrack, 0_c); auto const backtrack = parser::get(parser_and_backtrack, 1_c); auto const group = parser::get(parser_and_backtrack, 2_c); if (components == parser_component_limit) { if (!printed_ellipsis) { os << (backtrack ? " >> ..." : " > ..."); } printed_ellipsis = true; return; } if (group != prev_group && prev_group) os << ']'; if (i) os << (backtrack ? " >> " : " > "); if (group != prev_group && group) os << (group == -1 ? "separate[" : "merge["); detail::print_parser(context, parser, os, components); ++components; ++i; prev_group = (int)group; })
272 Если (prev_group && !printed_ellipsis)
273   Операция — os << ']'
```

<a id="sym-1716796"></a>

## boost::parser::detail::print_parser::__anonf857f4fa0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 248 · function

```
boost::parser::detail::print_parser::__anonf857f4fa0202(auto const & parser_and_backtrack)
```

Лямбда AST · строки 248–271

```
248 Захват лямбды — [&]
249 Объявляет — using namespace literals;
250 Объявляет — auto const & parser = parser::get(parser_and_backtrack, 0_c);
251 Объявляет — auto const backtrack = parser::get(parser_and_backtrack, 1_c);
252 Объявляет — auto const group = parser::get(parser_and_backtrack, 2_c);
254 Если (components == parser_component_limit)
255   Если (!printed_ellipsis)
256     Операция — os << (backtrack ? " >> ..." : " > ...")
258   Записывает в printed_ellipsis значение true
259   Завершает вызов без значения
261 Если (group != prev_group && prev_group)
262   Операция — os << ']'
263 Если (i)
264   Операция — os << (backtrack ? " >> " : " > ")
265 Если (group != prev_group && group)
266   Операция — os << (group == -1 ? "separate[" : "merge[")
267 Вызывает detail::print_parser(context, parser, os, components)
268 Операция — ++components
269 Операция — ++i
270 Записывает в prev_group значение (int)group
```

<a id="sym-1716797"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 277 · function

```
void boost::parser::detail::print_parser(Context const & context,action_parser<Parser,Action> const & parser,std::ostream & os,int components)
```

AST · строки 277–285

```
283 Вызывает detail::print_parser(context, parser.parser_, os, components)
284 Операция — os << "[<<action>>]"
```

<a id="sym-1716798"></a>

## boost::parser::detail::print_directive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 288 · function

```
void boost::parser::detail::print_directive(Context const & context,std::string_view name,Parser const & parser,std::ostream & os,int components)
```

AST · строки 288–301

```
295 Операция — os << name << "["
296 Если (++components == parser_component_limit)
297   Операция — os << "..."
298 Иначе
299   Вызывает detail::print_parser(context, parser, os, components + 1)
300 Операция — os << "]"
```

<a id="sym-1716799"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 304 · function

```
void boost::parser::detail::print_parser(Context const & context,transform_parser<Parser,F> const & parser,std::ostream & os,int components)
```

AST · строки 304–312

```
310 Вызывает detail::print_directive( context, "transform(<<f>>)", parser.parser_, os, components)
```

<a id="sym-1716800"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 315 · function

```
void boost::parser::detail::print_parser(Context const & context,omit_parser<Parser> const & parser,std::ostream & os,int components)
```

Передаёт управление detail::print_directive с аргументами  context, "omit", parser.parser_, os, components. Сам вызов записан как отдельная инструкция.

AST · строки 315–323

```
321 Вызывает detail::print_directive( context, "omit", parser.parser_, os, components)
```

<a id="sym-1716801"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 326 · function

```
void boost::parser::detail::print_parser(Context const & context,raw_parser<Parser> const & parser,std::ostream & os,int components)
```

Передаёт управление detail::print_directive с аргументами context, "raw", parser.parser_, os, components. Сам вызов записан как отдельная инструкция.

AST · строки 326–333

```
332 Вызывает detail::print_directive(context, "raw", parser.parser_, os, components)
```

<a id="sym-1716802"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 337 · function

```
void boost::parser::detail::print_parser(Context const & context,string_view_parser<Parser> const & parser,std::ostream & os,int components)
```

Передаёт управление detail::print_directive с аргументами  context, "string_view", parser.parser_, os, components. Сам вызов записан как отдельная инструкция.

AST · строки 337–345

```
343 Вызывает detail::print_directive( context, "string_view", parser.parser_, os, components)
```

<a id="sym-1716803"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 349 · function

```
void boost::parser::detail::print_parser(Context const & context,lexeme_parser<Parser> const & parser,std::ostream & os,int components)
```

Передаёт управление detail::print_directive с аргументами  context, "lexeme", parser.parser_, os, components. Сам вызов записан как отдельная инструкция.

AST · строки 349–357

```
355 Вызывает detail::print_directive( context, "lexeme", parser.parser_, os, components)
```

<a id="sym-1716804"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 360 · function

```
void boost::parser::detail::print_parser(Context const & context,no_case_parser<Parser> const & parser,std::ostream & os,int components)
```

Передаёт управление detail::print_directive с аргументами  context, "no_case", parser.parser_, os, components. Сам вызов записан как отдельная инструкция.

AST · строки 360–368

```
366 Вызывает detail::print_directive( context, "no_case", parser.parser_, os, components)
```

<a id="sym-1716805"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 371 · function

```
void boost::parser::detail::print_parser(Context const & context,skip_parser<Parser,SkipParser> const & parser,std::ostream & os,int components)
```

AST · строки 371–388

```
377 Если (is_nope_v<SkipParser>)
378   Вызывает detail::print_directive( context, "skip", parser.parser_, os, components)
380 Иначе
381   Операция — os << "skip("
382   Вызывает detail::print_parser( context, parser.skip_parser_.parser_, os, components)
384   Операция — os << ")"
385   Вызывает detail::print_directive( context, "", parser.parser_, os, components + 1)
```

<a id="sym-1716806"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 391 · function

```
void boost::parser::detail::print_parser(Context const & context,expect_parser<Parser,FailOnMatch> const & parser,std::ostream & os,int components)
```

AST · строки 391–407

```
397 Если (FailOnMatch)
398   Операция — os << "!"
399 Иначе
400   Операция — os << "&"
401 Объявляет — constexpr bool n_ary_child = n_aray_parser_v<Parser>;
402 Если (n_ary_child)
403   Операция — os << "("
404 Вызывает detail::print_parser(context, parser.parser_, os, components + 1)
405 Если (n_ary_child)
406   Операция — os << ")"
```

<a id="sym-1716807"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 416 · function

```
void boost::parser::detail::print_parser(Context const & context,rule_parser<UseCallbacks,Parser,Attribute,LocalState,ParamsTuple> const & parser,std::ostream & os,int components)
```

AST · строки 416–438

```
427 Операция — os << parser.diagnostic_text_
428 Если (!is_nope_v<ParamsTuple>)
429   Операция — os << ".with("
430   Объявляет — int i = 0;
431   Вызывает hl::for_each(parser.params_, [&](auto const & param) { if (i++) os << ", "; detail::print_expected(context, os, param, true); })
436   Операция — os << ")"
```

<a id="sym-1716808"></a>

## boost::parser::detail::print_parser::__anonf857f4fa0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 431 · function

```
boost::parser::detail::print_parser::__anonf857f4fa0302(auto const & param)
```

Лямбда AST · строки 431–435

```
431 Захват лямбды — [&]
432 Если (i++)
433   Операция — os << ", "
434 Вызывает detail::print_expected(context, os, param, true)
```

<a id="sym-1716809"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 441 · function

```
void boost::parser::detail::print_parser(Context const & context,symbol_parser<T> const & parser,std::ostream & os,int components)
```

AST · строки 441–451

```
447 Если (parser.diagnostic_text_.empty())
448   Операция — os << "symbols<" << detail::type_name<T>() << ">"
449 Иначе
450   Операция — os << parser.diagnostic_text_
```

<a id="sym-1716810"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 454 · function

```
void boost::parser::detail::print_parser(Context const & context,eps_parser<Predicate> const & parser,std::ostream & os,int components)
```

AST · строки 454–461

```
460 Операция — os << "eps(<<pred>>)"
```

<a id="sym-1716811"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 464 · function

```
void boost::parser::detail::print_parser(Context const & context,eps_parser<nope> const & parser,std::ostream & os,int components)
```

AST · строки 464–471

```
470 Операция — os << "eps"
```

<a id="sym-1716812"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 474 · function

```
void boost::parser::detail::print_parser(Context const & context,eoi_parser const & parser,std::ostream & os,int components)
```

AST · строки 474–481

```
480 Операция — os << "eoi"
```

<a id="sym-1716813"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 484 · function

```
void boost::parser::detail::print_parser(Context const & context,attr_parser<Atribute> const & parser,std::ostream & os,int components)
```

AST · строки 484–492

```
490 Операция — os << "attr"
491 Вызывает detail::print_expected(context, os, parser.attr_)
```

<a id="sym-1716814"></a>

## boost::parser::detail::print_expected_char_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 500 · function

```
void boost::parser::detail::print_expected_char_impl::call(Context const & context,std::ostream & os,ResolvedExpected expected)
```

Передаёт управление detail::print с аргументами os, expected. Сам вызов записан как отдельная инструкция.

AST · строки 500–506

```
505 Вызывает detail::print(os, expected)
```

<a id="sym-1716815"></a>

## boost::parser::detail::print_expected_char_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 513 · function

```
void boost::parser::detail::print_expected_char_impl::call(Context const & context,std::ostream & os,char32_t expected)
```

AST · строки 513–526

```
515 Если (expected == '\'')
516   Операция — os << "'\\''"
517   Завершает вызов без значения
519 Объявляет — std::array<char32_t, 1> cps = {{expected}};
520 Объявляет — auto const r = cps | text::as_utf8;
521 Операция — os << "'"
522 Перебор — for (auto c : r)
523   Вызывает detail::print_char(os, c)
525 Операция — os << "'"
```

<a id="sym-1716816"></a>

## boost::parser::detail::print_expected_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 530 · function

```
void boost::parser::detail::print_expected_char(Context const & context,std::ostream & os,Expected expected)
```

AST · строки 530–536

```
533 Объявляет — auto resolved_expected = detail::resolve(context, expected);
534 Вызывает detail::print_expected_char_impl<Context, decltype(resolved_expected)>:: call(context, os, resolved_expected)
```

<a id="sym-1716817"></a>

## boost::parser::detail::char_print_parser_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 541 · function

```
void boost::parser::detail::char_print_parser_impl::call(Context const & context,std::ostream & os,T expected)
```

Передаёт управление detail::print_expected_char с аргументами context, os, expected. Сам вызов записан как отдельная инструкция.

AST · строки 541–544

```
543 Вызывает detail::print_expected_char(context, os, expected)
```

<a id="sym-1716818"></a>

## boost::parser::detail::char_print_parser_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 550 · function

```
void boost::parser::detail::char_print_parser_impl::call(Context const & context,std::ostream & os,char_pair<T,U> expected)
```

AST · строки 550–558

```
555 Вызывает detail::print_expected_char(context, os, expected.lo_)
556 Операция — os << ", "
557 Вызывает detail::print_expected_char(context, os, expected.hi_)
```

<a id="sym-1716819"></a>

## boost::parser::detail::char_print_parser_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 564 · function

```
void boost::parser::detail::char_print_parser_impl::call(Context const & context,std::ostream & os,char_range<Iter,Sentinel,B> expected)
```

AST · строки 564–575

```
569 Операция — os << "\""
570 Объявляет — auto const r = expected.chars_ | text::as_utf8;
571 Перебор — for (auto c : r)
572   Вызывает detail::print_char(os, c)
574 Операция — os << "\""
```

<a id="sym-1716820"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 579 · function

```
void boost::parser::detail::print_parser(Context const & context,char_parser<Expected,AttributeType> const & parser,std::ostream & os,int components)
```

AST · строки 579–597

```
585 Если (std::is_same_v<AttributeType, uint32_t>)
586   Операция — os << "cp"
587 Иначе
587   Если (std::is_same_v<AttributeType, char>)
588     Операция — os << "cu"
589   Иначе
590     Операция — os << "char_"
591 Если (!is_nope_v<Expected>)
592   Операция — os << "("
593   Вызывает char_print_parser_impl<Context, Expected>::call( context, os, parser.expected_)
595   Операция — os << ")"
```

<a id="sym-1716821"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 600 · function

```
void boost::parser::detail::print_parser(Context const & context,digit_parser const & parser,std::ostream & os,int components)
```

AST · строки 600–607

```
606 Операция — os << "digit"
```

<a id="sym-1716822"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 610 · function

```
void boost::parser::detail::print_parser(Context const & context,char_subrange_parser<hex_digit_subranges> const & parser,std::ostream & os,int components)
```

AST · строки 610–617

```
616 Операция — os << "hex_digit"
```

<a id="sym-1716823"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 620 · function

```
void boost::parser::detail::print_parser(Context const & context,char_subrange_parser<control_subranges> const & parser,std::ostream & os,int components)
```

AST · строки 620–627

```
626 Операция — os << "control"
```

<a id="sym-1716824"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 630 · function

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<punct_chars> const & parser,std::ostream & os,int components)
```

AST · строки 630–637

```
636 Операция — os << "punct"
```

<a id="sym-1716825"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 640 · function

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<symb_chars> const & parser,std::ostream & os,int components)
```

AST · строки 640–647

```
646 Операция — os << "symb"
```

<a id="sym-1716826"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 650 · function

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<lower_case_chars> const & parser,std::ostream & os,int components)
```

AST · строки 650–657

```
656 Операция — os << "lower"
```

<a id="sym-1716827"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 660 · function

```
void boost::parser::detail::print_parser(Context const & context,char_set_parser<upper_case_chars> const & parser,std::ostream & os,int components)
```

AST · строки 660–667

```
666 Операция — os << "upper"
```

<a id="sym-1716828"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 670 · function

```
void boost::parser::detail::print_parser(Context const & context,omit_parser<char_parser<Expected,AttributeType>> const & parser,std::ostream & os,int components)
```

AST · строки 670–682

```
676 Если (is_nope_v<Expected>)
677   Операция — os << "omit[char_]"
678 Иначе
679   Вызывает char_print_parser_impl<Context, Expected>::call( context, os, parser.parser_.expected_)
```

<a id="sym-1716829"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 685 · function

```
void boost::parser::detail::print_parser(Context const & context,string_parser<StrIter,StrSentinel> const & parser,std::ostream & os,int components)
```

AST · строки 685–698

```
691 Операция — os << "string(\""
692 Перебор — for (auto c : BOOST_PARSER_DETAIL_TEXT_SUBRANGE( parser.expected_first_, parser.expected_last_) | text::as_utf8)
695   Вызывает detail::print_char(os, c)
697 Операция — os << "\")"
```

<a id="sym-1716830"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 701 · function

```
void boost::parser::detail::print_parser(Context const & context,omit_parser<string_parser<StrIter,StrSentinel>> const & parser,std::ostream & os,int components)
```

AST · строки 701–715

```
707 Операция — os << "\""
708 Перебор — for (auto c : BOOST_PARSER_DETAIL_TEXT_SUBRANGE( parser.parser_.expected_first_, parser.parser_.expected_last_) | text::as_utf8)
712   Вызывает detail::print_char(os, c)
714 Операция — os << "\""
```

<a id="sym-1716831"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 722 · function

```
void boost::parser::detail::print_parser(Context const & context,quoted_string_parser<Quotes,Escapes,CharParser> const & parser,std::ostream & os,int components)
```

AST · строки 722–740

```
728 Операция — os << "quoted_string("
729 Если (is_nope_v<Quotes>)
730   Вызывает detail::print_expected_char_impl<Context, char32_t>::call( context, os, parser.ch_)
732 Иначе
733   Операция — os << '"'
734   Перебор — for (auto c : parser.chs_ | text::as_utf8)
735     Вызывает detail::print_char(os, c)
737   Операция — os << '"'
739 Операция — os << ')'
```

<a id="sym-1716832"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 743 · function

```
void boost::parser::detail::print_parser(Context const & context,ws_parser<NewlinesOnly,NoNewlines> const & parser,std::ostream & os,int components)
```

AST · строки 743–755

```
749 Если (NoNewlines)
750   Операция — os << "blank"
751 Иначе
751   Если (NewlinesOnly)
752     Операция — os << "eol"
753   Иначе
754     Операция — os << "ws"
```

<a id="sym-1716833"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 758 · function

```
void boost::parser::detail::print_parser(Context const & context,bool_parser const & parser,std::ostream & os,int components)
```

AST · строки 758–765

```
764 Операция — os << "bool_"
```

<a id="sym-1716834"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 774 · function

```
void boost::parser::detail::print_parser(Context const & context,uint_parser<T,Radix,MinDigits,MaxDigits,Expected> const & parser,std::ostream & os,int components)
```

AST · строки 774–809

```
780 Если (MinDigits == 1 && MaxDigits == -1)
781   Если (std::is_same_v<T, unsigned short>)
782     Операция — os << "ushort_"
783     Вызывает detail::print_expected(context, os, parser.expected_)
784     Завершает вызов без значения
785   Иначе
785     Если (std::is_same_v<T, unsigned int>)
786       Если (Radix == 2)
787         Операция — os << "bin"
788       Иначе
788         Если (Radix == 8)
789           Операция — os << "oct"
790         Иначе
790           Если (Radix == 16)
791             Операция — os << "hex"
792           Иначе
792             Если (Radix == 10)
793               Операция — os << "uint_"
794       Вызывает detail::print_expected(context, os, parser.expected_)
795       Завершает вызов без значения
796     Иначе
796       Если (Radix == 10 && std::is_same_v<T, unsigned long>)
797         Операция — os << "ulong_"
798         Вызывает detail::print_expected(context, os, parser.expected_)
799         Завершает вызов без значения
800       Иначе
800         Если (Radix == 10 && std::is_same_v<T, unsigned long long>)
801           Операция — os << "ulong_long"
802           Вызывает detail::print_expected(context, os, parser.expected_)
803           Завершает вызов без значения
806 Операция — os << "uint<" << detail::type_name<T>() << ", " << Radix << ", " << MinDigits << ", " << MaxDigits << ">"
808 Вызывает detail::print_expected(context, os, parser.expected_)
```

<a id="sym-1716835"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 818 · function

```
void boost::parser::detail::print_parser(Context const & context,int_parser<T,Radix,MinDigits,MaxDigits,Expected> const & parser,std::ostream & os,int components)
```

AST · строки 818–846

```
824 Если (Radix == 10 && MinDigits == 1 && MaxDigits == -1)
825   Если (std::is_same_v<T, short>)
826     Операция — os << "short_"
827     Вызывает detail::print_expected(context, os, parser.expected_)
828     Завершает вызов без значения
829   Иначе
829     Если (std::is_same_v<T, int>)
830       Операция — os << "int_"
831       Вызывает detail::print_expected(context, os, parser.expected_)
832       Завершает вызов без значения
833     Иначе
833       Если (std::is_same_v<T, long>)
834         Операция — os << "long_"
835         Вызывает detail::print_expected(context, os, parser.expected_)
836         Завершает вызов без значения
837       Иначе
837         Если (std::is_same_v<T, long long>)
838           Операция — os << "long_long"
839           Вызывает detail::print_expected(context, os, parser.expected_)
840           Завершает вызов без значения
843 Операция — os << "int<" << detail::type_name<T>() << ", " << Radix << ", " << MinDigits << ", " << MaxDigits << ">"
845 Вызывает detail::print_expected(context, os, parser.expected_)
```

<a id="sym-1716836"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 849 · function

```
void boost::parser::detail::print_parser(Context const & context,int_parser<short> const & parser,std::ostream & os,int components)
```

AST · строки 849–856

```
855 Операция — os << "short_"
```

<a id="sym-1716837"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 859 · function

```
void boost::parser::detail::print_parser(Context const & context,int_parser<long> const & parser,std::ostream & os,int components)
```

AST · строки 859–866

```
865 Операция — os << "long_"
```

<a id="sym-1716838"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 869 · function

```
void boost::parser::detail::print_parser(Context const & context,int_parser<long long> const & parser,std::ostream & os,int components)
```

AST · строки 869–876

```
875 Операция — os << "long_long"
```

<a id="sym-1716839"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 879 · function

```
void boost::parser::detail::print_parser(Context const & context,float_parser<T> const & parser,std::ostream & os,int components)
```

AST · строки 879–886

```
885 Операция — os << "float<" << detail::type_name<T>() << ">"
```

<a id="sym-1716840"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 889 · function

```
void boost::parser::detail::print_parser(Context const & context,float_parser<float> const & parser,std::ostream & os,int components)
```

AST · строки 889–896

```
895 Операция — os << "float_"
```

<a id="sym-1716841"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 899 · function

```
void boost::parser::detail::print_parser(Context const & context,float_parser<double> const & parser,std::ostream & os,int components)
```

AST · строки 899–906

```
905 Операция — os << "double_"
```

<a id="sym-1716842"></a>

## boost::parser::detail::print_switch_matchers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 913 · function

```
void boost::parser::detail::print_switch_matchers(Context const & context,seq_parser<ParserTuple,BacktrackingTuple,CombiningGroups> const & parser,std::ostream & os,int components)
```

AST · строки 913–930

```
920 Объявляет — using namespace literals;
921 Операция — os << "("
922 Вызывает detail::print( os, detail::resolve( context, parser::get(parser.parsers_, 0_c).pred_.value_))
926 Операция — os << ", "
927 Вызывает detail::print_parser( context, parser::get(parser.parsers_, 1_c), os, components)
929 Операция — os << ")"
```

<a id="sym-1716843"></a>

## boost::parser::detail::print_switch_matchers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 933 · function

```
void boost::parser::detail::print_switch_matchers(Context const & context,or_parser<ParserTuple> const & parser,std::ostream & os,int components)
```

AST · строки 933–952

```
939 Объявляет — using namespace literals;
941 Объявляет — bool printed_ellipsis = false;
942 Вызывает hl::for_each(parser.parsers_, [&](auto const & parser) { if (components == parser_component_limit) { if (!printed_ellipsis) os << "..."; printed_ellipsis = true; return; } detail::print_switch_matchers(context, parser, os, components); ++components; })
```

<a id="sym-1716844"></a>

## boost::parser::detail::print_switch_matchers::__anonf857f4fa0402

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 942 · function

```
boost::parser::detail::print_switch_matchers::__anonf857f4fa0402(auto const & parser)
```

Лямбда AST · строки 942–951

```
942 Захват лямбды — [&]
943 Если (components == parser_component_limit)
944   Если (!printed_ellipsis)
945     Операция — os << "..."
946   Записывает в printed_ellipsis значение true
947   Завершает вызов без значения
949 Вызывает detail::print_switch_matchers(context, parser, os, components)
950 Операция — ++components
```

<a id="sym-1716845"></a>

## boost::parser::detail::print_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/printing_impl.hpp, строка 955 · function

```
void boost::parser::detail::print_parser(Context const & context,switch_parser<SwitchValue,OrParser> const & parser,std::ostream & os,int components)
```

AST · строки 955–966

```
961 Операция — os << "switch_("
962 Вызывает detail::print(os, detail::resolve(context, parser.switch_value_))
963 Операция — os << ")"
964 Вызывает detail::print_switch_matchers( context, parser.or_parser_, os, components)
```

<a id="sym-1716846"></a>

## boost::parser::detail::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 60 · function

```
boost::parser::detail::stl_interfaces::detail::operator |(T && t,U && u)
```

AST · строки 60–63

```
62 Возвращает view_pipeline<T, U>{(T &&) t, (U &&) u}
```

<a id="sym-1716847"></a>

## boost::parser::detail::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 70 · function

```
decltype(((Derived &&)d)((R &&)r)) boost::parser::detail::stl_interfaces::detail::operator |(R && r,Derived & d)
```

AST · строки 70–74

```
73 Возвращает ((Derived &&) d)((R &&) r)
```

<a id="sym-1716848"></a>

## boost::parser::detail::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 77 · function

```
decltype(((Derived &&)d)((R &&)r)) boost::parser::detail::stl_interfaces::detail::operator |(R && r,Derived const & d)
```

AST · строки 77–81

```
80 Возвращает ((Derived &&) d)((R &&) r)
```

<a id="sym-1716849"></a>

## boost::parser::detail::stl_interfaces::detail::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 84 · function

```
decltype(((Derived &&)d)((R &&)r)) boost::parser::detail::stl_interfaces::detail::operator |(R && r,Derived && d)
```

AST · строки 84–88

```
87 Возвращает ((Derived &&) d)((R &&) r)
```

<a id="sym-1716850"></a>

## boost::parser::detail::stl_interfaces::detail::view_pipeline::view_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 98 · prototype

```
boost::parser::detail::stl_interfaces::detail::view_pipeline::view_pipeline()
```

Явное объявление · строки 98–98

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716851"></a>

## boost::parser::detail::stl_interfaces::detail::view_pipeline::view_pipeline

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 100 · function

```
boost::parser::detail::stl_interfaces::detail::view_pipeline::view_pipeline(T && t,U && u)
```

AST · строки 100–102

```
100 Инициализирует — : left_(std::move(t)), right_(std::move(u))
102 Пустое тело функции.
```

<a id="sym-1716852"></a>

## boost::parser::detail::stl_interfaces::detail::view_pipeline::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 108 · function

```
boost::parser::detail::stl_interfaces::detail::view_pipeline::operator ()(R && r)
```

AST · строки 108–116

```
115 Возвращает right_(left_((R &&) r))
```

<a id="sym-1716853"></a>

## boost::parser::detail::stl_interfaces::detail::view_pipeline::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 122 · function

```
boost::parser::detail::stl_interfaces::detail::view_pipeline::operator ()(R && r) const
```

AST · строки 122–130

```
129 Возвращает right_(left_((R &&) r))
```

<a id="sym-1716854"></a>

## boost::parser::detail::stl_interfaces::detail::view_pipeline::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/pipeable_view.hpp, строка 136 · function

```
requires std::invocable<T,R> && std::invocable<U,std::invoke_result_t<T,R>> decltype(auto) boost::parser::detail::stl_interfaces::detail::view_pipeline::operator ()(R && r)
```

AST · строки 136–144

```
143 Возвращает std::move(right_)(std::move(left_)((R &&) r))
```

<a id="sym-1716855"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure_impl::view_closure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 29 · prototype

```
boost::parser::detail::stl_interfaces::detail::view_closure_impl::view_closure_impl()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716856"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure_impl::view_closure_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 30 · function

```
boost::parser::detail::stl_interfaces::detail::view_closure_impl::view_closure_impl(Func,T &&...x)
```

AST файла · строки 30–32

```
30 Инициализирует — : box<I, T>{std::move(x)}...
32 Пустое тело функции.
```

<a id="sym-1716857"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 39 · function

```
boost::parser::detail::stl_interfaces::detail::view_closure_impl::operator ()(R && r)
```

AST · строки 39–47

```
46 Возвращает Func{}((R &&) r, static_cast<box<I, T> &>(*this).value_...)
```

<a id="sym-1716858"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 54 · function

```
boost::parser::detail::stl_interfaces::detail::view_closure_impl::operator ()(R && r) const
```

AST · строки 54–63

```
61 Возвращает Func{}( (R &&) r, static_cast<box<I, T> const &>(*this).value_...)
```

<a id="sym-1716859"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 70 · function

```
boost::parser::detail::stl_interfaces::detail::view_closure_impl::operator ()(R && r)
```

AST · строки 70–78

```
77 Возвращает Func{}((R &&) r, static_cast<box<I, T> &&>(*this).value_...)
```

<a id="sym-1716860"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure::view_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 93 · prototype

```
boost::parser::detail::stl_interfaces::detail::view_closure::view_closure()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716861"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure::view_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 95 · function

```
boost::parser::detail::stl_interfaces::detail::view_closure::view_closure(Func func,T &&...x)
```

AST · строки 95–97

```
95 Инициализирует — : base_type{func, std::move(x)...}
97 Пустое тело функции.
```

<a id="sym-1716862"></a>

## boost::parser::detail::stl_interfaces::detail::view_closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/detail/view_closure.hpp, строка 102 · prototype

```
boost::parser::detail::stl_interfaces::detail::view_closure(Func,T...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716863"></a>

## boost::parser::detail::stl_interfaces::access::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 27 · function

```
auto boost::parser::detail::stl_interfaces::access::base(D & d)
```

Возвращает результат d.base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–31

```
30 Возвращает d.base_reference()
```

<a id="sym-1716864"></a>

## boost::parser::detail::stl_interfaces::access::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 33 · function

```
auto boost::parser::detail::stl_interfaces::access::base(D const & d)
```

Возвращает результат d.base_reference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–37

```
36 Возвращает d.base_reference()
```

<a id="sym-1716865"></a>

## boost::parser::detail::stl_interfaces::proxy_arrow_result::proxy_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 54 · function

```
boost::parser::detail::stl_interfaces::proxy_arrow_result::proxy_arrow_result(T const & value)
```

AST · строки 54–57

```
55 Инициализирует — : value_(value)
57 Пустое тело функции.
```

<a id="sym-1716866"></a>

## boost::parser::detail::stl_interfaces::proxy_arrow_result::proxy_arrow_result

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 58 · function

```
boost::parser::detail::stl_interfaces::proxy_arrow_result::proxy_arrow_result(T && value)
```

AST · строки 58–61

```
59 Инициализирует — : value_(std::move(value))
61 Пустое тело функции.
```

<a id="sym-1716867"></a>

## boost::parser::detail::stl_interfaces::proxy_arrow_result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 63 · function

```
T const * boost::parser::detail::stl_interfaces::proxy_arrow_result::operator ->() const
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 63–63

```
63 Возвращает &value_
```

<a id="sym-1716868"></a>

## boost::parser::detail::stl_interfaces::proxy_arrow_result::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 64 · function

```
T * boost::parser::detail::stl_interfaces::proxy_arrow_result::operator ->()
```

Применяет унарный оператор & к value_ и возвращает результат.

AST · строки 64–64

```
64 Возвращает &value_
```

<a id="sym-1716869"></a>

## boost::parser::detail::stl_interfaces::detail::make_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 72 · function

```
decltype(std::addressof (value)) boost::parser::detail::stl_interfaces::detail::make_pointer(T && value,std::enable_if_t<std::is_pointer<Pointer>::value && std::is_reference<Reference>::value,int>=0)
```

Возвращает результат std::addressof с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–80

```
79 Возвращает std::addressof(value)
```

<a id="sym-1716870"></a>

## boost::parser::detail::stl_interfaces::detail::make_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 83 · function

```
auto boost::parser::detail::stl_interfaces::detail::make_pointer(T && value,std::enable_if_t<!std::is_pointer<Pointer>::value &&!std::is_same<Pointer,void>::value && std::is_reference<Reference>::value,int>=0)
```

AST · строки 83–92

```
91 Возвращает Pointer(std::forward<T>(value))
```

<a id="sym-1716871"></a>

## boost::parser::detail::stl_interfaces::detail::common_eq::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 143 · function

```
auto boost::parser::detail::stl_interfaces::detail::common_eq::call(T lhs,U rhs)
```

AST · строки 143–147

```
145 Возвращает static_cast<common_t<T, U>>(lhs).derived() == static_cast<common_t<T, U>>(rhs).derived()
```

<a id="sym-1716872"></a>

## boost::parser::detail::stl_interfaces::detail::common_eq::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 152 · function

```
auto boost::parser::detail::stl_interfaces::detail::common_eq::call(T lhs,U rhs)
```

AST · строки 152–155

```
154 Возвращает access::base(lhs) == access::base(rhs)
```

<a id="sym-1716873"></a>

## boost::parser::detail::stl_interfaces::detail::common_diff

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/iterator_interface.hpp, строка 159 · function

```
auto boost::parser::detail::stl_interfaces::detail::common_diff(T lhs,U rhs)
```

AST · строки 159–168

```
166 Возвращает static_cast<common_t<T, U>>(lhs) - static_cast<common_t<T, U>>(rhs)
```

<a id="sym-1716874"></a>

## boost::parser::detail::stl_interfaces::detail::array_to_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 72 · function

```
auto boost::parser::detail::stl_interfaces::detail::array_to_range(CharT (& arr)[N])
```

AST · строки 72–79

```
74 Объявляет — auto const first = std::begin(arr);
75 Объявляет — auto last = std::end(arr);
76 Если (N && !arr[N - 1])
77   Операция — --last
78 Возвращает BOOST_PARSER_SUBRANGE(first, last)
```

<a id="sym-1716875"></a>

## boost::parser::detail::stl_interfaces::detail::array_to_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 81 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::array_to_range(T && x)
```

AST · строки 81–84

```
83 Возвращает (T &&)x
```

<a id="sym-1716876"></a>

## boost::parser::detail::stl_interfaces::detail::bind_back_t::bind_back_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 96 · function

```
boost::parser::detail::stl_interfaces::detail::bind_back_t::bind_back_t(int,F && f,Args &&...args)
```

AST · строки 96–101

```
96 Инициализирует — : f_((F &&) f), bound_args_((Args &&) args...)
100 Операция — static_assert(sizeof...(Args) == sizeof...(CapturedArgs), "");
```

<a id="sym-1716877"></a>

## boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 104 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args)
```

AST · строки 104–107

```
106 Возвращает call_impl(*this, indices(), (Args &&) args...)
```

<a id="sym-1716878"></a>

## boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 110 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args) const
```

AST · строки 110–113

```
112 Возвращает call_impl(*this, indices(), (Args &&) args...)
```

<a id="sym-1716879"></a>

## boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 116 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args)
```

AST · строки 116–120

```
118 Возвращает call_impl( std::move(*this), indices(), (Args &&) args...)
```

<a id="sym-1716880"></a>

## boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 123 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::bind_back_t::operator ()(Args &&...args) const
```

AST · строки 123–127

```
125 Возвращает call_impl( std::move(*this), indices(), (Args &&) args...)
```

<a id="sym-1716881"></a>

## boost::parser::detail::stl_interfaces::detail::bind_back_t::call_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 134 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::bind_back_t::call_impl(T && this_,std::index_sequence<I...>,Args &&...args)
```

AST · строки 134–139

```
136 Возвращает ((T &&) this_) .f_((Args &&) args..., std::get<I>(((T &&) this_).bound_args_)...)
```

<a id="sym-1716882"></a>

## boost::parser::detail::stl_interfaces::bind_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 152 · function

```
auto boost::parser::detail::stl_interfaces::bind_back(Func && f,Args &&...args)
```

AST · строки 152–157

```
154 Возвращает detail::bind_back_result< Func, detail::remove_cvref_t<decltype(detail::array_to_range(std::declval<Args>()))>...>( 0, (Func &&) f, detail::array_to_range((Args &&) args)...)
```

<a id="sym-1716883"></a>

## boost::parser::detail::stl_interfaces::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 229 · function

```
requires std::invocable<D,T> decltype(auto) boost::parser::detail::stl_interfaces::operator |(T && t,D && d)
```

AST · строки 229–232

```
231 Возвращает std::move(d)((T &&) t)
```

<a id="sym-1716884"></a>

## boost::parser::detail::stl_interfaces::operator |

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 244 · function

```
requires std::invocable<D const &,T> decltype(auto) boost::parser::detail::stl_interfaces::operator |(T && t,D const & d)
```

AST · строки 244–247

```
246 Возвращает d((T &&) t)
```

<a id="sym-1716885"></a>

## boost::parser::detail::stl_interfaces::closure::closure

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 262 · function

```
boost::parser::detail::stl_interfaces::closure::closure(F f)
```

AST · строки 262–262

```
262 Инициализирует — : f_(f)
262 Пустое тело функции.
```

<a id="sym-1716886"></a>

## boost::parser::detail::stl_interfaces::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 273 · function

```
requires std::invocable<F const &,T> decltype(auto) boost::parser::detail::stl_interfaces::closure::operator ()(T && t) const
```

AST · строки 273–276

```
275 Возвращает f_((T &&) t)
```

<a id="sym-1716887"></a>

## boost::parser::detail::stl_interfaces::closure::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 286 · function

```
requires std::invocable<F &&,T> decltype(auto) boost::parser::detail::stl_interfaces::closure::operator ()(T && t)
```

AST · строки 286–289

```
288 Возвращает std::move(f_)((T &&) t)
```

<a id="sym-1716888"></a>

## boost::parser::detail::stl_interfaces::detail::adaptor_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 301 · function

```
decltype(auto) boost::parser::detail::stl_interfaces::detail::adaptor_impl::call(F const & f,Args &&...args)
```

AST · строки 301–304

```
303 Возвращает f((Args &&) args...)
```

<a id="sym-1716889"></a>

## boost::parser::detail::stl_interfaces::detail::adaptor_impl::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 310 · function

```
auto boost::parser::detail::stl_interfaces::detail::adaptor_impl::call(F const & f,Args &&...args)
```

AST · строки 310–317

```
312 Операция — using closure_func = std::decay_t<decltype(stl_interfaces::bind_back( f, (Args &&) args...))>;
315 Возвращает closure<closure_func>( stl_interfaces::bind_back(f, (Args &&) args...))
```

<a id="sym-1716890"></a>

## boost::parser::detail::stl_interfaces::adaptor::adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 330 · function

```
boost::parser::detail::stl_interfaces::adaptor::adaptor(F f)
```

AST · строки 330–330

```
330 Инициализирует — : f_(f)
330 Пустое тело функции.
```

<a id="sym-1716891"></a>

## boost::parser::detail::stl_interfaces::adaptor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/stl_interfaces/view_adaptor.hpp, строка 333 · function

```
auto boost::parser::detail::stl_interfaces::adaptor::operator ()(Args &&...args) const
```

AST · строки 333–347

```
335 Ветка препроцессора — #if BOOST_PARSER_DETAIL_STL_INTERFACES_USE_CONCEPTS
336   Если (std::is_invocable_v<F const &, Args...>)
337     Возвращает f_((Args &&)args...)
338   Иначе
339     Возвращает closure(stl_interfaces::bind_back(f_, (Args &&)args...))
341   Ветка препроцессора — #else
342     Возвращает detail::adaptor_impl< F const &, detail::is_invocable_v<F const &, Args...>, Args...>::call(f_, (Args &&)args...)
```

<a id="sym-1716892"></a>

## boost::parser::detail::text::detail::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 24 · function

```
std::ptrdiff_t boost::parser::detail::text::detail::distance(Iter first,Iter last,non_sentinel_tag)
```

Возвращает результат std::distance с аргументами first, last. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает std::distance(first, last)
```

<a id="sym-1716893"></a>

## boost::parser::detail::text::detail::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 30 · function

```
std::ptrdiff_t boost::parser::detail::text::detail::distance(Iter first,Sentinel last,sentinel_tag)
```

AST · строки 30–38

```
32 Объявляет — std::ptrdiff_t retval = 0;
33 Цикл с условием — while (first != last)
34   Операция — ++retval
35   Операция — ++first
37 Возвращает retval
```

<a id="sym-1716894"></a>

## boost::parser::detail::text::distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 44 · function

```
std::ptrdiff_t boost::parser::detail::text::distance(Iter first,Sentinel last)
```

AST с фрагментами · строки 44–53

```
46 Возвращает detail::distance( first, last, typename std::conditional< std::is_same<Iter, Sentinel>::value, detail::non_sentinel_tag, detail::sentinel_tag>::type())
```

<a id="sym-1716895"></a>

## boost::parser::detail::text::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 58 · function

```
BidiIter boost::parser::detail::text::find(BidiIter first,Sentinel last,T const & x)
```

AST · строки 58–66

```
60 Цикл с условием — while (first != last)
61   Если (*first == x)
62     Возвращает first
63   Операция — ++first
65 Возвращает first
```

<a id="sym-1716896"></a>

## boost::parser::detail::text::find_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 71 · function

```
BidiIter boost::parser::detail::text::find_not(BidiIter first,Sentinel last,T const & x)
```

AST · строки 71–79

```
73 Цикл с условием — while (first != last)
74   Если (*first != x)
75     Возвращает first
76   Операция — ++first
78 Возвращает first
```

<a id="sym-1716897"></a>

## boost::parser::detail::text::find_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 84 · function

```
BidiIter boost::parser::detail::text::find_if(BidiIter first,Sentinel last,Pred p)
```

AST · строки 84–92

```
86 Цикл с условием — while (first != last)
87   Если (p(*first))
88     Возвращает first
89   Операция — ++first
91 Возвращает first
```

<a id="sym-1716898"></a>

## boost::parser::detail::text::find_if_not

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 97 · function

```
BidiIter boost::parser::detail::text::find_if_not(BidiIter first,Sentinel last,Pred p)
```

AST · строки 97–105

```
99 Цикл с условием — while (first != last)
100   Если (!p(*first))
101     Возвращает first
102   Операция — ++first
104 Возвращает first
```

<a id="sym-1716899"></a>

## boost::parser::detail::text::find_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 110 · function

```
BidiIter boost::parser::detail::text::find_backward(BidiIter first,BidiIter last,T const & x)
```

AST · строки 110–118

```
112 Объявляет — auto it = last;
113 Цикл с условием — while (it != first)
114   Если (*--it == x)
115     Возвращает it
117 Возвращает last
```

<a id="sym-1716900"></a>

## boost::parser::detail::text::find_not_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 123 · function

```
BidiIter boost::parser::detail::text::find_not_backward(BidiIter first,BidiIter last,T const & x)
```

AST · строки 123–131

```
125 Объявляет — auto it = last;
126 Цикл с условием — while (it != first)
127   Если (*--it != x)
128     Возвращает it
130 Возвращает last
```

<a id="sym-1716901"></a>

## boost::parser::detail::text::find_if_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 136 · function

```
BidiIter boost::parser::detail::text::find_if_backward(BidiIter first,BidiIter last,Pred p)
```

AST · строки 136–144

```
138 Объявляет — auto it = last;
139 Цикл с условием — while (it != first)
140   Если (p(*--it))
141     Возвращает it
143 Возвращает last
```

<a id="sym-1716902"></a>

## boost::parser::detail::text::find_if_not_backward

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 149 · function

```
BidiIter boost::parser::detail::text::find_if_not_backward(BidiIter first,BidiIter last,Pred p)
```

AST · строки 149–157

```
151 Объявляет — auto it = last;
152 Цикл с условием — while (it != first)
153   Если (!p(*--it))
154     Возвращает it
156 Возвращает last
```

<a id="sym-1716903"></a>

## boost::parser::detail::text::foreach_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 169 · function

```
Func boost::parser::detail::text::foreach_subrange(FwdIter first,Sentinel last,Func f)
```

AST · строки 169–181

```
171 Цикл с условием — while (first != last)
172   Объявляет — auto const & x = *first;
173   Объявляет — auto const next = boost::parser::detail::text::find_not(first, last, x);
174   Если (first != next)
175     Вызывает f(boost::parser::detail::text::foreach_subrange_range<FwdIter, Sentinel>( first, next))
178   Записывает в first значение next
180 Возвращает f
```

<a id="sym-1716904"></a>

## boost::parser::detail::text::foreach_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 188 · function

```
Func boost::parser::detail::text::foreach_subrange(FwdIter first,Sentinel last,Func f,Proj proj)
```

AST · строки 188–204

```
190 Операция — using value_type = typename std::iterator_traits<FwdIter>::value_type;
191 Цикл с условием — while (first != last)
192   Объявляет — auto const & x = proj(*first);
193   Объявляет — auto const next = boost::parser::detail::text::find_if_not( first, last, [&x, proj](const value_type & element) { return proj(element) == x; });
197   Если (first != next)
198     Вызывает f(boost::parser::detail::text::foreach_subrange_range<FwdIter, Sentinel>( first, next))
201   Записывает в first значение next
203 Возвращает f
```

<a id="sym-1716905"></a>

## boost::parser::detail::text::foreach_subrange::__anond323fe790102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 194 · function

```
boost::parser::detail::text::foreach_subrange::__anond323fe790102(const value_type & element)
```

Лямбда AST · строки 194–196

```
194 Захват лямбды — [&x, proj]
195 Возвращает proj(element) == x
```

<a id="sym-1716906"></a>

## boost::parser::detail::text::foreach_subrange_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 210 · function

```
Func boost::parser::detail::text::foreach_subrange_of(FwdIter first,Sentinel last,T const & x,Func f)
```

AST · строки 210–222

```
212 Цикл с условием — while (first != last)
213   Записывает в first значение boost::parser::detail::text::find(first, last, x)
214   Объявляет — auto const next = boost::parser::detail::text::find_not(first, last, x);
215   Если (first != next)
216     Вызывает f(boost::parser::detail::text::foreach_subrange_range<FwdIter, Sentinel>( first, next))
219   Записывает в first значение next
221 Возвращает f
```

<a id="sym-1716907"></a>

## boost::parser::detail::text::foreach_subrange_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 228 · function

```
Func boost::parser::detail::text::foreach_subrange_if(FwdIter first,Sentinel last,Pred p,Func f)
```

AST · строки 228–240

```
230 Цикл с условием — while (first != last)
231   Записывает в first значение boost::parser::detail::text::find_if(first, last, p)
232   Объявляет — auto const next = boost::parser::detail::text::find_if_not(first, last, p);
233   Если (first != next)
234     Вызывает f(boost::parser::detail::text::foreach_subrange_range<FwdIter, Sentinel>( first, next))
237   Записывает в first значение next
239 Возвращает f
```

<a id="sym-1716908"></a>

## boost::parser::detail::text::all_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 244 · function

```
bool boost::parser::detail::text::all_of(Iter first,Sentinel last,Pred p)
```

AST · строки 244–251

```
246 Цикл — for (; first != last; ++first)
247   Если (!p(*first))
248     Возвращает false
250 Возвращает true
```

<a id="sym-1716909"></a>

## boost::parser::detail::text::equal

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 259 · function

```
bool boost::parser::detail::text::equal(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2)
```

AST · строки 259–266

```
261 Цикл — for (; first1 != last1 && first2 != last2; ++first1, ++first2)
262   Если (*first1 != *first2)
263     Возвращает false
265 Возвращает first1 == last1 && first2 == last2
```

<a id="sym-1716910"></a>

## boost::parser::detail::text::mismatch

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 275 · function

```
std::pair<Iter1,Iter2> boost::parser::detail::text::mismatch(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2)
```

AST · строки 275–282

```
277 Цикл — for (; first1 != last1 && first2 != last2; ++first1, ++first2)
278   Если (*first1 != *first2)
279     Выходит из ближайшего цикла или switch — break;
281 Возвращает {first1, first2}
```

<a id="sym-1716911"></a>

## boost::parser::detail::text::lexicographical_compare_three_way

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 292 · function

```
int boost::parser::detail::text::lexicographical_compare_three_way(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2)
```

AST · строки 292–308

```
295 Объявляет — auto const iters = boost::parser::detail::text::mismatch(first1, last1, first2, last2);
296 Если (iters.first == last1)
297   Если (iters.second == last2)
298     Возвращает 0
299   Иначе
300     Возвращает -1
301 Иначе
301   Если (iters.second == last2)
302     Возвращает 1
303   Иначе
303     Если (*iters.first < *iters.second)
304       Возвращает -1
305     Иначе
306       Возвращает 1
```

<a id="sym-1716912"></a>

## boost::parser::detail::text::search

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 321 · function

```
search_result<Iter1> boost::parser::detail::text::search(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2)
```

AST · строки 321–356

```
323 Если (first1 == last1 || first2 == last2)
324   Возвращает {first1, first1}
326 Если (detail::next(first2) == last2)
327   Объявляет — auto const it = parser::detail::text::find(first1, last1, *first2);
328   Если (it == last1)
329     Возвращает {it, it}
330   Возвращает {it, detail::next(it)}
333 Объявляет — auto it = first1;
334 Цикл — for (;;)
335   Записывает в first1 значение parser::detail::text::find(first1, last1, *first2)
337   Если (first1 == last1)
338     Возвращает {first1, first1}
340   Объявляет — auto it2 = detail::next(first2);
341   Записывает в it значение first1
342   Если (++it == last1)
343     Возвращает {it, it}
345   Цикл с условием — while (*it == *it2)
346     Если (++it2 == last2)
347       Возвращает {first1, ++it}
348     Если (++it == last1)
349       Возвращает {it, it}
352   Операция — ++first1
355 Возвращает {first1, first1}
```

<a id="sym-1716913"></a>

## boost::parser::detail::text::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/algorithm.hpp, строка 365 · function

```
Iter1 boost::parser::detail::text::find_first_of(Iter1 first1,Sentinel1 last1,Iter2 first2,Sentinel2 last2,Pred pred)
```

AST · строки 365–375

```
368 Цикл — for (; first1 != last1; ++first1)
369   Цикл — for (auto it = first2; it != last2; ++it)
370     Если (pred(*first1, *it))
371       Возвращает first1
374 Возвращает first1
```

<a id="sym-1716914"></a>

## boost::parser::detail::text::detail::prev

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 27 · function

```
auto boost::parser::detail::text::detail::prev(I it)
```

AST · строки 27–34

```
29 Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
30   Возвращает std::ranges::prev(it)
31   Ветка препроцессора — #else
32     Возвращает std::prev(it)
```

<a id="sym-1716915"></a>

## boost::parser::detail::text::detail::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 36 · function

```
auto boost::parser::detail::text::detail::next(I it)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
39   Возвращает std::ranges::next(it)
40   Ветка препроцессора — #else
41     Возвращает std::next(it)
```

<a id="sym-1716916"></a>

## boost::parser::detail::text::detail::hash_combine_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 811 · function

```
std::size_t boost::parser::detail::text::detail::hash_combine_(std::size_t seed,std::size_t value)
```

AST · строки 811–814

```
813 Возвращает seed ^= value + 0x9e3779b9 + (seed << 6) + (seed >> 2)
```

<a id="sym-1716917"></a>

## boost::parser::detail::text::detail::hash_4_more_chars::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 820 · function

```
std::size_t boost::parser::detail::text::detail::hash_4_more_chars::call(std::size_t curr,Iter it)
```

AST · строки 820–823

```
822 Возвращает curr
```

<a id="sym-1716918"></a>

## boost::parser::detail::text::detail::hash_4_more_chars::call

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 830 · function

```
std::size_t boost::parser::detail::text::detail::hash_4_more_chars::call(std::size_t curr,Iter it)
```

AST · строки 830–836

```
832 Обновляет curr операцией <<= с 32
833 Обновляет curr операцией += с (*(it + 4) << 24) + (*(it + 5) << 16) + (*(it + 2) << 6) + (*(it + 7) << 0)
835 Возвращает curr
```

<a id="sym-1716919"></a>

## boost::parser::detail::text::detail::hash_char_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 840 · function

```
std::size_t boost::parser::detail::text::detail::hash_char_range(CharRange const & r)
```

AST · строки 840–863

```
842 Объявляет — auto first = r.begin();
843 Объявляет — auto last = r.end();
844 Объявляет — auto const size = last - first;
845 Объявляет — auto const remainder = size % sizeof(std::size_t);
846 Обновляет last операцией -= с remainder
848 Объявляет — std::size_t retval = size;
849 Цикл — for (; first != last; first += sizeof(std::size_t))
850   Объявляет — std::size_t curr = (*(first + 0) << 24) + (*(first + 1) << 16) + (*(first + 2) << 8) + (*(first + 3) << 0);
852   Записывает в curr значение hash_4_more_chars<sizeof(std::size_t)>::call(curr, first)
853   Записывает в retval значение detail::hash_combine_(retval, curr)
856 Записывает в first значение last
857 Обновляет last операцией += с remainder
858 Цикл — for (; first != last; ++first)
859   Записывает в retval значение detail::hash_combine_(retval, *first)
862 Возвращает retval
```

<a id="sym-1716920"></a>

## boost::parser::detail::text::detail::hash_grapheme_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 866 · function

```
std::size_t boost::parser::detail::text::detail::hash_grapheme_range(GraphemeRange const & r)
```

AST · строки 866–878

```
868 Объявляет — std::size_t cps = 0;
869 Объявляет — std::size_t retval = std::accumulate( r.begin().base(), r.end().base(), std::size_t(0), [&cps](std::size_t seed, std::size_t value) { ++cps; return detail::hash_combine_(seed, value); });
877 Возвращает detail::hash_combine_(retval, cps)
```

<a id="sym-1716921"></a>

## boost::parser::detail::text::detail::hash_grapheme_range::__anon6bcba51b0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/algorithm.hpp, строка 873 · function

```
boost::parser::detail::text::detail::hash_grapheme_range::__anon6bcba51b0102(std::size_t seed, std::size_t value)
```

Лямбда AST · строки 873–876

```
873 Захват лямбды — [&cps]
874 Операция — ++cps
875 Возвращает detail::hash_combine_(seed, value)
```

<a id="sym-1716922"></a>

## boost::parser::detail::text::detail::ref_view::rvalue_poison

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 61 · prototype

```
void boost::parser::detail::text::detail::ref_view::rvalue_poison(R &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716923"></a>

## boost::parser::detail::text::detail::ref_view::rvalue_poison

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 62 · prototype

```
void boost::parser::detail::text::detail::ref_view::rvalue_poison(R &&)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1716924"></a>

## boost::parser::detail::text::detail::ref_view::ref_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 72 · function

```
boost::parser::detail::text::detail::ref_view::ref_view(T && t)
```

AST · строки 72–74

```
72 Инициализирует — : r_(std::addressof(static_cast<R &>((T &&) t)))
74 Пустое тело функции.
```

<a id="sym-1716925"></a>

## boost::parser::detail::text::detail::ref_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 75 · function

```
R & boost::parser::detail::text::detail::ref_view::base() const
```

Границы Ctags · строки 75–75

```
75 Возвращает *r_
```

<a id="sym-1716926"></a>

## boost::parser::detail::text::detail::ref_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 76 · function

```
iterator_<R> boost::parser::detail::text::detail::ref_view::begin() const
```

Возвращает результат text::detail::begin с аргументами *r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает text::detail::begin(*r_)
```

<a id="sym-1716927"></a>

## boost::parser::detail::text::detail::ref_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 80 · function

```
sentinel_<R> boost::parser::detail::text::detail::ref_view::end() const
```

Возвращает результат text::detail::end с аргументами *r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает text::detail::end(*r_)
```

<a id="sym-1716928"></a>

## boost::parser::detail::text::detail::ref_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 87 · prototype

```
boost::parser::detail::text::detail::ref_view(R &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716929"></a>

## boost::parser::detail::text::detail::owning_view::owning_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 92 · prototype

```
boost::parser::detail::text::detail::owning_view::owning_view()
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716930"></a>

## boost::parser::detail::text::detail::owning_view::owning_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 93 · function

```
boost::parser::detail::text::detail::owning_view::owning_view(R && t)
```

AST · строки 93–93

```
93 Инициализирует — : r_(std::move(t))
93 Пустое тело функции.
```

<a id="sym-1716931"></a>

## boost::parser::detail::text::detail::owning_view::owning_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 95 · prototype

```
boost::parser::detail::text::detail::owning_view::owning_view(owning_view &&)
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1716932"></a>

## boost::parser::detail::text::detail::owning_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 96 · prototype

```
owning_view & boost::parser::detail::text::detail::owning_view::operator =(owning_view &&)
```

Явное объявление · строки 96–96

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1716933"></a>

## boost::parser::detail::text::detail::owning_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 98 · function

```
R & boost::parser::detail::text::detail::owning_view::base()
```

Границы Ctags · строки 98–98

```
98 Возвращает r_
```

<a id="sym-1716934"></a>

## boost::parser::detail::text::detail::owning_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 99 · function

```
const R & boost::parser::detail::text::detail::owning_view::base() const
```

Границы Ctags · строки 99–99

```
99 Возвращает r_
```

<a id="sym-1716935"></a>

## boost::parser::detail::text::detail::owning_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 100 · function

```
R && boost::parser::detail::text::detail::owning_view::base()
```

Возвращает результат std::move с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 100–100

```
100 Возвращает std::move(r_)
```

<a id="sym-1716936"></a>

## boost::parser::detail::text::detail::owning_view::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 101 · function

```
const R && boost::parser::detail::text::detail::owning_view::base() const
```

Возвращает результат std::move с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 101–101

```
101 Возвращает std::move(r_)
```

<a id="sym-1716937"></a>

## boost::parser::detail::text::detail::owning_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 103 · function

```
iterator_<R> boost::parser::detail::text::detail::owning_view::begin()
```

Возвращает результат text::detail::begin с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает text::detail::begin(r_)
```

<a id="sym-1716938"></a>

## boost::parser::detail::text::detail::owning_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 104 · function

```
sentinel_<R> boost::parser::detail::text::detail::owning_view::end()
```

Возвращает результат text::detail::end с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–104

```
104 Возвращает text::detail::end(r_)
```

<a id="sym-1716939"></a>

## boost::parser::detail::text::detail::owning_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 106 · function

```
auto boost::parser::detail::text::detail::owning_view::begin() const
```

Возвращает результат text::detail::begin с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает text::detail::begin(r_)
```

<a id="sym-1716940"></a>

## boost::parser::detail::text::detail::owning_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 107 · function

```
auto boost::parser::detail::text::detail::owning_view::end() const
```

Возвращает результат text::detail::end с аргументами r_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает text::detail::end(r_)
```

<a id="sym-1716941"></a>

## boost::parser::detail::text::detail::all_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/all_t.hpp, строка 121 · function

```
auto boost::parser::detail::text::detail::all_impl::operator ()(R && r) const
```

AST · строки 121–130

```
123 Операция — using T = remove_cv_ref_t<R>;
124 Если (view<T>)
125   Возвращает (R &&) r
126 Иначе
126   Если (can_ref_view<R>)
127     Возвращает ref_view(r)
128   Иначе
129     Возвращает owning_view<T>(std::move(r))
```

<a id="sym-1716942"></a>

## boost::parser::detail::text::detail::decay_copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 17 · prototype

```
T boost::parser::detail::text::detail::decay_copy(T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1716943"></a>

## boost::parser::detail::text::detail::begin_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 29 · prototype

```
void boost::parser::detail::text::detail::begin_impl::begin(T &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1716944"></a>

## boost::parser::detail::text::detail::begin_impl::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 31 · prototype

```
void boost::parser::detail::text::detail::begin_impl::begin(std::initializer_list<T>)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1716945"></a>

## boost::parser::detail::text::detail::begin_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 55 · function

```
R * boost::parser::detail::text::detail::begin_impl::impl::operator ()(R (& array)[N]) const
```

AST · строки 55–58

```
57 Возвращает array
```

<a id="sym-1716946"></a>

## boost::parser::detail::text::detail::begin_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 63 · function

```
std::enable_if_t<has_member_begin_v<R>,member_return_t<R>> boost::parser::detail::text::detail::begin_impl::impl::operator ()(R && r) const
```

Возвращает результат r.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает r.begin()
```

<a id="sym-1716947"></a>

## boost::parser::detail::text::detail::begin_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 72 · function

```
std::enable_if_t<!has_member_begin_v<R> && has_adl_begin_v<R>,adl_return_t<R>> boost::parser::detail::text::detail::begin_impl::impl::operator ()(R && r) const
```

Возвращает результат begin с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает begin(r)
```

<a id="sym-1716948"></a>

## boost::parser::detail::text::detail::end_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 92 · prototype

```
void boost::parser::detail::text::detail::end_impl::end(T &&)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1716949"></a>

## boost::parser::detail::text::detail::end_impl::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 94 · prototype

```
void boost::parser::detail::text::detail::end_impl::end(std::initializer_list<T>)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1716950"></a>

## boost::parser::detail::text::detail::end_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 118 · function

```
R * boost::parser::detail::text::detail::end_impl::impl::operator ()(R (& array)[N]) const
```

AST · строки 118–121

```
120 Возвращает array + N
```

<a id="sym-1716951"></a>

## boost::parser::detail::text::detail::end_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 125 · function

```
std::enable_if_t<has_member_end_v<R>,member_return_t<R>> boost::parser::detail::text::detail::end_impl::impl::operator ()(R && r) const
```

Возвращает результат r.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает r.end()
```

<a id="sym-1716952"></a>

## boost::parser::detail::text::detail::end_impl::impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/detail/begin_end.hpp, строка 134 · function

```
std::enable_if_t<!has_member_end_v<R> && has_adl_end_v<R>,adl_return_t<R>> boost::parser::detail::text::detail::end_impl::impl::operator ()(R && r) const
```

Возвращает результат end с аргументами r. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает end(r)
```

<a id="sym-1716953"></a>

## boost::parser::detail::text::detail::read_into_utf8_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 29 · function

```
OutIter boost::parser::detail::text::detail::read_into_utf8_iter(uint32_t cp,OutIter out)
```

AST · строки 29–57

```
31 Если (cp < 0x80)
32   Записывает в *out значение static_cast<char>(cp)
33   Операция — ++out
34 Иначе
34   Если (cp < 0x800)
35     Записывает в *out значение static_cast<char>(0xC0 + (cp >> 6))
36     Операция — ++out
37     Записывает в *out значение static_cast<char>(0x80 + (cp & 0x3f))
38     Операция — ++out
39   Иначе
39     Если (cp < 0x10000)
40       Записывает в *out значение static_cast<char>(0xe0 + (cp >> 12))
41       Операция — ++out
42       Записывает в *out значение static_cast<char>(0x80 + ((cp >> 6) & 0x3f))
43       Операция — ++out
44       Записывает в *out значение static_cast<char>(0x80 + (cp & 0x3f))
45       Операция — ++out
46     Иначе
47       Записывает в *out значение static_cast<char>(0xf0 + (cp >> 18))
48       Операция — ++out
49       Записывает в *out значение static_cast<char>(0x80 + ((cp >> 12) & 0x3f))
50       Операция — ++out
51       Записывает в *out значение static_cast<char>(0x80 + ((cp >> 6) & 0x3f))
52       Операция — ++out
53       Записывает в *out значение static_cast<char>(0x80 + (cp & 0x3f))
54       Операция — ++out
56 Возвращает out
```

<a id="sym-1716954"></a>

## boost::parser::detail::text::detail::read_into_utf16_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 60 · function

```
OutIter boost::parser::detail::text::detail::read_into_utf16_iter(uint32_t cp,OutIter out)
```

AST · строки 60–75

```
62 Объявляет — uint16_t const high_surrogate_base = 0xd7c0;
63 Объявляет — uint16_t const low_surrogate_base = 0xdc00;
65 Если (cp < 0x10000)
66   Записывает в *out значение static_cast<uint16_t>(cp)
67   Операция — ++out
68 Иначе
69   Записывает в *out значение static_cast<uint16_t>(cp >> 10) + high_surrogate_base
70   Операция — ++out
71   Записывает в *out значение static_cast<uint16_t>(cp & 0x3ff) + low_surrogate_base
72   Операция — ++out
74 Возвращает out
```

<a id="sym-1716955"></a>

## boost::parser::detail::text::detail::transcode_utf_8_to_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 82 · function

```
transcode_result<InputIter,OutIter> boost::parser::detail::text::detail::transcode_utf_8_to_16(InputIter first,Sentinel last,std::ptrdiff_t n,OutIter out,std::input_iterator_tag)
```

AST · строки 82–101

```
89 Цикл — for (; first != last && (!UseN || n); --n)
90   Объявляет — unsigned char const c = *first;
91   Если (c < 0x80)
92     Записывает в *out значение *first
93     Операция — ++first
94     Операция — ++out
95   Иначе
96     Объявляет — auto const cp = detail::advance(first, last);
97     Записывает в out значение detail::read_into_utf16_iter(cp, out)
100 Возвращает {first, out}
```

<a id="sym-1716956"></a>

## boost::parser::detail::text::detail::transcode_utf_8_to_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 104 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_utf_8_to_16(Iter first,Iter last,std::ptrdiff_t n,OutIter out,std::random_access_iterator_tag)
```

AST · строки 104–113

```
111 Возвращает transcode_utf_8_to_16<UseN>( first, last, n, out, std::input_iterator_tag{})
```

<a id="sym-1716957"></a>

## boost::parser::detail::text::detail::transcode_utf_8_to_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 120 · function

```
transcode_result<InputIter,OutIter> boost::parser::detail::text::detail::transcode_utf_8_to_32(InputIter first,Sentinel last,std::ptrdiff_t n,OutIter out,std::input_iterator_tag)
```

AST · строки 120–139

```
127 Цикл — for (; first != last && (!UseN || n); --n)
128   Объявляет — unsigned char const c = *first;
129   Если (c < 0x80)
130     Записывает в *out значение *first
131     Операция — ++first
132     Операция — ++out
133   Иначе
134     Записывает в *out значение detail::advance(first, last)
135     Операция — ++out
138 Возвращает {first, out}
```

<a id="sym-1716958"></a>

## boost::parser::detail::text::detail::transcode_utf_8_to_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 142 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_utf_8_to_32(Iter first,Iter last,std::ptrdiff_t n,OutIter out,std::random_access_iterator_tag)
```

AST · строки 142–151

```
149 Возвращает transcode_utf_8_to_32<UseN>( first, last, n, out, std::input_iterator_tag{})
```

<a id="sym-1716959"></a>

## boost::parser::detail::text::detail::transcode_to_8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 158 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_8(tag_t<format::utf8>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 158–170

```
165 Цикл — for (; first != last && (!UseN || n); ++first, ++out)
166   Записывает в *out значение *first
167   Операция — --n
169 Возвращает {first, out}
```

<a id="sym-1716960"></a>

## boost::parser::detail::text::detail::transcode_to_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 173 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_16(tag_t<format::utf8>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST с фрагментами · строки 173–186

```
180 Возвращает detail::transcode_utf_8_to_16<UseN>( first, last, n, out, typename std::iterator_traits<Iter>::iterator_category{})
```

<a id="sym-1716961"></a>

## boost::parser::detail::text::detail::transcode_to_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 189 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_32(tag_t<format::utf8>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST с фрагментами · строки 189–202

```
196 Возвращает detail::transcode_utf_8_to_32<UseN>( first, last, n, out, typename std::iterator_traits<Iter>::iterator_category{})
```

<a id="sym-1716962"></a>

## boost::parser::detail::text::detail::transcode_to_8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 205 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_8(tag_t<format::utf16>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 205–244

```
212 Объявляет — uint32_t const high_surrogate_max = 0xdbff;
213 Объявляет — uint16_t const high_surrogate_base = 0xd7c0;
214 Объявляет — uint16_t const low_surrogate_base = 0xdc00;
216 Цикл — for (; first != last && (!UseN || n); ++first, --n)
217   Объявляет — uint32_t const hi = *first;
218   Если (surrogate(hi))
219     Если (hi <= high_surrogate_max)
220       Операция — ++first
221       Если (first == last)
222         Объявляет — uint32_t const cp = replacement_character;
223         Записывает в out значение detail::read_into_utf8_iter(cp, out)
224         Операция — ++out
225         Возвращает {first, out}
227       Объявляет — uint32_t const lo = *first;
228       Если (low_surrogate(lo))
229         Объявляет — uint32_t const cp = ((hi - high_surrogate_base) << 10) + (lo - low_surrogate_base);
232         Записывает в out значение detail::read_into_utf8_iter(cp, out)
233         Переходит к следующей итерации — continue;
236     Записывает в out значение detail::read_into_utf8_iter( replacement_character, out)
238   Иначе
239     Записывает в out значение detail::read_into_utf8_iter(hi, out)
243 Возвращает {first, out}
```

<a id="sym-1716963"></a>

## boost::parser::detail::text::detail::transcode_to_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 247 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_16(tag_t<format::utf16>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 247–258

```
254 Цикл — for (; first != last && (!UseN || n); ++first, ++out, --n)
255   Записывает в *out значение *first
257 Возвращает {first, out}
```

<a id="sym-1716964"></a>

## boost::parser::detail::text::detail::transcode_to_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 261 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_32(tag_t<format::utf16>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 261–301

```
268 Объявляет — uint32_t const high_surrogate_max = 0xdbff;
269 Объявляет — uint16_t const high_surrogate_base = 0xd7c0;
270 Объявляет — uint16_t const low_surrogate_base = 0xdc00;
272 Цикл — for (; first != last && (!UseN || n); ++first, --n)
273   Объявляет — uint32_t const hi = *first;
274   Если (surrogate(hi))
275     Если (hi <= high_surrogate_max)
276       Операция — ++first
277       Если (first == last)
278         Записывает в *out значение replacement_character
279         Операция — ++out
280         Возвращает {first, out}
282       Объявляет — uint32_t const lo = *first;
283       Если (low_surrogate(lo))
284         Объявляет — uint32_t const cp = ((hi - high_surrogate_base) << 10) + (lo - low_surrogate_base);
287         Записывает в *out значение cp
288         Операция — ++out
289         Переходит к следующей итерации — continue;
292     Записывает в *out значение replacement_character
293     Операция — ++out
294   Иначе
295     Записывает в *out значение hi
296     Операция — ++out
300 Возвращает {first, out}
```

<a id="sym-1716965"></a>

## boost::parser::detail::text::detail::transcode_to_8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 304 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_8(tag_t<format::utf32>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 304–315

```
311 Цикл — for (; first != last && (!UseN || n); ++first, --n)
312   Записывает в out значение detail::read_into_utf8_iter(*first, out)
314 Возвращает {first, out}
```

<a id="sym-1716966"></a>

## boost::parser::detail::text::detail::transcode_to_16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 318 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_16(tag_t<format::utf32>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 318–329

```
325 Цикл — for (; first != last && (!UseN || n); ++first, --n)
326   Записывает в out значение detail::read_into_utf16_iter(*first, out)
328 Возвращает {first, out}
```

<a id="sym-1716967"></a>

## boost::parser::detail::text::detail::transcode_to_32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_algorithm.hpp, строка 332 · function

```
transcode_result<Iter,OutIter> boost::parser::detail::text::detail::transcode_to_32(tag_t<format::utf32>,Iter first,Sentinel last,std::ptrdiff_t n,OutIter out)
```

AST · строки 332–343

```
339 Цикл — for (; first != last && (!UseN || n); ++first, ++out, --n)
340   Записывает в *out значение *first
342 Возвращает {first, out}
```

<a id="sym-1716968"></a>

## boost::parser::detail::text::detail::in

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 36 · function

```
bool boost::parser::detail::text::detail::in(unsigned char lo,unsigned char c,unsigned char hi)
```

AST · строки 36–39

```
38 Возвращает lo <= c && c <= hi
```

<a id="sym-1716969"></a>

## boost::parser::detail::text::detail::read_into_buf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 45 · function

```
OutIter boost::parser::detail::text::detail::read_into_buf(char32_t cp,OutIter buf)
```

AST · строки 45–73

```
47 Если (cp < 0x80)
48   Записывает в *buf значение static_cast<char>(cp)
49   Операция — ++buf
50 Иначе
50   Если (cp < 0x800)
51     Записывает в *buf значение static_cast<char>(0xC0 + (cp >> 6))
52     Операция — ++buf
53     Записывает в *buf значение static_cast<char>(0x80 + (cp & 0x3f))
54     Операция — ++buf
55   Иначе
55     Если (cp < 0x10000)
56       Записывает в *buf значение static_cast<char>(0xe0 + (cp >> 12))
57       Операция — ++buf
58       Записывает в *buf значение static_cast<char>(0x80 + ((cp >> 6) & 0x3f))
59       Операция — ++buf
60       Записывает в *buf значение static_cast<char>(0x80 + (cp & 0x3f))
61       Операция — ++buf
62     Иначе
63       Записывает в *buf значение static_cast<char>(0xf0 + (cp >> 18))
64       Операция — ++buf
65       Записывает в *buf значение static_cast<char>(0x80 + ((cp >> 12) & 0x3f))
66       Операция — ++buf
67       Записывает в *buf значение static_cast<char>(0x80 + ((cp >> 6) & 0x3f))
68       Операция — ++buf
69       Записывает в *buf значение static_cast<char>(0x80 + (cp & 0x3f))
70       Операция — ++buf
72 Возвращает buf
```

<a id="sym-1716970"></a>

## boost::parser::detail::text::detail::write_cp_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 76 · function

```
OutIter boost::parser::detail::text::detail::write_cp_utf8(char32_t cp,OutIter out)
```

Возвращает результат detail::read_into_buf с аргументами cp, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает detail::read_into_buf(cp, out)
```

<a id="sym-1716971"></a>

## boost::parser::detail::text::detail::write_cp_utf16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 82 · function

```
OutIter boost::parser::detail::text::detail::write_cp_utf16(char32_t cp,OutIter out)
```

AST · строки 82–94

```
84 Если (cp < 0x10000)
85   Записывает в *out значение static_cast<char16_t>(cp)
86   Операция — ++out
87 Иначе
88   Записывает в *out значение static_cast<char16_t>(cp >> 10) + high_surrogate_base
89   Операция — ++out
90   Записывает в *out значение static_cast<char16_t>(cp & 0x3ff) + low_surrogate_base
91   Операция — ++out
93 Возвращает out
```

<a id="sym-1716972"></a>

## boost::parser::detail::text::detail::surrogates_to_cp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 96 · function

```
char32_t boost::parser::detail::text::detail::surrogates_to_cp(char16_t hi,char16_t lo)
```

AST · строки 96–100

```
98 Возвращает char32_t((hi - high_surrogate_base) << 10) + (lo - low_surrogate_base)
```

<a id="sym-1716973"></a>

## boost::parser::detail::text::detail::bidirectional_at_most

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 113 · function

```
auto boost::parser::detail::text::detail::bidirectional_at_most()
```

AST · строки 113–134

```
115 Ветка препроцессора — #if BOOST_PARSER_DETAIL_TEXT_USE_CONCEPTS
116   Если (std::bidirectional_iterator<I>)
117     Возвращает std::bidirectional_iterator_tag{}
118   Иначе
118     Если (std::forward_iterator<I>)
119       Возвращает std::forward_iterator_tag{}
120     Иначе
120       Если (std::input_iterator<I>)
121         Возвращает std::input_iterator_tag{}
123   Ветка препроцессора — #else
124     Операция — using category = typename std::iterator_traits<I>::iterator_category;
126     Если (std::is_base_of_v< std::bidirectional_iterator_tag, category>)
129       Возвращает std::bidirectional_iterator_tag{}
130     Иначе
131       Возвращает category{}
```

<a id="sym-1716974"></a>

## boost::parser::detail::text::surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 141 · function

```
bool boost::parser::detail::text::surrogate(char32_t c)
```

AST · строки 141–144

```
143 Возвращает high_surrogate_min <= c && c <= low_surrogate_max
```

<a id="sym-1716975"></a>

## boost::parser::detail::text::high_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 147 · function

```
bool boost::parser::detail::text::high_surrogate(char32_t c)
```

AST · строки 147–150

```
149 Возвращает high_surrogate_min <= c && c <= high_surrogate_max
```

<a id="sym-1716976"></a>

## boost::parser::detail::text::low_surrogate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 153 · function

```
bool boost::parser::detail::text::low_surrogate(char32_t c)
```

AST · строки 153–156

```
155 Возвращает low_surrogate_min <= c && c <= low_surrogate_max
```

<a id="sym-1716977"></a>

## boost::parser::detail::text::reserved_noncharacter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 161 · function

```
bool boost::parser::detail::text::reserved_noncharacter(char32_t c)
```

AST · строки 161–167

```
163 Объявляет — bool const byte01_reserved = (c & 0xffff) >= 0xfffe;
164 Объявляет — bool const byte2_at_most_0x10 = ((c & 0xff0000u) >> 16) <= 0x10;
165 Возвращает (byte01_reserved && byte2_at_most_0x10) || (0xfdd0 <= c && c <= 0xfdef)
```

<a id="sym-1716978"></a>

## boost::parser::detail::text::scalar_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 172 · function

```
bool boost::parser::detail::text::scalar_value(char32_t c)
```

AST · строки 172–175

```
174 Возвращает c <= 0x10ffff && !surrogate(c)
```

<a id="sym-1716979"></a>

## boost::parser::detail::text::unreserved_scalar_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 181 · function

```
bool boost::parser::detail::text::unreserved_scalar_value(char32_t c)
```

AST · строки 181–184

```
183 Возвращает scalar_value(c) && !reserved_noncharacter(c)
```

<a id="sym-1716980"></a>

## boost::parser::detail::text::lead_code_unit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 188 · function

```
bool boost::parser::detail::text::lead_code_unit(char8_type c)
```

AST · строки 188–191

```
190 Возвращает uint8_t((unsigned char)c - 0xc2) <= 0x32
```

<a id="sym-1716981"></a>

## boost::parser::detail::text::continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 194 · function

```
bool boost::parser::detail::text::continuation(char8_type c)
```

AST · строки 194–194

```
194 Возвращает (int8_t)c < -0x40
```

<a id="sym-1716982"></a>

## boost::parser::detail::text::utf8_code_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 200 · function

```
int boost::parser::detail::text::utf8_code_units(char8_type first_unit_)
```

AST · строки 200–207

```
202 Объявляет — auto first_unit = (unsigned int)first_unit_;
203 Возвращает first_unit <= 0x7f ? 1 : boost::parser::detail::text::lead_code_unit(first_unit) ? int(0xe0 <= first_unit) + int(0xf0 <= first_unit) + 2 : -1
```

<a id="sym-1716983"></a>

## boost::parser::detail::text::utf16_code_units

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 213 · function

```
int boost::parser::detail::text::utf16_code_units(char16_t first_unit)
```

AST · строки 213–220

```
215 Если (boost::parser::detail::text::low_surrogate(first_unit))
216   Возвращает -1
217 Если (boost::parser::detail::text::high_surrogate(first_unit))
218   Возвращает 2
219 Возвращает 1
```

<a id="sym-1716984"></a>

## boost::parser::detail::text::detail::optional_iter::optional_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 227 · function

```
boost::parser::detail::text::detail::optional_iter::optional_iter()
```

AST · строки 227–227

```
227 Инициализирует — : it_(), valid_(false)
227 Пустое тело функции.
```

<a id="sym-1716985"></a>

## boost::parser::detail::text::detail::optional_iter::optional_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 228 · function

```
boost::parser::detail::text::detail::optional_iter::optional_iter(Iter it)
```

AST · строки 228–228

```
228 Инициализирует — : it_(it), valid_(true)
228 Пустое тело функции.
```

<a id="sym-1716986"></a>

## boost::parser::detail::text::detail::optional_iter::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 230 · function

```
boost::parser::detail::text::detail::optional_iter::operator bool() const
```

Границы Ctags · строки 230–230

```
230 Возвращает valid_
```

<a id="sym-1716987"></a>

## boost::parser::detail::text::detail::optional_iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 231 · function

```
Iter boost::parser::detail::text::detail::optional_iter::operator *() const
```

AST · строки 231–235

```
233 Вызывает BOOST_PARSER_DEBUG_ASSERT(valid_)
234 Возвращает it_
```

<a id="sym-1716988"></a>

## boost::parser::detail::text::detail::optional_iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 236 · function

```
Iter & boost::parser::detail::text::detail::optional_iter::operator *()
```

Границы Ctags · строки 236–240

```
238 Вызывает BOOST_PARSER_DEBUG_ASSERT(valid_)
239 Возвращает it_
```

<a id="sym-1716989"></a>

## boost::parser::detail::text::detail::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 243 · function

```
BOOST_PARSER_CONSTEXPR bool boost::parser::detail::text::detail::operator ==(optional_iter lhs,optional_iter rhs)
```

AST · строки 243–247

```
245 Возвращает lhs.valid_ == rhs.valid_ && (!lhs.valid_ || lhs.it_ == rhs.it_)
```

<a id="sym-1716990"></a>

## boost::parser::detail::text::detail::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 249 · function

```
BOOST_PARSER_CONSTEXPR bool boost::parser::detail::text::detail::operator !=(optional_iter lhs,optional_iter rhs)
```

AST · строки 249–252

```
251 Возвращает !(lhs == rhs)
```

<a id="sym-1716991"></a>

## boost::parser::detail::text::detail::end_of_invalid_utf8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 261 · function

```
optional_iter<Iter> boost::parser::detail::text::detail::end_of_invalid_utf8(Iter it)
```

AST · строки 261–340

```
263 Вызывает BOOST_PARSER_DEBUG_ASSERT(!boost::parser::detail::text::continuation(*it))
265 Если (detail::in(0, *it, 0x7f))
266   Возвращает optional_iter<Iter>{}
268 Если (detail::in(0xc2, *it, 0xdf))
269   Объявляет — auto next = it;
270   Если (!boost::parser::detail::text::continuation(*++next))
271     Возвращает next
272   Возвращает optional_iter<Iter>{}
275 Если (detail::in(0xe0, *it, 0xe0))
276   Объявляет — auto next = it;
277   Если (!detail::in(0xa0, *++next, 0xbf))
278     Возвращает next
279   Если (!boost::parser::detail::text::continuation(*++next))
280     Возвращает next
281   Возвращает optional_iter<Iter>{}
283 Если (detail::in(0xe1, *it, 0xec))
284   Объявляет — auto next = it;
285   Если (!boost::parser::detail::text::continuation(*++next))
286     Возвращает next
287   Если (!boost::parser::detail::text::continuation(*++next))
288     Возвращает next
289   Возвращает optional_iter<Iter>{}
291 Если (detail::in(0xed, *it, 0xed))
292   Объявляет — auto next = it;
293   Если (!detail::in(0x80, *++next, 0x9f))
294     Возвращает next
295   Если (!boost::parser::detail::text::continuation(*++next))
296     Возвращает next
297   Возвращает optional_iter<Iter>{}
299 Если (detail::in(0xee, *it, 0xef))
300   Объявляет — auto next = it;
301   Если (!boost::parser::detail::text::continuation(*++next))
302     Возвращает next
303   Если (!boost::parser::detail::text::continuation(*++next))
304     Возвращает next
305   Возвращает optional_iter<Iter>{}
308 Если (detail::in(0xf0, *it, 0xf0))
309   Объявляет — auto next = it;
310   Если (!detail::in(0x90, *++next, 0xbf))
311     Возвращает next
312   Если (!boost::parser::detail::text::continuation(*++next))
313     Возвращает next
314   Если (!boost::parser::detail::text::continuation(*++next))
315     Возвращает next
316   Возвращает optional_iter<Iter>{}
318 Если (detail::in(0xf1, *it, 0xf3))
319   Объявляет — auto next = it;
320   Если (!boost::parser::detail::text::continuation(*++next))
321     Возвращает next
322   Если (!boost::parser::detail::text::continuation(*++next))
323     Возвращает next
324   Если (!boost::parser::detail::text::continuation(*++next))
325     Возвращает next
326   Возвращает optional_iter<Iter>{}
328 Если (detail::in(0xf4, *it, 0xf4))
329   Объявляет — auto next = it;
330   Если (!detail::in(0x80, *++next, 0x8f))
331     Возвращает next
332   Если (!boost::parser::detail::text::continuation(*++next))
333     Возвращает next
334   Если (!boost::parser::detail::text::continuation(*++next))
335     Возвращает next
336   Возвращает optional_iter<Iter>{}
339 Возвращает it
```

<a id="sym-1716992"></a>

## boost::parser::detail::text::detail::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 343 · function

```
Iter boost::parser::detail::text::detail::decrement(Iter it)
```

AST · строки 343–374

```
345 Объявляет — Iter retval = it;
347 Объявляет — int backup = 0;
348 Цикл с условием — while (backup < 4 && boost::parser::detail::text::continuation(*--retval))
349   Операция — ++backup
351 Записывает в backup значение it - retval
353 Если (boost::parser::detail::text::continuation(*retval))
354   Возвращает it - 1
356 Объявляет — optional_iter<Iter> first_invalid = end_of_invalid_utf8(retval);
357 Если (first_invalid == retval)
358   Операция — ++*first_invalid
359 Цикл с условием — while (first_invalid && (*first_invalid - retval) < backup)
360   Обновляет backup операцией -= с *first_invalid - retval
361   Записывает в retval значение *first_invalid
362   Записывает в first_invalid значение end_of_invalid_utf8(retval)
363   Если (first_invalid == retval)
364     Операция — ++*first_invalid
367 Если (1 < backup)
368   Объявляет — int const cp_bytes = boost::parser::detail::text::utf8_code_units(*retval);
369   Если (cp_bytes < backup)
370     Записывает в retval значение it - 1
373 Возвращает retval
```

<a id="sym-1716993"></a>

## boost::parser::detail::text::detail::decrement

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 377 · function

```
Iter boost::parser::detail::text::detail::decrement(Iter first,Iter it)
```

AST · строки 377–416

```
379 Объявляет — Iter retval = it;
381 Объявляет — int backup = 0;
382 Цикл с условием — while (backup < 4 && retval != first && boost::parser::detail::text::continuation(*--retval))
384   Операция — ++backup
386 Записывает в backup значение (int)std::distance(retval, it)
388 Если (boost::parser::detail::text::continuation(*retval))
389   Если (it != first)
390     Операция — --it
391   Возвращает it
394 Объявляет — optional_iter<Iter> first_invalid = end_of_invalid_utf8(retval);
395 Если (first_invalid == retval)
396   Операция — ++*first_invalid
397 Цикл с условием — while (first_invalid && std::distance(retval, *first_invalid) < backup)
399   Обновляет backup операцией -= с (int)std::distance(retval, *first_invalid)
400   Записывает в retval значение *first_invalid
401   Записывает в first_invalid значение end_of_invalid_utf8(retval)
402   Если (first_invalid == retval)
403     Операция — ++*first_invalid
406 Если (1 < backup)
407   Объявляет — int const cp_bytes = boost::parser::detail::text::utf8_code_units(*retval);
408   Если (cp_bytes < backup)
409     Если (it != first)
410       Операция — --it
411     Записывает в retval значение it
415 Возвращает retval
```

<a id="sym-1716994"></a>

## boost::parser::detail::text::detail::advance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 546 · function

```
char32_t boost::parser::detail::text::detail::advance(InputIter & first,Sentinel last)
```

AST · строки 546–571

```
548 Объявляет — char32_t retval = 0;
550 Объявляет — first_cu const info = first_cus[(unsigned char)*first];
551 Операция — ++first
553 Записывает в retval значение info.initial_octet
554 Объявляет — int state = info.next;
556 Цикл с условием — while (state != bgn)
557   Если (first != last)
558     Объявляет — unsigned char const cu = *first;
559     Записывает в retval значение (retval << 6) | (cu & 0x3f)
560     Объявляет — char_class const class_ = octet_classes[cu];
561     Записывает в state значение transitions[state + class_]
562     Если (state == err)
563       Возвращает replacement_character
564     Операция — ++first
565   Иначе
566     Возвращает replacement_character
570 Возвращает retval
```

<a id="sym-1716995"></a>

## boost::parser::detail::text::detail::trans_ins_iter::trans_ins_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 587 · function

```
boost::parser::detail::text::detail::trans_ins_iter::trans_ins_iter()
```

AST · строки 587–587

```
587 Пустое тело функции.
```

<a id="sym-1716996"></a>

## boost::parser::detail::text::detail::trans_ins_iter::trans_ins_iter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 588 · function

```
boost::parser::detail::text::detail::trans_ins_iter::trans_ins_iter(Iter it)
```

AST · строки 588–588

```
588 Инициализирует — : it_(it)
588 Пустое тело функции.
```

<a id="sym-1716997"></a>

## boost::parser::detail::text::detail::trans_ins_iter::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 589 · function

```
Derived & boost::parser::detail::text::detail::trans_ins_iter::operator *()
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 589–589

```
589 Возвращает derived()
```

<a id="sym-1716998"></a>

## boost::parser::detail::text::detail::trans_ins_iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 590 · function

```
Derived & boost::parser::detail::text::detail::trans_ins_iter::operator ++()
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 590–590

```
590 Возвращает derived()
```

<a id="sym-1716999"></a>

## boost::parser::detail::text::detail::trans_ins_iter::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 591 · function

```
Derived boost::parser::detail::text::detail::trans_ins_iter::operator ++(int)
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 591–591

```
591 Возвращает derived()
```

<a id="sym-1717000"></a>

## boost::parser::detail::text::detail::trans_ins_iter::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/parser/detail/text/transcode_iterator.hpp, строка 592 · function

```
Iter boost::parser::detail::text::detail::trans_ins_iter::base() const
```

AST · строки 592–592

```
592 Возвращает it_
```

