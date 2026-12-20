# Записи 1767001–1768000

[По модулям](README.md) · [Предыдущий том](symbols-1767.md) · [Следующий том](symbols-1769.md)

<a id="sym-1767001"></a>

## boost::basic_string_ref::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 174 · function

```
int boost::basic_string_ref::compare(basic_string_ref x) const
```

AST · строки 174–177

```
175 Объявляет — const int cmp = traits::compare ( ptr_, x.ptr_, (std::min)(len_, x.len_));
176 Возвращает cmp != 0 ? cmp : ( len_ == x.len_ ? 0 : len_ < x.len_ ? -1 : 1 )
```

<a id="sym-1767002"></a>

## boost::basic_string_ref::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 179 · function

```
bool boost::basic_string_ref::starts_with(charT c) const
```

AST · строки 179–179

```
179 Возвращает !empty() && traits::eq ( c, front())
```

<a id="sym-1767003"></a>

## boost::basic_string_ref::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 180 · function

```
bool boost::basic_string_ref::starts_with(basic_string_ref x) const
```

AST · строки 180–182

```
181 Возвращает len_ >= x.len_ && traits::compare ( ptr_, x.ptr_, x.len_ ) == 0
```

<a id="sym-1767004"></a>

## boost::basic_string_ref::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 184 · function

```
bool boost::basic_string_ref::ends_with(charT c) const
```

AST · строки 184–184

```
184 Возвращает !empty() && traits::eq ( c, back())
```

<a id="sym-1767005"></a>

## boost::basic_string_ref::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 185 · function

```
bool boost::basic_string_ref::ends_with(basic_string_ref x) const
```

AST · строки 185–187

```
186 Возвращает len_ >= x.len_ && traits::compare ( ptr_ + len_ - x.len_, x.ptr_, x.len_ ) == 0
```

<a id="sym-1767006"></a>

## boost::basic_string_ref::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 189 · function

```
size_type boost::basic_string_ref::find(basic_string_ref s) const
```

AST · строки 189–194

```
190 Если (s.empty())
190   Возвращает 0
191 Объявляет — const_iterator iter = std::search ( this->cbegin (), this->cend (), s.cbegin (), s.cend (), traits::eq );
193 Возвращает iter == this->cend () ? npos : std::distance ( this->cbegin (), iter )
```

<a id="sym-1767007"></a>

## boost::basic_string_ref::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 196 · function

```
size_type boost::basic_string_ref::find(charT c) const
```

AST · строки 196–200

```
197 Объявляет — const_iterator iter = std::find_if ( this->cbegin (), this->cend (), detail::string_ref_traits_eq<charT, traits> ( c ));
199 Возвращает iter == this->cend () ? npos : std::distance ( this->cbegin (), iter )
```

<a id="sym-1767008"></a>

## boost::basic_string_ref::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 202 · function

```
size_type boost::basic_string_ref::rfind(basic_string_ref s) const
```

AST · строки 202–207

```
203 Если (s.empty())
203   Возвращает 0
204 Объявляет — const_reverse_iterator iter = std::search ( this->crbegin (), this->crend (), s.crbegin (), s.crend (), traits::eq );
206 Возвращает iter == this->crend () ? npos : (std::distance(iter, this->crend()) - s.size())
```

<a id="sym-1767009"></a>

## boost::basic_string_ref::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 209 · function

```
size_type boost::basic_string_ref::rfind(charT c) const
```

AST · строки 209–213

```
210 Объявляет — const_reverse_iterator iter = std::find_if ( this->crbegin (), this->crend (), detail::string_ref_traits_eq<charT, traits> ( c ));
212 Возвращает iter == this->crend () ? npos : (this->size() - 1 - std::distance(this->crbegin(), iter))
```

<a id="sym-1767010"></a>

## boost::basic_string_ref::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 215 · function

```
size_type boost::basic_string_ref::find_first_of(charT c) const
```

AST · строки 215–215

```
215 Возвращает find (c)
```

<a id="sym-1767011"></a>

## boost::basic_string_ref::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 216 · function

```
size_type boost::basic_string_ref::find_last_of(charT c) const
```

AST · строки 216–216

```
216 Возвращает rfind (c)
```

<a id="sym-1767012"></a>

## boost::basic_string_ref::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 218 · function

```
size_type boost::basic_string_ref::find_first_of(basic_string_ref s) const
```

AST · строки 218–222

```
219 Объявляет — const_iterator iter = std::find_first_of ( this->cbegin (), this->cend (), s.cbegin (), s.cend (), traits::eq );
221 Возвращает iter == this->cend () ? npos : std::distance ( this->cbegin (), iter )
```

<a id="sym-1767013"></a>

## boost::basic_string_ref::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 224 · function

```
size_type boost::basic_string_ref::find_last_of(basic_string_ref s) const
```

AST · строки 224–228

```
225 Объявляет — const_reverse_iterator iter = std::find_first_of ( this->crbegin (), this->crend (), s.cbegin (), s.cend (), traits::eq );
227 Возвращает iter == this->crend () ? npos : (this->size() - 1 - std::distance(this->crbegin(), iter))
```

<a id="sym-1767014"></a>

## boost::basic_string_ref::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 230 · function

```
size_type boost::basic_string_ref::find_first_not_of(basic_string_ref s) const
```

AST · строки 230–233

```
231 Объявляет — const_iterator iter = find_not_of ( this->cbegin (), this->cend (), s );
232 Возвращает iter == this->cend () ? npos : std::distance ( this->cbegin (), iter )
```

<a id="sym-1767015"></a>

## boost::basic_string_ref::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 235 · function

```
size_type boost::basic_string_ref::find_first_not_of(charT c) const
```

AST · строки 235–240

```
236 Цикл — for ( const_iterator iter = this->cbegin (); iter != this->cend (); ++iter )
237   Если ( !traits::eq ( c, *iter ))
238     Возвращает std::distance ( this->cbegin (), iter )
239 Возвращает npos
```

<a id="sym-1767016"></a>

## boost::basic_string_ref::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 242 · function

```
size_type boost::basic_string_ref::find_last_not_of(basic_string_ref s) const
```

AST · строки 242–245

```
243 Объявляет — const_reverse_iterator iter = find_not_of ( this->crbegin (), this->crend (), s );
244 Возвращает iter == this->crend () ? npos : (this->size() - 1 - std::distance(this->crbegin(), iter))
```

<a id="sym-1767017"></a>

## boost::basic_string_ref::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 247 · function

```
size_type boost::basic_string_ref::find_last_not_of(charT c) const
```

AST · строки 247–252

```
248 Цикл — for ( const_reverse_iterator iter = this->crbegin (); iter != this->crend (); ++iter )
249   Если ( !traits::eq ( c, *iter ))
250     Возвращает this->size() - 1 - std::distance(this->crbegin(), iter)
251 Возвращает npos
```

<a id="sym-1767018"></a>

## boost::basic_string_ref::find_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 257 · function

```
Iterator boost::basic_string_ref::find_not_of(Iterator first,Iterator last,basic_string_ref s) const
```

AST · строки 257–262

```
258 Цикл — for ( ; first != last ; ++first )
259   Если ( 0 == traits::find ( s.ptr_, s.len_, *first ))
260     Возвращает first
261 Возвращает last
```

<a id="sym-1767019"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 274 · function

```
bool boost::operator ==(basic_string_ref<charT,traits> x,basic_string_ref<charT,traits> y)
```

AST · строки 274–277

```
275 Если ( x.size () != y.size ())
275   Возвращает false
276 Возвращает x.compare(y) == 0
```

<a id="sym-1767020"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 280 · function

```
bool boost::operator ==(basic_string_ref<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

AST · строки 280–282

```
281 Возвращает x == basic_string_ref<charT, traits>(y)
```

<a id="sym-1767021"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 285 · function

```
bool boost::operator ==(const std::basic_string<charT,traits,Allocator> & x,basic_string_ref<charT,traits> y)
```

AST · строки 285–287

```
286 Возвращает basic_string_ref<charT, traits>(x) == y
```

<a id="sym-1767022"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 290 · function

```
bool boost::operator ==(basic_string_ref<charT,traits> x,const charT * y)
```

AST · строки 290–292

```
291 Возвращает x == basic_string_ref<charT, traits>(y)
```

<a id="sym-1767023"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 295 · function

```
bool boost::operator ==(const charT * x,basic_string_ref<charT,traits> y)
```

AST · строки 295–297

```
296 Возвращает basic_string_ref<charT, traits>(x) == y
```

<a id="sym-1767024"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 301 · function

```
bool boost::operator !=(basic_string_ref<charT,traits> x,basic_string_ref<charT,traits> y)
```

AST · строки 301–304

```
302 Если ( x.size () != y.size ())
302   Возвращает true
303 Возвращает x.compare(y) != 0
```

<a id="sym-1767025"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 307 · function

```
bool boost::operator !=(basic_string_ref<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

AST · строки 307–309

```
308 Возвращает x != basic_string_ref<charT, traits>(y)
```

<a id="sym-1767026"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 312 · function

```
bool boost::operator !=(const std::basic_string<charT,traits,Allocator> & x,basic_string_ref<charT,traits> y)
```

AST · строки 312–314

```
313 Возвращает basic_string_ref<charT, traits>(x) != y
```

<a id="sym-1767027"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 317 · function

```
bool boost::operator !=(basic_string_ref<charT,traits> x,const charT * y)
```

AST · строки 317–319

```
318 Возвращает x != basic_string_ref<charT, traits>(y)
```

<a id="sym-1767028"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 322 · function

```
bool boost::operator !=(const charT * x,basic_string_ref<charT,traits> y)
```

AST · строки 322–324

```
323 Возвращает basic_string_ref<charT, traits>(x) != y
```

<a id="sym-1767029"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 328 · function

```
bool boost::operator <(basic_string_ref<charT,traits> x,basic_string_ref<charT,traits> y)
```

AST · строки 328–330

```
329 Возвращает x.compare(y) < 0
```

<a id="sym-1767030"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 333 · function

```
bool boost::operator <(basic_string_ref<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

AST · строки 333–335

```
334 Возвращает x < basic_string_ref<charT, traits>(y)
```

<a id="sym-1767031"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 338 · function

```
bool boost::operator <(const std::basic_string<charT,traits,Allocator> & x,basic_string_ref<charT,traits> y)
```

AST · строки 338–340

```
339 Возвращает basic_string_ref<charT, traits>(x) < y
```

<a id="sym-1767032"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 343 · function

```
bool boost::operator <(basic_string_ref<charT,traits> x,const charT * y)
```

AST · строки 343–345

```
344 Возвращает x < basic_string_ref<charT, traits>(y)
```

<a id="sym-1767033"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 348 · function

```
bool boost::operator <(const charT * x,basic_string_ref<charT,traits> y)
```

AST · строки 348–350

```
349 Возвращает basic_string_ref<charT, traits>(x) < y
```

<a id="sym-1767034"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 354 · function

```
bool boost::operator >(basic_string_ref<charT,traits> x,basic_string_ref<charT,traits> y)
```

AST · строки 354–356

```
355 Возвращает x.compare(y) > 0
```

<a id="sym-1767035"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 359 · function

```
bool boost::operator >(basic_string_ref<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

AST · строки 359–361

```
360 Возвращает x > basic_string_ref<charT, traits>(y)
```

<a id="sym-1767036"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 364 · function

```
bool boost::operator >(const std::basic_string<charT,traits,Allocator> & x,basic_string_ref<charT,traits> y)
```

AST · строки 364–366

```
365 Возвращает basic_string_ref<charT, traits>(x) > y
```

<a id="sym-1767037"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 369 · function

```
bool boost::operator >(basic_string_ref<charT,traits> x,const charT * y)
```

AST · строки 369–371

```
370 Возвращает x > basic_string_ref<charT, traits>(y)
```

<a id="sym-1767038"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 374 · function

```
bool boost::operator >(const charT * x,basic_string_ref<charT,traits> y)
```

AST · строки 374–376

```
375 Возвращает basic_string_ref<charT, traits>(x) > y
```

<a id="sym-1767039"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 380 · function

```
bool boost::operator <=(basic_string_ref<charT,traits> x,basic_string_ref<charT,traits> y)
```

AST · строки 380–382

```
381 Возвращает x.compare(y) <= 0
```

<a id="sym-1767040"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 385 · function

```
bool boost::operator <=(basic_string_ref<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

AST · строки 385–387

```
386 Возвращает x <= basic_string_ref<charT, traits>(y)
```

<a id="sym-1767041"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 390 · function

```
bool boost::operator <=(const std::basic_string<charT,traits,Allocator> & x,basic_string_ref<charT,traits> y)
```

AST · строки 390–392

```
391 Возвращает basic_string_ref<charT, traits>(x) <= y
```

<a id="sym-1767042"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 395 · function

```
bool boost::operator <=(basic_string_ref<charT,traits> x,const charT * y)
```

AST · строки 395–397

```
396 Возвращает x <= basic_string_ref<charT, traits>(y)
```

<a id="sym-1767043"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 400 · function

```
bool boost::operator <=(const charT * x,basic_string_ref<charT,traits> y)
```

AST · строки 400–402

```
401 Возвращает basic_string_ref<charT, traits>(x) <= y
```

<a id="sym-1767044"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 406 · function

```
bool boost::operator >=(basic_string_ref<charT,traits> x,basic_string_ref<charT,traits> y)
```

AST · строки 406–408

```
407 Возвращает x.compare(y) >= 0
```

<a id="sym-1767045"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 411 · function

```
bool boost::operator >=(basic_string_ref<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

AST · строки 411–413

```
412 Возвращает x >= basic_string_ref<charT, traits>(y)
```

<a id="sym-1767046"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 416 · function

```
bool boost::operator >=(const std::basic_string<charT,traits,Allocator> & x,basic_string_ref<charT,traits> y)
```

AST · строки 416–418

```
417 Возвращает basic_string_ref<charT, traits>(x) >= y
```

<a id="sym-1767047"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 421 · function

```
bool boost::operator >=(basic_string_ref<charT,traits> x,const charT * y)
```

AST · строки 421–423

```
422 Возвращает x >= basic_string_ref<charT, traits>(y)
```

<a id="sym-1767048"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 426 · function

```
bool boost::operator >=(const charT * x,basic_string_ref<charT,traits> y)
```

AST · строки 426–428

```
427 Возвращает basic_string_ref<charT, traits>(x) >= y
```

<a id="sym-1767049"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_ref.hpp, строка 433 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const basic_string_ref<charT,traits> & str)
```

AST · строки 433–435

```
434 Возвращает boost::io::ostream_put(os, str.data(), str.size())
```

<a id="sym-1767050"></a>

## boost::detail::string_view_traits_eq::string_view_traits_eq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 48 · function

```
boost::detail::string_view_traits_eq::string_view_traits_eq(charT ch)
```

AST · строки 48–48

```
48 Инициализирует — : ch_(ch)
48 Пустое тело функции.
```

<a id="sym-1767051"></a>

## boost::detail::string_view_traits_eq::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 49 · function

```
bool boost::detail::string_view_traits_eq::operator ()(charT val) const
```

AST · строки 49–49

```
49 Возвращает traits::eq (ch_, val)
```

<a id="sym-1767052"></a>

## boost::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 73 · function

```
BOOST_CONSTEXPR boost::basic_string_view::basic_string_view()
```

Границы Ctags · строки 73–74

```
74 Пустое тело функции.
```

<a id="sym-1767053"></a>

## boost::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 78 · prototype

```
BOOST_CONSTEXPR boost::basic_string_view::basic_string_view(const basic_string_view & rhs)
```

Комментарий исходника

```
by defaulting these functions, basic_string_ref becomes
trivially copy/move constructible.
```

<a id="sym-1767054"></a>

## boost::basic_string_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 85 · prototype

```
basic_string_view & boost::basic_string_view::operator =(const basic_string_view & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767055"></a>

## boost::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 97 · function

```
boost::basic_string_view::basic_string_view(const std::basic_string<charT,traits,Allocator> & str)
```

AST · строки 97–98

```
98 Инициализирует — : ptr_(str.data()), len_(str.length())
98 Пустое тело функции.
```

<a id="sym-1767056"></a>

## boost::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 107 · function

```
BOOST_CONSTEXPR boost::basic_string_view::basic_string_view(const charT * str)
```

Границы Ctags · строки 107–108

```
108 Пустое тело функции.
```

<a id="sym-1767057"></a>

## boost::basic_string_view::basic_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 110 · function

```
BOOST_CONSTEXPR boost::basic_string_view::basic_string_view(const charT * str,size_type len)
```

Границы Ctags · строки 110–111

```
111 Пустое тело функции.
```

<a id="sym-1767058"></a>

## boost::basic_string_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 114 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_view::begin() const
```

AST · строки 114–114

```
114 Возвращает ptr_
```

<a id="sym-1767059"></a>

## boost::basic_string_view::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 115 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_view::cbegin() const
```

AST · строки 115–115

```
115 Возвращает ptr_
```

<a id="sym-1767060"></a>

## boost::basic_string_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 116 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_view::end() const
```

AST · строки 116–116

```
116 Возвращает ptr_ + len_
```

<a id="sym-1767061"></a>

## boost::basic_string_view::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 117 · function

```
BOOST_CONSTEXPR const_iterator boost::basic_string_view::cend() const
```

AST · строки 117–117

```
117 Возвращает ptr_ + len_
```

<a id="sym-1767062"></a>

## boost::basic_string_view::rbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 118 · function

```
const_reverse_iterator boost::basic_string_view::rbegin() const
```

AST · строки 118–118

```
118 Возвращает const_reverse_iterator(end())
```

<a id="sym-1767063"></a>

## boost::basic_string_view::crbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 119 · function

```
const_reverse_iterator boost::basic_string_view::crbegin() const
```

AST · строки 119–119

```
119 Возвращает const_reverse_iterator(end())
```

<a id="sym-1767064"></a>

## boost::basic_string_view::rend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 120 · function

```
const_reverse_iterator boost::basic_string_view::rend() const
```

Границы Ctags · строки 120–120

```
120 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1767065"></a>

## boost::basic_string_view::crend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 121 · function

```
const_reverse_iterator boost::basic_string_view::crend() const
```

Границы Ctags · строки 121–121

```
121 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1767066"></a>

## boost::basic_string_view::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 124 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_view::size() const
```

Границы Ctags · строки 124–124

```
124 Возвращает len_
```

<a id="sym-1767067"></a>

## boost::basic_string_view::length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 125 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_view::length() const
```

Границы Ctags · строки 125–125

```
125 Возвращает len_
```

<a id="sym-1767068"></a>

## boost::basic_string_view::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 126 · function

```
BOOST_CONSTEXPR size_type boost::basic_string_view::max_size() const
```

Границы Ctags · строки 126–126

```
126 Возвращает ~static_cast<size_type>(0) / (sizeof(value_type) * 2u)
```

<a id="sym-1767069"></a>

## boost::basic_string_view::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 127 · function

```
BOOST_CONSTEXPR bool boost::basic_string_view::empty() const
```

Результат определяет оператор == для левого операнда len_ и правого операнда 0.

Границы Ctags · строки 127–127

```
127 Возвращает len_ == 0
```

<a id="sym-1767070"></a>

## boost::basic_string_view::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 130 · function

```
BOOST_CONSTEXPR const_reference boost::basic_string_view::operator [](size_type pos) const
```

Возвращает результат индексирования ptr_ значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа ptr_.

AST · строки 130–130

```
130 Возвращает ptr_[pos]
```

<a id="sym-1767071"></a>

## boost::basic_string_view::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 132 · function

```
BOOST_CONSTEXPR const_reference boost::basic_string_view::at(size_type pos) const
```

AST · строки 132–134

```
133 Возвращает pos >= len_ ? BOOST_THROW_EXCEPTION(std::out_of_range("boost::string_view::at")), ptr_[0] : ptr_[pos]
```

<a id="sym-1767072"></a>

## boost::basic_string_view::front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 136 · function

```
BOOST_CONSTEXPR const_reference boost::basic_string_view::front() const
```

Возвращает результат индексирования ptr_ значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ptr_.

AST · строки 136–136

```
136 Возвращает ptr_[0]
```

<a id="sym-1767073"></a>

## boost::basic_string_view::back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 137 · function

```
BOOST_CONSTEXPR const_reference boost::basic_string_view::back() const
```

AST · строки 137–137

```
137 Возвращает ptr_[len_-1]
```

<a id="sym-1767074"></a>

## boost::basic_string_view::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 138 · function

```
BOOST_CONSTEXPR const_pointer boost::basic_string_view::data() const
```

AST · строки 138–138

```
138 Возвращает ptr_
```

<a id="sym-1767075"></a>

## boost::basic_string_view::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 141 · function

```
void boost::basic_string_view::clear()
```

Выполняет присваивание len_ из 0. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 141–141

```
141 Записывает в len_ значение 0
```

<a id="sym-1767076"></a>

## boost::basic_string_view::remove_prefix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 143 · function

```
BOOST_CXX14_CONSTEXPR void boost::basic_string_view::remove_prefix(size_type n)
```

AST · строки 143–150

```
144 Вызывает BOOST_ASSERT(n <= size())
146 Если ( n > len_ )
147   Записывает в n значение len_
148 Обновляет ptr_ операцией += с n
149 Обновляет len_ операцией -= с n
```

<a id="sym-1767077"></a>

## boost::basic_string_view::remove_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 152 · function

```
BOOST_CXX14_CONSTEXPR void boost::basic_string_view::remove_suffix(size_type n)
```

AST · строки 152–158

```
153 Вызывает BOOST_ASSERT(n <= size())
155 Если ( n > len_ )
156   Записывает в n значение len_
157 Обновляет len_ операцией -= с n
```

<a id="sym-1767078"></a>

## boost::basic_string_view::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 160 · function

```
BOOST_CXX14_CONSTEXPR void boost::basic_string_view::swap(basic_string_view & s)
```

Границы Ctags · строки 160–163

```
161 Вызывает std::swap(ptr_, s.ptr_)
162 Вызывает std::swap(len_, s.len_)
```

<a id="sym-1767079"></a>

## boost::basic_string_view::operator std::basic_string<charT,traits,Allocator>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 168 · function

```
boost::basic_string_view::operator std::basic_string<charT,traits,Allocator>() const
```

Границы Ctags · строки 168–170

```
169 Возвращает std::basic_string<charT, traits, Allocator>(begin(), end())
```

<a id="sym-1767080"></a>

## boost::basic_string_view::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 175 · function

```
std::basic_string<charT,traits,Allocator> boost::basic_string_view::to_string(const Allocator & a=Allocator ()) const
```

AST · строки 175–177

```
176 Возвращает std::basic_string<charT, traits, Allocator>(begin(), end(), a)
```

<a id="sym-1767081"></a>

## boost::basic_string_view::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 179 · function

```
std::basic_string<charT,traits> boost::basic_string_view::to_string() const
```

AST · строки 179–181

```
180 Возвращает std::basic_string<charT, traits>(begin(), end())
```

<a id="sym-1767082"></a>

## boost::basic_string_view::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 184 · function

```
std::basic_string<charT,traits,Allocator> boost::basic_string_view::to_string(const Allocator & a) const
```

AST · строки 184–186

```
185 Возвращает std::basic_string<charT, traits, Allocator>(begin(), end(), a)
```

<a id="sym-1767083"></a>

## boost::basic_string_view::copy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 189 · function

```
size_type boost::basic_string_view::copy(charT * s,size_type n,size_type pos=0) const
```

AST · строки 189–195

```
190 Если (pos > size())
191   Вызывает BOOST_THROW_EXCEPTION(std::out_of_range("string_view::copy" ))
192 Объявляет — size_type rlen = (std::min)(n, len_ - pos);
193 Вызывает traits_type::copy(s, data() + pos, rlen)
194 Возвращает rlen
```

<a id="sym-1767084"></a>

## boost::basic_string_view::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 197 · function

```
BOOST_CXX14_CONSTEXPR basic_string_view boost::basic_string_view::substr() const
```

AST · строки 197–199

```
198 Возвращает basic_string_view(data(), size())
```

<a id="sym-1767085"></a>

## boost::basic_string_view::substr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 201 · function

```
BOOST_CXX14_CONSTEXPR basic_string_view boost::basic_string_view::substr(size_type pos,size_type n=npos) const
```

AST · строки 201–205

```
202 Если ( pos > size())
203   Вызывает BOOST_THROW_EXCEPTION( std::out_of_range ( "string_view::substr" ) )
204 Возвращает basic_string_view(data() + pos, (std::min)(size() - pos, n))
```

<a id="sym-1767086"></a>

## boost::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 207 · function

```
BOOST_CXX14_CONSTEXPR int boost::basic_string_view::compare(basic_string_view x) const
```

Границы Ctags · строки 207–210

```
208 Объявляет — const int cmp = traits::compare(ptr_, x.ptr_, (std::min)(len_, x.len_));
209 Возвращает cmp != 0 ? cmp : (len_ == x.len_ ? 0 : len_ < x.len_ ? -1 : 1)
```

<a id="sym-1767087"></a>

## boost::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 212 · function

```
BOOST_CXX14_CONSTEXPR int boost::basic_string_view::compare(size_type pos1,size_type n1,basic_string_view x) const
```

AST · строки 212–215

```
214 Возвращает substr(pos1, n1).compare(x)
```

<a id="sym-1767088"></a>

## boost::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 217 · function

```
BOOST_CXX14_CONSTEXPR int boost::basic_string_view::compare(size_type pos1,size_type n1,basic_string_view x,size_type pos2,size_type n2) const
```

AST · строки 217–220

```
219 Возвращает substr(pos1, n1).compare(x.substr(pos2, n2))
```

<a id="sym-1767089"></a>

## boost::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 222 · function

```
BOOST_CXX14_CONSTEXPR int boost::basic_string_view::compare(const charT * x) const
```

AST · строки 222–224

```
223 Возвращает compare(basic_string_view(x))
```

<a id="sym-1767090"></a>

## boost::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 226 · function

```
BOOST_CXX14_CONSTEXPR int boost::basic_string_view::compare(size_type pos1,size_type n1,const charT * x) const
```

AST · строки 226–228

```
227 Возвращает substr(pos1, n1).compare(basic_string_view(x))
```

<a id="sym-1767091"></a>

## boost::basic_string_view::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 230 · function

```
BOOST_CXX14_CONSTEXPR int boost::basic_string_view::compare(size_type pos1,size_type n1,const charT * x,size_type n2) const
```

AST · строки 230–233

```
232 Возвращает substr(pos1, n1).compare(basic_string_view(x, n2))
```

<a id="sym-1767092"></a>

## boost::basic_string_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 236 · function

```
BOOST_CONSTEXPR bool boost::basic_string_view::starts_with(charT c) const
```

Границы Ctags · строки 236–238

```
237 Возвращает !empty() && traits::eq(c, front())
```

<a id="sym-1767093"></a>

## boost::basic_string_view::starts_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 240 · function

```
BOOST_CONSTEXPR bool boost::basic_string_view::starts_with(basic_string_view x) const
```

Границы Ctags · строки 240–242

```
241 Возвращает len_ >= x.len_ && traits::compare(ptr_, x.ptr_, x.len_) == 0
```

<a id="sym-1767094"></a>

## boost::basic_string_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 244 · function

```
BOOST_CONSTEXPR bool boost::basic_string_view::ends_with(charT c) const
```

Границы Ctags · строки 244–246

```
245 Возвращает !empty() && traits::eq(c, back())
```

<a id="sym-1767095"></a>

## boost::basic_string_view::ends_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 248 · function

```
BOOST_CONSTEXPR bool boost::basic_string_view::ends_with(basic_string_view x) const
```

Границы Ctags · строки 248–251

```
249 Возвращает len_ >= x.len_ && traits::compare(ptr_ + len_ - x.len_, x.ptr_, x.len_) == 0
```

<a id="sym-1767096"></a>

## boost::basic_string_view::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 253 · function

```
BOOST_CXX14_CONSTEXPR bool boost::basic_string_view::contains(basic_string_view s) const
```

Границы Ctags · строки 253–255

```
254 Возвращает find(s) != npos
```

<a id="sym-1767097"></a>

## boost::basic_string_view::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 257 · function

```
BOOST_CXX14_CONSTEXPR bool boost::basic_string_view::contains(charT c) const
```

Границы Ctags · строки 257–259

```
258 Возвращает find(c) != npos
```

<a id="sym-1767098"></a>

## boost::basic_string_view::contains

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 261 · function

```
BOOST_CXX14_CONSTEXPR bool boost::basic_string_view::contains(const charT * s) const
```

Границы Ctags · строки 261–263

```
262 Возвращает find(s) != npos
```

<a id="sym-1767099"></a>

## boost::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 266 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find(basic_string_view s,size_type pos=0) const
```

Границы Ctags · строки 266–283

```
267 Если (pos > size())
268   Возвращает npos
269 Если (s.empty())
270   Возвращает pos
271 Если (s.size() > size() - pos)
272   Возвращает npos
273 Объявляет — const charT* cur = ptr_ + pos;
274 Объявляет — const charT* last = cend() - s.size() + 1;
275 Цикл — for (; cur != last ; ++cur)
276   Записывает в cur значение traits::find(cur, last - cur, s[0])
277   Если (!cur)
278     Возвращает npos
279   Если (traits::compare(cur, s.cbegin(), s.size()) == 0)
280     Возвращает cur - ptr_
282 Возвращает npos
```

<a id="sym-1767100"></a>

## boost::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 284 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find(charT c,size_type pos=0) const
```

Границы Ctags · строки 284–291

```
285 Если (pos > size())
286   Возвращает npos
287 Объявляет — const charT* ret_ptr = traits::find(ptr_ + pos, len_ - pos, c);
288 Если (ret_ptr)
289   Возвращает ret_ptr - ptr_
290 Возвращает npos
```

<a id="sym-1767101"></a>

## boost::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 292 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find(const charT * s,size_type pos,size_type n) const
```

Границы Ctags · строки 292–293

```
293 Возвращает find(basic_string_view(s, n), pos)
```

<a id="sym-1767102"></a>

## boost::basic_string_view::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 294 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find(const charT * s,size_type pos=0) const
```

Границы Ctags · строки 294–295

```
295 Возвращает find(basic_string_view(s), pos)
```

<a id="sym-1767103"></a>

## boost::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 298 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::rfind(basic_string_view s,size_type pos=npos) const
```

Границы Ctags · строки 298–311

```
299 Если (len_ < s.len_)
300   Возвращает npos
301 Если (pos > len_ - s.len_)
302   Записывает в pos значение len_ - s.len_
303 Если (s.len_ == 0u)
304   Возвращает pos
305 Цикл — for (const charT* cur = ptr_ + pos; ; --cur)
306   Если (traits::compare(cur, s.ptr_, s.len_) == 0)
307     Возвращает cur - ptr_
308   Если (cur == ptr_)
309     Возвращает npos
310 Операция — ;
```

<a id="sym-1767104"></a>

## boost::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 312 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::rfind(charT c,size_type pos=npos) const
```

Границы Ctags · строки 312–313

```
313 Возвращает rfind(basic_string_view(&c, 1), pos)
```

<a id="sym-1767105"></a>

## boost::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 314 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::rfind(const charT * s,size_type pos,size_type n) const
```

Границы Ctags · строки 314–315

```
315 Возвращает rfind(basic_string_view(s, n), pos)
```

<a id="sym-1767106"></a>

## boost::basic_string_view::rfind

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 316 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::rfind(const charT * s,size_type pos=npos) const
```

Границы Ctags · строки 316–317

```
317 Возвращает rfind(basic_string_view(s), pos)
```

<a id="sym-1767107"></a>

## boost::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 320 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_of(basic_string_view s,size_type pos=0) const
```

Границы Ctags · строки 320–326

```
321 Если (pos >= len_ || s.len_ == 0)
322   Возвращает npos
323 Объявляет — const_iterator iter = std::find_first_of (this->cbegin () + pos, this->cend (), s.cbegin (), s.cend (), traits::eq);
325 Возвращает iter == this->cend () ? npos : std::distance ( this->cbegin (), iter )
```

<a id="sym-1767108"></a>

## boost::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 327 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_of(charT c,size_type pos=0) const
```

Возвращает результат find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 327–328

```
328 Возвращает find(c, pos)
```

<a id="sym-1767109"></a>

## boost::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 329 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_of(const charT * s,size_type pos,size_type n) const
```

Границы Ctags · строки 329–330

```
330 Возвращает find_first_of(basic_string_view(s, n), pos)
```

<a id="sym-1767110"></a>

## boost::basic_string_view::find_first_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 331 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_of(const charT * s,size_type pos=0) const
```

Границы Ctags · строки 331–332

```
332 Возвращает find_first_of(basic_string_view(s), pos)
```

<a id="sym-1767111"></a>

## boost::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 335 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_of(basic_string_view s,size_type pos=npos) const
```

Границы Ctags · строки 335–345

```
336 Если (s.len_ == 0u)
337   Возвращает npos
338 Если (pos >= len_)
339   Записывает в pos значение 0
340 Иначе
341   Записывает в pos значение len_ - (pos+1)
342 Объявляет — const_reverse_iterator iter = std::find_first_of ( this->crbegin () + pos, this->crend (), s.cbegin (), s.cend (), traits::eq );
344 Возвращает iter == this->crend () ? npos : reverse_distance ( this->crbegin (), iter)
```

<a id="sym-1767112"></a>

## boost::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 346 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_of(charT c,size_type pos=npos) const
```

Границы Ctags · строки 346–347

```
347 Возвращает find_last_of(basic_string_view(&c, 1), pos)
```

<a id="sym-1767113"></a>

## boost::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 348 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_of(const charT * s,size_type pos,size_type n) const
```

Границы Ctags · строки 348–349

```
349 Возвращает find_last_of(basic_string_view(s, n), pos)
```

<a id="sym-1767114"></a>

## boost::basic_string_view::find_last_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 350 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_of(const charT * s,size_type pos=npos) const
```

Границы Ctags · строки 350–351

```
351 Возвращает find_last_of(basic_string_view(s), pos)
```

<a id="sym-1767115"></a>

## boost::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 354 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_not_of(basic_string_view s,size_type pos=0) const
```

Границы Ctags · строки 354–361

```
355 Если (pos >= len_)
356   Возвращает npos
357 Если (s.len_ == 0)
358   Возвращает pos
359 Объявляет — const_iterator iter = find_not_of ( this->cbegin () + pos, this->cend (), s );
360 Возвращает iter == this->cend () ? npos : std::distance ( this->cbegin (), iter )
```

<a id="sym-1767116"></a>

## boost::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 362 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_not_of(charT c,size_type pos=0) const
```

Границы Ctags · строки 362–363

```
363 Возвращает find_first_not_of(basic_string_view(&c, 1), pos)
```

<a id="sym-1767117"></a>

## boost::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 364 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_not_of(const charT * s,size_type pos,size_type n) const
```

Границы Ctags · строки 364–365

```
365 Возвращает find_first_not_of(basic_string_view(s, n), pos)
```

<a id="sym-1767118"></a>

## boost::basic_string_view::find_first_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 366 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_first_not_of(const charT * s,size_type pos=0) const
```

Границы Ctags · строки 366–367

```
367 Возвращает find_first_not_of(basic_string_view(s), pos)
```

<a id="sym-1767119"></a>

## boost::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 370 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_not_of(basic_string_view s,size_type pos=npos) const
```

Границы Ctags · строки 370–378

```
371 Если (pos >= len_)
372   Записывает в pos значение len_ - 1
373 Если (s.len_ == 0u)
374   Возвращает pos
375 Записывает в pos значение len_ - (pos+1)
376 Объявляет — const_reverse_iterator iter = find_not_of ( this->crbegin () + pos, this->crend (), s );
377 Возвращает iter == this->crend () ? npos : reverse_distance ( this->crbegin (), iter )
```

<a id="sym-1767120"></a>

## boost::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 379 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_not_of(charT c,size_type pos=npos) const
```

Границы Ctags · строки 379–380

```
380 Возвращает find_last_not_of(basic_string_view(&c, 1), pos)
```

<a id="sym-1767121"></a>

## boost::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 381 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_not_of(const charT * s,size_type pos,size_type n) const
```

Границы Ctags · строки 381–382

```
382 Возвращает find_last_not_of(basic_string_view(s, n), pos)
```

<a id="sym-1767122"></a>

## boost::basic_string_view::find_last_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 383 · function

```
BOOST_CXX14_CONSTEXPR size_type boost::basic_string_view::find_last_not_of(const charT * s,size_type pos=npos) const
```

Границы Ctags · строки 383–384

```
384 Возвращает find_last_not_of(basic_string_view(s), pos)
```

<a id="sym-1767123"></a>

## boost::basic_string_view::reverse_distance

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 388 · function

```
size_type boost::basic_string_view::reverse_distance(r_iter first,r_iter last) const
```

AST · строки 388–391

```
390 Возвращает len_ - 1 - std::distance ( first, last )
```

<a id="sym-1767124"></a>

## boost::basic_string_view::find_not_of

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 394 · function

```
Iterator boost::basic_string_view::find_not_of(Iterator first,Iterator last,basic_string_view s) const
```

AST · строки 394–399

```
395 Цикл — for (; first != last ; ++first)
396   Если ( 0 == traits::find(s.ptr_, s.len_, *first))
397     Возвращает first
398 Возвращает last
```

<a id="sym-1767125"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 409 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator ==(basic_string_view<charT,traits> x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 409–413

```
411 Если (x.size () != y.size ())
411   Возвращает false
412 Возвращает x.compare(y) == 0
```

<a id="sym-1767126"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 417 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator !=(basic_string_view<charT,traits> x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 417–421

```
419 Если ( x.size () != y.size ())
419   Возвращает true
420 Возвращает x.compare(y) != 0
```

<a id="sym-1767127"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 425 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <(basic_string_view<charT,traits> x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 425–428

```
427 Возвращает x.compare(y) < 0
```

<a id="sym-1767128"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 432 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >(basic_string_view<charT,traits> x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 432–435

```
434 Возвращает x.compare(y) > 0
```

<a id="sym-1767129"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 439 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <=(basic_string_view<charT,traits> x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 439–442

```
441 Возвращает x.compare(y) <= 0
```

<a id="sym-1767130"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 446 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >=(basic_string_view<charT,traits> x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 446–449

```
448 Возвращает x.compare(y) >= 0
```

<a id="sym-1767131"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 453 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator ==(basic_string_view<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

Границы Ctags · строки 453–456

```
455 Возвращает x == basic_string_view<charT, traits>(y)
```

<a id="sym-1767132"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 459 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator ==(const std::basic_string<charT,traits,Allocator> & x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 459–462

```
461 Возвращает basic_string_view<charT, traits>(x) == y
```

<a id="sym-1767133"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 465 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator ==(basic_string_view<charT,traits> x,const charT * y)
```

Границы Ctags · строки 465–468

```
467 Возвращает x == basic_string_view<charT, traits>(y)
```

<a id="sym-1767134"></a>

## boost::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 471 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator ==(const charT * x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 471–474

```
473 Возвращает basic_string_view<charT, traits>(x) == y
```

<a id="sym-1767135"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 477 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator !=(basic_string_view<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

Границы Ctags · строки 477–480

```
479 Возвращает x != basic_string_view<charT, traits>(y)
```

<a id="sym-1767136"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 483 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator !=(const std::basic_string<charT,traits,Allocator> & x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 483–486

```
485 Возвращает basic_string_view<charT, traits>(x) != y
```

<a id="sym-1767137"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 489 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator !=(basic_string_view<charT,traits> x,const charT * y)
```

Границы Ctags · строки 489–492

```
491 Возвращает x != basic_string_view<charT, traits>(y)
```

<a id="sym-1767138"></a>

## boost::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 495 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator !=(const charT * x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 495–498

```
497 Возвращает basic_string_view<charT, traits>(x) != y
```

<a id="sym-1767139"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 501 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <(basic_string_view<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

Границы Ctags · строки 501–504

```
503 Возвращает x < basic_string_view<charT, traits>(y)
```

<a id="sym-1767140"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 507 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <(const std::basic_string<charT,traits,Allocator> & x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 507–510

```
509 Возвращает basic_string_view<charT, traits>(x) < y
```

<a id="sym-1767141"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 513 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <(basic_string_view<charT,traits> x,const charT * y)
```

Границы Ctags · строки 513–516

```
515 Возвращает x < basic_string_view<charT, traits>(y)
```

<a id="sym-1767142"></a>

## boost::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 519 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <(const charT * x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 519–522

```
521 Возвращает basic_string_view<charT, traits>(x) < y
```

<a id="sym-1767143"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 525 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >(basic_string_view<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

Границы Ctags · строки 525–528

```
527 Возвращает x > basic_string_view<charT, traits>(y)
```

<a id="sym-1767144"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 531 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >(const std::basic_string<charT,traits,Allocator> & x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 531–534

```
533 Возвращает basic_string_view<charT, traits>(x) > y
```

<a id="sym-1767145"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 537 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >(basic_string_view<charT,traits> x,const charT * y)
```

Границы Ctags · строки 537–540

```
539 Возвращает x > basic_string_view<charT, traits>(y)
```

<a id="sym-1767146"></a>

## boost::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 543 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >(const charT * x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 543–546

```
545 Возвращает basic_string_view<charT, traits>(x) > y
```

<a id="sym-1767147"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 549 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <=(basic_string_view<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

Границы Ctags · строки 549–552

```
551 Возвращает x <= basic_string_view<charT, traits>(y)
```

<a id="sym-1767148"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 555 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <=(const std::basic_string<charT,traits,Allocator> & x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 555–558

```
557 Возвращает basic_string_view<charT, traits>(x) <= y
```

<a id="sym-1767149"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 561 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <=(basic_string_view<charT,traits> x,const charT * y)
```

Границы Ctags · строки 561–564

```
563 Возвращает x <= basic_string_view<charT, traits>(y)
```

<a id="sym-1767150"></a>

## boost::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 567 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator <=(const charT * x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 567–570

```
569 Возвращает basic_string_view<charT, traits>(x) <= y
```

<a id="sym-1767151"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 573 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >=(basic_string_view<charT,traits> x,const std::basic_string<charT,traits,Allocator> & y)
```

Границы Ctags · строки 573–576

```
575 Возвращает x >= basic_string_view<charT, traits>(y)
```

<a id="sym-1767152"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 579 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >=(const std::basic_string<charT,traits,Allocator> & x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 579–582

```
581 Возвращает basic_string_view<charT, traits>(x) >= y
```

<a id="sym-1767153"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 585 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >=(basic_string_view<charT,traits> x,const charT * y)
```

Границы Ctags · строки 585–588

```
587 Возвращает x >= basic_string_view<charT, traits>(y)
```

<a id="sym-1767154"></a>

## boost::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 591 · function

```
BOOST_CXX14_CONSTEXPR bool boost::operator >=(const charT * x,basic_string_view<charT,traits> y)
```

Границы Ctags · строки 591–594

```
593 Возвращает basic_string_view<charT, traits>(x) >= y
```

<a id="sym-1767155"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 599 · function

```
std::basic_ostream<charT,traits> & boost::operator <<(std::basic_ostream<charT,traits> & os,const basic_string_view<charT,traits> & str)
```

AST · строки 599–602

```
601 Возвращает boost::io::ostream_put(os, str.data(), str.size())
```

<a id="sym-1767156"></a>

## boost::hash_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 676 · prototype

```
std::size_t boost::hash_range(It,It)
```

[Разбор связанной реализации](symbols-1634.md#sym-1633463)

Комментарий исходника

```
Forward declaration of Boost.ContainerHash function
```

<a id="sym-1767157"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/string_view.hpp, строка 679 · function

```
std::size_t boost::hash_value(basic_string_view<charT,traits> s)
```

AST · строки 679–681

```
680 Возвращает boost::hash_range(s.begin(), s.end())
```

<a id="sym-1767158"></a>

## boost::detail::zero_init::zero_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 67 · function

```
boost::detail::zero_init::zero_init()
```

AST · строки 67–69

```
68 Пустое тело функции.
```

<a id="sym-1767159"></a>

## boost::detail::zero_init::zero_init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 71 · function

```
boost::detail::zero_init::zero_init(void * p,std::size_t n)
```

Передаёт управление std::memset с аргументами  p, 0, n . Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает std::memset( p, 0, n )
```

<a id="sym-1767160"></a>

## boost::initialized::initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 92 · function

```
BOOST_GPU_ENABLED boost::initialized::initialized()
```

Границы Ctags · строки 92–98

```
97 Пустое тело функции.
```

<a id="sym-1767161"></a>

## boost::initialized::initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 101 · function

```
BOOST_GPU_ENABLED boost::initialized::initialized(T const & arg)
```

AST · строки 101–103

```
101 Инициализирует — : data_( arg )
102 Пустое тело функции.
```

<a id="sym-1767162"></a>

## boost::initialized::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 106 · function

```
BOOST_GPU_ENABLED T const & boost::initialized::data() const
```

Границы Ctags · строки 106–109

```
108 Возвращает data_
```

<a id="sym-1767163"></a>

## boost::initialized::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 112 · function

```
BOOST_GPU_ENABLED T & boost::initialized::data()
```

Границы Ctags · строки 112–115

```
114 Возвращает data_
```

<a id="sym-1767164"></a>

## boost::initialized::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 118 · function

```
BOOST_GPU_ENABLED void boost::initialized::swap(initialized & arg)
```

AST · строки 118–121

```
120 Вызывает ::boost::core::invoke_swap( this->data(), arg.data() )
```

<a id="sym-1767165"></a>

## boost::initialized::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 124 · function

```
BOOST_GPU_ENABLED boost::initialized::operator T const&() const
```

Границы Ctags · строки 124–127

```
126 Возвращает data_
```

<a id="sym-1767166"></a>

## boost::initialized::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 130 · function

```
BOOST_GPU_ENABLED boost::initialized::operator T&()
```

Границы Ctags · строки 130–133

```
132 Возвращает data_
```

<a id="sym-1767167"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 139 · function

```
BOOST_GPU_ENABLED T const & boost::get(initialized<T> const & x)
```

Возвращает результат x.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 139–142

```
141 Возвращает x.data()
```

<a id="sym-1767168"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 146 · function

```
BOOST_GPU_ENABLED T & boost::get(initialized<T> & x)
```

Возвращает результат x.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 146–149

```
148 Возвращает x.data()
```

<a id="sym-1767169"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 153 · function

```
BOOST_GPU_ENABLED void boost::swap(initialized<T> & lhs,initialized<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает lhs.swap(rhs)
```

<a id="sym-1767170"></a>

## boost::value_initialized::value_initialized

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 169 · function

```
BOOST_GPU_ENABLED boost::value_initialized::value_initialized()
```

AST · строки 169–172

```
170 Инициализирует — : m_data()
172 Пустое тело функции.
```

<a id="sym-1767171"></a>

## boost::value_initialized::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 175 · function

```
BOOST_GPU_ENABLED T const & boost::value_initialized::data() const
```

Возвращает результат m_data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 175–178

```
177 Возвращает m_data.data()
```

<a id="sym-1767172"></a>

## boost::value_initialized::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 181 · function

```
BOOST_GPU_ENABLED T & boost::value_initialized::data()
```

Возвращает результат m_data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 181–184

```
183 Возвращает m_data.data()
```

<a id="sym-1767173"></a>

## boost::value_initialized::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 187 · function

```
BOOST_GPU_ENABLED void boost::value_initialized::swap(value_initialized & arg)
```

Передаёт управление m_data.swap с аргументами arg.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает m_data.swap(arg.m_data)
```

<a id="sym-1767174"></a>

## boost::value_initialized::operator T const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 193 · function

```
BOOST_GPU_ENABLED boost::value_initialized::operator T const&() const
```

Границы Ctags · строки 193–196

```
195 Возвращает m_data
```

<a id="sym-1767175"></a>

## boost::value_initialized::operator T&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 199 · function

```
BOOST_GPU_ENABLED boost::value_initialized::operator T&()
```

Границы Ctags · строки 199–202

```
201 Возвращает m_data
```

<a id="sym-1767176"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 208 · function

```
BOOST_GPU_ENABLED T const & boost::get(value_initialized<T> const & x)
```

Возвращает результат x.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 208–211

```
210 Возвращает x.data()
```

<a id="sym-1767177"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 215 · function

```
BOOST_GPU_ENABLED T & boost::get(value_initialized<T> & x)
```

Возвращает результат x.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 215–218

```
217 Возвращает x.data()
```

<a id="sym-1767178"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 222 · function

```
BOOST_GPU_ENABLED void boost::swap(value_initialized<T> & lhs,value_initialized<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает lhs.swap(rhs)
```

<a id="sym-1767179"></a>

## boost::initialized_value_t::operator T

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/utility/value_init.hpp, строка 232 · function

```
BOOST_GPU_ENABLED boost::initialized_value_t::operator T() const
```

Границы Ctags · строки 232–235

```
234 Возвращает initialized<T>().data()
```

<a id="sym-1767180"></a>

## boost::uuids::basic_random_generator::basic_random_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/basic_random_generator.hpp, строка 36 · function

```
boost::uuids::basic_random_generator::basic_random_generator()
```

AST · строки 36–40

```
36 Инициализирует — : p_( 0 ), g_()
39 Вызывает seed( g_, 0 )
```

<a id="sym-1767181"></a>

## boost::uuids::basic_random_generator::basic_random_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/basic_random_generator.hpp, строка 44 · function

```
boost::uuids::basic_random_generator::basic_random_generator(UniformRandomNumberGenerator & gen)
```

AST · строки 44–46

```
44 Инициализирует — : p_( &gen )
45 Пустое тело функции.
```

<a id="sym-1767182"></a>

## boost::uuids::basic_random_generator::basic_random_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/basic_random_generator.hpp, строка 50 · function

```
boost::uuids::basic_random_generator::basic_random_generator(UniformRandomNumberGenerator * gen)
```

AST · строки 50–53

```
50 Инициализирует — : p_( gen )
52 Вызывает BOOST_ASSERT( gen != 0 )
```

<a id="sym-1767183"></a>

## boost::uuids::basic_random_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/basic_random_generator.hpp, строка 55 · function

```
result_type boost::uuids::basic_random_generator::operator ()()
```

AST · строки 55–79

```
57 Объявляет — UniformRandomNumberGenerator& gen = p_? *p_: g_;
59 Объявляет — std::uniform_int_distribution<std::uint32_t> dist;
61 Объявляет — result_type u;
63 Вызывает detail::store_native_u32( u.data + 0, dist( gen ) )
64 Вызывает detail::store_native_u32( u.data + 4, dist( gen ) )
65 Вызывает detail::store_native_u32( u.data + 8, dist( gen ) )
66 Вызывает detail::store_native_u32( u.data + 12, dist( gen ) )
70 Обновляет *(u.begin() + 8) операцией &= с 0x3F
71 Обновляет *(u.begin() + 8) операцией |= с 0x80
75 Обновляет *(u.begin() + 6) операцией &= с 0x0F
76 Обновляет *(u.begin() + 6) операцией |= с 0x40
78 Возвращает u
```

<a id="sym-1767184"></a>

## boost::uuids::basic_random_generator::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/basic_random_generator.hpp, строка 89 · function

```
void boost::uuids::basic_random_generator::seed(MaybePseudoRandomNumberGenerator & rng,int)
```

AST · строки 89–93

```
91 Объявляет — detail::random_provider seeder;
92 Вызывает rng.seed(seeder)
```

<a id="sym-1767185"></a>

## boost::uuids::basic_random_generator::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/basic_random_generator.hpp, строка 96 · function

```
void boost::uuids::basic_random_generator::seed(MaybePseudoRandomNumberGenerator &,long)
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-1767186"></a>

## boost::uuids::detail::basic_name_generator::basic_name_generator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 40 · function

```
boost::uuids::detail::basic_name_generator::basic_name_generator(uuid const & namespace_uuid)
```

AST · строки 40–42

```
41 Инициализирует — : namespace_uuid_( namespace_uuid )
42 Пустое тело функции.
```

<a id="sym-1767187"></a>

## boost::uuids::detail::basic_name_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 44 · function

```
uuid boost::uuids::detail::basic_name_generator::operator ()(Ch const * name) const
```

AST · строки 44–52

```
46 Объявляет — HashAlgo hash;
48 Вызывает hash.process_bytes( namespace_uuid_.begin(), namespace_uuid_.size() )
49 Вызывает process_characters( hash, name, std::char_traits<Ch>().length( name ) )
51 Возвращает hash_to_uuid( hash )
```

<a id="sym-1767188"></a>

## boost::uuids::detail::basic_name_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 55 · function

```
uuid boost::uuids::detail::basic_name_generator::operator ()(std::basic_string<Ch,Traits,Alloc> const & name) const
```

AST · строки 55–63

```
57 Объявляет — HashAlgo hash;
59 Вызывает hash.process_bytes( namespace_uuid_.begin(), namespace_uuid_.size() )
60 Вызывает process_characters( hash, name.c_str(), name.length() )
62 Возвращает hash_to_uuid( hash )
```

<a id="sym-1767189"></a>

## boost::uuids::detail::basic_name_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 65 · function

```
uuid boost::uuids::detail::basic_name_generator::operator ()(void const * buffer,std::size_t byte_count) const
```

AST · строки 65–73

```
67 Объявляет — HashAlgo hash;
69 Вызывает hash.process_bytes( namespace_uuid_.begin(), namespace_uuid_.size() )
70 Вызывает hash.process_bytes( buffer, byte_count )
72 Возвращает hash_to_uuid( hash )
```

<a id="sym-1767190"></a>

## boost::uuids::detail::basic_name_generator::process_characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 77 · function

```
void boost::uuids::detail::basic_name_generator::process_characters(HashAlgo & hash,char const * p,std::size_t n) const
```

Передаёт управление hash.process_bytes с аргументами  p, n . Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает hash.process_bytes( p, n )
```

<a id="sym-1767191"></a>

## boost::uuids::detail::basic_name_generator::process_characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 85 · function

```
void boost::uuids::detail::basic_name_generator::process_characters(HashAlgo & hash,wchar_t const * p,std::size_t n) const
```

AST · строки 85–103

```
87 Вызывает BOOST_UUID_STATIC_ASSERT( sizeof( std::uint32_t ) >= sizeof( wchar_t ) )
89 Цикл — for( std::size_t i = 0; i < n; ++i)
91   Объявляет — std::uint32_t ch = p[ i ];
93   Объявляет — unsigned char bytes[ 4 ] = { static_cast<unsigned char>( ( ch >> 0 ) & 0xFF ), static_cast<unsigned char>( ( ch >> 8 ) & 0xFF ), static_cast<unsigned char>( ( ch >> 16 ) & 0xFF ), static_cast<unsigned char>( ( ch >> 24 ) & 0xFF ) };
101   Вызывает hash.process_bytes( bytes, 4 )
```

<a id="sym-1767192"></a>

## boost::uuids::detail::basic_name_generator::process_characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 105 · function

```
void boost::uuids::detail::basic_name_generator::process_characters(HashAlgo & hash,char32_t const * p,std::size_t n) const
```

AST · строки 105–111

```
107 Цикл — for( std::size_t i = 0; i < n; ++i)
109   Вызывает process_utf32_codepoint( hash, p[ i ] )
```

<a id="sym-1767193"></a>

## boost::uuids::detail::basic_name_generator::process_characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 113 · function

```
void boost::uuids::detail::basic_name_generator::process_characters(HashAlgo & hash,char16_t const * p,std::size_t n) const
```

AST · строки 113–133

```
115 Цикл — for( std::size_t i = 0; i < n; ++i)
117   Объявляет — char16_t ch = p[ i ];
119   Если ( ch >= 0xD800 && ch <= 0xDBFF && i + 1 < n && p[ i+1 ] >= 0xDC00 && p[ i+1 ] <= 0xDFFF )
121     Объявляет — char16_t ch2 = p[ ++i ];
123     Объявляет — std::uint32_t high = ch - 0xD800;
124     Объявляет — std::uint32_t low = ch2 - 0xDC00;
126     Вызывает process_utf32_codepoint( hash, ( high << 10 ) + low + 0x10000 )
128   Иначе
130     Вызывает process_utf32_codepoint( hash, ch )
```

<a id="sym-1767194"></a>

## boost::uuids::detail::basic_name_generator::process_utf32_codepoint

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 135 · function

```
void boost::uuids::detail::basic_name_generator::process_utf32_codepoint(HashAlgo & hash,std::uint32_t cp) const
```

AST · строки 135–179

```
137 Если ( ( cp >= 0xD800 && cp <= 0xDFFF ) || cp > 0x10FFFF )
139   Записывает в cp значение 0xFFFD
142 Если ( cp < 0x80 )
144   Вызывает hash.process_byte( static_cast<unsigned char>( cp ) )
146 Иначе
146   Если ( cp < 0x800 )
148     Объявляет — unsigned char bytes[ 2 ] = { static_cast<unsigned char>( 0xC0 | (cp >> 6) ), static_cast<unsigned char>( 0x80 | (cp & 0x3F) ) };
154     Вызывает hash.process_bytes( bytes, 2 )
156   Иначе
156     Если ( cp < 0x10000 )
158       Объявляет — unsigned char bytes[ 3 ] = { static_cast<unsigned char>( 0xE0 | (cp >> 12) ), static_cast<unsigned char>( 0x80 | ((cp >> 6) & 0x3F) ), static_cast<unsigned char>( 0x80 | (cp & 0x3F) ) };
165       Вызывает hash.process_bytes( bytes, 3 )
167     Иначе
169       Объявляет — unsigned char bytes[ 4 ] = { static_cast<unsigned char>( 0xF0 | ( cp >> 18 ) ), static_cast<unsigned char>( 0x80 | ((cp >> 12 ) & 0x3F ) ), static_cast<unsigned char>( 0x80 | ((cp >> 6 ) & 0x3F ) ), static_cast<unsigned char>( 0x80 | (cp & 0x3F) ) };
177       Вызывает hash.process_bytes( bytes, 4 )
```

<a id="sym-1767195"></a>

## boost::uuids::detail::basic_name_generator::process_characters

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 183 · function

```
void boost::uuids::detail::basic_name_generator::process_characters(HashAlgo & hash,char8_t const * p,std::size_t n) const
```

Передаёт управление hash.process_bytes с аргументами  p, n . Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает hash.process_bytes( p, n )
```

<a id="sym-1767196"></a>

## boost::uuids::detail::basic_name_generator::hash_to_uuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/basic_name_generator.hpp, строка 190 · function

```
uuid boost::uuids::detail::basic_name_generator::hash_to_uuid(HashAlgo & hash) const
```

AST · строки 190–210

```
192 Объявляет — digest_type digest;
193 Вызывает hash.get_digest(digest)
195 Вызывает BOOST_UUID_STATIC_ASSERT( sizeof(digest_type) >= 16 )
197 Объявляет — uuid u;
198 Вызывает std::memcpy( u.data, digest, 16 )
201 Обновляет *(u.begin()+8) операцией &= с 0x3F
202 Обновляет *(u.begin()+8) операцией |= с 0x80
205 Объявляет — unsigned char hashver = hash.get_version();
206 Обновляет *(u.begin()+6) операцией &= с 0x0F
207 Обновляет *(u.begin()+6) операцией |= с (hashver << 4)
209 Возвращает u
```

<a id="sym-1767197"></a>

## boost::uuids::detail::chacha20_12::rotl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 26 · function

```
std::uint32_t boost::uuids::detail::chacha20_12::rotl(std::uint32_t x,int n)
```

AST · строки 26–29

```
28 Возвращает ( x << n ) | ( x >> (32 - n) )
```

<a id="sym-1767198"></a>

## boost::uuids::detail::chacha20_12::quarter_round

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 31 · function

```
void boost::uuids::detail::chacha20_12::quarter_round(std::uint32_t (& x)[16],int a,int b,int c,int d)
```

AST · строки 31–37

```
33 Обновляет x[ a ] операцией += с x[ b ]
33 Записывает в x[ d ] значение rotl( x[d] ^ x[a], 16 )
34 Обновляет x[ c ] операцией += с x[ d ]
34 Записывает в x[ b ] значение rotl( x[b] ^ x[c], 12 )
35 Обновляет x[ a ] операцией += с x[ b ]
35 Записывает в x[ d ] значение rotl( x[d] ^ x[a], 8 )
36 Обновляет x[ c ] операцией += с x[ d ]
36 Записывает в x[ b ] значение rotl( x[b] ^ x[c], 7 )
```

<a id="sym-1767199"></a>

## boost::uuids::detail::chacha20_12::get_next_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 39 · function

```
void boost::uuids::detail::chacha20_12::get_next_block()
```

AST · строки 39–64

```
41 Цикл — for( int i = 0; i < 16; ++i )
43   Записывает в block_[ i ] значение state_[ i ]
46 Цикл — for( int i = 0; i < 6; ++i )
48   Вызывает quarter_round( block_, 0, 4, 8, 12 )
49   Вызывает quarter_round( block_, 1, 5, 9, 13 )
50   Вызывает quarter_round( block_, 2, 6, 10, 14 )
51   Вызывает quarter_round( block_, 3, 7, 11, 15 )
52   Вызывает quarter_round( block_, 0, 5, 10, 15 )
53   Вызывает quarter_round( block_, 1, 6, 11, 12 )
54   Вызывает quarter_round( block_, 2, 7, 8, 13 )
55   Вызывает quarter_round( block_, 3, 4, 9, 14 )
58 Цикл — for( int i = 0; i < 16; ++i )
60   Обновляет block_[ i ] операцией += с state_[ i ]
63 Если ( ++state_[ 12 ] == 0 )
63   Операция — ++state_[ 13 ]
```

<a id="sym-1767200"></a>

## boost::uuids::detail::chacha20_12::chacha20_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 70 · function

```
boost::uuids::detail::chacha20_12::chacha20_12()
```

AST · строки 70–81

```
70 Инициализирует — : index_( 16 )
72 Записывает в state_[ 0 ] значение 0x61707865
73 Записывает в state_[ 1 ] значение 0x3320646e
74 Записывает в state_[ 2 ] значение 0x79622d32
75 Записывает в state_[ 3 ] значение 0x6b206574
77 Цикл — for( int i = 4; i < 16; ++i )
79   Записывает в state_[ i ] значение 0
```

<a id="sym-1767201"></a>

## boost::uuids::detail::chacha20_12::chacha20_12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 83 · function

```
boost::uuids::detail::chacha20_12::chacha20_12(std::uint32_t const (& key)[8],std::uint32_t const (& nonce)[2])
```

AST · строки 83–100

```
83 Инициализирует — : index_( 16 )
85 Записывает в state_[ 0 ] значение 0x61707865
86 Записывает в state_[ 1 ] значение 0x3320646e
87 Записывает в state_[ 2 ] значение 0x79622d32
88 Записывает в state_[ 3 ] значение 0x6b206574
90 Цикл — for( int i = 0; i < 8; ++i )
92   Записывает в state_[ i + 4 ] значение key[ i ]
95 Записывает в state_[ 12 ] значение 0
96 Записывает в state_[ 13 ] значение 0
98 Записывает в state_[ 14 ] значение nonce[ 0 ]
99 Записывает в state_[ 15 ] значение nonce[ 1 ]
```

<a id="sym-1767202"></a>

## boost::uuids::detail::chacha20_12::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 103 · function

```
void boost::uuids::detail::chacha20_12::seed()
```

AST · строки 103–111

```
105 Записывает в index_ значение 16
107 Цикл — for( int i = 4; i < 16; ++i )
109   Записывает в state_[ i ] значение 0
```

<a id="sym-1767203"></a>

## boost::uuids::detail::chacha20_12::seed

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 113 · function

```
void boost::uuids::detail::chacha20_12::seed(Seq & seq)
```

AST · строки 113–122

```
115 Записывает в index_ значение 16
117 Вызывает seq.generate( state_ + 4, state_ + 16 )
120 Записывает в state_[ 12 ] значение 0
121 Записывает в state_[ 13 ] значение 0
```

<a id="sym-1767204"></a>

## boost::uuids::detail::chacha20_12::perturb

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 126 · function

```
void boost::uuids::detail::chacha20_12::perturb()
```

AST · строки 126–134

```
128 Записывает в index_ значение 16
130 Цикл — for( int i = 12; i < 16; ++i )
132   Операция — ++state_[ i ]
```

<a id="sym-1767205"></a>

## boost::uuids::detail::chacha20_12::min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 136 · function

```
result_type boost::uuids::detail::chacha20_12::min()
```

AST · строки 136–139

```
138 Возвращает std::numeric_limits<result_type>::min()
```

<a id="sym-1767206"></a>

## boost::uuids::detail::chacha20_12::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 141 · function

```
result_type boost::uuids::detail::chacha20_12::max()
```

AST · строки 141–144

```
143 Возвращает std::numeric_limits<result_type>::max()
```

<a id="sym-1767207"></a>

## boost::uuids::detail::chacha20_12::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/chacha20.hpp, строка 146 · function

```
result_type boost::uuids::detail::chacha20_12::operator ()()
```

AST · строки 146–155

```
148 Если ( index_ == 16 )
150   Вызывает get_next_block()
151   Записывает в index_ значение 0
154 Возвращает block_[ index_++ ]
```

<a id="sym-1767208"></a>

## boost::uuids::detail::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 49 · function

```
std::uint16_t boost::uuids::detail::byteswap(std::uint16_t x)
```

Возвращает результат __builtin_bswap16 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает __builtin_bswap16( x )
```

<a id="sym-1767209"></a>

## boost::uuids::detail::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 54 · function

```
std::uint32_t boost::uuids::detail::byteswap(std::uint32_t x)
```

Возвращает результат __builtin_bswap32 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает __builtin_bswap32( x )
```

<a id="sym-1767210"></a>

## boost::uuids::detail::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 59 · function

```
std::uint64_t boost::uuids::detail::byteswap(std::uint64_t x)
```

Возвращает результат __builtin_bswap64 с аргументами  x . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает __builtin_bswap64( x )
```

<a id="sym-1767211"></a>

## boost::uuids::detail::byteswap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 105 · function

```
__uint128_t boost::uuids::detail::byteswap(__uint128_t x)
```

AST · строки 105–108

```
107 Возвращает ( static_cast<__uint128_t>( detail::byteswap( static_cast<std::uint64_t>( x ) ) ) << 64 ) | detail::byteswap( static_cast<std::uint64_t>( x >> 64 ) )
```

<a id="sym-1767212"></a>

## boost::uuids::detail::load_native_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 114 · function

```
std::uint16_t boost::uuids::detail::load_native_u16(void const * p)
```

AST · строки 114–119

```
116 Объявляет — std::uint16_t tmp;
117 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
118 Возвращает tmp
```

<a id="sym-1767213"></a>

## boost::uuids::detail::load_little_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 121 · function

```
std::uint16_t boost::uuids::detail::load_little_u16(void const * p)
```

AST · строки 121–135

```
123 Объявляет — std::uint16_t tmp;
124 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
126 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_LITTLE_ENDIAN
128   Возвращает tmp
130   Ветка препроцессора — #else
132     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767214"></a>

## boost::uuids::detail::load_big_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 137 · function

```
std::uint16_t boost::uuids::detail::load_big_u16(void const * p)
```

AST · строки 137–151

```
139 Объявляет — std::uint16_t tmp;
140 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
142 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_BIG_ENDIAN
144   Возвращает tmp
146   Ветка препроцессора — #else
148     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767215"></a>

## boost::uuids::detail::load_native_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 155 · function

```
std::uint32_t boost::uuids::detail::load_native_u32(void const * p)
```

AST · строки 155–160

```
157 Объявляет — std::uint32_t tmp;
158 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
159 Возвращает tmp
```

<a id="sym-1767216"></a>

## boost::uuids::detail::load_little_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 162 · function

```
std::uint32_t boost::uuids::detail::load_little_u32(void const * p)
```

AST · строки 162–176

```
164 Объявляет — std::uint32_t tmp;
165 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
167 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_LITTLE_ENDIAN
169   Возвращает tmp
171   Ветка препроцессора — #else
173     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767217"></a>

## boost::uuids::detail::load_big_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 178 · function

```
std::uint32_t boost::uuids::detail::load_big_u32(void const * p)
```

AST · строки 178–192

```
180 Объявляет — std::uint32_t tmp;
181 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
183 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_BIG_ENDIAN
185   Возвращает tmp
187   Ветка препроцессора — #else
189     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767218"></a>

## boost::uuids::detail::load_native_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 196 · function

```
std::uint64_t boost::uuids::detail::load_native_u64(void const * p)
```

AST · строки 196–201

```
198 Объявляет — std::uint64_t tmp;
199 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
200 Возвращает tmp
```

<a id="sym-1767219"></a>

## boost::uuids::detail::load_little_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 203 · function

```
std::uint64_t boost::uuids::detail::load_little_u64(void const * p)
```

AST · строки 203–217

```
205 Объявляет — std::uint64_t tmp;
206 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
208 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_LITTLE_ENDIAN
210   Возвращает tmp
212   Ветка препроцессора — #else
214     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767220"></a>

## boost::uuids::detail::load_big_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 219 · function

```
std::uint64_t boost::uuids::detail::load_big_u64(void const * p)
```

AST · строки 219–233

```
221 Объявляет — std::uint64_t tmp;
222 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
224 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_BIG_ENDIAN
226   Возвращает tmp
228   Ветка препроцессора — #else
230     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767221"></a>

## boost::uuids::detail::load_native_u128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 239 · function

```
__uint128_t boost::uuids::detail::load_native_u128(void const * p)
```

AST · строки 239–244

```
241 Объявляет — __uint128_t tmp;
242 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
243 Возвращает tmp
```

<a id="sym-1767222"></a>

## boost::uuids::detail::load_little_u128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 246 · function

```
__uint128_t boost::uuids::detail::load_little_u128(void const * p)
```

AST · строки 246–260

```
248 Объявляет — __uint128_t tmp;
249 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
251 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_LITTLE_ENDIAN
253   Возвращает tmp
255   Ветка препроцессора — #else
257     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767223"></a>

## boost::uuids::detail::load_big_u128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 262 · function

```
__uint128_t boost::uuids::detail::load_big_u128(void const * p)
```

AST · строки 262–276

```
264 Объявляет — __uint128_t tmp;
265 Вызывает std::memcpy( &tmp, p, sizeof( tmp ) )
267 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER == BOOST_UUID_ORDER_BIG_ENDIAN
269   Возвращает tmp
271   Ветка препроцессора — #else
273     Возвращает detail::byteswap( tmp )
```

<a id="sym-1767224"></a>

## boost::uuids::detail::store_native_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 282 · function

```
void boost::uuids::detail::store_native_u16(void * p,std::uint16_t v)
```

AST · строки 282–285

```
284 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767225"></a>

## boost::uuids::detail::store_little_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 287 · function

```
void boost::uuids::detail::store_little_u16(void * p,std::uint16_t v)
```

AST · строки 287–296

```
289 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_LITTLE_ENDIAN
291   Записывает в v значение detail::byteswap( v )
295 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767226"></a>

## boost::uuids::detail::store_big_u16

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 298 · function

```
void boost::uuids::detail::store_big_u16(void * p,std::uint16_t v)
```

AST · строки 298–307

```
300 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_BIG_ENDIAN
302   Записывает в v значение detail::byteswap( v )
306 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767227"></a>

## boost::uuids::detail::store_native_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 311 · function

```
void boost::uuids::detail::store_native_u32(void * p,std::uint32_t v)
```

AST · строки 311–314

```
313 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767228"></a>

## boost::uuids::detail::store_little_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 316 · function

```
void boost::uuids::detail::store_little_u32(void * p,std::uint32_t v)
```

AST · строки 316–325

```
318 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_LITTLE_ENDIAN
320   Записывает в v значение detail::byteswap( v )
324 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767229"></a>

## boost::uuids::detail::store_big_u32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 327 · function

```
void boost::uuids::detail::store_big_u32(void * p,std::uint32_t v)
```

AST · строки 327–336

```
329 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_BIG_ENDIAN
331   Записывает в v значение detail::byteswap( v )
335 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767230"></a>

## boost::uuids::detail::store_native_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 340 · function

```
void boost::uuids::detail::store_native_u64(void * p,std::uint64_t v)
```

AST · строки 340–343

```
342 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767231"></a>

## boost::uuids::detail::store_little_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 345 · function

```
void boost::uuids::detail::store_little_u64(void * p,std::uint64_t v)
```

AST · строки 345–354

```
347 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_LITTLE_ENDIAN
349   Записывает в v значение detail::byteswap( v )
353 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767232"></a>

## boost::uuids::detail::store_big_u64

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 356 · function

```
void boost::uuids::detail::store_big_u64(void * p,std::uint64_t v)
```

AST · строки 356–365

```
358 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_BIG_ENDIAN
360   Записывает в v значение detail::byteswap( v )
364 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767233"></a>

## boost::uuids::detail::store_native_u128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 371 · function

```
void boost::uuids::detail::store_native_u128(void * p,__uint128_t v)
```

AST · строки 371–374

```
373 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767234"></a>

## boost::uuids::detail::store_little_u128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 376 · function

```
void boost::uuids::detail::store_little_u128(void * p,__uint128_t v)
```

AST · строки 376–385

```
378 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_LITTLE_ENDIAN
380   Записывает в v значение detail::byteswap( v )
384 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767235"></a>

## boost::uuids::detail::store_big_u128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/endian.hpp, строка 387 · function

```
void boost::uuids::detail::store_big_u128(void * p,__uint128_t v)
```

AST · строки 387–396

```
389 Ветка препроцессора — #if BOOST_UUID_BYTE_ORDER != BOOST_UUID_ORDER_BIG_ENDIAN
391   Записывает в v значение detail::byteswap( v )
395 Вызывает std::memcpy( p, &v, sizeof( v ) )
```

<a id="sym-1767236"></a>

## boost::uuids::detail::hash_mix_mx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/hash_mix.hpp, строка 22 · function

```
std::uint64_t boost::uuids::detail::hash_mix_mx(std::uint64_t x)
```

AST · строки 22–27

```
24 Обновляет x операцией *= с 0xD96AAA55
25 Обновляет x операцией ^= с x >> 16
26 Возвращает x
```

<a id="sym-1767237"></a>

## boost::uuids::detail::hash_mix_fmx

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/hash_mix.hpp, строка 32 · function

```
std::uint64_t boost::uuids::detail::hash_mix_fmx(std::uint64_t x)
```

AST · строки 32–37

```
34 Обновляет x операцией *= с 0x7DF954AB
35 Обновляет x операцией ^= с x >> 16
36 Возвращает x
```

<a id="sym-1767238"></a>

## boost::uuids::detail::md5::md5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 43 · function

```
boost::uuids::detail::md5::md5()
```

Передаёт управление MD5_Init с аргументами &ctx_. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает MD5_Init(&ctx_)
```

<a id="sym-1767239"></a>

## boost::uuids::detail::md5::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 48 · function

```
void boost::uuids::detail::md5::process_byte(unsigned char byte)
```

Передаёт управление MD5_Update с аргументами &ctx_, &byte, 1. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает MD5_Update(&ctx_, &byte, 1)
```

<a id="sym-1767240"></a>

## boost::uuids::detail::md5::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 53 · function

```
void boost::uuids::detail::md5::process_bytes(void const * buffer,std::size_t byte_count)
```

AST · строки 53–56

```
55 Вызывает MD5_Update(&ctx_, buffer, detail::numeric_cast<unsigned long>(byte_count))
```

<a id="sym-1767241"></a>

## boost::uuids::detail::md5::get_digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 58 · function

```
void boost::uuids::detail::md5::get_digest(digest_type & digest)
```

Передаёт управление MD5_Final с аргументами digest, &ctx_. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает MD5_Final(digest, &ctx_)
```

<a id="sym-1767242"></a>

## boost::uuids::detail::md5::get_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 63 · function

```
unsigned char boost::uuids::detail::md5::get_version() const
```

AST · строки 63–67

```
66 Возвращает uuid::version_name_based_md5
```

<a id="sym-1767243"></a>

## boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_F

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 88 · function

```
BOOST_FORCEINLINE MD5_u32plus boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_F(MD5_u32plus x,MD5_u32plus y,MD5_u32plus z)
```

AST · строки 88–88

```
88 Возвращает ((z) ^ ((x) & ((y) ^ (z))))
```

<a id="sym-1767244"></a>

## boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_G

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 89 · function

```
BOOST_FORCEINLINE MD5_u32plus boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_G(MD5_u32plus x,MD5_u32plus y,MD5_u32plus z)
```

AST · строки 89–89

```
89 Возвращает ((y) ^ ((z) & ((x) ^ (y))))
```

<a id="sym-1767245"></a>

## boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_H

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 90 · function

```
BOOST_FORCEINLINE MD5_u32plus boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_H(MD5_u32plus x,MD5_u32plus y,MD5_u32plus z)
```

AST · строки 90–90

```
90 Возвращает (((x) ^ (y)) ^ (z))
```

<a id="sym-1767246"></a>

## boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_H2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 91 · function

```
BOOST_FORCEINLINE MD5_u32plus boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_H2(MD5_u32plus x,MD5_u32plus y,MD5_u32plus z)
```

AST · строки 91–91

```
91 Возвращает ((x) ^ ((y) ^ (z)))
```

<a id="sym-1767247"></a>

## boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_I

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 92 · function

```
BOOST_FORCEINLINE MD5_u32plus boost::uuids::detail::md5::BOOST_UUID_DETAIL_MD5_I(MD5_u32plus x,MD5_u32plus y,MD5_u32plus z)
```

AST · строки 92–92

```
92 Возвращает ((y) ^ ((x) | ~(z)))
```

<a id="sym-1767248"></a>

## boost::uuids::detail::md5::body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 137 · function

```
const void * boost::uuids::detail::md5::body(MD5_CTX * ctx,const void * data,unsigned long size)
```

AST с фрагментами · строки 137–242

```
139 Объявляет — const unsigned char *ptr;
140 Объявляет — MD5_u32plus a, b, c, d;
141 Объявляет — MD5_u32plus saved_a, saved_b, saved_c, saved_d;
143 Записывает в ptr значение (const unsigned char *)data
145 Записывает в a значение ctx->a
146 Записывает в b значение ctx->b
147 Записывает в c значение ctx->c
148 Записывает в d значение ctx->d
150 Тело цикла — do
151   Записывает в saved_a значение a
152   Записывает в saved_b значение b
153   Записывает в saved_c значение c
154   Записывает в saved_d значение d
157   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, a, b, c, d, BOOST_UUID_DETAIL_MD5_SET(0), 0xd76aa478, 7)
158   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, d, a, b, c, BOOST_UUID_DETAIL_MD5_SET(1), 0xe8c7b756, 12)
159   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, c, d, a, b, BOOST_UUID_DETAIL_MD5_SET(2), 0x242070db, 17)
160   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, b, c, d, a, BOOST_UUID_DETAIL_MD5_SET(3), 0xc1bdceee, 22)
161   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, a, b, c, d, BOOST_UUID_DETAIL_MD5_SET(4), 0xf57c0faf, 7)
162   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, d, a, b, c, BOOST_UUID_DETAIL_MD5_SET(5), 0x4787c62a, 12)
163   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, c, d, a, b, BOOST_UUID_DETAIL_MD5_SET(6), 0xa8304613, 17)
164   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, b, c, d, a, BOOST_UUID_DETAIL_MD5_SET(7), 0xfd469501, 22)
165   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, a, b, c, d, BOOST_UUID_DETAIL_MD5_SET(8), 0x698098d8, 7)
166   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, d, a, b, c, BOOST_UUID_DETAIL_MD5_SET(9), 0x8b44f7af, 12)
167   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, c, d, a, b, BOOST_UUID_DETAIL_MD5_SET(10), 0xffff5bb1, 17)
168   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, b, c, d, a, BOOST_UUID_DETAIL_MD5_SET(11), 0x895cd7be, 22)
169   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, a, b, c, d, BOOST_UUID_DETAIL_MD5_SET(12), 0x6b901122, 7)
170   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, d, a, b, c, BOOST_UUID_DETAIL_MD5_SET(13), 0xfd987193, 12)
171   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, c, d, a, b, BOOST_UUID_DETAIL_MD5_SET(14), 0xa679438e, 17)
172   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_F, b, c, d, a, BOOST_UUID_DETAIL_MD5_SET(15), 0x49b40821, 22)
175   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(1), 0xf61e2562, 5)
176   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(6), 0xc040b340, 9)
177   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(11), 0x265e5a51, 14)
178   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(0), 0xe9b6c7aa, 20)
179   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(5), 0xd62f105d, 5)
180   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(10), 0x02441453, 9)
181   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(15), 0xd8a1e681, 14)
182   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(4), 0xe7d3fbc8, 20)
183   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(9), 0x21e1cde6, 5)
184   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(14), 0xc33707d6, 9)
185   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(3), 0xf4d50d87, 14)
186   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(8), 0x455a14ed, 20)
187   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(13), 0xa9e3e905, 5)
188   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(2), 0xfcefa3f8, 9)
189   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(7), 0x676f02d9, 14)
190   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_G, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(12), 0x8d2a4c8a, 20)
193   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(5), 0xfffa3942, 4)
194   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(8), 0x8771f681, 11)
195   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(11), 0x6d9d6122, 16)
196   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(14), 0xfde5380c, 23)
197   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(1), 0xa4beea44, 4)
198   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(4), 0x4bdecfa9, 11)
199   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(7), 0xf6bb4b60, 16)
200   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(10), 0xbebfbc70, 23)
201   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(13), 0x289b7ec6, 4)
202   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(0), 0xeaa127fa, 11)
203   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(3), 0xd4ef3085, 16)
204   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(6), 0x04881d05, 23)
205   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(9), 0xd9d4d039, 4)
206   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(12), 0xe6db99e5, 11)
207   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(15), 0x1fa27cf8, 16)
208   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_H2, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(2), 0xc4ac5665, 23)
211   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(0), 0xf4292244, 6)
212   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(7), 0x432aff97, 10)
213   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(14), 0xab9423a7, 15)
214   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(5), 0xfc93a039, 21)
215   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(12), 0x655b59c3, 6)
216   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(3), 0x8f0ccc92, 10)
217   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(10), 0xffeff47d, 15)
218   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(1), 0x85845dd1, 21)
219   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(8), 0x6fa87e4f, 6)
220   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(15), 0xfe2ce6e0, 10)
221   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(6), 0xa3014314, 15)
222   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(13), 0x4e0811a1, 21)
223   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, a, b, c, d, BOOST_UUID_DETAIL_MD5_GET(4), 0xf7537e82, 6)
224   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, d, a, b, c, BOOST_UUID_DETAIL_MD5_GET(11), 0xbd3af235, 10)
225   Вызывает BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, c, d, a, b, BOOST_UUID_DETAIL_MD5_GET(2), 0x2ad7d2bb, 15)
226   Обновляет BOOST_UUID_DETAIL_MD5_STEP(BOOST_UUID_DETAIL_MD5_I, b, c, d, a, BOOST_UUID_DETAIL_MD5_GET(9), 0xeb86d391, 21) операцией a += с saved_a
229   Обновляет b операцией += с saved_b
230   Обновляет c операцией += с saved_c
231   Обновляет d операцией += с saved_d
233   Обновляет ptr операцией += с 64
150 Условие продолжения — (size -= 64)
236 Записывает в ctx->a значение a
237 Записывает в ctx->b значение b
238 Записывает в ctx->c значение c
239 Записывает в ctx->d значение d
241 Возвращает ptr
```

<a id="sym-1767249"></a>

## boost::uuids::detail::md5::MD5_Init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 244 · function

```
void boost::uuids::detail::md5::MD5_Init(MD5_CTX * ctx)
```

AST · строки 244–253

```
246 Записывает в ctx->a значение 0x67452301
247 Записывает в ctx->b значение 0xefcdab89
248 Записывает в ctx->c значение 0x98badcfe
249 Записывает в ctx->d значение 0x10325476
251 Записывает в ctx->lo значение 0
252 Записывает в ctx->hi значение 0
```

<a id="sym-1767250"></a>

## boost::uuids::detail::md5::MD5_Update

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 255 · function

```
void boost::uuids::detail::md5::MD5_Update(MD5_CTX * ctx,const void * data,unsigned long size)
```

AST · строки 255–287

```
257 Объявляет — MD5_u32plus saved_lo;
258 Объявляет — unsigned long used, available;
260 Записывает в saved_lo значение ctx->lo
261 Если ((ctx->lo = (saved_lo + size) & 0x1fffffff) < saved_lo)
262   Операция — ctx->hi++
263 Обновляет ctx->hi операцией += с size >> 29
265 Записывает в used значение saved_lo & 0x3f
267 Если (used)
268   Записывает в available значение 64 - used
270   Если (size < available)
271     Вызывает memcpy(&ctx->buffer[used], data, size)
272     Завершает вызов без значения
275   Вызывает memcpy(&ctx->buffer[used], data, available)
276   Записывает в data значение (const unsigned char *)data + available
277   Обновляет size операцией -= с available
278   Вызывает body(ctx, ctx->buffer, 64)
281 Если (size >= 64)
282   Записывает в data значение body(ctx, data, size & ~(unsigned long)0x3f)
283   Обновляет size операцией &= с 0x3f
286 Вызывает memcpy(ctx->buffer, data, size)
```

<a id="sym-1767251"></a>

## boost::uuids::detail::md5::MD5_Final

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/md5.hpp, строка 295 · function

```
void boost::uuids::detail::md5::MD5_Final(unsigned char * result,MD5_CTX * ctx)
```

AST с фрагментами · строки 295–326

```
297 Объявляет — unsigned long used, available;
299 Записывает в used значение ctx->lo & 0x3f
301 Записывает в ctx->buffer[used++] значение 0x80
303 Записывает в available значение 64 - used
305 Если (available < 8)
306   Вызывает memset(&ctx->buffer[used], 0, available)
307   Вызывает body(ctx, ctx->buffer, 64)
308   Записывает в used значение 0
309   Записывает в available значение 64
312 Вызывает memset(&ctx->buffer[used], 0, available - 8)
314 Обновляет ctx->lo операцией <<= с 3
315 Вызывает BOOST_UUID_DETAIL_MD5_OUT(&ctx->buffer[56], ctx->lo)
316 Вызывает BOOST_UUID_DETAIL_MD5_OUT(&ctx->buffer[60], ctx->hi)
318 Вызывает body(ctx, ctx->buffer, 64)
320 Вызывает BOOST_UUID_DETAIL_MD5_OUT(&result[0], ctx->a)
321 Вызывает BOOST_UUID_DETAIL_MD5_OUT(&result[4], ctx->b)
322 Вызывает BOOST_UUID_DETAIL_MD5_OUT(&result[8], ctx->c)
323 Вызывает BOOST_UUID_DETAIL_MD5_OUT(&result[12], ctx->d)
325 Вызывает memset(ctx, 0, sizeof(*ctx))
```

<a id="sym-1767252"></a>

## boost::uuids::detail::numeric_cast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/numeric_cast.hpp, строка 18 · function

```
T boost::uuids::detail::numeric_cast(U u)
```

AST · строки 18–32

```
20 Вызывает BOOST_UUID_STATIC_ASSERT( std::is_integral<T>::value )
21 Вызывает BOOST_UUID_STATIC_ASSERT( std::is_unsigned<T>::value )
23 Вызывает BOOST_UUID_STATIC_ASSERT( std::is_integral<U>::value )
24 Вызывает BOOST_UUID_STATIC_ASSERT( std::is_unsigned<U>::value )
26 Если ( u > std::numeric_limits<T>::max() )
28   Вызывает BOOST_THROW_EXCEPTION( std::range_error( "Argument to numeric_cast is out of range of destination type" ) )
31 Возвращает static_cast<T>( u )
```

<a id="sym-1767253"></a>

## rand_s

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 19 · prototype

```
int __cdecl rand_s(unsigned int * randomValue)
```

AST файла · строки 19–61

```
22 Операция — namespace uuids { namespace detail { struct random_device { // noncopyable to match std::random_device random_device() = default; random_device( random_device&& ) = delete; random_device& operator=( random_device&& ) = delete; using result_type = unsigned; static constexpr result_type min() { return std::numeric_limits<result_type>::min(); } static constexpr result_type max() { return std::numeric_limits<result_type>::max(); } result_type operator()() { unsigned v; auto r = rand_s( &v ); if( r != 0 ) { BOOST_THROW_EXCEPTION( std::system_error( r, std::generic_category(), "rand_s" ) ); } return v; } }; } // detail }
```

<a id="sym-1767254"></a>

## boost::uuids::detail::random_device::random_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 28 · prototype

```
boost::uuids::detail::random_device::random_device()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767255"></a>

## boost::uuids::detail::random_device::random_device

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 29 · prototype

```
boost::uuids::detail::random_device::random_device(random_device &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1767256"></a>

## boost::uuids::detail::random_device::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 30 · prototype

```
random_device & boost::uuids::detail::random_device::operator =(random_device &&)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1767257"></a>

## boost::uuids::detail::random_device::min

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 34 · function

```
result_type boost::uuids::detail::random_device::min()
```

AST · строки 34–37

```
36 Возвращает std::numeric_limits<result_type>::min()
```

<a id="sym-1767258"></a>

## boost::uuids::detail::random_device::max

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 39 · function

```
result_type boost::uuids::detail::random_device::max()
```

AST · строки 39–42

```
41 Возвращает std::numeric_limits<result_type>::max()
```

<a id="sym-1767259"></a>

## boost::uuids::detail::random_device::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_device.hpp, строка 44 · function

```
result_type boost::uuids::detail::random_device::operator ()()
```

AST · строки 44–56

```
46 Объявляет — unsigned v;
48 Объявляет — auto r = rand_s( &v );
50 Если ( r != 0 )
52   Вызывает BOOST_THROW_EXCEPTION( std::system_error( r, std::generic_category(), "rand_s" ) )
55 Возвращает v
```

<a id="sym-1767260"></a>

## boost::uuids::detail::random_provider::random_provider

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_provider.hpp, строка 27 · prototype

```
boost::uuids::detail::random_provider::random_provider()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767261"></a>

## boost::uuids::detail::random_provider::generate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_provider.hpp, строка 33 · function

```
void boost::uuids::detail::random_provider::generate(Iter first,Iter last)
```

AST · строки 33–41

```
35 Объявляет — std::uniform_int_distribution<std::uint32_t> dist;
37 Цикл — for( ; first != last; ++first )
39   Записывает в *first значение dist( dev_ )
```

<a id="sym-1767262"></a>

## boost::uuids::detail::random_provider::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/random_provider.hpp, строка 43 · function

```
const char * boost::uuids::detail::random_provider::name() const
```

AST · строки 43–46

```
45 Возвращает "std::random_device"
```

<a id="sym-1767263"></a>

## boost::uuids::detail::left_rotate

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 23 · function

```
unsigned int boost::uuids::detail::left_rotate(unsigned int x,std::size_t n)
```

AST · строки 23–26

```
25 Возвращает (x<<n) ^ (x>> (32-n))
```

<a id="sym-1767264"></a>

## boost::uuids::detail::sha1::sha1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 36 · prototype

```
boost::uuids::detail::sha1::sha1()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767273)

<a id="sym-1767265"></a>

## boost::uuids::detail::sha1::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 38 · prototype

```
void boost::uuids::detail::sha1::reset()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767274)

<a id="sym-1767266"></a>

## boost::uuids::detail::sha1::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 40 · prototype

```
void boost::uuids::detail::sha1::process_byte(unsigned char byte)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767275)

<a id="sym-1767267"></a>

## boost::uuids::detail::sha1::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 41 · prototype

```
void boost::uuids::detail::sha1::process_block(void const * bytes_begin,void const * bytes_end)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767277)

<a id="sym-1767268"></a>

## boost::uuids::detail::sha1::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 42 · prototype

```
void boost::uuids::detail::sha1::process_bytes(void const * buffer,std::size_t byte_count)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767278)

<a id="sym-1767269"></a>

## boost::uuids::detail::sha1::get_digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 44 · prototype

```
void boost::uuids::detail::sha1::get_digest(digest_type & digest)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767281)

<a id="sym-1767270"></a>

## boost::uuids::detail::sha1::get_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 45 · prototype

```
unsigned char boost::uuids::detail::sha1::get_version() const
```

[Разбор связанной реализации](symbols-1768.md#sym-1767280)

<a id="sym-1767271"></a>

## boost::uuids::detail::sha1::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 49 · prototype

```
void boost::uuids::detail::sha1::process_block()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767279)

<a id="sym-1767272"></a>

## boost::uuids::detail::sha1::process_byte_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 50 · prototype

```
void boost::uuids::detail::sha1::process_byte_impl(unsigned char byte)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767276)

<a id="sym-1767273"></a>

## boost::uuids::detail::sha1::sha1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 63 · function

```
boost::uuids::detail::sha1::sha1()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает reset()
```

<a id="sym-1767274"></a>

## boost::uuids::detail::sha1::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 68 · function

```
void boost::uuids::detail::sha1::reset()
```

AST · строки 68–79

```
70 Записывает в h_[0] значение 0x67452301
71 Записывает в h_[1] значение 0xEFCDAB89
72 Записывает в h_[2] значение 0x98BADCFE
73 Записывает в h_[3] значение 0x10325476
74 Записывает в h_[4] значение 0xC3D2E1F0
76 Записывает в block_byte_index_ значение 0
77 Записывает в bit_count_low значение 0
78 Записывает в bit_count_high значение 0
```

<a id="sym-1767275"></a>

## boost::uuids::detail::sha1::process_byte

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 81 · function

```
void boost::uuids::detail::sha1::process_byte(unsigned char byte)
```

AST · строки 81–94

```
83 Вызывает process_byte_impl(byte)
88 Если (bit_count_low < 0xFFFFFFF8)
89   Обновляет bit_count_low операцией += с 8
90 Иначе
91   Записывает в bit_count_low значение 0
92   Операция — ++bit_count_high
```

<a id="sym-1767276"></a>

## boost::uuids::detail::sha1::process_byte_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 96 · function

```
void boost::uuids::detail::sha1::process_byte_impl(unsigned char byte)
```

AST · строки 96–104

```
98 Записывает в block_[block_byte_index_++] значение byte
100 Если (block_byte_index_ == 64)
101   Записывает в block_byte_index_ значение 0
102   Вызывает process_block()
```

<a id="sym-1767277"></a>

## boost::uuids::detail::sha1::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 106 · function

```
void boost::uuids::detail::sha1::process_block(void const * bytes_begin,void const * bytes_end)
```

AST · строки 106–113

```
108 Объявляет — unsigned char const* begin = static_cast<unsigned char const*>(bytes_begin);
109 Объявляет — unsigned char const* end = static_cast<unsigned char const*>(bytes_end);
110 Цикл — for(; begin != end; ++begin)
111   Вызывает process_byte(*begin)
```

<a id="sym-1767278"></a>

## boost::uuids::detail::sha1::process_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 115 · function

```
void boost::uuids::detail::sha1::process_bytes(void const * buffer,std::size_t byte_count)
```

AST · строки 115–119

```
117 Объявляет — unsigned char const* b = static_cast<unsigned char const*>(buffer);
118 Вызывает process_block(b, b+byte_count)
```

<a id="sym-1767279"></a>

## boost::uuids::detail::sha1::process_block

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 121 · function

```
void boost::uuids::detail::sha1::process_block()
```

AST · строки 121–171

```
123 Объявляет — unsigned int w[80];
124 Цикл — for (std::size_t i=0; i<16; ++i)
125   Записывает в w[i] значение (block_[i*4 + 0] << 24)
126   Обновляет w[i] операцией |= с (block_[i*4 + 1] << 16)
127   Обновляет w[i] операцией |= с (block_[i*4 + 2] << 8)
128   Обновляет w[i] операцией |= с (block_[i*4 + 3])
130 Цикл — for (std::size_t i=16; i<80; ++i)
131   Записывает в w[i] значение left_rotate((w[i-3] ^ w[i-8] ^ w[i-14] ^ w[i-16]), 1)
134 Объявляет — unsigned int a = h_[0];
135 Объявляет — unsigned int b = h_[1];
136 Объявляет — unsigned int c = h_[2];
137 Объявляет — unsigned int d = h_[3];
138 Объявляет — unsigned int e = h_[4];
140 Цикл — for (std::size_t i=0; i<80; ++i)
141   Объявляет — unsigned int f;
142   Объявляет — unsigned int k;
144   Если (i<20)
145     Записывает в f значение (b & c) | (~b & d)
146     Записывает в k значение 0x5A827999
147   Иначе
147     Если (i<40)
148       Записывает в f значение b ^ c ^ d
149       Записывает в k значение 0x6ED9EBA1
150     Иначе
150       Если (i<60)
151         Записывает в f значение (b & c) | (b & d) | (c & d)
152         Записывает в k значение 0x8F1BBCDC
153       Иначе
154         Записывает в f значение b ^ c ^ d
155         Записывает в k значение 0xCA62C1D6
158   Объявляет — unsigned temp = left_rotate(a, 5) + f + e + k + w[i];
159   Записывает в e значение d
160   Записывает в d значение c
161   Записывает в c значение left_rotate(b, 30)
162   Записывает в b значение a
163   Записывает в a значение temp
166 Обновляет h_[0] операцией += с a
167 Обновляет h_[1] операцией += с b
168 Обновляет h_[2] операцией += с c
169 Обновляет h_[3] операцией += с d
170 Обновляет h_[4] операцией += с e
```

<a id="sym-1767280"></a>

## boost::uuids::detail::sha1::get_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 173 · function

```
unsigned char boost::uuids::detail::sha1::get_version() const
```

AST · строки 173–177

```
176 Возвращает uuid::version_name_based_sha1
```

<a id="sym-1767281"></a>

## boost::uuids::detail::sha1::get_digest

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/sha1.hpp, строка 179 · function

```
void boost::uuids::detail::sha1::get_digest(digest_type & digest)
```

AST · строки 179–220

```
182 Вызывает process_byte_impl(0x80)
187 Если (block_byte_index_ > 56)
189   Цикл с условием — while (block_byte_index_ != 0)
190     Вызывает process_byte_impl(0)
194   Цикл с условием — while (block_byte_index_ < 56)
195     Вызывает process_byte_impl(0)
197 Иначе
198   Цикл с условием — while (block_byte_index_ < 56)
199     Вызывает process_byte_impl(0)
205 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_high>>24) & 0xFF) )
206 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_high>>16) & 0xFF) )
207 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_high>>8 ) & 0xFF) )
208 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_high) & 0xFF) )
209 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_low>>24) & 0xFF) )
210 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_low>>16) & 0xFF) )
211 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_low>>8 ) & 0xFF) )
212 Вызывает process_byte_impl( static_cast<unsigned char>((bit_count_low) & 0xFF) )
215 Вызывает detail::store_big_u32( digest + 0, h_[0] )
216 Вызывает detail::store_big_u32( digest + 4, h_[1] )
217 Вызывает detail::store_big_u32( digest + 8, h_[2] )
218 Вызывает detail::store_big_u32( digest + 12, h_[3] )
219 Вызывает detail::store_big_u32( digest + 16, h_[4] )
```

<a id="sym-1767282"></a>

## boost::uuids::detail::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/to_chars.hpp, строка 15 · function

```
char const * boost::uuids::detail::digits(char const *)
```

AST · строки 15–18

```
17 Возвращает "0123456789abcdef-"
```

<a id="sym-1767283"></a>

## boost::uuids::detail::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/to_chars.hpp, строка 20 · function

```
wchar_t const * boost::uuids::detail::digits(wchar_t const *)
```

AST · строки 20–23

```
22 Возвращает L"0123456789abcdef-"
```

<a id="sym-1767284"></a>

## boost::uuids::detail::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/to_chars.hpp, строка 25 · function

```
char16_t const * boost::uuids::detail::digits(char16_t const *)
```

AST · строки 25–28

```
27 Возвращает u"0123456789abcdef-"
```

<a id="sym-1767285"></a>

## boost::uuids::detail::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/to_chars.hpp, строка 30 · function

```
char32_t const * boost::uuids::detail::digits(char32_t const *)
```

AST · строки 30–33

```
32 Возвращает U"0123456789abcdef-"
```

<a id="sym-1767286"></a>

## boost::uuids::detail::digits

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/to_chars.hpp, строка 37 · function

```
char8_t const * boost::uuids::detail::digits(char8_t const *)
```

AST · строки 37–40

```
39 Возвращает u8"0123456789abcdef-"
```

<a id="sym-1767287"></a>

## boost::uuids::detail::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/to_chars.hpp, строка 44 · function

```
Ch * boost::uuids::detail::to_chars(uuid const & u,Ch * out)
```

AST · строки 44–62

```
46 Объявляет — constexpr Ch const* p = digits( static_cast<Ch const*>( nullptr ) );
48 Цикл — for( std::size_t i = 0; i < 16; ++i )
50   Объявляет — std::uint8_t ch = u.data()[ i ];
52   Записывает в *out++ значение p[ (ch >> 4) & 0x0F ]
53   Записывает в *out++ значение p[ ch & 0x0F ]
55   Если ( i == 3 || i == 5 || i == 7 || i == 9 )
57     Записывает в *out++ значение p[ 16 ]
61 Возвращает out
```

<a id="sym-1767288"></a>

## boost::uuids::uuid::is_nil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_generic.ipp, строка 21 · function

```
bool boost::uuids::uuid::is_nil() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_GENERIC_IPP_INCLUDED
```

AST · строки 21–27

```
23 Объявляет — std::uint64_t v = detail::load_native_u64( this->data + 0 );
24 Объявляет — std::uint64_t w = detail::load_native_u64( this->data + 8 );
26 Возвращает v == 0 && w == 0
```

<a id="sym-1767289"></a>

## boost::uuids::uuid::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_generic.ipp, строка 29 · function

```
void boost::uuids::uuid::swap(uuid & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_GENERIC_IPP_INCLUDED
```

AST · строки 29–42

```
31 Объявляет — std::uint64_t v1 = detail::load_native_u64( this->data + 0 );
32 Объявляет — std::uint64_t w1 = detail::load_native_u64( this->data + 8 );
34 Объявляет — std::uint64_t v2 = detail::load_native_u64( rhs.data + 0 );
35 Объявляет — std::uint64_t w2 = detail::load_native_u64( rhs.data + 8 );
37 Вызывает detail::store_native_u64( this->data + 0, v2 )
38 Вызывает detail::store_native_u64( this->data + 8, w2 )
40 Вызывает detail::store_native_u64( rhs.data + 0, v1 )
41 Вызывает detail::store_native_u64( rhs.data + 8, w1 )
```

<a id="sym-1767290"></a>

## boost::uuids::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_generic.ipp, строка 44 · function

```
bool boost::uuids::operator ==(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_GENERIC_IPP_INCLUDED
```

AST · строки 44–53

```
46 Объявляет — std::uint64_t v1 = detail::load_native_u64( lhs.data + 0 );
47 Объявляет — std::uint64_t w1 = detail::load_native_u64( lhs.data + 8 );
49 Объявляет — std::uint64_t v2 = detail::load_native_u64( rhs.data + 0 );
50 Объявляет — std::uint64_t w2 = detail::load_native_u64( rhs.data + 8 );
52 Возвращает v1 == v2 && w1 == w2
```

<a id="sym-1767291"></a>

## boost::uuids::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_generic.ipp, строка 55 · function

```
bool boost::uuids::operator <(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_GENERIC_IPP_INCLUDED
```

AST · строки 55–64

```
57 Объявляет — std::uint64_t v1 = detail::load_big_u64( lhs.data + 0 );
58 Объявляет — std::uint64_t w1 = detail::load_big_u64( lhs.data + 8 );
60 Объявляет — std::uint64_t v2 = detail::load_big_u64( rhs.data + 0 );
61 Объявляет — std::uint64_t w2 = detail::load_big_u64( rhs.data + 8 );
63 Возвращает v1 < v2 || ( !( v2 < v1 ) && w1 < w2 )
```

<a id="sym-1767292"></a>

## boost::uuids::operator <=>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_generic.ipp, строка 68 · function

```
std::strong_ordering boost::uuids::operator <=>(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_GENERIC_IPP_INCLUDED
#if defined(BOOST_UUID_HAS_THREE_WAY_COMPARISON)
```

AST · строки 68–80

```
70 Объявляет — std::uint64_t v1 = detail::load_big_u64( lhs.data + 0 );
71 Объявляет — std::uint64_t w1 = detail::load_big_u64( lhs.data + 8 );
73 Объявляет — std::uint64_t v2 = detail::load_big_u64( rhs.data + 0 );
74 Объявляет — std::uint64_t w2 = detail::load_big_u64( rhs.data + 8 );
76 Если ( v1 < v2 )
76   Возвращает std::strong_ordering::less
77 Если ( v1 > v2 )
77   Возвращает std::strong_ordering::greater
79 Возвращает w1 <=> w2
```

<a id="sym-1767293"></a>

## boost::uuids::uuid::is_nil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_uint128.ipp, строка 20 · function

```
bool boost::uuids::uuid::is_nil() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_UINT128_IPP_INCLUDED
```

AST · строки 20–24

```
22 Объявляет — __uint128_t v = detail::load_native_u128( this->data );
23 Возвращает v == 0
```

<a id="sym-1767294"></a>

## boost::uuids::uuid::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_uint128.ipp, строка 26 · function

```
void boost::uuids::uuid::swap(uuid & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_UINT128_IPP_INCLUDED
```

AST · строки 26–33

```
28 Объявляет — __uint128_t v1 = detail::load_native_u128( this->data );
29 Объявляет — __uint128_t v2 = detail::load_native_u128( rhs.data );
31 Вызывает detail::store_native_u128( this->data, v2 )
32 Вызывает detail::store_native_u128( rhs.data, v1 )
```

<a id="sym-1767295"></a>

## boost::uuids::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_uint128.ipp, строка 35 · function

```
bool boost::uuids::operator ==(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_UINT128_IPP_INCLUDED
```

AST · строки 35–41

```
37 Объявляет — __uint128_t v1 = detail::load_native_u128( lhs.data );
38 Объявляет — __uint128_t v2 = detail::load_native_u128( rhs.data );
40 Возвращает v1 == v2
```

<a id="sym-1767296"></a>

## boost::uuids::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_uint128.ipp, строка 43 · function

```
bool boost::uuids::operator <(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_UINT128_IPP_INCLUDED
```

AST · строки 43–49

```
45 Объявляет — __uint128_t v1 = detail::load_big_u128( lhs.data );
46 Объявляет — __uint128_t v2 = detail::load_big_u128( rhs.data );
48 Возвращает v1 < v2
```

<a id="sym-1767297"></a>

## boost::uuids::operator <=>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_uint128.ipp, строка 53 · function

```
std::strong_ordering boost::uuids::operator <=>(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_UINT128_IPP_INCLUDED
#if defined(BOOST_UUID_HAS_THREE_WAY_COMPARISON)
```

AST · строки 53–59

```
55 Объявляет — __uint128_t v1 = detail::load_big_u128( lhs.data );
56 Объявляет — __uint128_t v2 = detail::load_big_u128( rhs.data );
58 Возвращает v1 <=> v2
```

<a id="sym-1767298"></a>

## boost::uuids::detail::load_unaligned_si128

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 52 · function

```
BOOST_FORCEINLINE __m128i boost::uuids::detail::load_unaligned_si128(const std::uint8_t * p)
```

AST · строки 52–55

```
54 Возвращает _mm_loadu_si128(reinterpret_cast< const __m128i* >(p))
```

<a id="sym-1767299"></a>

## boost::uuids::detail::compare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 57 · function

```
BOOST_FORCEINLINE void boost::uuids::detail::compare(uuid const & lhs,uuid const & rhs,std::uint32_t & cmp,std::uint32_t & rcmp)
```

AST · строки 57–101

```
59 Объявляет — __m128i mm_left = uuids::detail::load_unaligned_si128(lhs.data);
60 Объявляет — __m128i mm_right = uuids::detail::load_unaligned_si128(rhs.data);
77 Ветка препроцессора — #if defined(BOOST_UUID_USE_AVX10_1)
79   Объявляет — __mmask16 k_cmp = _mm_cmplt_epu8_mask(mm_left, mm_right);
80   Объявляет — __mmask16 k_rcmp = _mm_cmplt_epu8_mask(mm_right, mm_left);
82   Записывает в cmp значение static_cast< std::uint32_t >(_cvtmask16_u32(k_cmp))
83   Записывает в rcmp значение static_cast< std::uint32_t >(_cvtmask16_u32(k_rcmp))
85   Ветка препроцессора — #else // defined(BOOST_UUID_USE_AVX10_1)
87     Объявляет — const __m128i mm_signs_mask = _mm_xor_si128(mm_left, mm_right);
89     Объявляет — __m128i mm_cmp = _mm_cmpgt_epi8(mm_right, mm_left), mm_rcmp = _mm_cmpgt_epi8(mm_left, mm_right);
91     Записывает в mm_cmp значение _mm_xor_si128(mm_signs_mask, mm_cmp)
92     Записывает в mm_rcmp значение _mm_xor_si128(mm_signs_mask, mm_rcmp)
94     Записывает в cmp значение static_cast< std::uint32_t >(_mm_movemask_epi8(mm_cmp))
95     Записывает в rcmp значение static_cast< std::uint32_t >(_mm_movemask_epi8(mm_rcmp))
99 Записывает в cmp значение (cmp - 1u) ^ cmp
100 Записывает в rcmp значение (rcmp - 1u) ^ rcmp
```

<a id="sym-1767300"></a>

## boost::uuids::uuid::is_nil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 105 · function

```
bool boost::uuids::uuid::is_nil() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_X86_IPP_INCLUDED_
```

AST · строки 105–114

```
107 Объявляет — __m128i mm = uuids::detail::load_unaligned_si128(data);
108 Ветка препроцессора — #if defined(BOOST_UUID_USE_SSE41)
109   Возвращает _mm_test_all_zeros(mm, mm) != 0
110   Ветка препроцессора — #else
111     Записывает в mm значение _mm_cmpeq_epi32(mm, _mm_setzero_si128())
112     Возвращает _mm_movemask_epi8(mm) == 0xFFFF
```

<a id="sym-1767301"></a>

## boost::uuids::uuid::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 116 · function

```
void boost::uuids::uuid::swap(uuid & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_X86_IPP_INCLUDED_
```

AST · строки 116–122

```
118 Объявляет — __m128i mm_this = uuids::detail::load_unaligned_si128(data);
119 Объявляет — __m128i mm_rhs = uuids::detail::load_unaligned_si128(rhs.data);
120 Вызывает _mm_storeu_si128(reinterpret_cast< __m128i* >(rhs.data+0), mm_this)
121 Вызывает _mm_storeu_si128(reinterpret_cast< __m128i* >(data+0), mm_rhs)
```

<a id="sym-1767302"></a>

## boost::uuids::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 124 · function

```
bool boost::uuids::operator ==(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_X86_IPP_INCLUDED_
```

AST · строки 124–136

```
126 Объявляет — __m128i mm_left = uuids::detail::load_unaligned_si128(lhs.data);
127 Объявляет — __m128i mm_right = uuids::detail::load_unaligned_si128(rhs.data);
129 Ветка препроцессора — #if defined(BOOST_UUID_USE_SSE41)
130   Объявляет — __m128i mm = _mm_xor_si128(mm_left, mm_right);
131   Возвращает _mm_test_all_zeros(mm, mm) != 0
132   Ветка препроцессора — #else
133     Объявляет — __m128i mm_cmp = _mm_cmpeq_epi32(mm_left, mm_right);
134     Возвращает _mm_movemask_epi8(mm_cmp) == 0xFFFF
```

<a id="sym-1767303"></a>

## boost::uuids::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 138 · function

```
bool boost::uuids::operator <(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_X86_IPP_INCLUDED_
```

AST · строки 138–143

```
140 Объявляет — std::uint32_t cmp, rcmp;
141 Вызывает uuids::detail::compare(lhs, rhs, cmp, rcmp)
142 Возвращает cmp < rcmp
```

<a id="sym-1767304"></a>

## boost::uuids::operator <=>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/detail/uuid_x86.ipp, строка 147 · function

```
std::strong_ordering boost::uuids::operator <=>(uuid const & lhs,uuid const & rhs)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_UUID_DETAIL_UUID_X86_IPP_INCLUDED_
#if defined(BOOST_UUID_HAS_THREE_WAY_COMPARISON)
```

AST · строки 147–152

```
149 Объявляет — std::uint32_t cmp, rcmp;
150 Вызывает uuids::detail::compare(lhs, rhs, cmp, rcmp)
151 Возвращает cmp <=> rcmp
```

<a id="sym-1767305"></a>

## boost::uuids::entropy_error::entropy_error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/entropy_error.hpp, строка 28 · function

```
boost::uuids::entropy_error::entropy_error(std::intmax_t errCode,const std::string & message)
```

AST · строки 28–32

```
29 Инициализирует — : std::runtime_error(message) , m_errcode(errCode)
31 Пустое тело функции.
```

<a id="sym-1767306"></a>

## boost::uuids::entropy_error::errcode

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/entropy_error.hpp, строка 34 · function

```
std::intmax_t boost::uuids::entropy_error::errcode() const
```

AST · строки 34–37

```
36 Возвращает m_errcode
```

<a id="sym-1767307"></a>

## boost::uuids::name_generator_md5::name_generator_md5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/name_generator_md5.hpp, строка 19 · function

```
boost::uuids::name_generator_md5::name_generator_md5(uuid const & namespace_uuid)
```

AST · строки 19–22

```
19 Инициализирует — : detail::basic_name_generator<detail::md5>( namespace_uuid )
21 Пустое тело функции.
```

<a id="sym-1767308"></a>

## boost::uuids::name_generator_sha1::name_generator_sha1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/name_generator_sha1.hpp, строка 20 · function

```
boost::uuids::name_generator_sha1::name_generator_sha1(uuid const & namespace_uuid)
```

AST · строки 20–23

```
20 Инициализирует — : detail::basic_name_generator<detail::sha1>( namespace_uuid )
22 Пустое тело функции.
```

<a id="sym-1767309"></a>

## boost::uuids::ns::dns

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/namespaces.hpp, строка 15 · function

```
uuid boost::uuids::ns::dns()
```

AST · строки 15–21

```
17 Объявляет — uuid result = {{ 0x6b, 0xa7, 0xb8, 0x10, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8 }};
20 Возвращает result
```

<a id="sym-1767310"></a>

## boost::uuids::ns::url

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/namespaces.hpp, строка 23 · function

```
uuid boost::uuids::ns::url()
```

AST · строки 23–29

```
25 Объявляет — uuid result = {{ 0x6b, 0xa7, 0xb8, 0x11, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8 }};
28 Возвращает result
```

<a id="sym-1767311"></a>

## boost::uuids::ns::oid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/namespaces.hpp, строка 31 · function

```
uuid boost::uuids::ns::oid()
```

AST · строки 31–37

```
33 Объявляет — uuid result = {{ 0x6b, 0xa7, 0xb8, 0x12, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8 }};
36 Возвращает result
```

<a id="sym-1767312"></a>

## boost::uuids::ns::x500dn

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/namespaces.hpp, строка 39 · function

```
uuid boost::uuids::ns::x500dn()
```

AST · строки 39–45

```
41 Объявляет — uuid result = {{ 0x6b, 0xa7, 0xb8, 0x14, 0x9d, 0xad, 0x11, 0xd1, 0x80, 0xb4, 0x00, 0xc0, 0x4f, 0xd4, 0x30, 0xc8 }};
44 Возвращает result
```

<a id="sym-1767313"></a>

## boost::uuids::nil_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/nil_generator.hpp, строка 18 · function

```
uuid boost::uuids::nil_generator::operator ()() const
```

AST · строки 18–21

```
20 Возвращает {{}}
```

<a id="sym-1767314"></a>

## boost::uuids::nil_uuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/nil_generator.hpp, строка 24 · function

```
uuid boost::uuids::nil_uuid()
```

AST · строки 24–27

```
26 Возвращает {{}}
```

<a id="sym-1767315"></a>

## boost::uuids::string_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 36 · function

```
uuid boost::uuids::string_generator::operator ()(std::basic_string<Ch,Traits,Alloc> const & s) const
```

AST · строки 36–39

```
38 Возвращает operator()(s.begin(), s.end())
```

<a id="sym-1767316"></a>

## boost::uuids::string_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 41 · function

```
uuid boost::uuids::string_generator::operator ()(char const * s) const
```

AST · строки 41–44

```
43 Возвращает operator()( s, s + std::strlen( s ) )
```

<a id="sym-1767317"></a>

## boost::uuids::string_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 46 · function

```
uuid boost::uuids::string_generator::operator ()(wchar_t const * s) const
```

AST · строки 46–49

```
48 Возвращает operator()( s, s + std::wcslen( s ) )
```

<a id="sym-1767318"></a>

## boost::uuids::string_generator::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 52 · function

```
uuid boost::uuids::string_generator::operator ()(CharIterator begin,CharIterator end) const
```

AST · строки 52–130

```
54 Операция — using char_type = typename std::iterator_traits<CharIterator>::value_type;
56 Объявляет — int ipos = 0;
59 Объявляет — char_type c = get_next_char( begin, end, ipos );
61 Объявляет — bool has_open_brace = is_open_brace( c );
63 Объявляет — char_type open_brace_char = c;
65 Если ( has_open_brace )
67   Записывает в c значение get_next_char( begin, end, ipos )
70 Объявляет — bool has_dashes = false;
72 Объявляет — uuid u;
74 Объявляет — int i = 0;
76 Цикл — for( uuid::iterator it_byte = u.begin(); it_byte != u.end(); ++it_byte, ++i )
78   Если ( it_byte != u.begin() )
80     Записывает в c значение get_next_char( begin, end, ipos )
83   Если ( i == 4 )
85     Записывает в has_dashes значение is_dash( c )
87     Если ( has_dashes )
89       Записывает в c значение get_next_char( begin, end, ipos )
92   Иначе
92     Если ( i == 6 || i == 8 || i == 10 )
95       Если ( has_dashes )
97         Если ( is_dash( c ) )
99           Записывает в c значение get_next_char( begin, end, ipos )
101         Иначе
103           Вызывает throw_invalid( ipos - 1, "dash expected" )
108   Записывает в *it_byte значение get_value( c, ipos - 1 )
110   Записывает в c значение get_next_char( begin, end, ipos )
112   Обновляет *it_byte операцией <<= с 4
113   Обновляет *it_byte операцией |= с get_value( c, ipos - 1 )
117 Если ( has_open_brace )
119   Записывает в c значение get_next_char( begin, end, ipos )
120   Вызывает check_close_brace( c, open_brace_char, ipos - 1 )
124 Если ( begin != end )
126   Вызывает throw_invalid( ipos, "unexpected extra input" )
129 Возвращает u
```

<a id="sym-1767319"></a>

## boost::uuids::string_generator::throw_invalid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 134 · function

```
BOOST_NORETURN void boost::uuids::string_generator::throw_invalid(int ipos,char const * error) const
```

AST · строки 134–140

```
136 Объявляет — char buffer[ 16 ];
137 Вызывает std::snprintf( buffer, sizeof( buffer ), "%d", ipos )
139 Вызывает BOOST_THROW_EXCEPTION( std::runtime_error( std::string( "Invalid UUID string at position " ) + buffer + ": " + error ) )
```

<a id="sym-1767320"></a>

## boost::uuids::string_generator::get_next_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 144 · function

```
std::iterator_traits<CharIterator>::value_type boost::uuids::string_generator::get_next_char(CharIterator & begin,CharIterator end,int & ipos) const
```

AST · строки 144–153

```
146 Если ( begin == end )
148   Вызывает throw_invalid( ipos, "unexpected end of input" )
151 Операция — ++ipos
152 Возвращает *begin++
```

<a id="sym-1767321"></a>

## boost::uuids::string_generator::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 155 · function

```
unsigned char boost::uuids::string_generator::get_value(char c,int ipos) const
```

AST · строки 155–172

```
157 Объявляет — static char const digits_begin[] = "0123456789abcdefABCDEF";
158 Объявляет — static size_t digits_len = (sizeof(digits_begin) / sizeof(char)) - 1;
159 Объявляет — static char const* const digits_end = digits_begin + digits_len;
161 Объявляет — static unsigned char const values[] = { 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,10,11,12,13,14,15 };
164 Объявляет — size_t pos = std::find( digits_begin, digits_end, c ) - digits_begin;
166 Если ( pos >= digits_len )
168   Вызывает throw_invalid( ipos, "hex digit expected" )
171 Возвращает values[ pos ]
```

<a id="sym-1767322"></a>

## boost::uuids::string_generator::get_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 174 · function

```
unsigned char boost::uuids::string_generator::get_value(wchar_t c,int ipos) const
```

AST · строки 174–191

```
176 Объявляет — static wchar_t const digits_begin[] = L"0123456789abcdefABCDEF";
177 Объявляет — static size_t digits_len = (sizeof(digits_begin) / sizeof(wchar_t)) - 1;
178 Объявляет — static wchar_t const* const digits_end = digits_begin + digits_len;
180 Объявляет — static unsigned char const values[] = { 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,10,11,12,13,14,15 };
183 Объявляет — size_t pos = std::find( digits_begin, digits_end, c ) - digits_begin;
185 Если ( pos >= digits_len )
187   Вызывает throw_invalid( ipos, "hex digit expected" )
190 Возвращает values[ pos ]
```

<a id="sym-1767323"></a>

## boost::uuids::string_generator::is_dash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 193 · function

```
bool boost::uuids::string_generator::is_dash(char c) const
```

AST · строки 193–196

```
195 Возвращает c == '-'
```

<a id="sym-1767324"></a>

## boost::uuids::string_generator::is_dash

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 198 · function

```
bool boost::uuids::string_generator::is_dash(wchar_t c) const
```

AST · строки 198–201

```
200 Возвращает c == L'-'
```

<a id="sym-1767325"></a>

## boost::uuids::string_generator::is_open_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 204 · function

```
bool boost::uuids::string_generator::is_open_brace(char c) const
```

AST · строки 204–207

```
206 Возвращает c == '{'
```

<a id="sym-1767326"></a>

## boost::uuids::string_generator::is_open_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 209 · function

```
bool boost::uuids::string_generator::is_open_brace(wchar_t c) const
```

AST · строки 209–212

```
211 Возвращает c == L'{'
```

<a id="sym-1767327"></a>

## boost::uuids::string_generator::check_close_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 214 · function

```
void boost::uuids::string_generator::check_close_brace(char c,char open_brace,int ipos) const
```

AST · строки 214–224

```
216 Если ( open_brace == '{' && c == '}' )
220 Иначе
222   Вызывает throw_invalid( ipos, "closing brace expected" )
```

<a id="sym-1767328"></a>

## boost::uuids::string_generator::check_close_brace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/string_generator.hpp, строка 226 · function

```
void boost::uuids::string_generator::check_close_brace(wchar_t c,wchar_t open_brace,int ipos) const
```

AST · строки 226–236

```
228 Если ( open_brace == L'{' && c == L'}' )
232 Иначе
234   Вызывает throw_invalid( ipos, "closing brace expected" )
```

<a id="sym-1767329"></a>

## boost::uuids::time_generator_v1::time_generator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 67 · prototype

```
boost::uuids::time_generator_v1::time_generator_v1()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767334)

<a id="sym-1767330"></a>

## boost::uuids::time_generator_v1::time_generator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 68 · prototype

```
boost::uuids::time_generator_v1::time_generator_v1(uuid::node_type const & node,state_type const & state)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767335)

<a id="sym-1767331"></a>

## boost::uuids::time_generator_v1::time_generator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 69 · prototype

```
boost::uuids::time_generator_v1::time_generator_v1(uuid::node_type const & node,std::atomic<state_type> & state)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767336)

<a id="sym-1767332"></a>

## boost::uuids::time_generator_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 71 · prototype

```
result_type boost::uuids::time_generator_v1::operator ()()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767338)

<a id="sym-1767333"></a>

## boost::uuids::time_generator_v1::get_new_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 75 · prototype

```
state_type boost::uuids::time_generator_v1::get_new_state(state_type const & oldst)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767337)

<a id="sym-1767334"></a>

## boost::uuids::time_generator_v1::time_generator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 80 · function

```
boost::uuids::time_generator_v1::time_generator_v1()
```

AST · строки 80–95

```
82 Объявляет — detail::random_provider prov;
86 Объявляет — std::uint32_t tmp[ 3 ];
87 Вызывает prov.generate( tmp, tmp + 3 )
89 Вызывает std::memcpy( node_.data(), tmp, node_.size() )
90 Обновляет node_[ 0 ] операцией |= с 0x01
94 Записывает в state_.clock_seq значение static_cast<std::uint16_t>( tmp[ 2 ] & 0x3FFF )
```

<a id="sym-1767335"></a>

## boost::uuids::time_generator_v1::time_generator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 97 · function

```
boost::uuids::time_generator_v1::time_generator_v1(uuid::node_type const & node,state_type const & state)
```

AST · строки 97–99

```
97 Инициализирует — : node_( node ), state_( state )
98 Пустое тело функции.
```

<a id="sym-1767336"></a>

## boost::uuids::time_generator_v1::time_generator_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 101 · function

```
boost::uuids::time_generator_v1::time_generator_v1(uuid::node_type const & node,std::atomic<state_type> & state)
```

AST · строки 101–103

```
101 Инициализирует — : node_( node ), ps_( &state )
102 Пустое тело функции.
```

<a id="sym-1767337"></a>

## boost::uuids::time_generator_v1::get_new_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 107 · function

```
time_generator_v1::state_type boost::uuids::time_generator_v1::get_new_state(state_type const & oldst)
```

AST · строки 107–121

```
109 Объявляет — state_type newst( oldst );
111 Объявляет — std::uint64_t timestamp = uuid_clock::now().time_since_epoch().count();
113 Если ( timestamp <= newst.timestamp )
115   Записывает в newst.clock_seq значение ( newst.clock_seq + 1 ) & 0x3FFF
118 Записывает в newst.timestamp значение timestamp
120 Возвращает newst
```

<a id="sym-1767338"></a>

## boost::uuids::time_generator_v1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v1.hpp, строка 125 · function

```
time_generator_v1::result_type boost::uuids::time_generator_v1::operator ()()
```

AST · строки 125–166

```
127 Если ( ps_ )
129   Объявляет — auto oldst = ps_->load( std::memory_order_relaxed );
131   Цикл — for( ;; )
133     Объявляет — auto newst = get_new_state( oldst );
135     Если ( ps_->compare_exchange_strong( oldst, newst, std::memory_order_relaxed, std::memory_order_relaxed ) )
137       Записывает в state_ значение newst
138       Выходит из ближайшего цикла или switch — break;
142 Иначе
144   Записывает в state_ значение get_new_state( state_ )
147 Объявляет — uuid result;
149 Объявляет — std::uint32_t time_low = static_cast< std::uint32_t >( state_.timestamp );
151 Вызывает detail::store_big_u32( result.data + 0, time_low )
153 Объявляет — std::uint16_t time_mid = static_cast< std::uint16_t >( state_.timestamp >> 32 );
155 Вызывает detail::store_big_u16( result.data + 4, time_mid )
157 Объявляет — std::uint16_t time_hi_and_version = static_cast< std::uint16_t >( state_.timestamp >> 48 ) | 0x1000;
159 Вызывает detail::store_big_u16( result.data + 6, time_hi_and_version )
161 Вызывает detail::store_big_u16( result.data + 8, state_.clock_seq | 0x8000 )
163 Вызывает std::memcpy( result.data + 10, node_.data(), 6 )
165 Возвращает result
```

<a id="sym-1767339"></a>

## boost::uuids::time_generator_v6::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v6.hpp, строка 25 · prototype

```
result_type boost::uuids::time_generator_v6::operator ()()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767340)

<a id="sym-1767340"></a>

## boost::uuids::time_generator_v6::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v6.hpp, строка 30 · function

```
time_generator_v6::result_type boost::uuids::time_generator_v6::operator ()()
```

AST · строки 30–49

```
32 Объявляет — uuid result = time_generator_v1::operator()();
34 Объявляет — std::uint64_t timestamp = result.timestamp_v1();
36 Объявляет — std::uint32_t time_high = static_cast< std::uint32_t >( timestamp >> 28 );
38 Вызывает detail::store_big_u32( result.data + 0, time_high )
40 Объявляет — std::uint16_t time_mid = static_cast< std::uint16_t >( timestamp >> 12 );
42 Вызывает detail::store_big_u16( result.data + 4, time_mid )
44 Объявляет — std::uint16_t time_low_and_version = static_cast< std::uint16_t >( timestamp & 0xFFF ) | 0x6000;
46 Вызывает detail::store_big_u16( result.data + 6, time_low_and_version )
48 Возвращает result
```

<a id="sym-1767341"></a>

## boost::uuids::time_generator_v7::time_generator_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 40 · prototype

```
boost::uuids::time_generator_v7::time_generator_v7()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767348)

<a id="sym-1767342"></a>

## boost::uuids::time_generator_v7::time_generator_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 42 · prototype

```
boost::uuids::time_generator_v7::time_generator_v7(time_generator_v7 const & rhs)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767349)

<a id="sym-1767343"></a>

## boost::uuids::time_generator_v7::time_generator_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 43 · prototype

```
boost::uuids::time_generator_v7::time_generator_v7(time_generator_v7 && rhs)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767350)

<a id="sym-1767344"></a>

## boost::uuids::time_generator_v7::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 45 · prototype

```
time_generator_v7 & boost::uuids::time_generator_v7::operator =(time_generator_v7 const & rhs)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767351)

<a id="sym-1767345"></a>

## boost::uuids::time_generator_v7::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 46 · prototype

```
time_generator_v7 & boost::uuids::time_generator_v7::operator =(time_generator_v7 && rhs)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767352)

<a id="sym-1767346"></a>

## boost::uuids::time_generator_v7::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 48 · prototype

```
result_type boost::uuids::time_generator_v7::operator ()()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767354)

<a id="sym-1767347"></a>

## boost::uuids::time_generator_v7::get_new_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 52 · prototype

```
state_type boost::uuids::time_generator_v7::get_new_state(state_type const & oldst)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767353)

<a id="sym-1767348"></a>

## boost::uuids::time_generator_v7::time_generator_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 57 · function

```
boost::uuids::time_generator_v7::time_generator_v7()
```

AST · строки 57–61

```
59 Объявляет — detail::random_provider seeder;
60 Вызывает rng_.seed( seeder )
```

<a id="sym-1767349"></a>

## boost::uuids::time_generator_v7::time_generator_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 63 · function

```
boost::uuids::time_generator_v7::time_generator_v7(time_generator_v7 const & rhs)
```

AST · строки 63–67

```
63 Инициализирует — : state_( rhs.state_ )
65 Объявляет — detail::random_provider seeder;
66 Вызывает rng_.seed( seeder )
```

<a id="sym-1767350"></a>

## boost::uuids::time_generator_v7::time_generator_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 69 · function

```
boost::uuids::time_generator_v7::time_generator_v7(time_generator_v7 && rhs)
```

AST · строки 69–72

```
69 Инициализирует — : state_( std::move( rhs.state_ ) ), rng_( std::move( rhs.rng_ ) )
71 Вызывает rhs.rng_.perturb()
```

<a id="sym-1767351"></a>

## boost::uuids::time_generator_v7::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 76 · function

```
time_generator_v7 & boost::uuids::time_generator_v7::operator =(time_generator_v7 const & rhs)
```

Границы Ctags · строки 76–80

```
78 Записывает в state_ значение rhs.state_
79 Возвращает *this
```

<a id="sym-1767352"></a>

## boost::uuids::time_generator_v7::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 82 · function

```
time_generator_v7 & boost::uuids::time_generator_v7::operator =(time_generator_v7 && rhs)
```

Границы Ctags · строки 82–90

```
84 Записывает в state_ значение std::move( rhs.state_ )
85 Записывает в rng_ значение std::move( rhs.rng_ )
87 Вызывает rhs.rng_.perturb()
89 Возвращает *this
```

<a id="sym-1767353"></a>

## boost::uuids::time_generator_v7::get_new_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 94 · function

```
time_generator_v7::state_type boost::uuids::time_generator_v7::get_new_state(state_type const & oldst)
```

AST · строки 94–118

```
97 Объявляет — std::uint64_t now_in_us = std::chrono::time_point_cast< std::chrono::microseconds >( std::chrono::system_clock::now() ).time_since_epoch().count();
99 Объявляет — std::uint64_t time_ms = now_in_us / 1000;
100 Объявляет — std::uint64_t time_us = now_in_us % 1000;
102 Объявляет — std::uint64_t newst = ( time_ms << 16 ) | ( time_us << 6 );
105 Если ( newst > oldst )
107   Возвращает newst
111 Если ( time_ms < ( oldst >> 16 ) )
113   Возвращает newst
117 Возвращает oldst + 1
```

<a id="sym-1767354"></a>

## boost::uuids::time_generator_v7::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/time_generator_v7.hpp, строка 122 · function

```
time_generator_v7::result_type boost::uuids::time_generator_v7::operator ()()
```

AST · строки 122–148

```
124 Объявляет — uuid result;
128 Объявляет — std::uniform_int_distribution<std::uint32_t> dist;
130 Вызывает detail::store_native_u32( result.data + 8, dist( rng_ ) )
131 Вызывает detail::store_native_u32( result.data + 12, dist( rng_ ) )
134 Записывает в state_ значение get_new_state( state_ )
136 Объявляет — std::uint64_t time_ms = state_ >> 16;
137 Объявляет — std::uint64_t time_us = ( state_ & 0xFFFF ) >> 6;
139 Объявляет — std::uint64_t timestamp = ( time_ms << 16 ) | 0x7000 | time_us;
141 Вызывает detail::store_big_u64( result.data + 0, timestamp )
145 Записывает в result.data[ 8 ] значение static_cast< std::uint8_t >( 0x80 | ( state_ & 0x3F ) )
147 Возвращает result
```

<a id="sym-1767355"></a>

## boost::uuids::uuid::data_type::operator repr_type&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 79 · function

```
BOOST_CXX14_CONSTEXPR boost::uuids::uuid::data_type::operator repr_type&()
```

AST · строки 79–79

```
79 Возвращает repr_
```

<a id="sym-1767356"></a>

## boost::uuids::uuid::data_type::operator repr_type const&

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 80 · function

```
boost::uuids::uuid::data_type::operator repr_type const&() const
```

Границы Ctags · строки 80–80

```
80 Возвращает repr_
```

<a id="sym-1767357"></a>

## boost::uuids::uuid::data_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 82 · function

```
BOOST_CXX14_CONSTEXPR std::uint8_t * boost::uuids::uuid::data_type::operator ()()
```

AST · строки 82–82

```
82 Возвращает repr_
```

<a id="sym-1767358"></a>

## boost::uuids::uuid::data_type::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 83 · function

```
std::uint8_t const * boost::uuids::uuid::data_type::operator ()() const
```

AST · строки 83–83

```
83 Возвращает repr_
```

<a id="sym-1767359"></a>

## boost::uuids::uuid::data_type::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 87 · function

```
BOOST_CXX14_CONSTEXPR std::uint8_t * boost::uuids::uuid::data_type::operator +(std::ptrdiff_t i)
```

AST · строки 87–87

```
87 Возвращает repr_ + i
```

<a id="sym-1767360"></a>

## boost::uuids::uuid::data_type::operator +

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 88 · function

```
std::uint8_t const * boost::uuids::uuid::data_type::operator +(std::ptrdiff_t i) const
```

AST · строки 88–88

```
88 Возвращает repr_ + i
```

<a id="sym-1767361"></a>

## boost::uuids::uuid::data_type::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 90 · function

```
BOOST_CXX14_CONSTEXPR std::uint8_t & boost::uuids::uuid::data_type::operator [](std::ptrdiff_t i)
```

Границы Ctags · строки 90–90

```
90 Возвращает repr_[ i ]
```

<a id="sym-1767362"></a>

## boost::uuids::uuid::data_type::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 91 · function

```
std::uint8_t const & boost::uuids::uuid::data_type::operator [](std::ptrdiff_t i) const
```

Границы Ctags · строки 91–91

```
91 Возвращает repr_[ i ]
```

<a id="sym-1767363"></a>

## boost::uuids::uuid::uuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 114 · prototype

```
boost::uuids::uuid::uuid()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767364"></a>

## boost::uuids::uuid::uuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 118 · function

```
boost::uuids::uuid::uuid(repr_type const & r)
```

Передаёт управление std::memcpy с аргументами  data, r, 16 . Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает std::memcpy( data, r, 16 )
```

<a id="sym-1767365"></a>

## boost::uuids::uuid::uuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 125 · function

```
boost::uuids::uuid::uuid(repr_type const & r)
```

AST · строки 125–135

```
127 Если ( __builtin_is_constant_evaluated() )
129   Цикл — for( int i = 0; i < 16; ++i )
129     Записывает в data[ i ] значение r[ i ]
131 Иначе
133   Вызывает std::memcpy( data, r, 16 )
```

<a id="sym-1767366"></a>

## boost::uuids::uuid::uuid

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 139 · function

```
boost::uuids::uuid::uuid(repr_type const & r)
```

AST · строки 139–142

```
141 Цикл — for( int i = 0; i < 16; ++i )
141   Записывает в data[ i ] значение r[ i ]
```

<a id="sym-1767367"></a>

## boost::uuids::uuid::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 156 · function

```
iterator boost::uuids::uuid::begin()
```

AST · строки 156–156

```
156 Возвращает data
```

<a id="sym-1767368"></a>

## boost::uuids::uuid::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 157 · function

```
const_iterator boost::uuids::uuid::begin() const
```

AST · строки 157–157

```
157 Возвращает data
```

<a id="sym-1767369"></a>

## boost::uuids::uuid::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 159 · function

```
iterator boost::uuids::uuid::end()
```

AST · строки 159–159

```
159 Возвращает data() + size()
```

<a id="sym-1767370"></a>

## boost::uuids::uuid::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 160 · function

```
const_iterator boost::uuids::uuid::end() const
```

AST · строки 160–160

```
160 Возвращает data() + size()
```

<a id="sym-1767371"></a>

## boost::uuids::uuid::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 164 · function

```
size_type boost::uuids::uuid::size() const
```

Возвращает результат static_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает static_size()
```

<a id="sym-1767372"></a>

## boost::uuids::uuid::static_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 170 · function

```
size_type boost::uuids::uuid::static_size()
```

AST · строки 170–170

```
170 Возвращает 16
```

<a id="sym-1767373"></a>

## boost::uuids::uuid::is_nil

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 174 · prototype

```
bool boost::uuids::uuid::is_nil() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1768.md#sym-1767288) · [вариант 2](symbols-1768.md#sym-1767293) · [вариант 3](symbols-1768.md#sym-1767300)

<a id="sym-1767374"></a>

## boost::uuids::uuid::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 186 · function

```
variant_type boost::uuids::uuid::variant() const
```

AST · строки 186–201

```
190 Объявляет — unsigned char octet7 = data[8];
191 Если ( (octet7 & 0x80) == 0x00 )
192   Возвращает variant_ncs
193 Иначе
193   Если ( (octet7 & 0xC0) == 0x80 )
194     Возвращает variant_rfc_4122
195   Иначе
195     Если ( (octet7 & 0xE0) == 0xC0 )
196       Возвращает variant_microsoft
197     Иначе
199       Возвращает variant_future
```

<a id="sym-1767375"></a>

## boost::uuids::uuid::version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 218 · function

```
version_type boost::uuids::uuid::version() const
```

AST · строки 218–242

```
222 Объявляет — std::uint8_t octet9 = data[6];
223 Если ( (octet9 & 0xF0) == 0x10 )
224   Возвращает version_time_based
225 Иначе
225   Если ( (octet9 & 0xF0) == 0x20 )
226     Возвращает version_dce_security
227   Иначе
227     Если ( (octet9 & 0xF0) == 0x30 )
228       Возвращает version_name_based_md5
229     Иначе
229       Если ( (octet9 & 0xF0) == 0x40 )
230         Возвращает version_random_number_based
231       Иначе
231         Если ( (octet9 & 0xF0) == 0x50 )
232           Возвращает version_name_based_sha1
233         Иначе
233           Если ( (octet9 & 0xF0) == 0x60 )
234             Возвращает version_time_based_v6
235           Иначе
235             Если ( (octet9 & 0xF0) == 0x70 )
236               Возвращает version_time_based_v7
237             Иначе
237               Если ( (octet9 & 0xF0) == 0x80 )
238                 Возвращает version_custom_v8
239               Иначе
240                 Возвращает version_unknown
```

<a id="sym-1767376"></a>

## boost::uuids::uuid::timestamp_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 248 · function

```
timestamp_type boost::uuids::uuid::timestamp_v1() const
```

AST · строки 248–255

```
250 Объявляет — std::uint32_t time_low = detail::load_big_u32( this->data + 0 );
251 Объявляет — std::uint16_t time_mid = detail::load_big_u16( this->data + 4 );
252 Объявляет — std::uint16_t time_hi = detail::load_big_u16( this->data + 6 ) & 0x0FFF;
254 Возвращает time_low | static_cast<std::uint64_t>( time_mid ) << 32 | static_cast<std::uint64_t>( time_hi ) << 48
```

<a id="sym-1767377"></a>

## boost::uuids::uuid::timestamp_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 257 · function

```
timestamp_type boost::uuids::uuid::timestamp_v6() const
```

AST · строки 257–264

```
259 Объявляет — std::uint32_t time_high = detail::load_big_u32( this->data + 0 );
260 Объявляет — std::uint16_t time_mid = detail::load_big_u16( this->data + 4 );
261 Объявляет — std::uint16_t time_low = detail::load_big_u16( this->data + 6 ) & 0x0FFF;
263 Возвращает time_low | static_cast<std::uint64_t>( time_mid ) << 12 | static_cast<std::uint64_t>( time_high ) << 28
```

<a id="sym-1767378"></a>

## boost::uuids::uuid::timestamp_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 266 · function

```
timestamp_type boost::uuids::uuid::timestamp_v7() const
```

AST · строки 266–270

```
268 Объявляет — std::uint64_t time_and_version = detail::load_big_u64( this->data + 0 );
269 Возвращает time_and_version >> 16
```

<a id="sym-1767379"></a>

## boost::uuids::uuid::time_point_v1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 274 · function

```
uuid_clock::time_point boost::uuids::uuid::time_point_v1() const
```

AST · строки 274–277

```
276 Возвращает uuid_clock::from_timestamp( timestamp_v1() )
```

<a id="sym-1767380"></a>

## boost::uuids::uuid::time_point_v6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 279 · function

```
uuid_clock::time_point boost::uuids::uuid::time_point_v6() const
```

AST · строки 279–282

```
281 Возвращает uuid_clock::from_timestamp( timestamp_v6() )
```

<a id="sym-1767381"></a>

## boost::uuids::uuid::time_point_v7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 284 · function

```
std::chrono::time_point<std::chrono::system_clock,std::chrono::milliseconds> boost::uuids::uuid::time_point_v7() const
```

AST · строки 284–287

```
286 Возвращает std::chrono::time_point<std::chrono::system_clock, std::chrono::milliseconds>( std::chrono::milliseconds( timestamp_v7() ) )
```

<a id="sym-1767382"></a>

## boost::uuids::uuid::clock_seq

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 293 · function

```
clock_seq_type boost::uuids::uuid::clock_seq() const
```

AST · строки 293–296

```
295 Возвращает detail::load_big_u16( this->data + 8 ) & 0x3FFF
```

<a id="sym-1767383"></a>

## boost::uuids::uuid::node_identifier

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 302 · function

```
node_type boost::uuids::uuid::node_identifier() const
```

AST · строки 302–308

```
304 Объявляет — node_type node = {{}};
306 Вызывает std::memcpy( node.data(), this->data + 10, 6 )
307 Возвращает node
```

<a id="sym-1767384"></a>

## boost::uuids::uuid::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 312 · prototype

```
void boost::uuids::uuid::swap(uuid & rhs)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1768.md#sym-1767289) · [вариант 2](symbols-1768.md#sym-1767294) · [вариант 3](symbols-1768.md#sym-1767301)

<a id="sym-1767385"></a>

## boost::uuids::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 317 · prototype

```
bool boost::uuids::operator ==(uuid const & lhs,uuid const & rhs)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1768.md#sym-1767290) · [вариант 2](symbols-1768.md#sym-1767295) · [вариант 3](symbols-1768.md#sym-1767302)

<a id="sym-1767386"></a>

## boost::uuids::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 318 · prototype

```
bool boost::uuids::operator <(uuid const & lhs,uuid const & rhs)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1768.md#sym-1767291) · [вариант 2](symbols-1768.md#sym-1767296) · [вариант 3](symbols-1768.md#sym-1767303)

<a id="sym-1767387"></a>

## boost::uuids::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 320 · function

```
bool boost::uuids::operator !=(uuid const & lhs,uuid const & rhs)
```

AST · строки 320–323

```
322 Возвращает !(lhs == rhs)
```

<a id="sym-1767388"></a>

## boost::uuids::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 325 · function

```
bool boost::uuids::operator >(uuid const & lhs,uuid const & rhs)
```

Результат определяет оператор < для левого операнда rhs и правого операнда lhs.

AST · строки 325–328

```
327 Возвращает rhs < lhs
```

<a id="sym-1767389"></a>

## boost::uuids::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 329 · function

```
bool boost::uuids::operator <=(uuid const & lhs,uuid const & rhs)
```

AST · строки 329–332

```
331 Возвращает !(rhs < lhs)
```

<a id="sym-1767390"></a>

## boost::uuids::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 334 · function

```
bool boost::uuids::operator >=(uuid const & lhs,uuid const & rhs)
```

AST · строки 334–337

```
336 Возвращает !(lhs < rhs)
```

<a id="sym-1767391"></a>

## boost::uuids::operator <=>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 341 · prototype

```
std::strong_ordering boost::uuids::operator <=>(uuid const & lhs,uuid const & rhs)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1768.md#sym-1767292) · [вариант 2](symbols-1768.md#sym-1767297) · [вариант 3](symbols-1768.md#sym-1767304)

<a id="sym-1767392"></a>

## boost::uuids::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 347 · function

```
void boost::uuids::swap(uuid & lhs,uuid & rhs)
```

Передаёт управление lhs.swap с аргументами  rhs . Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает lhs.swap( rhs )
```

<a id="sym-1767393"></a>

## boost::uuids::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 354 · function

```
std::size_t boost::uuids::hash_value(uuid const & u)
```

AST · строки 354–364

```
356 Объявляет — std::uint64_t r = 0;
358 Записывает в r значение detail::hash_mix_mx( r + detail::load_little_u32( u.data + 0 ) )
359 Записывает в r значение detail::hash_mix_mx( r + detail::load_little_u32( u.data + 4 ) )
360 Записывает в r значение detail::hash_mix_mx( r + detail::load_little_u32( u.data + 8 ) )
361 Записывает в r значение detail::hash_mix_mx( r + detail::load_little_u32( u.data + 12 ) )
363 Возвращает static_cast<std::size_t>( detail::hash_mix_fmx( r ) )
```

<a id="sym-1767394"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid.hpp, строка 390 · function

```
std::size_t std::hash::operator ()(boost::uuids::uuid const & value) const
```

Возвращает результат boost::uuids::hash_value с аргументами  value . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает boost::uuids::hash_value( value )
```

<a id="sym-1767395"></a>

## boost::uuids::uuid_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 26 · prototype

```
time_point boost::uuids::uuid_clock::now()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767400)

<a id="sym-1767396"></a>

## boost::uuids::uuid_clock::from_sys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 28 · prototype

```
time_point boost::uuids::uuid_clock::from_sys(std::chrono::time_point<std::chrono::system_clock,Duration> const & tp)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767401)

<a id="sym-1767397"></a>

## boost::uuids::uuid_clock::to_sys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 29 · prototype

```
std::chrono::time_point<std::chrono::system_clock,duration> boost::uuids::uuid_clock::to_sys(time_point const & tp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767398"></a>

## boost::uuids::uuid_clock::from_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 31 · prototype

```
time_point boost::uuids::uuid_clock::from_timestamp(std::uint64_t timestamp)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767403)

<a id="sym-1767399"></a>

## boost::uuids::uuid_clock::to_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 32 · prototype

```
std::uint64_t boost::uuids::uuid_clock::to_timestamp(time_point const & tp)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767404)

<a id="sym-1767400"></a>

## boost::uuids::uuid_clock::now

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 35 · function

```
uuid_clock::time_point boost::uuids::uuid_clock::now()
```

AST · строки 35–38

```
37 Возвращает from_sys( std::chrono::system_clock::now() )
```

<a id="sym-1767401"></a>

## boost::uuids::uuid_clock::from_sys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 41 · function

```
uuid_clock::time_point boost::uuids::uuid_clock::from_sys(std::chrono::time_point<std::chrono::system_clock,Duration> const & tp)
```

AST · строки 41–49

```
43 Операция — using days = std::chrono::duration< std::int32_t, std::ratio<86400> >;
44 Объявляет — constexpr auto epoch_diff = days( 141427 );
46 Объявляет — auto uuid_since = std::chrono::duration_cast<uuid_clock::duration>( tp.time_since_epoch() ) + epoch_diff;
48 Возвращает uuid_clock::time_point( uuid_since )
```

<a id="sym-1767402"></a>

## boost::uuids::uuid_clock::to_sys

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 51 · function

```
std::chrono::time_point<std::chrono::system_clock,uuid_clock::duration> boost::uuids::uuid_clock::to_sys(time_point const & tp)
```

AST · строки 51–57

```
53 Операция — using days = std::chrono::duration< std::int32_t, std::ratio<86400> >;
54 Объявляет — constexpr auto epoch_diff = days( 141427 );
56 Возвращает std::chrono::time_point<std::chrono::system_clock, duration>( tp.time_since_epoch() - epoch_diff )
```

<a id="sym-1767403"></a>

## boost::uuids::uuid_clock::from_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 59 · function

```
uuid_clock::time_point boost::uuids::uuid_clock::from_timestamp(std::uint64_t timestamp)
```

AST · строки 59–62

```
61 Возвращает time_point( duration( timestamp ) )
```

<a id="sym-1767404"></a>

## boost::uuids::uuid_clock::to_timestamp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_clock.hpp, строка 64 · function

```
std::uint64_t boost::uuids::uuid_clock::to_timestamp(time_point const & tp)
```

AST · строки 64–67

```
66 Возвращает static_cast<std::uint64_t>(tp.time_since_epoch().count())
```

<a id="sym-1767405"></a>

## boost::uuids::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 31 · function

```
OutputIterator boost::uuids::to_chars(uuid const & u,OutputIterator out)
```

AST · строки 31–37

```
33 Объявляет — char tmp[ 36 ];
34 Вызывает detail::to_chars( u, tmp )
36 Возвращает std::copy_n( tmp, 36, out )
```

<a id="sym-1767406"></a>

## boost::uuids::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 40 · function

```
bool boost::uuids::to_chars(uuid const & u,Ch * first,Ch * last)
```

AST · строки 40–49

```
42 Если ( last - first < 36 )
44   Возвращает false
47 Вызывает detail::to_chars( u, first )
48 Возвращает true
```

<a id="sym-1767407"></a>

## boost::uuids::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 52 · function

```
Ch * boost::uuids::to_chars(uuid const & u,Ch (& buffer)[N])
```

AST · строки 52–60

```
54 Вызывает BOOST_UUID_STATIC_ASSERT( N >= 37 )
56 Вызывает detail::to_chars( u, buffer + 0 )
57 Записывает в buffer[ 36 ] значение 0
59 Возвращает buffer + 36
```

<a id="sym-1767408"></a>

## boost::uuids::to_chars

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 65 · function

```
boost::uuids::to_chars(uuid const & u,Ch (& buffer)[36])
```

AST · строки 65–69

```
67 Вызывает detail::to_chars( u, buffer + 0 )
68 Возвращает buffer + 36
```

<a id="sym-1767409"></a>

## boost::uuids::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 74 · function

```
std::basic_ostream<Ch,Traits> & boost::uuids::operator <<(std::basic_ostream<Ch,Traits> & os,uuid const & u)
```

Границы Ctags · строки 74–81

```
76 Объявляет — char tmp[ 37 ];
77 Вызывает to_chars( u, tmp )
79 Операция — os << tmp
80 Возвращает os
```

<a id="sym-1767410"></a>

## boost::uuids::operator >>

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 86 · function

```
std::basic_istream<Ch,Traits> & boost::uuids::operator >>(std::basic_istream<Ch,Traits> & is,uuid & u)
```

Границы Ctags · строки 86–149

```
88 Объявляет — Ch tmp[ 37 ] = {};
90 Вызывает is.width( 37 )
92 Если ( is >> tmp )
94   Записывает в u значение {}
96   Операция — using ctype_t = std::ctype<Ch>;
97   Объявляет — ctype_t const& ctype = std::use_facet<ctype_t>( is.getloc() );
99   Объявляет — Ch xdigits[ 17 ];
102   Объявляет — char szdigits[] = "0123456789ABCDEF-";
103   Вызывает ctype.widen( szdigits, szdigits + 17, xdigits )
106   Объявляет — Ch* const xdigits_end = xdigits + 16;
108   Вызывает ctype.toupper( tmp, tmp + 36 )
110   Объявляет — int j = 0;
112   Цикл — for( std::size_t i = 0; i < 16; ++i )
114     Объявляет — Ch* f = std::find( xdigits, xdigits_end, tmp[ j++ ] );
116     Если ( f == xdigits_end )
118       Вызывает is.setstate( std::ios_base::failbit )
119       Возвращает is
122     Объявляет — unsigned char byte = static_cast<unsigned char>( f - xdigits );
124     Записывает в f значение std::find( xdigits, xdigits_end, tmp[ j++ ] )
126     Если ( f == xdigits_end )
128       Вызывает is.setstate( std::ios_base::failbit )
129       Возвращает is
132     Обновляет byte операцией <<= с 4
133     Обновляет byte операцией |= с static_cast<unsigned char>( f - xdigits )
135     Записывает в u.data()[ i ] значение byte
137     Если ( i == 3 || i == 5 || i == 7 || i == 9 )
139       Если ( tmp[ j++ ] != xdigits[ 16 ] )
141         Вызывает is.setstate( std::ios_base::failbit )
142         Возвращает is
148 Возвращает is
```

<a id="sym-1767411"></a>

## boost::uuids::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 153 · function

```
std::string boost::uuids::to_string(uuid const & u)
```

AST · строки 153–160

```
155 Объявляет — std::string result( 36, char() );
158 Вызывает detail::to_chars( u, &result[0] )
159 Возвращает result
```

<a id="sym-1767412"></a>

## boost::uuids::to_wstring

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/uuid/uuid_io.hpp, строка 162 · function

```
std::wstring boost::uuids::to_wstring(uuid const & u)
```

AST · строки 162–168

```
164 Объявляет — std::wstring result( 36, wchar_t() );
166 Вызывает detail::to_chars( u, &result[0] )
167 Возвращает result
```

<a id="sym-1767413"></a>

## boost::bad_visit::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/bad_visit.hpp, строка 33 · function

```
const char * boost::bad_visit::what() const
```

Границы Ctags · строки 33–37

```
35 Возвращает "boost::bad_visit: " "failed visitation using boost::apply_visitor"
```

<a id="sym-1767414"></a>

## boost::detail::variant::apply_visitor_binary_invoke::apply_visitor_binary_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 56 · function

```
boost::detail::variant::apply_visitor_binary_invoke::apply_visitor_binary_invoke(Visitor & visitor,Value1 & value1)
```

AST · строки 56–60

```
57 Инициализирует — : visitor_(visitor) , value1_(value1)
59 Пустое тело функции.
```

<a id="sym-1767415"></a>

## boost::detail::variant::apply_visitor_binary_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 66 · function

```
enable_if_c<MoveSemantics && is_same<Value2,Value2>::value,result_type>::type boost::detail::variant::apply_visitor_binary_invoke::operator ()(Value2 && value2)
```

AST · строки 66–69

```
68 Возвращает visitor_(std::move(value1_), std::forward<Value2>(value2))
```

<a id="sym-1767416"></a>

## boost::detail::variant::apply_visitor_binary_invoke::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 73 · function

```
disable_if_c<MoveSemantics && is_same<Value2,Value2>::value,result_type>::type boost::detail::variant::apply_visitor_binary_invoke::operator ()(Value2 && value2)
```

AST · строки 73–76

```
75 Возвращает visitor_(value1_, std::forward<Value2>(value2))
```

<a id="sym-1767417"></a>

## boost::detail::variant::apply_visitor_binary_invoke::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 79 · prototype

```
apply_visitor_binary_invoke & boost::detail::variant::apply_visitor_binary_invoke::operator =(const apply_visitor_binary_invoke &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767418"></a>

## boost::detail::variant::apply_visitor_binary_unwrap::apply_visitor_binary_unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 97 · function

```
boost::detail::variant::apply_visitor_binary_unwrap::apply_visitor_binary_unwrap(Visitor & visitor,Visitable2 & visitable2)
```

AST · строки 97–101

```
98 Инициализирует — : visitor_(visitor) , visitable2_(visitable2)
100 Пустое тело функции.
```

<a id="sym-1767419"></a>

## boost::detail::variant::apply_visitor_binary_unwrap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 107 · function

```
enable_if_c<MoveSemantics && is_same<Value1,Value1>::value,result_type>::type boost::detail::variant::apply_visitor_binary_unwrap::operator ()(Value1 && value1)
```

AST · строки 107–116

```
109 Объявляет — apply_visitor_binary_invoke< Visitor , Value1 , ! ::boost::is_lvalue_reference<Value1>::value > invoker(visitor_, value1);
115 Возвращает boost::apply_visitor(invoker, std::move(visitable2_))
```

<a id="sym-1767420"></a>

## boost::detail::variant::apply_visitor_binary_unwrap::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 120 · function

```
disable_if_c<MoveSemantics && is_same<Value1,Value1>::value,result_type>::type boost::detail::variant::apply_visitor_binary_unwrap::operator ()(Value1 && value1)
```

AST · строки 120–129

```
122 Объявляет — apply_visitor_binary_invoke< Visitor , Value1 , ! ::boost::is_lvalue_reference<Value1>::value > invoker(visitor_, value1);
128 Возвращает boost::apply_visitor(invoker, visitable2_)
```

<a id="sym-1767421"></a>

## boost::detail::variant::apply_visitor_binary_unwrap::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 132 · prototype

```
apply_visitor_binary_unwrap & boost::detail::variant::apply_visitor_binary_unwrap::operator =(const apply_visitor_binary_unwrap &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767422"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 144 · function

```
Visitor::result_type boost::apply_visitor(Visitor & visitor,Visitable1 && visitable1,Visitable2 && visitable2)
```

AST · строки 144–151

```
146 Объявляет — ::boost::detail::variant::apply_visitor_binary_unwrap< Visitor, Visitable2, ! ::boost::is_lvalue_reference<Visitable2>::value > unwrapper(visitor, visitable2);
150 Возвращает boost::apply_visitor(unwrapper, std::forward<Visitable1>(visitable1))
```

<a id="sym-1767423"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 160 · function

```
Visitor::result_type boost::apply_visitor(const Visitor & visitor,Visitable1 && visitable1,Visitable2 && visitable2)
```

AST · строки 160–167

```
162 Объявляет — ::boost::detail::variant::apply_visitor_binary_unwrap< const Visitor, Visitable2, ! ::boost::is_lvalue_reference<Visitable2>::value > unwrapper(visitor, visitable2);
166 Возвращает boost::apply_visitor(unwrapper, std::forward<Visitable1>(visitable1))
```

<a id="sym-1767424"></a>

## boost::detail::variant::apply_visitor_binary_invoke_cpp14::apply_visitor_binary_invoke_cpp14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 188 · function

```
boost::detail::variant::apply_visitor_binary_invoke_cpp14::apply_visitor_binary_invoke_cpp14(Visitor & visitor,Value1 & value1)
```

AST · строки 188–192

```
189 Инициализирует — : visitor_(visitor) , value1_(value1)
191 Пустое тело функции.
```

<a id="sym-1767425"></a>

## boost::detail::variant::apply_visitor_binary_invoke_cpp14::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 197 · function

```
decltype(auto) boost::detail::variant::apply_visitor_binary_invoke_cpp14::operator ()(Value2 && value2,typename enable_if_c<MoveSemantics && is_same<Value2,Value2>::value,bool>::type=true)
```

AST · строки 197–200

```
199 Возвращает visitor_(std::move(value1_), std::forward<Value2>(value2))
```

<a id="sym-1767426"></a>

## boost::detail::variant::apply_visitor_binary_invoke_cpp14::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 203 · function

```
decltype(auto) boost::detail::variant::apply_visitor_binary_invoke_cpp14::operator ()(Value2 && value2,typename disable_if_c<MoveSemantics && is_same<Value2,Value2>::value,bool>::type=true)
```

AST · строки 203–206

```
205 Возвращает visitor_(value1_, std::forward<Value2>(value2))
```

<a id="sym-1767427"></a>

## boost::detail::variant::apply_visitor_binary_invoke_cpp14::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 209 · prototype

```
apply_visitor_binary_invoke_cpp14 & boost::detail::variant::apply_visitor_binary_invoke_cpp14::operator =(const apply_visitor_binary_invoke_cpp14 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767428"></a>

## boost::detail::variant::apply_visitor_binary_unwrap_cpp14::apply_visitor_binary_unwrap_cpp14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 220 · function

```
boost::detail::variant::apply_visitor_binary_unwrap_cpp14::apply_visitor_binary_unwrap_cpp14(Visitor & visitor,Visitable2 & visitable2)
```

AST · строки 220–224

```
221 Инициализирует — : visitor_(visitor) , visitable2_(visitable2)
223 Пустое тело функции.
```

<a id="sym-1767429"></a>

## boost::detail::variant::apply_visitor_binary_unwrap_cpp14::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 229 · function

```
decltype(auto) boost::detail::variant::apply_visitor_binary_unwrap_cpp14::operator ()(Value1 && value1,typename enable_if_c<MoveSemantics && is_same<Value1,Value1>::value,bool>::type=true)
```

AST · строки 229–238

```
231 Объявляет — apply_visitor_binary_invoke_cpp14< Visitor , Value1 , ! ::boost::is_lvalue_reference<Value1>::value > invoker(visitor_, value1);
237 Возвращает boost::apply_visitor(invoker, std::move(visitable2_))
```

<a id="sym-1767430"></a>

## boost::detail::variant::apply_visitor_binary_unwrap_cpp14::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 241 · function

```
decltype(auto) boost::detail::variant::apply_visitor_binary_unwrap_cpp14::operator ()(Value1 && value1,typename disable_if_c<MoveSemantics && is_same<Value1,Value1>::value,bool>::type=true)
```

AST · строки 241–250

```
243 Объявляет — apply_visitor_binary_invoke_cpp14< Visitor , Value1 , ! ::boost::is_lvalue_reference<Value1>::value > invoker(visitor_, value1);
249 Возвращает boost::apply_visitor(invoker, visitable2_)
```

<a id="sym-1767431"></a>

## boost::detail::variant::apply_visitor_binary_unwrap_cpp14::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 253 · prototype

```
apply_visitor_binary_unwrap_cpp14 & boost::detail::variant::apply_visitor_binary_unwrap_cpp14::operator =(const apply_visitor_binary_unwrap_cpp14 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767432"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 259 · function

```
decltype(auto) boost::apply_visitor(Visitor & visitor,Visitable1 && visitable1,Visitable2 && visitable2,typename boost::disable_if<boost::detail::variant::has_result_type<Visitor>,bool>::type=true)
```

AST · строки 259–270

```
265 Объявляет — ::boost::detail::variant::apply_visitor_binary_unwrap_cpp14< Visitor, Visitable2, ! ::boost::is_lvalue_reference<Visitable2>::value > unwrapper(visitor, visitable2);
269 Возвращает boost::apply_visitor(unwrapper, std::forward<Visitable1>(visitable1))
```

<a id="sym-1767433"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_binary.hpp, строка 273 · function

```
decltype(auto) boost::apply_visitor(const Visitor & visitor,Visitable1 && visitable1,Visitable2 && visitable2,typename boost::disable_if<boost::detail::variant::has_result_type<Visitor>,bool>::type=true)
```

AST · строки 273–284

```
279 Объявляет — ::boost::detail::variant::apply_visitor_binary_unwrap_cpp14< const Visitor, Visitable2, ! ::boost::is_lvalue_reference<Visitable2>::value > unwrapper(visitor, visitable2);
283 Возвращает boost::apply_visitor(unwrapper, std::forward<Visitable1>(visitable1))
```

<a id="sym-1767434"></a>

## boost::apply_visitor_delayed_t::apply_visitor_delayed_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 55 · function

```
boost::apply_visitor_delayed_t::apply_visitor_delayed_t(Visitor & visitor)
```

AST · строки 55–58

```
56 Инициализирует — : visitor_(visitor)
57 Пустое тело функции.
```

<a id="sym-1767435"></a>

## boost::apply_visitor_delayed_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 62 · function

```
result_type boost::apply_visitor_delayed_t::operator ()(Visitables &...visitables) const
```

Возвращает результат apply_visitor с аргументами visitor_, visitables.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает apply_visitor(visitor_, visitables...)
```

<a id="sym-1767436"></a>

## boost::apply_visitor_delayed_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 68 · prototype

```
apply_visitor_delayed_t & boost::apply_visitor_delayed_t::operator =(const apply_visitor_delayed_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767437"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 76 · function

```
boost::enable_if<boost::detail::variant::has_result_type<Visitor>,apply_visitor_delayed_t<Visitor>>::type boost::apply_visitor(Visitor & visitor)
```

AST · строки 76–79

```
78 Возвращает apply_visitor_delayed_t<Visitor>(visitor)
```

<a id="sym-1767438"></a>

## boost::apply_visitor_delayed_cpp14_t::apply_visitor_delayed_cpp14_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 91 · function

```
boost::apply_visitor_delayed_cpp14_t::apply_visitor_delayed_cpp14_t(Visitor & visitor)
```

AST · строки 91–94

```
92 Инициализирует — : visitor_(visitor)
93 Пустое тело функции.
```

<a id="sym-1767439"></a>

## boost::apply_visitor_delayed_cpp14_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 98 · function

```
decltype(auto) boost::apply_visitor_delayed_cpp14_t::operator ()(Visitables &...visitables) const
```

Возвращает результат apply_visitor с аргументами visitor_, visitables.... Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает apply_visitor(visitor_, visitables...)
```

<a id="sym-1767440"></a>

## boost::apply_visitor_delayed_cpp14_t::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 104 · prototype

```
apply_visitor_delayed_cpp14_t & boost::apply_visitor_delayed_cpp14_t::operator =(const apply_visitor_delayed_cpp14_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767441"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_delayed.hpp, строка 112 · function

```
boost::disable_if<boost::detail::variant::has_result_type<Visitor>,apply_visitor_delayed_cpp14_t<Visitor>>::type boost::apply_visitor(Visitor & visitor)
```

AST · строки 112–115

```
114 Возвращает apply_visitor_delayed_cpp14_t<Visitor>(visitor)
```

<a id="sym-1767442"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_unary.hpp, строка 45 · function

```
Visitor::result_type boost::apply_visitor(Visitor & visitor,Visitable && visitable)
```

AST · строки 45–48

```
47 Возвращает std::forward<Visitable>(visitable).apply_visitor(visitor)
```

<a id="sym-1767443"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_unary.hpp, строка 56 · function

```
Visitor::result_type boost::apply_visitor(const Visitor & visitor,Visitable && visitable)
```

AST · строки 56–59

```
58 Возвращает std::forward<Visitable>(visitable).apply_visitor(visitor)
```

<a id="sym-1767444"></a>

## boost::detail::variant::result_wrapper1::result_wrapper1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_unary.hpp, строка 100 · function

```
boost::detail::variant::result_wrapper1::result_wrapper1(Visitor && visitor)
```

AST · строки 100–102

```
101 Инициализирует — : visitor_(std::forward<Visitor>(visitor))
102 Пустое тело функции.
```

<a id="sym-1767445"></a>

## boost::detail::variant::result_wrapper1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_unary.hpp, строка 105 · function

```
result_type boost::detail::variant::result_wrapper1::operator ()(T && val) const
```

AST · строки 105–107

```
106 Возвращает visitor_(std::forward<T>(val))
```

<a id="sym-1767446"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/apply_visitor_unary.hpp, строка 113 · function

```
decltype(auto) boost::apply_visitor(Visitor && visitor,Visitable && visitable,typename boost::disable_if<boost::detail::variant::has_result_type<Visitor>,bool>::type=true)
```

AST · строки 113–121

```
119 Объявляет — boost::detail::variant::result_wrapper1<Visitor, Visitable> cpp14_vis(std::forward<Visitor>(visitor));
120 Возвращает std::forward<Visitable>(visitable).apply_visitor(cpp14_vis)
```

<a id="sym-1767447"></a>

## boost::detail::variant::backup_holder::~backup_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 31 · function

```
boost::detail::variant::backup_holder::~backup_holder()
```

AST · строки 31–34

```
33 Операция — delete backup_
```

<a id="sym-1767448"></a>

## boost::detail::variant::backup_holder::backup_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 36 · function

```
boost::detail::variant::backup_holder::backup_holder(T * backup)
```

AST · строки 36–39

```
37 Инициализирует — : backup_(backup)
38 Пустое тело функции.
```

<a id="sym-1767449"></a>

## boost::detail::variant::backup_holder::backup_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 41 · prototype

```
boost::detail::variant::backup_holder::backup_holder(const backup_holder &)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767455)

<a id="sym-1767450"></a>

## boost::detail::variant::backup_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 45 · function

```
backup_holder & boost::detail::variant::backup_holder::operator =(const backup_holder & rhs)
```

Границы Ctags · строки 45–49

```
47 Записывает в *backup_ значение rhs.get()
48 Возвращает *this
```

<a id="sym-1767451"></a>

## boost::detail::variant::backup_holder::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 51 · function

```
backup_holder & boost::detail::variant::backup_holder::operator =(const T & rhs)
```

Границы Ctags · строки 51–55

```
53 Записывает в *backup_ значение rhs
54 Возвращает *this
```

<a id="sym-1767452"></a>

## boost::detail::variant::backup_holder::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 57 · function

```
void boost::detail::variant::backup_holder::swap(backup_holder & rhs)
```

AST · строки 57–62

```
59 Объявляет — T* tmp = rhs.backup_;
60 Записывает в rhs.backup_ значение this->backup_
61 Записывает в this->backup_ значение tmp
```

<a id="sym-1767453"></a>

## boost::detail::variant::backup_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 66 · function

```
T & boost::detail::variant::backup_holder::get()
```

Границы Ctags · строки 66–69

```
68 Возвращает *backup_
```

<a id="sym-1767454"></a>

## boost::detail::variant::backup_holder::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 71 · function

```
const T & boost::detail::variant::backup_holder::get() const
```

Границы Ctags · строки 71–74

```
73 Возвращает *backup_
```

<a id="sym-1767455"></a>

## boost::detail::variant::backup_holder::backup_holder

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 79 · function

```
boost::detail::variant::backup_holder::backup_holder(const backup_holder &)
```

AST · строки 79–84

```
80 Инициализирует — : backup_(0)
83 Вызывает BOOST_ASSERT(false)
```

<a id="sym-1767456"></a>

## boost::detail::variant::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/backup_holder.hpp, строка 87 · function

```
void boost::detail::variant::swap(backup_holder<T> & lhs,backup_holder<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает lhs.swap(rhs)
```

<a id="sym-1767457"></a>

## boost::detail::variant::cast_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/cast_storage.hpp, строка 28 · function

```
T & boost::detail::variant::cast_storage(void * storage)
```

Границы Ctags · строки 28–31

```
30 Возвращает *static_cast<T*>(storage)
```

<a id="sym-1767458"></a>

## boost::detail::variant::cast_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/cast_storage.hpp, строка 34 · function

```
const T & boost::detail::variant::cast_storage(const void * storage)
```

Границы Ctags · строки 34–37

```
36 Возвращает *static_cast<const T*>(storage)
```

<a id="sym-1767459"></a>

## boost::detail::variant::forced_return

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/forced_return.hpp, строка 35 · function

```
BOOST_NORETURN T boost::detail::variant::forced_return()
```

AST · строки 35–43

```
38 Вызывает BOOST_ASSERT(false)
40 Записывает в T (*dummy)() значение 0
41 Операция — (void)dummy
42 Вызывает BOOST_UNREACHABLE_RETURN(dummy())
```

<a id="sym-1767460"></a>

## boost::detail::variant::has_result_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/has_result_type.hpp, строка 27 · prototype

```
yes boost::detail::variant::has_result_type::test(typename boost::remove_reference<typename C::result_type>::type *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767461"></a>

## boost::detail::variant::has_result_type::test

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/has_result_type.hpp, строка 28 · prototype

```
no boost::detail::variant::has_result_type::test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767462"></a>

## boost::detail::variant::has_result_type::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/has_result_type.hpp, строка 31 · prototype

```
boost::detail::variant::has_result_type::BOOST_STATIC_CONSTANT(bool,value=sizeof (test<T> (0))==sizeof (yes))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1767463"></a>

## boost::detail::variant::variant_hasher::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/hash_variant.hpp, строка 30 · function

```
std::size_t boost::detail::variant::variant_hasher::operator ()(T const & val) const
```

AST · строки 30–33

```
31 Объявляет — boost::hash<T> hasher;
32 Возвращает hasher(val)
```

<a id="sym-1767464"></a>

## boost::hash_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/hash_variant.hpp, строка 38 · function

```
std::size_t boost::hash_value(variant<BOOST_VARIANT_ENUM_PARAMS (T)> const & val)
```

AST · строки 38–42

```
39 Объявляет — std::size_t seed = boost::apply_visitor(detail::variant::variant_hasher(), val);
40 Вызывает hash_combine(seed, val.which())
41 Возвращает seed
```

<a id="sym-1767465"></a>

## boost::detail::variant::make_initializer_node::apply::initializer_node::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/initializer.hpp, строка 91 · function

```
int boost::detail::variant::make_initializer_node::apply::initializer_node::initialize(void * dest,param_T operand)
```

AST с фрагментами · строки 91–99

```
93 Операция — typedef typename boost::detail::make_reference_content< recursive_enabled_T >::type internal_T;
97 Операция — new(dest) internal_T(operand)
98 Возвращает BOOST_MPL_AUX_VALUE_WKND(index)::value
```

<a id="sym-1767466"></a>

## boost::detail::variant::make_initializer_node::apply::initializer_node::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/initializer.hpp, строка 101 · function

```
int boost::detail::variant::make_initializer_node::apply::initializer_node::initialize(void * dest,param2_T operand)
```

AST с фрагментами · строки 101–110

```
105 Вызывает BOOST_ASSERT(!is_reference_content_t::value)
107 Операция — typedef typename boost::mpl::if_<is_reference_content_t, param2_T, recursive_enabled_T>::type value_T;
108 Операция — new(dest) value_T( boost::detail::variant::move(operand) )
109 Возвращает BOOST_MPL_AUX_VALUE_WKND(index)::value
```

<a id="sym-1767467"></a>

## boost::detail::variant::initializer_root::initialize

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/initializer.hpp, строка 134 · prototype

```
void boost::detail::variant::initializer_root::initialize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1767468"></a>

## boost::detail::variant::move_swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/move.hpp, строка 39 · function

```
void boost::detail::variant::move_swap(T & lhs,T & rhs)
```

AST · строки 39–43

```
41 Объявляет — using std::swap;
42 Вызывает swap(lhs, rhs)
```

<a id="sym-1767469"></a>

## boost::detail::variant::wrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 53 · function

```
MoveableWrapper<Tp,MoveSemantics> boost::detail::variant::wrap(Tp & t)
```

AST · строки 53–56

```
55 Возвращает MoveableWrapper<Tp, MoveSemantics>{t}
```

<a id="sym-1767470"></a>

## boost::detail::variant::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 60 · function

```
enable_if_c<Wrapper::MoveSemantics,typename Wrapper::T>::type boost::detail::variant::unwrap(Wrapper & w)
```

Возвращает результат std::move с аргументами w.v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает std::move(w.v)
```

<a id="sym-1767471"></a>

## boost::detail::variant::unwrap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 67 · function

```
disable_if_c<Wrapper::MoveSemantics,typename Wrapper::T>::type & boost::detail::variant::unwrap(Wrapper & w)
```

AST · строки 67–70

```
69 Возвращает w.v
```

<a id="sym-1767472"></a>

## boost::detail::variant::tuple_tail_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 75 · function

```
std::tuple<typename std::tuple_element<I+1,Tuple>::type...> boost::detail::variant::tuple_tail_impl(const Tuple & tpl,index_sequence<I...>)
```

AST · строки 75–80

```
77 Возвращает std::tuple< typename std::tuple_element<I + 1, Tuple>::type... > (std::get<I + 1>(tpl)...)
```

<a id="sym-1767473"></a>

## boost::detail::variant::tuple_tail

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 83 · function

```
std::tuple<Tail...> boost::detail::variant::tuple_tail(const std::tuple<Head,Tail...> & tpl)
```

AST · строки 83–86

```
85 Возвращает tuple_tail_impl(tpl, make_index_sequence<sizeof...(Tail)>())
```

<a id="sym-1767474"></a>

## boost::detail::variant::make_one_by_one_visitor_and_value_referer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 95 · function

```
one_by_one_visitor_and_value_referer<Visitor,Visitables,Values...> boost::detail::variant::make_one_by_one_visitor_and_value_referer(Visitor & visitor,Visitables visitables,std::tuple<Values...> values)
```

AST · строки 95–102

```
99 Возвращает one_by_one_visitor_and_value_referer<Visitor, Visitables, Values... > ( visitor, visitables, values )
```

<a id="sym-1767475"></a>

## boost::detail::variant::one_by_one_visitor_and_value_referer::one_by_one_visitor_and_value_referer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 112 · function

```
boost::detail::variant::one_by_one_visitor_and_value_referer::one_by_one_visitor_and_value_referer(Visitor & visitor,Visitables visitables,std::tuple<Values...> values)
```

AST · строки 112–118

```
115 Инициализирует — : visitor_(visitor) , values_(values) , visitables_(visitables)
118 Пустое тело функции.
```

<a id="sym-1767476"></a>

## boost::detail::variant::one_by_one_visitor_and_value_referer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 124 · function

```
result_type boost::detail::variant::one_by_one_visitor_and_value_referer::operator ()(Value && value) const
```

AST · строки 124–134

```
126 Возвращает ::boost::apply_visitor( make_one_by_one_visitor_and_value_referer( visitor_, tuple_tail(visitables_), std::tuple_cat(values_, std::make_tuple(wrap<Value, ! ::boost::is_lvalue_reference<Value>::value>(value))) ) , unwrap(std::get<0>(visitables_)) // getting Head element )
```

<a id="sym-1767477"></a>

## boost::detail::variant::one_by_one_visitor_and_value_referer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 137 · prototype

```
one_by_one_visitor_and_value_referer & boost::detail::variant::one_by_one_visitor_and_value_referer::operator =(const one_by_one_visitor_and_value_referer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767478"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 175 · function

```
Visitor::result_type boost::apply_visitor(const Visitor & visitor,T1 && v1,T2 && v2,T3 && v3,TN &&...vn)
```

AST · строки 175–189

```
177 Возвращает ::boost::apply_visitor( ::boost::detail::variant::make_one_by_one_visitor_and_value_referer( visitor, std::make_tuple( ::boost::detail::variant::wrap<T2, ! ::boost::is_lvalue_reference<T2>::value>(v2), ::boost::detail::variant::wrap<T3, ! ::boost::is_lvalue_reference<T3>::value>(v3), ::boost::detail::variant::wrap<TN, ! ::boost::is_lvalue_reference<TN>::value>(vn)... ), std::tuple<>() ), std::forward<T1>(v1) )
```

<a id="sym-1767479"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp11_based.hpp, строка 193 · function

```
Visitor::result_type boost::apply_visitor(Visitor & visitor,T1 && v1,T2 && v2,T3 && v3,TN &&...vn)
```

AST · строки 193–207

```
195 Возвращает ::boost::apply_visitor( ::boost::detail::variant::make_one_by_one_visitor_and_value_referer( visitor, std::make_tuple( ::boost::detail::variant::wrap<T2, ! ::boost::is_lvalue_reference<T2>::value>(v2), ::boost::detail::variant::wrap<T3, ! ::boost::is_lvalue_reference<T3>::value>(v3), ::boost::detail::variant::wrap<TN, ! ::boost::is_lvalue_reference<TN>::value>(vn)... ), std::tuple<>() ), std::forward<T1>(v1) )
```

<a id="sym-1767480"></a>

## boost::detail::variant::make_one_by_one_visitor_and_value_referer_cpp14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp14_based.hpp, строка 32 · function

```
one_by_one_visitor_and_value_referer_cpp14<Visitor,Visitables,Values...> boost::detail::variant::make_one_by_one_visitor_and_value_referer_cpp14(Visitor & visitor,Visitables visitables,std::tuple<Values...> values)
```

AST · строки 32–39

```
36 Возвращает one_by_one_visitor_and_value_referer_cpp14<Visitor, Visitables, Values... > ( visitor, visitables, values )
```

<a id="sym-1767481"></a>

## boost::detail::variant::one_by_one_visitor_and_value_referer_cpp14::one_by_one_visitor_and_value_referer_cpp14

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp14_based.hpp, строка 49 · function

```
boost::detail::variant::one_by_one_visitor_and_value_referer_cpp14::one_by_one_visitor_and_value_referer_cpp14(Visitor & visitor,Visitables visitables,std::tuple<Values...> values)
```

AST · строки 49–55

```
52 Инициализирует — : visitor_(visitor) , values_(values) , visitables_(visitables)
55 Пустое тело функции.
```

<a id="sym-1767482"></a>

## boost::detail::variant::one_by_one_visitor_and_value_referer_cpp14::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp14_based.hpp, строка 59 · function

```
decltype(auto) boost::detail::variant::one_by_one_visitor_and_value_referer_cpp14::operator ()(Value && value) const
```

AST · строки 59–69

```
61 Возвращает ::boost::apply_visitor( make_one_by_one_visitor_and_value_referer_cpp14( visitor_, tuple_tail(visitables_), std::tuple_cat(values_, std::make_tuple(wrap<Value, ! ::boost::is_lvalue_reference<Value>::value>(value))) ) , unwrap(std::get<0>(visitables_)) // getting Head element )
```

<a id="sym-1767483"></a>

## boost::detail::variant::one_by_one_visitor_and_value_referer_cpp14::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp14_based.hpp, строка 72 · prototype

```
one_by_one_visitor_and_value_referer_cpp14 & boost::detail::variant::one_by_one_visitor_and_value_referer_cpp14::operator =(const one_by_one_visitor_and_value_referer_cpp14 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767484"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp14_based.hpp, строка 107 · function

```
decltype(auto) boost::apply_visitor(const Visitor & visitor,T1 && v1,T2 && v2,T3 && v3,TN &&...vn,typename boost::disable_if<boost::detail::variant::has_result_type<Visitor>,bool>::type=true)
```

AST · строки 107–125

```
113 Возвращает boost::apply_visitor( ::boost::detail::variant::make_one_by_one_visitor_and_value_referer_cpp14( visitor, std::make_tuple( ::boost::detail::variant::wrap<T2, ! ::boost::is_lvalue_reference<T2>::value>(v2), ::boost::detail::variant::wrap<T3, ! ::boost::is_lvalue_reference<T3>::value>(v3), ::boost::detail::variant::wrap<TN, ! ::boost::is_lvalue_reference<TN>::value>(vn)... ), std::tuple<>() ), std::forward<T1>(v1) )
```

<a id="sym-1767485"></a>

## boost::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/multivisitors_cpp14_based.hpp, строка 129 · function

```
decltype(auto) boost::apply_visitor(Visitor & visitor,T1 && v1,T2 && v2,T3 && v3,TN &&...vn,typename boost::disable_if<boost::detail::variant::has_result_type<Visitor>,bool>::type=true)
```

AST · строки 129–147

```
135 Возвращает ::boost::apply_visitor( ::boost::detail::variant::make_one_by_one_visitor_and_value_referer_cpp14( visitor, std::make_tuple( ::boost::detail::variant::wrap<T2, ! ::boost::is_lvalue_reference<T2>::value>(v2), ::boost::detail::variant::wrap<T3, ! ::boost::is_lvalue_reference<T3>::value>(v3), ::boost::detail::variant::wrap<TN, ! ::boost::is_lvalue_reference<TN>::value>(vn)... ), std::tuple<>() ), std::forward<T1>(v1) )
```

<a id="sym-1767486"></a>

## std::hash::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/std_hash.hpp, строка 37 · function

```
std::size_t std::hash::operator ()(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & val) const
```

AST · строки 37–39

```
38 Возвращает ::boost::hash_value(val)
```

<a id="sym-1767487"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/variant_io.hpp, строка 31 · prototype

```
std::basic_ostream<CharT,Trait> & boost::operator <<(std::basic_ostream<CharT,Trait> & out,const variant<U...> & rhs)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767491)

Комментарий исходника

```
forward declare (allows output of embedded variant< variant< ... >, ... >)
```

<a id="sym-1767488"></a>

## boost::detail::variant::printer::printer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/variant_io.hpp, строка 47 · function

```
boost::detail::variant::printer::printer(OStream & out)
```

AST · строки 47–50

```
48 Инициализирует — : out_( out )
49 Пустое тело функции.
```

<a id="sym-1767489"></a>

## boost::detail::variant::printer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/variant_io.hpp, строка 55 · function

```
void boost::detail::variant::printer::operator ()(const T & operand) const
```

AST · строки 55–58

```
57 Операция — out_ << operand
```

<a id="sym-1767490"></a>

## boost::detail::variant::printer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/variant_io.hpp, строка 61 · prototype

```
printer & boost::detail::variant::printer::operator =(const printer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767491"></a>

## boost::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/variant_io.hpp, строка 68 · function

```
std::basic_ostream<CharT,Trait> & boost::operator <<(std::basic_ostream<CharT,Trait> & out,const variant<U...> & rhs)
```

Границы Ctags · строки 68–79

```
72 Объявляет — detail::variant::printer< std::basic_ostream<CharT, Trait> > visitor(out);
76 Вызывает rhs.apply_visitor(visitor)
78 Возвращает out
```

<a id="sym-1767492"></a>

## boost::detail::variant::visitation_impl_invoke_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/visitation_impl.hpp, строка 100 · function

```
Visitor::result_type boost::detail::variant::visitation_impl_invoke_impl(int,Visitor & visitor,VoidPtrCV storage,T *,mpl::true_)
```

AST · строки 100–108

```
105 Возвращает visitor.internal_visit( cast_storage<T>(storage), 1L )
```

<a id="sym-1767493"></a>

## boost::detail::variant::visitation_impl_invoke_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/visitation_impl.hpp, строка 112 · function

```
Visitor::result_type boost::detail::variant::visitation_impl_invoke_impl(int internal_which,Visitor & visitor,VoidPtrCV storage,T *,mpl::false_)
```

AST · строки 112–129

```
117 Если (internal_which >= 0)
119   Возвращает visitor.internal_visit( cast_storage<T>(storage), 1L )
123 Иначе
125   Возвращает visitor.internal_visit( cast_storage< backup_holder<T> >(storage), 1L )
```

<a id="sym-1767494"></a>

## boost::detail::variant::visitation_impl_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/visitation_impl.hpp, строка 133 · function

```
Visitor::result_type boost::detail::variant::visitation_impl_invoke(int internal_which,Visitor & visitor,VoidPtrCV storage,T * t,NoBackupFlag,int)
```

AST · строки 133–149

```
139 Операция — typedef typename mpl::or_< NoBackupFlag , is_nothrow_move_constructible<T> , has_nothrow_copy<T> >::type never_uses_backup;
145 Возвращает (visitation_impl_invoke_impl)( internal_which, visitor, storage, t , never_uses_backup() )
```

<a id="sym-1767495"></a>

## boost::detail::variant::visitation_impl_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/visitation_impl.hpp, строка 153 · function

```
Visitor::result_type boost::detail::variant::visitation_impl_invoke(int,Visitor &,VoidPtrCV,apply_visitor_unrolled *,NBF,long)
```

AST · строки 153–158

```
156 Операция — typedef typename Visitor::result_type result_type;
157 Возвращает ::boost::detail::variant::forced_return< result_type >()
```

<a id="sym-1767496"></a>

## boost::detail::variant::visitation_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/visitation_impl.hpp, строка 172 · function

```
Visitor::result_type boost::detail::variant::visitation_impl(int,int,Visitor &,VPCV,mpl::true_,NBF,W * =nullptr,S * =nullptr)
```

AST · строки 172–181

```
179 Операция — typedef typename Visitor::result_type result_type;
180 Возвращает ::boost::detail::variant::forced_return< result_type >()
```

<a id="sym-1767497"></a>

## boost::detail::variant::visitation_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/detail/visitation_impl.hpp, строка 189 · function

```
BOOST_FORCEINLINE typename Visitor::result_type boost::detail::variant::visitation_impl(const int internal_which,const int logical_which,Visitor & visitor,VoidPtrCV storage,mpl::false_,NoBackupFlag no_backup_flag,Which * =nullptr,step0 * =nullptr)
```

AST с фрагментами · строки 189–256

```
198 Операция — # define BOOST_VARIANT_AUX_APPLY_VISITOR_STEP_TYPEDEF(z, N, _) \ typedef typename BOOST_PP_CAT(step,N)::type BOOST_PP_CAT(T,N); \ typedef typename BOOST_PP_CAT(step,N)::next \ BOOST_PP_CAT(step, BOOST_PP_INC(N)); \ /**/
204 Вызывает BOOST_PP_REPEAT( BOOST_VARIANT_VISITATION_UNROLLING_LIMIT , BOOST_VARIANT_AUX_APPLY_VISITOR_STEP_TYPEDEF , _ )
210 Операция — # undef BOOST_VARIANT_AUX_APPLY_VISITOR_STEP_TYPEDEF
213 Выбор ветви — switch (logical_which)
217   Операция — # define BOOST_VARIANT_AUX_APPLY_VISITOR_STEP_CASE(z, N, _) \ case (Which::value + (N)): \ return (visitation_impl_invoke)( \ internal_which, visitor, storage \ , static_cast<BOOST_PP_CAT(T,N)*>(0) \ , no_backup_flag, 1L \ ); \ /**/
226   Вызывает BOOST_PP_REPEAT( BOOST_VARIANT_VISITATION_UNROLLING_LIMIT , BOOST_VARIANT_AUX_APPLY_VISITOR_STEP_CASE , _ )
232   Операция — # undef BOOST_VARIANT_AUX_APPLY_VISITOR_STEP_CASE
234   Ветка default
234     Выходит из ближайшего цикла или switch — break;
238 Операция — typedef mpl::int_< Which::value + (BOOST_VARIANT_VISITATION_UNROLLING_LIMIT) > next_which;
242 Операция — typedef BOOST_PP_CAT(step, BOOST_VARIANT_VISITATION_UNROLLING_LIMIT) next_step;
245 Операция — typedef typename next_step::type next_type;
246 Операция — typedef typename is_same< next_type,apply_visitor_unrolled >::type is_apply_visitor_unrolled;
249 Возвращает detail::variant::visitation_impl( internal_which, logical_which , visitor, storage , is_apply_visitor_unrolled() , no_backup_flag , static_cast<next_which*>(0), static_cast<next_step*>(0) )
```

<a id="sym-1767498"></a>

## boost::bad_get::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 47 · function

```
const char * boost::bad_get::what() const
```

Границы Ctags · строки 47–51

```
49 Возвращает "boost::bad_get: " "failed value get using boost::get"
```

<a id="sym-1767499"></a>

## boost::detail::variant::get_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 87 · function

```
pointer boost::detail::variant::get_visitor::operator ()(reference operand) const
```

Возвращает результат boost::addressof с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает boost::addressof(operand)
```

<a id="sym-1767500"></a>

## boost::detail::variant::get_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 93 · function

```
pointer boost::detail::variant::get_visitor::operator ()(const U &) const
```

AST · строки 93–96

```
95 Возвращает static_cast<pointer>(0)
```

<a id="sym-1767501"></a>

## boost::relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 121 · function

```
add_pointer<U>::type boost::relaxed_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 121–131

```
126 Операция — typedef typename add_pointer<U>::type U_ptr;
127 Если (!operand)
127   Возвращает static_cast<U_ptr>(0)
129 Объявляет — detail::variant::get_visitor<U> v;
130 Возвращает operand->apply_visitor(v)
```

<a id="sym-1767502"></a>

## boost::relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 136 · function

```
add_pointer<const U>::type boost::relaxed_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 136–146

```
141 Операция — typedef typename add_pointer<const U>::type U_ptr;
142 Если (!operand)
142   Возвращает static_cast<U_ptr>(0)
144 Объявляет — detail::variant::get_visitor<const U> v;
145 Возвращает operand->apply_visitor(v)
```

<a id="sym-1767503"></a>

## boost::relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 151 · function

```
add_reference<U>::type boost::relaxed_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 151–162

```
156 Операция — typedef typename add_pointer<U>::type U_ptr;
157 Объявляет — U_ptr result = relaxed_get<U>(boost::addressof(operand));
159 Если (!result)
160   Вызывает boost::throw_exception(bad_get())
161 Возвращает *result
```

<a id="sym-1767504"></a>

## boost::relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 167 · function

```
add_reference<const U>::type boost::relaxed_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 167–178

```
172 Операция — typedef typename add_pointer<const U>::type U_ptr;
173 Объявляет — U_ptr result = relaxed_get<const U>(boost::addressof(operand));
175 Если (!result)
176   Вызывает boost::throw_exception(bad_get())
177 Возвращает *result
```

<a id="sym-1767505"></a>

## boost::relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 190 · function

```
U && boost::relaxed_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> && operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 190–201

```
195 Операция — typedef typename add_pointer<U>::type U_ptr;
196 Объявляет — U_ptr result = relaxed_get<U>(boost::addressof(operand));
198 Если (!result)
199   Вызывает boost::throw_exception(bad_get())
200 Возвращает static_cast<U&&>(*result)
```

<a id="sym-1767506"></a>

## boost::strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 215 · function

```
add_pointer<U>::type boost::strict_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 215–227

```
220 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::get<U>(boost::variant<T...>*) will always return NULL" )
226 Возвращает relaxed_get<U>(operand)
```

<a id="sym-1767507"></a>

## boost::strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 232 · function

```
add_pointer<const U>::type boost::strict_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 232–244

```
237 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, const U >::value), "boost::variant does not contain specified type U, " "call to boost::get<U>(const boost::variant<T...>*) will always return NULL" )
243 Возвращает relaxed_get<U>(operand)
```

<a id="sym-1767508"></a>

## boost::strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 249 · function

```
add_reference<U>::type boost::strict_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 249–261

```
254 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::get<U>(boost::variant<T...>&) will always throw boost::bad_get exception" )
260 Возвращает relaxed_get<U>(operand)
```

<a id="sym-1767509"></a>

## boost::strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 266 · function

```
add_reference<const U>::type boost::strict_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 266–278

```
271 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, const U >::value), "boost::variant does not contain specified type U, " "call to boost::get<U>(const boost::variant<T...>&) will always throw boost::bad_get exception" )
277 Возвращает relaxed_get<U>(operand)
```

<a id="sym-1767510"></a>

## boost::strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 284 · function

```
U && boost::strict_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> && operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 284–301

```
289 Вызывает BOOST_STATIC_ASSERT_MSG( (!boost::is_lvalue_reference<U>::value), "remove ampersand '&' from template type U in boost::get<U>(boost::variant<T...>&&) " )
294 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::get<U>(const boost::variant<T...>&) will always throw boost::bad_get exception" )
300 Возвращает relaxed_get<U>(detail::variant::move(operand))
```

<a id="sym-1767511"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 311 · function

```
add_pointer<U>::type boost::get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 311–322

```
316 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
317   Возвращает relaxed_get<U>(operand)
318   Ветка препроцессора — #else
319     Возвращает strict_get<U>(operand)
```

<a id="sym-1767512"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 327 · function

```
add_pointer<const U>::type boost::get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 327–337

```
332 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
333   Возвращает relaxed_get<U>(operand)
334   Ветка препроцессора — #else
335     Возвращает strict_get<U>(operand)
```

<a id="sym-1767513"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 342 · function

```
add_reference<U>::type boost::get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 342–352

```
347 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
348   Возвращает relaxed_get<U>(operand)
349   Ветка препроцессора — #else
350     Возвращает strict_get<U>(operand)
```

<a id="sym-1767514"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 357 · function

```
add_reference<const U>::type boost::get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 357–367

```
362 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
363   Возвращает relaxed_get<U>(operand)
364   Ветка препроцессора — #else
365     Возвращает strict_get<U>(operand)
```

<a id="sym-1767515"></a>

## boost::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/get.hpp, строка 373 · function

```
U && boost::get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> && operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 373–383

```
378 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
379   Возвращает relaxed_get<U>(detail::variant::move(operand))
380   Ветка препроцессора — #else
381     Возвращает strict_get<U>(detail::variant::move(operand))
```

<a id="sym-1767516"></a>

## boost::bad_polymorphic_get::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 42 · function

```
const char * boost::bad_polymorphic_get::what() const
```

Границы Ctags · строки 42–46

```
44 Возвращает "boost::bad_polymorphic_get: " "failed value get using boost::polymorphic_get"
```

<a id="sym-1767517"></a>

## boost::detail::variant::get_polymorphic_visitor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 100 · function

```
pointer boost::detail::variant::get_polymorphic_visitor::get(reference operand,boost::true_type) const
```

Возвращает результат boost::addressof с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает boost::addressof(operand)
```

<a id="sym-1767518"></a>

## boost::detail::variant::get_polymorphic_visitor::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 106 · function

```
pointer boost::detail::variant::get_polymorphic_visitor::get(T &,boost::false_type) const
```

AST · строки 106–109

```
108 Возвращает static_cast<pointer>(0)
```

<a id="sym-1767519"></a>

## boost::detail::variant::get_polymorphic_visitor::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 115 · function

```
pointer boost::detail::variant::get_polymorphic_visitor::operator ()(U & operand) const
```

AST · строки 115–129

```
117 Операция — typedef typename boost::remove_reference<Base>::type base_t;
118 Операция — typedef boost::integral_constant< bool, ( boost::is_base_of<base_t, U>::value && (boost::is_const<base_t>::value || !boost::is_const<U>::value) ) || boost::is_same<base_t, U>::value || boost::is_same<typename boost::remove_cv<base_t>::type, U >::value > tag_t;
128 Возвращает this_type::get(operand, tag_t())
```

<a id="sym-1767520"></a>

## boost::polymorphic_relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 155 · function

```
add_pointer<U>::type boost::polymorphic_relaxed_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 155–165

```
160 Операция — typedef typename add_pointer<U>::type U_ptr;
161 Если (!operand)
161   Возвращает static_cast<U_ptr>(0)
163 Объявляет — detail::variant::get_polymorphic_visitor<U> v;
164 Возвращает operand->apply_visitor(v)
```

<a id="sym-1767521"></a>

## boost::polymorphic_relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 170 · function

```
add_pointer<const U>::type boost::polymorphic_relaxed_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 170–180

```
175 Операция — typedef typename add_pointer<const U>::type U_ptr;
176 Если (!operand)
176   Возвращает static_cast<U_ptr>(0)
178 Объявляет — detail::variant::get_polymorphic_visitor<const U> v;
179 Возвращает operand->apply_visitor(v)
```

<a id="sym-1767522"></a>

## boost::polymorphic_relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 185 · function

```
add_reference<U>::type boost::polymorphic_relaxed_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 185–196

```
190 Операция — typedef typename add_pointer<U>::type U_ptr;
191 Объявляет — U_ptr result = polymorphic_relaxed_get<U>(&operand);
193 Если (!result)
194   Вызывает boost::throw_exception(bad_polymorphic_get())
195 Возвращает *result
```

<a id="sym-1767523"></a>

## boost::polymorphic_relaxed_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 201 · function

```
add_reference<const U>::type boost::polymorphic_relaxed_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 201–212

```
206 Операция — typedef typename add_pointer<const U>::type U_ptr;
207 Объявляет — U_ptr result = polymorphic_relaxed_get<const U>(&operand);
209 Если (!result)
210   Вызывает boost::throw_exception(bad_polymorphic_get())
211 Возвращает *result
```

<a id="sym-1767524"></a>

## boost::polymorphic_strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 221 · function

```
add_pointer<U>::type boost::polymorphic_strict_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 221–233

```
226 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element_polymorphic<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::polymorphic_get<U>(boost::variant<T...>*) will always return NULL" )
232 Возвращает polymorphic_relaxed_get<U>(operand)
```

<a id="sym-1767525"></a>

## boost::polymorphic_strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 238 · function

```
add_pointer<const U>::type boost::polymorphic_strict_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 238–250

```
243 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element_polymorphic<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::polymorphic_get<U>(const boost::variant<T...>*) will always return NULL" )
249 Возвращает polymorphic_relaxed_get<U>(operand)
```

<a id="sym-1767526"></a>

## boost::polymorphic_strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 255 · function

```
add_reference<U>::type boost::polymorphic_strict_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 255–267

```
260 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element_polymorphic<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::polymorphic_get<U>(boost::variant<T...>&) will always throw boost::bad_polymorphic_get exception" )
266 Возвращает polymorphic_relaxed_get<U>(operand)
```

<a id="sym-1767527"></a>

## boost::polymorphic_strict_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 272 · function

```
add_reference<const U>::type boost::polymorphic_strict_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 272–284

```
277 Вызывает BOOST_STATIC_ASSERT_MSG( (boost::detail::variant::holds_element_polymorphic<boost::variant< BOOST_VARIANT_ENUM_PARAMS(T) >, U >::value), "boost::variant does not contain specified type U, " "call to boost::polymorphic_get<U>(const boost::variant<T...>&) will always throw boost::bad_polymorphic_get exception" )
283 Возвращает polymorphic_relaxed_get<U>(operand)
```

<a id="sym-1767528"></a>

## boost::polymorphic_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 293 · function

```
add_pointer<U>::type boost::polymorphic_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 293–304

```
298 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
299   Возвращает polymorphic_relaxed_get<U>(operand)
300   Ветка препроцессора — #else
301     Возвращает polymorphic_strict_get<U>(operand)
```

<a id="sym-1767529"></a>

## boost::polymorphic_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 309 · function

```
add_pointer<const U>::type boost::polymorphic_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> * operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 309–319

```
314 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
315   Возвращает polymorphic_relaxed_get<U>(operand)
316   Ветка препроцессора — #else
317     Возвращает polymorphic_strict_get<U>(operand)
```

<a id="sym-1767530"></a>

## boost::polymorphic_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 324 · function

```
add_reference<U>::type boost::polymorphic_get(boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

Границы Ctags · строки 324–334

```
329 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
330   Возвращает polymorphic_relaxed_get<U>(operand)
331   Ветка препроцессора — #else
332     Возвращает polymorphic_strict_get<U>(operand)
```

<a id="sym-1767531"></a>

## boost::polymorphic_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/polymorphic_get.hpp, строка 339 · function

```
add_reference<const U>::type boost::polymorphic_get(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (T)> & operand BOOST_VARIANT_AUX_GET_EXPLICIT_TEMPLATE_TYPE (U))
```

AST · строки 339–349

```
344 Ветка препроцессора — #ifdef BOOST_VARIANT_USE_RELAXED_GET_BY_DEFAULT
345   Возвращает polymorphic_relaxed_get<U>(operand)
346   Ветка препроцессора — #else
347     Возвращает polymorphic_strict_get<U>(operand)
```

<a id="sym-1767532"></a>

## boost::recursive_wrapper::~recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 41 · prototype

```
boost::recursive_wrapper::~recursive_wrapper()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767548)

<a id="sym-1767533"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 42 · prototype

```
boost::recursive_wrapper::recursive_wrapper()
```

[Разбор связанной реализации](symbols-1768.md#sym-1767549)

<a id="sym-1767534"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 44 · prototype

```
boost::recursive_wrapper::recursive_wrapper(const recursive_wrapper & operand)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767550)

<a id="sym-1767535"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 45 · prototype

```
boost::recursive_wrapper::recursive_wrapper(const T & operand)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767551)

<a id="sym-1767536"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 48 · prototype

```
boost::recursive_wrapper::recursive_wrapper(recursive_wrapper && operand)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767552)

<a id="sym-1767537"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 49 · prototype

```
boost::recursive_wrapper::recursive_wrapper(T && operand)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767553)

<a id="sym-1767538"></a>

## boost::recursive_wrapper::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 54 · prototype

```
void boost::recursive_wrapper::assign(const T & rhs)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767554)

<a id="sym-1767539"></a>

## boost::recursive_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 58 · function

```
recursive_wrapper & boost::recursive_wrapper::operator =(const recursive_wrapper & rhs)
```

Границы Ctags · строки 58–62

```
60 Вызывает assign( rhs.get() )
61 Возвращает *this
```

<a id="sym-1767540"></a>

## boost::recursive_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 64 · function

```
recursive_wrapper & boost::recursive_wrapper::operator =(const T & rhs)
```

Границы Ctags · строки 64–68

```
66 Вызывает assign( rhs )
67 Возвращает *this
```

<a id="sym-1767541"></a>

## boost::recursive_wrapper::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 70 · function

```
void boost::recursive_wrapper::swap(recursive_wrapper & operand)
```

AST · строки 70–75

```
72 Объявляет — T* temp = operand.p_;
73 Записывает в operand.p_ значение p_
74 Записывает в p_ значение temp
```

<a id="sym-1767542"></a>

## boost::recursive_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 79 · function

```
recursive_wrapper & boost::recursive_wrapper::operator =(recursive_wrapper && rhs)
```

Границы Ctags · строки 79–83

```
81 Вызывает swap(rhs)
82 Возвращает *this
```

<a id="sym-1767543"></a>

## boost::recursive_wrapper::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 85 · function

```
recursive_wrapper & boost::recursive_wrapper::operator =(T && rhs)
```

Границы Ctags · строки 85–89

```
87 Записывает в get() значение detail::variant::move(rhs)
88 Возвращает *this
```

<a id="sym-1767544"></a>

## boost::recursive_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 94 · function

```
T & boost::recursive_wrapper::get()
```

Границы Ctags · строки 94–94

```
94 Возвращает *get_pointer()
```

<a id="sym-1767545"></a>

## boost::recursive_wrapper::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 95 · function

```
const T & boost::recursive_wrapper::get() const
```

Границы Ctags · строки 95–95

```
95 Возвращает *get_pointer()
```

<a id="sym-1767546"></a>

## boost::recursive_wrapper::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 97 · function

```
T * boost::recursive_wrapper::get_pointer()
```

AST · строки 97–97

```
97 Возвращает p_
```

<a id="sym-1767547"></a>

## boost::recursive_wrapper::get_pointer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 98 · function

```
const T * boost::recursive_wrapper::get_pointer() const
```

AST · строки 98–98

```
98 Возвращает p_
```

<a id="sym-1767548"></a>

## boost::recursive_wrapper::~recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 103 · function

```
boost::recursive_wrapper::~recursive_wrapper()
```

Передаёт управление boost::checked_delete с аргументами p_. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает boost::checked_delete(p_)
```

<a id="sym-1767549"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 109 · function

```
boost::recursive_wrapper::recursive_wrapper()
```

AST · строки 109–112

```
110 Инициализирует — : p_(new T)
111 Пустое тело функции.
```

<a id="sym-1767550"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 115 · function

```
boost::recursive_wrapper::recursive_wrapper(const recursive_wrapper & operand)
```

AST · строки 115–118

```
116 Инициализирует — : p_(new T( operand.get() ))
117 Пустое тело функции.
```

<a id="sym-1767551"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 121 · function

```
boost::recursive_wrapper::recursive_wrapper(const T & operand)
```

AST · строки 121–124

```
122 Инициализирует — : p_(new T(operand))
123 Пустое тело функции.
```

<a id="sym-1767552"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 128 · function

```
boost::recursive_wrapper::recursive_wrapper(recursive_wrapper && operand)
```

AST · строки 128–131

```
129 Инициализирует — : p_(new T( detail::variant::move(operand.get()) ))
130 Пустое тело функции.
```

<a id="sym-1767553"></a>

## boost::recursive_wrapper::recursive_wrapper

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 134 · function

```
boost::recursive_wrapper::recursive_wrapper(T && operand)
```

AST · строки 134–137

```
135 Инициализирует — : p_(new T( detail::variant::move(operand) ))
136 Пустое тело функции.
```

<a id="sym-1767554"></a>

## boost::recursive_wrapper::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 141 · function

```
void boost::recursive_wrapper::assign(const T & rhs)
```

AST · строки 141–144

```
143 Записывает в this->get() значение rhs
```

<a id="sym-1767555"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/recursive_wrapper.hpp, строка 151 · function

```
void boost::swap(recursive_wrapper<T> & lhs,recursive_wrapper<T> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает lhs.swap(rhs)
```

<a id="sym-1767556"></a>

## boost::static_visitor::static_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/static_visitor.hpp, строка 52 · prototype

```
boost::static_visitor::static_visitor()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767557"></a>

## boost::detail::is_static_visitor_impl::BOOST_STATIC_CONSTANT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/static_visitor.hpp, строка 75 · prototype

```
boost::detail::is_static_visitor_impl::BOOST_STATIC_CONSTANT(bool,value=(::boost::is_base_and_derived<detail::is_static_visitor_tag,T>::value))
```

[Одноимённые определения макроса](macros.md#macro-144)

<a id="sym-1767558"></a>

## boost::detail::variant::destroyer::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 376 · function

```
void boost::detail::variant::destroyer::internal_visit(T & operand,int) const
```

AST · строки 376–384

```
378 Вызывает operand.~T()
380 Ветка препроцессора — #if BOOST_WORKAROUND(BOOST_BORLANDC, BOOST_TESTED_AT(0x0551)) || \
382   Операция — (void)operand
```

<a id="sym-1767559"></a>

## boost::detail::variant::known_get::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 402 · function

```
T & boost::detail::variant::known_get::operator ()(T & operand) const
```

Границы Ctags · строки 402–405

```
404 Возвращает operand
```

<a id="sym-1767560"></a>

## boost::detail::variant::known_get::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 408 · function

```
T & boost::detail::variant::known_get::operator ()(U &) const
```

Границы Ctags · строки 408–412

```
411 Возвращает ::boost::detail::variant::forced_return< T& >()
```

<a id="sym-1767561"></a>

## boost::detail::variant::copy_into::copy_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 429 · function

```
boost::detail::variant::copy_into::copy_into(void * storage)
```

AST · строки 429–432

```
430 Инициализирует — : storage_(storage)
431 Пустое тело функции.
```

<a id="sym-1767562"></a>

## boost::detail::variant::copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 437 · function

```
void boost::detail::variant::copy_into::internal_visit(boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 437–440

```
439 Операция — new(storage_) T( operand.get() )
```

<a id="sym-1767563"></a>

## boost::detail::variant::copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 443 · function

```
void boost::detail::variant::copy_into::internal_visit(const boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 443–446

```
445 Операция — new(storage_) T( operand.get() )
```

<a id="sym-1767564"></a>

## boost::detail::variant::copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 449 · function

```
void boost::detail::variant::copy_into::internal_visit(const T & operand,int) const
```

AST · строки 449–452

```
451 Операция — new(storage_) T(operand)
```

<a id="sym-1767565"></a>

## boost::detail::variant::move_into::move_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 470 · function

```
boost::detail::variant::move_into::move_into(void * storage)
```

AST · строки 470–473

```
471 Инициализирует — : storage_(storage)
472 Пустое тело функции.
```

<a id="sym-1767566"></a>

## boost::detail::variant::move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 478 · function

```
void boost::detail::variant::move_into::internal_visit(boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 478–481

```
480 Операция — new(storage_) T( ::boost::detail::variant::move(operand.get()) )
```

<a id="sym-1767567"></a>

## boost::detail::variant::move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 484 · function

```
void boost::detail::variant::move_into::internal_visit(T & operand,int) const
```

Границы Ctags · строки 484–487

```
486 Операция — new(storage_) T(::boost::detail::variant::move(operand))
```

<a id="sym-1767568"></a>

## boost::detail::variant::assign_storage::assign_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 505 · function

```
boost::detail::variant::assign_storage::assign_storage(const void * rhs_storage)
```

AST · строки 505–508

```
506 Инициализирует — : rhs_storage_(rhs_storage)
507 Пустое тело функции.
```

<a id="sym-1767569"></a>

## boost::detail::variant::assign_storage::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 513 · function

```
void boost::detail::variant::assign_storage::internal_visit(backup_holder<T> & lhs_content,long) const
```

AST · строки 513–517

```
515 Записывает в lhs_content.get() значение static_cast< const backup_holder<T>* >(rhs_storage_)->get()
```

<a id="sym-1767570"></a>

## boost::detail::variant::assign_storage::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 520 · function

```
void boost::detail::variant::assign_storage::internal_visit(const backup_holder<T> & lhs_content,long) const
```

AST · строки 520–524

```
522 Записывает в lhs_content.get() значение static_cast< const backup_holder<T>* >(rhs_storage_)->get()
```

<a id="sym-1767571"></a>

## boost::detail::variant::assign_storage::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 527 · function

```
void boost::detail::variant::assign_storage::internal_visit(T & lhs_content,int) const
```

AST · строки 527–537

```
536 Записывает в lhs_content значение *static_cast< const T* >(rhs_storage_)
```

<a id="sym-1767572"></a>

## boost::detail::variant::move_storage::move_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 556 · function

```
boost::detail::variant::move_storage::move_storage(void * rhs_storage)
```

AST · строки 556–559

```
557 Инициализирует — : rhs_storage_(rhs_storage)
558 Пустое тело функции.
```

<a id="sym-1767573"></a>

## boost::detail::variant::move_storage::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 564 · function

```
void boost::detail::variant::move_storage::internal_visit(backup_holder<T> & lhs_content,long) const
```

AST · строки 564–568

```
566 Записывает в lhs_content.get() значение ::boost::detail::variant::move(static_cast<backup_holder<T>* >(rhs_storage_)->get())
```

<a id="sym-1767574"></a>

## boost::detail::variant::move_storage::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 571 · function

```
void boost::detail::variant::move_storage::internal_visit(const backup_holder<T> & lhs_content,long) const
```

AST · строки 571–575

```
573 Записывает в lhs_content.get() значение ::boost::detail::variant::move(static_cast<backup_holder<T>* >(rhs_storage_)->get())
```

<a id="sym-1767575"></a>

## boost::detail::variant::move_storage::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 578 · function

```
void boost::detail::variant::move_storage::internal_visit(T & lhs_content,int) const
```

AST · строки 578–588

```
587 Записывает в lhs_content значение ::boost::detail::variant::move(*static_cast<T* >(rhs_storage_))
```

<a id="sym-1767576"></a>

## boost::detail::variant::direct_assigner::direct_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 609 · function

```
boost::detail::variant::direct_assigner::direct_assigner(const T & rhs)
```

AST · строки 609–612

```
610 Инициализирует — : rhs_(rhs)
611 Пустое тело функции.
```

<a id="sym-1767577"></a>

## boost::detail::variant::direct_assigner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 616 · function

```
bool boost::detail::variant::direct_assigner::operator ()(T & lhs)
```

AST · строки 616–620

```
618 Записывает в lhs значение rhs_
619 Возвращает true
```

<a id="sym-1767578"></a>

## boost::detail::variant::direct_assigner::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 623 · function

```
bool boost::detail::variant::direct_assigner::operator ()(U &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 623–626

```
625 Возвращает false
```

<a id="sym-1767579"></a>

## boost::detail::variant::direct_assigner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 631 · prototype

```
direct_assigner & boost::detail::variant::direct_assigner::operator =(direct_assigner const &)
```

Комментарий исходника

```
silence MSVC warning C4512: assignment operator could not be generated
```

<a id="sym-1767580"></a>

## boost::detail::variant::direct_mover::direct_mover

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 652 · function

```
boost::detail::variant::direct_mover::direct_mover(T & rhs)
```

AST · строки 652–655

```
653 Инициализирует — : rhs_(rhs)
654 Пустое тело функции.
```

<a id="sym-1767581"></a>

## boost::detail::variant::direct_mover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 659 · function

```
bool boost::detail::variant::direct_mover::operator ()(T & lhs)
```

AST · строки 659–663

```
661 Записывает в lhs значение ::boost::detail::variant::move(rhs_)
662 Возвращает true
```

<a id="sym-1767582"></a>

## boost::detail::variant::direct_mover::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 666 · function

```
bool boost::detail::variant::direct_mover::operator ()(U &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 666–669

```
668 Возвращает false
```

<a id="sym-1767583"></a>

## boost::detail::variant::direct_mover::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 674 · prototype

```
direct_mover & boost::detail::variant::direct_mover::operator =(direct_mover const &)
```

Комментарий исходника

```
silence MSVC warning C4512: assignment operator could not be generated
```

<a id="sym-1767584"></a>

## boost::detail::variant::backup_assigner::backup_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 702 · function

```
boost::detail::variant::backup_assigner::backup_assigner(Variant & lhs,int rhs_which,const RhsT & rhs_content)
```

AST · строки 702–708

```
703 Инициализирует — : lhs_(lhs) , rhs_which_(rhs_which) , rhs_content_(&rhs_content) , copy_rhs_content_(&construct_impl<RhsT>)
707 Пустое тело функции.
```

<a id="sym-1767585"></a>

## boost::detail::variant::backup_assigner::construct_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 713 · function

```
void boost::detail::variant::backup_assigner::construct_impl(void * addr,const void * obj)
```

AST · строки 713–716

```
715 Операция — new(addr) RhsT(*static_cast<const RhsT*>(obj))
```

<a id="sym-1767586"></a>

## boost::detail::variant::backup_assigner::backup_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 719 · function

```
void boost::detail::variant::backup_assigner::backup_assign_impl(backup_holder<LhsT> & lhs_content,mpl::false_,long)
```

AST с фрагментами · строки 719–753

```
726 Объявляет — backup_holder<LhsT> backup_lhs_content(0);
727 Вызывает backup_lhs_content.swap(lhs_content)
730 Операция — lhs_content.~backup_holder<LhsT>()
732 Операция — BOOST_TRY { // ...and attempt to copy rhs content into lhs storage: copy_rhs_content_(lhs_.storage_.address(), rhs_content_)
```

<a id="sym-1767587"></a>

## boost::detail::variant::backup_assigner::backup_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 756 · function

```
void boost::detail::variant::backup_assigner::backup_assign_impl(LhsT & lhs_content,mpl::true_,int)
```

AST с фрагментами · строки 756–790

```
763 Объявляет — LhsT backup_lhs_content( ::boost::detail::variant::move(lhs_content) );
768 Вызывает lhs_content.~LhsT()
770 Операция — BOOST_TRY { // ...and attempt to copy rhs content into lhs storage: copy_rhs_content_(lhs_.storage_.address(), rhs_content_)
```

<a id="sym-1767588"></a>

## boost::detail::variant::backup_assigner::backup_assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 793 · function

```
void boost::detail::variant::backup_assigner::backup_assign_impl(LhsT & lhs_content,mpl::false_,int)
```

AST с фрагментами · строки 793–829

```
800 Объявляет — LhsT* backup_lhs_ptr = new LhsT(lhs_content);
803 Вызывает lhs_content.~LhsT()
805 Операция — BOOST_TRY { // ...and attempt to copy rhs content into lhs storage: copy_rhs_content_(lhs_.storage_.address(), rhs_content_)
```

<a id="sym-1767589"></a>

## boost::detail::variant::backup_assigner::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 834 · function

```
void boost::detail::variant::backup_assigner::internal_visit(LhsT & lhs_content,int)
```

AST · строки 834–840

```
836 Операция — typedef typename is_nothrow_move_constructible<LhsT>::type nothrow_move;
839 Вызывает backup_assign_impl( lhs_content, nothrow_move(), 1L)
```

<a id="sym-1767590"></a>

## boost::detail::variant::backup_assigner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 845 · prototype

```
backup_assigner & boost::detail::variant::backup_assigner::operator =(backup_assigner const &)
```

Комментарий исходника

```
silence MSVC warning C4512: assignment operator could not be generated
```

<a id="sym-1767591"></a>

## boost::detail::variant::swap_with::swap_with

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 866 · function

```
boost::detail::variant::swap_with::swap_with(Variant & toswap)
```

AST · строки 866–869

```
867 Инициализирует — : toswap_(toswap)
868 Пустое тело функции.
```

<a id="sym-1767592"></a>

## boost::detail::variant::swap_with::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 874 · function

```
void boost::detail::variant::swap_with::operator ()(T & operand) const
```

AST · строки 874–882

```
877 Объявляет — known_get<T> getter;
878 Объявляет — T& other = toswap_.apply_visitor(getter);
881 Вызывает ::boost::detail::variant::move_swap( operand, other )
```

<a id="sym-1767593"></a>

## boost::detail::variant::swap_with::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 885 · prototype

```
swap_with & boost::detail::variant::swap_with::operator =(const swap_with &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767594"></a>

## boost::detail::variant::reflect::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 901 · function

```
const boost::typeindex::type_info & boost::detail::variant::reflect::operator ()(const T &) const
```

Границы Ctags · строки 901–904

```
903 Возвращает boost::typeindex::type_id<T>().type_info()
```

<a id="sym-1767595"></a>

## boost::detail::variant::comparer::comparer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 926 · function

```
boost::detail::variant::comparer::comparer(const Variant & lhs)
```

AST · строки 926–929

```
927 Инициализирует — : lhs_(lhs)
928 Пустое тело функции.
```

<a id="sym-1767596"></a>

## boost::detail::variant::comparer::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 934 · function

```
bool boost::detail::variant::comparer::operator ()(T & rhs_content) const
```

AST · строки 934–942

```
937 Объявляет — known_get<T> getter;
938 Объявляет — const T& lhs_content = lhs_.apply_visitor(getter);
941 Возвращает Comp()(lhs_content, rhs_content)
```

<a id="sym-1767597"></a>

## boost::detail::variant::comparer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 945 · prototype

```
comparer & boost::detail::variant::comparer::operator =(const comparer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767598"></a>

## boost::detail::variant::equal_comp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 957 · function

```
bool boost::detail::variant::equal_comp::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор == для левого операнда lhs и правого операнда rhs.

AST · строки 957–960

```
959 Возвращает lhs == rhs
```

<a id="sym-1767599"></a>

## boost::detail::variant::less_comp::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 971 · function

```
bool boost::detail::variant::less_comp::operator ()(const T & lhs,const T & rhs) const
```

Результат определяет оператор < для левого операнда lhs и правого операнда rhs.

AST · строки 971–974

```
973 Возвращает lhs < rhs
```

<a id="sym-1767600"></a>

## boost::detail::variant::invoke_visitor::invoke_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 998 · function

```
boost::detail::variant::invoke_visitor::invoke_visitor(Visitor & visitor)
```

AST · строки 998–1001

```
999 Инициализирует — : visitor_(visitor)
1000 Пустое тело функции.
```

<a id="sym-1767601"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1007 · function

```
enable_if_c<MoveSemantics && is_same<T,T>::value,result_type>::type boost::detail::variant::invoke_visitor::internal_visit(T && operand,int)
```

AST · строки 1007–1010

```
1009 Возвращает visitor_(std::move(operand))
```

<a id="sym-1767602"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1014 · function

```
disable_if_c<MoveSemantics && is_same<T,T>::value,result_type>::type boost::detail::variant::invoke_visitor::internal_visit(T && operand,int)
```

Возвращает результат visitor_ с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1014–1017

```
1016 Возвращает visitor_(operand)
```

<a id="sym-1767603"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1022 · function

```
result_type boost::detail::variant::invoke_visitor::internal_visit(boost::recursive_wrapper<T> & operand,long)
```

AST · строки 1022–1025

```
1024 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767604"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1028 · function

```
result_type boost::detail::variant::invoke_visitor::internal_visit(const boost::recursive_wrapper<T> & operand,long)
```

AST · строки 1028–1031

```
1030 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767605"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1034 · function

```
result_type boost::detail::variant::invoke_visitor::internal_visit(boost::detail::reference_content<T> & operand,long)
```

AST · строки 1034–1037

```
1036 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767606"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1040 · function

```
result_type boost::detail::variant::invoke_visitor::internal_visit(const boost::detail::reference_content<T> & operand,long)
```

AST · строки 1040–1043

```
1042 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767607"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1046 · function

```
result_type boost::detail::variant::invoke_visitor::internal_visit(boost::detail::variant::backup_holder<T> & operand,long)
```

AST · строки 1046–1049

```
1048 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767608"></a>

## boost::detail::variant::invoke_visitor::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1052 · function

```
result_type boost::detail::variant::invoke_visitor::internal_visit(const boost::detail::variant::backup_holder<T> & operand,long)
```

AST · строки 1052–1055

```
1054 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767609"></a>

## boost::detail::variant::invoke_visitor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1060 · prototype

```
invoke_visitor & boost::detail::variant::invoke_visitor::operator =(invoke_visitor const &)
```

Комментарий исходника

```
silence MSVC warning C4512: assignment operator could not be generated
```

<a id="sym-1767610"></a>

## boost::variant::indicate_which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1212 · function

```
void boost::variant::indicate_which(int which_arg)
```

AST · строки 1212–1215

```
1214 Записывает в which_ значение static_cast<which_t>( which_arg )
```

<a id="sym-1767611"></a>

## boost::variant::indicate_backup_which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1217 · function

```
void boost::variant::indicate_backup_which(int which_arg)
```

AST · строки 1217–1220

```
1219 Записывает в which_ значение static_cast<which_t>( -(which_arg + 1) )
```

<a id="sym-1767612"></a>

## boost::variant::using_backup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1224 · function

```
bool boost::variant::using_backup() const
```

Результат определяет оператор < для левого операнда which_ и правого операнда 0.

AST · строки 1224–1227

```
1226 Возвращает which_ < 0
```

<a id="sym-1767613"></a>

## boost::variant::which

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1231 · function

```
int boost::variant::which() const
```

Границы Ctags · строки 1231–1240

```
1234 Если (using_backup())
1236   Возвращает -(which_ + 1)
1239 Возвращает which_
```

<a id="sym-1767614"></a>

## boost::variant::destroy_content

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1251 · function

```
void boost::variant::destroy_content()
```

AST · строки 1251–1255

```
1253 Объявляет — detail::variant::destroyer visitor;
1254 Вызывает this->internal_apply_visitor(visitor)
```

<a id="sym-1767615"></a>

## boost::variant::~variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1259 · function

```
boost::variant::~variant()
```

Передаёт управление destroy_content без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1259–1262

```
1261 Вызывает destroy_content()
```

<a id="sym-1767616"></a>

## boost::variant::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1266 · function

```
variant () boost::variant::BOOST_NOEXCEPT_IF(boost::has_nothrow_constructor<internal_T0>::value)
```

AST · строки 1266–1284

```
1269 Ветка препроцессора — #ifdef _MSC_VER
1270   Операция — #pragma warning( push )
1272   Операция — #pragma warning( disable : 4345 )
1279 Операция — new( storage_.address() ) internal_T0()
1280 Вызывает indicate_which(0)
1281 Ветка препроцессора — #ifdef _MSC_VER
1282   Операция — #pragma warning( pop )
```

<a id="sym-1767617"></a>

## boost::variant::convert_copy_into::convert_copy_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1297 · function

```
boost::variant::convert_copy_into::convert_copy_into(void * storage)
```

AST · строки 1297–1300

```
1298 Инициализирует — : storage_(storage)
1299 Пустое тело функции.
```

<a id="sym-1767618"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1305 · function

```
int boost::variant::convert_copy_into::internal_visit(T & operand,int) const
```

Возвращает результат initializer::initialize с аргументами storage_, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1305–1313

```
1312 Возвращает initializer::initialize(storage_, operand)
```

<a id="sym-1767619"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1317 · function

```
result_type boost::variant::convert_copy_into::internal_visit(const T & operand,int) const
```

Возвращает результат initializer::initialize с аргументами storage_, operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1320

```
1319 Возвращает initializer::initialize(storage_, operand)
```

<a id="sym-1767620"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1324 · function

```
int boost::variant::convert_copy_into::internal_visit(boost::detail::reference_content<T> & operand,long) const
```

AST · строки 1324–1327

```
1326 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767621"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1330 · function

```
int boost::variant::convert_copy_into::internal_visit(const boost::detail::reference_content<T> & operand,long) const
```

AST · строки 1330–1333

```
1332 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767622"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1336 · function

```
int boost::variant::convert_copy_into::internal_visit(boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 1336–1339

```
1338 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767623"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1342 · function

```
int boost::variant::convert_copy_into::internal_visit(const boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 1342–1345

```
1344 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767624"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1348 · function

```
int boost::variant::convert_copy_into::internal_visit(boost::recursive_wrapper<T> & operand,long) const
```

AST · строки 1348–1351

```
1350 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767625"></a>

## boost::variant::convert_copy_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1354 · function

```
int boost::variant::convert_copy_into::internal_visit(const boost::recursive_wrapper<T> & operand,long) const
```

AST · строки 1354–1357

```
1356 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767626"></a>

## boost::variant::convert_move_into::convert_move_into

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1372 · function

```
boost::variant::convert_move_into::convert_move_into(void * storage)
```

AST · строки 1372–1375

```
1373 Инициализирует — : storage_(storage)
1374 Пустое тело функции.
```

<a id="sym-1767627"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1380 · function

```
int boost::variant::convert_move_into::internal_visit(T & operand,int) const
```

AST · строки 1380–1388

```
1387 Возвращает initializer::initialize(storage_, detail::variant::move(operand) )
```

<a id="sym-1767628"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1391 · function

```
int boost::variant::convert_move_into::internal_visit(boost::detail::reference_content<T> & operand,long) const
```

AST · строки 1391–1394

```
1393 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767629"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1397 · function

```
int boost::variant::convert_move_into::internal_visit(const boost::detail::reference_content<T> & operand,long) const
```

AST · строки 1397–1400

```
1399 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767630"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1403 · function

```
int boost::variant::convert_move_into::internal_visit(boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 1403–1406

```
1405 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767631"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1409 · function

```
int boost::variant::convert_move_into::internal_visit(const boost::detail::variant::backup_holder<T> & operand,long) const
```

AST · строки 1409–1412

```
1411 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767632"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1415 · function

```
int boost::variant::convert_move_into::internal_visit(boost::recursive_wrapper<T> & operand,long) const
```

AST · строки 1415–1418

```
1417 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767633"></a>

## boost::variant::convert_move_into::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1421 · function

```
int boost::variant::convert_move_into::internal_visit(const boost::recursive_wrapper<T> & operand,long) const
```

AST · строки 1421–1424

```
1423 Возвращает internal_visit( operand.get(), 1L )
```

<a id="sym-1767634"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1432 · function

```
void boost::variant::convert_construct(T & operand,int,mpl::false_=mpl::false_ ())
```

AST · строки 1432–1449

```
1443 Вызывает indicate_which( initializer::initialize( storage_.address() , operand ) )
```

<a id="sym-1767635"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1452 · function

```
boost::enable_if<boost::is_rvalue_reference<T &&>>::type boost::variant::convert_construct(T && operand,int,mpl::false_=mpl::false_ ())
```

AST · строки 1452–1469

```
1463 Вызывает indicate_which( initializer::initialize( storage_.address() , detail::variant::move(operand) ) )
```

<a id="sym-1767636"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1472 · function

```
void boost::variant::convert_construct(Variant & operand,long,mpl::true_)
```

AST · строки 1472–1482

```
1478 Объявляет — convert_copy_into visitor(storage_.address());
1479 Вызывает indicate_which( operand.internal_apply_visitor(visitor) )
```

<a id="sym-1767637"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1485 · function

```
boost::enable_if<boost::is_rvalue_reference<Variant &&>>::type boost::variant::convert_construct(Variant && operand,long,mpl::true_)
```

AST · строки 1485–1495

```
1491 Объявляет — convert_move_into visitor(storage_.address());
1492 Вызывает indicate_which( operand.internal_apply_visitor(visitor) )
```

<a id="sym-1767638"></a>

## boost::variant::convert_construct_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1498 · function

```
void boost::variant::convert_construct_variant(Variant & operand)
```

AST · строки 1498–1522

```
1504 Операция — typedef typename mpl::find_if< types , is_same< add_const<mpl::_1> , const Variant > >::type found_it;
1512 Операция — typedef typename mpl::end<types>::type not_found;
1513 Операция — typedef typename is_same< found_it, not_found >::type is_foreign_variant;
1518 Вызывает convert_construct( operand, 1L , is_foreign_variant() )
```

<a id="sym-1767639"></a>

## boost::variant::convert_construct_variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1525 · function

```
boost::enable_if<boost::is_rvalue_reference<Variant &&>>::type boost::variant::convert_construct_variant(Variant && operand)
```

AST · строки 1525–1549

```
1531 Операция — typedef typename mpl::find_if< types , is_same< add_const<mpl::_1> , const Variant > >::type found_it;
1539 Операция — typedef typename mpl::end<types>::type not_found;
1540 Операция — typedef typename is_same< found_it, not_found >::type is_foreign_variant;
1545 Вызывает convert_construct( detail::variant::move(operand), 1L , is_foreign_variant() )
```

<a id="sym-1767640"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1555 · function

```
boost::variant::convert_construct(boost::variant<BOOST_VARIANT_ENUM_PARAMS (U)> & operand,long)
```

Передаёт управление convert_construct_variant с аргументами operand. Сам вызов записан как отдельная инструкция.

AST · строки 1555–1561

```
1560 Вызывает convert_construct_variant(operand)
```

<a id="sym-1767641"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1567 · function

```
boost::variant::convert_construct(const boost::variant<BOOST_VARIANT_ENUM_PARAMS (U)> & operand,long)
```

Передаёт управление convert_construct_variant с аргументами operand. Сам вызов записан как отдельная инструкция.

AST · строки 1567–1573

```
1572 Вызывает convert_construct_variant(operand)
```

<a id="sym-1767642"></a>

## boost::variant::convert_construct

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1579 · function

```
boost::variant::convert_construct(boost::variant<BOOST_VARIANT_ENUM_PARAMS (U)> && operand,long)
```

AST · строки 1579–1585

```
1584 Вызывает convert_construct_variant( detail::variant::move(operand) )
```

<a id="sym-1767643"></a>

## boost::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1590 · function

```
boost::variant::variant(const T & operand,typename boost::enable_if<mpl::or_<mpl::and_<mpl::not_<boost::is_same<T,variant>>,boost::detail::variant::is_variant_constructible_from<const T &,internal_types>>,boost::is_same<T,boost::recursive_variant_>>,bool>::type=true)
```

Передаёт управление convert_construct с аргументами operand, 1L. Сам вызов записан как отдельная инструкция.

AST · строки 1590–1600

```
1599 Вызывает convert_construct(operand, 1L)
```

<a id="sym-1767644"></a>

## boost::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1603 · function

```
boost::variant::variant(T & operand,typename boost::enable_if<mpl::or_<mpl::and_<mpl::not_<is_const<T>>,mpl::not_<boost::is_same<T,variant>>,boost::detail::variant::is_variant_constructible_from<T &,internal_types>>,boost::is_same<T,boost::recursive_variant_>>,bool>::type=true)
```

Передаёт управление convert_construct с аргументами operand, 1L. Сам вызов записан как отдельная инструкция.

AST · строки 1603–1616

```
1615 Вызывает convert_construct(operand, 1L)
```

<a id="sym-1767645"></a>

## boost::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1619 · function

```
boost::variant::variant(T && operand,typename boost::enable_if<mpl::or_<mpl::and_<boost::is_rvalue_reference<T &&>,mpl::not_<boost::is_const<T>>,mpl::not_<boost::is_same<T,variant>>,boost::detail::variant::is_variant_constructible_from<T &&,internal_types>>,boost::is_same<T,boost::recursive_variant_>>,bool>::type=true)
```

AST · строки 1619–1631

```
1630 Вызывает convert_construct( detail::variant::move(operand), 1L)
```

<a id="sym-1767646"></a>

## boost::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1636 · function

```
boost::variant::variant(const variant & operand)
```

AST · строки 1636–1644

```
1639 Объявляет — detail::variant::copy_into visitor( storage_.address() );
1640 Вызывает operand.internal_apply_visitor(visitor)
1643 Вызывает indicate_which(operand.which())
```

<a id="sym-1767647"></a>

## boost::variant::BOOST_NOEXCEPT_IF

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1646 · function

```
variant && operand boost::variant::BOOST_NOEXCEPT_IF(variant_move_noexcept_constructible::type::value)
```

AST · строки 1646–1654

```
1649 Объявляет — detail::variant::move_into visitor( storage_.address() );
1650 Вызывает operand.internal_apply_visitor(visitor)
1653 Вызывает indicate_which(operand.which())
```

<a id="sym-1767648"></a>

## boost::variant::assigner::assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1677 · function

```
boost::variant::assigner::assigner(variant & lhs,int rhs_which)
```

AST · строки 1677–1681

```
1678 Инициализирует — : lhs_(lhs) , rhs_which_(rhs_which)
1680 Пустое тело функции.
```

<a id="sym-1767649"></a>

## boost::variant::assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1686 · function

```
void boost::variant::assigner::assign_impl(const RhsT & rhs_content,mpl::true_,B1,B2) const
```

AST · строки 1686–1702

```
1694 Вызывает lhs_.destroy_content()
1697 Операция — new(lhs_.storage_.address()) RhsT( rhs_content )
1701 Вызывает lhs_.indicate_which(rhs_which_)
```

<a id="sym-1767650"></a>

## boost::variant::assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1705 · function

```
void boost::variant::assigner::assign_impl(const RhsT & rhs_content,mpl::false_,mpl::true_,B) const
```

AST · строки 1705–1724

```
1713 Объявляет — RhsT temp(rhs_content);
1716 Вызывает lhs_.destroy_content()
1719 Операция — new(lhs_.storage_.address()) RhsT( detail::variant::move(temp) )
1723 Вызывает lhs_.indicate_which(rhs_which_)
```

<a id="sym-1767651"></a>

## boost::variant::assigner::construct_fallback

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1726 · function

```
void boost::variant::assigner::construct_fallback() const
```

AST с фрагментами · строки 1726–1735

```
1728 Операция — new (lhs_.storage_.address()) fallback_type_
1732 Вызывает lhs_.indicate_which( BOOST_MPL_AUX_VALUE_WKND(fallback_type_index_)::value )
```

<a id="sym-1767652"></a>

## boost::variant::assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1738 · function

```
void boost::variant::assigner::assign_impl(const RhsT & rhs_content,mpl::false_,mpl::false_,mpl::true_) const
```

AST с фрагментами · строки 1738–1765

```
1746 Вызывает lhs_.destroy_content()
1748 Операция — BOOST_TRY { // ...and attempt to copy rhs's content into lhs's storage: new(lhs_.storage_.address()) RhsT( rhs_content )
```

<a id="sym-1767653"></a>

## boost::variant::assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1768 · function

```
void boost::variant::assigner::assign_impl(const RhsT & rhs_content,mpl::false_,mpl::false_,mpl::false_) const
```

AST · строки 1768–1778

```
1775 Объявляет — detail::variant::backup_assigner<wknd_self_t> visitor(lhs_, rhs_which_, rhs_content);
1777 Вызывает lhs_.internal_apply_visitor(visitor)
```

<a id="sym-1767654"></a>

## boost::variant::assigner::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1783 · function

```
void boost::variant::assigner::internal_visit(const RhsT & rhs_content,int) const
```

AST · строки 1783–1798

```
1785 Операция — typedef typename has_nothrow_copy<RhsT>::type nothrow_copy;
1787 Операция — typedef typename mpl::or_< // reduces compile-time nothrow_copy , is_nothrow_move_constructible<RhsT> >::type nothrow_move_constructor;
1792 Вызывает assign_impl( rhs_content , nothrow_copy() , nothrow_move_constructor() , has_fallback_type_() )
```

<a id="sym-1767655"></a>

## boost::variant::assigner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1803 · prototype

```
assigner & boost::variant::assigner::operator =(assigner const &)
```

Комментарий исходника

```
silence MSVC warning C4512: assignment operator could not be generated
```

<a id="sym-1767656"></a>

## boost::variant::move_assigner::move_assigner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1820 · function

```
boost::variant::move_assigner::move_assigner(variant & lhs,int rhs_which)
```

AST · строки 1820–1823

```
1821 Инициализирует — : assigner(lhs, rhs_which)
1822 Пустое тело функции.
```

<a id="sym-1767657"></a>

## boost::variant::move_assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1828 · function

```
void boost::variant::move_assigner::assign_impl(RhsT & rhs_content,mpl::true_,mpl::false_,B2) const
```

AST · строки 1828–1836

```
1835 Вызывает assigner::assign_impl(rhs_content, mpl::true_(), mpl::false_(), B2())
```

<a id="sym-1767658"></a>

## boost::variant::move_assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1839 · function

```
void boost::variant::move_assigner::assign_impl(RhsT & rhs_content,B,mpl::true_,B2) const
```

AST · строки 1839–1855

```
1847 Вызывает assigner::lhs_.destroy_content()
1850 Операция — new(assigner::lhs_.storage_.address()) RhsT( detail::variant::move(rhs_content) )
1854 Вызывает assigner::lhs_.indicate_which(assigner::rhs_which_)
```

<a id="sym-1767659"></a>

## boost::variant::move_assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1858 · function

```
void boost::variant::move_assigner::assign_impl(RhsT & rhs_content,mpl::false_,mpl::false_,mpl::true_) const
```

AST с фрагментами · строки 1858–1885

```
1866 Вызывает assigner::lhs_.destroy_content()
1868 Операция — BOOST_TRY { // ...and attempt to copy rhs's content into lhs's storage: new(assigner::lhs_.storage_.address()) RhsT( detail::variant::move(rhs_content) )
```

<a id="sym-1767660"></a>

## boost::variant::move_assigner::assign_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1888 · function

```
void boost::variant::move_assigner::assign_impl(RhsT & rhs_content,mpl::false_,mpl::false_,mpl::false_) const
```

AST · строки 1888–1896

```
1895 Вызывает assigner::assign_impl(rhs_content, mpl::false_(), mpl::false_(), mpl::false_())
```

<a id="sym-1767661"></a>

## boost::variant::move_assigner::internal_visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1901 · function

```
void boost::variant::move_assigner::internal_visit(RhsT & rhs_content,int) const
```

AST · строки 1901–1916

```
1903 Операция — typedef typename is_nothrow_move_constructible<RhsT>::type nothrow_move_constructor;
1905 Операция — typedef typename mpl::or_< // reduces compile-time nothrow_move_constructor , has_nothrow_copy<RhsT> >::type nothrow_copy;
1910 Вызывает assign_impl( rhs_content , nothrow_copy() , nothrow_move_constructor() , has_fallback_type_() )
```

<a id="sym-1767662"></a>

## boost::variant::move_assigner::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1921 · prototype

```
move_assigner & boost::variant::move_assigner::operator =(move_assigner const &)
```

Комментарий исходника

```
silence MSVC warning C4512: assignment operator could not be generated
```

<a id="sym-1767663"></a>

## boost::variant::variant_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1927 · function

```
void boost::variant::variant_assign(const variant & rhs)
```

AST · строки 1927–1942

```
1930 Если (which_ == rhs.which_)
1933   Объявляет — detail::variant::assign_storage visitor(rhs.storage_.address());
1934   Вызывает this->internal_apply_visitor(visitor)
1936 Иначе
1939   Объявляет — assigner visitor(*this, rhs.which());
1940   Вызывает rhs.internal_apply_visitor(visitor)
```

<a id="sym-1767664"></a>

## boost::variant::variant_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1944 · function

```
void boost::variant::variant_assign(variant && rhs)
```

AST · строки 1944–1959

```
1947 Если (which_ == rhs.which_)
1950   Объявляет — detail::variant::move_storage visitor(rhs.storage_.address());
1951   Вызывает this->internal_apply_visitor(visitor)
1953 Иначе
1956   Объявляет — move_assigner visitor(*this, rhs.which());
1957   Вызывает rhs.internal_apply_visitor(visitor)
```

<a id="sym-1767665"></a>

## boost::variant::assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1964 · function

```
void boost::variant::assign(const T & rhs)
```

AST · строки 1964–1979

```
1967 Объявляет — detail::variant::direct_assigner<T> direct_assign(rhs);
1968 Если (this->apply_visitor(direct_assign) == false)
1976   Объявляет — variant temp(rhs);
1977   Вызывает variant_assign( detail::variant::move(temp) )
```

<a id="sym-1767666"></a>

## boost::variant::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 1982 · function

```
void boost::variant::move_assign(T && rhs)
```

AST · строки 1982–1997

```
1985 Объявляет — detail::variant::direct_mover<T> direct_move(rhs);
1986 Если (this->apply_visitor(direct_move) == false)
1994   Объявляет — variant temp( detail::variant::move(rhs) );
1995   Вызывает variant_assign( detail::variant::move(temp) )
```

<a id="sym-1767667"></a>

## boost::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2010 · function

```
boost::variant::operator =(T && rhs)
```

AST · строки 2010–2014

```
2012 Вызывает move_assign( detail::variant::move(rhs) )
2013 Возвращает *this
```

<a id="sym-1767668"></a>

## boost::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2024 · function

```
boost::variant::operator =(const T & rhs)
```

AST · строки 2024–2028

```
2026 Вызывает assign(rhs)
2027 Возвращает *this
```

<a id="sym-1767669"></a>

## boost::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2031 · function

```
variant & boost::variant::operator =(const variant & rhs)
```

Границы Ctags · строки 2031–2035

```
2033 Вызывает variant_assign(rhs)
2034 Возвращает *this
```

<a id="sym-1767670"></a>

## boost::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2037 · function

```
variant & boost::variant::operator =(variant && rhs)
```

Границы Ctags · строки 2037–2044

```
2042 Вызывает variant_assign( detail::variant::move(rhs) )
2043 Возвращает *this
```

<a id="sym-1767671"></a>

## boost::variant::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2046 · function

```
void boost::variant::swap(variant & rhs)
```

AST · строки 2046–2062

```
2049 Если (which() == rhs.which())
2052   Объявляет — detail::variant::swap_with<variant> visitor(rhs);
2053   Вызывает this->apply_visitor(visitor)
2055 Иначе
2058   Объявляет — variant tmp( detail::variant::move(rhs) );
2059   Записывает в rhs значение detail::variant::move(*this)
2060   Записывает в *this значение detail::variant::move(tmp)
```

<a id="sym-1767672"></a>

## boost::variant::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2070 · function

```
bool boost::variant::empty() const
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 2070–2073

```
2072 Возвращает false
```

<a id="sym-1767673"></a>

## boost::variant::type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2075 · function

```
const boost::typeindex::type_info & boost::variant::type() const
```

Границы Ctags · строки 2075–2079

```
2077 Объявляет — detail::variant::reflect visitor;
2078 Возвращает this->apply_visitor(visitor)
```

<a id="sym-1767674"></a>

## boost::variant::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2084 · function

```
void boost::variant::operator ==(const U &) const
```

AST · строки 2084–2087

```
2086 Вызывает BOOST_STATIC_ASSERT( false && sizeof(U) )
```

<a id="sym-1767675"></a>

## boost::variant::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2090 · function

```
void boost::variant::operator <(const U &) const
```

AST · строки 2090–2093

```
2092 Вызывает BOOST_STATIC_ASSERT( false && sizeof(U) )
```

<a id="sym-1767676"></a>

## boost::variant::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2096 · function

```
void boost::variant::operator !=(const U &) const
```

AST · строки 2096–2099

```
2098 Вызывает BOOST_STATIC_ASSERT( false && sizeof(U) )
```

<a id="sym-1767677"></a>

## boost::variant::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2102 · function

```
void boost::variant::operator >(const U &) const
```

AST · строки 2102–2105

```
2104 Вызывает BOOST_STATIC_ASSERT( false && sizeof(U) )
```

<a id="sym-1767678"></a>

## boost::variant::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2108 · function

```
void boost::variant::operator <=(const U &) const
```

AST · строки 2108–2111

```
2110 Вызывает BOOST_STATIC_ASSERT( false && sizeof(U) )
```

<a id="sym-1767679"></a>

## boost::variant::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2114 · function

```
void boost::variant::operator >=(const U &) const
```

AST · строки 2114–2117

```
2116 Вызывает BOOST_STATIC_ASSERT( false && sizeof(U) )
```

<a id="sym-1767680"></a>

## boost::variant::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2123 · function

```
bool boost::variant::operator ==(const variant & rhs) const
```

AST · строки 2123–2132

```
2125 Если (this->which() != rhs.which())
2126   Возвращает false
2128 Объявляет — detail::variant::comparer< variant, detail::variant::equal_comp > visitor(*this);
2131 Возвращает rhs.apply_visitor(visitor)
```

<a id="sym-1767681"></a>

## boost::variant::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2134 · function

```
bool boost::variant::operator <(const variant & rhs) const
```

AST · строки 2134–2147

```
2140 Если (this->which() != rhs.which())
2141   Возвращает this->which() < rhs.which()
2143 Объявляет — detail::variant::comparer< variant, detail::variant::less_comp > visitor(*this);
2146 Возвращает rhs.apply_visitor(visitor)
```

<a id="sym-1767682"></a>

## boost::variant::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2151 · function

```
bool boost::variant::operator !=(const variant & rhs) const
```

AST · строки 2151–2154

```
2153 Возвращает !(*this == rhs)
```

<a id="sym-1767683"></a>

## boost::variant::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2156 · function

```
bool boost::variant::operator >(const variant & rhs) const
```

AST · строки 2156–2159

```
2158 Возвращает rhs < *this
```

<a id="sym-1767684"></a>

## boost::variant::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2161 · function

```
bool boost::variant::operator <=(const variant & rhs) const
```

AST · строки 2161–2164

```
2163 Возвращает !(*this > rhs)
```

<a id="sym-1767685"></a>

## boost::variant::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2166 · function

```
bool boost::variant::operator >=(const variant & rhs) const
```

AST · строки 2166–2169

```
2168 Возвращает !(*this < rhs)
```

<a id="sym-1767686"></a>

## boost::variant::internal_apply_visitor_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2187 · function

```
BOOST_FORCEINLINE typename Visitor::result_type boost::variant::internal_apply_visitor_impl(int internal_which,int logical_which,Visitor & visitor,VoidPtrCV storage)
```

AST · строки 2187–2208

```
2194 Операция — typedef mpl::int_<0> first_which;
2195 Операция — typedef typename mpl::begin<internal_types>::type first_it;
2196 Операция — typedef typename mpl::end<internal_types>::type last_it;
2198 Операция — typedef detail::variant::visitation_impl_step< first_it, last_it > first_step;
2202 Возвращает detail::variant::visitation_impl( internal_which, logical_which , visitor, storage, mpl::false_() , never_uses_backup_flag() , static_cast<first_which*>(0), static_cast<first_step*>(0) )
```

<a id="sym-1767687"></a>

## boost::variant::internal_apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2212 · function

```
BOOST_FORCEINLINE typename Visitor::result_type boost::variant::internal_apply_visitor(Visitor & visitor)
```

AST · строки 2212–2217

```
2214 Возвращает internal_apply_visitor_impl( which_, which(), visitor, storage_.address() )
```

<a id="sym-1767688"></a>

## boost::variant::internal_apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2221 · function

```
BOOST_FORCEINLINE typename Visitor::result_type boost::variant::internal_apply_visitor(Visitor & visitor) const
```

AST · строки 2221–2226

```
2223 Возвращает internal_apply_visitor_impl( which_, which(), visitor, storage_.address() )
```

<a id="sym-1767689"></a>

## boost::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2232 · function

```
Visitor::result_type boost::variant::apply_visitor(Visitor & visitor)
```

AST · строки 2232–2236

```
2234 Объявляет — detail::variant::invoke_visitor<Visitor, true> invoker(visitor);
2235 Возвращает this->internal_apply_visitor(invoker)
```

<a id="sym-1767690"></a>

## boost::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2240 · function

```
Visitor::result_type boost::variant::apply_visitor(Visitor & visitor) const
```

AST · строки 2240–2244

```
2242 Объявляет — detail::variant::invoke_visitor<Visitor, true> invoker(visitor);
2243 Возвращает this->internal_apply_visitor(invoker)
```

<a id="sym-1767691"></a>

## boost::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2248 · function

```
Visitor::result_type boost::variant::apply_visitor(Visitor & visitor)
```

AST · строки 2248–2252

```
2250 Объявляет — detail::variant::invoke_visitor<Visitor, false> invoker(visitor);
2251 Возвращает this->internal_apply_visitor(invoker)
```

<a id="sym-1767692"></a>

## boost::variant::apply_visitor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2256 · function

```
Visitor::result_type boost::variant::apply_visitor(Visitor & visitor) const
```

AST · строки 2256–2260

```
2258 Объявляет — detail::variant::invoke_visitor<Visitor, false> invoker(visitor);
2259 Возвращает this->internal_apply_visitor(invoker)
```

<a id="sym-1767693"></a>

## boost::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/variant.hpp, строка 2295 · function

```
void boost::swap(variant<BOOST_VARIANT_ENUM_PARAMS (T)> & lhs,variant<BOOST_VARIANT_ENUM_PARAMS (T)> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 2295–2301

```
2300 Вызывает lhs.swap(rhs)
```

<a id="sym-1767694"></a>

## boost::visitor_ptr_t::visitor_ptr_t

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/visitor_ptr.hpp, строка 58 · function

```
boost::visitor_ptr_t::visitor_ptr_t(visitor_t visitor)
```

AST · строки 58–61

```
59 Инициализирует — : visitor_(visitor)
60 Пустое тело функции.
```

<a id="sym-1767695"></a>

## boost::visitor_ptr_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/visitor_ptr.hpp, строка 66 · function

```
result_type boost::visitor_ptr_t::operator ()(const U &) const
```

AST · строки 66–69

```
68 Вызывает boost::throw_exception(bad_visit())
```

<a id="sym-1767696"></a>

## boost::visitor_ptr_t::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/visitor_ptr.hpp, строка 73 · function

```
result_type boost::visitor_ptr_t::operator ()(argument_fwd_type operand) const
```

Возвращает результат visitor_ с аргументами operand. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает visitor_(operand)
```

<a id="sym-1767697"></a>

## boost::visitor_ptr

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant/visitor_ptr.hpp, строка 81 · function

```
visitor_ptr_t<T,R> boost::visitor_ptr(R (* visitor)(T))
```

AST · строки 81–84

```
83 Возвращает visitor_ptr_t<T,R>(visitor)
```

<a id="sym-1767698"></a>

## boost::throw_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 38 · prototype

```
BOOST_NORETURN void boost::throw_exception(std::exception const & e)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 117](symbols-1610.md#sym-1609679) · [строка 275](symbols-1610.md#sym-1609730) · [строка 161](symbols-1610.md#sym-1609808) · [строка 96](symbols-1610.md#sym-1609811)

<a id="sym-1767699"></a>

## boost::variant2::bad_variant_access::bad_variant_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 53 · function

```
boost::variant2::bad_variant_access::bad_variant_access()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1767700"></a>

## boost::variant2::bad_variant_access::what

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 57 · function

```
char const * boost::variant2::bad_variant_access::what() const
```

AST · строки 57–60

```
59 Возвращает "bad_variant_access"
```

<a id="sym-1767701"></a>

## boost::variant2::detail::throw_bad_variant_access

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 66 · function

```
BOOST_NORETURN void boost::variant2::detail::throw_bad_variant_access()
```

AST · строки 66–77

```
68 Ветка препроцессора — #ifdef BOOST_NO_EXCEPTIONS
70   Вызывает boost::throw_exception( bad_variant_access() )
72   Ветка препроцессора — #else
74     Выбрасывает исключение — throw bad_variant_access();
```

<a id="sym-1767702"></a>

## boost::variant2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 89 · function

```
bool boost::variant2::operator <(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-1767703"></a>

## boost::variant2::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 90 · function

```
bool boost::variant2::operator >(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1767704"></a>

## boost::variant2::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 91 · function

```
bool boost::variant2::operator <=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 91–91

```
91 Возвращает true
```

<a id="sym-1767705"></a>

## boost::variant2::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 92 · function

```
bool boost::variant2::operator >=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 92–92

```
92 Возвращает true
```

<a id="sym-1767706"></a>

## boost::variant2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 93 · function

```
bool boost::variant2::operator ==(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-1767707"></a>

## boost::variant2::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 94 · function

```
bool boost::variant2::operator !=(monostate,monostate)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-1767708"></a>

## boost::variant2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 98 · function

```
bool boost::variant2::operator <(monostate const &,monostate const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1767709"></a>

## boost::variant2::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 99 · function

```
bool boost::variant2::operator >(monostate const &,monostate const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-1767710"></a>

## boost::variant2::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 100 · function

```
bool boost::variant2::operator <=(monostate const &,monostate const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1767711"></a>

## boost::variant2::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 101 · function

```
bool boost::variant2::operator >=(monostate const &,monostate const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 101–101

```
101 Возвращает true
```

<a id="sym-1767712"></a>

## boost::variant2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 102 · function

```
bool boost::variant2::operator ==(monostate const &,monostate const &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-1767713"></a>

## boost::variant2::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 103 · function

```
bool boost::variant2::operator !=(monostate const &,monostate const &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–103

```
103 Возвращает false
```

<a id="sym-1767714"></a>

## boost::variant2::holds_alternative

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 318 · function

```
bool boost::variant2::holds_alternative(variant<T...> const & v)
```

AST · строки 318–322

```
320 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
321 Возвращает v.index() == mp11::mp_find<variant<T...>, U>::value
```

<a id="sym-1767715"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 326 · function

```
variant_alternative_t<I,variant<T...>> & boost::variant2::get(variant<T...> & v)
```

Границы Ctags · строки 326–330

```
328 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
329 Возвращает ( v.index() != I? detail::throw_bad_variant_access(): (void)0 ), v._get_impl( mp11::mp_size_t<I>() )
```

<a id="sym-1767716"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 332 · function

```
variant_alternative_t<I,variant<T...>> && boost::variant2::get(variant<T...> && v)
```

Границы Ctags с фрагментами · строки 332–346

```
334 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
336 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_MSVC, < 1930)
338   Возвращает ( v.index() != I? detail::throw_bad_variant_access(): (void)0 ), std::move( v._get_impl( mp11::mp_size_t<I>() ) )
340   Ветка препроцессора — #else
342     Если ( v.index() != I )
342       Вызывает detail::throw_bad_variant_access()
343     Возвращает std::move( v._get_impl( mp11::mp_size_t<I>() ) )
```

<a id="sym-1767717"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 348 · function

```
variant_alternative_t<I,variant<T...>> const & boost::variant2::get(variant<T...> const & v)
```

Границы Ctags · строки 348–352

```
350 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
351 Возвращает ( v.index() != I? detail::throw_bad_variant_access(): (void)0 ), v._get_impl( mp11::mp_size_t<I>() )
```

<a id="sym-1767718"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 354 · function

```
variant_alternative_t<I,variant<T...>> const && boost::variant2::get(variant<T...> const && v)
```

Границы Ctags с фрагментами · строки 354–368

```
356 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
358 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_MSVC, < 1930)
360   Возвращает ( v.index() != I? detail::throw_bad_variant_access(): (void)0 ), std::move( v._get_impl( mp11::mp_size_t<I>() ) )
362   Ветка препроцессора — #else
364     Если ( v.index() != I )
364       Вызывает detail::throw_bad_variant_access()
365     Возвращает std::move( v._get_impl( mp11::mp_size_t<I>() ) )
```

<a id="sym-1767719"></a>

## boost::variant2::unsafe_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 378 · function

```
variant_alternative_t<I,variant<T...>> & boost::variant2::unsafe_get(variant<T...> & v)
```

Границы Ctags с фрагментами · строки 378–385

```
380 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
382 Вызывает BOOST_VARIANT2_CX14_ASSERT( v.index() == I )
384 Возвращает v._get_impl( mp11::mp_size_t<I>() )
```

<a id="sym-1767720"></a>

## boost::variant2::unsafe_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 387 · function

```
variant_alternative_t<I,variant<T...>> && boost::variant2::unsafe_get(variant<T...> && v)
```

Границы Ctags с фрагментами · строки 387–394

```
389 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
391 Вызывает BOOST_VARIANT2_CX14_ASSERT( v.index() == I )
393 Возвращает std::move( v._get_impl( mp11::mp_size_t<I>() ) )
```

<a id="sym-1767721"></a>

## boost::variant2::unsafe_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 396 · function

```
variant_alternative_t<I,variant<T...>> const & boost::variant2::unsafe_get(variant<T...> const & v)
```

Границы Ctags с фрагментами · строки 396–403

```
398 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
400 Вызывает BOOST_VARIANT2_CX14_ASSERT( v.index() == I )
402 Возвращает v._get_impl( mp11::mp_size_t<I>() )
```

<a id="sym-1767722"></a>

## boost::variant2::unsafe_get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 405 · function

```
variant_alternative_t<I,variant<T...>> const && boost::variant2::unsafe_get(variant<T...> const && v)
```

Границы Ctags с фрагментами · строки 405–412

```
407 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
409 Вызывает BOOST_VARIANT2_CX14_ASSERT( v.index() == I )
411 Возвращает std::move( v._get_impl( mp11::mp_size_t<I>() ) )
```

<a id="sym-1767723"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 416 · function

```
U & boost::variant2::get(variant<T...> & v)
```

Границы Ctags · строки 416–423

```
418 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
420 Операция — using I = mp11::mp_find<variant<T...>, U>;
422 Возвращает ( v.index() != I::value? detail::throw_bad_variant_access(): (void)0 ), v._get_impl( I() )
```

<a id="sym-1767724"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 425 · function

```
U && boost::variant2::get(variant<T...> && v)
```

Границы Ctags с фрагментами · строки 425–441

```
427 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
429 Операция — using I = mp11::mp_find<variant<T...>, U>;
431 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_MSVC, < 1930)
433   Возвращает ( v.index() != I::value? detail::throw_bad_variant_access(): (void)0 ), std::move( v._get_impl( I() ) )
435   Ветка препроцессора — #else
437     Если ( v.index() != I::value )
437       Вызывает detail::throw_bad_variant_access()
438     Возвращает std::move( v._get_impl( I() ) )
```

<a id="sym-1767725"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 443 · function

```
U const & boost::variant2::get(variant<T...> const & v)
```

Границы Ctags · строки 443–450

```
445 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
447 Операция — using I = mp11::mp_find<variant<T...>, U>;
449 Возвращает ( v.index() != I::value? detail::throw_bad_variant_access(): (void)0 ), v._get_impl( I() )
```

<a id="sym-1767726"></a>

## boost::variant2::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 452 · function

```
U const && boost::variant2::get(variant<T...> const && v)
```

Границы Ctags с фрагментами · строки 452–468

```
454 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
456 Операция — using I = mp11::mp_find<variant<T...>, U>;
458 Ветка препроцессора — #if !BOOST_WORKAROUND(BOOST_MSVC, < 1930)
460   Возвращает ( v.index() != I::value? detail::throw_bad_variant_access(): (void)0 ), std::move( v._get_impl( I() ) )
462   Ветка препроцессора — #else
464     Если ( v.index() != I::value )
464       Вызывает detail::throw_bad_variant_access()
465     Возвращает std::move( v._get_impl( I() ) )
```

<a id="sym-1767727"></a>

## boost::variant2::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 472 · function

```
std::add_pointer<variant_alternative_t<I,variant<T...>>>::type boost::variant2::get_if(variant<T...> * v)
```

AST · строки 472–476

```
474 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
475 Возвращает v && v->index() == I? &v->_get_impl( mp11::mp_size_t<I>() ): 0
```

<a id="sym-1767728"></a>

## boost::variant2::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 478 · function

```
std::add_pointer<const variant_alternative_t<I,variant<T...>>>::type boost::variant2::get_if(variant<T...> const * v)
```

AST · строки 478–482

```
480 Операция — static_assert( I < sizeof...(T), "Index out of bounds" );
481 Возвращает v && v->index() == I? &v->_get_impl( mp11::mp_size_t<I>() ): 0
```

<a id="sym-1767729"></a>

## boost::variant2::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 484 · function

```
std::add_pointer<U>::type boost::variant2::get_if(variant<T...> * v)
```

AST · строки 484–491

```
486 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
488 Операция — using I = mp11::mp_find<variant<T...>, U>;
490 Возвращает v && v->index() == I::value? &v->_get_impl( I() ): 0
```

<a id="sym-1767730"></a>

## boost::variant2::get_if

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 493 · function

```
std::add_pointer<U const>::type boost::variant2::get_if(variant<T...> const * v)
```

AST · строки 493–500

```
495 Операция — static_assert( mp11::mp_count<variant<T...>, U>::value == 1, "The type must occur exactly once in the list of variant alternatives" );
497 Операция — using I = mp11::mp_find<variant<T...>, U>;
499 Возвращает v && v->index() == I::value? &v->_get_impl( I() ): 0
```

<a id="sym-1767731"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 552 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<0>,A &&...a)
```

AST · строки 552–554

```
552 Инициализирует — : first_( std::forward<A>(a)... )
553 Пустое тело функции.
```

<a id="sym-1767732"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 556 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 556–558

```
556 Инициализирует — : rest_( mp11::mp_size_t<I-1>(), std::forward<A>(a)... )
557 Пустое тело функции.
```

<a id="sym-1767733"></a>

## boost::variant2::detail::variant_storage_impl::~variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 560 · function

```
boost::variant2::detail::variant_storage_impl::~variant_storage_impl()
```

AST · строки 560–562

```
561 Пустое тело функции.
```

<a id="sym-1767734"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 564 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<0>,A &&...a)
```

AST · строки 564–567

```
566 Операция — ::new( &first_ ) T1( std::forward<A>(a)... )
```

<a id="sym-1767735"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 569 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 569–572

```
571 Вызывает rest_.emplace( mp11::mp_size_t<I-1>(), std::forward<A>(a)... )
```

<a id="sym-1767736"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 574 · function

```
BOOST_CXX14_CONSTEXPR T1 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>)
```

Границы Ctags · строки 574–574

```
574 Возвращает first_
```

<a id="sym-1767737"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 575 · function

```
T1 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>) const
```

Границы Ctags · строки 575–575

```
575 Возвращает first_
```

<a id="sym-1767738"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 577 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<mp11::mp_list<T...>,I-1> & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>)
```

AST · строки 577–577

```
577 Возвращает rest_.get( mp11::mp_size_t<I-1>() )
```

<a id="sym-1767739"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 578 · function

```
mp11::mp_at_c<mp11::mp_list<T...>,I-1> const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>) const
```

Границы Ctags · строки 578–578

```
578 Возвращает rest_.get( mp11::mp_size_t<I-1>() )
```

<a id="sym-1767740"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 596 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<0>,A &&...a)
```

AST · строки 596–596

```
596 Инициализирует — : t0_( std::forward<A>(a)... )
596 Пустое тело функции.
```

<a id="sym-1767741"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 597 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<1>,A &&...a)
```

AST · строки 597–597

```
597 Инициализирует — : t1_( std::forward<A>(a)... )
597 Пустое тело функции.
```

<a id="sym-1767742"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 598 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<2>,A &&...a)
```

AST · строки 598–598

```
598 Инициализирует — : t2_( std::forward<A>(a)... )
598 Пустое тело функции.
```

<a id="sym-1767743"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 599 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<3>,A &&...a)
```

AST · строки 599–599

```
599 Инициализирует — : t3_( std::forward<A>(a)... )
599 Пустое тело функции.
```

<a id="sym-1767744"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 600 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<4>,A &&...a)
```

AST · строки 600–600

```
600 Инициализирует — : t4_( std::forward<A>(a)... )
600 Пустое тело функции.
```

<a id="sym-1767745"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 601 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<5>,A &&...a)
```

AST · строки 601–601

```
601 Инициализирует — : t5_( std::forward<A>(a)... )
601 Пустое тело функции.
```

<a id="sym-1767746"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 602 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<6>,A &&...a)
```

AST · строки 602–602

```
602 Инициализирует — : t6_( std::forward<A>(a)... )
602 Пустое тело функции.
```

<a id="sym-1767747"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 603 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<7>,A &&...a)
```

AST · строки 603–603

```
603 Инициализирует — : t7_( std::forward<A>(a)... )
603 Пустое тело функции.
```

<a id="sym-1767748"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 604 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<8>,A &&...a)
```

AST · строки 604–604

```
604 Инициализирует — : t8_( std::forward<A>(a)... )
604 Пустое тело функции.
```

<a id="sym-1767749"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 605 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<9>,A &&...a)
```

AST · строки 605–605

```
605 Инициализирует — : t9_( std::forward<A>(a)... )
605 Пустое тело функции.
```

<a id="sym-1767750"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 607 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 607–607

```
607 Инициализирует — : rest_( mp11::mp_size_t<I-10>(), std::forward<A>(a)... )
607 Пустое тело функции.
```

<a id="sym-1767751"></a>

## boost::variant2::detail::variant_storage_impl::~variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 609 · function

```
boost::variant2::detail::variant_storage_impl::~variant_storage_impl()
```

AST · строки 609–611

```
610 Пустое тело функции.
```

<a id="sym-1767752"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 613 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<0>,A &&...a)
```

AST · строки 613–613

```
613 Операция — ::new( &t0_ ) T0( std::forward<A>(a)... )
```

<a id="sym-1767753"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 614 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<1>,A &&...a)
```

AST · строки 614–614

```
614 Операция — ::new( &t1_ ) T1( std::forward<A>(a)... )
```

<a id="sym-1767754"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 615 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<2>,A &&...a)
```

AST · строки 615–615

```
615 Операция — ::new( &t2_ ) T2( std::forward<A>(a)... )
```

<a id="sym-1767755"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 616 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<3>,A &&...a)
```

AST · строки 616–616

```
616 Операция — ::new( &t3_ ) T3( std::forward<A>(a)... )
```

<a id="sym-1767756"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 617 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<4>,A &&...a)
```

AST · строки 617–617

```
617 Операция — ::new( &t4_ ) T4( std::forward<A>(a)... )
```

<a id="sym-1767757"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 618 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<5>,A &&...a)
```

AST · строки 618–618

```
618 Операция — ::new( &t5_ ) T5( std::forward<A>(a)... )
```

<a id="sym-1767758"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 619 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<6>,A &&...a)
```

AST · строки 619–619

```
619 Операция — ::new( &t6_ ) T6( std::forward<A>(a)... )
```

<a id="sym-1767759"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 620 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<7>,A &&...a)
```

AST · строки 620–620

```
620 Операция — ::new( &t7_ ) T7( std::forward<A>(a)... )
```

<a id="sym-1767760"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 621 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<8>,A &&...a)
```

AST · строки 621–621

```
621 Операция — ::new( &t8_ ) T8( std::forward<A>(a)... )
```

<a id="sym-1767761"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 622 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<9>,A &&...a)
```

AST · строки 622–622

```
622 Операция — ::new( &t9_ ) T9( std::forward<A>(a)... )
```

<a id="sym-1767762"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 624 · function

```
void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 624–627

```
626 Вызывает rest_.emplace( mp11::mp_size_t<I-10>(), std::forward<A>(a)... )
```

<a id="sym-1767763"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 629 · function

```
BOOST_CXX14_CONSTEXPR T0 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>)
```

Границы Ctags · строки 629–629

```
629 Возвращает t0_
```

<a id="sym-1767764"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 630 · function

```
T0 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>) const
```

Границы Ctags · строки 630–630

```
630 Возвращает t0_
```

<a id="sym-1767765"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 632 · function

```
BOOST_CXX14_CONSTEXPR T1 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<1>)
```

Границы Ctags · строки 632–632

```
632 Возвращает t1_
```

<a id="sym-1767766"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 633 · function

```
T1 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<1>) const
```

Границы Ctags · строки 633–633

```
633 Возвращает t1_
```

<a id="sym-1767767"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 635 · function

```
BOOST_CXX14_CONSTEXPR T2 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<2>)
```

Границы Ctags · строки 635–635

```
635 Возвращает t2_
```

<a id="sym-1767768"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 636 · function

```
T2 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<2>) const
```

Границы Ctags · строки 636–636

```
636 Возвращает t2_
```

<a id="sym-1767769"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 638 · function

```
BOOST_CXX14_CONSTEXPR T3 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<3>)
```

Границы Ctags · строки 638–638

```
638 Возвращает t3_
```

<a id="sym-1767770"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 639 · function

```
T3 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<3>) const
```

Границы Ctags · строки 639–639

```
639 Возвращает t3_
```

<a id="sym-1767771"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 641 · function

```
BOOST_CXX14_CONSTEXPR T4 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<4>)
```

Границы Ctags · строки 641–641

```
641 Возвращает t4_
```

<a id="sym-1767772"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 642 · function

```
T4 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<4>) const
```

Границы Ctags · строки 642–642

```
642 Возвращает t4_
```

<a id="sym-1767773"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 644 · function

```
BOOST_CXX14_CONSTEXPR T5 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<5>)
```

Границы Ctags · строки 644–644

```
644 Возвращает t5_
```

<a id="sym-1767774"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 645 · function

```
T5 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<5>) const
```

Границы Ctags · строки 645–645

```
645 Возвращает t5_
```

<a id="sym-1767775"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 647 · function

```
BOOST_CXX14_CONSTEXPR T6 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<6>)
```

Границы Ctags · строки 647–647

```
647 Возвращает t6_
```

<a id="sym-1767776"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 648 · function

```
T6 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<6>) const
```

Границы Ctags · строки 648–648

```
648 Возвращает t6_
```

<a id="sym-1767777"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 650 · function

```
BOOST_CXX14_CONSTEXPR T7 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<7>)
```

Границы Ctags · строки 650–650

```
650 Возвращает t7_
```

<a id="sym-1767778"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 651 · function

```
T7 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<7>) const
```

Границы Ctags · строки 651–651

```
651 Возвращает t7_
```

<a id="sym-1767779"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 653 · function

```
BOOST_CXX14_CONSTEXPR T8 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<8>)
```

Границы Ctags · строки 653–653

```
653 Возвращает t8_
```

<a id="sym-1767780"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 654 · function

```
T8 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<8>) const
```

Границы Ctags · строки 654–654

```
654 Возвращает t8_
```

<a id="sym-1767781"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 656 · function

```
BOOST_CXX14_CONSTEXPR T9 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<9>)
```

Границы Ctags · строки 656–656

```
656 Возвращает t9_
```

<a id="sym-1767782"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 657 · function

```
T9 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<9>) const
```

Границы Ctags · строки 657–657

```
657 Возвращает t9_
```

<a id="sym-1767783"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 659 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<mp11::mp_list<T...>,I-10> & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>)
```

AST · строки 659–659

```
659 Возвращает rest_.get( mp11::mp_size_t<I-10>() )
```

<a id="sym-1767784"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 660 · function

```
mp11::mp_at_c<mp11::mp_list<T...>,I-10> const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>) const
```

Границы Ctags · строки 660–660

```
660 Возвращает rest_.get( mp11::mp_size_t<I-10>() )
```

<a id="sym-1767785"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 669 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<0>,A &&...a)
```

AST · строки 669–671

```
669 Инициализирует — : first_( std::forward<A>(a)... )
670 Пустое тело функции.
```

<a id="sym-1767786"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 673 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 673–675

```
673 Инициализирует — : rest_( mp11::mp_size_t<I-1>(), std::forward<A>(a)... )
674 Пустое тело функции.
```

<a id="sym-1767787"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 677 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<0>,A &&...a)
```

AST · строки 677–680

```
679 Операция — ::new( &first_ ) T1( std::forward<A>(a)... )
```

<a id="sym-1767788"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 682 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<I>,A &&...a)
```

AST · строки 682–685

```
684 Вызывает rest_.emplace( mp11::mp_size_t<I-1>(), std::forward<A>(a)... )
```

<a id="sym-1767789"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 687 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_true,mp11::mp_size_t<I>,A &&...a)
```

AST · строки 687–703

```
689 Ветка препроцессора — #if defined(BOOST_GCC) && (__GNUC__ >= 7)
690   Операция — # pragma GCC diagnostic push
692   Операция — # pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
693   Ветка препроцессора — #if __GNUC__ >= 12
695     Операция — # pragma GCC diagnostic ignored "-Wuninitialized"
698 Записывает в *this значение variant_storage_impl( mp11::mp_size_t<I>(), std::forward<A>(a)... )
700 Ветка препроцессора — #if defined(BOOST_GCC) && (__GNUC__ >= 7)
701   Операция — # pragma GCC diagnostic pop
```

<a id="sym-1767790"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 705 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 705–708

```
707 Вызывает this->emplace_impl( mp11::mp_all<detail::is_trivially_move_assignable<T1>, detail::is_trivially_move_assignable<T>...>(), mp11::mp_size_t<I>(), std::forward<A>(a)... )
```

<a id="sym-1767791"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 710 · function

```
BOOST_CXX14_CONSTEXPR T1 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>)
```

Границы Ctags · строки 710–710

```
710 Возвращает first_
```

<a id="sym-1767792"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 711 · function

```
T1 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>) const
```

Границы Ctags · строки 711–711

```
711 Возвращает first_
```

<a id="sym-1767793"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 713 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<mp11::mp_list<T...>,I-1> & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>)
```

AST · строки 713–713

```
713 Возвращает rest_.get( mp11::mp_size_t<I-1>() )
```

<a id="sym-1767794"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 714 · function

```
mp11::mp_at_c<mp11::mp_list<T...>,I-1> const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>) const
```

Границы Ctags · строки 714–714

```
714 Возвращает rest_.get( mp11::mp_size_t<I-1>() )
```

<a id="sym-1767795"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 732 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<0>,A &&...a)
```

AST · строки 732–732

```
732 Инициализирует — : t0_( std::forward<A>(a)... )
732 Пустое тело функции.
```

<a id="sym-1767796"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 733 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<1>,A &&...a)
```

AST · строки 733–733

```
733 Инициализирует — : t1_( std::forward<A>(a)... )
733 Пустое тело функции.
```

<a id="sym-1767797"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 734 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<2>,A &&...a)
```

AST · строки 734–734

```
734 Инициализирует — : t2_( std::forward<A>(a)... )
734 Пустое тело функции.
```

<a id="sym-1767798"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 735 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<3>,A &&...a)
```

AST · строки 735–735

```
735 Инициализирует — : t3_( std::forward<A>(a)... )
735 Пустое тело функции.
```

<a id="sym-1767799"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 736 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<4>,A &&...a)
```

AST · строки 736–736

```
736 Инициализирует — : t4_( std::forward<A>(a)... )
736 Пустое тело функции.
```

<a id="sym-1767800"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 737 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<5>,A &&...a)
```

AST · строки 737–737

```
737 Инициализирует — : t5_( std::forward<A>(a)... )
737 Пустое тело функции.
```

<a id="sym-1767801"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 738 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<6>,A &&...a)
```

AST · строки 738–738

```
738 Инициализирует — : t6_( std::forward<A>(a)... )
738 Пустое тело функции.
```

<a id="sym-1767802"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 739 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<7>,A &&...a)
```

AST · строки 739–739

```
739 Инициализирует — : t7_( std::forward<A>(a)... )
739 Пустое тело функции.
```

<a id="sym-1767803"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 740 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<8>,A &&...a)
```

AST · строки 740–740

```
740 Инициализирует — : t8_( std::forward<A>(a)... )
740 Пустое тело функции.
```

<a id="sym-1767804"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 741 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<9>,A &&...a)
```

AST · строки 741–741

```
741 Инициализирует — : t9_( std::forward<A>(a)... )
741 Пустое тело функции.
```

<a id="sym-1767805"></a>

## boost::variant2::detail::variant_storage_impl::variant_storage_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 743 · function

```
boost::variant2::detail::variant_storage_impl::variant_storage_impl(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 743–743

```
743 Инициализирует — : rest_( mp11::mp_size_t<I-10>(), std::forward<A>(a)... )
743 Пустое тело функции.
```

<a id="sym-1767806"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 745 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<0>,A &&...a)
```

AST · строки 745–745

```
745 Операция — ::new( &t0_ ) T0( std::forward<A>(a)... )
```

<a id="sym-1767807"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 746 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<1>,A &&...a)
```

AST · строки 746–746

```
746 Операция — ::new( &t1_ ) T1( std::forward<A>(a)... )
```

<a id="sym-1767808"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 747 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<2>,A &&...a)
```

AST · строки 747–747

```
747 Операция — ::new( &t2_ ) T2( std::forward<A>(a)... )
```

<a id="sym-1767809"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 748 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<3>,A &&...a)
```

AST · строки 748–748

```
748 Операция — ::new( &t3_ ) T3( std::forward<A>(a)... )
```

<a id="sym-1767810"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 749 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<4>,A &&...a)
```

AST · строки 749–749

```
749 Операция — ::new( &t4_ ) T4( std::forward<A>(a)... )
```

<a id="sym-1767811"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 750 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<5>,A &&...a)
```

AST · строки 750–750

```
750 Операция — ::new( &t5_ ) T5( std::forward<A>(a)... )
```

<a id="sym-1767812"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 751 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<6>,A &&...a)
```

AST · строки 751–751

```
751 Операция — ::new( &t6_ ) T6( std::forward<A>(a)... )
```

<a id="sym-1767813"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 752 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<7>,A &&...a)
```

AST · строки 752–752

```
752 Операция — ::new( &t7_ ) T7( std::forward<A>(a)... )
```

<a id="sym-1767814"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 753 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<8>,A &&...a)
```

AST · строки 753–753

```
753 Операция — ::new( &t8_ ) T8( std::forward<A>(a)... )
```

<a id="sym-1767815"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 754 · function

```
void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<9>,A &&...a)
```

AST · строки 754–754

```
754 Операция — ::new( &t9_ ) T9( std::forward<A>(a)... )
```

<a id="sym-1767816"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 756 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_false,mp11::mp_size_t<I>,A &&...a)
```

AST · строки 756–759

```
758 Вызывает rest_.emplace( mp11::mp_size_t<I-10>(), std::forward<A>(a)... )
```

<a id="sym-1767817"></a>

## boost::variant2::detail::variant_storage_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 761 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_storage_impl::emplace_impl(mp11::mp_true,mp11::mp_size_t<I>,A &&...a)
```

AST · строки 761–764

```
763 Записывает в *this значение variant_storage_impl( mp11::mp_size_t<I>(), std::forward<A>(a)... )
```

<a id="sym-1767818"></a>

## boost::variant2::detail::variant_storage_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 766 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_storage_impl::emplace(mp11::mp_size_t<I>,A &&...a)
```

AST · строки 766–780

```
768 Вызывает this->emplace_impl( mp11::mp_all< detail::is_trivially_move_assignable<T0>, detail::is_trivially_move_assignable<T1>, detail::is_trivially_move_assignable<T2>, detail::is_trivially_move_assignable<T3>, detail::is_trivially_move_assignable<T4>, detail::is_trivially_move_assignable<T5>, detail::is_trivially_move_assignable<T6>, detail::is_trivially_move_assignable<T7>, detail::is_trivially_move_assignable<T8>, detail::is_trivially_move_assignable<T9>, detail::is_trivially_move_assignable<T>...>(), mp11::mp_size_t<I>(), std::forward<A>(a)... )
```

<a id="sym-1767819"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 782 · function

```
BOOST_CXX14_CONSTEXPR T0 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>)
```

Границы Ctags · строки 782–782

```
782 Возвращает t0_
```

<a id="sym-1767820"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 783 · function

```
T0 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<0>) const
```

Границы Ctags · строки 783–783

```
783 Возвращает t0_
```

<a id="sym-1767821"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 785 · function

```
BOOST_CXX14_CONSTEXPR T1 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<1>)
```

Границы Ctags · строки 785–785

```
785 Возвращает t1_
```

<a id="sym-1767822"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 786 · function

```
T1 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<1>) const
```

Границы Ctags · строки 786–786

```
786 Возвращает t1_
```

<a id="sym-1767823"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 788 · function

```
BOOST_CXX14_CONSTEXPR T2 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<2>)
```

Границы Ctags · строки 788–788

```
788 Возвращает t2_
```

<a id="sym-1767824"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 789 · function

```
T2 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<2>) const
```

Границы Ctags · строки 789–789

```
789 Возвращает t2_
```

<a id="sym-1767825"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 791 · function

```
BOOST_CXX14_CONSTEXPR T3 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<3>)
```

Границы Ctags · строки 791–791

```
791 Возвращает t3_
```

<a id="sym-1767826"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 792 · function

```
T3 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<3>) const
```

Границы Ctags · строки 792–792

```
792 Возвращает t3_
```

<a id="sym-1767827"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 794 · function

```
BOOST_CXX14_CONSTEXPR T4 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<4>)
```

Границы Ctags · строки 794–794

```
794 Возвращает t4_
```

<a id="sym-1767828"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 795 · function

```
T4 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<4>) const
```

Границы Ctags · строки 795–795

```
795 Возвращает t4_
```

<a id="sym-1767829"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 797 · function

```
BOOST_CXX14_CONSTEXPR T5 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<5>)
```

Границы Ctags · строки 797–797

```
797 Возвращает t5_
```

<a id="sym-1767830"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 798 · function

```
T5 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<5>) const
```

Границы Ctags · строки 798–798

```
798 Возвращает t5_
```

<a id="sym-1767831"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 800 · function

```
BOOST_CXX14_CONSTEXPR T6 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<6>)
```

Границы Ctags · строки 800–800

```
800 Возвращает t6_
```

<a id="sym-1767832"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 801 · function

```
T6 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<6>) const
```

Границы Ctags · строки 801–801

```
801 Возвращает t6_
```

<a id="sym-1767833"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 803 · function

```
BOOST_CXX14_CONSTEXPR T7 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<7>)
```

Границы Ctags · строки 803–803

```
803 Возвращает t7_
```

<a id="sym-1767834"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 804 · function

```
T7 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<7>) const
```

Границы Ctags · строки 804–804

```
804 Возвращает t7_
```

<a id="sym-1767835"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 806 · function

```
BOOST_CXX14_CONSTEXPR T8 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<8>)
```

Границы Ctags · строки 806–806

```
806 Возвращает t8_
```

<a id="sym-1767836"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 807 · function

```
T8 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<8>) const
```

Границы Ctags · строки 807–807

```
807 Возвращает t8_
```

<a id="sym-1767837"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 809 · function

```
BOOST_CXX14_CONSTEXPR T9 & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<9>)
```

Границы Ctags · строки 809–809

```
809 Возвращает t9_
```

<a id="sym-1767838"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 810 · function

```
T9 const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<9>) const
```

Границы Ctags · строки 810–810

```
810 Возвращает t9_
```

<a id="sym-1767839"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 812 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<mp11::mp_list<T...>,I-10> & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>)
```

AST · строки 812–812

```
812 Возвращает rest_.get( mp11::mp_size_t<I-10>() )
```

<a id="sym-1767840"></a>

## boost::variant2::detail::variant_storage_impl::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 813 · function

```
mp11::mp_at_c<mp11::mp_list<T...>,I-10> const & boost::variant2::detail::variant_storage_impl::get(mp11::mp_size_t<I>) const
```

Границы Ctags · строки 813–813

```
813 Возвращает rest_.get( mp11::mp_size_t<I-10>() )
```

<a id="sym-1767841"></a>

## boost::variant2::detail::overload::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 822 · prototype

```
void boost::variant2::detail::overload::operator ()() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1767842"></a>

## boost::variant2::detail::overload::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 828 · prototype

```
mp11::mp_identity<T1> boost::variant2::detail::overload::operator ()(T1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1767843"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 884 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl()
```

AST · строки 884–886

```
884 Инициализирует — : st_( mp11::mp_size_t<0>() ), ix_( 0 )
885 Пустое тело функции.
```

<a id="sym-1767844"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 888 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl(I,A &&...a)
```

AST · строки 888–890

```
888 Инициализирует — : st_( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... ), ix_( I::value + 1 )
889 Пустое тело функции.
```

<a id="sym-1767845"></a>

## boost::variant2::detail::variant_base_impl::_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 893 · function

```
void boost::variant2::detail::variant_base_impl::_replace(I,A &&...a)
```

AST · строки 893–899

```
895 Операция — ::new( &st_ ) variant_storage<none, T...>( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... )
897 Операция — static_assert( I::value + 1 <= (std::numeric_limits<index_type>::max)(), "" );
898 Записывает в ix_ значение I::value + 1
```

<a id="sym-1767846"></a>

## boost::variant2::detail::variant_base_impl::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 901 · function

```
std::size_t boost::variant2::detail::variant_base_impl::index() const
```

AST · строки 901–904

```
903 Возвращает ix_ - 1
```

<a id="sym-1767847"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 906 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<variant<T...>,I> & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>)
```

AST · строки 906–913

```
908 Объявляет — std::size_t const J = I+1;
910 Вызывает BOOST_ASSERT( ix_ == J )
912 Возвращает st_.get( mp11::mp_size_t<J>() )
```

<a id="sym-1767848"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 915 · function

```
mp11::mp_at_c<variant<T...>,I> const & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>) const
```

Границы Ctags с фрагментами · строки 915–922

```
919 Вызывает BOOST_VARIANT2_CX14_ASSERT( ix_ == I+1 )
921 Возвращает st_.get( mp11::mp_size_t<I+1>() )
```

<a id="sym-1767849"></a>

## boost::variant2::detail::variant_base_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 924 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_base_impl::emplace_impl(mp11::mp_true,A &&...a)
```

AST · строки 924–932

```
926 Операция — static_assert( std::is_nothrow_constructible<U, A&&...>::value, "Logic error: U must be nothrow constructible from A&&..." );
928 Вызывает st_.emplace( mp11::mp_size_t<J>(), std::forward<A>(a)... )
930 Операция — static_assert( J <= (std::numeric_limits<index_type>::max)(), "" );
931 Записывает в ix_ значение J
```

<a id="sym-1767850"></a>

## boost::variant2::detail::variant_base_impl::emplace_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 934 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_base_impl::emplace_impl(mp11::mp_false,A &&...a)
```

AST · строки 934–944

```
936 Операция — static_assert( std::is_nothrow_move_constructible<U>::value, "Logic error: U must be nothrow move constructible" );
938 Объявляет — U tmp( std::forward<A>(a)... );
940 Вызывает st_.emplace( mp11::mp_size_t<J>(), std::move(tmp) )
942 Операция — static_assert( J <= (std::numeric_limits<index_type>::max)(), "" );
943 Записывает в ix_ значение J
```

<a id="sym-1767851"></a>

## boost::variant2::detail::variant_base_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 946 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_base_impl::emplace(A &&...a)
```

AST · строки 946–952

```
948 Объявляет — std::size_t const J = I+1;
949 Операция — using U = mp11::mp_at_c<variant<T...>, I>;
951 Вызывает this->emplace_impl<J, U>( std::is_nothrow_constructible<U, A&&...>(), std::forward<A>(a)... )
```

<a id="sym-1767852"></a>

## boost::variant2::detail::variant_base_impl::uses_double_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 954 · function

```
bool boost::variant2::detail::variant_base_impl::uses_double_storage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 954–957

```
956 Возвращает false
```

<a id="sym-1767853"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 968 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl()
```

AST · строки 968–970

```
968 Инициализирует — : st_{ { mp11::mp_size_t<0>() }, { mp11::mp_size_t<0>() } }, ix_( 0 )
969 Пустое тело функции.
```

<a id="sym-1767854"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 972 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl(I,A &&...a)
```

AST · строки 972–974

```
972 Инициализирует — : st_{ { mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... }, { mp11::mp_size_t<0>() } }, ix_( ( I::value + 1 ) * 2 )
973 Пустое тело функции.
```

<a id="sym-1767855"></a>

## boost::variant2::detail::variant_base_impl::_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 977 · function

```
void boost::variant2::detail::variant_base_impl::_replace(I,A &&...a)
```

AST · строки 977–983

```
979 Операция — ::new( &st_[ 0 ] ) variant_storage<none, T...>( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... )
981 Операция — static_assert( ( I::value + 1 ) * 2 <= (std::numeric_limits<index_type>::max)(), "" );
982 Записывает в ix_ значение ( I::value + 1 ) * 2
```

<a id="sym-1767856"></a>

## boost::variant2::detail::variant_base_impl::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 985 · function

```
std::size_t boost::variant2::detail::variant_base_impl::index() const
```

AST · строки 985–988

```
987 Возвращает ix_ / 2 - 1
```

<a id="sym-1767857"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 990 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<variant<T...>,I> & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>)
```

AST · строки 990–998

```
992 Вызывает BOOST_ASSERT( index() == I )
994 Объявляет — std::size_t const J = I+1;
996 Объявляет — constexpr mp11::mp_size_t<J> j{};
997 Возвращает st_[ ix_ & 1 ].get( j )
```

<a id="sym-1767858"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1000 · function

```
mp11::mp_at_c<variant<T...>,I> const & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>) const
```

Границы Ctags с фрагментами · строки 1000–1008

```
1002 Вызывает BOOST_VARIANT2_CX14_ASSERT( index() == I )
1007 Возвращает st_[ ix_ & 1 ].get( mp11::mp_size_t<I+1>() )
```

<a id="sym-1767859"></a>

## boost::variant2::detail::variant_base_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1010 · function

```
BOOST_CXX14_CONSTEXPR void boost::variant2::detail::variant_base_impl::emplace(A &&...a)
```

AST · строки 1010–1020

```
1012 Объявляет — std::size_t const J = I+1;
1014 Объявляет — unsigned i2 = 1 - ( ix_ & 1 );
1016 Вызывает st_[ i2 ].emplace( mp11::mp_size_t<J>(), std::forward<A>(a)... )
1018 Операция — static_assert( J * 2 + 1 <= (std::numeric_limits<index_type>::max)(), "" );
1019 Записывает в ix_ значение static_cast<index_type>( J * 2 + i2 )
```

<a id="sym-1767860"></a>

## boost::variant2::detail::variant_base_impl::uses_double_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1022 · function

```
bool boost::variant2::detail::variant_base_impl::uses_double_storage()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1022–1025

```
1024 Возвращает true
```

<a id="sym-1767861"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1036 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl()
```

AST · строки 1036–1038

```
1036 Инициализирует — : st_( mp11::mp_size_t<0>() ), ix_( 0 )
1037 Пустое тело функции.
```

<a id="sym-1767862"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1040 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl(I,A &&...a)
```

AST · строки 1040–1042

```
1040 Инициализирует — : st_( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... ), ix_( I::value + 1 )
1041 Пустое тело функции.
```

<a id="sym-1767863"></a>

## boost::variant2::detail::variant_base_impl::_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1045 · function

```
void boost::variant2::detail::variant_base_impl::_replace(I,A &&...a)
```

AST · строки 1045–1051

```
1047 Операция — ::new( &st_ ) variant_storage<none, T...>( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... )
1049 Операция — static_assert( I::value + 1 <= (std::numeric_limits<index_type>::max)(), "" );
1050 Записывает в ix_ значение I::value + 1
```

<a id="sym-1767864"></a>

## boost::variant2::detail::variant_base_impl::_destroy_L1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1062 · function

```
void boost::variant2::detail::variant_base_impl::_destroy_L1::operator ()(I) const
```

AST · строки 1062–1066

```
1064 Операция — using U = mp11::mp_at<mp11::mp_list<none, T...>, I>;
1065 Вызывает this_->st_.get( I() ).~U()
```

<a id="sym-1767865"></a>

## boost::variant2::detail::variant_base_impl::_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1069 · function

```
void boost::variant2::detail::variant_base_impl::_destroy()
```

AST · строки 1069–1075

```
1071 Если ( ix_ > 0 )
1073   Вызывает mp11::mp_with_index<1 + sizeof...(T)>( ix_, _destroy_L1{ this } )
```

<a id="sym-1767866"></a>

## boost::variant2::detail::variant_base_impl::~variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1077 · function

```
boost::variant2::detail::variant_base_impl::~variant_base_impl()
```

Передаёт управление _destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1080

```
1079 Вызывает _destroy()
```

<a id="sym-1767867"></a>

## boost::variant2::detail::variant_base_impl::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1082 · function

```
std::size_t boost::variant2::detail::variant_base_impl::index() const
```

AST · строки 1082–1085

```
1084 Возвращает ix_ - 1
```

<a id="sym-1767868"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1087 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<variant<T...>,I> & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>)
```

AST · строки 1087–1094

```
1089 Объявляет — std::size_t const J = I+1;
1091 Вызывает BOOST_ASSERT( ix_ == J )
1093 Возвращает st_.get( mp11::mp_size_t<J>() )
```

<a id="sym-1767869"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1096 · function

```
mp11::mp_at_c<variant<T...>,I> const & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>) const
```

Границы Ctags с фрагментами · строки 1096–1103

```
1100 Вызывает BOOST_VARIANT2_CX14_ASSERT( ix_ == I+1 )
1102 Возвращает st_.get( mp11::mp_size_t<I+1>() )
```

<a id="sym-1767870"></a>

## boost::variant2::detail::variant_base_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1105 · function

```
void boost::variant2::detail::variant_base_impl::emplace(A &&...a)
```

AST · строки 1105–1121

```
1107 Объявляет — std::size_t const J = I+1;
1109 Операция — using U = mp11::mp_at_c<variant<T...>, I>;
1111 Операция — static_assert( std::is_nothrow_move_constructible<U>::value, "Logic error: U must be nothrow move constructible" );
1113 Объявляет — U tmp( std::forward<A>(a)... );
1115 Вызывает _destroy()
1117 Вызывает st_.emplace( mp11::mp_size_t<J>(), std::move(tmp) )
1119 Операция — static_assert( J <= (std::numeric_limits<index_type>::max)(), "" );
1120 Записывает в ix_ значение J
```

<a id="sym-1767871"></a>

## boost::variant2::detail::variant_base_impl::uses_double_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1123 · function

```
bool boost::variant2::detail::variant_base_impl::uses_double_storage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1123–1126

```
1125 Возвращает false
```

<a id="sym-1767872"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1141 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl()
```

AST · строки 1141–1143

```
1141 Инициализирует — : st1_( mp11::mp_size_t<0>() ), st2_( mp11::mp_size_t<0>() ), ix_( 0 )
1142 Пустое тело функции.
```

<a id="sym-1767873"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1145 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl(I,A &&...a)
```

AST · строки 1145–1147

```
1145 Инициализирует — : st1_( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... ), st2_( mp11::mp_size_t<0>() ), ix_( ( I::value + 1 ) * 2 )
1146 Пустое тело функции.
```

<a id="sym-1767874"></a>

## boost::variant2::detail::variant_base_impl::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1149 · function

```
BOOST_CXX14_CONSTEXPR variant_storage<none,T...> & boost::variant2::detail::variant_base_impl::storage(unsigned i2)
```

Границы Ctags · строки 1149–1152

```
1151 Возвращает i2 == 0? st1_: st2_
```

<a id="sym-1767875"></a>

## boost::variant2::detail::variant_base_impl::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1154 · function

```
variant_storage<none,T...> const & boost::variant2::detail::variant_base_impl::storage(unsigned i2) const
```

Границы Ctags · строки 1154–1157

```
1156 Возвращает i2 == 0? st1_: st2_
```

<a id="sym-1767876"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1164 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl()
```

AST · строки 1164–1166

```
1164 Инициализирует — : st_{ { mp11::mp_size_t<0>() }, { mp11::mp_size_t<0>() } }, ix_( 0 )
1165 Пустое тело функции.
```

<a id="sym-1767877"></a>

## boost::variant2::detail::variant_base_impl::variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1168 · function

```
boost::variant2::detail::variant_base_impl::variant_base_impl(I,A &&...a)
```

AST · строки 1168–1170

```
1168 Инициализирует — : st_{ { mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... }, { mp11::mp_size_t<0>() } }, ix_( ( I::value + 1 ) * 2 )
1169 Пустое тело функции.
```

<a id="sym-1767878"></a>

## boost::variant2::detail::variant_base_impl::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1172 · function

```
BOOST_CXX14_CONSTEXPR variant_storage<none,T...> & boost::variant2::detail::variant_base_impl::storage(unsigned i2)
```

Границы Ctags · строки 1172–1175

```
1174 Возвращает st_[ i2 ]
```

<a id="sym-1767879"></a>

## boost::variant2::detail::variant_base_impl::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1177 · function

```
variant_storage<none,T...> const & boost::variant2::detail::variant_base_impl::storage(unsigned i2) const
```

Границы Ctags · строки 1177–1180

```
1179 Возвращает st_[ i2 ]
```

<a id="sym-1767880"></a>

## boost::variant2::detail::variant_base_impl::_replace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1185 · function

```
void boost::variant2::detail::variant_base_impl::_replace(I,A &&...a)
```

AST · строки 1185–1191

```
1187 Операция — ::new( &storage( 0 ) ) variant_storage<none, T...>( mp11::mp_size_t<I::value + 1>(), std::forward<A>(a)... )
1189 Операция — static_assert( ( I::value + 1 ) * 2 <= (std::numeric_limits<index_type>::max)(), "" );
1190 Записывает в ix_ значение ( I::value + 1 ) * 2
```

<a id="sym-1767881"></a>

## boost::variant2::detail::variant_base_impl::_destroy_L1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1203 · function

```
void boost::variant2::detail::variant_base_impl::_destroy_L1::operator ()(I) const
```

AST · строки 1203–1207

```
1205 Операция — using U = mp11::mp_at<mp11::mp_list<none, T...>, I>;
1206 Вызывает this_->storage( i2_ ).get( I() ).~U()
```

<a id="sym-1767882"></a>

## boost::variant2::detail::variant_base_impl::_destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1210 · function

```
void boost::variant2::detail::variant_base_impl::_destroy()
```

AST · строки 1210–1213

```
1212 Вызывает mp11::mp_with_index<1 + sizeof...(T)>( ix_ / 2, _destroy_L1{ this, static_cast<unsigned>( ix_ & 1 ) } )
```

<a id="sym-1767883"></a>

## boost::variant2::detail::variant_base_impl::~variant_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1215 · function

```
boost::variant2::detail::variant_base_impl::~variant_base_impl()
```

Передаёт управление _destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1215–1218

```
1217 Вызывает _destroy()
```

<a id="sym-1767884"></a>

## boost::variant2::detail::variant_base_impl::index

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1220 · function

```
std::size_t boost::variant2::detail::variant_base_impl::index() const
```

AST · строки 1220–1223

```
1222 Возвращает ix_ / 2 - 1
```

<a id="sym-1767885"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1225 · function

```
BOOST_CXX14_CONSTEXPR mp11::mp_at_c<variant<T...>,I> & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>)
```

AST · строки 1225–1233

```
1227 Вызывает BOOST_ASSERT( index() == I )
1229 Объявляет — std::size_t const J = I+1;
1231 Объявляет — constexpr mp11::mp_size_t<J> j{};
1232 Возвращает storage( ix_ & 1 ).get( j )
```

<a id="sym-1767886"></a>

## boost::variant2::detail::variant_base_impl::_get_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1235 · function

```
mp11::mp_at_c<variant<T...>,I> const & boost::variant2::detail::variant_base_impl::_get_impl(mp11::mp_size_t<I>) const
```

Границы Ctags с фрагментами · строки 1235–1243

```
1237 Вызывает BOOST_VARIANT2_CX14_ASSERT( index() == I )
1242 Возвращает storage( ix_ & 1 ).get( mp11::mp_size_t<I+1>() )
```

<a id="sym-1767887"></a>

## boost::variant2::detail::variant_base_impl::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1245 · function

```
void boost::variant2::detail::variant_base_impl::emplace(A &&...a)
```

AST · строки 1245–1256

```
1247 Объявляет — std::size_t const J = I+1;
1249 Объявляет — unsigned i2 = 1 - ( ix_ & 1 );
1251 Вызывает storage( i2 ).emplace( mp11::mp_size_t<J>(), std::forward<A>(a)... )
1252 Вызывает _destroy()
1254 Операция — static_assert( J * 2 + 1 <= (std::numeric_limits<index_type>::max)(), "" );
1255 Записывает в ix_ значение static_cast<index_type>( J * 2 + i2 )
```

<a id="sym-1767888"></a>

## boost::variant2::detail::variant_base_impl::uses_double_storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1258 · function

```
bool boost::variant2::detail::variant_base_impl::uses_double_storage()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1258–1261

```
1260 Возвращает true
```

<a id="sym-1767889"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1367 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl()
```

Явное объявление · строки 1367–1367

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767890"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1368 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl(variant_cc_base_impl const &)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767901)

<a id="sym-1767891"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1369 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl(variant_cc_base_impl &&)
```

Явное объявление · строки 1369–1369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767892"></a>

## boost::variant2::detail::variant_cc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1370 · prototype

```
variant_cc_base_impl & boost::variant2::detail::variant_cc_base_impl::operator =(variant_cc_base_impl const &)
```

Явное объявление · строки 1370–1370

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767893"></a>

## boost::variant2::detail::variant_cc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1371 · prototype

```
variant_cc_base_impl & boost::variant2::detail::variant_cc_base_impl::operator =(variant_cc_base_impl &&)
```

Явное объявление · строки 1371–1371

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767894"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1379 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl()
```

Явное объявление · строки 1379–1379

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767895"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1380 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl(variant_cc_base_impl const &)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767901)

<a id="sym-1767896"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1381 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl(variant_cc_base_impl &&)
```

Явное объявление · строки 1381–1381

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767897"></a>

## boost::variant2::detail::variant_cc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1382 · prototype

```
variant_cc_base_impl & boost::variant2::detail::variant_cc_base_impl::operator =(variant_cc_base_impl const &)
```

Явное объявление · строки 1382–1382

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767898"></a>

## boost::variant2::detail::variant_cc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1383 · prototype

```
variant_cc_base_impl & boost::variant2::detail::variant_cc_base_impl::operator =(variant_cc_base_impl &&)
```

Явное объявление · строки 1383–1383

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767899"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1395 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl()
```

Явное объявление · строки 1395–1395

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767900"></a>

## boost::variant2::detail::variant_cc_base_impl::L1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1406 · function

```
void boost::variant2::detail::variant_cc_base_impl::L1::operator ()(I i) const
```

AST · строки 1406–1409

```
1408 Вызывает this_->_replace( i, r._get_impl( i ) )
```

<a id="sym-1767901"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1414 · function

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl(variant_cc_base_impl const & r)
```

AST · строки 1414–1419

```
1416 Инициализирует — : variant_base()
1418 Вызывает mp11::mp_with_index<sizeof...(T)>( r.index(), L1{ this, r } )
```

<a id="sym-1767902"></a>

## boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1423 · prototype

```
boost::variant2::detail::variant_cc_base_impl::variant_cc_base_impl(variant_cc_base_impl &&)
```

Явное объявление · строки 1423–1423

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767903"></a>

## boost::variant2::detail::variant_cc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1427 · prototype

```
variant_cc_base_impl & boost::variant2::detail::variant_cc_base_impl::operator =(variant_cc_base_impl const &)
```

Явное объявление · строки 1427–1427

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767904"></a>

## boost::variant2::detail::variant_cc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1428 · prototype

```
variant_cc_base_impl & boost::variant2::detail::variant_cc_base_impl::operator =(variant_cc_base_impl &&)
```

Явное объявление · строки 1428–1428

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767905"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1445 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl()
```

Явное объявление · строки 1445–1445

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767906"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1446 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl(variant_ca_base_impl const &)
```

Явное объявление · строки 1446–1446

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767907"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1447 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl(variant_ca_base_impl &&)
```

Явное объявление · строки 1447–1447

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767908"></a>

## boost::variant2::detail::variant_ca_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1448 · prototype

```
variant_ca_base_impl & boost::variant2::detail::variant_ca_base_impl::operator =(variant_ca_base_impl const &)
```

Явное объявление · строки 1448–1448

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767909"></a>

## boost::variant2::detail::variant_ca_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1449 · prototype

```
variant_ca_base_impl & boost::variant2::detail::variant_ca_base_impl::operator =(variant_ca_base_impl &&)
```

Явное объявление · строки 1449–1449

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767910"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1457 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl()
```

Явное объявление · строки 1457–1457

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767911"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1458 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl(variant_ca_base_impl const &)
```

Явное объявление · строки 1458–1458

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767912"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1459 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl(variant_ca_base_impl &&)
```

Явное объявление · строки 1459–1459

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767913"></a>

## boost::variant2::detail::variant_ca_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1460 · prototype

```
variant_ca_base_impl & boost::variant2::detail::variant_ca_base_impl::operator =(variant_ca_base_impl const &)
```

Явное объявление · строки 1460–1460

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1767914"></a>

## boost::variant2::detail::variant_ca_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1461 · prototype

```
variant_ca_base_impl & boost::variant2::detail::variant_ca_base_impl::operator =(variant_ca_base_impl &&)
```

Явное объявление · строки 1461–1461

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767915"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1473 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl()
```

Явное объявление · строки 1473–1473

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767916"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1474 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl(variant_ca_base_impl const &)
```

Явное объявление · строки 1474–1474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767917"></a>

## boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1475 · prototype

```
boost::variant2::detail::variant_ca_base_impl::variant_ca_base_impl(variant_ca_base_impl &&)
```

Явное объявление · строки 1475–1475

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767918"></a>

## boost::variant2::detail::variant_ca_base_impl::L3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1486 · function

```
void boost::variant2::detail::variant_ca_base_impl::L3::operator ()(I i) const
```

AST · строки 1486–1489

```
1488 Вызывает this_->template emplace<I::value>( r._get_impl( i ) )
```

<a id="sym-1767919"></a>

## boost::variant2::detail::variant_ca_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1494 · function

```
BOOST_CXX14_CONSTEXPR variant_ca_base_impl & boost::variant2::detail::variant_ca_base_impl::operator =(variant_ca_base_impl const & r)
```

Границы Ctags · строки 1494–1499

```
1497 Вызывает mp11::mp_with_index<sizeof...(T)>( r.index(), L3{ this, r } )
1498 Возвращает *this
```

<a id="sym-1767920"></a>

## boost::variant2::detail::variant_ca_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1503 · prototype

```
variant_ca_base_impl & boost::variant2::detail::variant_ca_base_impl::operator =(variant_ca_base_impl &&)
```

Явное объявление · строки 1503–1503

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767921"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1520 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl()
```

Явное объявление · строки 1520–1520

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767922"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1521 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl(variant_mc_base_impl const &)
```

Явное объявление · строки 1521–1521

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767923"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1522 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl(variant_mc_base_impl &&)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767934)

<a id="sym-1767924"></a>

## boost::variant2::detail::variant_mc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1523 · prototype

```
variant_mc_base_impl & boost::variant2::detail::variant_mc_base_impl::operator =(variant_mc_base_impl const &)
```

Явное объявление · строки 1523–1523

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767925"></a>

## boost::variant2::detail::variant_mc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1524 · prototype

```
variant_mc_base_impl & boost::variant2::detail::variant_mc_base_impl::operator =(variant_mc_base_impl &&)
```

Явное объявление · строки 1524–1524

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767926"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1532 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl()
```

Явное объявление · строки 1532–1532

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767927"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1533 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl(variant_mc_base_impl const &)
```

Явное объявление · строки 1533–1533

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767928"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1534 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl(variant_mc_base_impl &&)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767934)

<a id="sym-1767929"></a>

## boost::variant2::detail::variant_mc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1535 · prototype

```
variant_mc_base_impl & boost::variant2::detail::variant_mc_base_impl::operator =(variant_mc_base_impl const &)
```

Явное объявление · строки 1535–1535

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767930"></a>

## boost::variant2::detail::variant_mc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1536 · prototype

```
variant_mc_base_impl & boost::variant2::detail::variant_mc_base_impl::operator =(variant_mc_base_impl &&)
```

Явное объявление · строки 1536–1536

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767931"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1548 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl()
```

Явное объявление · строки 1548–1548

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767932"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1549 · prototype

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl(variant_mc_base_impl const &)
```

Явное объявление · строки 1549–1549

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767933"></a>

## boost::variant2::detail::variant_mc_base_impl::L2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1560 · function

```
void boost::variant2::detail::variant_mc_base_impl::L2::operator ()(I i) const
```

AST · строки 1560–1563

```
1562 Вызывает this_->_replace( i, std::move( r._get_impl( i ) ) )
```

<a id="sym-1767934"></a>

## boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1568 · function

```
boost::variant2::detail::variant_mc_base_impl::variant_mc_base_impl(variant_mc_base_impl && r)
```

AST · строки 1568–1572

```
1571 Вызывает mp11::mp_with_index<sizeof...(T)>( r.index(), L2{ this, r } )
```

<a id="sym-1767935"></a>

## boost::variant2::detail::variant_mc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1576 · prototype

```
variant_mc_base_impl & boost::variant2::detail::variant_mc_base_impl::operator =(variant_mc_base_impl const &)
```

Явное объявление · строки 1576–1576

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767936"></a>

## boost::variant2::detail::variant_mc_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1577 · prototype

```
variant_mc_base_impl & boost::variant2::detail::variant_mc_base_impl::operator =(variant_mc_base_impl &&)
```

Явное объявление · строки 1577–1577

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767937"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1594 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl()
```

Явное объявление · строки 1594–1594

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767938"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1595 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl(variant_ma_base_impl const &)
```

Явное объявление · строки 1595–1595

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767939"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1596 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl(variant_ma_base_impl &&)
```

Явное объявление · строки 1596–1596

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767940"></a>

## boost::variant2::detail::variant_ma_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1597 · prototype

```
variant_ma_base_impl & boost::variant2::detail::variant_ma_base_impl::operator =(variant_ma_base_impl const &)
```

Явное объявление · строки 1597–1597

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767941"></a>

## boost::variant2::detail::variant_ma_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1598 · prototype

```
variant_ma_base_impl & boost::variant2::detail::variant_ma_base_impl::operator =(variant_ma_base_impl &&)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767952)

<a id="sym-1767942"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1606 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl()
```

Явное объявление · строки 1606–1606

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767943"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1607 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl(variant_ma_base_impl const &)
```

Явное объявление · строки 1607–1607

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767944"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1608 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl(variant_ma_base_impl &&)
```

Явное объявление · строки 1608–1608

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767945"></a>

## boost::variant2::detail::variant_ma_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1609 · prototype

```
variant_ma_base_impl & boost::variant2::detail::variant_ma_base_impl::operator =(variant_ma_base_impl const &)
```

Явное объявление · строки 1609–1609

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767946"></a>

## boost::variant2::detail::variant_ma_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1610 · prototype

```
variant_ma_base_impl & boost::variant2::detail::variant_ma_base_impl::operator =(variant_ma_base_impl &&)
```

[Разбор связанной реализации](symbols-1768.md#sym-1767952)

<a id="sym-1767947"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1622 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl()
```

Явное объявление · строки 1622–1622

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767948"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1623 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl(variant_ma_base_impl const &)
```

Явное объявление · строки 1623–1623

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767949"></a>

## boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1624 · prototype

```
boost::variant2::detail::variant_ma_base_impl::variant_ma_base_impl(variant_ma_base_impl &&)
```

Явное объявление · строки 1624–1624

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1767950"></a>

## boost::variant2::detail::variant_ma_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1628 · prototype

```
variant_ma_base_impl & boost::variant2::detail::variant_ma_base_impl::operator =(variant_ma_base_impl const &)
```

Явное объявление · строки 1628–1628

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1767951"></a>

## boost::variant2::detail::variant_ma_base_impl::L4::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1639 · function

```
void boost::variant2::detail::variant_ma_base_impl::L4::operator ()(I i) const
```

AST · строки 1639–1642

```
1641 Вызывает this_->template emplace<I::value>( std::move( r._get_impl( i ) ) )
```

<a id="sym-1767952"></a>

## boost::variant2::detail::variant_ma_base_impl::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1647 · function

```
variant_ma_base_impl & boost::variant2::detail::variant_ma_base_impl::operator =(variant_ma_base_impl && r)
```

Границы Ctags · строки 1647–1652

```
1650 Вызывает mp11::mp_with_index<sizeof...(T)>( r.index(), L4{ this, r } )
1651 Возвращает *this
```

<a id="sym-1767953"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1670 · function

```
boost::variant2::variant::variant()
```

AST · строки 1670–1674

```
1672 Инициализирует — : variant_base( mp11::mp_size_t<0>() )
1673 Пустое тело функции.
```

<a id="sym-1767954"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1695 · function

```
boost::variant2::variant::variant(U && u)
```

AST · строки 1695–1699

```
1697 Инициализирует — : variant_base( detail::resolve_overload_index<U&&, T...>(), std::forward<U>(u) )
1698 Пустое тело функции.
```

<a id="sym-1767955"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1702 · function

```
boost::variant2::variant::variant(in_place_type_t<U>,A &&...a)
```

AST · строки 1702–1704

```
1702 Инициализирует — : variant_base( I(), std::forward<A>(a)... )
1703 Пустое тело функции.
```

<a id="sym-1767956"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1707 · function

```
boost::variant2::variant::variant(in_place_type_t<U>,std::initializer_list<V> il,A &&...a)
```

AST · строки 1707–1709

```
1707 Инициализирует — : variant_base( I(), il, std::forward<A>(a)... )
1708 Пустое тело функции.
```

<a id="sym-1767957"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1712 · function

```
boost::variant2::variant::variant(in_place_index_t<I>,A &&...a)
```

AST · строки 1712–1714

```
1712 Инициализирует — : variant_base( mp11::mp_size_t<I>(), std::forward<A>(a)... )
1713 Пустое тело функции.
```

<a id="sym-1767958"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1717 · function

```
boost::variant2::variant::variant(in_place_index_t<I>,std::initializer_list<V> il,A &&...a)
```

AST · строки 1717–1719

```
1717 Инициализирует — : variant_base( mp11::mp_size_t<I>(), il, std::forward<A>(a)... )
1718 Пустое тело функции.
```

<a id="sym-1767959"></a>

## boost::variant2::variant::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1731 · function

```
BOOST_CXX14_CONSTEXPR variant & boost::variant2::variant::operator =(U && u)
```

Границы Ctags · строки 1731–1737

```
1734 Объявляет — std::size_t const I = detail::resolve_overload_index<U, T...>::value;
1735 Вызывает this->template emplace<I>( std::forward<U>(u) )
1736 Возвращает *this
```

<a id="sym-1767960"></a>

## boost::variant2::variant::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1743 · function

```
BOOST_CXX14_CONSTEXPR U & boost::variant2::variant::emplace(A &&...a)
```

Границы Ctags · строки 1743–1748

```
1745 Операция — using I = mp11::mp_find<variant<T...>, U>;
1746 Вызывает variant_base::template emplace<I::value>( std::forward<A>(a)... )
1747 Возвращает _get_impl( I() )
```

<a id="sym-1767961"></a>

## boost::variant2::variant::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1752 · function

```
BOOST_CXX14_CONSTEXPR U & boost::variant2::variant::emplace(std::initializer_list<V> il,A &&...a)
```

Границы Ctags · строки 1752–1757

```
1754 Операция — using I = mp11::mp_find<variant<T...>, U>;
1755 Вызывает variant_base::template emplace<I::value>( il, std::forward<A>(a)... )
1756 Возвращает _get_impl( I() )
```

<a id="sym-1767962"></a>

## boost::variant2::variant::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1760 · function

```
BOOST_CXX14_CONSTEXPR variant_alternative_t<I,variant<T...>> & boost::variant2::variant::emplace(A &&...a)
```

Границы Ctags · строки 1760–1764

```
1762 Вызывает variant_base::template emplace<I>( std::forward<A>(a)... )
1763 Возвращает _get_impl( mp11::mp_size_t<I>() )
```

<a id="sym-1767963"></a>

## boost::variant2::variant::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1767 · function

```
BOOST_CXX14_CONSTEXPR variant_alternative_t<I,variant<T...>> & boost::variant2::variant::emplace(std::initializer_list<V> il,A &&...a)
```

Границы Ctags · строки 1767–1771

```
1769 Вызывает variant_base::template emplace<I>( il, std::forward<A>(a)... )
1770 Возвращает _get_impl( mp11::mp_size_t<I>() )
```

<a id="sym-1767964"></a>

## boost::variant2::variant::valueless_by_exception

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1775 · function

```
bool boost::variant2::variant::valueless_by_exception() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1775–1778

```
1777 Возвращает false
```

<a id="sym-1767965"></a>

## boost::variant2::variant::L5::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1793 · function

```
void boost::variant2::variant::L5::operator ()(I i) const
```

AST · строки 1793–1797

```
1795 Объявляет — using std::swap;
1796 Вызывает swap( this_->_get_impl( i ), r._get_impl( i ) )
```

<a id="sym-1767966"></a>

## boost::variant2::variant::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1802 · function

```
void boost::variant2::variant::swap(variant & r)
```

AST · строки 1802–1814

```
1804 Если ( index() == r.index() )
1806   Вызывает mp11::mp_with_index<sizeof...(T)>( index(), L5{ this, r } )
1808 Иначе
1810   Объявляет — variant tmp( std::move(*this) );
1811   Записывает в *this значение std::move( r )
1812   Записывает в r значение std::move( tmp )
```

<a id="sym-1767967"></a>

## boost::variant2::variant::L6::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1829 · function

```
void boost::variant2::variant::L6::operator ()(I i) const
```

AST · строки 1829–1833

```
1831 Операция — using J = mp11::mp_find<mp11::mp_list<T...>, mp11::mp_at<mp11::mp_list<U...>, I>>;
1832 Вызывает this_->_replace( J{}, r._get_impl( i ) )
```

<a id="sym-1767968"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1840 · function

```
boost::variant2::variant::variant(variant<U...> const & r)
```

AST · строки 1840–1844

```
1843 Вызывает mp11::mp_with_index<sizeof...(U)>( r.index(), L6<U...>{ this, r } )
```

<a id="sym-1767969"></a>

## boost::variant2::variant::L7::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1853 · function

```
void boost::variant2::variant::L7::operator ()(I i) const
```

AST · строки 1853–1857

```
1855 Операция — using J = mp11::mp_find<mp11::mp_list<T...>, mp11::mp_at<mp11::mp_list<U...>, I>>;
1856 Вызывает this_->_replace( J{}, std::move( r._get_impl( i ) ) )
```

<a id="sym-1767970"></a>

## boost::variant2::variant::variant

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1864 · function

```
boost::variant2::variant::variant(variant<U...> && r)
```

AST · строки 1864–1868

```
1867 Вызывает mp11::mp_with_index<sizeof...(U)>( r.index(), L7<U...>{ this, r } )
```

<a id="sym-1767971"></a>

## boost::variant2::variant::_subset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1874 · function

```
variant<U...> boost::variant2::variant::_subset_impl(mp11::mp_size_t<J>,V && v)
```

AST · строки 1874–1877

```
1876 Возвращает variant<U...>( in_place_index_t<J>(), std::forward<V>(v) )
```

<a id="sym-1767972"></a>

## boost::variant2::variant::_subset_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1879 · function

```
variant<U...> boost::variant2::variant::_subset_impl(mp11::mp_size_t<sizeof...(U)>,V &&)
```

Передаёт управление detail::throw_bad_variant_access без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1879–1882

```
1881 Вызывает detail::throw_bad_variant_access()
```

<a id="sym-1767973"></a>

## boost::variant2::variant::L8::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1890 · function

```
variant<U...> boost::variant2::variant::L8::operator ()(I i) const
```

AST · строки 1890–1894

```
1892 Операция — using J = mp11::mp_find<mp11::mp_list<U...>, mp11::mp_at<mp11::mp_list<T...>, I>>;
1893 Возвращает this_->_subset_impl<U...>( J{}, this_->_get_impl( i ) )
```

<a id="sym-1767974"></a>

## boost::variant2::variant::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1901 · function

```
BOOST_CXX14_CONSTEXPR variant<U...> boost::variant2::variant::subset()
```

AST · строки 1901–1904

```
1903 Возвращает mp11::mp_with_index<sizeof...(T)>( index(), L8<U...>{ this } )
```

<a id="sym-1767975"></a>

## boost::variant2::variant::L9::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1912 · function

```
variant<U...> boost::variant2::variant::L9::operator ()(I i) const
```

AST · строки 1912–1916

```
1914 Операция — using J = mp11::mp_find<mp11::mp_list<U...>, mp11::mp_at<mp11::mp_list<T...>, I>>;
1915 Возвращает this_->_subset_impl<U...>( J{}, this_->_get_impl( i ) )
```

<a id="sym-1767976"></a>

## boost::variant2::variant::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1923 · function

```
variant<U...> boost::variant2::variant::subset() const
```

AST · строки 1923–1926

```
1925 Возвращает mp11::mp_with_index<sizeof...(T)>( index(), L9<U...>{ this } )
```

<a id="sym-1767977"></a>

## boost::variant2::variant::L10::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1934 · function

```
variant<U...> boost::variant2::variant::L10::operator ()(I i) const
```

AST · строки 1934–1938

```
1936 Операция — using J = mp11::mp_find<mp11::mp_list<U...>, mp11::mp_at<mp11::mp_list<T...>, I>>;
1937 Возвращает this_->_subset_impl<U...>( J{}, std::move( this_->_get_impl( i ) ) )
```

<a id="sym-1767978"></a>

## boost::variant2::variant::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1945 · function

```
BOOST_CXX14_CONSTEXPR variant<U...> boost::variant2::variant::subset()
```

AST · строки 1945–1948

```
1947 Возвращает mp11::mp_with_index<sizeof...(T)>( index(), L10<U...>{ this } )
```

<a id="sym-1767979"></a>

## boost::variant2::variant::L11::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1960 · function

```
variant<U...> boost::variant2::variant::L11::operator ()(I i) const
```

AST · строки 1960–1964

```
1962 Операция — using J = mp11::mp_find<mp11::mp_list<U...>, mp11::mp_at<mp11::mp_list<T...>, I>>;
1963 Возвращает this_->_subset_impl<U...>( J{}, std::move( this_->_get_impl( i ) ) )
```

<a id="sym-1767980"></a>

## boost::variant2::variant::subset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1971 · function

```
variant<U...> boost::variant2::variant::subset() const
```

AST · строки 1971–1974

```
1973 Возвращает mp11::mp_with_index<sizeof...(T)>( index(), L11<U...>{ this } )
```

<a id="sym-1767981"></a>

## boost::variant2::detail::eq_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1989 · function

```
bool boost::variant2::detail::eq_L::operator ()(I i) const
```

AST · строки 1989–1992

```
1991 Возвращает v._get_impl( i ) == w._get_impl( i )
```

<a id="sym-1767982"></a>

## boost::variant2::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 1997 · function

```
bool boost::variant2::operator ==(variant<T...> const & v,variant<T...> const & w)
```

AST · строки 1997–2000

```
1999 Возвращает v.index() == w.index() && mp11::mp_with_index<sizeof...(T)>( v.index(), detail::eq_L<T...>{ v, w } )
```

<a id="sym-1767983"></a>

## boost::variant2::detail::ne_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2010 · function

```
bool boost::variant2::detail::ne_L::operator ()(I i) const
```

AST · строки 2010–2013

```
2012 Возвращает v._get_impl( i ) != w._get_impl( i )
```

<a id="sym-1767984"></a>

## boost::variant2::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2018 · function

```
bool boost::variant2::operator !=(variant<T...> const & v,variant<T...> const & w)
```

AST · строки 2018–2021

```
2020 Возвращает v.index() != w.index() || mp11::mp_with_index<sizeof...(T)>( v.index(), detail::ne_L<T...>{ v, w } )
```

<a id="sym-1767985"></a>

## boost::variant2::detail::lt_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2031 · function

```
bool boost::variant2::detail::lt_L::operator ()(I i) const
```

AST · строки 2031–2034

```
2033 Возвращает v._get_impl( i ) < w._get_impl( i )
```

<a id="sym-1767986"></a>

## boost::variant2::operator <

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2039 · function

```
bool boost::variant2::operator <(variant<T...> const & v,variant<T...> const & w)
```

AST · строки 2039–2042

```
2041 Возвращает v.index() < w.index() || ( v.index() == w.index() && mp11::mp_with_index<sizeof...(T)>( v.index(), detail::lt_L<T...>{ v, w } ) )
```

<a id="sym-1767987"></a>

## boost::variant2::operator >

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2044 · function

```
bool boost::variant2::operator >(variant<T...> const & v,variant<T...> const & w)
```

Результат определяет оператор < для левого операнда w и правого операнда v.

AST · строки 2044–2047

```
2046 Возвращает w < v
```

<a id="sym-1767988"></a>

## boost::variant2::detail::le_L::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2057 · function

```
bool boost::variant2::detail::le_L::operator ()(I i) const
```

AST · строки 2057–2060

```
2059 Возвращает v._get_impl( i ) <= w._get_impl( i )
```

<a id="sym-1767989"></a>

## boost::variant2::operator <=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2065 · function

```
bool boost::variant2::operator <=(variant<T...> const & v,variant<T...> const & w)
```

AST · строки 2065–2068

```
2067 Возвращает v.index() < w.index() || ( v.index() == w.index() && mp11::mp_with_index<sizeof...(T)>( v.index(), detail::le_L<T...>{ v, w } ) )
```

<a id="sym-1767990"></a>

## boost::variant2::operator >=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2070 · function

```
bool boost::variant2::operator >=(variant<T...> const & v,variant<T...> const & w)
```

Результат определяет оператор <= для левого операнда w и правого операнда v.

AST · строки 2070–2073

```
2072 Возвращает w <= v
```

<a id="sym-1767991"></a>

## boost::variant2::detail::extract_variant_base_

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2081 · prototype

```
variant<T...> const & boost::variant2::detail::extract_variant_base_(variant<T...> const &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1767992"></a>

## boost::variant2::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2160 · function

```
detail::Vret<R,F> boost::variant2::visit(F && f)
```

AST · строки 2160–2163

```
2162 Возвращает std::forward<F>(f)()
```

<a id="sym-1767993"></a>

## boost::variant2::detail::visit_L1::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2173 · function

```
Vret<R,F,V1> boost::variant2::detail::visit_L1::operator ()(I) const
```

AST · строки 2173–2176

```
2175 Возвращает std::forward<F>(f)( unsafe_get<I::value>( std::forward<V1>(v1) ) )
```

<a id="sym-1767994"></a>

## boost::variant2::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2181 · function

```
detail::Vret<R,F,V1> boost::variant2::visit(F && f,V1 && v1)
```

AST · строки 2181–2184

```
2183 Возвращает mp11::mp_with_index<detail::variant_base_size<V1>>( v1.index(), detail::visit_L1<R, F, V1>{ std::forward<F>(f), std::forward<V1>(v1) } )
```

<a id="sym-1767995"></a>

## boost::variant2::detail::bind_front_::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2196 · function

```
decltype(std::forward<F> (f)(std::forward<A> (a),std::forward<T> (t)...)) boost::variant2::detail::bind_front_::operator ()(T &&...t)
```

AST · строки 2196–2199

```
2198 Возвращает std::forward<F>(f)( std::forward<A>(a), std::forward<T>(t)... )
```

<a id="sym-1767996"></a>

## boost::variant2::detail::bind_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2202 · function

```
bind_front_<F,A> boost::variant2::detail::bind_front(F && f,A && a)
```

AST · строки 2202–2205

```
2204 Возвращает bind_front_<F, A>{ std::forward<F>(f), std::forward<A>(a) }
```

<a id="sym-1767997"></a>

## boost::variant2::detail::visit_L2::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2214 · function

```
Vret<R,F,V1,V2> boost::variant2::detail::visit_L2::operator ()(I) const
```

AST · строки 2214–2218

```
2216 Объявляет — auto f2 = bind_front( std::forward<F>(f), unsafe_get<I::value>( std::forward<V1>(v1) ) );
2217 Возвращает visit<R>( f2, std::forward<V2>(v2) )
```

<a id="sym-1767998"></a>

## boost::variant2::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2223 · function

```
detail::Vret<R,F,V1,V2> boost::variant2::visit(F && f,V1 && v1,V2 && v2)
```

AST · строки 2223–2226

```
2225 Возвращает mp11::mp_with_index<detail::variant_base_size<V1>>( v1.index(), detail::visit_L2<R, F, V1, V2>{ std::forward<F>(f), std::forward<V1>(v1), std::forward<V2>(v2) } )
```

<a id="sym-1767999"></a>

## boost::variant2::detail::visit_L3::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2239 · function

```
Vret<R,F,V1,V2,V3> boost::variant2::detail::visit_L3::operator ()(I) const
```

AST · строки 2239–2243

```
2241 Объявляет — auto f2 = bind_front( std::forward<F>(f), unsafe_get<I::value>( std::forward<V1>(v1) ) );
2242 Возвращает visit<R>( f2, std::forward<V2>(v2), std::forward<V3>(v3) )
```

<a id="sym-1768000"></a>

## boost::variant2::visit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/variant2/variant.hpp, строка 2248 · function

```
detail::Vret<R,F,V1,V2,V3> boost::variant2::visit(F && f,V1 && v1,V2 && v2,V3 && v3)
```

AST · строки 2248–2251

```
2250 Возвращает mp11::mp_with_index<detail::variant_base_size<V1>>( v1.index(), detail::visit_L3<R, F, V1, V2, V3>{ std::forward<F>(f), std::forward<V1>(v1), std::forward<V2>(v2), std::forward<V3>(v3) } )
```

