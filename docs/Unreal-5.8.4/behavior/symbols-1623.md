# Записи 1622001–1623000

[По модулям](README.md) · [Предыдущий том](symbols-1622.md) · [Следующий том](symbols-1624.md)

<a id="sym-1622001"></a>

## boost::beast::file_stdio::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 84 · function

```
bool boost::beast::file_stdio::is_open() const
```

Результат определяет оператор != для левого операнда f_ и правого операнда nullptr.

AST · строки 84–87

```
86 Возвращает f_ != nullptr
```

<a id="sym-1622002"></a>

## boost::beast::file_stdio::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 95 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_stdio::close(error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622003"></a>

## boost::beast::file_stdio::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 107 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_stdio::open(char const * path,file_mode mode,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622004"></a>

## boost::beast::file_stdio::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 117 · prototype

```
BOOST_BEAST_DECL std::uint64_t boost::beast::file_stdio::size(error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622005"></a>

## boost::beast::file_stdio::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 127 · prototype

```
BOOST_BEAST_DECL std::uint64_t boost::beast::file_stdio::pos(error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622006"></a>

## boost::beast::file_stdio::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 137 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_stdio::seek(std::uint64_t offset,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622007"></a>

## boost::beast::file_stdio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 149 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::file_stdio::read(void * buffer,std::size_t n,error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622008"></a>

## boost::beast::file_stdio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_stdio.hpp, строка 161 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::file_stdio::write(void const * buffer,std::size_t n,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622009"></a>

## boost::beast::file_win32::~file_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 60 · prototype

```
BOOST_BEAST_DECL boost::beast::file_win32::~file_win32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622010"></a>

## boost::beast::file_win32::file_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 66 · prototype

```
boost::beast::file_win32::file_win32()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622011"></a>

## boost::beast::file_win32::file_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 73 · prototype

```
BOOST_BEAST_DECL boost::beast::file_win32::file_win32(file_win32 && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622012"></a>

## boost::beast::file_win32::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 80 · prototype

```
BOOST_BEAST_DECL file_win32 & boost::beast::file_win32::operator =(file_win32 && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622013"></a>

## boost::beast::file_win32::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 84 · function

```
native_handle_type boost::beast::file_win32::native_handle()
```

AST · строки 84–87

```
86 Возвращает h_
```

<a id="sym-1622014"></a>

## boost::beast::file_win32::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 97 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_win32::native_handle(native_handle_type h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622015"></a>

## boost::beast::file_win32::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 101 · function

```
bool boost::beast::file_win32::is_open() const
```

Результат определяет оператор != для левого операнда h_ и правого операнда boost::winapi::INVALID_HANDLE_VALUE_.

AST · строки 101–104

```
103 Возвращает h_ != boost::winapi::INVALID_HANDLE_VALUE_
```

<a id="sym-1622016"></a>

## boost::beast::file_win32::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 112 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_win32::close(error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622017"></a>

## boost::beast::file_win32::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 124 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_win32::open(char const * path,file_mode mode,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622018"></a>

## boost::beast::file_win32::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 134 · prototype

```
BOOST_BEAST_DECL std::uint64_t boost::beast::file_win32::size(error_code & ec) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622019"></a>

## boost::beast::file_win32::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 144 · prototype

```
BOOST_BEAST_DECL std::uint64_t boost::beast::file_win32::pos(error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622020"></a>

## boost::beast::file_win32::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 154 · prototype

```
BOOST_BEAST_DECL void boost::beast::file_win32::seek(std::uint64_t offset,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622021"></a>

## boost::beast::file_win32::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 166 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::file_win32::read(void * buffer,std::size_t n,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622022"></a>

## boost::beast::file_win32::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/file_win32.hpp, строка 178 · prototype

```
BOOST_BEAST_DECL std::size_t boost::beast::file_win32::write(void const * buffer,std::size_t n,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622023"></a>

## boost::beast::basic_flat_buffer::dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 86 · function

```
std::size_t boost::beast::basic_flat_buffer::dist(char const * first,char const * last)
```

AST · строки 86–89

```
88 Возвращает static_cast<std::size_t>(last - first)
```

<a id="sym-1622024"></a>

## boost::beast::basic_flat_buffer::~basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 103 · prototype

```
boost::beast::basic_flat_buffer::~basic_flat_buffer()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622362)

Комментарий исходника

```
Destructor
```

<a id="sym-1622025"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 111 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622363)

Комментарий исходника

```
Constructor

After construction, @ref capacity will return zero, and
@ref max_size will return the largest value which may
be passed to the allocator's `allocate` function.
```

<a id="sym-1622026"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 121 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(std::size_t limit)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622364)

<a id="sym-1622027"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 137 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622365)

<a id="sym-1622028"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 152 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(std::size_t limit,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622366)

Комментарий исходника

```
Constructor

After construction, @ref capacity will return zero, and
@ref max_size will return the specified value of `limit`.

@param limit The desired maximum size.

@param alloc The allocator to use for the object.

@esafe

No-throw guarantee.
```

<a id="sym-1622029"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 173 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer && other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622367)

Комментарий исходника

```
Move Constructor

The container is constructed with the contents of `other`
using move semantics. The maximum size will be the same
as the moved-from object.

Buffer sequences previously obtained from `other` using
@ref data or @ref prepare remain valid after the move.

@param other The object to move from. After the move, the
moved-from object will have zero capacity, zero readable
bytes, and zero writable bytes.

@esafe

No-throw guarantee.
```

<a id="sym-1622030"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 194 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer && other,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622368)

Комментарий исходника

```
Move Constructor

Using `alloc` as the allocator for the new container, the
contents of `other` are moved. If `alloc != other.get_allocator()`,
this results in a copy. The maximum size will be the same
as the moved-from object.

Buffer sequences previously obtained from `other` using
@ref data or @ref prepare become invalid after the move.

@param other The object to move from. After the move,
the moved-from object will have zero capacity, zero readable
bytes, and zero writable bytes.

@param alloc The allocator to use for the object.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of `alloc`.
```

<a id="sym-1622031"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 209 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622369)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

@param other The object to copy from.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of the allocator.
```

<a id="sym-1622032"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 224 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer const & other,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622370)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics and the specified allocator. The maximum
size will be the same as the copied object.

@param other The object to copy from.

@param alloc The allocator to use for the object.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of `alloc`.
```

<a id="sym-1622033"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 240 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer<OtherAlloc> const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622371)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

@param other The object to copy from.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of the allocator.
```

<a id="sym-1622034"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 258 · prototype

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer<OtherAlloc> const & other,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622372)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

@param other The object to copy from.

@param alloc The allocator to use for the object.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of `alloc`.
```

<a id="sym-1622035"></a>

## boost::beast::basic_flat_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 280 · prototype

```
basic_flat_buffer & boost::beast::basic_flat_buffer::operator =(basic_flat_buffer && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622036"></a>

## boost::beast::basic_flat_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 296 · prototype

```
basic_flat_buffer & boost::beast::basic_flat_buffer::operator =(basic_flat_buffer const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622374)

<a id="sym-1622037"></a>

## boost::beast::basic_flat_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 313 · prototype

```
basic_flat_buffer & boost::beast::basic_flat_buffer::operator =(basic_flat_buffer<OtherAlloc> const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622375)

<a id="sym-1622038"></a>

## boost::beast::basic_flat_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 317 · function

```
allocator_type boost::beast::basic_flat_buffer::get_allocator() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–320

```
319 Возвращает this->get()
```

<a id="sym-1622039"></a>

## boost::beast::basic_flat_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 334 · function

```
void boost::beast::basic_flat_buffer::max_size(std::size_t n)
```

Выполняет присваивание max_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в max_ значение n
```

<a id="sym-1622040"></a>

## boost::beast::basic_flat_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 359 · prototype

```
void boost::beast::basic_flat_buffer::reserve(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622376)

<a id="sym-1622041"></a>

## boost::beast::basic_flat_buffer::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 371 · prototype

```
void boost::beast::basic_flat_buffer::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622377)

<a id="sym-1622042"></a>

## boost::beast::basic_flat_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 384 · prototype

```
void boost::beast::basic_flat_buffer::clear()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622378)

<a id="sym-1622043"></a>

## boost::beast::basic_flat_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 404 · function

```
std::size_t boost::beast::basic_flat_buffer::size() const
```

Возвращает результат dist с аргументами in_, out_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает dist(in_, out_)
```

<a id="sym-1622044"></a>

## boost::beast::basic_flat_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 411 · function

```
std::size_t boost::beast::basic_flat_buffer::max_size() const
```

AST · строки 411–414

```
413 Возвращает max_
```

<a id="sym-1622045"></a>

## boost::beast::basic_flat_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 418 · function

```
std::size_t boost::beast::basic_flat_buffer::capacity() const
```

Возвращает результат dist с аргументами begin_, end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает dist(begin_, end_)
```

<a id="sym-1622046"></a>

## boost::beast::basic_flat_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 425 · function

```
const_buffers_type boost::beast::basic_flat_buffer::data() const
```

AST · строки 425–428

```
427 Возвращает {in_, dist(in_, out_)}
```

<a id="sym-1622047"></a>

## boost::beast::basic_flat_buffer::cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 432 · function

```
const_buffers_type boost::beast::basic_flat_buffer::cdata() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает data()
```

<a id="sym-1622048"></a>

## boost::beast::basic_flat_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 439 · function

```
mutable_buffers_type boost::beast::basic_flat_buffer::data()
```

AST · строки 439–442

```
441 Возвращает {in_, dist(in_, out_)}
```

<a id="sym-1622049"></a>

## boost::beast::basic_flat_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 464 · prototype

```
mutable_buffers_type boost::beast::basic_flat_buffer::prepare(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622379)

<a id="sym-1622050"></a>

## boost::beast::basic_flat_buffer::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 485 · function

```
void boost::beast::basic_flat_buffer::commit(std::size_t n)
```

AST · строки 485–488

```
487 Обновляет out_ операцией += с (std::min)(n, dist(out_, last_))
```

<a id="sym-1622051"></a>

## boost::beast::basic_flat_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 506 · prototype

```
void boost::beast::basic_flat_buffer::consume(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622380)

<a id="sym-1622052"></a>

## boost::beast::basic_flat_buffer::copy_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 510 · prototype

```
void boost::beast::basic_flat_buffer::copy_from(basic_flat_buffer<OtherAlloc> const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622381)

<a id="sym-1622053"></a>

## boost::beast::basic_flat_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 511 · prototype

```
void boost::beast::basic_flat_buffer::move_assign(basic_flat_buffer &,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622382)

<a id="sym-1622054"></a>

## boost::beast::basic_flat_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 512 · prototype

```
void boost::beast::basic_flat_buffer::move_assign(basic_flat_buffer &,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622383)

<a id="sym-1622055"></a>

## boost::beast::basic_flat_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 513 · prototype

```
void boost::beast::basic_flat_buffer::copy_assign(basic_flat_buffer const &,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622384)

<a id="sym-1622056"></a>

## boost::beast::basic_flat_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 514 · prototype

```
void boost::beast::basic_flat_buffer::copy_assign(basic_flat_buffer const &,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622385)

<a id="sym-1622057"></a>

## boost::beast::basic_flat_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 515 · prototype

```
void boost::beast::basic_flat_buffer::swap(basic_flat_buffer &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622386)

<a id="sym-1622058"></a>

## boost::beast::basic_flat_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 516 · prototype

```
void boost::beast::basic_flat_buffer::swap(basic_flat_buffer &,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622387)

<a id="sym-1622059"></a>

## boost::beast::basic_flat_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 517 · prototype

```
void boost::beast::basic_flat_buffer::swap(basic_flat_buffer &,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622388)

<a id="sym-1622060"></a>

## boost::beast::basic_flat_buffer::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_buffer.hpp, строка 518 · prototype

```
char * boost::beast::basic_flat_buffer::alloc(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622390)

<a id="sym-1622061"></a>

## boost::beast::flat_static_buffer_base::flat_static_buffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 59 · prototype

```
boost::beast::flat_static_buffer_base::flat_static_buffer_base(flat_static_buffer_base const & other)
```

Явное объявление · строки 59–59

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622062"></a>

## boost::beast::flat_static_buffer_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 61 · prototype

```
flat_static_buffer_base & boost::beast::flat_static_buffer_base::operator =(flat_static_buffer_base const &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622063"></a>

## boost::beast::flat_static_buffer_base::flat_static_buffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 73 · function

```
boost::beast::flat_static_buffer_base::flat_static_buffer_base(void * p,std::size_t n)
```

Передаёт управление reset с аргументами p, n. Сам вызов записан как отдельная инструкция.

AST · строки 73–77

```
76 Вызывает reset(p, n)
```

<a id="sym-1622064"></a>

## boost::beast::flat_static_buffer_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 93 · prototype

```
BOOST_BEAST_DECL void boost::beast::flat_static_buffer_base::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622065"></a>

## boost::beast::flat_static_buffer_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 105 · function

```
std::size_t boost::beast::flat_static_buffer_base::size() const
```

AST · строки 105–108

```
107 Возвращает out_ - in_
```

<a id="sym-1622066"></a>

## boost::beast::flat_static_buffer_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 112 · function

```
std::size_t boost::beast::flat_static_buffer_base::max_size() const
```

Возвращает результат dist с аргументами begin_, end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает dist(begin_, end_)
```

<a id="sym-1622067"></a>

## boost::beast::flat_static_buffer_base::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 119 · function

```
std::size_t boost::beast::flat_static_buffer_base::capacity() const
```

Возвращает результат max_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает max_size()
```

<a id="sym-1622068"></a>

## boost::beast::flat_static_buffer_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 126 · function

```
const_buffers_type boost::beast::flat_static_buffer_base::data() const
```

AST · строки 126–129

```
128 Возвращает {in_, dist(in_, out_)}
```

<a id="sym-1622069"></a>

## boost::beast::flat_static_buffer_base::cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 133 · function

```
const_buffers_type boost::beast::flat_static_buffer_base::cdata() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает data()
```

<a id="sym-1622070"></a>

## boost::beast::flat_static_buffer_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 140 · function

```
mutable_buffers_type boost::beast::flat_static_buffer_base::data()
```

AST · строки 140–143

```
142 Возвращает {in_, dist(in_, out_)}
```

<a id="sym-1622071"></a>

## boost::beast::flat_static_buffer_base::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 164 · prototype

```
BOOST_BEAST_DECL mutable_buffers_type boost::beast::flat_static_buffer_base::prepare(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622072"></a>

## boost::beast::flat_static_buffer_base::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 185 · function

```
void boost::beast::flat_static_buffer_base::commit(std::size_t n)
```

AST · строки 185–188

```
187 Обновляет out_ операцией += с (std::min<std::size_t>)(n, last_ - out_)
```

<a id="sym-1622073"></a>

## boost::beast::flat_static_buffer_base::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 207 · prototype

```
BOOST_BEAST_DECL void boost::beast::flat_static_buffer_base::consume(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622074"></a>

## boost::beast::flat_static_buffer_base::flat_static_buffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 216 · prototype

```
boost::beast::flat_static_buffer_base::flat_static_buffer_base()
```

Явное объявление · строки 216–216

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622075"></a>

## boost::beast::flat_static_buffer_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 235 · prototype

```
BOOST_BEAST_DECL void boost::beast::flat_static_buffer_base::reset(void * p,std::size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 76](symbols-1623.md#sym-1622063)

<a id="sym-1622076"></a>

## boost::beast::flat_static_buffer_base::dist

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 240 · function

```
std::size_t boost::beast::flat_static_buffer_base::dist(char const * first,char const * last)
```

AST · строки 240–243

```
242 Возвращает static_cast<std::size_t>(last - first)
```

<a id="sym-1622077"></a>

## boost::beast::flat_static_buffer::flat_static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 269 · prototype

```
boost::beast::flat_static_buffer::flat_static_buffer(flat_static_buffer const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622391)

Комментарий исходника

```
Constructor
```

<a id="sym-1622078"></a>

## boost::beast::flat_static_buffer::flat_static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 272 · function

```
boost::beast::flat_static_buffer::flat_static_buffer()
```

AST · строки 272–275

```
273 Инициализирует — : flat_static_buffer_base(buf_, N)
274 Пустое тело функции.
```

<a id="sym-1622079"></a>

## boost::beast::flat_static_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 278 · prototype

```
flat_static_buffer & boost::beast::flat_static_buffer::operator =(flat_static_buffer const &)
```

Комментарий исходника

```
Assignment
```

<a id="sym-1622080"></a>

## boost::beast::flat_static_buffer::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 282 · function

```
flat_static_buffer_base & boost::beast::flat_static_buffer::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 282–285

```
284 Возвращает *this
```

<a id="sym-1622081"></a>

## boost::beast::flat_static_buffer::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 289 · function

```
flat_static_buffer_base const & boost::beast::flat_static_buffer::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 289–292

```
291 Возвращает *this
```

<a id="sym-1622082"></a>

## boost::beast::flat_static_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 296 · function

```
std::size_t  boost::beast::flat_static_buffer::max_size() const
```

AST · строки 296–299

```
298 Возвращает N
```

<a id="sym-1622083"></a>

## boost::beast::flat_static_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_static_buffer.hpp, строка 303 · function

```
std::size_t  boost::beast::flat_static_buffer::capacity() const
```

AST · строки 303–306

```
305 Возвращает N
```

<a id="sym-1622084"></a>

## boost::beast::flat_stream::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 98 · prototype

```
boost::beast::flat_stream::BOOST_STATIC_ASSERT(has_get_executor<NextLayer>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1622085"></a>

## boost::beast::flat_stream::stack_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 104 · prototype

```
std::size_t boost::beast::flat_stream::stack_write_some(std::size_t size,ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622406)

<a id="sym-1622086"></a>

## boost::beast::flat_stream::flat_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 117 · prototype

```
boost::beast::flat_stream::flat_stream(flat_stream &&)
```

Явное объявление · строки 117–117

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622087"></a>

## boost::beast::flat_stream::flat_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 118 · prototype

```
boost::beast::flat_stream::flat_stream(flat_stream const &)
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622088"></a>

## boost::beast::flat_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 119 · prototype

```
flat_stream & boost::beast::flat_stream::operator =(flat_stream &&)
```

Явное объявление · строки 119–119

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622089"></a>

## boost::beast::flat_stream::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 120 · prototype

```
flat_stream & boost::beast::flat_stream::operator =(flat_stream const &)
```

Явное объявление · строки 120–120

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622090"></a>

## boost::beast::flat_stream::~flat_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 127 · prototype

```
boost::beast::flat_stream::~flat_stream()
```

Явное объявление · строки 127–127

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622091"></a>

## boost::beast::flat_stream::flat_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 135 · prototype

```
boost::beast::flat_stream::flat_stream(Args &&...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622401)

<a id="sym-1622092"></a>

## boost::beast::flat_stream::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 147 · function

```
executor_type boost::beast::flat_stream::get_executor()
```

Возвращает результат stream_.get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает stream_.get_executor()
```

<a id="sym-1622093"></a>

## boost::beast::flat_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 161 · function

```
next_layer_type & boost::beast::flat_stream::next_layer()
```

AST · строки 161–164

```
163 Возвращает stream_
```

<a id="sym-1622094"></a>

## boost::beast::flat_stream::next_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 175 · function

```
next_layer_type const & boost::beast::flat_stream::next_layer() const
```

AST · строки 175–178

```
177 Возвращает stream_
```

<a id="sym-1622095"></a>

## boost::beast::flat_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 201 · prototype

```
std::size_t boost::beast::flat_stream::read_some(MutableBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622402)

<a id="sym-1622096"></a>

## boost::beast::flat_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 222 · prototype

```
std::size_t boost::beast::flat_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622403)

<a id="sym-1622097"></a>

## boost::beast::flat_stream::async_read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 263 · prototype

```
ReadHandler boost::beast::flat_stream::async_read_some(MutableBufferSequence const & buffers,ReadHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1622098"></a>

## boost::beast::flat_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 286 · prototype

```
std::size_t boost::beast::flat_stream::write_some(ConstBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622405)

<a id="sym-1622099"></a>

## boost::beast::flat_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 306 · prototype

```
std::size_t boost::beast::flat_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622407)

<a id="sym-1622100"></a>

## boost::beast::flat_stream::async_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/flat_stream.hpp, строка 346 · prototype

```
WriteHandler boost::beast::flat_stream::async_write_some(ConstBufferSequence const & buffers,WriteHandler && handler=net::default_completion_token_t<executor_type>{})
```

Реализация для этой записи пока не установлена.

<a id="sym-1622101"></a>

## boost::beast::detail::allocate_stable_state::allocate_stable_state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/async_base.hpp, строка 29 · function

```
boost::beast::detail::allocate_stable_state::allocate_stable_state(Allocator const & alloc,Args &&...args)
```

AST · строки 29–36

```
32 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t{}, alloc) , value{std::forward<Args>(args)...}
35 Пустое тело функции.
```

<a id="sym-1622102"></a>

## boost::beast::detail::allocate_stable_state::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/async_base.hpp, строка 38 · function

```
void boost::beast::detail::allocate_stable_state::destroy()
```

AST · строки 38–48

```
40 Операция — using A = typename allocator_traits< Allocator>::template rebind_alloc< allocate_stable_state>;
44 Объявляет — A a(this->get());
45 Объявляет — auto* p = this;
46 Вызывает p->~allocate_stable_state()
47 Вызывает a.deallocate(p, 1)
```

<a id="sym-1622103"></a>

## boost::beast::asio_handler_is_continuation

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/async_base.hpp, строка 59 · function

```
bool boost::beast::asio_handler_is_continuation(async_base<Handler,Executor1,Allocator> * p)
```

AST · строки 59–65

```
62 Объявляет — using boost::asio::asio_handler_is_continuation;
63 Возвращает asio_handler_is_continuation( p->get_legacy_handler_pointer())
```

<a id="sym-1622104"></a>

## boost::beast::allocate_stable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/async_base.hpp, строка 74 · function

```
State & boost::beast::allocate_stable(stable_async_base<Handler,Executor1,Allocator> & base,Args &&...args)
```

AST · строки 74–108

```
79 Операция — using allocator_type = typename stable_async_base< Handler, Executor1, Allocator>::allocator_type;
81 Операция — using state = detail::allocate_stable_state< State, allocator_type>;
83 Операция — using A = typename detail::allocator_traits< allocator_type>::template rebind_alloc<state>;
86 Операция — struct deleter { allocator_type alloc; state* ptr; ~deleter() { if(ptr) { A a(alloc); a.deallocate(ptr, 1); } } }
101 Объявляет — A a(base.get_allocator());
102 Объявляет — deleter d{base.get_allocator(), a.allocate(1)};
103 Операция — ::new(static_cast<void*>(d.ptr)) state(d.alloc, std::forward<Args>(args)...)
105 Записывает в d.ptr->next_ значение base.list_
106 Записывает в base.list_ значение d.ptr
107 Возвращает boost::exchange(d.ptr, nullptr)->value
```

<a id="sym-1622105"></a>

## boost::beast::allocate_stable::deleter::~deleter

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/async_base.hpp, строка 91 · function

```
boost::beast::allocate_stable::deleter::~deleter()
```

AST · строки 91–98

```
93 Если (ptr)
95   Объявляет — A a(alloc);
96   Вызывает a.deallocate(ptr, 1)
```

<a id="sym-1622106"></a>

## boost::beast::basic_stream::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 35 · function

```
boost::beast::basic_stream::impl_type::impl_type(std::false_type,Args &&...args)
```

AST · строки 35–42

```
36 Инициализирует — : socket(std::forward<Args>(args)...) , read(ex()) , write(ex()) , timer(ex())
41 Вызывает reset()
```

<a id="sym-1622107"></a>

## boost::beast::basic_stream::impl_type::impl_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 48 · function

```
boost::beast::basic_stream::impl_type::impl_type(std::true_type,RatePolicy_ && policy,Args &&...args)
```

AST · строки 48–59

```
50 Инициализирует — : boost::empty_value<RatePolicy>( boost::empty_init_t{}, std::forward<RatePolicy_>(policy)) , socket(std::forward<Args>(args)...) , read(ex()) , write(ex()) , timer(ex())
58 Вызывает reset()
```

<a id="sym-1622108"></a>

## boost::beast::basic_stream::impl_type::on_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 66 · function

```
void boost::beast::basic_stream::impl_type::on_timer(Executor2 const & ex2)
```

AST · строки 66–119

```
68 Вызывает BOOST_ASSERT(waiting > 0)
71 Если (--waiting > 0)
72   Завершает вызов без значения
75 Вызывает BOOST_VERIFY(timer.expires_after( std::chrono::seconds(1)) == 0)
78 Вызывает rate_policy_access::on_timer(policy())
80 Операция — struct handler : boost::empty_value<Executor2> { boost::weak_ptr<impl_type> wp; using executor_type = Executor2; executor_type get_executor() const noexcept { return this->get(); } handler( Executor2 const& ex2, boost::shared_ptr<impl_type> const& sp) : boost::empty_value<Executor2>( boost::empty_init_t{}, ex2) , wp(sp) { } void operator()(error_code ec) { auto sp = wp.lock(); if(! sp) return; if(ec == net::error::operation_aborted) return; BOOST_ASSERT(! ec); if(ec) return; sp->on_timer(this->get()); } }
117 Операция — ++waiting
118 Вызывает timer.async_wait(handler(ex2, this->shared_from_this()))
```

<a id="sym-1622109"></a>

## boost::beast::basic_stream::impl_type::on_timer::handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 87 · function

```
executor_type boost::beast::basic_stream::impl_type::on_timer::handler::get_executor() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает this->get()
```

<a id="sym-1622110"></a>

## boost::beast::basic_stream::impl_type::on_timer::handler::handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 92 · function

```
boost::beast::basic_stream::impl_type::on_timer::handler::handler(Executor2 const & ex2,boost::shared_ptr<impl_type> const & sp)
```

AST · строки 92–99

```
95 Инициализирует — : boost::empty_value<Executor2>( boost::empty_init_t{}, ex2) , wp(sp)
98 Пустое тело функции.
```

<a id="sym-1622111"></a>

## boost::beast::basic_stream::impl_type::on_timer::handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 102 · function

```
void boost::beast::basic_stream::impl_type::on_timer::handler::operator ()(error_code ec)
```

AST · строки 102–113

```
104 Объявляет — auto sp = wp.lock();
105 Если (! sp)
106   Завершает вызов без значения
107 Если (ec == net::error::operation_aborted)
108   Завершает вызов без значения
109 Вызывает BOOST_ASSERT(! ec)
110 Если (ec)
111   Завершает вызов без значения
112 Вызывает sp->on_timer(this->get())
```

<a id="sym-1622112"></a>

## boost::beast::basic_stream::impl_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 125 · function

```
void boost::beast::basic_stream::impl_type::reset()
```

AST · строки 125–141

```
132 Вызывает BOOST_ASSERT(! read.pending || ! write.pending)
134 Если (! read.pending)
135   Вызывает BOOST_VERIFY( read.timer.expires_at(never()) == 0)
138 Если (! write.pending)
139   Вызывает BOOST_VERIFY( write.timer.expires_at(never()) == 0)
```

<a id="sym-1622113"></a>

## boost::beast::basic_stream::impl_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 147 · function

```
void boost::beast::basic_stream::impl_type::close()
```

AST · строки 147–164

```
150 Объявляет — error_code ec;
151 Вызывает socket.close(ec)
153 Ветка препроцессора — #if !defined(BOOST_NO_EXCEPTIONS)
154   Защищённый блок — try
156     Вызывает timer.cancel()
158     Обработчик исключения — catch(...)
161   Ветка препроцессора — #else
162     Вызывает timer.cancel()
```

<a id="sym-1622114"></a>

## boost::beast::basic_stream::timeout_handler::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 180 · function

```
executor_type boost::beast::basic_stream::timeout_handler::get_executor() const
```

AST · строки 180–183

```
182 Возвращает ex
```

<a id="sym-1622115"></a>

## boost::beast::basic_stream::timeout_handler::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 186 · function

```
void boost::beast::basic_stream::timeout_handler::operator ()(error_code ec)
```

AST · строки 186–208

```
189 Если (ec == net::error::operation_aborted)
190   Завершает вызов без значения
191 Вызывает BOOST_ASSERT(! ec)
193 Объявляет — auto sp = wp.lock();
196 Если (! sp)
197   Завершает вызов без значения
200 Если (tick < state.tick)
201   Завершает вызов без значения
202 Вызывает BOOST_ASSERT(tick == state.tick)
205 Вызывает BOOST_ASSERT(! state.timeout)
206 Вызывает sp->close()
207 Записывает в state.timeout значение true
```

<a id="sym-1622116"></a>

## boost::beast::basic_stream::ops::transfer_op::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 229 · function

```
op_state & boost::beast::basic_stream::ops::transfer_op::state()
```

AST · строки 229–235

```
231 Если (isRead)
232   Возвращает impl_->read
233 Иначе
234   Возвращает impl_->write
```

<a id="sym-1622117"></a>

## boost::beast::basic_stream::ops::transfer_op::available_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 238 · function

```
std::size_t boost::beast::basic_stream::ops::transfer_op::available_bytes()
```

AST · строки 238–246

```
240 Если (isRead)
241   Возвращает rate_policy_access:: available_read_bytes(impl_->policy())
243 Иначе
244   Возвращает rate_policy_access:: available_write_bytes(impl_->policy())
```

<a id="sym-1622118"></a>

## boost::beast::basic_stream::ops::transfer_op::transfer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 249 · function

```
void boost::beast::basic_stream::ops::transfer_op::transfer_bytes(std::size_t n)
```

AST · строки 249–257

```
251 Если (isRead)
252   Вызывает rate_policy_access:: transfer_read_bytes(impl_->policy(), n)
254 Иначе
255   Вызывает rate_policy_access:: transfer_write_bytes(impl_->policy(), n)
```

<a id="sym-1622119"></a>

## boost::beast::basic_stream::ops::transfer_op::async_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 260 · function

```
void boost::beast::basic_stream::ops::transfer_op::async_perform(std::size_t amount,std::true_type)
```

AST · строки 260–266

```
263 Вызывает impl_->socket.async_read_some( beast::buffers_prefix(amount, b_), std::move(*this))
```

<a id="sym-1622120"></a>

## boost::beast::basic_stream::ops::transfer_op::async_perform

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 269 · function

```
void boost::beast::basic_stream::ops::transfer_op::async_perform(std::size_t amount,std::false_type)
```

AST · строки 269–275

```
272 Вызывает impl_->socket.async_write_some( beast::buffers_prefix(amount, b_), std::move(*this))
```

<a id="sym-1622121"></a>

## boost::beast::basic_stream::ops::transfer_op::transfer_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 281 · function

```
boost::beast::basic_stream::ops::transfer_op::transfer_op(Handler_ && h,basic_stream & s,Buffers const & b)
```

AST · строки 281–308

```
285 Инициализирует — : async_base<Handler, Executor>( std::forward<Handler_>(h), s.get_executor()) , impl_(s.impl_) , pg_() , b_(b)
291 Вызывает this->set_allowed_cancellation(net::cancellation_type::all)
292 Если (buffer_bytes(b_) == 0 && state().pending)
301   Вызывает this->complete(false, error_code(), std::size_t{0})
303 Иначе
305   Вызывает pg_.assign(state().pending)
306   Вызывает (*this)({})
```

<a id="sym-1622122"></a>

## boost::beast::basic_stream::ops::transfer_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 311 · function

```
void boost::beast::basic_stream::ops::transfer_op::operator ()(error_code ec,std::size_t bytes_transferred=0)
```

AST с фрагментами · строки 311–445

```
315 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
338 Если (detail::buffers_empty(b_))
341   Операция — BOOST_ASIO_CORO_YIELD { BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, (isRead ? "basic_stream::async_read_some" : "basic_stream::async_write_some")))
348   Вызывает async_perform(0, is_read{})
350 Переходит к метке — goto upcall;
```

<a id="sym-1622123"></a>

## boost::beast::basic_stream::ops::connect_op::state

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 457 · function

```
op_state & boost::beast::basic_stream::ops::connect_op::state()
```

AST · строки 457–460

```
459 Возвращает impl_->write
```

<a id="sym-1622124"></a>

## boost::beast::basic_stream::ops::connect_op::connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 464 · function

```
boost::beast::basic_stream::ops::connect_op::connect_op(Handler_ && h,basic_stream & s,endpoint_type ep)
```

AST · строки 464–496

```
468 Инициализирует — : async_base<Handler, Executor>( std::forward<Handler_>(h), s.get_executor()) , impl_(s.impl_) , pg0_(impl_->read.pending) , pg1_(impl_->write.pending)
474 Вызывает this->set_allowed_cancellation(net::cancellation_type::all)
475 Если (state().timer.expiry() != stream_base::never())
477   Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "basic_stream::async_connect"))
481   Вызывает impl_->write.timer.async_wait( timeout_handler<decltype(this->get_executor())>{ state(), impl_, state().tick, this->get_executor()})
489 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "basic_stream::async_connect"))
493 Вызывает impl_->socket.async_connect( ep, std::move(*this))
```

<a id="sym-1622125"></a>

## boost::beast::basic_stream::ops::connect_op::connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 501 · function

```
boost::beast::basic_stream::ops::connect_op::connect_op(Handler_ && h,basic_stream & s,Endpoints const & eps,Condition const & cond)
```

AST · строки 501–534

```
506 Инициализирует — : async_base<Handler, Executor>( std::forward<Handler_>(h), s.get_executor()) , impl_(s.impl_) , pg0_(impl_->read.pending) , pg1_(impl_->write.pending)
512 Вызывает this->set_allowed_cancellation(net::cancellation_type::all)
513 Если (state().timer.expiry() != stream_base::never())
515   Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "basic_stream::async_connect"))
519   Вызывает impl_->write.timer.async_wait( timeout_handler<decltype(this->get_executor())>{ state(), impl_, state().tick, this->get_executor()})
527 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "basic_stream::async_connect"))
531 Вызывает net::async_connect(impl_->socket, eps, cond, std::move(*this))
```

<a id="sym-1622126"></a>

## boost::beast::basic_stream::ops::connect_op::connect_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 539 · function

```
boost::beast::basic_stream::ops::connect_op::connect_op(Handler_ && h,basic_stream & s,Iterator begin,Iterator end,Condition const & cond)
```

AST · строки 539–572

```
544 Инициализирует — : async_base<Handler, Executor>( std::forward<Handler_>(h), s.get_executor()) , impl_(s.impl_) , pg0_(impl_->read.pending) , pg1_(impl_->write.pending)
550 Вызывает this->set_allowed_cancellation(net::cancellation_type::all)
551 Если (state().timer.expiry() != stream_base::never())
553   Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "basic_stream::async_connect"))
557   Вызывает impl_->write.timer.async_wait( timeout_handler<decltype(this->get_executor())>{ state(), impl_, state().tick, this->get_executor()})
565 Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "basic_stream::async_connect"))
569 Вызывает net::async_connect(impl_->socket, begin, end, cond, std::move(*this))
```

<a id="sym-1622127"></a>

## boost::beast::basic_stream::ops::connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 576 · function

```
void boost::beast::basic_stream::ops::connect_op::operator ()(error_code ec,Args &&...args)
```

AST · строки 576–605

```
578 Если (state().timer.expiry() != stream_base::never())
580   Операция — ++state().tick
583   Объявляет — auto const n = impl_->write.timer.cancel();
585   Если (n == 0)
588     Если (state().timeout)
591       Вызывает BOOST_BEAST_ASSIGN_EC(ec, beast::error::timeout)
592       Записывает в state().timeout значение false
595   Иначе
597     Вызывает BOOST_ASSERT(n == 1)
598     Вызывает BOOST_ASSERT(! state().timeout)
602 Вызывает pg0_.reset()
603 Вызывает pg1_.reset()
604 Вызывает this->complete_now(ec, std::forward<Args>(args)...)
```

<a id="sym-1622128"></a>

## boost::beast::basic_stream::ops::run_read_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 615 · function

```
executor_type boost::beast::basic_stream::ops::run_read_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 615–618

```
617 Возвращает self->get_executor()
```

<a id="sym-1622129"></a>

## boost::beast::basic_stream::ops::run_read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 622 · function

```
void boost::beast::basic_stream::ops::run_read_op::operator ()(ReadHandler && h,Buffers const & b)
```

AST · строки 622–640

```
630 Операция — static_assert( detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
635 Вызывает transfer_op< true, Buffers, typename std::decay<ReadHandler>::type>( std::forward<ReadHandler>(h), *self, b)
```

<a id="sym-1622130"></a>

## boost::beast::basic_stream::ops::run_write_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 650 · function

```
executor_type boost::beast::basic_stream::ops::run_write_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает self->get_executor()
```

<a id="sym-1622131"></a>

## boost::beast::basic_stream::ops::run_write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 657 · function

```
void boost::beast::basic_stream::ops::run_write_op::operator ()(WriteHandler && h,Buffers const & b)
```

AST · строки 657–675

```
665 Операция — static_assert( detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
670 Вызывает transfer_op< false, Buffers, typename std::decay<WriteHandler>::type>( std::forward<WriteHandler>(h), *self, b)
```

<a id="sym-1622132"></a>

## boost::beast::basic_stream::ops::run_connect_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 685 · function

```
executor_type boost::beast::basic_stream::ops::run_connect_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает self->get_executor()
```

<a id="sym-1622133"></a>

## boost::beast::basic_stream::ops::run_connect_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 692 · function

```
void boost::beast::basic_stream::ops::run_connect_op::operator ()(ConnectHandler && h,endpoint_type const & ep)
```

AST · строки 692–707

```
700 Операция — static_assert( detail::is_invocable<ConnectHandler, void(error_code)>::value, "ConnectHandler type requirements not met");
705 Вызывает connect_op<typename std::decay<ConnectHandler>::type>( std::forward<ConnectHandler>(h), *self, ep)
```

<a id="sym-1622134"></a>

## boost::beast::basic_stream::ops::run_connect_range_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 717 · function

```
executor_type boost::beast::basic_stream::ops::run_connect_range_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает self->get_executor()
```

<a id="sym-1622135"></a>

## boost::beast::basic_stream::ops::run_connect_range_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 727 · function

```
void boost::beast::basic_stream::ops::run_connect_range_op::operator ()(RangeConnectHandler && h,EndpointSequence const & eps,Condition const & cond)
```

AST · строки 727–743

```
736 Операция — static_assert( detail::is_invocable<RangeConnectHandler, void(error_code, typename Protocol::endpoint)>::value, "RangeConnectHandler type requirements not met");
741 Вызывает connect_op<typename std::decay<RangeConnectHandler>::type>( std::forward<RangeConnectHandler>(h), *self, eps, cond)
```

<a id="sym-1622136"></a>

## boost::beast::basic_stream::ops::run_connect_iter_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 753 · function

```
executor_type boost::beast::basic_stream::ops::run_connect_iter_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 753–756

```
755 Возвращает self->get_executor()
```

<a id="sym-1622137"></a>

## boost::beast::basic_stream::ops::run_connect_iter_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 763 · function

```
void boost::beast::basic_stream::ops::run_connect_iter_op::operator ()(IteratorConnectHandler && h,Iterator begin,Iterator end,Condition const & cond)
```

AST · строки 763–779

```
772 Операция — static_assert( detail::is_invocable<IteratorConnectHandler, void(error_code, Iterator)>::value, "IteratorConnectHandler type requirements not met");
777 Вызывает connect_op<typename std::decay<IteratorConnectHandler>::type>( std::forward<IteratorConnectHandler>(h), *self, begin, end, cond)
```

<a id="sym-1622138"></a>

## boost::beast::basic_stream::~basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 788 · function

```
boost::beast::basic_stream::~basic_stream()
```

Передаёт управление impl_->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 788–794

```
793 Вызывает impl_->close()
```

<a id="sym-1622139"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 799 · function

```
boost::beast::basic_stream::basic_stream(Arg0 && arg0,Args &&...args)
```

AST · строки 799–805

```
800 Инициализирует — : impl_(boost::make_shared<impl_type>( std::false_type{}, std::forward<Arg0>(arg0), std::forward<Args>(args)...))
804 Пустое тело функции.
```

<a id="sym-1622140"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 810 · function

```
boost::beast::basic_stream::basic_stream(RatePolicy_ && policy,Arg0 && arg0,Args &&...args)
```

AST · строки 810–818

```
812 Инициализирует — : impl_(boost::make_shared<impl_type>( std::true_type{}, std::forward<RatePolicy_>(policy), std::forward<Arg0>(arg0), std::forward<Args>(args)...))
817 Пустое тело функции.
```

<a id="sym-1622141"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 822 · function

```
boost::beast::basic_stream::basic_stream(basic_stream && other)
```

AST · строки 822–832

```
823 Инициализирует — : impl_(boost::make_shared<impl_type>( std::move(*other.impl_)))
825 Пустое тело функции.
```

<a id="sym-1622142"></a>

## boost::beast::basic_stream::basic_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 837 · function

```
boost::beast::basic_stream::basic_stream(basic_stream<Protocol,Executor_,RatePolicy> && other)
```

AST · строки 837–840

```
838 Инициализирует — : impl_(boost::make_shared<impl_type>(std::false_type{}, std::move(other.impl_->socket)))
839 Пустое тело функции.
```

<a id="sym-1622143"></a>

## boost::beast::basic_stream::release_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 847 · function

```
socket_type boost::beast::basic_stream::release_socket()
```

AST · строки 847–852

```
850 Вызывает this->cancel()
851 Возвращает std::move(impl_->socket)
```

<a id="sym-1622144"></a>

## boost::beast::basic_stream::expires_after

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 857 · function

```
void boost::beast::basic_stream::expires_after(net::steady_timer::duration expiry_time)
```

AST · строки 857–877

```
864 Вызывает BOOST_ASSERT( ! impl_->read.pending || ! impl_->write.pending)
868 Если (! impl_->read.pending)
869   Вызывает BOOST_VERIFY( impl_->read.timer.expires_after( expiry_time) == 0)
873 Если (! impl_->write.pending)
874   Вызывает BOOST_VERIFY( impl_->write.timer.expires_after( expiry_time) == 0)
```

<a id="sym-1622145"></a>

## boost::beast::basic_stream::expires_at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 882 · function

```
void boost::beast::basic_stream::expires_at(net::steady_timer::time_point expiry_time)
```

AST · строки 882–903

```
890 Вызывает BOOST_ASSERT( ! impl_->read.pending || ! impl_->write.pending)
894 Если (! impl_->read.pending)
895   Вызывает BOOST_VERIFY( impl_->read.timer.expires_at( expiry_time) == 0)
899 Если (! impl_->write.pending)
900   Вызывает BOOST_VERIFY( impl_->write.timer.expires_at( expiry_time) == 0)
```

<a id="sym-1622146"></a>

## boost::beast::basic_stream::expires_never

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 908 · function

```
void boost::beast::basic_stream::expires_never()
```

Передаёт управление impl_->reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 908–911

```
910 Вызывает impl_->reset()
```

<a id="sym-1622147"></a>

## boost::beast::basic_stream::cancel

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 916 · function

```
void boost::beast::basic_stream::cancel()
```

AST · строки 916–921

```
918 Объявляет — error_code ec;
919 Вызывает impl_->socket.cancel(ec)
920 Вызывает impl_->timer.cancel()
```

<a id="sym-1622148"></a>

## boost::beast::basic_stream::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 926 · function

```
void boost::beast::basic_stream::close()
```

Передаёт управление impl_->close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 926–929

```
928 Вызывает impl_->close()
```

<a id="sym-1622149"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 935 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT1(ConnectHandler)
```

Текст тела в диапазоне Ctags · строки 935–947

```
941 Возвращает — return net::async_initiate<
942 Строка реализации — ConnectHandler,
943 Строка реализации — void(error_code)>(
944 Строка реализации — typename ops::run_connect_op{this},
945 Строка реализации — handler,
946 Строка реализации — ep);
```

<a id="sym-1622150"></a>

## boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 955 · function

```
boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(RangeConnectHandler,void (error_code,typename Protocol::endpoint))
```

Границы Ctags с фрагментами · строки 955–968

```
961 Возвращает net::async_initiate< RangeConnectHandler, void(error_code, typename Protocol::endpoint)>( typename ops::run_connect_range_op{this}, handler, endpoints, detail::any_endpoint{})
```

<a id="sym-1622151"></a>

## boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 977 · function

```
boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(RangeConnectHandler,void (error_code,typename Protocol::endpoint))
```

Границы Ctags с фрагментами · строки 977–991

```
984 Возвращает net::async_initiate< RangeConnectHandler, void(error_code, typename Protocol::endpoint)>( typename ops::run_connect_range_op{this}, handler, endpoints, connect_condition)
```

<a id="sym-1622152"></a>

## boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 998 · function

```
boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(IteratorConnectHandler,void (error_code,Iterator))
```

Текст тела в диапазоне Ctags · строки 998–1011

```
1004 Возвращает — return net::async_initiate<
1005 Строка реализации — IteratorConnectHandler,
1006 Строка реализации — void(error_code, Iterator)>(
1007 Строка реализации — typename ops::run_connect_iter_op{this},
1008 Строка реализации — handler,
1009 Строка реализации — begin, end,
1010 Строка реализации — detail::any_endpoint{});
```

<a id="sym-1622153"></a>

## boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 1019 · function

```
boost::beast::BOOST_ASIO_INITFN_AUTO_RESULT_TYPE(IteratorConnectHandler,void (error_code,Iterator))
```

Текст тела в диапазоне Ctags · строки 1019–1033

```
1026 Возвращает — return net::async_initiate<
1027 Строка реализации — IteratorConnectHandler,
1028 Строка реализации — void(error_code, Iterator)>(
1029 Строка реализации — typename ops::run_connect_iter_op{this},
1030 Строка реализации — handler,
1031 Строка реализации — begin, end,
1032 Строка реализации — connect_condition);
```

<a id="sym-1622154"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 1039 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Текст тела в диапазоне Ctags · строки 1039–1054

```
1045 Строка реализации — static_assert(net::is_mutable_buffer_sequence<
1046 Строка реализации — MutableBufferSequence>::value,
1047 Строка реализации — "MutableBufferSequence type requirements not met");
1048 Возвращает — return net::async_initiate<
1049 Строка реализации — ReadHandler,
1050 Строка реализации — void(error_code, std::size_t)>(
1051 Строка реализации — typename ops::run_read_op{this},
1052 Строка реализации — handler,
1053 Строка реализации — buffers);
```

<a id="sym-1622155"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 1058 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT2(WriteHandler)
```

Текст тела в диапазоне Ctags · строки 1058–1073

```
1064 Строка реализации — static_assert(net::is_const_buffer_sequence<
1065 Строка реализации — ConstBufferSequence>::value,
1066 Строка реализации — "ConstBufferSequence type requirements not met");
1067 Возвращает — return net::async_initiate<
1068 Строка реализации — WriteHandler,
1069 Строка реализации — void(error_code, std::size_t)>(
1070 Строка реализации — typename ops::run_write_op{this},
1071 Строка реализации — handler,
1072 Строка реализации — buffers);
```

<a id="sym-1622156"></a>

## boost::beast::beast_close_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 1085 · function

```
void boost::beast::beast_close_socket(basic_stream<Protocol,Executor,RatePolicy> & stream)
```

AST · строки 1085–1090

```
1088 Объявляет — error_code ec;
1089 Вызывает stream.socket().close(ec)
```

<a id="sym-1622157"></a>

## boost::beast::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 1095 · function

```
void boost::beast::teardown(role_type role,basic_stream<Protocol,Executor,RatePolicy> & stream,error_code & ec)
```

AST · строки 1095–1102

```
1100 Объявляет — using beast::websocket::teardown;
1101 Вызывает teardown(role, stream.socket(), ec)
```

<a id="sym-1622158"></a>

## boost::beast::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/basic_stream.hpp, строка 1108 · function

```
void boost::beast::async_teardown(role_type role,basic_stream<Protocol,Executor,RatePolicy> & stream,TeardownHandler && handler)
```

AST · строки 1108–1116

```
1113 Объявляет — using beast::websocket::async_teardown;
1114 Вызывает async_teardown(role, stream.socket(), std::forward<TeardownHandler>(handler))
```

<a id="sym-1622159"></a>

## boost::beast::buffered_read_stream::ops::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 40 · prototype

```
boost::beast::buffered_read_stream::ops::read_op::read_op(read_op &&)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622160"></a>

## boost::beast::buffered_read_stream::ops::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 41 · prototype

```
boost::beast::buffered_read_stream::ops::read_op::read_op(read_op const &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622161"></a>

## boost::beast::buffered_read_stream::ops::read_op::read_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 44 · function

```
boost::beast::buffered_read_stream::ops::read_op::read_op(Handler_ && h,buffered_read_stream & s,MutableBufferSequence const & b)
```

AST · строки 44–55

```
48 Инициализирует — : async_base< Handler, beast::executor_type<buffered_read_stream>>( std::forward<Handler_>(h), s.get_executor()) , s_(s) , b_(b)
54 Вызывает (*this)({}, 0)
```

<a id="sym-1622162"></a>

## boost::beast::buffered_read_stream::ops::read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 58 · function

```
void boost::beast::buffered_read_stream::ops::read_op::operator ()(error_code ec,std::size_t bytes_transferred)
```

AST · строки 58–104

```
63 Выбор ветви — switch(step_)
65   Ветка 0
66     Если (s_.buffer_.size() == 0)
68       Если (s_.capacity_ == 0)
71         Записывает в step_ значение 1
72         Возвращает s_.next_layer_.async_read_some( b_, std::move(*this))
76       Записывает в step_ значение 2
77       Возвращает s_.next_layer_.async_read_some( s_.buffer_.prepare(read_size( s_.buffer_, s_.capacity_)), std::move(*this))
82     Записывает в step_ значение 3
84     Объявляет — const auto ex = this->get_immediate_executor();
85     Возвращает net::dispatch( ex, net::append(std::move(*this), ec, 0))
89   Ветка 1
91     Выходит из ближайшего цикла или switch — break;
93   Ветка 2
94     Вызывает s_.buffer_.commit(bytes_transferred)
95     Операция — BOOST_FALLTHROUGH
97   Ветка 3
98     Записывает в bytes_transferred значение net::buffer_copy(b_, s_.buffer_.data())
100     Вызывает s_.buffer_.consume(bytes_transferred)
101     Выходит из ближайшего цикла или switch — break;
103 Вызывает this->complete_now(ec, bytes_transferred)
```

<a id="sym-1622163"></a>

## boost::beast::buffered_read_stream::ops::run_read_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 114 · function

```
executor_type boost::beast::buffered_read_stream::ops::run_read_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает self->get_executor()
```

<a id="sym-1622164"></a>

## boost::beast::buffered_read_stream::ops::run_read_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 121 · function

```
void boost::beast::buffered_read_stream::ops::run_read_op::operator ()(ReadHandler && h,Buffers const * b)
```

AST · строки 121–138

```
129 Операция — static_assert( beast::detail::is_invocable<ReadHandler, void(error_code, std::size_t)>::value, "ReadHandler type requirements not met");
134 Вызывает read_op< Buffers, typename std::decay<ReadHandler>::type>( std::forward<ReadHandler>(h), *self, *b)
```

<a id="sym-1622165"></a>

## boost::beast::buffered_read_stream::buffered_read_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 148 · function

```
boost::beast::buffered_read_stream::buffered_read_stream(Args &&...args)
```

AST · строки 148–151

```
149 Инициализирует — : next_layer_(std::forward<Args>(args)...)
150 Пустое тело функции.
```

<a id="sym-1622166"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 155 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT2(WriteHandler)
```

Границы Ctags · строки 155–171

```
161 Операция — static_assert(is_async_write_stream<next_layer_type>::value, "AsyncWriteStream type requirements not met");
163 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
166 Операция — static_assert(detail::is_completion_token_for<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
169 Возвращает next_layer_.async_write_some(buffers, std::forward<WriteHandler>(handler))
```

<a id="sym-1622167"></a>

## boost::beast::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 177 · function

```
std::size_t boost::beast::buffered_read_stream::read_some(MutableBufferSequence const & buffers)
```

AST · строки 177–190

```
180 Операция — static_assert(is_sync_read_stream<next_layer_type>::value, "SyncReadStream type requirements not met");
182 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
185 Объявляет — error_code ec;
186 Объявляет — auto n = read_some(buffers, ec);
187 Если (ec)
188   Вызывает BOOST_THROW_EXCEPTION(system_error{ec})
189 Возвращает n
```

<a id="sym-1622168"></a>

## boost::beast::buffered_read_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 196 · function

```
std::size_t boost::beast::buffered_read_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

AST · строки 196–222

```
199 Операция — static_assert(is_sync_read_stream<next_layer_type>::value, "SyncReadStream type requirements not met");
201 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
204 Если (buffer_.size() == 0)
206   Если (capacity_ == 0)
207     Возвращает next_layer_.read_some(buffers, ec)
208   Вызывает buffer_.commit(next_layer_.read_some( buffer_.prepare(read_size(buffer_, capacity_)), ec))
211   Если (ec)
212     Возвращает 0
214 Иначе
216   Записывает в ec значение {}
218 Объявляет — auto bytes_transferred = net::buffer_copy(buffers, buffer_.data());
220 Вызывает buffer_.consume(bytes_transferred)
221 Возвращает bytes_transferred
```

<a id="sym-1622169"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffered_read_stream.hpp, строка 226 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Текст тела в диапазоне Ctags · строки 226–246

```
232 Строка реализации — static_assert(is_async_read_stream<next_layer_type>::value,
233 Строка реализации — "AsyncReadStream type requirements not met");
234 Строка реализации — static_assert(net::is_mutable_buffer_sequence<
235 Строка реализации — MutableBufferSequence>::value,
236 Строка реализации — "MutableBufferSequence type requirements not met");
237 Условие в исходнике — if(buffer_.size() == 0 && capacity_ == 0)
238 Возвращает — return next_layer_.async_read_some(buffers,
239 Строка реализации — std::forward<ReadHandler>(handler));
240 Возвращает — return net::async_initiate<
241 Строка реализации — ReadHandler,
242 Строка реализации — void(error_code, std::size_t)>(
243 Строка реализации — typename ops::run_read_op{this},
244 Строка реализации — handler,
245 Строка реализации — &buffers);
```

<a id="sym-1622170"></a>

## boost::beast::buffers_adaptor::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 50 · prototype

```
boost::beast::buffers_adaptor::subrange::subrange(iter_type first,iter_type last,std::size_t pos=0,std::size_t n=(std::numeric_limits<std::size_t>::max)())
```

[Разбор связанной реализации](symbols-1623.md#sym-1622204)

Комментарий исходника

```
construct from two iterators plus optionally subrange definition
```

<a id="sym-1622171"></a>

## boost::beast::buffers_adaptor::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 58 · function

```
boost::beast::buffers_adaptor::subrange::subrange(subrange const & other)
```

AST · строки 58–65

```
60 Инициализирует — : first_(other.first_) , last_(other.last_) , first_offset_(other.first_offset_) , last_size_(other.last_size_)
64 Пустое тело функции.
```

<a id="sym-1622172"></a>

## boost::beast::buffers_adaptor::subrange::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 67 · function

```
subrange & boost::beast::buffers_adaptor::subrange::operator =(subrange const & other)
```

Границы Ctags · строки 67–75

```
70 Записывает в first_ значение other.first_
71 Записывает в last_ значение other.last_
72 Записывает в first_offset_ значение other.first_offset_
73 Записывает в last_size_ значение other.last_size_
74 Возвращает *this
```

<a id="sym-1622173"></a>

## boost::beast::buffers_adaptor::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 77 · prototype

```
boost::beast::buffers_adaptor::subrange::subrange(subrange const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622171)

<a id="sym-1622174"></a>

## boost::beast::buffers_adaptor::subrange::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 79 · prototype

```
subrange & boost::beast::buffers_adaptor::subrange::operator =(subrange const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622172)

<a id="sym-1622175"></a>

## boost::beast::buffers_adaptor::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 86 · function

```
boost::beast::buffers_adaptor::subrange::subrange(subrange<true> const & other)
```

AST · строки 86–92

```
87 Инициализирует — : first_(other.first_) , last_(other.last_) , first_offset_(other.first_offset_) , last_size_(other.last_size_)
91 Пустое тело функции.
```

<a id="sym-1622176"></a>

## boost::beast::buffers_adaptor::subrange::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 95 · prototype

```
iterator boost::beast::buffers_adaptor::subrange::begin() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622207)

<a id="sym-1622177"></a>

## boost::beast::buffers_adaptor::subrange::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 98 · prototype

```
iterator boost::beast::buffers_adaptor::subrange::end() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622208)

<a id="sym-1622178"></a>

## boost::beast::buffers_adaptor::subrange::adjust

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 105 · prototype

```
void boost::beast::buffers_adaptor::subrange::adjust(std::size_t pos,std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622205)

<a id="sym-1622179"></a>

## boost::beast::buffers_adaptor::subrange::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 144 · prototype

```
boost::beast::buffers_adaptor::subrange::iterator::iterator(subrange<isMutable> const * parent,iter_type it)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622210)

<a id="sym-1622180"></a>

## boost::beast::buffers_adaptor::subrange::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 148 · prototype

```
boost::beast::buffers_adaptor::subrange::iterator::iterator()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622209)

<a id="sym-1622181"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 151 · prototype

```
value_type boost::beast::buffers_adaptor::subrange::iterator::operator *() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622211)

<a id="sym-1622182"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 154 · prototype

```
pointer boost::beast::buffers_adaptor::subrange::iterator::operator ->() const
```

Явное объявление · строки 154–154

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622183"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 157 · prototype

```
iterator & boost::beast::buffers_adaptor::subrange::iterator::operator ++()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622212)

<a id="sym-1622184"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 160 · prototype

```
iterator boost::beast::buffers_adaptor::subrange::iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622213)

<a id="sym-1622185"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 163 · prototype

```
iterator & boost::beast::buffers_adaptor::subrange::iterator::operator --()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622214)

<a id="sym-1622186"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 166 · prototype

```
iterator boost::beast::buffers_adaptor::subrange::iterator::operator --(int)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622215)

<a id="sym-1622187"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 169 · prototype

```
bool boost::beast::buffers_adaptor::subrange::iterator::operator ==(iterator const & b) const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622216)

<a id="sym-1622188"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 172 · prototype

```
bool boost::beast::buffers_adaptor::subrange::iterator::operator !=(iterator const & b) const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622217)

<a id="sym-1622189"></a>

## boost::beast::buffers_adaptor::end_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 185 · function

```
iter_type boost::beast::buffers_adaptor::end_impl() const
```

AST · строки 185–189

```
188 Возвращает out_ == end_ ? end_ : std::next(out_)
```

<a id="sym-1622190"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 193 · function

```
boost::beast::buffers_adaptor::buffers_adaptor(buffers_adaptor const & other,std::size_t nbegin,std::size_t nout,std::size_t nend)
```

AST · строки 193–208

```
198 Инициализирует — : bs_(other.bs_) , begin_(std::next(net::buffer_sequence_begin(bs_), nbegin)) , out_(std::next(net::buffer_sequence_begin(bs_), nout)) , end_(std::next(net::buffer_sequence_begin(bs_), nend)) , max_size_(other.max_size_) , in_pos_(other.in_pos_) , in_size_(other.in_size_) , out_pos_(other.out_pos_) , out_end_(other.out_end_)
207 Пустое тело функции.
```

<a id="sym-1622191"></a>

## boost::beast::__anon5222a32e0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 219 · function

```
boost::beast::__anon5222a32e0102
```

Лямбда AST · строки 219–221

```
218 Захват лямбды — [&bs]
220 Возвращает buffer_bytes(bs)
```

<a id="sym-1622192"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 212 · function

```
boost::beast::buffers_adaptor::buffers_adaptor(MutableBufferSequence const & bs)
```

AST · строки 212–223

```
213 Инициализирует — : bs_(bs) , begin_(net::buffer_sequence_begin(bs_)) , out_ (net::buffer_sequence_begin(bs_)) , end_ (net::buffer_sequence_begin(bs_)) , max_size_( [&bs] { return buffer_bytes(bs); }())
222 Пустое тело функции.
```

<a id="sym-1622193"></a>

## boost::beast::__anon5222a32e0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 236 · function

```
boost::beast::__anon5222a32e0202
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&]
237 Возвращает buffer_bytes(bs_)
```

<a id="sym-1622194"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 228 · function

```
boost::beast::buffers_adaptor::buffers_adaptor(boost::in_place_init_t,Args &&...args)
```

AST · строки 228–240

```
230 Инициализирует — : bs_{std::forward<Args>(args)...} , begin_(net::buffer_sequence_begin(bs_)) , out_ (net::buffer_sequence_begin(bs_)) , end_ (net::buffer_sequence_begin(bs_)) , max_size_( [&] { return buffer_bytes(bs_); }())
239 Пустое тело функции.
```

<a id="sym-1622195"></a>

## boost::beast::buffers_adaptor::buffers_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 244 · function

```
boost::beast::buffers_adaptor::buffers_adaptor(buffers_adaptor const & other)
```

AST · строки 244–257

```
245 Инициализирует — : buffers_adaptor( other, std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.begin_), std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.out_), std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.end_))
256 Пустое тело функции.
```

<a id="sym-1622196"></a>

## boost::beast::buffers_adaptor::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 262 · function

```
buffers_adaptor & boost::beast::buffers_adaptor::operator =(buffers_adaptor const & other)
```

AST · строки 262–289

```
265 Если (this == &other)
266   Возвращает *this
267 Объявляет — auto const nbegin = std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.begin_);
270 Объявляет — auto const nout = std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.out_);
273 Объявляет — auto const nend = std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.end_);
276 Записывает в bs_ значение other.bs_
277 Записывает в begin_ значение std::next( net::buffer_sequence_begin(bs_), nbegin)
279 Записывает в out_ значение std::next( net::buffer_sequence_begin(bs_), nout)
281 Записывает в end_ значение std::next( net::buffer_sequence_begin(bs_), nend)
283 Записывает в max_size_ значение other.max_size_
284 Записывает в in_pos_ значение other.in_pos_
285 Записывает в in_size_ значение other.in_size_
286 Записывает в out_pos_ значение other.out_pos_
287 Записывает в out_end_ значение other.out_end_
288 Возвращает *this
```

<a id="sym-1622197"></a>

## boost::beast::buffers_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 296 · function

```
auto boost::beast::buffers_adaptor::data() const
```

Возвращает результат const_buffers_type с аргументами  begin_, end_, in_pos_, in_size_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–302

```
299 Возвращает const_buffers_type( begin_, end_, in_pos_, in_size_)
```

<a id="sym-1622198"></a>

## boost::beast::buffers_adaptor::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 307 · function

```
auto boost::beast::buffers_adaptor::data()
```

Возвращает результат mutable_buffers_type с аргументами  begin_, end_, in_pos_, in_size_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–313

```
310 Возвращает mutable_buffers_type( begin_, end_, in_pos_, in_size_)
```

<a id="sym-1622199"></a>

## boost::beast::buffers_adaptor::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 318 · function

```
mutable_buffers_type boost::beast::buffers_adaptor::prepare(std::size_t n)
```

AST · строки 318–355

```
321 Объявляет — auto prepared = n;
322 Записывает в end_ значение out_
323 Если (end_ != net::buffer_sequence_end(bs_))
325   Объявляет — auto size = buffer_bytes(*end_) - out_pos_;
326   Если (n > size)
328     Обновляет n операцией -= с size
329     Цикл с условием — while(++end_ != net::buffer_sequence_end(bs_))
332       Записывает в size значение buffer_bytes(*end_)
333       Если (n < size)
335         Записывает в out_end_ значение n
336         Записывает в n значение 0
337         Операция — ++end_
338         Выходит из ближайшего цикла или switch — break;
340       Обновляет n операцией -= с size
341       Записывает в out_end_ значение size
344   Иначе
346     Операция — ++end_
347     Записывает в out_end_ значение out_pos_ + n
348     Записывает в n значение 0
351 Если (n > 0)
352   Вызывает BOOST_THROW_EXCEPTION(std::length_error{ "buffers_adaptor too long"})
354 Возвращает mutable_buffers_type(out_, end_, out_pos_, prepared)
```

<a id="sym-1622200"></a>

## boost::beast::buffers_adaptor::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 360 · function

```
void boost::beast::buffers_adaptor::commit(std::size_t n)
```

AST · строки 360–391

```
362 Если (out_ == end_)
363   Завершает вызов без значения
364 Объявляет — auto const last = std::prev(end_);
365 Цикл с условием — while(out_ != last)
367   Объявляет — auto const avail = buffer_bytes(*out_) - out_pos_;
369   Если (n < avail)
371     Обновляет out_pos_ операцией += с n
372     Обновляет in_size_ операцией += с n
373     Завершает вызов без значения
375   Операция — ++out_
376   Обновляет n операцией -= с avail
377   Записывает в out_pos_ значение 0
378   Обновляет in_size_ операцией += с avail
381 Записывает в n значение std::min<std::size_t>( n, out_end_ - out_pos_)
383 Обновляет out_pos_ операцией += с n
384 Обновляет in_size_ операцией += с n
385 Если (out_pos_ == buffer_bytes(*out_))
387   Операция — ++out_
388   Записывает в out_pos_ значение 0
389   Записывает в out_end_ значение 0
```

<a id="sym-1622201"></a>

## boost::beast::buffers_adaptor::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 396 · function

```
void boost::beast::buffers_adaptor::consume(std::size_t n)
```

AST · строки 396–424

```
398 Цикл с условием — while(begin_ != out_)
400   Объявляет — auto const avail = buffer_bytes(*begin_) - in_pos_;
402   Если (n < avail)
404     Обновляет in_size_ операцией -= с n
405     Обновляет in_pos_ операцией += с n
406     Завершает вызов без значения
408   Обновляет n операцией -= с avail
409   Обновляет in_size_ операцией -= с avail
410   Записывает в in_pos_ значение 0
411   Операция — ++begin_
413 Объявляет — auto const avail = out_pos_ - in_pos_;
414 Если (n < avail)
416   Обновляет in_size_ операцией -= с n
417   Обновляет in_pos_ операцией += с n
419 Иначе
421   Обновляет in_size_ операцией -= с avail
422   Записывает в in_pos_ значение out_pos_
```

<a id="sym-1622202"></a>

## boost::beast::buffers_adaptor::make_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 429 · function

```
subrange<true> boost::beast::buffers_adaptor::make_subrange(std::size_t pos,std::size_t n)
```

AST · строки 429–435

```
432 Возвращает subrange<true>( begin_, net::buffer_sequence_end(bs_), in_pos_ + pos, n)
```

<a id="sym-1622203"></a>

## boost::beast::buffers_adaptor::make_subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 440 · function

```
subrange<false> boost::beast::buffers_adaptor::make_subrange(std::size_t pos,std::size_t n) const
```

AST · строки 440–446

```
443 Возвращает subrange<false>( begin_, net::buffer_sequence_end(bs_), in_pos_ + pos, n)
```

<a id="sym-1622204"></a>

## boost::beast::buffers_adaptor::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 455 · function

```
boost::beast::buffers_adaptor::subrange::subrange(iter_type first,iter_type last,std::size_t pos,std::size_t n)
```

AST · строки 455–466

```
460 Инициализирует — : first_(first) , last_(last) , first_offset_(0) , last_size_((std::numeric_limits<std::size_t>::max)())
465 Вызывает adjust(pos, n)
```

<a id="sym-1622205"></a>

## boost::beast::buffers_adaptor::subrange::adjust

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 473 · function

```
void boost::beast::buffers_adaptor::subrange::adjust(std::size_t pos,std::size_t n)
```

AST · строки 473–550

```
477 Если (n == 0)
478   Записывает в last_ значение first_
480 Если (first_ == last_)
482   Записывает в first_offset_ значение 0
483   Записывает в last_size_ значение 0
484   Завершает вызов без значения
487 Объявляет — auto is_last = [this](iter_type iter) { return std::next(iter) == last_; };
492 Обновляет pos операцией += с first_offset_
493 Цикл с условием — while (pos)
495   Объявляет — auto adjust = (std::min)(pos, first_->size());
496   Если (adjust >= first_->size())
498     Операция — ++first_
499     Записывает в first_offset_ значение 0
500     Обновляет pos операцией -= с adjust
502   Иначе
504     Записывает в first_offset_ значение adjust
505     Записывает в pos значение 0
506     Выходит из ближайшего цикла или switch — break;
510 Объявляет — auto current = first_;
511 Объявляет — auto max_elem = current->size() - first_offset_;
512 Если (is_last(current))
515   Записывает в last_size_ значение (std::min)(max_elem, n)
516   Записывает в last_ значение std::next(current)
517   Завершает вызов без значения
519 Иначе
519   Если (max_elem >= n)
521     Записывает в last_ значение std::next(current)
522     Записывает в last_size_ значение n
524   Иначе
526     Обновляет n операцией -= с max_elem
527     Операция — ++current
530 Цикл — for (;;)
532   Записывает в max_elem значение current->size()
533   Если (is_last(current))
535     Записывает в last_size_ значение (std::min)(n, last_size_)
536     Завершает вызов без значения
538   Иначе
538     Если (max_elem < n)
540       Обновляет n операцией -= с max_elem
541       Операция — ++current
543     Иначе
545       Записывает в last_size_ значение n
546       Записывает в last_ значение std::next(current)
547       Завершает вызов без значения
```

<a id="sym-1622206"></a>

## boost::beast::buffers_adaptor::subrange::adjust::__anon5222a32e0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 487 · function

```
boost::beast::buffers_adaptor::subrange::adjust::__anon5222a32e0302(iter_type iter)
```

Лямбда AST · строки 487–489

```
487 Захват лямбды — [this]
488 Возвращает std::next(iter) == last_
```

<a id="sym-1622207"></a>

## boost::beast::buffers_adaptor::subrange::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 558 · function

```
iterator boost::beast::buffers_adaptor::subrange::begin() const
```

Возвращает результат iterator с аргументами this, first_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–562

```
561 Возвращает iterator(this, first_)
```

<a id="sym-1622208"></a>

## boost::beast::buffers_adaptor::subrange::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 569 · function

```
iterator boost::beast::buffers_adaptor::subrange::end() const
```

Возвращает результат iterator с аргументами this, last_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 569–573

```
572 Возвращает iterator(this, last_)
```

<a id="sym-1622209"></a>

## boost::beast::buffers_adaptor::subrange::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 583 · function

```
boost::beast::buffers_adaptor::subrange::iterator::iterator()
```

AST · строки 583–587

```
584 Инициализирует — : parent_(nullptr) , it_()
586 Пустое тело функции.
```

<a id="sym-1622210"></a>

## boost::beast::buffers_adaptor::subrange::iterator::iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 594 · function

```
boost::beast::buffers_adaptor::subrange::iterator::iterator(subrange<isMutable> const * parent,iter_type it)
```

AST · строки 594–599

```
596 Инициализирует — : parent_(parent) , it_(it)
598 Пустое тело функции.
```

<a id="sym-1622211"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 607 · function

```
value_type boost::beast::buffers_adaptor::subrange::iterator::operator *() const
```

AST · строки 607–625

```
610 Объявляет — value_type result = *it_;
612 Если (it_ == parent_->first_)
613   Обновляет result операцией += с parent_->first_offset_
615 Если (std::next(it_) == parent_->last_)
617   Записывает в result значение value_type( result.data(), (std::min)( parent_->last_size_, result.size()))
624 Возвращает result
```

<a id="sym-1622212"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 633 · function

```
iterator & boost::beast::buffers_adaptor::subrange::iterator::operator ++()
```

AST · строки 633–638

```
636 Операция — ++it_
637 Возвращает *this
```

<a id="sym-1622213"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 646 · function

```
iterator boost::beast::buffers_adaptor::subrange::iterator::operator ++(int)
```

AST · строки 646–652

```
649 Объявляет — auto result = *this;
650 Операция — ++it_
651 Возвращает result
```

<a id="sym-1622214"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 660 · function

```
iterator & boost::beast::buffers_adaptor::subrange::iterator::operator --()
```

AST · строки 660–665

```
663 Операция — --it_
664 Возвращает *this
```

<a id="sym-1622215"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 673 · function

```
iterator boost::beast::buffers_adaptor::subrange::iterator::operator --(int)
```

AST · строки 673–679

```
676 Объявляет — auto result = *this;
677 Операция — --it_
678 Возвращает result
```

<a id="sym-1622216"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 687 · function

```
bool boost::beast::buffers_adaptor::subrange::iterator::operator ==(iterator const & b) const
```

Результат определяет оператор == для левого операнда it_ и правого операнда b.it_.

AST · строки 687–691

```
690 Возвращает it_ == b.it_
```

<a id="sym-1622217"></a>

## boost::beast::buffers_adaptor::subrange::iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_adaptor.hpp, строка 699 · function

```
bool boost::beast::buffers_adaptor::subrange::iterator::operator !=(iterator const & b) const
```

AST · строки 699–703

```
702 Возвращает !(*this == b)
```

<a id="sym-1622218"></a>

## boost::beast::buffers_cat_view::buffers_cat_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 35 · function

```
boost::beast::buffers_cat_view::buffers_cat_view(Buffer const & buffer)
```

AST · строки 35–38

```
36 Инициализирует — : buffer_(buffer)
37 Пустое тело функции.
```

<a id="sym-1622219"></a>

## boost::beast::buffers_cat_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 41 · function

```
const_iterator boost::beast::buffers_cat_view::begin() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_CAT_HPP
```

Возвращает результат net::buffer_sequence_begin с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает net::buffer_sequence_begin(buffer_)
```

<a id="sym-1622220"></a>

## boost::beast::buffers_cat_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 47 · function

```
const_iterator boost::beast::buffers_cat_view::end() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_CAT_HPP
```

Возвращает результат net::buffer_sequence_end с аргументами buffer_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает net::buffer_sequence_end(buffer_)
```

<a id="sym-1622221"></a>

## boost::beast::detail::buffers_cat_view_iterator_base::past_end::operator bool

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 95 · function

```
boost::beast::detail::buffers_cat_view_iterator_base::past_end::operator bool() const
```

Каждый обычный вызов этой реализации возвращает true.

Границы Ctags · строки 95–98

```
97 Возвращает true
```

<a id="sym-1622222"></a>

## boost::beast::buffers_cat_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 131 · prototype

```
boost::beast::buffers_cat_view::const_iterator::const_iterator()
```

Явное объявление · строки 131–131

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622223"></a>

## boost::beast::buffers_cat_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 132 · prototype

```
boost::beast::buffers_cat_view::const_iterator::const_iterator(const_iterator const & other)
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622224"></a>

## boost::beast::buffers_cat_view::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 133 · prototype

```
const_iterator & boost::beast::buffers_cat_view::const_iterator::operator =(const_iterator const & other)
```

Явное объявление · строки 133–133

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622225"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 137 · prototype

```
bool boost::beast::buffers_cat_view::const_iterator::operator ==(const_iterator const & other) const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622250)

<a id="sym-1622226"></a>

## boost::beast::buffers_cat_view::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 140 · function

```
bool boost::beast::buffers_cat_view::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 140–143

```
142 Возвращает ! (*this == other)
```

<a id="sym-1622227"></a>

## boost::beast::buffers_cat_view::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 146 · prototype

```
reference boost::beast::buffers_cat_view::const_iterator::operator *() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622251)

<a id="sym-1622228"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 149 · prototype

```
pointer boost::beast::buffers_cat_view::const_iterator::operator ->() const
```

Явное объявление · строки 149–149

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622229"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 152 · prototype

```
const_iterator & boost::beast::buffers_cat_view::const_iterator::operator ++()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622252)

<a id="sym-1622230"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 155 · prototype

```
const_iterator boost::beast::buffers_cat_view::const_iterator::operator ++(int)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622253)

<a id="sym-1622231"></a>

## boost::beast::buffers_cat_view::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 158 · prototype

```
const_iterator & boost::beast::buffers_cat_view::const_iterator::operator --()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622254)

<a id="sym-1622232"></a>

## boost::beast::buffers_cat_view::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 161 · prototype

```
const_iterator boost::beast::buffers_cat_view::const_iterator::operator --(int)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622255)

<a id="sym-1622233"></a>

## boost::beast::buffers_cat_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 164 · prototype

```
boost::beast::buffers_cat_view::const_iterator::const_iterator(detail::tuple<Bn...> const & bn,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622248)

<a id="sym-1622234"></a>

## boost::beast::buffers_cat_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 168 · prototype

```
boost::beast::buffers_cat_view::const_iterator::const_iterator(detail::tuple<Bn...> const & bn,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622249)

<a id="sym-1622235"></a>

## boost::beast::buffers_cat_view::const_iterator::dereference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 177 · function

```
reference boost::beast::buffers_cat_view::const_iterator::dereference::operator ()(mp11::mp_size_t<0>)
```

Передаёт управление BOOST_BEAST_LOGIC_ERROR_RETURN с аргументами  "Dereferencing a default-constructed iterator", {}. Сам вызов записан как отдельная инструкция.

AST · строки 177–181

```
179 Вызывает BOOST_BEAST_LOGIC_ERROR_RETURN( "Dereferencing a default-constructed iterator", {})
```

<a id="sym-1622236"></a>

## boost::beast::buffers_cat_view::const_iterator::dereference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 184 · function

```
reference boost::beast::buffers_cat_view::const_iterator::dereference::operator ()(mp11::mp_size_t<sizeof...(Bn)+1>)
```

Передаёт управление BOOST_BEAST_LOGIC_ERROR_RETURN с аргументами  "Dereferencing a one-past-the-end iterator", {}. Сам вызов записан как отдельная инструкция.

AST · строки 184–188

```
186 Вызывает BOOST_BEAST_LOGIC_ERROR_RETURN( "Dereferencing a one-past-the-end iterator", {})
```

<a id="sym-1622237"></a>

## boost::beast::buffers_cat_view::const_iterator::dereference::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 191 · function

```
reference boost::beast::buffers_cat_view::const_iterator::dereference::operator ()(I)
```

AST · строки 191–194

```
193 Возвращает *self.it_.template get<I::value>()
```

<a id="sym-1622238"></a>

## boost::beast::buffers_cat_view::const_iterator::increment::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 202 · function

```
void boost::beast::buffers_cat_view::const_iterator::increment::operator ()(mp11::mp_size_t<0>)
```

Передаёт управление BOOST_BEAST_LOGIC_ERROR с аргументами  "Incrementing a default-constructed iterator". Сам вызов записан как отдельная инструкция.

AST · строки 202–206

```
204 Вызывает BOOST_BEAST_LOGIC_ERROR( "Incrementing a default-constructed iterator")
```

<a id="sym-1622239"></a>

## boost::beast::buffers_cat_view::const_iterator::increment::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 210 · function

```
void boost::beast::buffers_cat_view::const_iterator::increment::operator ()(mp11::mp_size_t<I>)
```

AST · строки 210–214

```
212 Операция — ++self.it_.template get<I>()
213 Вызывает next(mp11::mp_size_t<I>{})
```

<a id="sym-1622240"></a>

## boost::beast::buffers_cat_view::const_iterator::increment::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 218 · function

```
void boost::beast::buffers_cat_view::const_iterator::increment::next(mp11::mp_size_t<I>)
```

AST · строки 218–234

```
220 Объявляет — auto& it = self.it_.template get<I>();
221 Цикл — for(;;)
223   Если (it == net::buffer_sequence_end( detail::get<I-1>(*self.bn_)))
225     Выходит из ближайшего цикла или switch — break;
226   Если (net::const_buffer(*it).size() > 0)
227     Завершает вызов без значения
228   Операция — ++it
230 Вызывает self.it_.template emplace<I+1>( net::buffer_sequence_begin( detail::get<I>(*self.bn_)))
233 Вызывает next(mp11::mp_size_t<I+1>{})
```

<a id="sym-1622241"></a>

## boost::beast::buffers_cat_view::const_iterator::increment::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 237 · function

```
void boost::beast::buffers_cat_view::const_iterator::increment::operator ()(mp11::mp_size_t<sizeof...(Bn)>)
```

AST · строки 237–242

```
239 Объявляет — auto constexpr I = sizeof...(Bn);
240 Операция — ++self.it_.template get<I>()
241 Вызывает next(mp11::mp_size_t<I>{})
```

<a id="sym-1622242"></a>

## boost::beast::buffers_cat_view::const_iterator::increment::next

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 245 · function

```
void boost::beast::buffers_cat_view::const_iterator::increment::next(mp11::mp_size_t<sizeof...(Bn)>)
```

AST · строки 245–260

```
247 Объявляет — auto constexpr I = sizeof...(Bn);
248 Объявляет — auto& it = self.it_.template get<I>();
249 Цикл — for(;;)
251   Если (it == net::buffer_sequence_end( detail::get<I-1>(*self.bn_)))
253     Выходит из ближайшего цикла или switch — break;
254   Если (net::const_buffer(*it).size() > 0)
255     Завершает вызов без значения
256   Операция — ++it
259 Вызывает self.it_.template emplace<I+1>()
```

<a id="sym-1622243"></a>

## boost::beast::buffers_cat_view::const_iterator::increment::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 263 · function

```
void boost::beast::buffers_cat_view::const_iterator::increment::operator ()(mp11::mp_size_t<sizeof...(Bn)+1>)
```

Передаёт управление BOOST_BEAST_LOGIC_ERROR с аргументами  "Incrementing a one-past-the-end iterator". Сам вызов записан как отдельная инструкция.

AST · строки 263–267

```
265 Вызывает BOOST_BEAST_LOGIC_ERROR( "Incrementing a one-past-the-end iterator")
```

<a id="sym-1622244"></a>

## boost::beast::buffers_cat_view::const_iterator::decrement::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 275 · function

```
void boost::beast::buffers_cat_view::const_iterator::decrement::operator ()(mp11::mp_size_t<0>)
```

Передаёт управление BOOST_BEAST_LOGIC_ERROR с аргументами  "Decrementing a default-constructed iterator". Сам вызов записан как отдельная инструкция.

AST · строки 275–279

```
277 Вызывает BOOST_BEAST_LOGIC_ERROR( "Decrementing a default-constructed iterator")
```

<a id="sym-1622245"></a>

## boost::beast::buffers_cat_view::const_iterator::decrement::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 282 · function

```
void boost::beast::buffers_cat_view::const_iterator::decrement::operator ()(mp11::mp_size_t<1>)
```

AST · строки 282–299

```
284 Объявляет — auto constexpr I = 1;
286 Объявляет — auto& it = self.it_.template get<I>();
287 Цикл — for(;;)
289   Если (it == net::buffer_sequence_begin( detail::get<I-1>(*self.bn_)))
292     Вызывает BOOST_BEAST_LOGIC_ERROR( "Decrementing an iterator to the beginning")
295   Операция — --it
296   Если (net::const_buffer(*it).size() > 0)
297     Завершает вызов без значения
```

<a id="sym-1622246"></a>

## boost::beast::buffers_cat_view::const_iterator::decrement::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 303 · function

```
void boost::beast::buffers_cat_view::const_iterator::decrement::operator ()(mp11::mp_size_t<I>)
```

AST · строки 303–319

```
305 Объявляет — auto& it = self.it_.template get<I>();
306 Цикл — for(;;)
308   Если (it == net::buffer_sequence_begin( detail::get<I-1>(*self.bn_)))
310     Выходит из ближайшего цикла или switch — break;
311   Операция — --it
312   Если (net::const_buffer(*it).size() > 0)
313     Завершает вызов без значения
315 Вызывает self.it_.template emplace<I-1>( net::buffer_sequence_end( detail::get<I-2>(*self.bn_)))
318 Вызывает (*this)(mp11::mp_size_t<I-1>{})
```

<a id="sym-1622247"></a>

## boost::beast::buffers_cat_view::const_iterator::decrement::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 322 · function

```
void boost::beast::buffers_cat_view::const_iterator::decrement::operator ()(mp11::mp_size_t<sizeof...(Bn)+1>)
```

AST · строки 322–329

```
324 Объявляет — auto constexpr I = sizeof...(Bn)+1;
325 Вызывает self.it_.template emplace<I-1>( net::buffer_sequence_end( detail::get<I-2>(*self.bn_)))
328 Вызывает (*this)(mp11::mp_size_t<I-1>{})
```

<a id="sym-1622248"></a>

## boost::beast::buffers_cat_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 338 · function

```
boost::beast::buffers_cat_view::const_iterator::const_iterator(detail::tuple<Bn...> const & bn,std::true_type)
```

AST · строки 338–345

```
341 Инициализирует — : bn_(&bn)
344 Вызывает it_.template emplace<sizeof...(Bn)+1>()
```

<a id="sym-1622249"></a>

## boost::beast::buffers_cat_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 350 · function

```
boost::beast::buffers_cat_view::const_iterator::const_iterator(detail::tuple<Bn...> const & bn,std::false_type)
```

AST · строки 350–360

```
353 Инициализирует — : bn_(&bn)
355 Вызывает it_.template emplace<1>( net::buffer_sequence_begin( detail::get<0>(*bn_)))
358 Вызывает increment{*this}.next( mp11::mp_size_t<1>{})
```

<a id="sym-1622250"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 366 · function

```
bool boost::beast::buffers_cat_view::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 366–369

```
368 Возвращает bn_ == other.bn_ && it_ == other.it_
```

<a id="sym-1622251"></a>

## boost::beast::buffers_cat_view::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 375 · function

```
reference boost::beast::buffers_cat_view::const_iterator::operator *() const
```

AST · строки 375–382

```
378 Возвращает mp11::mp_with_index< sizeof...(Bn) + 2>( it_.index(), dereference{*this})
```

<a id="sym-1622252"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 388 · function

```
const_iterator & boost::beast::buffers_cat_view::const_iterator::operator ++()
```

AST · строки 388–396

```
391 Вызывает mp11::mp_with_index< sizeof...(Bn) + 2>( it_.index(), increment{*this})
395 Возвращает *this
```

<a id="sym-1622253"></a>

## boost::beast::buffers_cat_view::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 402 · function

```
const_iterator boost::beast::buffers_cat_view::const_iterator::operator ++(int)
```

AST · строки 402–408

```
405 Объявляет — auto temp = *this;
406 Операция — ++(*this)
407 Возвращает temp
```

<a id="sym-1622254"></a>

## boost::beast::buffers_cat_view::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 414 · function

```
const_iterator & boost::beast::buffers_cat_view::const_iterator::operator --()
```

AST · строки 414–422

```
417 Вызывает mp11::mp_with_index< sizeof...(Bn) + 2>( it_.index(), decrement{*this})
421 Возвращает *this
```

<a id="sym-1622255"></a>

## boost::beast::buffers_cat_view::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 428 · function

```
const_iterator boost::beast::buffers_cat_view::const_iterator::operator --(int)
```

AST · строки 428–434

```
431 Объявляет — auto temp = *this;
432 Операция — --(*this)
433 Возвращает temp
```

<a id="sym-1622256"></a>

## boost::beast::buffers_cat_view::buffers_cat_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 440 · function

```
boost::beast::buffers_cat_view::buffers_cat_view(Bn const &...bn)
```

AST · строки 440–443

```
441 Инициализирует — : bn_(bn...)
442 Пустое тело функции.
```

<a id="sym-1622257"></a>

## boost::beast::buffers_cat_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 448 · function

```
const_iterator boost::beast::buffers_cat_view::begin() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_CAT_HPP
```

AST · строки 448–452

```
451 Возвращает const_iterator{bn_, std::false_type{}}
```

<a id="sym-1622258"></a>

## boost::beast::buffers_cat_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_cat.hpp, строка 456 · function

```
const_iterator boost::beast::buffers_cat_view::end() const
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_CAT_HPP
```

AST · строки 456–460

```
459 Возвращает const_iterator{bn_, std::true_type{}}
```

<a id="sym-1622259"></a>

## boost::beast::detail::write_buffers_generator_op::write_buffers_generator_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_generator.hpp, строка 37 · function

```
boost::beast::detail::write_buffers_generator_op::write_buffers_generator_op(AsyncWriteStream & s,BuffersGenerator g)
```

AST · строки 37–42

```
39 Инициализирует — : s_(s) , g_(std::move(g))
41 Пустое тело функции.
```

<a id="sym-1622260"></a>

## boost::beast::detail::write_buffers_generator_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_generator.hpp, строка 45 · function

```
void boost::beast::detail::write_buffers_generator_op::operator ()(Self & self,error_code ec={},std::size_t n=0)
```

AST с фрагментами · строки 45–71

```
48 Вложенное определение — BOOST_ASIO_CORO_REENTER(*this)
68 Операция — complete: self.complete(ec, total_);
```

<a id="sym-1622261"></a>

## boost::beast::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_generator.hpp, строка 89 · function

```
size_t boost::beast::write(SyncWriteStream & stream,BuffersGenerator && generator,beast::error_code & ec)
```

AST · строки 89–116

```
94 Операция — static_assert( is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
98 Вызывает ec.clear()
99 Объявляет — size_t total = 0;
100 Цикл с условием — while(! generator.is_done())
102   Объявляет — auto cb = generator.prepare(ec);
103   Если (ec)
104     Выходит из ближайшего цикла или switch — break;
106   Объявляет — size_t n = net::write(stream, cb, ec);
108   Если (ec)
109     Выходит из ближайшего цикла или switch — break;
111   Вызывает generator.consume(n)
112   Обновляет total операцией += с n
115 Возвращает total
```

<a id="sym-1622262"></a>

## boost::beast::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_generator.hpp, строка 128 · function

```
std::size_t boost::beast::write(SyncWriteStream & stream,BuffersGenerator && generator)
```

AST · строки 128–139

```
130 Операция — static_assert( is_sync_write_stream<SyncWriteStream>::value, "SyncWriteStream type requirements not met");
133 Объявляет — beast::error_code ec;
134 Объявляет — std::size_t n = write( stream, std::forward<BuffersGenerator>(generator), ec);
136 Если (ec)
137   Вызывает BOOST_THROW_EXCEPTION(system_error{ ec })
138 Возвращает n
```

<a id="sym-1622263"></a>

## boost::beast::async_write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_generator.hpp, строка 151 · function

```
CompletionToken boost::beast::async_write(AsyncWriteStream & stream,BuffersGenerator generator,CompletionToken && token)
```

AST · строки 151–168

```
156 Операция — static_assert( beast::is_async_write_stream<AsyncWriteStream>::value, "AsyncWriteStream type requirements not met");
160 Возвращает net::async_compose< // CompletionToken, void(error_code, std::size_t)>( detail::write_buffers_generator_op< AsyncWriteStream, BuffersGenerator>{ stream, std::move(generator) }, token, stream)
```

<a id="sym-1622264"></a>

## boost::beast::buffers_prefix_view::const_iterator::BOOST_STATIC_ASSERT

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 46 · prototype

```
boost::beast::buffers_prefix_view::const_iterator::BOOST_STATIC_ASSERT(std::is_same<typename const_iterator::value_type,typename buffers_prefix_view::value_type>::value)
```

[Одноимённые определения макроса](macros.md#macro-143)

<a id="sym-1622265"></a>

## boost::beast::buffers_prefix_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 56 · prototype

```
boost::beast::buffers_prefix_view::const_iterator::const_iterator()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622266"></a>

## boost::beast::buffers_prefix_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 57 · prototype

```
boost::beast::buffers_prefix_view::const_iterator::const_iterator(const_iterator const & other)
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622267"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 59 · prototype

```
const_iterator & boost::beast::buffers_prefix_view::const_iterator::operator =(const_iterator const & other)
```

Явное объявление · строки 59–59

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622268"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 63 · function

```
bool boost::beast::buffers_prefix_view::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 63–66

```
65 Возвращает b_ == other.b_ && it_ == other.it_
```

<a id="sym-1622269"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 69 · function

```
bool boost::beast::buffers_prefix_view::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 69–72

```
71 Возвращает !(*this == other)
```

<a id="sym-1622270"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 75 · function

```
reference boost::beast::buffers_prefix_view::const_iterator::operator *() const
```

AST · строки 75–81

```
77 Объявляет — value_type v(*it_);
78 Если (remain_ < v.size())
79   Возвращает {v.data(), remain_}
80 Возвращает v
```

<a id="sym-1622271"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 84 · prototype

```
pointer boost::beast::buffers_prefix_view::const_iterator::operator ->() const
```

Явное объявление · строки 84–84

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622272"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 87 · function

```
const_iterator & boost::beast::buffers_prefix_view::const_iterator::operator ++()
```

AST · строки 87–92

```
89 Объявляет — value_type const v = *it_++;
90 Обновляет remain_ операцией -= с v.size()
91 Возвращает *this
```

<a id="sym-1622273"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 95 · function

```
const_iterator boost::beast::buffers_prefix_view::const_iterator::operator ++(int)
```

AST · строки 95–101

```
97 Объявляет — auto temp = *this;
98 Объявляет — value_type const v = *it_++;
99 Обновляет remain_ операцией -= с v.size()
100 Возвращает temp
```

<a id="sym-1622274"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 104 · function

```
const_iterator & boost::beast::buffers_prefix_view::const_iterator::operator --()
```

AST · строки 104–109

```
106 Объявляет — value_type const v = *--it_;
107 Обновляет remain_ операцией += с v.size()
108 Возвращает *this
```

<a id="sym-1622275"></a>

## boost::beast::buffers_prefix_view::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 112 · function

```
const_iterator boost::beast::buffers_prefix_view::const_iterator::operator --(int)
```

AST · строки 112–118

```
114 Объявляет — auto temp = *this;
115 Объявляет — value_type const v = *--it_;
116 Обновляет remain_ операцией += с v.size()
117 Возвращает temp
```

<a id="sym-1622276"></a>

## boost::beast::buffers_prefix_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 121 · function

```
boost::beast::buffers_prefix_view::const_iterator::const_iterator(buffers_prefix_view const & b,std::true_type)
```

AST · строки 121–128

```
124 Инициализирует — : b_(&b) , remain_(b.remain_) , it_(b_->end_)
127 Пустое тело функции.
```

<a id="sym-1622277"></a>

## boost::beast::buffers_prefix_view::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 130 · function

```
boost::beast::buffers_prefix_view::const_iterator::const_iterator(buffers_prefix_view const & b,std::false_type)
```

AST · строки 130–137

```
133 Инициализирует — : b_(&b) , remain_(b_->size_) , it_(net::buffer_sequence_begin(b_->bs_))
136 Пустое тело функции.
```

<a id="sym-1622278"></a>

## boost::beast::buffers_prefix_view::setup

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 145 · function

```
void boost::beast::buffers_prefix_view::setup(std::size_t size)
```

AST · строки 145–167

```
147 Записывает в size_ значение 0
148 Записывает в remain_ значение 0
149 Записывает в end_ значение net::buffer_sequence_begin(bs_)
150 Объявляет — auto const last = bs_.end();
151 Цикл с условием — while(end_ != last)
153   Объявляет — auto const len = buffer_bytes(*end_++);
154   Если (len >= size)
156     Обновляет size_ операцией += с size
159     Вызывает BOOST_STATIC_ASSERT(std::is_unsigned< decltype(remain_)>::value)
161     Записывает в remain_ значение size - len
162     Выходит из ближайшего цикла или switch — break;
164   Обновляет size операцией -= с len
165   Обновляет size_ операцией += с len
```

<a id="sym-1622279"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 171 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(buffers_prefix_view const & other,std::size_t dist)
```

AST · строки 171–179

```
174 Инициализирует — : bs_(other.bs_) , size_(other.size_) , remain_(other.remain_) , end_(std::next(bs_.begin(), dist))
178 Пустое тело функции.
```

<a id="sym-1622280"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 183 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(buffers_prefix_view const & other)
```

AST · строки 183–189

```
184 Инициализирует — : buffers_prefix_view(other, std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.end_))
188 Пустое тело функции.
```

<a id="sym-1622281"></a>

## boost::beast::buffers_prefix_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 194 · function

```
buffers_prefix_view & boost::beast::buffers_prefix_view::operator =(buffers_prefix_view const & other)
```

AST · строки 194–207

```
197 Объявляет — auto const dist = std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.end_);
200 Записывает в bs_ значение other.bs_
201 Записывает в size_ значение other.size_
202 Записывает в remain_ значение other.remain_
203 Записывает в end_ значение std::next( net::buffer_sequence_begin(bs_), dist)
206 Возвращает *this
```

<a id="sym-1622282"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 211 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,Buffers const & bs)
```

AST · строки 211–217

```
214 Инициализирует — : bs_(bs)
216 Вызывает setup(size)
```

<a id="sym-1622283"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 222 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,boost::in_place_init_t,Args &&...args)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_PREFIX_HPP
```

AST · строки 222–229

```
226 Инициализирует — : bs_(std::forward<Args>(args)...)
228 Вызывает setup(size)
```

<a id="sym-1622284"></a>

## boost::beast::buffers_prefix_view::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 234 · function

```
const_iterator boost::beast::buffers_prefix_view::begin() const
```

AST · строки 234–239

```
237 Возвращает const_iterator{ *this, std::false_type{}}
```

<a id="sym-1622285"></a>

## boost::beast::buffers_prefix_view::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 244 · function

```
const_iterator boost::beast::buffers_prefix_view::end() const
```

AST · строки 244–249

```
247 Возвращает const_iterator{ *this, std::true_type{}}
```

<a id="sym-1622286"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 259 · prototype

```
boost::beast::buffers_prefix_view::buffers_prefix_view(buffers_prefix_view const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622280)

<a id="sym-1622287"></a>

## boost::beast::buffers_prefix_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 260 · prototype

```
buffers_prefix_view & boost::beast::buffers_prefix_view::operator =(buffers_prefix_view const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622281)

<a id="sym-1622288"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 262 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,net::const_buffer buffer)
```

AST · строки 262–273

```
265 Инициализирует — : net::const_buffer( buffer.data(), std::min<std::size_t>(size, buffer.size()) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , buffer.get_debug_check()
272 Пустое тело функции.
```

<a id="sym-1622289"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 276 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,boost::in_place_init_t,Args &&...args)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_PREFIX_HPP
```

AST · строки 276–284

```
280 Инициализирует — : buffers_prefix_view(size, net::const_buffer( std::forward<Args>(args)...))
283 Пустое тело функции.
```

<a id="sym-1622290"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 295 · prototype

```
boost::beast::buffers_prefix_view::buffers_prefix_view(buffers_prefix_view const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622280)

<a id="sym-1622291"></a>

## boost::beast::buffers_prefix_view::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 296 · prototype

```
buffers_prefix_view & boost::beast::buffers_prefix_view::operator =(buffers_prefix_view const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622281)

<a id="sym-1622292"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 298 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,net::mutable_buffer buffer)
```

AST · строки 298–309

```
301 Инициализирует — : net::mutable_buffer( buffer.data(), std::min<std::size_t>(size, buffer.size()) #if defined(BOOST_ASIO_ENABLE_BUFFER_DEBUGGING) , buffer.get_debug_check()
308 Пустое тело функции.
```

<a id="sym-1622293"></a>

## boost::beast::buffers_prefix_view::buffers_prefix_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_prefix.hpp, строка 312 · function

```
boost::beast::buffers_prefix_view::buffers_prefix_view(std::size_t size,boost::in_place_init_t,Args &&...args)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_IMPL_BUFFERS_PREFIX_HPP
```

AST · строки 312–320

```
316 Инициализирует — : buffers_prefix_view(size, net::mutable_buffer( std::forward<Args>(args)...))
319 Пустое тело функции.
```

<a id="sym-1622294"></a>

## boost::beast::buffers_suffix::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 52 · prototype

```
boost::beast::buffers_suffix::const_iterator::const_iterator()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622295"></a>

## boost::beast::buffers_suffix::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 53 · prototype

```
boost::beast::buffers_suffix::const_iterator::const_iterator(const_iterator const & other)
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622296"></a>

## boost::beast::buffers_suffix::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 55 · prototype

```
const_iterator & boost::beast::buffers_suffix::const_iterator::operator =(const_iterator const & other)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622297"></a>

## boost::beast::buffers_suffix::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 59 · function

```
bool boost::beast::buffers_suffix::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 59–62

```
61 Возвращает b_ == other.b_ && it_ == other.it_
```

<a id="sym-1622298"></a>

## boost::beast::buffers_suffix::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 65 · function

```
bool boost::beast::buffers_suffix::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 65–68

```
67 Возвращает !(*this == other)
```

<a id="sym-1622299"></a>

## boost::beast::buffers_suffix::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 71 · function

```
reference boost::beast::buffers_suffix::const_iterator::operator *() const
```

AST · строки 71–76

```
73 Если (it_ == b_->begin_)
74   Возвращает value_type(*it_) + b_->skip_
75 Возвращает value_type(*it_)
```

<a id="sym-1622300"></a>

## boost::beast::buffers_suffix::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 79 · prototype

```
pointer boost::beast::buffers_suffix::const_iterator::operator ->() const
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622301"></a>

## boost::beast::buffers_suffix::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 82 · function

```
const_iterator & boost::beast::buffers_suffix::const_iterator::operator ++()
```

AST · строки 82–86

```
84 Операция — ++it_
85 Возвращает *this
```

<a id="sym-1622302"></a>

## boost::beast::buffers_suffix::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 89 · function

```
const_iterator boost::beast::buffers_suffix::const_iterator::operator ++(int)
```

AST · строки 89–94

```
91 Объявляет — auto temp = *this;
92 Операция — ++(*this)
93 Возвращает temp
```

<a id="sym-1622303"></a>

## boost::beast::buffers_suffix::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 97 · function

```
const_iterator & boost::beast::buffers_suffix::const_iterator::operator --()
```

AST · строки 97–101

```
99 Операция — --it_
100 Возвращает *this
```

<a id="sym-1622304"></a>

## boost::beast::buffers_suffix::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 104 · function

```
const_iterator boost::beast::buffers_suffix::const_iterator::operator --(int)
```

AST · строки 104–109

```
106 Объявляет — auto temp = *this;
107 Операция — --(*this)
108 Возвращает temp
```

<a id="sym-1622305"></a>

## boost::beast::buffers_suffix::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 112 · function

```
boost::beast::buffers_suffix::const_iterator::const_iterator(buffers_suffix const & b,iter_type it)
```

AST · строки 112–118

```
115 Инициализирует — : it_(it) , b_(&b)
117 Пустое тело функции.
```

<a id="sym-1622306"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 125 · function

```
boost::beast::buffers_suffix::buffers_suffix()
```

AST · строки 125–128

```
126 Инициализирует — : begin_(net::buffer_sequence_begin(bs_))
127 Пустое тело функции.
```

<a id="sym-1622307"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 132 · function

```
boost::beast::buffers_suffix::buffers_suffix(buffers_suffix const & other)
```

AST · строки 132–138

```
133 Инициализирует — : buffers_suffix(other, std::distance<iter_type>( net::buffer_sequence_begin( other.bs_), other.begin_))
137 Пустое тело функции.
```

<a id="sym-1622308"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 142 · function

```
boost::beast::buffers_suffix::buffers_suffix(Buffers const & bs)
```

AST · строки 142–150

```
143 Инициализирует — : bs_(bs) , begin_(net::buffer_sequence_begin(bs_))
146 Операция — static_assert( net::is_const_buffer_sequence<Buffers>::value || net::is_mutable_buffer_sequence<Buffers>::value, "BufferSequence type requirements not met");
```

<a id="sym-1622309"></a>

## boost::beast::buffers_suffix::buffers_suffix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 155 · function

```
boost::beast::buffers_suffix::buffers_suffix(boost::in_place_init_t,Args &&...args)
```

AST · строки 155–164

```
156 Инициализирует — : bs_(std::forward<Args>(args)...) , begin_(net::buffer_sequence_begin(bs_))
159 Операция — static_assert(sizeof...(Args) > 0, "Missing constructor arguments");
161 Операция — static_assert( std::is_constructible<Buffers, Args...>::value, "Buffers not constructible from arguments");
```

<a id="sym-1622310"></a>

## boost::beast::buffers_suffix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 169 · function

```
buffers_suffix & boost::beast::buffers_suffix::operator =(buffers_suffix const & other)
```

AST · строки 169–180

```
172 Объявляет — auto const dist = std::distance<iter_type>( net::buffer_sequence_begin(other.bs_), other.begin_);
175 Записывает в bs_ значение other.bs_
176 Записывает в begin_ значение std::next( net::buffer_sequence_begin(bs_), dist)
178 Записывает в skip_ значение other.skip_
179 Возвращает *this
```

<a id="sym-1622311"></a>

## boost::beast::buffers_suffix::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 185 · function

```
const_iterator boost::beast::buffers_suffix::begin() const
```

AST · строки 185–189

```
188 Возвращает const_iterator{*this, begin_}
```

<a id="sym-1622312"></a>

## boost::beast::buffers_suffix::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 194 · function

```
const_iterator boost::beast::buffers_suffix::end() const
```

AST · строки 194–199

```
197 Возвращает const_iterator{*this, net::buffer_sequence_end(bs_)}
```

<a id="sym-1622313"></a>

## boost::beast::buffers_suffix::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/buffers_suffix.hpp, строка 204 · function

```
void boost::beast::buffers_suffix::consume(std::size_t amount)
```

AST · строки 204–220

```
206 Объявляет — auto const end = net::buffer_sequence_end(bs_);
208 Цикл — for(;amount > 0 && begin_ != end; ++begin_)
210   Объявляет — auto const len = buffer_bytes(*begin_) - skip_;
212   Если (amount < len)
214     Обновляет skip_ операцией += с amount
215     Выходит из ближайшего цикла или switch — break;
217   Обновляет amount операцией -= с len
218   Записывает в skip_ значение 0
```

<a id="sym-1622314"></a>

## boost::beast::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.hpp, строка 35 · prototype

```
BOOST_BEAST_DECL error_code boost::beast::make_error_code(error e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622315"></a>

## boost::beast::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.hpp, строка 39 · prototype

```
BOOST_BEAST_DECL error_condition boost::beast::make_error_condition(condition c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622316"></a>

## boost::beast::detail::error_codes::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 24 · function

```
const char * boost::beast::detail::error_codes::name() const
```

AST · строки 24–27

```
26 Возвращает "boost.beast"
```

<a id="sym-1622317"></a>

## boost::beast::detail::error_codes::error_codes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 29 · function

```
boost::beast::detail::error_codes::error_codes()
```

AST · строки 29–29

```
29 Инициализирует — : error_category(0x002f6e94401c6e8bu)
29 Пустое тело функции.
```

<a id="sym-1622318"></a>

## boost::beast::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 33 · function

```
BOOST_BEAST_DECL char const * boost::beast::detail::error_codes::message(int ev,char *,std::size_t) const
```

AST · строки 33–41

```
35 Выбор ветви — switch(static_cast<error>(ev))
37   Ветка default
38   Ветка error::timeout
38     Возвращает "The socket was closed due to a timeout"
```

<a id="sym-1622319"></a>

## boost::beast::detail::error_codes::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 45 · function

```
BOOST_BEAST_DECL std::string boost::beast::detail::error_codes::message(int ev) const
```

Возвращает результат message с аргументами ev, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает message(ev, nullptr, 0)
```

<a id="sym-1622320"></a>

## boost::beast::detail::error_codes::default_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 52 · function

```
BOOST_BEAST_DECL error_condition boost::beast::detail::error_codes::default_error_condition(int ev) const
```

AST · строки 52–61

```
54 Выбор ветви — switch(static_cast<error>(ev))
56   Ветка default
58   Ветка error::timeout
59     Возвращает condition::timeout
```

<a id="sym-1622321"></a>

## boost::beast::detail::error_conditions::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 69 · function

```
BOOST_BEAST_DECL const char * boost::beast::detail::error_conditions::name() const
```

AST · строки 69–72

```
71 Возвращает "boost.beast"
```

<a id="sym-1622322"></a>

## boost::beast::detail::error_conditions::error_conditions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 74 · function

```
boost::beast::detail::error_conditions::error_conditions()
```

AST · строки 74–74

```
74 Инициализирует — : error_category(0x3dd0b0ce843c5b10u)
74 Пустое тело функции.
```

<a id="sym-1622323"></a>

## boost::beast::detail::error_conditions::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 78 · function

```
BOOST_BEAST_DECL char const * boost::beast::detail::error_conditions::message(int cv,char *,std::size_t) const
```

AST · строки 78–86

```
80 Выбор ветви — switch(static_cast<condition>(cv))
82   Ветка default
83   Ветка condition::timeout
84     Возвращает "The operation timed out"
```

<a id="sym-1622324"></a>

## boost::beast::detail::error_conditions::message

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 90 · function

```
BOOST_BEAST_DECL std::string boost::beast::detail::error_conditions::message(int cv) const
```

Возвращает результат message с аргументами cv, nullptr, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает message(cv, nullptr, 0)
```

<a id="sym-1622325"></a>

## boost::beast::make_error_code

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 99 · function

```
error_code boost::beast::make_error_code(error e)
```

AST · строки 99–104

```
101 Объявляет — static detail::error_codes const cat{};
102 Возвращает error_code{static_cast< std::underlying_type<error>::type>(e), cat}
```

<a id="sym-1622326"></a>

## boost::beast::make_error_condition

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/error.ipp, строка 107 · function

```
error_condition boost::beast::make_error_condition(condition c)
```

AST · строки 107–112

```
109 Объявляет — static detail::error_conditions const cat{};
110 Возвращает error_condition{static_cast< std::underlying_type<condition>::type>(c), cat}
```

<a id="sym-1622327"></a>

## boost::beast::file_posix::native_close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 45 · function

```
int boost::beast::file_posix::native_close(native_handle_type & fd)
```

AST · строки 45–71

```
63 Объявляет — int ev = 0;
64 Если (fd != -1)
66   Если (::close(fd) != 0)
67     Записывает в ev значение errno
68   Записывает в fd значение -1
70 Возвращает ev
```

<a id="sym-1622328"></a>

## boost::beast::file_posix::~file_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 74 · function

```
boost::beast::file_posix::~file_posix()
```

Передаёт управление native_close с аргументами fd_. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает native_close(fd_)
```

<a id="sym-1622329"></a>

## boost::beast::file_posix::file_posix

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 80 · function

```
boost::beast::file_posix::file_posix(file_posix && other)
```

AST · строки 80–83

```
81 Инициализирует — : fd_(boost::exchange(other.fd_, -1))
82 Пустое тело функции.
```

<a id="sym-1622330"></a>

## boost::beast::file_posix::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 87 · function

```
file_posix & boost::beast::file_posix::operator =(file_posix && other)
```

AST · строки 87–95

```
89 Если (&other == this)
90   Возвращает *this
91 Вызывает native_close(fd_)
92 Записывает в fd_ значение other.fd_
93 Записывает в other.fd_ значение -1
94 Возвращает *this
```

<a id="sym-1622331"></a>

## boost::beast::file_posix::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 99 · function

```
void boost::beast::file_posix::native_handle(native_handle_type fd)
```

AST · строки 99–103

```
101 Вызывает native_close(fd_)
102 Записывает в fd_ значение fd
```

<a id="sym-1622332"></a>

## boost::beast::file_posix::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 107 · function

```
void boost::beast::file_posix::close(error_code & ec)
```

AST · строки 107–114

```
109 Объявляет — auto const ev = native_close(fd_);
110 Если (ev)
111   Вызывает ec.assign(ev, system_category())
112 Иначе
113   Записывает в ec значение {}
```

<a id="sym-1622333"></a>

## boost::beast::file_posix::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 118 · function

```
void boost::beast::file_posix::open(char const * path,file_mode mode,error_code & ec)
```

AST · строки 118–203

```
120 Объявляет — auto const ev = native_close(fd_);
121 Если (ev)
122   Вызывает ec.assign(ev, system_category())
123 Иначе
124   Записывает в ec значение {}
126 Объявляет — int f = 0;
127 Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
128   Объявляет — int advise = 0;
130 Выбор ветви — switch(mode)
132   Ветка default
133   Ветка file_mode::read
134     Записывает в f значение O_RDONLY
135   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
136     Записывает в advise значение POSIX_FADV_RANDOM
138   Выходит из ближайшего цикла или switch — break;
139   Ветка file_mode::scan
140     Записывает в f значение O_RDONLY
141   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
142     Записывает в advise значение POSIX_FADV_SEQUENTIAL
144   Выходит из ближайшего цикла или switch — break;
146   Ветка file_mode::write
147     Записывает в f значение O_RDWR | O_CREAT | O_TRUNC
148   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
149     Записывает в advise значение POSIX_FADV_RANDOM
151   Выходит из ближайшего цикла или switch — break;
153   Ветка file_mode::write_new
154     Записывает в f значение O_RDWR | O_CREAT | O_EXCL
155   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
156     Записывает в advise значение POSIX_FADV_RANDOM
158   Выходит из ближайшего цикла или switch — break;
160   Ветка file_mode::write_existing
161     Записывает в f значение O_RDWR | O_EXCL
162   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
163     Записывает в advise значение POSIX_FADV_RANDOM
165   Выходит из ближайшего цикла или switch — break;
167   Ветка file_mode::append
168     Записывает в f значение O_WRONLY | O_CREAT | O_APPEND
169   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
170     Записывает в advise значение POSIX_FADV_SEQUENTIAL
172   Выходит из ближайшего цикла или switch — break;
174   Ветка file_mode::append_existing
175     Записывает в f значение O_WRONLY | O_APPEND
176   Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
177     Записывает в advise значение POSIX_FADV_SEQUENTIAL
179   Выходит из ближайшего цикла или switch — break;
181 Цикл — for(;;)
183   Записывает в fd_ значение ::open(path, f, 0644)
184   Если (fd_ != -1)
185     Выходит из ближайшего цикла или switch — break;
186   Объявляет — auto const ev = errno;
187   Если (ev != EINTR)
189     Вызывает ec.assign(ev, system_category())
190     Завершает вызов без значения
193 Ветка препроцессора — #if BOOST_BEAST_USE_POSIX_FADVISE
194   Если (::posix_fadvise(fd_, 0, 0, advise))
196     Объявляет — auto const ev = errno;
197     Вызывает native_close(fd_)
198     Вызывает ec.assign(ev, system_category())
199     Завершает вызов без значения
202 Записывает в ec значение {}
```

<a id="sym-1622334"></a>

## boost::beast::file_posix::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 207 · function

```
std::uint64_t boost::beast::file_posix::size(error_code & ec) const
```

AST · строки 207–222

```
209 Если (fd_ == -1)
211   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
212   Возвращает 0
214 Объявляет — struct stat st;
215 Если (::fstat(fd_, &st) != 0)
217   Вызывает ec.assign(errno, system_category())
218   Возвращает 0
220 Записывает в ec значение {}
221 Возвращает st.st_size
```

<a id="sym-1622335"></a>

## boost::beast::file_posix::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 226 · function

```
std::uint64_t boost::beast::file_posix::pos(error_code & ec) const
```

AST · строки 226–241

```
228 Если (fd_ == -1)
230   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
231   Возвращает 0
233 Объявляет — auto const result = ::lseek(fd_, 0, SEEK_CUR);
234 Если (result == (off_t)-1)
236   Вызывает ec.assign(errno, system_category())
237   Возвращает 0
239 Записывает в ec значение {}
240 Возвращает result
```

<a id="sym-1622336"></a>

## boost::beast::file_posix::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 245 · function

```
void boost::beast::file_posix::seek(std::uint64_t offset,error_code & ec)
```

AST · строки 245–259

```
247 Если (fd_ == -1)
249   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
250   Завершает вызов без значения
252 Объявляет — auto const result = ::lseek(fd_, offset, SEEK_SET);
253 Если (result == static_cast<off_t>(-1))
255   Вызывает ec.assign(errno, system_category())
256   Завершает вызов без значения
258 Записывает в ec значение {}
```

<a id="sym-1622337"></a>

## boost::beast::file_posix::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 263 · function

```
std::size_t boost::beast::file_posix::read(void * buffer,std::size_t n,error_code & ec) const
```

AST · строки 263–298

```
265 Если (fd_ == -1)
267   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
268   Возвращает 0
270 Объявляет — std::size_t nread = 0;
271 Цикл с условием — while(n > 0)
274   Объявляет — constexpr auto ssmax = static_cast<std::size_t>((std::numeric_limits< decltype(::read(fd_, buffer, n))>::max)());
277   Объявляет — auto const amount = (std::min)( n, ssmax);
279   Объявляет — auto const result = ::read(fd_, buffer, amount);
280   Если (result == -1)
282     Объявляет — auto const ev = errno;
283     Если (ev == EINTR)
284       Переходит к следующей итерации — continue;
285     Вызывает ec.assign(ev, system_category())
286     Возвращает nread
288   Если (result == 0)
291     Возвращает nread
293   Обновляет n операцией -= с result
294   Обновляет nread операцией += с result
295   Записывает в buffer значение static_cast<char*>(buffer) + result
297 Возвращает nread
```

<a id="sym-1622338"></a>

## boost::beast::file_posix::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_posix.ipp, строка 302 · function

```
std::size_t boost::beast::file_posix::write(void const * buffer,std::size_t n,error_code & ec)
```

AST · строки 302–332

```
304 Если (fd_ == -1)
306   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
307   Возвращает 0
309 Объявляет — std::size_t nwritten = 0;
310 Цикл с условием — while(n > 0)
313   Объявляет — constexpr auto ssmax = static_cast<std::size_t>((std::numeric_limits< decltype(::write(fd_, buffer, n))>::max)());
316   Объявляет — auto const amount = (std::min)( n, ssmax);
318   Объявляет — auto const result = ::write(fd_, buffer, amount);
319   Если (result == -1)
321     Объявляет — auto const ev = errno;
322     Если (ev == EINTR)
323       Переходит к следующей итерации — continue;
324     Вызывает ec.assign(ev, system_category())
325     Возвращает nwritten
327   Обновляет n операцией -= с result
328   Обновляет nwritten операцией += с result
329   Записывает в buffer значение static_cast<char const*>(buffer) + result
331 Возвращает nwritten
```

<a id="sym-1622339"></a>

## boost::beast::file_stdio::~file_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 23 · function

```
boost::beast::file_stdio::~file_stdio()
```

AST · строки 23–27

```
25 Если (f_)
26   Вызывает fclose(f_)
```

<a id="sym-1622340"></a>

## boost::beast::file_stdio::file_stdio

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 30 · function

```
boost::beast::file_stdio::file_stdio(file_stdio && other)
```

AST · строки 30–33

```
31 Инициализирует — : f_(boost::exchange(other.f_, nullptr))
32 Пустое тело функции.
```

<a id="sym-1622341"></a>

## boost::beast::file_stdio::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 37 · function

```
file_stdio & boost::beast::file_stdio::operator =(file_stdio && other)
```

AST · строки 37–46

```
39 Если (&other == this)
40   Возвращает *this
41 Если (f_)
42   Вызывает fclose(f_)
43 Записывает в f_ значение other.f_
44 Записывает в other.f_ значение nullptr
45 Возвращает *this
```

<a id="sym-1622342"></a>

## boost::beast::file_stdio::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 50 · function

```
void boost::beast::file_stdio::native_handle(std::FILE * f)
```

AST · строки 50–55

```
52 Если (f_)
53   Вызывает fclose(f_)
54 Записывает в f_ значение f
```

<a id="sym-1622343"></a>

## boost::beast::file_stdio::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 59 · function

```
void boost::beast::file_stdio::close(error_code & ec)
```

AST · строки 59–72

```
61 Если (f_)
63   Объявляет — int failed = fclose(f_);
64   Записывает в f_ значение nullptr
65   Если (failed)
67     Вызывает ec.assign(errno, generic_category())
68     Завершает вызов без значения
71 Записывает в ec значение {}
```

<a id="sym-1622344"></a>

## boost::beast::file_stdio::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 76 · function

```
void boost::beast::file_stdio::open(char const * path,file_mode mode,error_code & ec)
```

AST · строки 76–209

```
78 Если (f_)
80   Вызывает fclose(f_)
81   Записывает в f_ значение nullptr
83 Записывает в ec значение {}
84 Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
85   Объявляет — boost::winapi::WCHAR_ const* s;
86   Объявляет — detail::win32_unicode_path unicode_path(path, ec);
87   Если (ec)
88     Завершает вызов без значения
89   Ветка препроцессора — #else
90     Объявляет — char const* s;
92 Выбор ветви — switch(mode)
94   Ветка default
95   Ветка file_mode::read
96   Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
97     Записывает в s значение L"rb"
98     Ветка препроцессора — #else
99       Записывает в s значение "rb"
101   Выходит из ближайшего цикла или switch — break;
103   Ветка file_mode::scan
104   Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
105     Записывает в s значение L"rbS"
106     Ветка препроцессора — #else
107       Записывает в s значение "rb"
109   Выходит из ближайшего цикла или switch — break;
111   Ветка file_mode::write
112   Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
113     Записывает в s значение L"wb+"
114     Ветка препроцессора — #else
115       Записывает в s значение "wb+"
117   Выходит из ближайшего цикла или switch — break;
119   Ветка file_mode::write_new
121     Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
122       Ветка препроцессора — # if (defined(BOOST_MSVC) && BOOST_MSVC >= 1910) || (defined(_MSVC_STL_VERSION) && _MSVC_STL_VERSION >= 141)
123         Записывает в s значение L"wbx"
124         Ветка препроцессора — # else
125           Объявляет — std::FILE* f0;
126           Объявляет — auto const ev = ::_wfopen_s(&f0, unicode_path.c_str(), L"rb");
127           Если (! ev)
129             Вызывает std::fclose(f0)
130             Записывает в ec значение make_error_code(errc::file_exists)
131             Завершает вызов без значения
133           Иначе
133             Если (ev != errc::no_such_file_or_directory)
136               Вызывает ec.assign(ev, generic_category())
137               Завершает вызов без значения
139           Записывает в s значение L"wb"
141       Ветка препроцессора — #else
142         Записывает в s значение "wbx"
144     Выходит из ближайшего цикла или switch — break;
147   Ветка file_mode::write_existing
148   Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
149     Записывает в s значение L"rb+"
150     Ветка препроцессора — #else
151       Записывает в s значение "rb+"
153   Выходит из ближайшего цикла или switch — break;
155   Ветка file_mode::append
156   Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
157     Записывает в s значение L"ab"
158     Ветка препроцессора — #else
159       Записывает в s значение "ab"
161   Выходит из ближайшего цикла или switch — break;
163   Ветка file_mode::append_existing
165     Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
166       Объявляет — std::FILE* f0;
167       Объявляет — auto const ev = ::_wfopen_s(&f0, unicode_path.c_str(), L"rb+");
169       Если (ev)
171         Вызывает ec.assign(ev, generic_category())
172         Завершает вызов без значения
174       Ветка препроцессора — #else
175         Объявляет — auto const f0 = std::fopen(path, "rb+");
177         Если (! f0)
179           Вызывает ec.assign(errno, generic_category())
180           Завершает вызов без значения
183     Вызывает std::fclose(f0)
184     Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
185       Записывает в s значение L"ab"
186       Ветка препроцессора — #else
187         Записывает в s значение "ab"
189     Выходит из ближайшего цикла или switch — break;
193 Ветка препроцессора — #if defined(BOOST_MSVC) || defined(_MSVC_STL_VERSION)
194   Объявляет — auto const ev = ::_wfopen_s(&f_, unicode_path.c_str(), s);
195   Если (ev)
197     Записывает в f_ значение nullptr
198     Вызывает ec.assign(ev, generic_category())
199     Завершает вызов без значения
201   Ветка препроцессора — #else
202     Записывает в f_ значение std::fopen(path, s)
203     Если (! f_)
205       Вызывает ec.assign(errno, generic_category())
206       Завершает вызов без значения
```

<a id="sym-1622345"></a>

## boost::beast::file_stdio::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 213 · function

```
std::uint64_t boost::beast::file_stdio::size(error_code & ec) const
```

AST · строки 213–245

```
215 Если (! f_)
217   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
218   Возвращает 0
220 Объявляет — long pos = std::ftell(f_);
221 Если (pos == -1L)
223   Вызывает ec.assign(errno, generic_category())
224   Возвращает 0
226 Объявляет — int result = std::fseek(f_, 0, SEEK_END);
227 Если (result != 0)
229   Вызывает ec.assign(errno, generic_category())
230   Возвращает 0
232 Объявляет — long size = std::ftell(f_);
233 Если (size == -1L)
235   Вызывает ec.assign(errno, generic_category())
236   Вызывает std::fseek(f_, pos, SEEK_SET)
237   Возвращает 0
239 Записывает в result значение std::fseek(f_, pos, SEEK_SET)
240 Если (result != 0)
241   Вызывает ec.assign(errno, generic_category())
242 Иначе
243   Записывает в ec значение {}
244 Возвращает size
```

<a id="sym-1622346"></a>

## boost::beast::file_stdio::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 249 · function

```
std::uint64_t boost::beast::file_stdio::pos(error_code & ec) const
```

AST · строки 249–264

```
251 Если (! f_)
253   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
254   Возвращает 0
256 Объявляет — long pos = std::ftell(f_);
257 Если (pos == -1L)
259   Вызывает ec.assign(errno, generic_category())
260   Возвращает 0
262 Записывает в ec значение {}
263 Возвращает pos
```

<a id="sym-1622347"></a>

## boost::beast::file_stdio::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 268 · function

```
void boost::beast::file_stdio::seek(std::uint64_t offset,error_code & ec)
```

AST · строки 268–286

```
270 Если (! f_)
272   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
273   Завершает вызов без значения
275 Если (offset > static_cast<std::uint64_t>((std::numeric_limits<long>::max)()))
277   Записывает в ec значение make_error_code(errc::invalid_seek)
278   Завершает вызов без значения
280 Объявляет — int result = std::fseek(f_, static_cast<long>(offset), SEEK_SET);
282 Если (result != 0)
283   Вызывает ec.assign(errno, generic_category())
284 Иначе
285   Записывает в ec значение {}
```

<a id="sym-1622348"></a>

## boost::beast::file_stdio::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 290 · function

```
std::size_t boost::beast::file_stdio::read(void * buffer,std::size_t n,error_code & ec) const
```

AST · строки 290–304

```
292 Если (! f_)
294   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
295   Возвращает 0
297 Объявляет — auto nread = std::fread(buffer, 1, n, f_);
298 Если (std::ferror(f_))
300   Вызывает ec.assign(errno, generic_category())
301   Возвращает 0
303 Возвращает nread
```

<a id="sym-1622349"></a>

## boost::beast::file_stdio::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_stdio.ipp, строка 308 · function

```
std::size_t boost::beast::file_stdio::write(void const * buffer,std::size_t n,error_code & ec)
```

AST · строки 308–322

```
310 Если (! f_)
312   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
313   Возвращает 0
315 Объявляет — auto nwritten = std::fwrite(buffer, 1, n, f_);
316 Если (std::ferror(f_))
318   Вызывает ec.assign(errno, generic_category())
319   Возвращает 0
321 Возвращает nwritten
```

<a id="sym-1622350"></a>

## boost::beast::detail::set_file_pointer_ex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 34 · function

```
BOOST_BEAST_DECL boost::winapi::BOOL_ boost::beast::detail::set_file_pointer_ex(boost::winapi::HANDLE_ hFile,boost::winapi::LARGE_INTEGER_ lpDistanceToMove,boost::winapi::PLARGE_INTEGER_ lpNewFilePointer,boost::winapi::DWORD_ dwMoveMethod)
```

AST · строки 34–54

```
40 Объявляет — auto dwHighPart = lpDistanceToMove.u.HighPart;
41 Объявляет — auto dwLowPart = boost::winapi::SetFilePointer( hFile, lpDistanceToMove.u.LowPart, &dwHighPart, dwMoveMethod);
46 Если (dwLowPart == boost::winapi::INVALID_SET_FILE_POINTER_)
47   Возвращает 0
48 Если (lpNewFilePointer)
50   Записывает в lpNewFilePointer->u.LowPart значение dwLowPart
51   Записывает в lpNewFilePointer->u.HighPart значение dwHighPart
53 Возвращает 1
```

<a id="sym-1622351"></a>

## boost::beast::file_win32::~file_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 59 · function

```
boost::beast::file_win32::~file_win32()
```

AST · строки 59–63

```
61 Если (h_ != boost::winapi::INVALID_HANDLE_VALUE_)
62   Вызывает boost::winapi::CloseHandle(h_)
```

<a id="sym-1622352"></a>

## boost::beast::file_win32::file_win32

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 66 · function

```
boost::beast::file_win32::file_win32(file_win32 && other)
```

AST · строки 66–70

```
67 Инициализирует — : h_(boost::exchange(other.h_, boost::winapi::INVALID_HANDLE_VALUE_))
69 Пустое тело функции.
```

<a id="sym-1622353"></a>

## boost::beast::file_win32::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 74 · function

```
file_win32 & boost::beast::file_win32::operator =(file_win32 && other)
```

AST · строки 74–83

```
76 Если (&other == this)
77   Возвращает *this
78 Если (h_)
79   Вызывает boost::winapi::CloseHandle(h_)
80 Записывает в h_ значение other.h_
81 Записывает в other.h_ значение boost::winapi::INVALID_HANDLE_VALUE_
82 Возвращает *this
```

<a id="sym-1622354"></a>

## boost::beast::file_win32::native_handle

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 87 · function

```
void boost::beast::file_win32::native_handle(native_handle_type h)
```

AST · строки 87–92

```
89 Если (h_ != boost::winapi::INVALID_HANDLE_VALUE_)
90   Вызывает boost::winapi::CloseHandle(h_)
91 Записывает в h_ значение h
```

<a id="sym-1622355"></a>

## boost::beast::file_win32::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 96 · function

```
void boost::beast::file_win32::close(error_code & ec)
```

AST · строки 96–111

```
98 Если (h_ != boost::winapi::INVALID_HANDLE_VALUE_)
100   Если (! boost::winapi::CloseHandle(h_))
101     Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
103   Иначе
104     Записывает в ec значение {}
105   Записывает в h_ значение boost::winapi::INVALID_HANDLE_VALUE_
107 Иначе
109   Записывает в ec значение {}
```

<a id="sym-1622356"></a>

## boost::beast::file_win32::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 115 · function

```
void boost::beast::file_win32::open(char const * path,file_mode mode,error_code & ec)
```

AST · строки 115–223

```
117 Если (h_ != boost::winapi::INVALID_HANDLE_VALUE_)
119   Вызывает boost::winapi::CloseHandle(h_)
120   Записывает в h_ значение boost::winapi::INVALID_HANDLE_VALUE_
122 Объявляет — boost::winapi::DWORD_ share_mode = 0;
123 Объявляет — boost::winapi::DWORD_ desired_access = 0;
124 Объявляет — boost::winapi::DWORD_ creation_disposition = 0;
125 Объявляет — boost::winapi::DWORD_ flags_and_attributes = 0;
136 Выбор ветви — switch(mode)
138   Ветка default
139   Ветка file_mode::read
140     Записывает в desired_access значение boost::winapi::GENERIC_READ_
141     Записывает в share_mode значение boost::winapi::FILE_SHARE_READ_
142     Записывает в creation_disposition значение boost::winapi::OPEN_EXISTING_
143     Записывает в flags_and_attributes значение 0x10000000
144     Выходит из ближайшего цикла или switch — break;
146   Ветка file_mode::scan
147     Записывает в desired_access значение boost::winapi::GENERIC_READ_
148     Записывает в share_mode значение boost::winapi::FILE_SHARE_READ_
149     Записывает в creation_disposition значение boost::winapi::OPEN_EXISTING_
150     Записывает в flags_and_attributes значение 0x08000000
151     Выходит из ближайшего цикла или switch — break;
153   Ветка file_mode::write
154     Записывает в desired_access значение boost::winapi::GENERIC_READ_ | boost::winapi::GENERIC_WRITE_
156     Записывает в creation_disposition значение boost::winapi::CREATE_ALWAYS_
157     Записывает в flags_and_attributes значение 0x10000000
158     Выходит из ближайшего цикла или switch — break;
160   Ветка file_mode::write_new
161     Записывает в desired_access значение boost::winapi::GENERIC_READ_ | boost::winapi::GENERIC_WRITE_
163     Записывает в creation_disposition значение boost::winapi::CREATE_NEW_
164     Записывает в flags_and_attributes значение 0x10000000
165     Выходит из ближайшего цикла или switch — break;
167   Ветка file_mode::write_existing
168     Записывает в desired_access значение boost::winapi::GENERIC_READ_ | boost::winapi::GENERIC_WRITE_
170     Записывает в creation_disposition значение boost::winapi::OPEN_EXISTING_
171     Записывает в flags_and_attributes значение 0x10000000
172     Выходит из ближайшего цикла или switch — break;
174   Ветка file_mode::append
175     Записывает в desired_access значение boost::winapi::GENERIC_READ_ | boost::winapi::GENERIC_WRITE_
178     Записывает в creation_disposition значение boost::winapi::OPEN_ALWAYS_
179     Записывает в flags_and_attributes значение 0x08000000
180     Выходит из ближайшего цикла или switch — break;
182   Ветка file_mode::append_existing
183     Записывает в desired_access значение boost::winapi::GENERIC_READ_ | boost::winapi::GENERIC_WRITE_
185     Записывает в creation_disposition значение boost::winapi::OPEN_EXISTING_
186     Записывает в flags_and_attributes значение 0x08000000
187     Выходит из ближайшего цикла или switch — break;
190 Объявляет — detail::win32_unicode_path unicode_path(path, ec);
191 Если (ec)
192   Завершает вызов без значения
193 Записывает в h_ значение ::CreateFileW( unicode_path.c_str(), desired_access, share_mode, NULL, creation_disposition, flags_and_attributes, NULL)
201 Если (h_ == boost::winapi::INVALID_HANDLE_VALUE_)
203   Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
205   Завершает вызов без значения
207 Если (mode == file_mode::append || mode == file_mode::append_existing)
210   Объявляет — boost::winapi::LARGE_INTEGER_ in;
211   Записывает в in.QuadPart значение 0
212   Если (!detail::set_file_pointer_ex(h_, in, 0, boost::winapi::FILE_END_))
215     Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
217     Вызывает boost::winapi::CloseHandle(h_)
218     Записывает в h_ значение boost::winapi::INVALID_HANDLE_VALUE_
219     Завершает вызов без значения
222 Записывает в ec значение {}
```

<a id="sym-1622357"></a>

## boost::beast::file_win32::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 227 · function

```
std::uint64_t boost::beast::file_win32::size(error_code & ec) const
```

AST · строки 227–243

```
229 Если (h_ == boost::winapi::INVALID_HANDLE_VALUE_)
231   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
232   Возвращает 0
234 Объявляет — boost::winapi::LARGE_INTEGER_ fileSize;
235 Если (! boost::winapi::GetFileSizeEx(h_, &fileSize))
237   Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
239   Возвращает 0
241 Записывает в ec значение {}
242 Возвращает fileSize.QuadPart
```

<a id="sym-1622358"></a>

## boost::beast::file_win32::pos

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 247 · function

```
std::uint64_t boost::beast::file_win32::pos(error_code & ec)
```

AST · строки 247–266

```
249 Если (h_ == boost::winapi::INVALID_HANDLE_VALUE_)
251   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
252   Возвращает 0
254 Объявляет — boost::winapi::LARGE_INTEGER_ in;
255 Объявляет — boost::winapi::LARGE_INTEGER_ out;
256 Записывает в in.QuadPart значение 0
257 Если (! detail::set_file_pointer_ex(h_, in, &out, boost::winapi::FILE_CURRENT_))
260   Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
262   Возвращает 0
264 Записывает в ec значение {}
265 Возвращает out.QuadPart
```

<a id="sym-1622359"></a>

## boost::beast::file_win32::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 270 · function

```
void boost::beast::file_win32::seek(std::uint64_t offset,error_code & ec)
```

AST · строки 270–287

```
272 Если (h_ == boost::winapi::INVALID_HANDLE_VALUE_)
274   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
275   Завершает вызов без значения
277 Объявляет — boost::winapi::LARGE_INTEGER_ in;
278 Записывает в in.QuadPart значение offset
279 Если (! detail::set_file_pointer_ex(h_, in, 0, boost::winapi::FILE_BEGIN_))
282   Вызывает ec.assign(boost::winapi::GetLastError(), system_category())
284   Завершает вызов без значения
286 Записывает в ec значение {}
```

<a id="sym-1622360"></a>

## boost::beast::file_win32::read

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 291 · function

```
std::size_t boost::beast::file_win32::read(void * buffer,std::size_t n,error_code & ec)
```

AST · строки 291–327

```
293 Если (h_ == boost::winapi::INVALID_HANDLE_VALUE_)
295   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
296   Возвращает 0
298 Объявляет — std::size_t nread = 0;
299 Цикл с условием — while(n > 0)
301   Объявляет — boost::winapi::DWORD_ amount;
302   Если (n > (std::numeric_limits< boost::winapi::DWORD_>::max)())
304     Записывает в amount значение (std::numeric_limits< boost::winapi::DWORD_>::max)()
306   Иначе
307     Записывает в amount значение static_cast< boost::winapi::DWORD_>(n)
309   Объявляет — boost::winapi::DWORD_ bytesRead;
310   Если (! ::ReadFile(h_, buffer, amount, &bytesRead, 0))
312     Объявляет — auto const dwError = boost::winapi::GetLastError();
313     Если (dwError != boost::winapi::ERROR_HANDLE_EOF_)
314       Вызывает ec.assign(dwError, system_category())
315     Иначе
316       Записывает в ec значение {}
317     Возвращает nread
319   Если (bytesRead == 0)
320     Возвращает nread
321   Обновляет n операцией -= с bytesRead
322   Обновляет nread операцией += с bytesRead
323   Записывает в buffer значение static_cast<char*>(buffer) + bytesRead
325 Записывает в ec значение {}
326 Возвращает nread
```

<a id="sym-1622361"></a>

## boost::beast::file_win32::write

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/file_win32.ipp, строка 331 · function

```
std::size_t boost::beast::file_win32::write(void const * buffer,std::size_t n,error_code & ec)
```

AST · строки 331–367

```
333 Если (h_ == boost::winapi::INVALID_HANDLE_VALUE_)
335   Записывает в ec значение make_error_code(errc::bad_file_descriptor)
336   Возвращает 0
338 Объявляет — std::size_t nwritten = 0;
339 Цикл с условием — while(n > 0)
341   Объявляет — boost::winapi::DWORD_ amount;
342   Если (n > (std::numeric_limits< boost::winapi::DWORD_>::max)())
344     Записывает в amount значение (std::numeric_limits< boost::winapi::DWORD_>::max)()
346   Иначе
347     Записывает в amount значение static_cast< boost::winapi::DWORD_>(n)
349   Объявляет — boost::winapi::DWORD_ bytesWritten;
350   Если (! ::WriteFile(h_, buffer, amount, &bytesWritten, 0))
352     Объявляет — auto const dwError = boost::winapi::GetLastError();
353     Если (dwError != boost::winapi::ERROR_HANDLE_EOF_)
354       Вызывает ec.assign(dwError, system_category())
355     Иначе
356       Записывает в ec значение {}
357     Возвращает nwritten
359   Если (bytesWritten == 0)
360     Возвращает nwritten
361   Обновляет n операцией -= с bytesWritten
362   Обновляет nwritten операцией += с bytesWritten
363   Записывает в buffer значение static_cast<char const*>(buffer) + bytesWritten
365 Записывает в ec значение {}
366 Возвращает nwritten
```

<a id="sym-1622362"></a>

## boost::beast::basic_flat_buffer::~basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 31 · function

```
boost::beast::basic_flat_buffer::~basic_flat_buffer()
```

AST · строки 31–37

```
33 Если (! begin_)
34   Завершает вызов без значения
35 Вызывает alloc_traits::deallocate( this->get(), begin_, capacity())
```

<a id="sym-1622363"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 41 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer()
```

AST · строки 41–50

```
42 Инициализирует — : begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(alloc_traits::max_size( this->get()))
49 Пустое тело функции.
```

<a id="sym-1622364"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 54 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(std::size_t limit)
```

AST · строки 54–63

```
56 Инициализирует — : begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(limit)
62 Пустое тело функции.
```

<a id="sym-1622365"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 67 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(Allocator const & alloc)
```

AST · строки 67–78

```
68 Инициализирует — : boost::empty_value<base_alloc_type>( boost::empty_init_t{}, alloc) , begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(alloc_traits::max_size( this->get()))
77 Пустое тело функции.
```

<a id="sym-1622366"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 82 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(std::size_t limit,Allocator const & alloc)
```

AST · строки 82–94

```
85 Инициализирует — : boost::empty_value<base_alloc_type>( boost::empty_init_t{}, alloc) , begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(limit)
93 Пустое тело функции.
```

<a id="sym-1622367"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 98 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer && other)
```

AST · строки 98–108

```
99 Инициализирует — : boost::empty_value<base_alloc_type>( boost::empty_init_t{}, std::move(other.get())) , begin_(boost::exchange(other.begin_, nullptr)) , in_(boost::exchange(other.in_, nullptr)) , out_(boost::exchange(other.out_, nullptr)) , last_(boost::exchange(other.last_, nullptr)) , end_(boost::exchange(other.end_, nullptr)) , max_(other.max_)
107 Пустое тело функции.
```

<a id="sym-1622368"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 112 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer && other,Allocator const & alloc)
```

AST · строки 112–144

```
115 Инициализирует — : boost::empty_value<base_alloc_type>( boost::empty_init_t{}, alloc)
118 Если (this->get() != other.get())
120   Записывает в begin_ значение nullptr
121   Записывает в in_ значение nullptr
122   Записывает в out_ значение nullptr
123   Записывает в last_ значение nullptr
124   Записывает в end_ значение nullptr
125   Записывает в max_ значение other.max_
126   Вызывает copy_from(other)
127   Завершает вызов без значения
130 Записывает в begin_ значение other.begin_
131 Записывает в in_ значение other.in_
132 Записывает в out_ значение other.out_
133 Записывает в last_ значение other.out_
134 Записывает в end_ значение other.end_
135 Записывает в max_ значение other.max_
136 Вызывает BOOST_ASSERT( alloc_traits::max_size(this->get()) == alloc_traits::max_size(other.get()))
139 Записывает в other.begin_ значение nullptr
140 Записывает в other.in_ значение nullptr
141 Записывает в other.out_ значение nullptr
142 Записывает в other.last_ значение nullptr
143 Записывает в other.end_ значение nullptr
```

<a id="sym-1622369"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 148 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer const & other)
```

AST · строки 148–160

```
149 Инициализирует — : boost::empty_value<base_alloc_type>(boost::empty_init_t{}, alloc_traits::select_on_container_copy_construction( other.get())) , begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(other.max_)
159 Вызывает copy_from(other)
```

<a id="sym-1622370"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 164 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer const & other,Allocator const & alloc)
```

AST · строки 164–177

```
167 Инициализирует — : boost::empty_value<base_alloc_type>( boost::empty_init_t{}, alloc) , begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(other.max_)
176 Вызывает copy_from(other)
```

<a id="sym-1622371"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 182 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer<OtherAlloc> const & other)
```

AST · строки 182–193

```
185 Инициализирует — : begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(other.max_)
192 Вызывает copy_from(other)
```

<a id="sym-1622372"></a>

## boost::beast::basic_flat_buffer::basic_flat_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 198 · function

```
boost::beast::basic_flat_buffer::basic_flat_buffer(basic_flat_buffer<OtherAlloc> const & other,Allocator const & alloc)
```

AST · строки 198–211

```
201 Инициализирует — : boost::empty_value<base_alloc_type>( boost::empty_init_t{}, alloc) , begin_(nullptr) , in_(nullptr) , out_(nullptr) , last_(nullptr) , end_(nullptr) , max_(other.max_)
210 Вызывает copy_from(other)
```

<a id="sym-1622373"></a>

## boost::beast::basic_flat_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 216 · function

```
auto boost::beast::basic_flat_buffer::operator =(basic_flat_buffer && other)
```

AST · строки 216–223

```
219 Если (this == &other)
220   Возвращает *this
221 Вызывает move_assign(other, pocma{})
222 Возвращает *this
```

<a id="sym-1622374"></a>

## boost::beast::basic_flat_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 228 · function

```
basic_flat_buffer & boost::beast::basic_flat_buffer::operator =(basic_flat_buffer const & other)
```

AST · строки 228–235

```
231 Если (this == &other)
232   Возвращает *this
233 Вызывает copy_assign(other, pocca{})
234 Возвращает *this
```

<a id="sym-1622375"></a>

## boost::beast::basic_flat_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 241 · function

```
basic_flat_buffer & boost::beast::basic_flat_buffer::operator =(basic_flat_buffer<OtherAlloc> const & other)
```

AST · строки 241–247

```
245 Вызывает copy_from(other)
246 Возвращает *this
```

<a id="sym-1622376"></a>

## boost::beast::basic_flat_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 252 · function

```
void boost::beast::basic_flat_buffer::reserve(std::size_t n)
```

AST · строки 252–258

```
254 Если (max_ < n)
255   Записывает в max_ значение n
256 Если (n > capacity())
257   Вызывает prepare(n - size())
```

<a id="sym-1622377"></a>

## boost::beast::basic_flat_buffer::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 263 · function

```
void boost::beast::basic_flat_buffer::shrink_to_fit()
```

AST с фрагментами · строки 263–302

```
265 Объявляет — auto const len = size();
267 Если (len == capacity())
268   Завершает вызов без значения
270 Объявляет — char* p;
271 Если (len > 0)
273   Вызывает BOOST_ASSERT(begin_)
274   Вызывает BOOST_ASSERT(in_)
275   Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
276     Защищённый блок — try
278       Операция — #endif
279       Записывает в p значение alloc(len)
280       Ветка препроцессора — #ifndef BOOST_NO_EXCEPTIONS
282       Обработчик исключения — catch(std::exception const&)
286         Завершает вызов без значения
289   Вызывает std::memcpy(p, in_, len)
291 Иначе
293   Записывает в p значение nullptr
295 Вызывает alloc_traits::deallocate( this->get(), begin_, this->capacity())
297 Записывает в begin_ значение p
298 Записывает в in_ значение begin_
299 Записывает в out_ значение begin_ + len
300 Записывает в last_ значение out_
301 Записывает в end_ значение out_
```

<a id="sym-1622378"></a>

## boost::beast::basic_flat_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 307 · function

```
void boost::beast::basic_flat_buffer::clear()
```

AST · строки 307–312

```
309 Записывает в in_ значение begin_
310 Записывает в out_ значение begin_
311 Записывает в last_ значение begin_
```

<a id="sym-1622379"></a>

## boost::beast::basic_flat_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 319 · function

```
mutable_buffers_type boost::beast::basic_flat_buffer::prepare(std::size_t n)
```

AST · строки 319–366

```
322 Объявляет — auto const len = size();
323 Если (len > max_ || n > (max_ - len))
324   Вызывает BOOST_THROW_EXCEPTION(std::length_error{ "basic_flat_buffer too long"})
326 Если (n <= dist(out_, end_))
329   Записывает в last_ значение out_ + n
330   Возвращает {out_, n}
332 Если (n <= capacity() - len)
336   Если (len > 0)
338     Вызывает BOOST_ASSERT(begin_)
339     Вызывает BOOST_ASSERT(in_)
340     Вызывает std::memmove(begin_, in_, len)
342   Записывает в in_ значение begin_
343   Записывает в out_ значение in_ + len
344   Записывает в last_ значение out_ + n
345   Возвращает {out_, n}
348 Объявляет — auto const new_size = (std::min<std::size_t>)( max_, (std::max<std::size_t>)(2 * len, len + n));
351 Объявляет — auto const p = alloc(new_size);
352 Если (begin_)
354   Вызывает BOOST_ASSERT(p)
355   Вызывает BOOST_ASSERT(in_)
356   Вызывает std::memcpy(p, in_, len)
357   Вызывает alloc_traits::deallocate( this->get(), begin_, capacity())
360 Записывает в begin_ значение p
361 Записывает в in_ значение begin_
362 Записывает в out_ значение in_ + len
363 Записывает в last_ значение out_ + n
364 Записывает в end_ значение begin_ + new_size
365 Возвращает {out_, n}
```

<a id="sym-1622380"></a>

## boost::beast::basic_flat_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 371 · function

```
void boost::beast::basic_flat_buffer::consume(std::size_t n)
```

AST · строки 371–380

```
373 Если (n >= dist(in_, out_))
375   Записывает в in_ значение begin_
376   Записывает в out_ значение begin_
377   Завершает вызов без значения
379 Обновляет in_ операцией += с n
```

<a id="sym-1622381"></a>

## boost::beast::basic_flat_buffer::copy_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 388 · function

```
void boost::beast::basic_flat_buffer::copy_from(basic_flat_buffer<OtherAlloc> const & other)
```

AST · строки 388–421

```
391 Объявляет — std::size_t const n = other.size();
392 Если (n == 0 || n > capacity())
394   Если (begin_ != nullptr)
396     Вызывает alloc_traits::deallocate( this->get(), begin_, this->capacity())
399     Записывает в begin_ значение nullptr
400     Записывает в in_ значение nullptr
401     Записывает в out_ значение nullptr
402     Записывает в last_ значение nullptr
403     Записывает в end_ значение nullptr
405   Если (n == 0)
406     Завершает вызов без значения
407   Записывает в begin_ значение alloc(n)
408   Записывает в in_ значение begin_
409   Записывает в out_ значение begin_ + n
410   Записывает в last_ значение begin_ + n
411   Записывает в end_ значение begin_ + n
413 Записывает в in_ значение begin_
414 Записывает в out_ значение begin_ + n
415 Записывает в last_ значение begin_ + n
416 Если (begin_)
418   Вызывает BOOST_ASSERT(other.begin_)
419   Вызывает std::memcpy(begin_, other.in_, n)
```

<a id="sym-1622382"></a>

## boost::beast::basic_flat_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 426 · function

```
void boost::beast::basic_flat_buffer::move_assign(basic_flat_buffer & other,std::true_type)
```

AST · строки 426–442

```
428 Вызывает clear()
429 Вызывает shrink_to_fit()
430 Записывает в this->get() значение std::move(other.get())
431 Записывает в begin_ значение other.begin_
432 Записывает в in_ значение other.in_
433 Записывает в out_ значение other.out_
434 Записывает в last_ значение out_
435 Записывает в end_ значение other.end_
436 Записывает в max_ значение other.max_
437 Записывает в other.begin_ значение nullptr
438 Записывает в other.in_ значение nullptr
439 Записывает в other.out_ значение nullptr
440 Записывает в other.last_ значение nullptr
441 Записывает в other.end_ значение nullptr
```

<a id="sym-1622383"></a>

## boost::beast::basic_flat_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 447 · function

```
void boost::beast::basic_flat_buffer::move_assign(basic_flat_buffer & other,std::false_type)
```

AST · строки 447–457

```
449 Если (this->get() != other.get())
451   Вызывает copy_from(other)
453 Иначе
455   Вызывает move_assign(other, std::true_type{})
```

<a id="sym-1622384"></a>

## boost::beast::basic_flat_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 462 · function

```
void boost::beast::basic_flat_buffer::copy_assign(basic_flat_buffer const & other,std::true_type)
```

AST · строки 462–467

```
464 Записывает в max_ значение other.max_
465 Записывает в this->get() значение other.get()
466 Вызывает copy_from(other)
```

<a id="sym-1622385"></a>

## boost::beast::basic_flat_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 472 · function

```
void boost::beast::basic_flat_buffer::copy_assign(basic_flat_buffer const & other,std::false_type)
```

AST · строки 472–478

```
474 Вызывает clear()
475 Вызывает shrink_to_fit()
476 Записывает в max_ значение other.max_
477 Вызывает copy_from(other)
```

<a id="sym-1622386"></a>

## boost::beast::basic_flat_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 483 · function

```
void boost::beast::basic_flat_buffer::swap(basic_flat_buffer & other)
```

AST с фрагментами · строки 483–487

```
485 Вложенное определение — swap(other, typename
486 Фрагмент с неоднозначным синтаксисом — )
486 Операция — ;
```

<a id="sym-1622387"></a>

## boost::beast::basic_flat_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 492 · function

```
void boost::beast::basic_flat_buffer::swap(basic_flat_buffer & other,std::true_type)
```

AST · строки 492–503

```
494 Объявляет — using std::swap;
495 Вызывает swap(this->get(), other.get())
496 Вызывает swap(max_, other.max_)
497 Вызывает swap(begin_, other.begin_)
498 Вызывает swap(in_, other.in_)
499 Вызывает swap(out_, other.out_)
500 Записывает в last_ значение this->out_
501 Записывает в other.last_ значение other.out_
502 Вызывает swap(end_, other.end_)
```

<a id="sym-1622388"></a>

## boost::beast::basic_flat_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 508 · function

```
void boost::beast::basic_flat_buffer::swap(basic_flat_buffer & other,std::false_type)
```

AST · строки 508–519

```
510 Вызывает BOOST_ASSERT(this->get() == other.get())
511 Объявляет — using std::swap;
512 Вызывает swap(max_, other.max_)
513 Вызывает swap(begin_, other.begin_)
514 Вызывает swap(in_, other.in_)
515 Вызывает swap(out_, other.out_)
516 Записывает в last_ значение this->out_
517 Записывает в other.last_ значение other.out_
518 Вызывает swap(end_, other.end_)
```

<a id="sym-1622389"></a>

## boost::beast::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 523 · function

```
void boost::beast::swap(basic_flat_buffer<Allocator> & lhs,basic_flat_buffer<Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 523–528

```
527 Вызывает lhs.swap(rhs)
```

<a id="sym-1622390"></a>

## boost::beast::basic_flat_buffer::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_buffer.hpp, строка 533 · function

```
char * boost::beast::basic_flat_buffer::alloc(std::size_t n)
```

AST · строки 533–539

```
535 Если (n > alloc_traits::max_size(this->get()))
536   Вызывает BOOST_THROW_EXCEPTION(std::length_error( "A basic_flat_buffer exceeded the allocator's maximum size"))
538 Возвращает alloc_traits::allocate(this->get(), n)
```

<a id="sym-1622391"></a>

## boost::beast::flat_static_buffer::flat_static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_static_buffer.hpp, строка 18 · function

```
boost::beast::flat_static_buffer::flat_static_buffer(flat_static_buffer const & other)
```

AST · строки 18–24

```
20 Инициализирует — : flat_static_buffer_base(buf_, N)
22 Вызывает this->commit(net::buffer_copy( this->prepare(other.size()), other.data()))
```

<a id="sym-1622392"></a>

## boost::beast::flat_static_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_static_buffer.hpp, строка 29 · function

```
flat_static_buffer<N> & boost::beast::flat_static_buffer::operator =(flat_static_buffer const & other)
```

AST · строки 29–38

```
32 Если (this == &other)
33   Возвращает *this
34 Вызывает this->consume(this->size())
35 Вызывает this->commit(net::buffer_copy( this->prepare(other.size()), other.data()))
37 Возвращает *this
```

<a id="sym-1622393"></a>

## boost::beast::flat_static_buffer_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_static_buffer.ipp, строка 33 · function

```
void boost::beast::flat_static_buffer_base::clear()
```

AST · строки 33–38

```
35 Записывает в in_ значение begin_
36 Записывает в out_ значение begin_
37 Записывает в last_ значение begin_
```

<a id="sym-1622394"></a>

## boost::beast::flat_static_buffer_base::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_static_buffer.ipp, строка 42 · function

```
mutable_buffers_type boost::beast::flat_static_buffer_base::prepare(std::size_t n)
```

AST · строки 42–60

```
45 Если (n <= dist(out_, end_))
47   Записывает в last_ значение out_ + n
48   Возвращает {out_, n}
50 Объявляет — auto const len = size();
51 Если (n > capacity() - len)
52   Вызывает BOOST_THROW_EXCEPTION(std::length_error{ "buffer overflow"})
54 Если (len > 0)
55   Вызывает std::memmove(begin_, in_, len)
56 Записывает в in_ значение begin_
57 Записывает в out_ значение in_ + len
58 Записывает в last_ значение out_ + n
59 Возвращает {out_, n}
```

<a id="sym-1622395"></a>

## boost::beast::flat_static_buffer_base::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_static_buffer.ipp, строка 64 · function

```
void boost::beast::flat_static_buffer_base::consume(std::size_t n)
```

AST · строки 64–73

```
66 Если (n >= size())
68   Записывает в in_ значение begin_
69   Записывает в out_ значение in_
70   Завершает вызов без значения
72 Обновляет in_ операцией += с n
```

<a id="sym-1622396"></a>

## boost::beast::flat_static_buffer_base::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_static_buffer.ipp, строка 77 · function

```
void boost::beast::flat_static_buffer_base::reset(void * p,std::size_t n)
```

AST · строки 77–84

```
79 Записывает в begin_ значение static_cast<char*>(p)
80 Записывает в in_ значение begin_
81 Записывает в out_ значение begin_
82 Записывает в last_ значение begin_
83 Записывает в end_ значение begin_ + n
```

<a id="sym-1622397"></a>

## boost::beast::flat_stream::ops::write_op::write_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 37 · function

```
boost::beast::flat_stream::ops::write_op::write_op(Handler_ && h,flat_stream<NextLayer> & s,ConstBufferSequence const & b)
```

AST · строки 37–75

```
41 Инициализирует — : async_base<Handler, beast::executor_type<flat_stream>>( std::forward<Handler_>(h), s.get_executor())
46 Объявляет — auto const result = flatten(b, max_size);
48 Если (result.flatten)
50   Вызывает s.buffer_.clear()
51   Вызывает s.buffer_.commit(net::buffer_copy( s.buffer_.prepare(result.size), b, result.size))
55   Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "flat_stream::async_write_some"))
59   Вызывает s.stream_.async_write_some( s.buffer_.data(), std::move(*this))
62 Иначе
64   Вызывает s.buffer_.clear()
65   Вызывает s.buffer_.shrink_to_fit()
67   Вызывает BOOST_ASIO_HANDLER_LOCATION(( __FILE__, __LINE__, "flat_stream::async_write_some"))
71   Вызывает s.stream_.async_write_some( beast::buffers_prefix( result.size, b), std::move(*this))
```

<a id="sym-1622398"></a>

## boost::beast::flat_stream::ops::write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 78 · function

```
void boost::beast::flat_stream::ops::write_op::operator ()(boost::system::error_code ec,std::size_t bytes_transferred)
```

Передаёт управление this->complete_now с аргументами ec, bytes_transferred. Сам вызов записан как отдельная инструкция.

AST · строки 78–83

```
82 Вызывает this->complete_now(ec, bytes_transferred)
```

<a id="sym-1622399"></a>

## boost::beast::flat_stream::ops::run_write_op::get_executor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 93 · function

```
executor_type boost::beast::flat_stream::ops::run_write_op::get_executor() const
```

Возвращает результат self->get_executor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает self->get_executor()
```

<a id="sym-1622400"></a>

## boost::beast::flat_stream::ops::run_write_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 100 · function

```
void boost::beast::flat_stream::ops::run_write_op::operator ()(WriteHandler && h,Buffers const & b)
```

AST · строки 100–116

```
108 Операция — static_assert( beast::detail::is_invocable<WriteHandler, void(error_code, std::size_t)>::value, "WriteHandler type requirements not met");
113 Вызывает write_op< typename std::decay<WriteHandler>::type>( std::forward<WriteHandler>(h), *self, b)
```

<a id="sym-1622401"></a>

## boost::beast::flat_stream::flat_stream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 126 · function

```
boost::beast::flat_stream::flat_stream(Args &&...args)
```

AST · строки 126–129

```
127 Инициализирует — : stream_(std::forward<Args>(args)...)
128 Пустое тело функции.
```

<a id="sym-1622402"></a>

## boost::beast::flat_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 135 · function

```
std::size_t boost::beast::flat_stream::read_some(MutableBufferSequence const & buffers)
```

AST · строки 135–147

```
137 Операция — static_assert(boost::beast::is_sync_read_stream<next_layer_type>::value, "SyncReadStream type requirements not met");
139 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
142 Объявляет — error_code ec;
143 Объявляет — auto n = read_some(buffers, ec);
144 Если (ec)
145   Вызывает BOOST_THROW_EXCEPTION(boost::system::system_error{ec})
146 Возвращает n
```

<a id="sym-1622403"></a>

## boost::beast::flat_stream::read_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 153 · function

```
std::size_t boost::beast::flat_stream::read_some(MutableBufferSequence const & buffers,error_code & ec)
```

AST · строки 153–161

```
155 Операция — static_assert(boost::beast::is_sync_read_stream<next_layer_type>::value, "SyncReadStream type requirements not met");
157 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence>::value, "MutableBufferSequence type requirements not met");
160 Возвращает stream_.read_some(buffers, ec)
```

<a id="sym-1622404"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 167 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT2(ReadHandler)
```

Границы Ctags · строки 167–180

```
173 Операция — static_assert(boost::beast::is_async_read_stream<next_layer_type>::value, "AsyncReadStream type requirements not met");
175 Операция — static_assert(net::is_mutable_buffer_sequence< MutableBufferSequence >::value, "MutableBufferSequence type requirements not met");
178 Возвращает stream_.async_read_some( buffers, std::forward<ReadHandler>(handler))
```

<a id="sym-1622405"></a>

## boost::beast::flat_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 186 · function

```
std::size_t boost::beast::flat_stream::write_some(ConstBufferSequence const & buffers)
```

AST · строки 186–198

```
188 Операция — static_assert(boost::beast::is_sync_write_stream<next_layer_type>::value, "SyncWriteStream type requirements not met");
190 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
193 Объявляет — error_code ec;
194 Объявляет — auto n = write_some(buffers, ec);
195 Если (ec)
196   Вызывает BOOST_THROW_EXCEPTION(boost::system::system_error{ec})
197 Возвращает n
```

<a id="sym-1622406"></a>

## boost::beast::flat_stream::stack_write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 204 · function

```
std::size_t boost::beast::flat_stream::stack_write_some(std::size_t size,ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 204–213

```
209 Объявляет — static_buffer<max_stack> b;
210 Вызывает b.commit(net::buffer_copy( b.prepare(size), buffers))
212 Возвращает stream_.write_some(b.data(), ec)
```

<a id="sym-1622407"></a>

## boost::beast::flat_stream::write_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 219 · function

```
std::size_t boost::beast::flat_stream::write_some(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 219–242

```
221 Операция — static_assert(boost::beast::is_sync_write_stream<next_layer_type>::value, "SyncWriteStream type requirements not met");
223 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
226 Объявляет — auto const result = flatten(buffers, max_size);
227 Если (result.flatten)
229   Если (result.size <= max_stack)
230     Возвращает stack_write_some(result.size, buffers, ec)
232   Вызывает buffer_.clear()
233   Вызывает buffer_.commit(net::buffer_copy( buffer_.prepare(result.size), buffers))
236   Возвращает stream_.write_some(buffer_.data(), ec)
238 Вызывает buffer_.clear()
239 Вызывает buffer_.shrink_to_fit()
240 Возвращает stream_.write_some( boost::beast::buffers_prefix(result.size, buffers), ec)
```

<a id="sym-1622408"></a>

## boost::beast::BOOST_BEAST_ASYNC_RESULT2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 248 · function

```
boost::beast::BOOST_BEAST_ASYNC_RESULT2(WriteHandler)
```

Текст тела в диапазоне Ctags · строки 248–265

```
254 Строка реализации — static_assert(boost::beast::is_async_write_stream<next_layer_type>::value,
255 Строка реализации — "AsyncWriteStream type requirements not met");
256 Строка реализации — static_assert(net::is_const_buffer_sequence<
257 Строка реализации — ConstBufferSequence>::value,
258 Строка реализации — "ConstBufferSequence type requirements not met");
259 Возвращает — return net::async_initiate<
260 Строка реализации — WriteHandler,
261 Строка реализации — void(error_code, std::size_t)>(
262 Строка реализации — typename ops::run_write_op{this},
263 Строка реализации — handler,
264 Строка реализации — buffers);
```

<a id="sym-1622409"></a>

## boost::beast::teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 269 · function

```
void boost::beast::teardown(boost::beast::role_type role,flat_stream<NextLayer> & s,error_code & ec)
```

AST · строки 269–276

```
274 Объявляет — using boost::beast::websocket::teardown;
275 Вызывает teardown(role, s.next_layer(), ec)
```

<a id="sym-1622410"></a>

## boost::beast::async_teardown

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/flat_stream.hpp, строка 280 · function

```
void boost::beast::async_teardown(boost::beast::role_type role,flat_stream<NextLayer> & s,TeardownHandler && handler)
```

AST · строки 280–287

```
285 Объявляет — using boost::beast::websocket::async_teardown;
286 Вызывает async_teardown(role, s.next_layer(), std::move(handler))
```

<a id="sym-1622411"></a>

## boost::beast::basic_multi_buffer::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 112 · function

```
boost::beast::basic_multi_buffer::subrange::subrange(basic_multi_buffer const & b,size_type pos,size_type n)
```

AST · строки 112–251

```
116 Инициализирует — : b_(&b)
118 Объявляет — auto const set_empty = [&] { begin_ = b_->list_.end(); end_ = b_->list_.end(); begin_pos_ = 0; last_pos_ = 0; };
131 Записывает в pos значение pos + b_->in_pos_
134 Объявляет — auto it = b_->list_.begin();
137 Если (it == b_->list_.end())
139   Вызывает set_empty()
140   Завершает вызов без значения
144 Если (n == 0)
146   Вызывает set_empty()
147   Завершает вызов без значения
152 Объявляет — auto const last = std::prev(b_->list_.end());
154 Объявляет — auto const last_end = [&] { if(b_->out_end_ == 0) return last->size(); return b_->out_end_; }();
163 Если (it == last)
165   Если (pos >= last_end)
167     Вызывает set_empty()
168     Завершает вызов без значения
171   Записывает в begin_ значение it
172   Записывает в begin_pos_ значение pos
173   Записывает в end_ значение std::next(it)
174   Если (n > last_end - pos)
175     Записывает в last_pos_ значение last_end
176   Иначе
177     Записывает в last_pos_ значение pos + n
178   Завершает вызов без значения
181 Цикл — for(;;)
184   Если (pos < it->size())
186     Записывает в begin_ значение it
187     Записывает в begin_pos_ значение pos
190     Объявляет — auto const avail = it->size() - pos;
192     Если (n <= avail)
194       Записывает в end_ значение ++it
195       Записывает в last_pos_ значение pos + n
196       Завершает вызов без значения
199     Обновляет n операцией -= с avail
200     Операция — ++it
201     Выходит из ближайшего цикла или switch — break;
204   Обновляет pos операцией -= с it->size()
205   Операция — ++it
208   Если (it == last)
211     Если (pos >= last_end)
213       Вызывает set_empty()
214       Завершает вызов без значения
218     Записывает в begin_ значение it
219     Записывает в begin_pos_ значение pos
220     Записывает в end_ значение std::next(it)
221     Если (n < last_end - pos)
222       Записывает в last_pos_ значение pos + n
223     Иначе
224       Записывает в last_pos_ значение last_end
225     Завершает вызов без значения
230 Цикл — for(;;)
232   Если (it == last)
234     Записывает в end_ значение ++it
235     Если (n >= last_end)
236       Записывает в last_pos_ значение last_end
237     Иначе
238       Записывает в last_pos_ значение n
239     Завершает вызов без значения
241   Если (n <= it->size())
243     Записывает в end_ значение ++it
244     Записывает в last_pos_ значение n
245     Завершает вызов без значения
248   Обновляет n операцией -= с it->size()
249   Операция — ++it
```

<a id="sym-1622412"></a>

## boost::beast::basic_multi_buffer::subrange::subrange::__anon01d53cdb0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 119 · function

```
boost::beast::basic_multi_buffer::subrange::subrange::__anon01d53cdb0102
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [&]
120 Записывает в begin_ значение b_->list_.end()
121 Записывает в end_ значение b_->list_.end()
122 Записывает в begin_pos_ значение 0
123 Записывает в last_pos_ значение 0
```

<a id="sym-1622413"></a>

## boost::beast::basic_multi_buffer::subrange::subrange::__anon01d53cdb0202

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 156 · function

```
boost::beast::basic_multi_buffer::subrange::subrange::__anon01d53cdb0202
```

Лямбда AST · строки 156–160

```
155 Захват лямбды — [&]
157 Если (b_->out_end_ == 0)
158   Возвращает last->size()
159 Возвращает b_->out_end_
```

<a id="sym-1622414"></a>

## boost::beast::basic_multi_buffer::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 262 · prototype

```
boost::beast::basic_multi_buffer::subrange::subrange()
```

Явное объявление · строки 262–262

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622415"></a>

## boost::beast::basic_multi_buffer::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 264 · function

```
boost::beast::basic_multi_buffer::subrange::subrange(subrange const & other)
```

AST · строки 264–271

```
265 Инициализирует — : b_(other.b_) , begin_(other.begin_) , end_(other.end_) , begin_pos_(other.begin_pos_) , last_pos_(other.last_pos_)
270 Пустое тело функции.
```

<a id="sym-1622416"></a>

## boost::beast::basic_multi_buffer::subrange::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 273 · function

```
subrange & boost::beast::basic_multi_buffer::subrange::operator =(subrange const & other)
```

Границы Ctags · строки 273–281

```
275 Записывает в b_ значение other.b_
276 Записывает в begin_ значение other.begin_
277 Записывает в end_ значение other.end_
278 Записывает в begin_pos_ значение other.begin_pos_
279 Записывает в last_pos_ значение other.last_pos_
280 Возвращает *this
```

<a id="sym-1622417"></a>

## boost::beast::basic_multi_buffer::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 283 · prototype

```
boost::beast::basic_multi_buffer::subrange::subrange(subrange const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622415)

<a id="sym-1622418"></a>

## boost::beast::basic_multi_buffer::subrange::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 284 · prototype

```
subrange & boost::beast::basic_multi_buffer::subrange::operator =(subrange const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622416)

<a id="sym-1622419"></a>

## boost::beast::basic_multi_buffer::subrange::subrange

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 290 · function

```
boost::beast::basic_multi_buffer::subrange::subrange(subrange<true> const & other)
```

AST · строки 290–298

```
292 Инициализирует — : b_(other.b_) , begin_(other.begin_) , end_(other.end_) , begin_pos_(other.begin_pos_) , last_pos_(other.last_pos_)
297 Пустое тело функции.
```

<a id="sym-1622420"></a>

## boost::beast::basic_multi_buffer::subrange::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 303 · function

```
subrange & boost::beast::basic_multi_buffer::subrange::operator =(subrange<true> const & other)
```

Границы Ctags · строки 303–312

```
306 Записывает в b_ значение other.b_
307 Записывает в begin_ значение other.begin_
308 Записывает в end_ значение other.end_
309 Записывает в begin_pos_ значение other.begin_pos_
310 Записывает в last_pos_ значение other.last_pos_
311 Возвращает *this
```

<a id="sym-1622421"></a>

## boost::beast::basic_multi_buffer::subrange::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 314 · prototype

```
const_iterator boost::beast::basic_multi_buffer::subrange::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622422"></a>

## boost::beast::basic_multi_buffer::subrange::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 315 · prototype

```
const_iterator boost::beast::basic_multi_buffer::subrange::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622423"></a>

## boost::beast::basic_multi_buffer::subrange::buffer_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 318 · function

```
std::size_t boost::beast::basic_multi_buffer::subrange::buffer_bytes() const
```

Возвращает результат b_->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 318–321

```
320 Возвращает b_->size()
```

<a id="sym-1622424"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 342 · function

```
boost::beast::basic_multi_buffer::subrange::const_iterator::const_iterator(subrange const & sr,typename list_type::const_iterator const & it)
```

AST · строки 342–348

```
345 Инициализирует — : sr_(&sr) , it_(it)
347 Пустое тело функции.
```

<a id="sym-1622425"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 359 · prototype

```
boost::beast::basic_multi_buffer::subrange::const_iterator::const_iterator()
```

Явное объявление · строки 359–359

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622426"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 360 · prototype

```
boost::beast::basic_multi_buffer::subrange::const_iterator::const_iterator(const_iterator const & other)
```

Явное объявление · строки 360–360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622427"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 362 · prototype

```
const_iterator & boost::beast::basic_multi_buffer::subrange::const_iterator::operator =(const_iterator const & other)
```

Явное объявление · строки 362–362

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622428"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 366 · function

```
bool boost::beast::basic_multi_buffer::subrange::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 366–370

```
369 Возвращает sr_ == other.sr_ && it_ == other.it_
```

<a id="sym-1622429"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 373 · function

```
bool boost::beast::basic_multi_buffer::subrange::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 373–377

```
376 Возвращает !(*this == other)
```

<a id="sym-1622430"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 380 · function

```
reference boost::beast::basic_multi_buffer::subrange::const_iterator::operator *() const
```

AST · строки 380–393

```
382 Объявляет — value_type result;
383 Вызывает BOOST_ASSERT(sr_->last_pos_ != 0)
384 Если (it_ == std::prev(sr_->end_))
385   Записывает в result значение { it_->data(), sr_->last_pos_ }
387 Иначе
388   Записывает в result значение { it_->data(), it_->size() }
390 Если (it_ == sr_->begin_)
391   Обновляет result операцией += с sr_->begin_pos_
392 Возвращает result
```

<a id="sym-1622431"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator ->

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 396 · prototype

```
pointer boost::beast::basic_multi_buffer::subrange::const_iterator::operator ->() const
```

Явное объявление · строки 396–396

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622432"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 399 · function

```
const_iterator & boost::beast::basic_multi_buffer::subrange::const_iterator::operator ++()
```

AST · строки 399–403

```
401 Операция — ++it_
402 Возвращает *this
```

<a id="sym-1622433"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 406 · function

```
const_iterator boost::beast::basic_multi_buffer::subrange::const_iterator::operator ++(int)
```

AST · строки 406–411

```
408 Объявляет — auto temp = *this;
409 Операция — ++(*this)
410 Возвращает temp
```

<a id="sym-1622434"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 414 · function

```
const_iterator & boost::beast::basic_multi_buffer::subrange::const_iterator::operator --()
```

AST · строки 414–418

```
416 Операция — --it_
417 Возвращает *this
```

<a id="sym-1622435"></a>

## boost::beast::basic_multi_buffer::subrange::const_iterator::operator --

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 421 · function

```
const_iterator boost::beast::basic_multi_buffer::subrange::const_iterator::operator --(int)
```

AST · строки 421–426

```
423 Объявляет — auto temp = *this;
424 Операция — --(*this)
425 Возвращает temp
```

<a id="sym-1622436"></a>

## boost::beast::basic_multi_buffer::subrange::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 436 · function

```
auto boost::beast::basic_multi_buffer::subrange::begin() const
```

Возвращает результат const_iterator с аргументами  *this, begin_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–441

```
439 Возвращает const_iterator( *this, begin_)
```

<a id="sym-1622437"></a>

## boost::beast::basic_multi_buffer::subrange::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 448 · function

```
auto boost::beast::basic_multi_buffer::subrange::end() const
```

Возвращает результат const_iterator с аргументами  *this, end_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–453

```
451 Возвращает const_iterator( *this, end_)
```

<a id="sym-1622438"></a>

## boost::beast::basic_multi_buffer::~basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 459 · function

```
boost::beast::basic_multi_buffer::~basic_multi_buffer()
```

Передаёт управление destroy с аргументами list_. Сам вызов записан как отдельная инструкция.

AST · строки 459–462

```
461 Вызывает destroy(list_)
```

<a id="sym-1622439"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 466 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer()
```

AST · строки 466–470

```
467 Инициализирует — : max_(alloc_traits::max_size(this->get())) , out_(list_.end())
469 Пустое тело функции.
```

<a id="sym-1622440"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 474 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(std::size_t limit)
```

AST · строки 474–479

```
476 Инициализирует — : max_(limit) , out_(list_.end())
478 Пустое тело функции.
```

<a id="sym-1622441"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 483 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(Allocator const & alloc)
```

AST · строки 483–490

```
485 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), alloc) , max_(alloc_traits::max_size(this->get())) , out_(list_.end())
489 Пустое тело функции.
```

<a id="sym-1622442"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 494 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(std::size_t limit,Allocator const & alloc)
```

AST · строки 494–502

```
497 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), alloc) , max_(limit) , out_(list_.end())
501 Пустое тело функции.
```

<a id="sym-1622443"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 506 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer && other)
```

AST · строки 506–521

```
508 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), std::move(other.get())) , max_(other.max_) , in_size_(boost::exchange(other.in_size_, 0)) , in_pos_(boost::exchange(other.in_pos_, 0)) , out_pos_(boost::exchange(other.out_pos_, 0)) , out_end_(boost::exchange(other.out_end_, 0))
516 Объявляет — auto const at_end = other.out_ == other.list_.end();
518 Записывает в list_ значение std::move(other.list_)
519 Записывает в out_ значение at_end ? list_.end() : other.out_
520 Записывает в other.out_ значение other.list_.end()
```

<a id="sym-1622444"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 525 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer && other,Allocator const & alloc)
```

AST · строки 525–552

```
528 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), alloc) , max_(other.max_)
532 Если (this->get() != other.get())
534   Записывает в out_ значение list_.end()
535   Вызывает copy_from(other)
536   Завершает вызов без значения
539 Объявляет — auto const at_end = other.out_ == other.list_.end();
541 Записывает в list_ значение std::move(other.list_)
542 Записывает в out_ значение at_end ? list_.end() : other.out_
543 Записывает в in_size_ значение other.in_size_
544 Записывает в in_pos_ значение other.in_pos_
545 Записывает в out_pos_ значение other.out_pos_
546 Записывает в out_end_ значение other.out_end_
547 Записывает в other.in_size_ значение 0
548 Записывает в other.out_ значение other.list_.end()
549 Записывает в other.in_pos_ значение 0
550 Записывает в other.out_pos_ значение 0
551 Записывает в other.out_end_ значение 0
```

<a id="sym-1622445"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 556 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer const & other)
```

AST · строки 556–566

```
558 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), alloc_traits:: select_on_container_copy_construction( other.get())) , max_(other.max_) , out_(list_.end())
565 Вызывает copy_from(other)
```

<a id="sym-1622446"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 570 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer const & other,Allocator const & alloc)
```

AST · строки 570–579

```
573 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), alloc) , max_(other.max_) , out_(list_.end())
578 Вызывает copy_from(other)
```

<a id="sym-1622447"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 584 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer<OtherAlloc> const & other)
```

AST · строки 584–589

```
586 Инициализирует — : out_(list_.end())
588 Вызывает copy_from(other)
```

<a id="sym-1622448"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 594 · function

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer<OtherAlloc> const & other,allocator_type const & alloc)
```

AST · строки 594–603

```
597 Инициализирует — : boost::empty_value<Allocator>( boost::empty_init_t(), alloc) , max_(other.max_) , out_(list_.end())
602 Вызывает copy_from(other)
```

<a id="sym-1622449"></a>

## boost::beast::basic_multi_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 608 · function

```
basic_multi_buffer & boost::beast::basic_multi_buffer::operator =(basic_multi_buffer && other)
```

AST · строки 608–617

```
611 Если (this == &other)
612   Возвращает *this
613 Вызывает clear()
614 Записывает в max_ значение other.max_
615 Вызывает move_assign(other, pocma{})
616 Возвращает *this
```

<a id="sym-1622450"></a>

## boost::beast::basic_multi_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 622 · function

```
basic_multi_buffer & boost::beast::basic_multi_buffer::operator =(basic_multi_buffer const & other)
```

AST · строки 622–629

```
625 Если (this == &other)
626   Возвращает *this
627 Вызывает copy_assign(other, pocca{})
628 Возвращает *this
```

<a id="sym-1622451"></a>

## boost::beast::basic_multi_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 635 · function

```
basic_multi_buffer & boost::beast::basic_multi_buffer::operator =(basic_multi_buffer<OtherAlloc> const & other)
```

AST · строки 635–641

```
639 Вызывает copy_from(other)
640 Возвращает *this
```

<a id="sym-1622452"></a>

## boost::beast::basic_multi_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 648 · function

```
std::size_t boost::beast::basic_multi_buffer::capacity() const
```

AST · строки 648–657

```
650 Объявляет — auto pos = out_;
651 Если (pos == list_.end())
652   Возвращает in_size_
653 Объявляет — auto n = pos->size() - out_pos_;
654 Цикл с условием — while(++pos != list_.end())
655   Обновляет n операцией += с pos->size()
656 Возвращает in_size_ + n
```

<a id="sym-1622453"></a>

## boost::beast::basic_multi_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 662 · function

```
auto boost::beast::basic_multi_buffer::data() const
```

Возвращает результат const_buffers_type с аргументами  *this, 0, in_size_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 662–667

```
665 Возвращает const_buffers_type( *this, 0, in_size_)
```

<a id="sym-1622454"></a>

## boost::beast::basic_multi_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 672 · function

```
auto boost::beast::basic_multi_buffer::data()
```

Возвращает результат mutable_buffers_type с аргументами  *this, 0, in_size_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–677

```
675 Возвращает mutable_buffers_type( *this, 0, in_size_)
```

<a id="sym-1622455"></a>

## boost::beast::basic_multi_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 682 · function

```
void boost::beast::basic_multi_buffer::reserve(std::size_t n)
```

AST · строки 682–708

```
686 Если (n > alloc_traits::max_size(this->get()))
687   Вызывает BOOST_THROW_EXCEPTION(std::length_error( "A basic_multi_buffer exceeded the allocator's maximum size"))
689 Объявляет — std::size_t total = in_size_;
690 Если (n <= total)
691   Завершает вызов без значения
692 Если (out_ != list_.end())
694   Обновляет total операцией += с out_->size() - out_pos_
695   Если (n <= total)
696     Завершает вызов без значения
697   Цикл — for(auto it = out_;;)
699     Если (++it == list_.end())
700       Выходит из ближайшего цикла или switch — break;
701     Обновляет total операцией += с it->size()
702     Если (n <= total)
703       Завершает вызов без значения
706 Вызывает BOOST_ASSERT(n > total)
707 Операция — (void)prepare(n - size())
```

<a id="sym-1622456"></a>

## boost::beast::basic_multi_buffer::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 713 · function

```
void boost::beast::basic_multi_buffer::shrink_to_fit()
```

AST · строки 713–835

```
716 Если (list_.empty())
717   Завершает вызов без значения
720 Если (in_size_ == 0)
722   Вызывает destroy(list_)
723   Вызывает list_.clear()
724   Записывает в out_ значение list_.end()
725   Записывает в in_size_ значение 0
726   Записывает в in_pos_ значение 0
727   Записывает в out_pos_ значение 0
728   Записывает в out_end_ значение 0
729   Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
730     Вызывает debug_check()
732   Завершает вызов без значения
736 Если (out_ != list_.end())
738   Если (out_ != list_.iterator_to(list_.back()))
741     Объявляет — list_type extra;
742     Вызывает extra.splice( extra.end(), list_, std::next(out_), list_.end())
747     Вызывает destroy(extra)
748     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
749       Вызывает debug_check()
754   Вызывает BOOST_ASSERT(out_ == list_.iterator_to(list_.back()))
756   Если (out_pos_ == 0)
758     Вызывает BOOST_ASSERT(out_ != list_.begin())
759     Объявляет — auto& e = *out_;
760     Вызывает list_.erase(out_)
761     Записывает в out_ значение list_.end()
762     Вызывает destroy(e)
763     Записывает в out_end_ значение 0
764     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
765       Вызывает debug_check()
770 Объявляет — auto const replace = [&](iter pos, element& e) { auto it = list_.insert(pos, e); auto& e0 = *pos; list_.erase(pos); destroy(e0); return it; };
782 Если (out_ != list_.begin() && out_ != list_.end())
784   Вызывает BOOST_ASSERT(out_ == list_.iterator_to(list_.back()))
786   Вызывает BOOST_ASSERT(out_pos_ != 0)
787   Объявляет — auto& e = alloc(out_pos_);
788   Вызывает std::memcpy( e.data(), out_->data(), out_pos_)
792   Вызывает replace(out_, e)
793   Записывает в out_ значение list_.end()
794   Записывает в out_pos_ значение 0
795   Записывает в out_end_ значение 0
796   Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
797     Вызывает debug_check()
802 Если (in_pos_ != 0)
804   Если (out_ != list_.begin())
806     Объявляет — auto const n = list_.front().size() - in_pos_;
808     Объявляет — auto& e = alloc(n);
809     Вызывает std::memcpy( e.data(), list_.front().data() + in_pos_, n)
813     Вызывает replace(list_.begin(), e)
814     Записывает в in_pos_ значение 0
816   Иначе
818     Вызывает BOOST_ASSERT(out_ == list_.iterator_to(list_.back()))
820     Вызывает BOOST_ASSERT(out_pos_ > in_pos_)
821     Объявляет — auto const n = out_pos_ - in_pos_;
822     Объявляет — auto& e = alloc(n);
823     Вызывает std::memcpy( e.data(), list_.front().data() + in_pos_, n)
827     Вызывает replace(list_.begin(), e)
828     Записывает в in_pos_ значение 0
829     Записывает в out_ значение list_.end()
831   Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
832     Вызывает debug_check()
```

<a id="sym-1622457"></a>

## boost::beast::basic_multi_buffer::shrink_to_fit::__anon01d53cdb0302

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 772 · function

```
boost::beast::basic_multi_buffer::shrink_to_fit::__anon01d53cdb0302(iter pos, element& e)
```

Лямбда AST · строки 772–779

```
771 Захват лямбды — [&]
773 Объявляет — auto it = list_.insert(pos, e);
775 Объявляет — auto& e0 = *pos;
776 Вызывает list_.erase(pos)
777 Вызывает destroy(e0)
778 Возвращает it
```

<a id="sym-1622458"></a>

## boost::beast::basic_multi_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 840 · function

```
void boost::beast::basic_multi_buffer::clear()
```

AST · строки 840–847

```
842 Записывает в out_ значение list_.begin()
843 Записывает в in_size_ значение 0
844 Записывает в in_pos_ значение 0
845 Записывает в out_pos_ значение 0
846 Записывает в out_end_ значение 0
```

<a id="sym-1622459"></a>

## boost::beast::basic_multi_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 852 · function

```
mutable_buffers_type boost::beast::basic_multi_buffer::prepare(size_type n)
```

AST · строки 852–943

```
855 Объявляет — auto const n0 = n;
856 Если (in_size_ > max_ || n > (max_ - in_size_))
857   Вызывает BOOST_THROW_EXCEPTION(std::length_error{ "basic_multi_buffer too long"})
859 Объявляет — list_type reuse;
860 Объявляет — std::size_t total = in_size_;
862 Если (out_ != list_.end())
864   Обновляет total операцией += с out_->size() - out_pos_
865   Если (out_ != list_.iterator_to(list_.back()))
867     Записывает в out_end_ значение out_->size()
868     Вызывает reuse.splice(reuse.end(), list_, std::next(out_), list_.end())
870     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
871       Вызывает debug_check()
874   Объявляет — auto const avail = out_->size() - out_pos_;
875   Если (n > avail)
877     Записывает в out_end_ значение out_->size()
878     Обновляет n операцией -= с avail
880   Иначе
882     Записывает в out_end_ значение out_pos_ + n
883     Записывает в n значение 0
885   Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
886     Вызывает debug_check()
890 Цикл с условием — while(n > 0 && ! reuse.empty())
892   Объявляет — auto& e = reuse.front();
893   Вызывает reuse.erase(reuse.iterator_to(e))
894   Вызывает list_.push_back(e)
895   Обновляет total операцией += с e.size()
896   Если (n > e.size())
898     Записывает в out_end_ значение e.size()
899     Обновляет n операцией -= с e.size()
901   Иначе
903     Записывает в out_end_ значение n
904     Записывает в n значение 0
906   Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
907     Вызывает debug_check()
910 Вызывает BOOST_ASSERT(total <= max_)
911 Если (! reuse.empty() || n > 0)
913   Вызывает destroy(reuse)
914   Если (n > 0)
916     Объявляет — std::size_t const growth_factor = 2;
917     Объявляет — std::size_t altn = in_size_ * growth_factor;
919     Если (in_size_ > altn)
920       Записывает в altn значение (std::numeric_limits<std::size_t>::max)()
921     Иначе
922       Записывает в altn значение (std::max<std::size_t>)(512, altn)
923     Объявляет — auto const size = (std::min<std::size_t>)( max_ - total, (std::max<std::size_t>)(n, altn));
927     Объявляет — auto& e = alloc(size);
928     Вызывает list_.push_back(e)
929     Если (out_ == list_.end())
930       Записывает в out_ значение list_.iterator_to(e)
931     Записывает в out_end_ значение n
932     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
933       Вызывает debug_check()
937 Объявляет — auto const result = mutable_buffers_type( *this, in_size_, n0);
940 Вызывает BOOST_ASSERT( net::buffer_size(result) == n0)
942 Возвращает result
```

<a id="sym-1622460"></a>

## boost::beast::basic_multi_buffer::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 948 · function

```
void boost::beast::basic_multi_buffer::commit(size_type n)
```

AST · строки 948–990

```
950 Если (list_.empty())
951   Завершает вызов без значения
952 Если (out_ == list_.end())
953   Завершает вызов без значения
954 Объявляет — auto const back = list_.iterator_to(list_.back());
956 Цикл с условием — while(out_ != back)
958   Объявляет — auto const avail = out_->size() - out_pos_;
960   Если (n < avail)
962     Обновляет out_pos_ операцией += с n
963     Обновляет in_size_ операцией += с n
964     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
965       Вызывает debug_check()
967     Завершает вызов без значения
969   Операция — ++out_
970   Обновляет n операцией -= с avail
971   Записывает в out_pos_ значение 0
972   Обновляет in_size_ операцией += с avail
973   Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
974     Вызывает debug_check()
978 Записывает в n значение (std::min)(n, out_end_ - out_pos_)
979 Обновляет out_pos_ операцией += с n
980 Обновляет in_size_ операцией += с n
981 Если (out_pos_ == out_->size())
983   Операция — ++out_
984   Записывает в out_pos_ значение 0
985   Записывает в out_end_ значение 0
987 Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
988   Вызывает debug_check()
```

<a id="sym-1622461"></a>

## boost::beast::basic_multi_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 995 · function

```
void boost::beast::basic_multi_buffer::consume(size_type n)
```

AST · строки 995–1055

```
997 Если (list_.empty())
998   Завершает вызов без значения
999 Цикл — for(;;)
1001   Если (list_.begin() != out_)
1003     Объявляет — auto const avail = list_.front().size() - in_pos_;
1005     Если (n < avail)
1007       Обновляет in_size_ операцией -= с n
1008       Обновляет in_pos_ операцией += с n
1009       Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
1010         Вызывает debug_check()
1012       Выходит из ближайшего цикла или switch — break;
1014     Обновляет n операцией -= с avail
1015     Обновляет in_size_ операцией -= с avail
1016     Записывает в in_pos_ значение 0
1017     Объявляет — auto& e = list_.front();
1018     Вызывает list_.erase(list_.iterator_to(e))
1019     Вызывает destroy(e)
1020     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
1021       Вызывает debug_check()
1024   Иначе
1026     Объявляет — auto const avail = out_pos_ - in_pos_;
1027     Если (n < avail)
1029       Обновляет in_size_ операцией -= с n
1030       Обновляет in_pos_ операцией += с n
1032     Иначе
1034       Записывает в in_size_ значение 0
1035       Если (out_ != list_.iterator_to(list_.back()) || out_pos_ != out_end_)
1038         Записывает в in_pos_ значение out_pos_
1040       Иначе
1044         Записывает в in_pos_ значение 0
1045         Записывает в out_pos_ значение 0
1046         Записывает в out_end_ значение 0
1049     Ветка препроцессора — #if BOOST_BEAST_MULTI_BUFFER_DEBUG_CHECK
1050       Вызывает debug_check()
1052     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1622462"></a>

## boost::beast::basic_multi_buffer::copy_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1061 · function

```
void boost::beast::basic_multi_buffer::copy_from(basic_multi_buffer<OtherAlloc> const & other)
```

AST · строки 1061–1069

```
1063 Вызывает clear()
1064 Записывает в max_ значение other.max_
1065 Если (other.size() == 0)
1066   Завершает вызов без значения
1067 Вызывает commit(net::buffer_copy( prepare(other.size()), other.data()))
```

<a id="sym-1622463"></a>

## boost::beast::basic_multi_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1074 · function

```
void boost::beast::basic_multi_buffer::move_assign(basic_multi_buffer & other,std::true_type)
```

AST · строки 1074–1093

```
1076 Записывает в this->get() значение std::move(other.get())
1077 Объявляет — auto const at_end = other.out_ == other.list_.end();
1079 Записывает в list_ значение std::move(other.list_)
1080 Записывает в out_ значение at_end ? list_.end() : other.out_
1082 Записывает в in_size_ значение other.in_size_
1083 Записывает в in_pos_ значение other.in_pos_
1084 Записывает в out_pos_ значение other.out_pos_
1085 Записывает в out_end_ значение other.out_end_
1086 Записывает в max_ значение other.max_
1088 Записывает в other.in_size_ значение 0
1089 Записывает в other.out_ значение other.list_.end()
1090 Записывает в other.in_pos_ значение 0
1091 Записывает в other.out_pos_ значение 0
1092 Записывает в other.out_end_ значение 0
```

<a id="sym-1622464"></a>

## boost::beast::basic_multi_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1098 · function

```
void boost::beast::basic_multi_buffer::move_assign(basic_multi_buffer & other,std::false_type)
```

AST · строки 1098–1108

```
1100 Если (this->get() != other.get())
1102   Вызывает copy_from(other)
1104 Иначе
1106   Вызывает move_assign(other, std::true_type{})
```

<a id="sym-1622465"></a>

## boost::beast::basic_multi_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1113 · function

```
void boost::beast::basic_multi_buffer::copy_assign(basic_multi_buffer const & other,std::false_type)
```

Передаёт управление copy_from с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 1113–1117

```
1116 Вызывает copy_from(other)
```

<a id="sym-1622466"></a>

## boost::beast::basic_multi_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1122 · function

```
void boost::beast::basic_multi_buffer::copy_assign(basic_multi_buffer const & other,std::true_type)
```

AST · строки 1122–1128

```
1125 Вызывает clear()
1126 Записывает в this->get() значение other.get()
1127 Вызывает copy_from(other)
```

<a id="sym-1622467"></a>

## boost::beast::basic_multi_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1133 · function

```
void boost::beast::basic_multi_buffer::swap(basic_multi_buffer & other)
```

AST с фрагментами · строки 1133–1137

```
1135 Вложенное определение — swap(other, typename
1136 Фрагмент с неоднозначным синтаксисом — )
1136 Операция — ;
```

<a id="sym-1622468"></a>

## boost::beast::basic_multi_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1142 · function

```
void boost::beast::basic_multi_buffer::swap(basic_multi_buffer & other,std::true_type)
```

AST · строки 1142–1160

```
1144 Объявляет — using std::swap;
1145 Объявляет — auto const at_end0 = out_ == list_.end();
1147 Объявляет — auto const at_end1 = other.out_ == other.list_.end();
1149 Вызывает swap(this->get(), other.get())
1150 Вызывает swap(list_, other.list_)
1151 Вызывает swap(out_, other.out_)
1152 Если (at_end1)
1153   Записывает в out_ значение list_.end()
1154 Если (at_end0)
1155   Записывает в other.out_ значение other.list_.end()
1156 Вызывает swap(in_size_, other.in_size_)
1157 Вызывает swap(in_pos_, other.in_pos_)
1158 Вызывает swap(out_pos_, other.out_pos_)
1159 Вызывает swap(out_end_, other.out_end_)
```

<a id="sym-1622469"></a>

## boost::beast::basic_multi_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1165 · function

```
void boost::beast::basic_multi_buffer::swap(basic_multi_buffer & other,std::false_type)
```

AST · строки 1165–1183

```
1167 Вызывает BOOST_ASSERT(this->get() == other.get())
1168 Объявляет — using std::swap;
1169 Объявляет — auto const at_end0 = out_ == list_.end();
1171 Объявляет — auto const at_end1 = other.out_ == other.list_.end();
1173 Вызывает swap(list_, other.list_)
1174 Вызывает swap(out_, other.out_)
1175 Если (at_end1)
1176   Записывает в out_ значение list_.end()
1177 Если (at_end0)
1178   Записывает в other.out_ значение other.list_.end()
1179 Вызывает swap(in_size_, other.in_size_)
1180 Вызывает swap(in_pos_, other.in_pos_)
1181 Вызывает swap(out_pos_, other.out_pos_)
1182 Вызывает swap(out_end_, other.out_end_)
```

<a id="sym-1622470"></a>

## boost::beast::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1187 · function

```
void boost::beast::swap(basic_multi_buffer<Allocator> & lhs,basic_multi_buffer<Allocator> & rhs)
```

Передаёт управление lhs.swap с аргументами rhs. Сам вызов записан как отдельная инструкция.

AST · строки 1187–1192

```
1191 Вызывает lhs.swap(rhs)
```

<a id="sym-1622471"></a>

## boost::beast::basic_multi_buffer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1197 · function

```
void boost::beast::basic_multi_buffer::destroy(list_type & list)
```

AST · строки 1197–1202

```
1199 Цикл — for(auto it = list.begin(); it != list.end();)
1201   Вызывает destroy(*it++)
```

<a id="sym-1622472"></a>

## boost::beast::basic_multi_buffer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1207 · function

```
void boost::beast::basic_multi_buffer::destroy(element & e)
```

AST · строки 1207–1217

```
1209 Объявляет — auto a = rebind_type{this->get()};
1210 Объявляет — auto const n = (sizeof(element) + e.size() + sizeof(align_type) - 1) / sizeof(align_type);
1214 Вызывает e.~element()
1215 Вызывает alloc_traits::deallocate(a, reinterpret_cast<align_type*>(&e), n)
```

<a id="sym-1622473"></a>

## boost::beast::basic_multi_buffer::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1222 · function

```
element & boost::beast::basic_multi_buffer::alloc(std::size_t size)
```

AST · строки 1222–1233

```
1225 Если (size > alloc_traits::max_size(this->get()))
1226   Вызывает BOOST_THROW_EXCEPTION(std::length_error( "A basic_multi_buffer exceeded the allocator's maximum size"))
1228 Объявляет — auto a = rebind_type{this->get()};
1229 Объявляет — auto const p = alloc_traits::allocate(a, (sizeof(element) + size + sizeof(align_type) - 1) / sizeof(align_type));
1232 Возвращает *(::new(p) element(size))
```

<a id="sym-1622474"></a>

## boost::beast::basic_multi_buffer::debug_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/multi_buffer.hpp, строка 1238 · function

```
void boost::beast::basic_multi_buffer::debug_check() const
```

AST · строки 1238–1273

```
1240 Ветка препроцессора — #ifndef NDEBUG
1241   Вызывает BOOST_ASSERT(buffer_bytes(data()) == in_size_)
1242   Если (list_.empty())
1244     Вызывает BOOST_ASSERT(in_pos_ == 0)
1245     Вызывает BOOST_ASSERT(in_size_ == 0)
1246     Вызывает BOOST_ASSERT(out_pos_ == 0)
1247     Вызывает BOOST_ASSERT(out_end_ == 0)
1248     Вызывает BOOST_ASSERT(out_ == list_.end())
1249     Завершает вызов без значения
1252   Объявляет — auto const& front = list_.front();
1254   Вызывает BOOST_ASSERT(in_pos_ < front.size())
1256   Если (out_ == list_.end())
1258     Вызывает BOOST_ASSERT(out_pos_ == 0)
1259     Вызывает BOOST_ASSERT(out_end_ == 0)
1261   Иначе
1263     Объявляет — auto const& out = *out_;
1264     Объявляет — auto const& back = list_.back();
1266     Вызывает BOOST_ASSERT(out_end_ <= back.size())
1267     Вызывает BOOST_ASSERT(out_pos_ < out.size())
1268     Вызывает BOOST_ASSERT(&out != &front || out_pos_ >= in_pos_)
1269     Вызывает BOOST_ASSERT(&out != &front || out_pos_ - in_pos_ == in_size_)
1270     Вызывает BOOST_ASSERT(&out != &back || out_pos_ <= out_end_)
```

<a id="sym-1622475"></a>

## boost::beast::detail::read_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/read_size.hpp, строка 35 · function

```
std::size_t boost::beast::detail::read_size(DynamicBuffer & buffer,std::size_t max_size,std::true_type)
```

Возвращает результат read_size_helper с аргументами buffer, max_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–39

```
38 Возвращает read_size_helper(buffer, max_size)
```

<a id="sym-1622476"></a>

## boost::beast::detail::read_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/read_size.hpp, строка 43 · function

```
std::size_t boost::beast::detail::read_size(DynamicBuffer & buffer,std::size_t max_size,std::false_type)
```

AST · строки 43–55

```
46 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
49 Объявляет — auto const size = buffer.size();
50 Объявляет — auto const limit = buffer.max_size() - size;
51 Вызывает BOOST_ASSERT(size <= buffer.max_size())
52 Возвращает std::min<std::size_t>( std::max<std::size_t>(512, buffer.capacity() - size), std::min<std::size_t>(max_size, limit))
```

<a id="sym-1622477"></a>

## boost::beast::read_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/read_size.hpp, строка 61 · function

```
std::size_t boost::beast::read_size(DynamicBuffer & buffer,std::size_t max_size)
```

Возвращает результат detail::read_size с аргументами buffer, max_size, detail::has_read_size_helper<DynamicBuffer>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–66

```
64 Возвращает detail::read_size(buffer, max_size, detail::has_read_size_helper<DynamicBuffer>{})
```

<a id="sym-1622478"></a>

## boost::beast::read_size_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/read_size.hpp, строка 70 · function

```
std::size_t boost::beast::read_size_or_throw(DynamicBuffer & buffer,std::size_t max_size)
```

AST · строки 70–78

```
73 Объявляет — auto const n = read_size(buffer, max_size);
74 Если (n == 0)
75   Вызывает BOOST_THROW_EXCEPTION(std::length_error{ "buffer overflow"})
77 Возвращает n
```

<a id="sym-1622479"></a>

## boost::beast::saved_handler::base::~base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 32 · prototype

```
boost::beast::saved_handler::base::~base()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622480"></a>

## boost::beast::saved_handler::base::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 35 · function

```
boost::beast::saved_handler::base::base(saved_handler * owner)
```

AST · строки 35–35

```
35 Инициализирует — : owner_(owner)
35 Пустое тело функции.
```

<a id="sym-1622481"></a>

## boost::beast::saved_handler::base::set_owner

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 36 · function

```
void boost::beast::saved_handler::base::set_owner(saved_handler * new_owner)
```

Выполняет присваивание owner_ из new_owner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в owner_ значение new_owner
```

<a id="sym-1622482"></a>

## boost::beast::saved_handler::base::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 37 · prototype

```
void boost::beast::saved_handler::base::destroy()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622483"></a>

## boost::beast::saved_handler::base::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 38 · prototype

```
void boost::beast::saved_handler::base::invoke()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622484"></a>

## boost::beast::saved_handler::impl::ebo_pair::ebo_pair

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 58 · function

```
boost::beast::saved_handler::impl::ebo_pair::ebo_pair(alloc_type const & a,Handler_ && h_)
```

AST · строки 58–65

```
61 Инициализирует — : boost::empty_value<alloc_type>( boost::empty_init_t{}, a) , h(std::forward<Handler_>(h_))
64 Пустое тело функции.
```

<a id="sym-1622485"></a>

## boost::beast::saved_handler::impl::impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 81 · function

```
boost::beast::saved_handler::impl::impl(alloc_type const & a,Handler_ && h,saved_handler * owner)
```

Границы Ctags · строки 81–92

```
91 Пустое тело функции.
```

<a id="sym-1622486"></a>

## boost::beast::saved_handler::impl::~impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 94 · function

```
boost::beast::saved_handler::impl::~impl()
```

AST · строки 94–96

```
95 Пустое тело функции.
```

<a id="sym-1622487"></a>

## boost::beast::saved_handler::impl::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 99 · function

```
void boost::beast::saved_handler::impl::destroy()
```

AST · строки 99–105

```
101 Объявляет — auto v = std::move(v_);
102 Вызывает slot_.clear()
103 Вызывает alloc_traits::destroy(v.get(), this)
104 Вызывает alloc_traits::deallocate(v.get(), this, 1)
```

<a id="sym-1622488"></a>

## boost::beast::saved_handler::impl::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 108 · function

```
void boost::beast::saved_handler::impl::invoke()
```

AST · строки 108–115

```
110 Вызывает slot_.clear()
111 Объявляет — auto v = std::move(v_);
112 Вызывает alloc_traits::destroy(v.get(), this)
113 Вызывает alloc_traits::deallocate(v.get(), this, 1)
114 Вызывает v.h()
```

<a id="sym-1622489"></a>

## boost::beast::saved_handler::impl::self_complete

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 117 · function

```
void boost::beast::saved_handler::impl::self_complete()
```

AST · строки 117–125

```
119 Вызывает slot_.clear()
120 Записывает в owner_->p_ значение nullptr
121 Объявляет — auto v = std::move(v_);
122 Вызывает alloc_traits::destroy(v.get(), this)
123 Вызывает alloc_traits::deallocate(v.get(), this, 1)
124 Вызывает v.h(net::error::operation_aborted)
```

<a id="sym-1622490"></a>

## boost::beast::saved_handler::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 133 · function

```
void boost::beast::saved_handler::emplace(Handler && handler,Allocator const & alloc,net::cancellation_type cancel_type)
```

AST · строки 133–192

```
137 Вызывает BOOST_ASSERT(! has_value())
138 Операция — using handler_type = typename std::decay<Handler>::type;
140 Операция — using alloc_type = typename detail::allocator_traits<Allocator>:: template rebind_alloc<impl< handler_type, Allocator>>;
144 Операция — using alloc_traits = beast::detail::allocator_traits<alloc_type>;
146 Операция — struct storage { alloc_type a; impl<Handler, Allocator>* p; explicit storage(Allocator const& a_) : a(a_) , p(alloc_traits::allocate(a, 1)) { } ~storage() { if(p) alloc_traits::deallocate(a, p, 1); } }
166 Объявляет — auto cancel_slot = net::get_associated_cancellation_slot(handler);
167 Объявляет — storage s(alloc);
168 Вызывает alloc_traits::construct(s.a, s.p, s.a, std::forward<Handler>(handler), this)
171 Объявляет — auto tmp = boost::exchange(s.p, nullptr);
172 Записывает в p_ значение tmp
174 Если (cancel_slot.is_connected())
176   Операция — struct cancel_op { impl<Handler, Allocator>* p; net::cancellation_type accepted_ct; cancel_op(impl<Handler, Allocator>* p, net::cancellation_type accepted_ct) : p(p), accepted_ct(accepted_ct) {} void operator()(net::cancellation_type ct) { if ((ct & accepted_ct) != net::cancellation_type::none) p->self_complete(); } }
190   Вызывает cancel_slot.template emplace<cancel_op>(tmp, cancel_type)
```

<a id="sym-1622491"></a>

## boost::beast::saved_handler::emplace::storage::storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 152 · function

```
boost::beast::saved_handler::emplace::storage::storage(Allocator const & a_)
```

AST · строки 152–156

```
153 Инициализирует — : a(a_) , p(alloc_traits::allocate(a, 1))
155 Пустое тело функции.
```

<a id="sym-1622492"></a>

## boost::beast::saved_handler::emplace::storage::~storage

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 158 · function

```
boost::beast::saved_handler::emplace::storage::~storage()
```

AST · строки 158–162

```
160 Если (p)
161   Вызывает alloc_traits::deallocate(a, p, 1)
```

<a id="sym-1622493"></a>

## boost::beast::saved_handler::emplace::cancel_op::cancel_op

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 180 · function

```
boost::beast::saved_handler::emplace::cancel_op::cancel_op(impl<Handler,Allocator> * p,net::cancellation_type accepted_ct)
```

AST · строки 180–182

```
182 Инициализирует — : p(p), accepted_ct(accepted_ct)
182 Пустое тело функции.
```

<a id="sym-1622494"></a>

## boost::beast::saved_handler::emplace::cancel_op::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 184 · function

```
void boost::beast::saved_handler::emplace::cancel_op::operator ()(net::cancellation_type ct)
```

AST · строки 184–188

```
186 Если ((ct & accepted_ct) != net::cancellation_type::none)
187   Вызывает p->self_complete()
```

<a id="sym-1622495"></a>

## boost::beast::saved_handler::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.hpp, строка 197 · function

```
void boost::beast::saved_handler::emplace(Handler && handler,net::cancellation_type cancel_type)
```

AST · строки 197–205

```
200 Вызывает BOOST_ASSERT(! has_value())
201 Вызывает emplace( std::forward<Handler>(handler), net::get_associated_allocator(handler), cancel_type)
```

<a id="sym-1622496"></a>

## boost::beast::saved_handler::~saved_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.ipp, строка 20 · function

```
boost::beast::saved_handler::~saved_handler()
```

AST · строки 20–24

```
22 Если (p_)
23   Вызывает p_->destroy()
```

<a id="sym-1622497"></a>

## boost::beast::saved_handler::saved_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.ipp, строка 27 · function

```
boost::beast::saved_handler::saved_handler(saved_handler && other)
```

AST · строки 27–31

```
28 Инициализирует — : p_(boost::exchange(other.p_, nullptr))
30 Вызывает p_->set_owner(this)
```

<a id="sym-1622498"></a>

## boost::beast::saved_handler::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.ipp, строка 35 · function

```
saved_handler & boost::beast::saved_handler::operator =(saved_handler && other)
```

AST · строки 35–42

```
38 Вызывает BOOST_ASSERT(! has_value())
39 Записывает в p_ значение boost::exchange(other.p_, nullptr)
40 Вызывает p_->set_owner(this)
41 Возвращает *this
```

<a id="sym-1622499"></a>

## boost::beast::saved_handler::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.ipp, строка 46 · function

```
bool boost::beast::saved_handler::reset()
```

AST · строки 46–52

```
48 Если (! p_)
49   Возвращает false
50 Вызывает boost::exchange(p_, nullptr)->destroy()
51 Возвращает true
```

<a id="sym-1622500"></a>

## boost::beast::saved_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.ipp, строка 56 · function

```
void boost::beast::saved_handler::invoke()
```

AST · строки 56–62

```
59 Вызывает BOOST_ASSERT(has_value())
60 Вызывает boost::exchange( p_, nullptr)->invoke()
```

<a id="sym-1622501"></a>

## boost::beast::saved_handler::maybe_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/saved_handler.ipp, строка 66 · function

```
bool boost::beast::saved_handler::maybe_invoke()
```

AST · строки 66–73

```
68 Если (! p_)
69   Возвращает false
70 Вызывает boost::exchange( p_, nullptr)->invoke()
72 Возвращает true
```

<a id="sym-1622502"></a>

## boost::beast::static_buffer::static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.hpp, строка 21 · function

```
boost::beast::static_buffer::static_buffer(static_buffer const & other)
```

AST · строки 21–26

```
22 Инициализирует — : static_buffer_base(buf_, N)
24 Вызывает this->commit(net::buffer_copy( this->prepare(other.size()), other.data()))
```

<a id="sym-1622503"></a>

## boost::beast::static_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.hpp, строка 31 · function

```
auto boost::beast::static_buffer::operator =(static_buffer const & other)
```

AST · строки 31–40

```
34 Если (this == &other)
35   Возвращает *this
36 Вызывает this->consume(this->size())
37 Вызывает this->commit(net::buffer_copy( this->prepare(other.size()), other.data()))
39 Возвращает *this
```

<a id="sym-1622504"></a>

## boost::beast::static_buffer_base::static_buffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 22 · function

```
boost::beast::static_buffer_base::static_buffer_base(void * p,std::size_t size)
```

AST · строки 22–27

```
24 Инициализирует — : begin_(static_cast<char*>(p)) , capacity_(size)
26 Пустое тело функции.
```

<a id="sym-1622505"></a>

## boost::beast::static_buffer_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 31 · function

```
void boost::beast::static_buffer_base::clear()
```

AST · строки 31–36

```
33 Записывает в in_off_ значение 0
34 Записывает в in_size_ значение 0
35 Записывает в out_size_ значение 0
```

<a id="sym-1622506"></a>

## boost::beast::static_buffer_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 40 · function

```
auto boost::beast::static_buffer_base::data() const
```

AST · строки 40–54

```
43 Если (in_off_ + in_size_ <= capacity_)
44   Возвращает { net::const_buffer{ begin_ + in_off_, in_size_}, net::const_buffer{ begin_, 0}}
49 Возвращает { net::const_buffer{ begin_ + in_off_, capacity_ - in_off_}, net::const_buffer{ begin_, in_size_ - (capacity_ - in_off_)}}
```

<a id="sym-1622507"></a>

## boost::beast::static_buffer_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 58 · function

```
auto boost::beast::static_buffer_base::data()
```

AST · строки 58–72

```
61 Если (in_off_ + in_size_ <= capacity_)
62   Возвращает { net::mutable_buffer{ begin_ + in_off_, in_size_}, net::mutable_buffer{ begin_, 0}}
67 Возвращает { net::mutable_buffer{ begin_ + in_off_, capacity_ - in_off_}, net::mutable_buffer{ begin_, in_size_ - (capacity_ - in_off_)}}
```

<a id="sym-1622508"></a>

## boost::beast::static_buffer_base::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 76 · function

```
mutable_buffers_type boost::beast::static_buffer_base::prepare(std::size_t n)
```

AST · строки 76–97

```
79 Объявляет — using net::mutable_buffer;
80 Если (n > capacity_ - in_size_)
81   Вызывает BOOST_THROW_EXCEPTION(std::length_error{ "static_buffer overflow"})
83 Записывает в out_size_ значение n
84 Объявляет — auto const out_off = (in_off_ + in_size_) % capacity_;
86 Если (out_off + out_size_ <= capacity_ )
87   Возвращает { net::mutable_buffer{ begin_ + out_off, out_size_}, net::mutable_buffer{ begin_, 0}}
92 Возвращает { net::mutable_buffer{ begin_ + out_off, capacity_ - out_off}, net::mutable_buffer{ begin_, out_size_ - (capacity_ - out_off)}}
```

<a id="sym-1622509"></a>

## boost::beast::static_buffer_base::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 101 · function

```
void boost::beast::static_buffer_base::commit(std::size_t n)
```

AST · строки 101–105

```
103 Обновляет in_size_ операцией += с (std::min)(n, out_size_)
104 Записывает в out_size_ значение 0
```

<a id="sym-1622510"></a>

## boost::beast::static_buffer_base::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/static_buffer.ipp, строка 109 · function

```
void boost::beast::static_buffer_base::consume(std::size_t n)
```

AST · строки 109–124

```
111 Если (n < in_size_)
113   Записывает в in_off_ значение (in_off_ + n) % capacity_
114   Обновляет in_size_ операцией -= с n
116 Иначе
121   Записывает в in_off_ значение 0
122   Записывает в in_size_ значение 0
```

<a id="sym-1622511"></a>

## boost::beast::iequals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string.ipp, строка 22 · function

```
bool boost::beast::iequals(beast::string_view lhs,beast::string_view rhs)
```

AST · строки 22–49

```
26 Если (lhs.size() != rhs.size())
27   Возвращает false
28 Объявляет — auto n = lhs.size();
29 Объявляет — auto p1 = lhs.data();
30 Объявляет — auto p2 = rhs.data();
32 Цикл с условием — while(n--)
34   Если (*p1++ != *p2++)
35     Переходит к метке — goto slow;
37 Возвращает true
38 Операция — slow: --p1;
40 Операция — --p2
41 Тело цикла — do
43   Если ( detail::ascii_tolower(*p1++) != detail::ascii_tolower(*p2++))
45     Возвращает false
41 Условие продолжения — (n--)
48 Возвращает true
```

<a id="sym-1622512"></a>

## boost::beast::iless::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string.ipp, строка 52 · function

```
bool boost::beast::iless::operator ()(string_view lhs,string_view rhs) const
```

AST · строки 52–65

```
56 Объявляет — using std::begin;
57 Объявляет — using std::end;
58 Возвращает std::lexicographical_compare( begin(lhs), end(lhs), begin(rhs), end(rhs), [](char c1, char c2) { return detail::ascii_tolower(c1) < detail::ascii_tolower(c2); } )
```

<a id="sym-1622513"></a>

## boost::beast::iless::operator ()::__anon2441af2f0102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string.ipp, строка 61 · function

```
boost::beast::iless::operator ()::__anon2441af2f0102(char c1, char c2)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — []
62 Возвращает detail::ascii_tolower(c1) < detail::ascii_tolower(c2)
```

<a id="sym-1622514"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 20 · function

```
std::enable_if<std::is_integral<T>::value>::type boost::beast::string_param::print(T const & t)
```

AST · строки 20–28

```
22 Объявляет — auto const last = buf_ + sizeof(buf_);
23 Объявляет — auto const it = detail::raw_to_string< char, T, std::char_traits<char>>( last, sizeof(buf_), t);
26 Записывает в sv_ значение {it, static_cast<std::size_t>( last - it)}
```

<a id="sym-1622515"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 36 · function

```
std::enable_if<!std::is_integral<T>::value &&!std::is_convertible<T,string_view>::value>::type boost::beast::string_param::print(T const & t)
```

AST · строки 36–42

```
38 Вызывает os_.emplace(buf_, sizeof(buf_))
39 Операция — *os_ << t
40 Вызывает os_->flush()
41 Записывает в sv_ значение os_->str()
```

<a id="sym-1622516"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 47 · function

```
void boost::beast::string_param::print(string_view sv)
```

Выполняет присваивание sv_ из sv. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в sv_ значение sv
```

<a id="sym-1622517"></a>

## boost::beast::string_param::print_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 56 · function

```
std::enable_if<std::is_integral<T>::value>::type boost::beast::string_param::print_1(T const & t)
```

AST · строки 56–65

```
58 Объявляет — char buf[detail::max_digits(sizeof(T))];
59 Объявляет — auto const last = buf + sizeof(buf);
60 Объявляет — auto const it = detail::raw_to_string< char, T, std::char_traits<char>>( last, sizeof(buf), t);
63 Операция — *os_ << string_view{it, static_cast<std::size_t>(last - it)}
```

<a id="sym-1622518"></a>

## boost::beast::string_param::print_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 71 · function

```
std::enable_if<!std::is_integral<T>::value>::type boost::beast::string_param::print_1(T const & t)
```

AST · строки 71–74

```
73 Операция — *os_ << t
```

<a id="sym-1622519"></a>

## boost::beast::string_param::print_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 79 · function

```
void boost::beast::string_param::print_n(T0 const & t0,TN const &...tn)
```

AST · строки 79–83

```
81 Вызывает print_1(t0)
82 Вызывает print_n(tn...)
```

<a id="sym-1622520"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 88 · function

```
void boost::beast::string_param::print(T0 const & t0,T1 const & t1,TN const &...tn)
```

AST · строки 88–96

```
90 Вызывает os_.emplace(buf_, sizeof(buf_))
91 Вызывает print_1(t0)
92 Вызывает print_1(t1)
93 Вызывает print_n(tn...)
94 Вызывает os_->flush()
95 Записывает в sv_ значение os_->str()
```

<a id="sym-1622521"></a>

## boost::beast::string_param::string_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/impl/string_param.hpp, строка 100 · function

```
boost::beast::string_param::string_param(Args const &...args)
```

Передаёт управление print с аргументами args.... Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает print(args...)
```

<a id="sym-1622522"></a>

## boost::beast::detail::make_printable_adaptor::make_printable_adaptor

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/make_printable.hpp, строка 30 · function

```
boost::beast::detail::make_printable_adaptor::make_printable_adaptor(Buffers const & b)
```

AST · строки 30–33

```
31 Инициализирует — : b_(b)
32 Пустое тело функции.
```

<a id="sym-1622523"></a>

## boost::beast::detail::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/make_printable.hpp, строка 44 · function

```
std::ostream & boost::beast::detail::operator <<(std::ostream & os,make_printable_adaptor<Buffers> const & v)
```

AST · строки 44–58

```
47 Цикл — for( auto it = net::buffer_sequence_begin(v.b_), end = net::buffer_sequence_end(v.b_); it != end; ++it)
53   Объявляет — net::const_buffer cb = *it;
54   Вызывает os.write(static_cast<char const*>( cb.data()), cb.size())
57 Возвращает os
```

<a id="sym-1622524"></a>

## boost::beast::make_printable

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/make_printable.hpp, строка 95 · function

```
__implementation_defined__ boost::beast::make_printable(ConstBufferSequence const & buffers)
```

AST · строки 95–102

```
97 Операция — static_assert(net::is_const_buffer_sequence< ConstBufferSequence>::value, "ConstBufferSequence type requirements not met");
100 Возвращает detail::make_printable_adaptor< ConstBufferSequence>{buffers}
```

<a id="sym-1622525"></a>

## boost::beast::basic_multi_buffer::element::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 91 · prototype

```
boost::beast::basic_multi_buffer::element::element(element const &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622526"></a>

## boost::beast::basic_multi_buffer::element::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 94 · function

```
boost::beast::basic_multi_buffer::element::element(size_type n)
```

AST · строки 94–97

```
95 Инициализирует — : size_(n)
96 Пустое тело функции.
```

<a id="sym-1622527"></a>

## boost::beast::basic_multi_buffer::element::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 100 · function

```
size_type boost::beast::basic_multi_buffer::element::size() const
```

AST · строки 100–103

```
102 Возвращает size_
```

<a id="sym-1622528"></a>

## boost::beast::basic_multi_buffer::element::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 106 · function

```
char * boost::beast::basic_multi_buffer::element::data() const
```

AST · строки 106–110

```
108 Возвращает const_cast<char*>( reinterpret_cast<char const*>(this + 1))
```

<a id="sym-1622529"></a>

## boost::beast::basic_multi_buffer::~basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 175 · prototype

```
boost::beast::basic_multi_buffer::~basic_multi_buffer()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622438)

Комментарий исходника

```
Destructor
```

<a id="sym-1622530"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 183 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622439)

Комментарий исходника

```
Constructor

After construction, @ref capacity will return zero, and
@ref max_size will return the largest value which may
be passed to the allocator's `allocate` function.
```

<a id="sym-1622531"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 193 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(std::size_t limit)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622440)

<a id="sym-1622532"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 209 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622441)

<a id="sym-1622533"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 224 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(std::size_t limit,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622442)

Комментарий исходника

```
Constructor

After construction, @ref capacity will return zero, and
@ref max_size will return the specified value of `limit`.

@param limit The desired maximum size.

@param alloc The allocator to use for the object.

@esafe

No-throw guarantee.
```

<a id="sym-1622534"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 244 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer && other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622443)

Комментарий исходника

```
Move Constructor

The container is constructed with the contents of `other`
using move semantics. The maximum size will be the same
as the moved-from object.

Buffer sequences previously obtained from `other` using
@ref data or @ref prepare remain valid after the move.

@param other The object to move from. After the move, the
moved-from object will have zero capacity, zero readable
bytes, and zero writable bytes.

@esafe

No-throw guarantee.
```

<a id="sym-1622535"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 265 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer && other,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622444)

Комментарий исходника

```
Move Constructor

Using `alloc` as the allocator for the new container, the
contents of `other` are moved. If `alloc != other.get_allocator()`,
this results in a copy. The maximum size will be the same
as the moved-from object.

Buffer sequences previously obtained from `other` using
@ref data or @ref prepare become invalid after the move.

@param other The object to move from. After the move,
the moved-from object will have zero capacity, zero readable
bytes, and zero writable bytes.

@param alloc The allocator to use for the object.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of `alloc`.
```

<a id="sym-1622536"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 280 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622445)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

@param other The object to copy from.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of the allocator.
```

<a id="sym-1622537"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 295 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer const & other,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622446)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics and the specified allocator. The maximum
size will be the same as the copied object.

@param other The object to copy from.

@param alloc The allocator to use for the object.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of `alloc`.
```

<a id="sym-1622538"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 310 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer<OtherAlloc> const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622447)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

@param other The object to copy from.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of the allocator.
```

<a id="sym-1622539"></a>

## boost::beast::basic_multi_buffer::basic_multi_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 327 · prototype

```
boost::beast::basic_multi_buffer::basic_multi_buffer(basic_multi_buffer<OtherAlloc> const & other,allocator_type const & alloc)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622448)

Комментарий исходника

```
Copy Constructor

This container is constructed with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

@param other The object to copy from.

@param alloc The allocator to use for the object.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of `alloc`.
```

<a id="sym-1622540"></a>

## boost::beast::basic_multi_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 345 · prototype

```
basic_multi_buffer & boost::beast::basic_multi_buffer::operator =(basic_multi_buffer && other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622449)

<a id="sym-1622541"></a>

## boost::beast::basic_multi_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 360 · prototype

```
basic_multi_buffer & boost::beast::basic_multi_buffer::operator =(basic_multi_buffer const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622450)

Комментарий исходника

```
Copy Assignment

The container is assigned with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

After the copy, `this` will have zero writable bytes.

@param other The object to copy from.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of the allocator.
```

<a id="sym-1622542"></a>

## boost::beast::basic_multi_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 377 · prototype

```
basic_multi_buffer & boost::beast::basic_multi_buffer::operator =(basic_multi_buffer<OtherAlloc> const & other)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622451)

Комментарий исходника

```
Copy Assignment

The container is assigned with the contents of `other`
using copy semantics. The maximum size will be the same
as the copied object.

After the copy, `this` will have zero writable bytes.

@param other The object to copy from.

@throws std::length_error if `other.size()` exceeds the
maximum allocation size of the allocator.
```

<a id="sym-1622543"></a>

## boost::beast::basic_multi_buffer::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 382 · function

```
allocator_type boost::beast::basic_multi_buffer::get_allocator() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает this->get()
```

<a id="sym-1622544"></a>

## boost::beast::basic_multi_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 399 · function

```
void boost::beast::basic_multi_buffer::max_size(std::size_t n)
```

Выполняет присваивание max_ из n. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 399–402

```
401 Записывает в max_ значение n
```

<a id="sym-1622545"></a>

## boost::beast::basic_multi_buffer::reserve

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 425 · prototype

```
void boost::beast::basic_multi_buffer::reserve(std::size_t n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622455)

<a id="sym-1622546"></a>

## boost::beast::basic_multi_buffer::shrink_to_fit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 437 · prototype

```
void boost::beast::basic_multi_buffer::shrink_to_fit()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622456)

<a id="sym-1622547"></a>

## boost::beast::basic_multi_buffer::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 450 · prototype

```
void boost::beast::basic_multi_buffer::clear()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622458)

<a id="sym-1622548"></a>

## boost::beast::basic_multi_buffer::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 464 · function

```
size_type boost::beast::basic_multi_buffer::size() const
```

AST · строки 464–467

```
466 Возвращает in_size_
```

<a id="sym-1622549"></a>

## boost::beast::basic_multi_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 471 · function

```
size_type boost::beast::basic_multi_buffer::max_size() const
```

AST · строки 471–474

```
473 Возвращает max_
```

<a id="sym-1622550"></a>

## boost::beast::basic_multi_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 478 · prototype

```
std::size_t boost::beast::basic_multi_buffer::capacity() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622452)

<a id="sym-1622551"></a>

## boost::beast::basic_multi_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 485 · prototype

```
const_buffers_type boost::beast::basic_multi_buffer::data() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 494](symbols-1623.md#sym-1622552)

<a id="sym-1622552"></a>

## boost::beast::basic_multi_buffer::cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 492 · function

```
const_buffers_type boost::beast::basic_multi_buffer::cdata() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает data()
```

<a id="sym-1622553"></a>

## boost::beast::basic_multi_buffer::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 502 · prototype

```
mutable_buffers_type boost::beast::basic_multi_buffer::data()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 494](symbols-1623.md#sym-1622552)

<a id="sym-1622554"></a>

## boost::beast::basic_multi_buffer::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 524 · prototype

```
mutable_buffers_type boost::beast::basic_multi_buffer::prepare(size_type n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622459)

<a id="sym-1622555"></a>

## boost::beast::basic_multi_buffer::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 546 · prototype

```
void boost::beast::basic_multi_buffer::commit(size_type n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622460)

<a id="sym-1622556"></a>

## boost::beast::basic_multi_buffer::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 564 · prototype

```
void boost::beast::basic_multi_buffer::consume(size_type n)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622461)

<a id="sym-1622557"></a>

## boost::beast::basic_multi_buffer::copy_from

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 571 · prototype

```
void boost::beast::basic_multi_buffer::copy_from(basic_multi_buffer<OtherAlloc> const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622462)

<a id="sym-1622558"></a>

## boost::beast::basic_multi_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 572 · prototype

```
void boost::beast::basic_multi_buffer::move_assign(basic_multi_buffer & other,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622464)

<a id="sym-1622559"></a>

## boost::beast::basic_multi_buffer::move_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 573 · prototype

```
void boost::beast::basic_multi_buffer::move_assign(basic_multi_buffer & other,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622463)

<a id="sym-1622560"></a>

## boost::beast::basic_multi_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 574 · prototype

```
void boost::beast::basic_multi_buffer::copy_assign(basic_multi_buffer const & other,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622465)

<a id="sym-1622561"></a>

## boost::beast::basic_multi_buffer::copy_assign

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 575 · prototype

```
void boost::beast::basic_multi_buffer::copy_assign(basic_multi_buffer const & other,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622466)

<a id="sym-1622562"></a>

## boost::beast::basic_multi_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 576 · prototype

```
void boost::beast::basic_multi_buffer::swap(basic_multi_buffer &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622467)

<a id="sym-1622563"></a>

## boost::beast::basic_multi_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 577 · prototype

```
void boost::beast::basic_multi_buffer::swap(basic_multi_buffer &,std::true_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622468)

<a id="sym-1622564"></a>

## boost::beast::basic_multi_buffer::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 578 · prototype

```
void boost::beast::basic_multi_buffer::swap(basic_multi_buffer &,std::false_type)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622469)

<a id="sym-1622565"></a>

## boost::beast::basic_multi_buffer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 579 · prototype

```
void boost::beast::basic_multi_buffer::destroy(list_type & list)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622471)

<a id="sym-1622566"></a>

## boost::beast::basic_multi_buffer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 580 · prototype

```
void boost::beast::basic_multi_buffer::destroy(const_iter it)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 461](symbols-1623.md#sym-1622438) · [строка 722](symbols-1623.md#sym-1622456) · [строка 913](symbols-1623.md#sym-1622459) · [строка 1019](symbols-1623.md#sym-1622461)

<a id="sym-1622567"></a>

## boost::beast::basic_multi_buffer::destroy

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 581 · prototype

```
void boost::beast::basic_multi_buffer::destroy(element & e)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622472)

<a id="sym-1622568"></a>

## boost::beast::basic_multi_buffer::alloc

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 582 · prototype

```
element & boost::beast::basic_multi_buffer::alloc(std::size_t size)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622473)

<a id="sym-1622569"></a>

## boost::beast::basic_multi_buffer::debug_check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/multi_buffer.hpp, строка 583 · prototype

```
void boost::beast::basic_multi_buffer::debug_check() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622474)

<a id="sym-1622570"></a>

## boost::beast::ostream

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/ostream.hpp, строка 58 · function

```
__implementation_defined__ boost::beast::ostream(DynamicBuffer & buffer)
```

AST · строки 58–66

```
60 Операция — static_assert( net::is_dynamic_buffer<DynamicBuffer>::value, "DynamicBuffer type requirements not met");
63 Возвращает detail::ostream_helper< DynamicBuffer, char, std::char_traits<char>, detail::basic_streambuf_movable::value>{buffer}
```

<a id="sym-1622571"></a>

## boost::beast::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/ostream.hpp, строка 73 · function

```
detail::make_printable_adaptor<T> boost::beast::buffers(T const & t)
```

Возвращает результат make_printable с аргументами t. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает make_printable(t)
```

<a id="sym-1622572"></a>

## boost::beast::buffers

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/ostream.hpp, строка 79 · function

```
void boost::beast::buffers(T const &)
```

AST · строки 79–84

```
81 Операция — static_assert(sizeof(T) == 0, "The function buffers() is deprecated, use make_printable() instead, " "or define BOOST_BEAST_ALLOW_DEPRECATED to silence this error.");
```

<a id="sym-1622573"></a>

## boost::beast::rate_policy_access::available_read_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 52 · function

```
std::size_t boost::beast::rate_policy_access::available_read_bytes(Policy & policy)
```

Возвращает результат policy.available_read_bytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает policy.available_read_bytes()
```

<a id="sym-1622574"></a>

## boost::beast::rate_policy_access::available_write_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 60 · function

```
std::size_t boost::beast::rate_policy_access::available_write_bytes(Policy & policy)
```

Возвращает результат policy.available_write_bytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает policy.available_write_bytes()
```

<a id="sym-1622575"></a>

## boost::beast::rate_policy_access::transfer_read_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 68 · function

```
void boost::beast::rate_policy_access::transfer_read_bytes(Policy & policy,std::size_t n)
```

Возвращает результат policy.transfer_read_bytes с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–72

```
71 Возвращает policy.transfer_read_bytes(n)
```

<a id="sym-1622576"></a>

## boost::beast::rate_policy_access::transfer_write_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 77 · function

```
void boost::beast::rate_policy_access::transfer_write_bytes(Policy & policy,std::size_t n)
```

Возвращает результат policy.transfer_write_bytes с аргументами n. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–81

```
80 Возвращает policy.transfer_write_bytes(n)
```

<a id="sym-1622577"></a>

## boost::beast::rate_policy_access::on_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 86 · function

```
void boost::beast::rate_policy_access::on_timer(Policy & policy)
```

Возвращает результат policy.on_timer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает policy.on_timer()
```

<a id="sym-1622578"></a>

## boost::beast::unlimited_rate_policy::available_read_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 114 · function

```
std::size_t boost::beast::unlimited_rate_policy::available_read_bytes() const
```

AST · строки 114–117

```
116 Возвращает all
```

<a id="sym-1622579"></a>

## boost::beast::unlimited_rate_policy::available_write_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 120 · function

```
std::size_t boost::beast::unlimited_rate_policy::available_write_bytes() const
```

AST · строки 120–123

```
122 Возвращает all
```

<a id="sym-1622580"></a>

## boost::beast::unlimited_rate_policy::transfer_read_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 126 · function

```
void boost::beast::unlimited_rate_policy::transfer_read_bytes(std::size_t) const
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1622581"></a>

## boost::beast::unlimited_rate_policy::transfer_write_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 131 · function

```
void boost::beast::unlimited_rate_policy::transfer_write_bytes(std::size_t) const
```

AST · строки 131–133

```
132 Пустое тело функции.
```

<a id="sym-1622582"></a>

## boost::beast::unlimited_rate_policy::on_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 136 · function

```
void boost::beast::unlimited_rate_policy::on_timer() const
```

AST · строки 136–138

```
137 Пустое тело функции.
```

<a id="sym-1622583"></a>

## boost::beast::simple_rate_policy::available_read_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 169 · function

```
std::size_t boost::beast::simple_rate_policy::available_read_bytes() const
```

AST · строки 169–172

```
171 Возвращает rd_remain_
```

<a id="sym-1622584"></a>

## boost::beast::simple_rate_policy::available_write_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 175 · function

```
std::size_t boost::beast::simple_rate_policy::available_write_bytes() const
```

AST · строки 175–178

```
177 Возвращает wr_remain_
```

<a id="sym-1622585"></a>

## boost::beast::simple_rate_policy::transfer_read_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 181 · function

```
void boost::beast::simple_rate_policy::transfer_read_bytes(std::size_t n)
```

AST · строки 181–186

```
183 Если ( rd_remain_ != all)
184   Записывает в rd_remain_ значение (n < rd_remain_) ? rd_remain_ - n : 0
```

<a id="sym-1622586"></a>

## boost::beast::simple_rate_policy::transfer_write_bytes

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 189 · function

```
void boost::beast::simple_rate_policy::transfer_write_bytes(std::size_t n)
```

AST · строки 189–194

```
191 Если ( wr_remain_ != all)
192   Записывает в wr_remain_ значение (n < wr_remain_) ? wr_remain_ - n : 0
```

<a id="sym-1622587"></a>

## boost::beast::simple_rate_policy::on_timer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 197 · function

```
void boost::beast::simple_rate_policy::on_timer()
```

AST · строки 197–201

```
199 Записывает в rd_remain_ значение rd_limit_
200 Записывает в wr_remain_ значение wr_limit_
```

<a id="sym-1622588"></a>

## boost::beast::simple_rate_policy::read_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 206 · function

```
void boost::beast::simple_rate_policy::read_limit(std::size_t bytes_per_second)
```

AST · строки 206–211

```
208 Записывает в rd_limit_ значение bytes_per_second
209 Если ( rd_remain_ > bytes_per_second)
210   Записывает в rd_remain_ значение bytes_per_second
```

<a id="sym-1622589"></a>

## boost::beast::simple_rate_policy::write_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/rate_policy.hpp, строка 215 · function

```
void boost::beast::simple_rate_policy::write_limit(std::size_t bytes_per_second)
```

AST · строки 215–220

```
217 Записывает в wr_limit_ значение bytes_per_second
218 Если ( wr_remain_ > bytes_per_second)
219   Записывает в wr_remain_ значение bytes_per_second
```

<a id="sym-1622590"></a>

## boost::beast::read_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/read_size.hpp, строка 36 · prototype

```
std::size_t boost::beast::read_size(DynamicBuffer & buffer,std::size_t max_size)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622477)

<a id="sym-1622591"></a>

## boost::beast::read_size_or_throw

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/read_size.hpp, строка 55 · prototype

```
std::size_t boost::beast::read_size_or_throw(DynamicBuffer & buffer,std::size_t max_size)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622478)

<a id="sym-1622592"></a>

## boost::beast::saved_handler::saved_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 40 · prototype

```
boost::beast::saved_handler::saved_handler()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622593"></a>

## boost::beast::saved_handler::saved_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 43 · prototype

```
boost::beast::saved_handler::saved_handler(saved_handler const &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622594"></a>

## boost::beast::saved_handler::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 46 · prototype

```
saved_handler & boost::beast::saved_handler::operator =(saved_handler const &)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622595"></a>

## boost::beast::saved_handler::~saved_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 50 · prototype

```
BOOST_BEAST_DECL boost::beast::saved_handler::~saved_handler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622596"></a>

## boost::beast::saved_handler::saved_handler

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 54 · prototype

```
BOOST_BEAST_DECL boost::beast::saved_handler::saved_handler(saved_handler && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622597"></a>

## boost::beast::saved_handler::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 59 · prototype

```
BOOST_BEAST_DECL saved_handler & boost::beast::saved_handler::operator =(saved_handler && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622598"></a>

## boost::beast::saved_handler::has_value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 63 · function

```
bool boost::beast::saved_handler::has_value() const
```

Результат определяет оператор != для левого операнда p_ и правого операнда nullptr.

AST · строки 63–66

```
65 Возвращает p_ != nullptr
```

<a id="sym-1622599"></a>

## boost::beast::saved_handler::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 81 · prototype

```
void boost::beast::saved_handler::emplace(Handler && handler,Allocator const & alloc,net::cancellation_type cancel_type=net::cancellation_type::terminal)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622490)

<a id="sym-1622600"></a>

## boost::beast::saved_handler::emplace

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 97 · prototype

```
void boost::beast::saved_handler::emplace(Handler && handler,net::cancellation_type cancel_type=net::cancellation_type::terminal)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622495)

<a id="sym-1622601"></a>

## boost::beast::saved_handler::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 108 · prototype

```
BOOST_BEAST_DECL bool boost::beast::saved_handler::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622602"></a>

## boost::beast::saved_handler::invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 119 · prototype

```
BOOST_BEAST_DECL void boost::beast::saved_handler::invoke()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622603"></a>

## boost::beast::saved_handler::maybe_invoke

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/saved_handler.hpp, строка 133 · prototype

```
BOOST_BEAST_DECL bool boost::beast::saved_handler::maybe_invoke()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622604"></a>

## boost::beast::static_buffer_base::static_buffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 60 · prototype

```
boost::beast::static_buffer_base::static_buffer_base(static_buffer_base const & other)
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622605"></a>

## boost::beast::static_buffer_base::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 61 · prototype

```
static_buffer_base & boost::beast::static_buffer_base::operator =(static_buffer_base const &)
```

Явное объявление · строки 61–61

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622606"></a>

## boost::beast::static_buffer_base::static_buffer_base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 73 · prototype

```
BOOST_BEAST_DECL boost::beast::static_buffer_base::static_buffer_base(void * p,std::size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622607"></a>

## boost::beast::static_buffer_base::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 89 · prototype

```
BOOST_BEAST_DECL void boost::beast::static_buffer_base::clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1622608"></a>

## boost::beast::static_buffer_base::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 107 · function

```
std::size_t boost::beast::static_buffer_base::size() const
```

AST · строки 107–110

```
109 Возвращает in_size_
```

<a id="sym-1622609"></a>

## boost::beast::static_buffer_base::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 114 · function

```
std::size_t boost::beast::static_buffer_base::max_size() const
```

AST · строки 114–117

```
116 Возвращает capacity_
```

<a id="sym-1622610"></a>

## boost::beast::static_buffer_base::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 121 · function

```
std::size_t boost::beast::static_buffer_base::capacity() const
```

AST · строки 121–124

```
123 Возвращает capacity_
```

<a id="sym-1622611"></a>

## boost::beast::static_buffer_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 129 · prototype

```
BOOST_BEAST_DECL const_buffers_type boost::beast::static_buffer_base::data() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 135](symbols-1623.md#sym-1622612)

<a id="sym-1622612"></a>

## boost::beast::static_buffer_base::cdata

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 133 · function

```
const_buffers_type boost::beast::static_buffer_base::cdata() const
```

Возвращает результат data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает data()
```

<a id="sym-1622613"></a>

## boost::beast::static_buffer_base::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 141 · prototype

```
BOOST_BEAST_DECL mutable_buffers_type boost::beast::static_buffer_base::data()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 135](symbols-1623.md#sym-1622612)

<a id="sym-1622614"></a>

## boost::beast::static_buffer_base::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 162 · prototype

```
BOOST_BEAST_DECL mutable_buffers_type boost::beast::static_buffer_base::prepare(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622615"></a>

## boost::beast::static_buffer_base::commit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 184 · prototype

```
BOOST_BEAST_DECL void boost::beast::static_buffer_base::commit(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622616"></a>

## boost::beast::static_buffer_base::consume

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 203 · prototype

```
BOOST_BEAST_DECL void boost::beast::static_buffer_base::consume(std::size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622617"></a>

## boost::beast::static_buffer::static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 245 · function

```
boost::beast::static_buffer::static_buffer()
```

AST · строки 245–248

```
246 Инициализирует — : static_buffer_base(buf_, N)
247 Пустое тело функции.
```

<a id="sym-1622618"></a>

## boost::beast::static_buffer::static_buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 251 · prototype

```
boost::beast::static_buffer::static_buffer(static_buffer const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622502)

Комментарий исходника

```
Constructor
```

<a id="sym-1622619"></a>

## boost::beast::static_buffer::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 254 · prototype

```
static_buffer & boost::beast::static_buffer::operator =(static_buffer const &)
```

Комментарий исходника

```
Assignment
```

<a id="sym-1622620"></a>

## boost::beast::static_buffer::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 258 · function

```
static_buffer_base & boost::beast::static_buffer::base()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 258–261

```
260 Возвращает *this
```

<a id="sym-1622621"></a>

## boost::beast::static_buffer::base

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 265 · function

```
static_buffer_base const & boost::beast::static_buffer::base() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

AST · строки 265–268

```
267 Возвращает *this
```

<a id="sym-1622622"></a>

## boost::beast::static_buffer::max_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 272 · function

```
std::size_t  boost::beast::static_buffer::max_size() const
```

AST · строки 272–275

```
274 Возвращает N
```

<a id="sym-1622623"></a>

## boost::beast::static_buffer::capacity

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_buffer.hpp, строка 279 · function

```
std::size_t  boost::beast::static_buffer::capacity() const
```

AST · строки 279–282

```
281 Возвращает N
```

<a id="sym-1622624"></a>

## boost::beast::to_static_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/static_string.hpp, строка 27 · function

```
decltype(boost::static_strings::to_static_string (x)) boost::beast::to_static_string(Integer x)
```

Возвращает результат boost::static_strings::to_static_string с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–31

```
30 Возвращает boost::static_strings::to_static_string(x)
```

<a id="sym-1622625"></a>

## boost::beast::get_lowest_layer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/stream_traits.hpp, строка 86 · function

```
lowest_layer_type<T> & boost::beast::get_lowest_layer(T & t)
```

Возвращает результат detail::get_lowest_layer_impl с аргументами  t, detail::has_next_layer<T>{}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–90

```
88 Возвращает detail::get_lowest_layer_impl( t, detail::has_next_layer<T>{})
```

<a id="sym-1622626"></a>

## boost::beast::beast_close_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/stream_traits.hpp, строка 442 · function

```
void boost::beast::beast_close_socket(net::basic_socket<Protocol,Executor> & sock)
```

AST · строки 442–448

```
446 Объявляет — boost::system::error_code ec;
447 Вызывает sock.close(ec)
```

<a id="sym-1622627"></a>

## boost::beast::detail::close_socket_impl::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/stream_traits.hpp, строка 456 · function

```
void boost::beast::detail::close_socket_impl::operator ()(T & t) const
```

AST · строки 456–460

```
458 Объявляет — using beast::beast_close_socket;
459 Вызывает beast_close_socket(t)
```

<a id="sym-1622628"></a>

## boost::beast::close_socket

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/stream_traits.hpp, строка 536 · prototype

```
void boost::beast::close_socket(Socket & sock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622629"></a>

## boost::beast::iequals

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string.hpp, строка 29 · prototype

```
BOOST_BEAST_DECL bool boost::beast::iequals(beast::string_view lhs,beast::string_view rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622630"></a>

## boost::beast::iless::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string.hpp, строка 45 · prototype

```
BOOST_BEAST_DECL bool boost::beast::iless::operator ()(string_view lhs,string_view rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622631"></a>

## boost::beast::iequal::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string.hpp, строка 63 · function

```
bool boost::beast::iequal::operator ()(string_view lhs,string_view rhs) const
```

Возвращает результат iequals с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–68

```
67 Возвращает iequals(lhs, rhs)
```

<a id="sym-1622632"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 53 · prototype

```
std::enable_if<std::is_integral<T>::value>::type boost::beast::string_param::print(T const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622514)

<a id="sym-1622633"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 60 · prototype

```
std::enable_if<!std::is_integral<T>::value &&!std::is_convertible<T,string_view>::value>::type boost::beast::string_param::print(T const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622515)

<a id="sym-1622634"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 63 · prototype

```
void boost::beast::string_param::print(string_view)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622516)

<a id="sym-1622635"></a>

## boost::beast::string_param::print_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 68 · prototype

```
std::enable_if<std::is_integral<T>::value>::type boost::beast::string_param::print_1(T const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622517)

<a id="sym-1622636"></a>

## boost::beast::string_param::print_1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 73 · prototype

```
std::enable_if<!std::is_integral<T>::value>::type boost::beast::string_param::print_1(T const &)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622518)

<a id="sym-1622637"></a>

## boost::beast::string_param::print_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 76 · function

```
void boost::beast::string_param::print_n()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-1622638"></a>

## boost::beast::string_param::print_n

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 82 · prototype

```
void boost::beast::string_param::print_n(T0 const &,TN const &...)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622519)

<a id="sym-1622639"></a>

## boost::beast::string_param::print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 86 · prototype

```
void boost::beast::string_param::print(T0 const &,T1 const &,TN const &...)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622520)

<a id="sym-1622640"></a>

## boost::beast::string_param::string_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 90 · prototype

```
boost::beast::string_param::string_param(string_param const &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622641"></a>

## boost::beast::string_param::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 93 · prototype

```
string_param & boost::beast::string_param::operator =(string_param const &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622642"></a>

## boost::beast::string_param::string_param

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 111 · prototype

```
boost::beast::string_param::string_param(Args const &...args)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622521)

Комментарий исходника

```
Constructor

This function constructs a string as if by concatenating
the result of streaming each argument in order into an
output stream. It is used as a notational convenience
at call sites which expect a parameter with the semantics
of a @ref string_view.

The implementation uses a small, internal static buffer
to avoid memory allocations especially for the case where
the list of arguments to be converted consists of a single
integral type.

@param args One or more arguments to convert
```

<a id="sym-1622643"></a>

## boost::beast::string_param::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 115 · function

```
string_view boost::beast::string_param::str() const
```

AST · строки 115–118

```
117 Возвращает sv_
```

<a id="sym-1622644"></a>

## boost::beast::string_param::operator string_view const

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_param.hpp, строка 121 · function

```
boost::beast::string_param::operator string_view const() const
```

Границы Ctags · строки 121–124

```
123 Возвращает sv_
```

<a id="sym-1622645"></a>

## boost::beast::to_string_view

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/core/string_type.hpp, строка 29 · function

```
string_view boost::beast::to_string_view(const S & s)
```

AST · строки 29–32

```
31 Возвращает string_view(s.data(), s.size())
```

<a id="sym-1622646"></a>

## boost::beast::http::basic_dynamic_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 58 · function

```
std::uint64_t boost::beast::http::basic_dynamic_body::size(value_type const & v)
```

Возвращает результат v.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает v.size()
```

<a id="sym-1622647"></a>

## boost::beast::http::basic_dynamic_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 77 · function

```
boost::beast::http::basic_dynamic_body::reader::reader(header<isRequest,Fields> &,value_type & b)
```

AST · строки 77–80

```
78 Инициализирует — : body_(b)
79 Пустое тело функции.
```

<a id="sym-1622648"></a>

## boost::beast::http::basic_dynamic_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 83 · function

```
void boost::beast::http::basic_dynamic_body::reader::init(boost::optional<std::uint64_t> const &,error_code & ec)
```

AST · строки 83–87

```
86 Записывает в ec значение {}
```

<a id="sym-1622649"></a>

## boost::beast::http::basic_dynamic_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 91 · function

```
std::size_t boost::beast::http::basic_dynamic_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 91–111

```
94 Объявляет — auto const n = buffer_bytes(buffers);
95 Если (beast::detail::sum_exceeds(body_.size(), n, body_.max_size()))
97   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::buffer_overflow)
98   Возвращает 0
100 Объявляет — auto const mb = beast::detail::dynamic_buffer_prepare( body_, (std::min)(n, body_.max_size() - body_.size()), ec, error::buffer_overflow);
105 Если (ec)
106   Возвращает 0
107 Объявляет — auto const bytes_transferred = net::buffer_copy(*mb, buffers);
109 Вызывает body_.commit(bytes_transferred)
110 Возвращает bytes_transferred
```

<a id="sym-1622650"></a>

## boost::beast::http::basic_dynamic_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 114 · function

```
void boost::beast::http::basic_dynamic_body::reader::finish(error_code & ec)
```

AST · строки 114–117

```
116 Записывает в ec значение {}
```

<a id="sym-1622651"></a>

## boost::beast::http::basic_dynamic_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 138 · function

```
boost::beast::http::basic_dynamic_body::writer::writer(header<isRequest,Fields> const &,value_type const & b)
```

AST · строки 138–141

```
139 Инициализирует — : body_(b)
140 Пустое тело функции.
```

<a id="sym-1622652"></a>

## boost::beast::http::basic_dynamic_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 144 · function

```
void boost::beast::http::basic_dynamic_body::writer::init(error_code & ec)
```

AST · строки 144–147

```
146 Записывает в ec значение {}
```

<a id="sym-1622653"></a>

## boost::beast::http::basic_dynamic_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_dynamic_body.hpp, строка 150 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::basic_dynamic_body::writer::get(error_code & ec)
```

AST · строки 150–154

```
152 Записывает в ec значение {}
153 Возвращает {{body_.data(), false}}
```

<a id="sym-1622654"></a>

## boost::beast::http::basic_file_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 70 · prototype

```
std::uint64_t boost::beast::http::basic_file_body::size(value_type const & body)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622670) · [вариант 2](symbols-1624.md#sym-1623221)

<a id="sym-1622655"></a>

## boost::beast::http::basic_file_body::value_type::~value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 107 · prototype

```
boost::beast::http::basic_file_body::value_type::~value_type()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622656"></a>

## boost::beast::http::basic_file_body::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 110 · prototype

```
boost::beast::http::basic_file_body::value_type::value_type()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622657"></a>

## boost::beast::http::basic_file_body::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 113 · prototype

```
boost::beast::http::basic_file_body::value_type::value_type(value_type && other)
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622658"></a>

## boost::beast::http::basic_file_body::value_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 116 · prototype

```
value_type & boost::beast::http::basic_file_body::value_type::operator =(value_type && other)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622659"></a>

## boost::beast::http::basic_file_body::value_type::file

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 119 · function

```
File & boost::beast::http::basic_file_body::value_type::file()
```

Границы Ctags · строки 119–122

```
121 Возвращает file_
```

<a id="sym-1622660"></a>

## boost::beast::http::basic_file_body::value_type::is_open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 126 · function

```
bool boost::beast::http::basic_file_body::value_type::is_open() const
```

Возвращает результат file_.is_open без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает file_.is_open()
```

<a id="sym-1622661"></a>

## boost::beast::http::basic_file_body::value_type::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 133 · function

```
std::uint64_t boost::beast::http::basic_file_body::value_type::size() const
```

AST · строки 133–136

```
135 Возвращает file_size_
```

<a id="sym-1622662"></a>

## boost::beast::http::basic_file_body::value_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 140 · prototype

```
void boost::beast::http::basic_file_body::value_type::close()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622666) · [вариант 2](symbols-1624.md#sym-1623222)

Употребления имени в той же области · [строка 205](symbols-1623.md#sym-1622667) · [строка 262](symbols-1624.md#sym-1623223) · [строка 286](symbols-1624.md#sym-1623224)

<a id="sym-1622663"></a>

## boost::beast::http::basic_file_body::value_type::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 151 · prototype

```
void boost::beast::http::basic_file_body::value_type::open(char const * path,file_mode mode,error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622667) · [вариант 2](symbols-1624.md#sym-1623223)

<a id="sym-1622664"></a>

## boost::beast::http::basic_file_body::value_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 164 · prototype

```
void boost::beast::http::basic_file_body::value_type::reset(File && file,error_code & ec)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622668)

<a id="sym-1622665"></a>

## boost::beast::http::basic_file_body::value_type::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 177 · prototype

```
void boost::beast::http::basic_file_body::value_type::seek(std::uint64_t offset,error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622669) · [вариант 2](symbols-1624.md#sym-1623225)

<a id="sym-1622666"></a>

## boost::beast::http::basic_file_body::value_type::close

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 184 · function

```
void boost::beast::http::basic_file_body::value_type::close()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 184–188

```
186 Объявляет — error_code ignored;
187 Вызывает file_.close(ignored)
```

<a id="sym-1622667"></a>

## boost::beast::http::basic_file_body::value_type::open

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 194 · function

```
void boost::beast::http::basic_file_body::value_type::open(char const * path,file_mode mode,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 194–208

```
197 Вызывает file_.open(path, mode, ec)
198 Если (ec)
199   Завершает вызов без значения
202 Записывает в file_size_ значение file_.size(ec)
203 Если (ec)
205   Вызывает close()
206   Завершает вызов без значения
```

<a id="sym-1622668"></a>

## boost::beast::http::basic_file_body::value_type::reset

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 214 · function

```
void boost::beast::http::basic_file_body::value_type::reset(File && file,error_code & ec)
```

AST · строки 214–232

```
217 Если (file_.is_open())
219   Объявляет — error_code ignored;
220   Вызывает file_.close(ignored)
224 Записывает в file_ значение std::move(file)
227 Записывает в file_size_ значение file_.size(ec)
230 Если (!ec)
231   Обновляет file_size_ операцией -= с file_.pos(ec)
```

<a id="sym-1622669"></a>

## boost::beast::http::basic_file_body::value_type::seek

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 238 · function

```
void boost::beast::http::basic_file_body::value_type::seek(std::uint64_t offset,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 238–248

```
240 Вызывает file_.seek(offset, ec)
242 Если (!ec)
243   Записывает в file_size_ значение file_.size(ec)
246 Если (!ec)
247   Обновляет file_size_ операцией -= с file_.pos(ec)
```

<a id="sym-1622670"></a>

## boost::beast::http::basic_file_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 255 · function

```
std::uint64_t boost::beast::http::basic_file_body::size(value_type const & body)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

Возвращает результат body.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–259

```
258 Возвращает body.size()
```

<a id="sym-1622671"></a>

## boost::beast::http::basic_file_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 308 · prototype

```
boost::beast::http::basic_file_body::writer::writer(header<isRequest,Fields> & h,value_type & b)
```

[Разбор связанной реализации](symbols-1623.md#sym-1622674)

Комментарий исходника

```
Constructor.

`h` holds the headers of the message we are
serializing, while `b` holds the body.

Note that the message is passed by non-const reference.
This is intentional, because reading from the file
changes its "current position" which counts makes the
operation logically not-const (although it is bitwise
const).

The BodyWriter concept allows the writer to choose
whether to take the message by const reference or
non-const reference. Depending on the choice, a
serializer constructed using that body type will
require the same const or non-const reference to
construct.

Readers which accept const messages usually allow
the same body to be serialized by multiple threads
concurrently, while readers accepting non-const
messages may only be serialized by one thread at
a time.
```

<a id="sym-1622672"></a>

## boost::beast::http::basic_file_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 317 · prototype

```
void boost::beast::http::basic_file_body::writer::init(error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622675) · [вариант 2](symbols-1624.md#sym-1623215)

<a id="sym-1622673"></a>

## boost::beast::http::basic_file_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 326 · prototype

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::basic_file_body::writer::get(error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622676) · [вариант 2](symbols-1624.md#sym-1623216)

<a id="sym-1622674"></a>

## boost::beast::http::basic_file_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 341 · function

```
boost::beast::http::basic_file_body::writer::writer(header<isRequest,Fields> & h,value_type & b)
```

AST · строки 341–351

```
342 Инициализирует — : body_(b)
344 Вызывает boost::ignore_unused(h)
347 Вызывает BOOST_ASSERT(body_.file_.is_open())
350 Записывает в remain_ значение body_.file_size_
```

<a id="sym-1622675"></a>

## boost::beast::http::basic_file_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 358 · function

```
void boost::beast::http::basic_file_body::writer::init(error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 358–366

```
365 Записывает в ec значение {}
```

<a id="sym-1622676"></a>

## boost::beast::http::basic_file_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 377 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::basic_file_body::writer::get(error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 377–430

```
382 Объявляет — auto const amount = remain_ > sizeof(buf_) ? sizeof(buf_) : static_cast<std::size_t>(remain_);
386 Если (amount == 0)
395   Записывает в ec значение {}
396   Возвращает boost::none
400 Объявляет — auto const nread = body_.file_.read(buf_, amount, ec);
401 Если (ec)
402   Возвращает boost::none
404 Если (nread == 0)
406   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::short_read)
407   Возвращает boost::none
411 Вызывает BOOST_ASSERT(nread != 0)
412 Вызывает BOOST_ASSERT(nread <= remain_)
415 Обновляет remain_ операцией -= с nread
425 Записывает в ec значение {}
426 Возвращает {{ const_buffers_type{buf_, nread}, // buffer to return. remain_ > 0 // `true` if there are more buffers. }}
```

<a id="sym-1622677"></a>

## boost::beast::http::basic_file_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 456 · prototype

```
boost::beast::http::basic_file_body::reader::reader(header<isRequest,Fields> & h,value_type & b)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622681) · [вариант 2](symbols-1624.md#sym-1623217)

<a id="sym-1622678"></a>

## boost::beast::http::basic_file_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 467 · prototype

```
void boost::beast::http::basic_file_body::reader::init(boost::optional<std::uint64_t> const &,error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622682) · [вариант 2](symbols-1624.md#sym-1623218)

<a id="sym-1622679"></a>

## boost::beast::http::basic_file_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 474 · prototype

```
std::size_t boost::beast::http::basic_file_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622683) · [вариант 2](symbols-1624.md#sym-1623219)

<a id="sym-1622680"></a>

## boost::beast::http::basic_file_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 485 · prototype

```
void boost::beast::http::basic_file_body::reader::finish(error_code & ec)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1623.md#sym-1622684) · [вариант 2](symbols-1624.md#sym-1623220)

<a id="sym-1622681"></a>

## boost::beast::http::basic_file_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 499 · function

```
boost::beast::http::basic_file_body::reader::reader(header<isRequest,Fields> & h,value_type & body)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 499–503

```
500 Инициализирует — : body_(body)
502 Вызывает boost::ignore_unused(h)
```

<a id="sym-1622682"></a>

## boost::beast::http::basic_file_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 509 · function

```
void boost::beast::http::basic_file_body::reader::init(boost::optional<std::uint64_t> const & content_length,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 509–527

```
514 Вызывает BOOST_ASSERT(body_.file_.is_open())
519 Вызывает boost::ignore_unused(content_length)
526 Записывает в ec значение {}
```

<a id="sym-1622683"></a>

## boost::beast::http::basic_file_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 536 · function

```
std::size_t boost::beast::http::basic_file_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 536–560

```
540 Объявляет — std::size_t nwritten = 0;
544 Цикл — for(auto it = net::buffer_sequence_begin(buffers); it != net::buffer_sequence_end(buffers); ++it)
548   Объявляет — net::const_buffer buffer = *it;
549   Обновляет nwritten операцией += с body_.file_.write( buffer.data(), buffer.size(), ec)
551   Если (ec)
552     Возвращает nwritten
557 Записывает в ec значение {}
559 Возвращает nwritten
```

<a id="sym-1622684"></a>

## boost::beast::http::basic_file_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 567 · function

```
void boost::beast::http::basic_file_body::reader::finish(error_code & ec)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef BOOST_BEAST_HTTP_BASIC_FILE_BODY_HPP
```

AST · строки 567–572

```
571 Записывает в ec значение {}
```

<a id="sym-1622685"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_file_body.hpp, строка 580 · prototype

```
std::ostream & boost::beast::http::operator <<(std::ostream &,message<isRequest,basic_file_body<File>,Fields> const &)
```

Явное объявление · строки 580–580

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622686"></a>

## boost::beast::http::basic_parser::default_body_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 115 · function

```
std::uint64_t boost::beast::http::basic_parser::default_body_limit(std::true_type)
```

AST · строки 115–119

```
118 Возвращает 1 * 1024 * 1024
```

<a id="sym-1622687"></a>

## boost::beast::http::basic_parser::default_body_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 123 · function

```
std::uint64_t boost::beast::http::basic_parser::default_body_limit(std::false_type)
```

AST · строки 123–127

```
126 Возвращает 8 * 1024 * 1024
```

<a id="sym-1622688"></a>

## boost::beast::http::basic_parser::basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 138 · prototype

```
boost::beast::http::basic_parser::basic_parser()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622689"></a>

## boost::beast::http::basic_parser::basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 147 · prototype

```
boost::beast::http::basic_parser::basic_parser(basic_parser &&)
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622690"></a>

## boost::beast::http::basic_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 150 · prototype

```
basic_parser & boost::beast::http::basic_parser::operator =(basic_parser &&)
```

Явное объявление · строки 150–150

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1622691"></a>

## boost::beast::http::basic_parser::~basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 158 · prototype

```
boost::beast::http::basic_parser::~basic_parser()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622692"></a>

## boost::beast::http::basic_parser::basic_parser

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 161 · prototype

```
boost::beast::http::basic_parser::basic_parser(basic_parser const &)
```

Явное объявление · строки 161–161

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622693"></a>

## boost::beast::http::basic_parser::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 164 · prototype

```
basic_parser & boost::beast::http::basic_parser::operator =(basic_parser const &)
```

Явное объявление · строки 164–164

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622694"></a>

## boost::beast::http::basic_parser::got_some

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 168 · function

```
bool boost::beast::http::basic_parser::got_some() const
```

Результат определяет оператор != для левого операнда state_ и правого операнда state::nothing_yet.

AST · строки 168–171

```
170 Возвращает state_ != state::nothing_yet
```

<a id="sym-1622695"></a>

## boost::beast::http::basic_parser::is_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 186 · function

```
bool boost::beast::http::basic_parser::is_done() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда state::complete.

AST · строки 186–189

```
188 Возвращает state_ == state::complete
```

<a id="sym-1622696"></a>

## boost::beast::http::basic_parser::is_header_done

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 194 · function

```
bool boost::beast::http::basic_parser::is_header_done() const
```

Результат определяет оператор > для левого операнда state_ и правого операнда state::fields.

AST · строки 194–197

```
196 Возвращает state_ > state::fields
```

<a id="sym-1622697"></a>

## boost::beast::http::basic_parser::upgrade

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 205 · function

```
bool boost::beast::http::basic_parser::upgrade() const
```

AST · строки 205–208

```
207 Возвращает (f_ & flagConnectionUpgrade) != 0
```

<a id="sym-1622698"></a>

## boost::beast::http::basic_parser::chunked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 216 · function

```
bool boost::beast::http::basic_parser::chunked() const
```

AST · строки 216–219

```
218 Возвращает (f_ & flagChunked) != 0
```

<a id="sym-1622699"></a>

## boost::beast::http::basic_parser::keep_alive

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 230 · prototype

```
bool boost::beast::http::basic_parser::keep_alive() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623023)

<a id="sym-1622700"></a>

## boost::beast::http::basic_parser::content_length

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 238 · prototype

```
boost::optional<std::uint64_t> boost::beast::http::basic_parser::content_length() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623024)

<a id="sym-1622701"></a>

## boost::beast::http::basic_parser::content_length_remaining

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 250 · prototype

```
boost::optional<std::uint64_t> boost::beast::http::basic_parser::content_length_remaining() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623025)

<a id="sym-1622702"></a>

## boost::beast::http::basic_parser::need_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 261 · function

```
bool boost::beast::http::basic_parser::need_eof() const
```

AST · строки 261–264

```
263 Возвращает (f_ & flagNeedEOF) != 0
```

<a id="sym-1622703"></a>

## boost::beast::http::basic_parser::body_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 299 · function

```
void boost::beast::http::basic_parser::body_limit(boost::optional<std::uint64_t> v)
```

Выполняет присваивание body_limit_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в body_limit_ значение v
```

<a id="sym-1622704"></a>

## boost::beast::http::basic_parser::header_limit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 317 · function

```
void boost::beast::http::basic_parser::header_limit(std::uint32_t v)
```

Выполняет присваивание header_limit_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в header_limit_ значение v
```

<a id="sym-1622705"></a>

## boost::beast::http::basic_parser::eager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 324 · function

```
bool boost::beast::http::basic_parser::eager() const
```

AST · строки 324–327

```
326 Возвращает (f_ & flagEager) != 0
```

<a id="sym-1622706"></a>

## boost::beast::http::basic_parser::eager

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 346 · function

```
void boost::beast::http::basic_parser::eager(bool v)
```

AST · строки 346–352

```
348 Если (v)
349   Обновляет f_ операцией |= с flagEager
350 Иначе
351   Обновляет f_ операцией &= с ~flagEager
```

<a id="sym-1622707"></a>

## boost::beast::http::basic_parser::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 356 · function

```
bool boost::beast::http::basic_parser::skip() const
```

AST · строки 356–359

```
358 Возвращает (f_ & flagSkipBody) != 0
```

<a id="sym-1622708"></a>

## boost::beast::http::basic_parser::skip

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 377 · prototype

```
void boost::beast::http::basic_parser::skip(bool v)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623026)

<a id="sym-1622709"></a>

## boost::beast::http::basic_parser::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 413 · prototype

```
std::size_t boost::beast::http::basic_parser::put(ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623020)

<a id="sym-1622710"></a>

## boost::beast::http::basic_parser::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 417 · prototype

```
std::size_t boost::beast::http::basic_parser::put(net::const_buffer buffer,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623027)

<a id="sym-1622711"></a>

## boost::beast::http::basic_parser::put_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 438 · prototype

```
void boost::beast::http::basic_parser::put_eof(error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623028)

<a id="sym-1622712"></a>

## boost::beast::http::basic_parser::on_request_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 462 · prototype

```
void boost::beast::http::basic_parser::on_request_impl(verb method,string_view method_str,string_view target,int version,error_code & ec)
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622713"></a>

## boost::beast::http::basic_parser::on_response_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 489 · prototype

```
void boost::beast::http::basic_parser::on_response_impl(int code,string_view reason,int version,error_code & ec)
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622714"></a>

## boost::beast::http::basic_parser::on_field_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 513 · prototype

```
void boost::beast::http::basic_parser::on_field_impl(field name,string_view name_string,string_view value,error_code & ec)
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622715"></a>

## boost::beast::http::basic_parser::on_header_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 529 · prototype

```
void boost::beast::http::basic_parser::on_header_impl(error_code & ec)
```

Явное объявление · строки 529–529

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622716"></a>

## boost::beast::http::basic_parser::on_body_init_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 545 · prototype

```
void boost::beast::http::basic_parser::on_body_init_impl(boost::optional<std::uint64_t> const & content_length,error_code & ec)
```

Явное объявление · строки 545–545

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622717"></a>

## boost::beast::http::basic_parser::on_body_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 565 · prototype

```
std::size_t boost::beast::http::basic_parser::on_body_impl(string_view body,error_code & ec)
```

Явное объявление · строки 565–565

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622718"></a>

## boost::beast::http::basic_parser::on_chunk_header_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 584 · prototype

```
void boost::beast::http::basic_parser::on_chunk_header_impl(std::uint64_t size,string_view extensions,error_code & ec)
```

Явное объявление · строки 584–584

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622719"></a>

## boost::beast::http::basic_parser::on_chunk_body_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 613 · prototype

```
std::size_t boost::beast::http::basic_parser::on_chunk_body_impl(std::uint64_t remain,string_view body,error_code & ec)
```

Явное объявление · строки 613–613

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622720"></a>

## boost::beast::http::basic_parser::on_finish_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 628 · prototype

```
void boost::beast::http::basic_parser::on_finish_impl(error_code & ec)
```

Явное объявление · строки 628–628

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622721"></a>

## boost::beast::http::basic_parser::content_length_unchecked

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 633 · prototype

```
boost::optional<std::uint64_t> boost::beast::http::basic_parser::content_length_unchecked() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623021)

<a id="sym-1622722"></a>

## boost::beast::http::basic_parser::put_from_stack

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 637 · prototype

```
std::size_t boost::beast::http::basic_parser::put_from_stack(std::size_t size,ConstBufferSequence const & buffers,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623022)

<a id="sym-1622723"></a>

## boost::beast::http::basic_parser::inner_parse_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 643 · prototype

```
void boost::beast::http::basic_parser::inner_parse_start_line(char const * & p,char const * last,error_code & ec,std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623029)

<a id="sym-1622724"></a>

## boost::beast::http::basic_parser::inner_parse_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 648 · prototype

```
void boost::beast::http::basic_parser::inner_parse_start_line(char const * & p,char const * last,error_code & ec,std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623030)

<a id="sym-1622725"></a>

## boost::beast::http::basic_parser::parse_start_line

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 653 · prototype

```
void boost::beast::http::basic_parser::parse_start_line(char const * & p,std::size_t n,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623031)

<a id="sym-1622726"></a>

## boost::beast::http::basic_parser::inner_parse_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 658 · prototype

```
void boost::beast::http::basic_parser::inner_parse_fields(char const * & p,char const * last,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623032)

<a id="sym-1622727"></a>

## boost::beast::http::basic_parser::parse_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 663 · prototype

```
void boost::beast::http::basic_parser::parse_fields(char const * & p,std::size_t n,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623033)

<a id="sym-1622728"></a>

## boost::beast::http::basic_parser::finish_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 668 · prototype

```
void boost::beast::http::basic_parser::finish_header(error_code & ec,std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623034)

<a id="sym-1622729"></a>

## boost::beast::http::basic_parser::finish_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 672 · prototype

```
void boost::beast::http::basic_parser::finish_header(error_code & ec,std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623035)

<a id="sym-1622730"></a>

## boost::beast::http::basic_parser::parse_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 676 · prototype

```
void boost::beast::http::basic_parser::parse_body(char const * & p,std::size_t n,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623036)

<a id="sym-1622731"></a>

## boost::beast::http::basic_parser::parse_body_to_eof

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 680 · prototype

```
void boost::beast::http::basic_parser::parse_body_to_eof(char const * & p,std::size_t n,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623037)

<a id="sym-1622732"></a>

## boost::beast::http::basic_parser::parse_chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 684 · prototype

```
void boost::beast::http::basic_parser::parse_chunk_header(char const * & p,std::size_t n,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623038)

<a id="sym-1622733"></a>

## boost::beast::http::basic_parser::parse_chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 688 · prototype

```
void boost::beast::http::basic_parser::parse_chunk_body(char const * & p,std::size_t n,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623039)

<a id="sym-1622734"></a>

## boost::beast::http::basic_parser::do_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/basic_parser.hpp, строка 692 · prototype

```
void boost::beast::http::basic_parser::do_field(field f,string_view value,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623040)

<a id="sym-1622735"></a>

## boost::beast::http::buffer_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 111 · function

```
boost::beast::http::buffer_body::reader::reader(header<isRequest,Fields> &,value_type & b)
```

AST · строки 111–114

```
112 Инициализирует — : body_(b)
113 Пустое тело функции.
```

<a id="sym-1622736"></a>

## boost::beast::http::buffer_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 117 · function

```
void boost::beast::http::buffer_body::reader::init(boost::optional<std::uint64_t> const &,error_code & ec)
```

AST · строки 117–120

```
119 Записывает в ec значение {}
```

<a id="sym-1622737"></a>

## boost::beast::http::buffer_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 124 · function

```
std::size_t boost::beast::http::buffer_body::reader::put(ConstBufferSequence const & buffers,error_code & ec)
```

AST · строки 124–145

```
127 Если (! body_.data)
129   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffer)
130   Возвращает 0
132 Объявляет — auto const bytes_transferred = net::buffer_copy(net::buffer( body_.data, body_.size), buffers);
135 Записывает в body_.data значение static_cast<char*>( body_.data) + bytes_transferred
137 Обновляет body_.size операцией -= с bytes_transferred
138 Если (bytes_transferred == buffer_bytes(buffers))
139   Записывает в ec значение {}
140 Иначе
142   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffer)
144 Возвращает bytes_transferred
```

<a id="sym-1622738"></a>

## boost::beast::http::buffer_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 148 · function

```
void boost::beast::http::buffer_body::reader::finish(error_code & ec)
```

AST · строки 148–151

```
150 Записывает в ec значение {}
```

<a id="sym-1622739"></a>

## boost::beast::http::buffer_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 173 · function

```
boost::beast::http::buffer_body::writer::writer(header<isRequest,Fields> const &,value_type const & b)
```

AST · строки 173–176

```
174 Инициализирует — : body_(b)
175 Пустое тело функции.
```

<a id="sym-1622740"></a>

## boost::beast::http::buffer_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 179 · function

```
void boost::beast::http::buffer_body::writer::init(error_code & ec)
```

AST · строки 179–182

```
181 Записывает в ec значение {}
```

<a id="sym-1622741"></a>

## boost::beast::http::buffer_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 186 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::buffer_body::writer::get(error_code & ec)
```

AST · строки 186–215

```
188 Если (toggle_)
190   Если (body_.more)
192     Записывает в toggle_ значение false
193     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffer)
195   Иначе
197     Записывает в ec значение {}
199   Возвращает boost::none
201 Если (body_.data)
203   Записывает в ec значение {}
204   Записывает в toggle_ значение true
205   Возвращает {{const_buffers_type{ body_.data, body_.size}, body_.more}}
208 Если (body_.more)
210   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_buffer)
212 Иначе
213   Записывает в ec значение {}
214 Возвращает boost::none
```

<a id="sym-1622742"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/buffer_body.hpp, строка 224 · prototype

```
std::ostream & boost::beast::http::operator <<(std::ostream & os,message<isRequest,buffer_body,Fields> const & msg)
```

Явное объявление · строки 224–224

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622743"></a>

## boost::beast::http::chunk_crlf::chunk_crlf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 43 · prototype

```
boost::beast::http::chunk_crlf::chunk_crlf()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622744"></a>

## boost::beast::http::chunk_crlf::chunk_crlf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 58 · prototype

```
boost::beast::http::chunk_crlf::chunk_crlf(chunk_crlf const &)
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622745"></a>

## boost::beast::http::chunk_crlf::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 62 · function

```
const_iterator boost::beast::http::chunk_crlf::begin() const
```

AST · строки 62–66

```
64 Объявляет — static net::const_buffer const cb{"\r\n", 2};
65 Возвращает &cb
```

<a id="sym-1622746"></a>

## boost::beast::http::chunk_crlf::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 70 · function

```
const_iterator boost::beast::http::chunk_crlf::end() const
```

AST · строки 70–73

```
72 Возвращает begin() + 1
```

<a id="sym-1622747"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 130 · prototype

```
boost::beast::http::chunk_header::chunk_header(std::size_t size)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623044)

<a id="sym-1622748"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 155 · prototype

```
boost::beast::http::chunk_header::chunk_header(std::size_t size,string_view extensions)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623045)

Комментарий исходника

```
Constructor

This constructs a buffer sequence representing a
@em chunked-body size and terminating CRLF (`"\r\n"`)
with provided chunk extensions.

@param size The size of the chunk body that follows.
The value must be greater than zero.

@param extensions The chunk extensions string. This
string must be formatted correctly as per rfc7230,
using this BNF syntax:
@code
chunk-ext       = *( ";" chunk-ext-name [ "=" chunk-ext-val ] )
chunk-ext-name  = token
chunk-ext-val   = token / quoted-string
@endcode
The data pointed to by this string view must remain
valid for the lifetime of any operations performed on
the object.

@see https://tools.ietf.org/html/rfc7230#section-4.1.1
```

<a id="sym-1622749"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 188 · prototype

```
boost::beast::http::chunk_header::chunk_header(std::size_t size,ChunkExtensions && extensions)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623046)

<a id="sym-1622750"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 224 · prototype

```
boost::beast::http::chunk_header::chunk_header(std::size_t size,ChunkExtensions && extensions,Allocator const & allocator)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623047)

<a id="sym-1622751"></a>

## boost::beast::http::chunk_header::chunk_header

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 246 · prototype

```
boost::beast::http::chunk_header::chunk_header(chunk_header const &)
```

Явное объявление · строки 246–246

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622752"></a>

## boost::beast::http::chunk_header::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 250 · function

```
const_iterator boost::beast::http::chunk_header::begin() const
```

Возвращает результат view_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает view_.begin()
```

<a id="sym-1622753"></a>

## boost::beast::http::chunk_header::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 257 · function

```
const_iterator boost::beast::http::chunk_header::end() const
```

Возвращает результат view_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает view_.end()
```

<a id="sym-1622754"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 314 · prototype

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623048)

<a id="sym-1622755"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 343 · prototype

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers,string_view extensions)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623049)

Комментарий исходника

```
Constructor

This constructs buffers representing a complete @em chunk
with the passed chunk extensions and having the size and
contents of the specified buffer sequence.

@param buffers A buffer sequence representing the chunk
body. Although the buffers object may be copied as necessary,
ownership of the underlying memory blocks is retained by the
caller, which must guarantee that they remain valid while this
object is in use.

@param extensions The chunk extensions string. This
string must be formatted correctly as per rfc7230,
using this BNF syntax:
@code
chunk-ext       = *( ";" chunk-ext-name [ "=" chunk-ext-val ] )
chunk-ext-name  = token
chunk-ext-val   = token / quoted-string
@endcode
The data pointed to by this string view must remain
valid for the lifetime of any operations performed on
the object.

@see https://tools.ietf.org/html/rfc7230#section-4.1.1
```

<a id="sym-1622756"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 379 · prototype

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers,ChunkExtensions && extensions)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623050)

<a id="sym-1622757"></a>

## boost::beast::http::chunk_body::chunk_body

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 418 · prototype

```
boost::beast::http::chunk_body::chunk_body(ConstBufferSequence const & buffers,ChunkExtensions && extensions,Allocator const & allocator)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623051)

<a id="sym-1622758"></a>

## boost::beast::http::chunk_body::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 441 · function

```
const_iterator boost::beast::http::chunk_body::begin() const
```

Возвращает результат view_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–444

```
443 Возвращает view_.begin()
```

<a id="sym-1622759"></a>

## boost::beast::http::chunk_body::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 448 · function

```
const_iterator boost::beast::http::chunk_body::end() const
```

Возвращает результат view_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 448–451

```
450 Возвращает view_.end()
```

<a id="sym-1622760"></a>

## boost::beast::http::chunk_last::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 476 · prototype

```
buffers_type boost::beast::http::chunk_last::prepare(Trailer const & trailer,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623052)

<a id="sym-1622761"></a>

## boost::beast::http::chunk_last::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 479 · prototype

```
buffers_type boost::beast::http::chunk_last::prepare(Trailer const & trailer,std::true_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623053)

<a id="sym-1622762"></a>

## boost::beast::http::chunk_last::prepare

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 482 · prototype

```
buffers_type boost::beast::http::chunk_last::prepare(Trailer const & trailer,std::false_type)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623054)

<a id="sym-1622763"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 492 · prototype

```
boost::beast::http::chunk_last::chunk_last()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623055)

Комментарий исходника

```
Constructor

The last chunk will have an empty trailer
```

<a id="sym-1622764"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 504 · prototype

```
boost::beast::http::chunk_last::chunk_last(Trailer const & trailer)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623056)

<a id="sym-1622765"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 516 · prototype

```
boost::beast::http::chunk_last::chunk_last(Trailer const & trailer,Allocator const & allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622766"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 521 · prototype

```
boost::beast::http::chunk_last::chunk_last(DeducedTrailer const & trailer,Allocator const & allocator)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623057)

<a id="sym-1622767"></a>

## boost::beast::http::chunk_last::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 528 · prototype

```
boost::beast::http::chunk_last::chunk_last(chunk_last const &)
```

Явное объявление · строки 528–528

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622768"></a>

## boost::beast::http::chunk_last::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 548 · function

```
const_iterator boost::beast::http::chunk_last::begin() const
```

Возвращает результат view_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 548–551

```
550 Возвращает view_.begin()
```

<a id="sym-1622769"></a>

## boost::beast::http::chunk_last::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 555 · function

```
const_iterator boost::beast::http::chunk_last::end() const
```

Возвращает результат view_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает view_.end()
```

<a id="sym-1622770"></a>

## boost::beast::http::basic_chunk_extensions::do_parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 582 · prototype

```
FwdIt boost::beast::http::basic_chunk_extensions::do_parse(FwdIt it,FwdIt last,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623073)

<a id="sym-1622771"></a>

## boost::beast::http::basic_chunk_extensions::do_insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 585 · prototype

```
void boost::beast::http::basic_chunk_extensions::do_insert(string_view name,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623077)

<a id="sym-1622772"></a>

## boost::beast::http::basic_chunk_extensions::basic_chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 599 · prototype

```
boost::beast::http::basic_chunk_extensions::basic_chunk_extensions()
```

Явное объявление · строки 599–599

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622773"></a>

## boost::beast::http::basic_chunk_extensions::basic_chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 602 · prototype

```
boost::beast::http::basic_chunk_extensions::basic_chunk_extensions(basic_chunk_extensions &&)
```

Явное объявление · строки 602–602

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622774"></a>

## boost::beast::http::basic_chunk_extensions::basic_chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 605 · prototype

```
boost::beast::http::basic_chunk_extensions::basic_chunk_extensions(basic_chunk_extensions const &)
```

Явное объявление · строки 605–605

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622775"></a>

## boost::beast::http::basic_chunk_extensions::basic_chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 612 · function

```
boost::beast::http::basic_chunk_extensions::basic_chunk_extensions(Allocator const & allocator)
```

AST · строки 612–615

```
613 Инициализирует — : s_(allocator)
614 Пустое тело функции.
```

<a id="sym-1622776"></a>

## boost::beast::http::basic_chunk_extensions::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 623 · function

```
void boost::beast::http::basic_chunk_extensions::clear()
```

Передаёт управление s_.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 623–626

```
625 Вызывает s_.clear()
```

<a id="sym-1622777"></a>

## boost::beast::http::basic_chunk_extensions::parse

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 633 · prototype

```
void boost::beast::http::basic_chunk_extensions::parse(string_view s,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623078)

<a id="sym-1622778"></a>

## boost::beast::http::basic_chunk_extensions::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 640 · prototype

```
void boost::beast::http::basic_chunk_extensions::insert(string_view name)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623079)

<a id="sym-1622779"></a>

## boost::beast::http::basic_chunk_extensions::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 650 · prototype

```
void boost::beast::http::basic_chunk_extensions::insert(string_view name,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623080)

<a id="sym-1622780"></a>

## boost::beast::http::basic_chunk_extensions::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 654 · function

```
string_view boost::beast::http::basic_chunk_extensions::str() const
```

AST · строки 654–657

```
656 Возвращает s_
```

<a id="sym-1622781"></a>

## boost::beast::http::basic_chunk_extensions::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 660 · prototype

```
const_iterator boost::beast::http::basic_chunk_extensions::begin() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623081)

<a id="sym-1622782"></a>

## boost::beast::http::basic_chunk_extensions::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 663 · prototype

```
const_iterator boost::beast::http::basic_chunk_extensions::end() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623082)

<a id="sym-1622783"></a>

## boost::beast::http::make_chunk

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 687 · function

```
chunk_body<ConstBufferSequence> boost::beast::http::make_chunk(ConstBufferSequence const & buffers,Args &&...args)
```

AST · строки 687–694

```
692 Возвращает chunk_body<ConstBufferSequence>( buffers, std::forward<Args>(args)...)
```

<a id="sym-1622784"></a>

## boost::beast::http::make_chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 703 · function

```
chunk_last<chunk_crlf> boost::beast::http::make_chunk_last()
```

AST · строки 703–706

```
705 Возвращает chunk_last<chunk_crlf>{}
```

<a id="sym-1622785"></a>

## boost::beast::http::make_chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/chunk_encode.hpp, строка 723 · function

```
chunk_last<Trailer> boost::beast::http::make_chunk_last(Trailer const & trailer,Args &&...args)
```

AST · строки 723–729

```
727 Возвращает chunk_last<Trailer>{ trailer, std::forward<Args>(args)...}
```

<a id="sym-1622786"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 61 · prototype

```
boost::beast::http::detail::basic_parsed_list::const_iterator::const_iterator()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622787"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::operator ==

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 64 · function

```
bool boost::beast::http::detail::basic_parsed_list::const_iterator::operator ==(const_iterator const & other) const
```

AST · строки 64–70

```
67 Возвращает other.list_ == list_ && other.it_ == it_
```

<a id="sym-1622788"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::operator !=

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 73 · function

```
bool boost::beast::http::detail::basic_parsed_list::const_iterator::operator !=(const_iterator const & other) const
```

AST · строки 73–77

```
76 Возвращает ! (*this == other)
```

<a id="sym-1622789"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::operator *

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 80 · function

```
reference boost::beast::http::detail::basic_parsed_list::const_iterator::operator *() const
```

AST · строки 80–83

```
82 Возвращает v_
```

<a id="sym-1622790"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 86 · function

```
const_iterator & boost::beast::http::detail::basic_parsed_list::const_iterator::operator ++()
```

AST · строки 86–90

```
88 Вызывает increment()
89 Возвращает *this
```

<a id="sym-1622791"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::operator ++

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 93 · function

```
const_iterator boost::beast::http::detail::basic_parsed_list::const_iterator::operator ++(int)
```

AST · строки 93–98

```
95 Объявляет — auto temp = *this;
96 Операция — ++(*this)
97 Возвращает temp
```

<a id="sym-1622792"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::error

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 101 · function

```
bool boost::beast::http::detail::basic_parsed_list::const_iterator::error() const
```

AST · строки 101–104

```
103 Возвращает error_
```

<a id="sym-1622793"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::const_iterator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 109 · function

```
boost::beast::http::detail::basic_parsed_list::const_iterator::const_iterator(basic_parsed_list const & list,bool at_end)
```

AST · строки 109–117

```
111 Инициализирует — : list_(&list) , it_(at_end ? nullptr : list.s_.data())
115 Если (! at_end)
116   Вызывает increment()
```

<a id="sym-1622794"></a>

## boost::beast::http::detail::basic_parsed_list::const_iterator::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 120 · function

```
void boost::beast::http::detail::basic_parsed_list::const_iterator::increment()
```

AST · строки 120–128

```
122 Если (! this->get()( v_, it_, list_->s_))
125   Записывает в it_ значение nullptr
126   Записывает в error_ значение true
```

<a id="sym-1622795"></a>

## boost::beast::http::detail::basic_parsed_list::basic_parsed_list

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 133 · function

```
boost::beast::http::detail::basic_parsed_list::basic_parsed_list(string_view s)
```

AST · строки 133–136

```
134 Инициализирует — : s_(s)
135 Пустое тело функции.
```

<a id="sym-1622796"></a>

## boost::beast::http::detail::basic_parsed_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 139 · prototype

```
const_iterator boost::beast::http::detail::basic_parsed_list::begin() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622800)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1622797"></a>

## boost::beast::http::detail::basic_parsed_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 142 · prototype

```
const_iterator boost::beast::http::detail::basic_parsed_list::end() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622801)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1622798"></a>

## boost::beast::http::detail::basic_parsed_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 145 · prototype

```
const_iterator boost::beast::http::detail::basic_parsed_list::cbegin() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622802)

Комментарий исходника

```
Return a const iterator to the beginning of the list
```

<a id="sym-1622799"></a>

## boost::beast::http::detail::basic_parsed_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 148 · prototype

```
const_iterator boost::beast::http::detail::basic_parsed_list::cend() const
```

[Разбор связанной реализации](symbols-1623.md#sym-1622803)

Комментарий исходника

```
Return a const iterator to the end of the list
```

<a id="sym-1622800"></a>

## boost::beast::http::detail::basic_parsed_list::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 155 · function

```
const_iterator boost::beast::http::detail::basic_parsed_list::begin() const
```

AST · строки 155–159

```
158 Возвращает const_iterator{*this, false}
```

<a id="sym-1622801"></a>

## boost::beast::http::detail::basic_parsed_list::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 165 · function

```
const_iterator boost::beast::http::detail::basic_parsed_list::end() const
```

AST · строки 165–169

```
168 Возвращает const_iterator{*this, true}
```

<a id="sym-1622802"></a>

## boost::beast::http::detail::basic_parsed_list::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 175 · function

```
const_iterator boost::beast::http::detail::basic_parsed_list::cbegin() const
```

AST · строки 175–179

```
178 Возвращает const_iterator{*this, false}
```

<a id="sym-1622803"></a>

## boost::beast::http::detail::basic_parsed_list::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parsed_list.hpp, строка 185 · function

```
const_iterator boost::beast::http::detail::basic_parsed_list::cend() const
```

AST · строки 185–189

```
188 Возвращает const_iterator{*this, true}
```

<a id="sym-1622804"></a>

## boost::beast::http::detail::basic_parser_base::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 53 · function

```
bool boost::beast::http::detail::basic_parser_base::is_digit(char c)
```

AST · строки 53–56

```
55 Возвращает static_cast<unsigned char>(c-'0') < 10
```

<a id="sym-1622805"></a>

## boost::beast::http::detail::basic_parser_base::is_print

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 60 · function

```
bool boost::beast::http::detail::basic_parser_base::is_print(char c)
```

AST · строки 60–63

```
62 Возвращает static_cast<unsigned char>(c-32) < 95
```

<a id="sym-1622806"></a>

## boost::beast::http::detail::basic_parser_base::trim_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 68 · prototype

```
BOOST_BEAST_DECL char const * boost::beast::http::detail::basic_parser_base::trim_front(char const * it,char const * end)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622807"></a>

## boost::beast::http::detail::basic_parser_base::trim_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 73 · prototype

```
BOOST_BEAST_DECL char const * boost::beast::http::detail::basic_parser_base::trim_back(char const * it,char const * first)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622808"></a>

## boost::beast::http::detail::basic_parser_base::make_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 78 · function

```
string_view boost::beast::http::detail::basic_parser_base::make_string(char const * first,char const * last)
```

AST · строки 78–82

```
80 Возвращает {first, static_cast< std::size_t>(last - first)}
```

<a id="sym-1622809"></a>

## boost::beast::http::detail::basic_parser_base::is_pathchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 89 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::basic_parser_base::is_pathchar(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622810"></a>

## boost::beast::http::detail::basic_parser_base::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 94 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::basic_parser_base::unhex(unsigned char & d,char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622811"></a>

## boost::beast::http::detail::basic_parser_base::find_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 99 · prototype

```
BOOST_BEAST_DECL std::pair<char const *,bool> boost::beast::http::detail::basic_parser_base::find_fast(char const * buf,char const * buf_end,char const * ranges,size_t ranges_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622812"></a>

## boost::beast::http::detail::basic_parser_base::find_eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 108 · prototype

```
BOOST_BEAST_DECL char const * boost::beast::http::detail::basic_parser_base::find_eol(char const * it,char const * last,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622813"></a>

## boost::beast::http::detail::basic_parser_base::parse_token_to_eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 117 · prototype

```
BOOST_BEAST_DECL char const * boost::beast::http::detail::basic_parser_base::parse_token_to_eol(char const * p,char const * last,char const * & token_last,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622814"></a>

## boost::beast::http::detail::basic_parser_base::parse_dec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 126 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::basic_parser_base::parse_dec(string_view s,std::uint64_t & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622815"></a>

## boost::beast::http::detail::basic_parser_base::parse_hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 131 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::basic_parser_base::parse_hex(char const * & it,std::uint64_t & v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622816"></a>

## boost::beast::http::detail::basic_parser_base::parse_crlf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 136 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::basic_parser_base::parse_crlf(char const * & it)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622817"></a>

## boost::beast::http::detail::basic_parser_base::parse_method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 141 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_method(char const * & it,char const * last,string_view & result,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622818"></a>

## boost::beast::http::detail::basic_parser_base::parse_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 148 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_target(char const * & it,char const * last,string_view & result,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622819"></a>

## boost::beast::http::detail::basic_parser_base::parse_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 155 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_version(char const * & it,char const * last,int & result,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622820"></a>

## boost::beast::http::detail::basic_parser_base::parse_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 162 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_status(char const * & it,char const * last,unsigned short & result,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622821"></a>

## boost::beast::http::detail::basic_parser_base::parse_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 169 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_reason(char const * & it,char const * last,string_view & result,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622822"></a>

## boost::beast::http::detail::basic_parser_base::parse_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 176 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_field(char const * & p,char const * last,string_view & name,string_view & value,beast::detail::char_buffer<max_obs_fold> & buf,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622823"></a>

## boost::beast::http::detail::basic_parser_base::parse_chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.hpp, строка 187 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::basic_parser_base::parse_chunk_extensions(char const * & it,char const * last,error_code & ec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622824"></a>

## boost::beast::http::detail::basic_parser_base::trim_front

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 23 · function

```
char const * boost::beast::http::detail::basic_parser_base::trim_front(char const * it,char const * end)
```

AST · строки 23–32

```
25 Цикл с условием — while(it != end)
27   Если (*it != ' ' && *it != '\t')
28     Выходит из ближайшего цикла или switch — break;
29   Операция — ++it
31 Возвращает it
```

<a id="sym-1622825"></a>

## boost::beast::http::detail::basic_parser_base::trim_back

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 36 · function

```
char const * boost::beast::http::detail::basic_parser_base::trim_back(char const * it,char const * first)
```

AST · строки 36–47

```
39 Цикл с условием — while(it != first)
41   Объявляет — auto const c = it[-1];
42   Если (c != ' ' && c != '\t')
43     Выходит из ближайшего цикла или switch — break;
44   Операция — --it
46 Возвращает it
```

<a id="sym-1622826"></a>

## boost::beast::http::detail::basic_parser_base::is_pathchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 51 · function

```
bool boost::beast::http::detail::basic_parser_base::is_pathchar(char c)
```

AST · строки 51–75

```
56 Объявляет — static bool constexpr tab[256] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 32 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 48 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 64 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 80 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 96 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, // 112 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 128 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 144 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 160 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 176 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 192 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 208 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 224 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 // 240 };
74 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622827"></a>

## boost::beast::http::detail::basic_parser_base::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 79 · function

```
bool boost::beast::http::detail::basic_parser_base::unhex(unsigned char & d,char c)
```

AST · строки 79–103

```
81 Объявляет — static signed char constexpr tab[256] = { -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 0 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 16 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 32 0, 1, 2, 3, 4, 5, 6, 7, 8, 9,-1,-1,-1,-1,-1,-1, // 48 -1,10,11,12,13,14,15,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 64 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 80 -1,10,11,12,13,14,15,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 96 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 112 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 128 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 144 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 160 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 176 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 192 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 208 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1, // 224 -1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1 // 240 };
100 Записывает в d значение static_cast<unsigned char>( tab[static_cast<unsigned char>(c)])
102 Возвращает d != static_cast<unsigned char>(-1)
```

<a id="sym-1622828"></a>

## boost::beast::http::detail::basic_parser_base::find_fast

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 109 · function

```
std::pair<char const *,bool> boost::beast::http::detail::basic_parser_base::find_fast(char const * buf,char const * buf_end,char const * ranges,size_t ranges_size)
```

AST · строки 109–118

```
115 Объявляет — bool found = false;
116 Вызывает boost::ignore_unused(buf_end, ranges, ranges_size)
117 Возвращает {buf, found}
```

<a id="sym-1622829"></a>

## boost::beast::http::detail::basic_parser_base::find_eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 123 · function

```
char const * boost::beast::http::detail::basic_parser_base::find_eol(char const * it,char const * last,error_code & ec)
```

AST · строки 123–153

```
127 Цикл — for(;;)
129   Если (it == last)
131     Записывает в ec значение {}
132     Возвращает nullptr
134   Если (*it == '\r')
136     Если (++it == last)
138       Записывает в ec значение {}
139       Возвращает nullptr
141     Если (*it != '\n')
143       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_line_ending)
144       Возвращает nullptr
146     Записывает в ec значение {}
147     Возвращает ++it
151   Операция — ++it
```

<a id="sym-1622830"></a>

## boost::beast::http::detail::basic_parser_base::parse_dec

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 157 · function

```
bool boost::beast::http::detail::basic_parser_base::parse_dec(string_view s,std::uint64_t & v)
```

AST · строки 157–180

```
161 Объявляет — char const* it = s.data();
162 Объявляет — char const* last = it + s.size();
163 Если (it == last)
164   Возвращает false
165 Объявляет — std::uint64_t tmp = 0;
166 Тело цикла — do
168   Если ((! is_digit(*it)) || tmp > (std::numeric_limits<std::uint64_t>::max)() / 10)
170     Возвращает false
171   Обновляет tmp операцией *= с 10
172   Объявляет — std::uint64_t const d = *it - '0';
173   Если ((std::numeric_limits<std::uint64_t>::max)() - tmp < d)
174     Возвращает false
175   Обновляет tmp операцией += с d
166 Условие продолжения — (++it != last)
178 Записывает в v значение tmp
179 Возвращает true
```

<a id="sym-1622831"></a>

## boost::beast::http::detail::basic_parser_base::parse_hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 184 · function

```
bool boost::beast::http::detail::basic_parser_base::parse_hex(char const * & it,std::uint64_t & v)
```

AST · строки 184–202

```
186 Объявляет — unsigned char d;
187 Если (! unhex(d, *it))
188   Возвращает false
189 Объявляет — std::uint64_t tmp = 0;
190 Тело цикла — do
192   Если (tmp > (std::numeric_limits<std::uint64_t>::max)() / 16)
193     Возвращает false
194   Обновляет tmp операцией *= с 16
195   Если ((std::numeric_limits<std::uint64_t>::max)() - tmp < d)
196     Возвращает false
197   Обновляет tmp операцией += с d
190 Условие продолжения — (unhex(d, *++it))
200 Записывает в v значение tmp
201 Возвращает true
```

<a id="sym-1622832"></a>

## boost::beast::http::detail::basic_parser_base::parse_token_to_eol

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 208 · function

```
char const * boost::beast::http::detail::basic_parser_base::parse_token_to_eol(char const * p,char const * last,char const * & token_last,error_code & ec)
```

AST с фрагментами · строки 208–258

```
214 Цикл — for(;; ++p)
216   Если (p >= last)
218     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
219     Возвращает p
221   Если (BOOST_UNLIKELY(! is_print(*p)))
222     Если ((BOOST_LIKELY(static_cast< unsigned char>(*p) < '\040') && BOOST_LIKELY(*p != 9)) || BOOST_UNLIKELY(*p == 127))
226       Переходит к метке — goto found_control;
228 Операция — found_control: if(BOOST_LIKELY(*p == '\r')) { if(++p >= last) { BOOST_BEAST_ASSIGN_EC(ec, error::need_more); return last; } if(*p++ != '\n') { BOOST_BEAST_ASSIGN_EC(ec, error::bad_line_ending); return last; } token_last = p - 2; }
243 Ветка препроцессора — #if 0
246   Объявляет — else if(*p == '\n')
248   Записывает в token_last значение p
249   Операция — ++p
252 Операция — else { // invalid character return nullptr; }
257 Возвращает p
```

<a id="sym-1622833"></a>

## boost::beast::http::detail::basic_parser_base::parse_crlf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 262 · function

```
bool boost::beast::http::detail::basic_parser_base::parse_crlf(char const * & it)
```

AST · строки 262–268

```
264 Если ( it[0] != '\r' || it[1] != '\n')
265   Возвращает false
266 Обновляет it операцией += с 2
267 Возвращает true
```

<a id="sym-1622834"></a>

## boost::beast::http::detail::basic_parser_base::parse_method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 272 · function

```
void boost::beast::http::detail::basic_parser_base::parse_method(char const * & it,char const * last,string_view & result,error_code & ec)
```

AST · строки 272–305

```
277 Объявляет — auto const first = it;
278 Цикл — for(;; ++it)
280   Если (it + 1 > last)
282     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
283     Завершает вызов без значения
285   Если (! detail::is_token_char(*it))
286     Выходит из ближайшего цикла или switch — break;
288 Если (it + 1 > last)
290   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
291   Завершает вызов без значения
293 Если (*it != ' ')
295   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_method)
296   Завершает вызов без значения
298 Если (it == first)
301   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_method)
302   Завершает вызов без значения
304 Записывает в result значение make_string(first, it++)
```

<a id="sym-1622835"></a>

## boost::beast::http::detail::basic_parser_base::parse_target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 309 · function

```
void boost::beast::http::detail::basic_parser_base::parse_target(char const * & it,char const * last,string_view & result,error_code & ec)
```

AST · строки 309–342

```
314 Объявляет — auto const first = it;
315 Цикл — for(;; ++it)
317   Если (it + 1 > last)
319     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
320     Завершает вызов без значения
322   Если (! is_pathchar(*it))
323     Выходит из ближайшего цикла или switch — break;
325 Если (it + 1 > last)
327   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
328   Завершает вызов без значения
330 Если (*it != ' ')
332   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_target)
333   Завершает вызов без значения
335 Если (it == first)
338   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_target)
339   Завершает вызов без значения
341 Записывает в result значение make_string(first, it++)
```

<a id="sym-1622836"></a>

## boost::beast::http::detail::basic_parser_base::parse_version

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 346 · function

```
void boost::beast::http::detail::basic_parser_base::parse_version(char const * & it,char const * last,int & result,error_code & ec)
```

AST · строки 346–397

```
350 Если (it + 8 > last)
352   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
353   Завершает вызов без значения
355 Если (*it++ != 'H')
357   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
358   Завершает вызов без значения
360 Если (*it++ != 'T')
362   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
363   Завершает вызов без значения
365 Если (*it++ != 'T')
367   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
368   Завершает вызов без значения
370 Если (*it++ != 'P')
372   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
373   Завершает вызов без значения
375 Если (*it++ != '/')
377   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
378   Завершает вызов без значения
380 Если (! is_digit(*it))
382   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
383   Завершает вызов без значения
385 Записывает в result значение 10 * (*it++ - '0')
386 Если (*it++ != '.')
388   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
389   Завершает вызов без значения
391 Если (! is_digit(*it))
393   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_version)
394   Завершает вызов без значения
396 Обновляет result операцией += с *it++ - '0'
```

<a id="sym-1622837"></a>

## boost::beast::http::detail::basic_parser_base::parse_status

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 401 · function

```
void boost::beast::http::detail::basic_parser_base::parse_status(char const * & it,char const * last,unsigned short & result,error_code & ec)
```

AST · строки 401–434

```
406 Если (it + 4 > last)
408   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
409   Завершает вызов без значения
411 Если (! is_digit(*it))
413   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_status)
414   Завершает вызов без значения
416 Записывает в result значение 100 * (*it++ - '0')
417 Если (! is_digit(*it))
419   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_status)
420   Завершает вызов без значения
422 Обновляет result операцией += с 10 * (*it++ - '0')
423 Если (! is_digit(*it))
425   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_status)
426   Завершает вызов без значения
428 Обновляет result операцией += с *it++ - '0'
429 Если (*it++ != ' ')
431   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_status)
432   Завершает вызов без значения
```

<a id="sym-1622838"></a>

## boost::beast::http::detail::basic_parser_base::parse_reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 438 · function

```
void boost::beast::http::detail::basic_parser_base::parse_reason(char const * & it,char const * last,string_view & result,error_code & ec)
```

AST · строки 438–455

```
442 Объявляет — auto const first = it;
443 Объявляет — char const* token_last = nullptr;
444 Объявляет — auto p = parse_token_to_eol( it, last, token_last, ec);
446 Если (ec)
447   Завершает вызов без значения
448 Если (! p)
450   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_reason)
451   Завершает вызов без значения
453 Записывает в result значение make_string(first, token_last)
454 Записывает в it значение p
```

<a id="sym-1622839"></a>

## boost::beast::http::detail::basic_parser_base::parse_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 459 · function

```
void boost::beast::http::detail::basic_parser_base::parse_field(char const * & p,char const * last,string_view & name,string_view & value,beast::detail::char_buffer<max_obs_fold> & buf,error_code & ec)
```

AST с фрагментами · строки 459–634

```
485 Объявляет — static char const* is_token = "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\1\0\1\1\1\1\1\0\0\1\1\0\1\1\0\1\1\1\1\1\1\1\1\1\1\0\0\0\0\0\0" "\0\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\0\0\0\1\1" "\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\1\0\1\0\1\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0" "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
496 Вызывает BOOST_ALIGNMENT(16)
496 Объявляет — static const char ranges1[] = "\x00 " /* control chars and up to SP */ "\"\"" /* 0x22 */ "()" /* 0x28,0x29 */ ",," /* 0x2c */ "//" /* 0x2f */ ":@" /* 0x3a-0x40 */ "[]" /* 0x5b-0x5d */ "{\377";
505 Объявляет — auto first = p;
506 Объявляет — bool found;
507 Записывает в std::tie(p, found) значение find_fast( p, last, ranges1, sizeof(ranges1)-1)
509 Если (! found && p >= last)
511   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
512   Завершает вызов без значения
514 Цикл — for(;;)
516   Если (*p == ':')
517     Выходит из ближайшего цикла или switch — break;
518   Если (! is_token[static_cast< unsigned char>(*p)])
521     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_field)
522     Завершает вызов без значения
524   Операция — ++p
525   Если (p >= last)
527     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
528     Завершает вызов без значения
531 Если (p == first)
534   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_field)
535   Завершает вызов без значения
537 Записывает в name значение make_string(first, p)
538 Операция — ++p
539 Объявляет — char const* token_last = nullptr;
540 Цикл — for(;;)
543   Цикл — for(;;++p)
545     Если (p + 1 > last)
547       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
548       Завершает вызов без значения
550     Если (! (*p == ' ' || *p == '\t'))
551       Выходит из ближайшего цикла или switch — break;
554   Записывает в first значение p
555   Записывает в p значение parse_token_to_eol(p, last, token_last, ec)
556   Если (ec)
557     Завершает вызов без значения
558   Если (! p)
560     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_value)
561     Завершает вызов без значения
564   Если (p + 1 > last)
566     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
567     Завершает вызов без значения
569   Записывает в token_last значение trim_back(token_last, first)
571   Если (*p != ' ' && *p != '\t')
573     Записывает в value значение make_string(first, token_last)
574     Завершает вызов без значения
576   Операция — ++p
577   Если (token_last != first)
578     Выходит из ближайшего цикла или switch — break;
580 Вызывает buf.clear()
581 Если (!buf.try_append(first, token_last))
583   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::header_limit)
584   Завершает вызов без значения
587 Вызывает BOOST_ASSERT(! buf.empty())
588 Цикл — for(;;)
591   Цикл — for(;;++p)
593     Если (p + 1 > last)
595       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
596       Завершает вызов без значения
598     Если (! (*p == ' ' || *p == '\t'))
599       Выходит из ближайшего цикла или switch — break;
602   Записывает в first значение p
603   Записывает в p значение parse_token_to_eol(p, last, token_last, ec)
604   Если (ec)
605     Завершает вызов без значения
606   Если (! p)
608     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_value)
609     Завершает вызов без значения
612   Если (p + 1 > last)
614     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
615     Завершает вызов без значения
617   Записывает в token_last значение trim_back(token_last, first)
618   Если (first != token_last)
620     Если (!buf.try_push_back(' ') || !buf.try_append(first, token_last))
623       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::header_limit)
624       Завершает вызов без значения
627   Если (*p != ' ' && *p != '\t')
629     Записывает в value значение {buf.data(), buf.size()}
630     Завершает вызов без значения
632   Операция — ++p
```

<a id="sym-1622840"></a>

## boost::beast::http::detail::basic_parser_base::parse_chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/basic_parser.ipp, строка 639 · function

```
void boost::beast::http::detail::basic_parser_base::parse_chunk_extensions(char const * & it,char const * last,error_code & ec)
```

AST · строки 639–808

```
657 Операция — loop: if(it == last) { BOOST_BEAST_ASSIGN_EC(ec, error::need_more); return; }
663 Если (*it != ' ' && *it != '\t' && *it != ';')
664   Завершает вызов без значения
666 Если (*it == ' ' || *it == '\t')
668   Цикл — for(;;)
670     Операция — ++it
671     Если (it == last)
673       Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
674       Завершает вызов без значения
676     Если (*it != ' ' && *it != '\t')
677       Выходит из ближайшего цикла или switch — break;
681 Если (*it != ';')
683   Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::bad_chunk_extension)
684   Завершает вызов без значения
686 Операция — semi: ++it;
689 Цикл — for(;;)
691   Если (it == last)
693     Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::need_more)
694     Завершает вызов без значения
696   Если (*it != ' ' && *it != '\t')
697     Выходит из ближайшего цикла или switch — break;
698   Операция — ++it
701 Если (! detail::is_token_char(*it))
703   Записывает в ec значение error::bad_chunk_extension
704   Завершает вызов без значения
706 Цикл — for(;;)
708   Операция — ++it
709   Если (it == last)
711     Записывает в ec значение error::need_more
712     Завершает вызов без значения
714   Если (! detail::is_token_char(*it))
715     Выходит из ближайшего цикла или switch — break;
719 Объявляет — bool bws;
720 Если (*it == ' ' || *it == '\t')
722   Цикл — for(;;)
724     Операция — ++it
725     Если (it == last)
727       Записывает в ec значение error::need_more
728       Завершает вызов без значения
730     Если (*it != ' ' && *it != '\t')
731       Выходит из ближайшего цикла или switch — break;
733   Записывает в bws значение true
735 Иначе
737   Записывает в bws значение false
739 Если (*it == ';')
740   Переходит к метке — goto semi;
741 Если (*it != '=')
743   Если (bws)
744     Записывает в ec значение error::bad_chunk_extension
745   Завершает вызов без значения
747 Операция — ++it
750 Цикл — for(;;)
752   Если (it == last)
754     Записывает в ec значение error::need_more
755     Завершает вызов без значения
757   Если (*it != ' ' && *it != '\t')
758     Выходит из ближайшего цикла или switch — break;
759   Операция — ++it
762 Если (*it != '"')
765   Если (! detail::is_token_char(*it))
767     Записывает в ec значение error::bad_chunk_extension
768     Завершает вызов без значения
770   Цикл — for(;;)
772     Операция — ++it
773     Если (it == last)
775       Записывает в ec значение error::need_more
776       Завершает вызов без значения
778     Если (! detail::is_token_char(*it))
779       Выходит из ближайшего цикла или switch — break;
782 Иначе
785   Цикл — for(;;)
787     Операция — ++it
788     Если (it == last)
790       Записывает в ec значение error::need_more
791       Завершает вызов без значения
793     Если (*it == '"')
794       Выходит из ближайшего цикла или switch — break;
795     Если (*it == '\\')
797       Операция — ++it
798       Если (it == last)
800         Записывает в ec значение error::need_more
801         Завершает вызов без значения
805   Операция — ++it
807 Переходит к метке — goto loop;
```

<a id="sym-1622841"></a>

## boost::beast::http::detail::chunk_extensions::~chunk_extensions

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 27 · prototype

```
boost::beast::http::detail::chunk_extensions::~chunk_extensions()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622842"></a>

## boost::beast::http::detail::chunk_extensions::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 28 · prototype

```
net::const_buffer boost::beast::http::detail::chunk_extensions::str()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1622843"></a>

## boost::beast::http::detail::chunk_extensions_impl::chunk_extensions_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 36 · function

```
boost::beast::http::detail::chunk_extensions_impl::chunk_extensions_impl(ChunkExtensions && ext)
```

AST · строки 36–39

```
37 Инициализирует — : ext_(std::move(ext))
38 Пустое тело функции.
```

<a id="sym-1622844"></a>

## boost::beast::http::detail::chunk_extensions_impl::chunk_extensions_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 41 · function

```
boost::beast::http::detail::chunk_extensions_impl::chunk_extensions_impl(ChunkExtensions const & ext)
```

AST · строки 41–44

```
42 Инициализирует — : ext_(ext)
43 Пустое тело функции.
```

<a id="sym-1622845"></a>

## boost::beast::http::detail::chunk_extensions_impl::str

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 47 · function

```
net::const_buffer boost::beast::http::detail::chunk_extensions_impl::str()
```

AST · строки 47–51

```
49 Объявляет — auto const s = ext_.str();
50 Возвращает {s.data(), s.size()}
```

<a id="sym-1622846"></a>

## boost::beast::http::detail::chunk_size::to_hex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 73 · function

```
OutIter boost::beast::http::detail::chunk_size::to_hex(OutIter last,std::size_t n)
```

AST · строки 73–86

```
75 Если (n == 0)
77   Записывает в *--last значение '0'
78   Возвращает last
80 Цикл с условием — while(n)
82   Записывает в *--last значение "0123456789abcdef"[n&0xf]
83   Обновляет n операцией >>= с 4
85 Возвращает last
```

<a id="sym-1622847"></a>

## boost::beast::http::detail::chunk_size::sequence::sequence

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 94 · function

```
boost::beast::http::detail::chunk_size::sequence::sequence(std::size_t n)
```

AST · строки 94–100

```
96 Объявляет — char* it0 = data + sizeof(data);
97 Объявляет — auto it = to_hex(it0, n);
98 Записывает в b значение {it, static_cast<std::size_t>(it0 - it)}
```

<a id="sym-1622848"></a>

## boost::beast::http::detail::chunk_size::chunk_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 110 · prototype

```
boost::beast::http::detail::chunk_size::chunk_size(chunk_size const & other)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622849"></a>

## boost::beast::http::detail::chunk_size::chunk_size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 116 · function

```
boost::beast::http::detail::chunk_size::chunk_size(std::size_t n)
```

AST · строки 116–119

```
117 Инициализирует — : sp_(std::make_shared<sequence>(n))
118 Пустое тело функции.
```

<a id="sym-1622850"></a>

## boost::beast::http::detail::chunk_size::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 122 · function

```
const_iterator boost::beast::http::detail::chunk_size::begin() const
```

Применяет унарный оператор & к sp_->b и возвращает результат.

AST · строки 122–125

```
124 Возвращает &sp_->b
```

<a id="sym-1622851"></a>

## boost::beast::http::detail::chunk_size::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 128 · function

```
const_iterator boost::beast::http::detail::chunk_size::end() const
```

AST · строки 128–131

```
130 Возвращает begin() + 1
```

<a id="sym-1622852"></a>

## boost::beast::http::detail::chunk_crlf

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 139 · function

```
net::const_buffer const & boost::beast::http::detail::chunk_crlf()
```

AST · строки 139–143

```
141 Объявляет — static net::const_buffer const cb{"\r\n", 2};
142 Возвращает cb
```

<a id="sym-1622853"></a>

## boost::beast::http::detail::chunk_last

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 148 · function

```
net::const_buffer const & boost::beast::http::detail::chunk_last()
```

AST · строки 148–152

```
150 Объявляет — static net::const_buffer const cb{"0\r\n", 3};
151 Возвращает cb
```

<a id="sym-1622854"></a>

## boost::beast::http::detail::chunk_size0::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 191 · function

```
const_iterator boost::beast::http::detail::chunk_size0::begin() const
```

AST · строки 191–194

```
193 Возвращает &chunk_last()
```

<a id="sym-1622855"></a>

## boost::beast::http::detail::chunk_size0::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/chunk_encode.hpp, строка 197 · function

```
const_iterator boost::beast::http::detail::chunk_size0::end() const
```

AST · строки 197–200

```
199 Возвращает begin() + 1
```

<a id="sym-1622856"></a>

## boost::beast::http::detail::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 25 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::is_digit(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622857"></a>

## boost::beast::http::detail::is_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 29 · prototype

```
BOOST_BEAST_DECL char boost::beast::http::detail::is_alpha(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622858"></a>

## boost::beast::http::detail::is_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 33 · prototype

```
BOOST_BEAST_DECL char boost::beast::http::detail::is_text(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622859"></a>

## boost::beast::http::detail::is_token_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 37 · prototype

```
BOOST_BEAST_DECL char boost::beast::http::detail::is_token_char(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622860"></a>

## boost::beast::http::detail::is_qdchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 41 · prototype

```
BOOST_BEAST_DECL char boost::beast::http::detail::is_qdchar(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622861"></a>

## boost::beast::http::detail::is_qpchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 45 · prototype

```
BOOST_BEAST_DECL char boost::beast::http::detail::is_qpchar(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622862"></a>

## boost::beast::http::detail::to_value_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 53 · prototype

```
BOOST_BEAST_DECL char boost::beast::http::detail::to_value_char(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622863"></a>

## boost::beast::http::detail::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 58 · prototype

```
BOOST_BEAST_DECL std::int8_t boost::beast::http::detail::unhex(char c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622864"></a>

## boost::beast::http::detail::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 62 · prototype

```
BOOST_BEAST_DECL string_view boost::beast::http::detail::trim(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622865"></a>

## boost::beast::http::detail::param_iter::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 74 · function

```
bool boost::beast::http::detail::param_iter::empty() const
```

Результат определяет оператор == для левого операнда first и правого операнда it.

AST · строки 74–77

```
76 Возвращает first == it
```

<a id="sym-1622866"></a>

## boost::beast::http::detail::param_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 81 · prototype

```
BOOST_BEAST_DECL void boost::beast::http::detail::param_iter::increment()
```

[Разбор связанной реализации](symbols-1623.md#sym-1622879)

<a id="sym-1622867"></a>

## boost::beast::http::detail::opt_token_list_policy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.hpp, строка 93 · prototype

```
BOOST_BEAST_DECL bool boost::beast::http::detail::opt_token_list_policy::operator ()(value_type & v,char const * & it,string_view s) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622868"></a>

## boost::beast::http::detail::is_digit

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 23 · function

```
bool boost::beast::http::detail::is_digit(char c)
```

AST · строки 23–26

```
25 Возвращает c >= '0' && c <= '9'
```

<a id="sym-1622869"></a>

## boost::beast::http::detail::is_alpha

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 29 · function

```
char boost::beast::http::detail::is_alpha(char c)
```

AST · строки 29–51

```
31 Объявляет — static char constexpr tab[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 32 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 48 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 64 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, // 80 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 96 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, // 112 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 128 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 144 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 160 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 176 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 192 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 208 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 224 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 // 240 };
49 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
50 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622870"></a>

## boost::beast::http::detail::is_text

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 54 · function

```
char boost::beast::http::detail::is_text(char c)
```

AST · строки 54–77

```
57 Объявляет — static char constexpr tab[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 32 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 48 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 64 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 80 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 96 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, // 112 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 128 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 144 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 160 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 176 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 192 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 208 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 224 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 // 240 };
75 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
76 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622871"></a>

## boost::beast::http::detail::is_token_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 80 · function

```
char boost::beast::http::detail::is_token_char(char c)
```

AST · строки 80–108

```
88 Объявляет — static char constexpr tab[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 1, 0, 1, 1, 0, // 32 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, // 48 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 64 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1, 1, // 80 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 96 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 0, 1, 0, // 112 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 128 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 144 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 160 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 176 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 192 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 208 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 224 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 // 240 };
106 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
107 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622872"></a>

## boost::beast::http::detail::is_qdchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 111 · function

```
char boost::beast::http::detail::is_qdchar(char c)
```

AST · строки 111–136

```
116 Объявляет — static char constexpr tab[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 1, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 32 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 48 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 64 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 1, 1, 1, // 80 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 96 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, // 112 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 128 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 144 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 160 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 176 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 192 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 208 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 224 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 // 240 };
134 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
135 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622873"></a>

## boost::beast::http::detail::is_qpchar

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 139 · function

```
char boost::beast::http::detail::is_qpchar(char c)
```

AST · строки 139–165

```
145 Объявляет — static char constexpr tab[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 32 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 48 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 64 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 80 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 96 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, // 112 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 128 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 144 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 160 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 176 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 192 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 208 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, // 224 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1 // 240 };
163 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
164 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622874"></a>

## boost::beast::http::detail::to_value_char

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 171 · function

```
char boost::beast::http::detail::to_value_char(char c)
```

AST · строки 171–194

```
174 Объявляет — static unsigned char constexpr tab[] = { 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, // 0 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, // 16 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, // 32 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, // 48 64, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, // 64 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 91, 92, 93, 94, 95, // 80 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, // 96 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 0, // 112 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, // 128 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, // 144 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, // 160 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, // 176 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, // 192 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, // 208 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, // 224 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255 // 240 };
192 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
193 Возвращает static_cast<char>(tab[static_cast<unsigned char>(c)])
```

<a id="sym-1622875"></a>

## boost::beast::http::detail::unhex

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 198 · function

```
std::int8_t boost::beast::http::detail::unhex(char c)
```

AST · строки 198–220

```
200 Объявляет — static signed char constexpr tab[] = { -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 0 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 16 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 32 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, -1, -1, -1, -1, -1, -1, // 48 -1, 10, 11, 12, 13, 14, 15, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 64 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 80 -1, 10, 11, 12, 13, 14, 15, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 96 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 112 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 128 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 144 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 160 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 176 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 192 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 208 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, // 224 -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1 // 240 };
218 Вызывает BOOST_STATIC_ASSERT(sizeof(tab) == 256)
219 Возвращает tab[static_cast<unsigned char>(c)]
```

<a id="sym-1622876"></a>

## boost::beast::http::detail::skip_ows

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 224 · function

```
void boost::beast::http::detail::skip_ows(ForwardIt & it,ForwardIt end)
```

AST · строки 224–232

```
226 Цикл с условием — while(it != end)
228   Если (*it != ' ' && *it != '\t')
229     Выходит из ближайшего цикла или switch — break;
230   Операция — ++it
```

<a id="sym-1622877"></a>

## boost::beast::http::detail::skip_token

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 236 · function

```
void boost::beast::http::detail::skip_token(ForwardIt & it,ForwardIt last)
```

AST · строки 236–240

```
238 Цикл с условием — while(it != last && is_token_char(*it))
239   Операция — ++it
```

<a id="sym-1622878"></a>

## boost::beast::http::detail::trim

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 243 · function

```
string_view boost::beast::http::detail::trim(string_view s)
```

AST · строки 243–259

```
245 Объявляет — auto first = s.begin();
246 Объявляет — auto last = s.end();
247 Вызывает skip_ows(first, last)
248 Цикл с условием — while(first != last)
250   Объявляет — auto const c = *std::prev(last);
251   Если (c != ' ' && c != '\t')
252     Выходит из ближайшего цикла или switch — break;
253   Операция — --last
255 Если (first == last)
256   Возвращает {}
257 Возвращает {&*first, static_cast<std::size_t>(last - first)}
```

<a id="sym-1622879"></a>

## boost::beast::http::detail::param_iter::increment

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 265 · function

```
BOOST_BEAST_DECL void boost::beast::http::detail::param_iter::increment()
```

AST · строки 265–343

```
275 Объявляет — auto const err = [&] { it = first; };
280 Записывает в v.first значение {}
281 Записывает в v.second значение {}
282 Вызывает detail::skip_ows(it, last)
283 Записывает в first значение it
284 Если (it == last)
285   Возвращает err()
286 Если (*it != ';')
287   Возвращает err()
288 Операция — ++it
289 Вызывает detail::skip_ows(it, last)
290 Если (it == last)
291   Возвращает err()
293 Если (! detail::is_token_char(*it))
294   Возвращает err()
295 Объявляет — auto const p0 = it;
296 Вызывает skip_token(++it, last)
297 Объявляет — auto const p1 = it;
298 Записывает в v.first значение { &*p0, static_cast<std::size_t>(p1 - p0) }
299 Вызывает detail::skip_ows(it, last)
300 Если (it == last)
301   Завершает вызов без значения
302 Если (*it == ';')
303   Завершает вызов без значения
304 Если (*it != '=')
305   Возвращает err()
306 Операция — ++it
307 Вызывает detail::skip_ows(it, last)
308 Если (it == last)
309   Завершает вызов без значения
310 Если (*it == '"')
313   Объявляет — auto const p2 = it;
314   Операция — ++it
315   Цикл — for(;;)
317     Если (it == last)
318       Возвращает err()
319     Объявляет — auto c = *it++;
320     Если (c == '"')
321       Выходит из ближайшего цикла или switch — break;
322     Если (detail::is_qdchar(c))
323       Переходит к следующей итерации — continue;
324     Если (c != '\\')
325       Возвращает err()
326     Если (it == last)
327       Возвращает err()
328     Записывает в c значение *it++
329     Если (! detail::is_qpchar(c))
330       Возвращает err()
332   Записывает в v.second значение { &*p2, static_cast<std::size_t>(it - p2) }
334 Иначе
337   Если (! detail::is_token_char(*it))
338     Возвращает err()
339   Объявляет — auto const p2 = it;
340   Вызывает skip_token(++it, last)
341   Записывает в v.second значение { &*p2, static_cast<std::size_t>(it - p2) }
```

<a id="sym-1622880"></a>

## boost::beast::http::detail::param_iter::increment::__anon8d3dc1f70102

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 277 · function

```
boost::beast::http::detail::param_iter::increment::__anon8d3dc1f70102
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — [&]
278 Записывает в it значение first
```

<a id="sym-1622881"></a>

## boost::beast::http::detail::opt_token_list_policy::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/rfc7230.ipp, строка 346 · function

```
bool boost::beast::http::detail::opt_token_list_policy::operator ()(value_type & v,char const * & it,string_view s) const
```

AST · строки 346–382

```
349 Записывает в v значение {}
350 Объявляет — auto need_comma = it != s.data();
351 Цикл — for(;;)
353   Вызывает detail::skip_ows(it, (s.data() + s.size()))
354   Если (it == (s.data() + s.size()))
356     Записывает в it значение nullptr
357     Возвращает true
359   Объявляет — auto const c = *it;
360   Если (detail::is_token_char(c))
362     Если (need_comma)
363       Возвращает false
364     Объявляет — auto const p0 = it;
365     Цикл — for(;;)
367       Операция — ++it
368       Если (it == (s.data() + s.size()))
369         Выходит из ближайшего цикла или switch — break;
370       Если (! detail::is_token_char(*it))
371         Выходит из ближайшего цикла или switch — break;
373     Записывает в v значение string_view{p0, static_cast<std::size_t>(it - p0)}
375     Возвращает true
377   Если (c != ',')
378     Возвращает false
379   Записывает в need_comma значение false
380   Операция — ++it
```

<a id="sym-1622882"></a>

## boost::beast::http::detail::is_header_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 28 · prototype

```
std::true_type boost::beast::http::detail::is_header_impl::check(header<b,F> const *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622883"></a>

## boost::beast::http::detail::is_header_impl::check

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 30 · prototype

```
std::false_type boost::beast::http::detail::is_header_impl::check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622884"></a>

## boost::beast::http::detail::fields_model::method

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 48 · prototype

```
string_view boost::beast::http::detail::fields_model::method() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622885"></a>

## boost::beast::http::detail::fields_model::reason

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 49 · prototype

```
string_view boost::beast::http::detail::fields_model::reason() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622886"></a>

## boost::beast::http::detail::fields_model::target

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 50 · prototype

```
string_view boost::beast::http::detail::fields_model::target() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622887"></a>

## boost::beast::http::detail::fields_model::get_method_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 53 · prototype

```
string_view boost::beast::http::detail::fields_model::get_method_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622888"></a>

## boost::beast::http::detail::fields_model::get_target_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 54 · prototype

```
string_view boost::beast::http::detail::fields_model::get_target_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622889"></a>

## boost::beast::http::detail::fields_model::get_reason_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 55 · prototype

```
string_view boost::beast::http::detail::fields_model::get_reason_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622890"></a>

## boost::beast::http::detail::fields_model::get_chunked_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 56 · prototype

```
bool boost::beast::http::detail::fields_model::get_chunked_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622891"></a>

## boost::beast::http::detail::fields_model::get_keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 57 · prototype

```
bool boost::beast::http::detail::fields_model::get_keep_alive_impl(unsigned) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622892"></a>

## boost::beast::http::detail::fields_model::has_content_length_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 58 · prototype

```
bool boost::beast::http::detail::fields_model::has_content_length_impl() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1622893"></a>

## boost::beast::http::detail::fields_model::set_method_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 59 · prototype

```
void boost::beast::http::detail::fields_model::set_method_impl(string_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622894"></a>

## boost::beast::http::detail::fields_model::set_target_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 60 · prototype

```
void boost::beast::http::detail::fields_model::set_target_impl(string_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622895"></a>

## boost::beast::http::detail::fields_model::set_reason_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 61 · prototype

```
void boost::beast::http::detail::fields_model::set_reason_impl(string_view)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622896"></a>

## boost::beast::http::detail::fields_model::set_chunked_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 62 · prototype

```
void boost::beast::http::detail::fields_model::set_chunked_impl(bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622897"></a>

## boost::beast::http::detail::fields_model::set_content_length_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 63 · prototype

```
void boost::beast::http::detail::fields_model::set_content_length_impl(boost::optional<std::uint64_t>)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622898"></a>

## boost::beast::http::detail::fields_model::set_keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 64 · prototype

```
void boost::beast::http::detail::fields_model::set_keep_alive_impl(unsigned,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622899"></a>

## boost::beast::http::detail::is_fields_helper::f1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 95 · prototype

```
decltype(std::declval<string_view &> ()=std::declval<U const &> ().get_method_impl (),std::true_type ()) boost::beast::http::detail::is_fields_helper::f1(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622900"></a>

## boost::beast::http::detail::is_fields_helper::f1

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 98 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f1(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622901"></a>

## boost::beast::http::detail::is_fields_helper::f2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 102 · prototype

```
decltype(std::declval<string_view &> ()=std::declval<U const &> ().get_target_impl (),std::true_type ()) boost::beast::http::detail::is_fields_helper::f2(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622902"></a>

## boost::beast::http::detail::is_fields_helper::f2

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 105 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f2(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622903"></a>

## boost::beast::http::detail::is_fields_helper::f3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 109 · prototype

```
decltype(std::declval<string_view &> ()=std::declval<U const &> ().get_reason_impl (),std::true_type ()) boost::beast::http::detail::is_fields_helper::f3(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622904"></a>

## boost::beast::http::detail::is_fields_helper::f3

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 112 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f3(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622905"></a>

## boost::beast::http::detail::is_fields_helper::f4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 116 · prototype

```
decltype(std::declval<bool &> ()=std::declval<U const &> ().get_chunked_impl (),std::true_type ()) boost::beast::http::detail::is_fields_helper::f4(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622906"></a>

## boost::beast::http::detail::is_fields_helper::f4

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 119 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f4(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622907"></a>

## boost::beast::http::detail::is_fields_helper::f5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 123 · prototype

```
decltype(std::declval<bool &> ()=std::declval<U const &> ().get_keep_alive_impl (std::declval<unsigned> ()),std::true_type ()) boost::beast::http::detail::is_fields_helper::f5(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622908"></a>

## boost::beast::http::detail::is_fields_helper::f5

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 127 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f5(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622909"></a>

## boost::beast::http::detail::is_fields_helper::f6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 131 · prototype

```
decltype(std::declval<bool &> ()=std::declval<U const &> ().has_content_length_impl (),std::true_type ()) boost::beast::http::detail::is_fields_helper::f6(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622910"></a>

## boost::beast::http::detail::is_fields_helper::f6

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 134 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f6(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622911"></a>

## boost::beast::http::detail::is_fields_helper::f7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 138 · prototype

```
decltype(void (std::declval<U &> ().set_method_impl (std::declval<string_view> ())),std::true_type ()) boost::beast::http::detail::is_fields_helper::f7(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622912"></a>

## boost::beast::http::detail::is_fields_helper::f7

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 141 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f7(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622913"></a>

## boost::beast::http::detail::is_fields_helper::f8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 145 · prototype

```
decltype(void (std::declval<U &> ().set_target_impl (std::declval<string_view> ())),std::true_type ()) boost::beast::http::detail::is_fields_helper::f8(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622914"></a>

## boost::beast::http::detail::is_fields_helper::f8

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 148 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f8(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622915"></a>

## boost::beast::http::detail::is_fields_helper::f9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 152 · prototype

```
decltype(void (std::declval<U &> ().set_reason_impl (std::declval<string_view> ())),std::true_type ()) boost::beast::http::detail::is_fields_helper::f9(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622916"></a>

## boost::beast::http::detail::is_fields_helper::f9

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 155 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f9(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622917"></a>

## boost::beast::http::detail::is_fields_helper::f10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 159 · prototype

```
decltype(void (std::declval<U &> ().set_chunked_impl (std::declval<bool> ())),std::true_type ()) boost::beast::http::detail::is_fields_helper::f10(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622918"></a>

## boost::beast::http::detail::is_fields_helper::f10

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 162 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f10(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622919"></a>

## boost::beast::http::detail::is_fields_helper::f11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 166 · prototype

```
decltype(void (std::declval<U &> ().set_content_length_impl (std::declval<boost::optional<std::uint64_t>> ())),std::true_type ()) boost::beast::http::detail::is_fields_helper::f11(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622920"></a>

## boost::beast::http::detail::is_fields_helper::f11

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 170 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f11(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622921"></a>

## boost::beast::http::detail::is_fields_helper::f12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 174 · prototype

```
decltype(void (std::declval<U &> ().set_keep_alive_impl (std::declval<unsigned> (),std::declval<bool> ())),std::true_type ()) boost::beast::http::detail::is_fields_helper::f12(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622922"></a>

## boost::beast::http::detail::is_fields_helper::f12

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/detail/type_traits.hpp, строка 179 · prototype

```
std::false_type boost::beast::http::detail::is_fields_helper::f12(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622923"></a>

## boost::beast::http::empty_body::size

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 54 · function

```
std::uint64_t boost::beast::http::empty_body::size(value_type)
```

AST · строки 54–57

```
56 Возвращает 0
```

<a id="sym-1622924"></a>

## boost::beast::http::empty_body::reader::reader

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 70 · function

```
boost::beast::http::empty_body::reader::reader(header<isRequest,Fields> &,value_type &)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1622925"></a>

## boost::beast::http::empty_body::reader::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 75 · function

```
void boost::beast::http::empty_body::reader::init(boost::optional<std::uint64_t> const &,error_code & ec)
```

AST · строки 75–78

```
77 Записывает в ec значение {}
```

<a id="sym-1622926"></a>

## boost::beast::http::empty_body::reader::put

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 82 · function

```
std::size_t boost::beast::http::empty_body::reader::put(ConstBufferSequence const &,error_code & ec)
```

AST · строки 82–87

```
85 Вызывает BOOST_BEAST_ASSIGN_EC(ec, error::unexpected_body)
86 Возвращает 0
```

<a id="sym-1622927"></a>

## boost::beast::http::empty_body::reader::finish

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 90 · function

```
void boost::beast::http::empty_body::reader::finish(error_code & ec)
```

AST · строки 90–93

```
92 Записывает в ec значение {}
```

<a id="sym-1622928"></a>

## boost::beast::http::empty_body::writer::writer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 111 · function

```
boost::beast::http::empty_body::writer::writer(header<isRequest,Fields> const &,value_type const &)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1622929"></a>

## boost::beast::http::empty_body::writer::init

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 116 · function

```
void boost::beast::http::empty_body::writer::init(error_code & ec)
```

AST · строки 116–119

```
118 Записывает в ec значение {}
```

<a id="sym-1622930"></a>

## boost::beast::http::empty_body::writer::get

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/empty_body.hpp, строка 122 · function

```
boost::optional<std::pair<const_buffers_type,bool>> boost::beast::http::empty_body::writer::get(error_code & ec)
```

AST · строки 122–126

```
124 Записывает в ec значение {}
125 Возвращает boost::none
```

<a id="sym-1622931"></a>

## boost::beast::http::to_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/field.hpp, строка 388 · prototype

```
BOOST_BEAST_DECL string_view boost::beast::http::to_string(field f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622932"></a>

## boost::beast::http::string_to_field

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/field.hpp, строка 399 · prototype

```
BOOST_BEAST_DECL field boost::beast::http::string_to_field(string_view s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622933"></a>

## boost::beast::http::operator <<

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/field.hpp, строка 404 · prototype

```
BOOST_BEAST_DECL std::ostream & boost::beast::http::operator <<(std::ostream & os,field f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622934"></a>

## boost::beast::http::basic_fields::value_type::data

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 87 · prototype

```
char * boost::beast::http::basic_fields::value_type::data() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623128)

<a id="sym-1622935"></a>

## boost::beast::http::basic_fields::value_type::buffer

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 90 · prototype

```
net::const_buffer boost::beast::http::basic_fields::value_type::buffer() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623129)

<a id="sym-1622936"></a>

## boost::beast::http::basic_fields::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 93 · prototype

```
boost::beast::http::basic_fields::value_type::value_type(field name,string_view sname,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623130)

<a id="sym-1622937"></a>

## boost::beast::http::basic_fields::value_type::value_type

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 98 · prototype

```
boost::beast::http::basic_fields::value_type::value_type(value_type const &)
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622938"></a>

## boost::beast::http::basic_fields::value_type::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 101 · prototype

```
value_type & boost::beast::http::basic_fields::value_type::operator =(value_type const &)
```

Явное объявление · строки 101–101

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1622939"></a>

## boost::beast::http::basic_fields::value_type::name

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 105 · prototype

```
field boost::beast::http::basic_fields::value_type::name() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623131)

<a id="sym-1622940"></a>

## boost::beast::http::basic_fields::value_type::name_string

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 109 · prototype

```
string_view const boost::beast::http::basic_fields::value_type::name_string() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623132)

<a id="sym-1622941"></a>

## boost::beast::http::basic_fields::value_type::value

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 113 · prototype

```
string_view const boost::beast::http::basic_fields::value_type::value() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623133)

<a id="sym-1622942"></a>

## boost::beast::http::basic_fields::key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 128 · function

```
bool boost::beast::http::basic_fields::key_compare::operator ()(string_view lhs,value_type const & rhs) const
```

AST · строки 128–137

```
132 Если (lhs.size() < rhs.name_string().size())
133   Возвращает true
134 Если (lhs.size() > rhs.name_string().size())
135   Возвращает false
136 Возвращает iless::operator()(lhs, rhs.name_string())
```

<a id="sym-1622943"></a>

## boost::beast::http::basic_fields::key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 141 · function

```
bool boost::beast::http::basic_fields::key_compare::operator ()(value_type const & lhs,string_view rhs) const
```

AST · строки 141–150

```
145 Если (lhs.name_string().size() < rhs.size())
146   Возвращает true
147 Если (lhs.name_string().size() > rhs.size())
148   Возвращает false
149 Возвращает iless::operator()(lhs.name_string(), rhs)
```

<a id="sym-1622944"></a>

## boost::beast::http::basic_fields::key_compare::operator ()

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 154 · function

```
bool boost::beast::http::basic_fields::key_compare::operator ()(value_type const & lhs,value_type const & rhs) const
```

AST · строки 154–163

```
158 Если (lhs.name_string().size() < rhs.name_string().size())
159   Возвращает true
160 Если (lhs.name_string().size() > rhs.name_string().size())
161   Возвращает false
162 Возвращает iless::operator()(lhs.name_string(), rhs.name_string())
```

<a id="sym-1622945"></a>

## boost::beast::http::basic_fields::element::element

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 183 · prototype

```
boost::beast::http::basic_fields::element::element(field name,string_view sname,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623134)

<a id="sym-1622946"></a>

## boost::beast::http::basic_fields::~basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 231 · prototype

```
boost::beast::http::basic_fields::~basic_fields()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623135)

Комментарий исходника

```
Destructor
```

<a id="sym-1622947"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 234 · prototype

```
boost::beast::http::basic_fields::basic_fields()
```

Явное объявление · строки 234–234

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1622948"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 241 · prototype

```
boost::beast::http::basic_fields::basic_fields(Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623136)

<a id="sym-1622949"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 248 · prototype

```
boost::beast::http::basic_fields::basic_fields(basic_fields &&)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623137)

Комментарий исходника

```
Move constructor.

The state of the moved-from object is
as if constructed using the same allocator.
```

<a id="sym-1622950"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 257 · prototype

```
boost::beast::http::basic_fields::basic_fields(basic_fields &&,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623138)

Комментарий исходника

```
Move constructor.

The state of the moved-from object is
as if constructed using the same allocator.

@param alloc The allocator to use.
```

<a id="sym-1622951"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 260 · prototype

```
boost::beast::http::basic_fields::basic_fields(basic_fields const &)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623139)

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1622952"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 266 · prototype

```
boost::beast::http::basic_fields::basic_fields(basic_fields const &,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623140)

Комментарий исходника

```
Copy constructor.

@param alloc The allocator to use.
```

<a id="sym-1622953"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 270 · prototype

```
boost::beast::http::basic_fields::basic_fields(basic_fields<OtherAlloc> const &)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623141)

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1622954"></a>

## boost::beast::http::basic_fields::basic_fields

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 277 · prototype

```
boost::beast::http::basic_fields::basic_fields(basic_fields<OtherAlloc> const &,Allocator const & alloc)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623142)

Комментарий исходника

```
Copy constructor.

@param alloc The allocator to use.
```

<a id="sym-1622955"></a>

## boost::beast::http::basic_fields::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 285 · prototype

```
basic_fields & boost::beast::http::basic_fields::operator =(basic_fields &&)
```

Комментарий исходника

```
Move assignment.

The state of the moved-from object is
as if constructed using the same allocator.
```

<a id="sym-1622956"></a>

## boost::beast::http::basic_fields::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 289 · prototype

```
basic_fields & boost::beast::http::basic_fields::operator =(basic_fields const &)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623144)

Комментарий исходника

```
Copy assignment.
```

<a id="sym-1622957"></a>

## boost::beast::http::basic_fields::operator =

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 293 · prototype

```
basic_fields & boost::beast::http::basic_fields::operator =(basic_fields<OtherAlloc> const &)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623145)

Комментарий исходника

```
Copy assignment.
```

<a id="sym-1622958"></a>

## boost::beast::http::basic_fields::get_allocator

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 308 · function

```
allocator_type boost::beast::http::basic_fields::get_allocator() const
```

Возвращает результат this->get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает this->get()
```

<a id="sym-1622959"></a>

## boost::beast::http::basic_fields::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 331 · prototype

```
string_view const boost::beast::http::basic_fields::at(field name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623146)

<a id="sym-1622960"></a>

## boost::beast::http::basic_fields::at

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 345 · prototype

```
string_view const boost::beast::http::basic_fields::at(string_view name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623147)

<a id="sym-1622961"></a>

## boost::beast::http::basic_fields::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 355 · prototype

```
string_view const boost::beast::http::basic_fields::operator [](field name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623148)

<a id="sym-1622962"></a>

## boost::beast::http::basic_fields::operator []

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 365 · prototype

```
string_view const boost::beast::http::basic_fields::operator [](string_view name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623149)

<a id="sym-1622963"></a>

## boost::beast::http::basic_fields::begin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 375 · function

```
const_iterator boost::beast::http::basic_fields::begin() const
```

Возвращает результат list_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает list_.cbegin()
```

<a id="sym-1622964"></a>

## boost::beast::http::basic_fields::end

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 382 · function

```
const_iterator boost::beast::http::basic_fields::end() const
```

Возвращает результат list_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 382–385

```
384 Возвращает list_.cend()
```

<a id="sym-1622965"></a>

## boost::beast::http::basic_fields::cbegin

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 389 · function

```
const_iterator boost::beast::http::basic_fields::cbegin() const
```

Возвращает результат list_.cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает list_.cbegin()
```

<a id="sym-1622966"></a>

## boost::beast::http::basic_fields::cend

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 396 · function

```
const_iterator boost::beast::http::basic_fields::cend() const
```

Возвращает результат list_.cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–399

```
398 Возвращает list_.cend()
```

<a id="sym-1622967"></a>

## boost::beast::http::basic_fields::empty

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 411 · function

```
bool boost::beast::http::basic_fields::empty() const
```

Возвращает результат list_.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает list_.empty()
```

<a id="sym-1622968"></a>

## boost::beast::http::basic_fields::clear

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 435 · prototype

```
void boost::beast::http::basic_fields::clear()
```

[Разбор связанной реализации](symbols-1624.md#sym-1623150)

<a id="sym-1622969"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 453 · prototype

```
void boost::beast::http::basic_fields::insert(field name,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623151)

<a id="sym-1622970"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 456 · prototype

```
void boost::beast::http::basic_fields::insert(field,std::nullptr_t)
```

Явное объявление · строки 456–456

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622971"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 476 · prototype

```
void boost::beast::http::basic_fields::insert(string_view name,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623152)

<a id="sym-1622972"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 479 · prototype

```
void boost::beast::http::basic_fields::insert(string_view,std::nullptr_t)
```

Явное объявление · строки 479–479

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622973"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 504 · prototype

```
void boost::beast::http::basic_fields::insert(field name,string_view name_string,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623154)

<a id="sym-1622974"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 508 · prototype

```
void boost::beast::http::basic_fields::insert(field,string_view,std::nullptr_t)
```

Явное объявление · строки 508–508

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622975"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 533 · prototype

```
void boost::beast::http::basic_fields::insert(field name,string_view name_string,string_view value,error_code & ec)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623153)

<a id="sym-1622976"></a>

## boost::beast::http::basic_fields::insert

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 537 · prototype

```
void boost::beast::http::basic_fields::insert(field,string_view,std::nullptr_t,error_code & ec)
```

Явное объявление · строки 537–537

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622977"></a>

## boost::beast::http::basic_fields::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 553 · prototype

```
void boost::beast::http::basic_fields::set(field name,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623155)

<a id="sym-1622978"></a>

## boost::beast::http::basic_fields::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 556 · prototype

```
void boost::beast::http::basic_fields::set(field,std::nullptr_t)
```

Явное объявление · строки 556–556

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622979"></a>

## boost::beast::http::basic_fields::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 574 · prototype

```
void boost::beast::http::basic_fields::set(string_view name,string_view value)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623156)

<a id="sym-1622980"></a>

## boost::beast::http::basic_fields::set

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 577 · prototype

```
void boost::beast::http::basic_fields::set(string_view,std::nullptr_t)
```

Явное объявление · строки 577–577

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1622981"></a>

## boost::beast::http::basic_fields::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 592 · prototype

```
const_iterator boost::beast::http::basic_fields::erase(const_iterator pos)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623157)

<a id="sym-1622982"></a>

## boost::beast::http::basic_fields::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 607 · prototype

```
std::size_t boost::beast::http::basic_fields::erase(field name)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623158)

<a id="sym-1622983"></a>

## boost::beast::http::basic_fields::erase

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 622 · prototype

```
std::size_t boost::beast::http::basic_fields::erase(string_view name)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623159)

<a id="sym-1622984"></a>

## boost::beast::http::basic_fields::swap

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 636 · prototype

```
void boost::beast::http::basic_fields::swap(basic_fields & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1622985"></a>

## boost::beast::http::basic_fields::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 655 · prototype

```
std::size_t boost::beast::http::basic_fields::count(field name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623163)

<a id="sym-1622986"></a>

## boost::beast::http::basic_fields::count

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 662 · prototype

```
std::size_t boost::beast::http::basic_fields::count(string_view name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623164)

<a id="sym-1622987"></a>

## boost::beast::http::basic_fields::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 675 · prototype

```
const_iterator boost::beast::http::basic_fields::find(field name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623165)

<a id="sym-1622988"></a>

## boost::beast::http::basic_fields::find

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 688 · prototype

```
const_iterator boost::beast::http::basic_fields::find(string_view name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623166)

<a id="sym-1622989"></a>

## boost::beast::http::basic_fields::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 706 · prototype

```
std::pair<const_iterator,const_iterator> boost::beast::http::basic_fields::equal_range(field name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623167)

<a id="sym-1622990"></a>

## boost::beast::http::basic_fields::equal_range

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 710 · prototype

```
std::pair<const_iterator,const_iterator> boost::beast::http::basic_fields::equal_range(string_view name) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623168)

<a id="sym-1622991"></a>

## boost::beast::http::basic_fields::key_comp

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 720 · function

```
key_compare boost::beast::http::basic_fields::key_comp() const
```

AST · строки 720–723

```
722 Возвращает key_compare{}
```

<a id="sym-1622992"></a>

## boost::beast::http::basic_fields::get_method_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 731 · prototype

```
string_view boost::beast::http::basic_fields::get_method_impl() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623172)

<a id="sym-1622993"></a>

## boost::beast::http::basic_fields::get_target_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 738 · prototype

```
string_view boost::beast::http::basic_fields::get_target_impl() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623173)

<a id="sym-1622994"></a>

## boost::beast::http::basic_fields::get_reason_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 745 · prototype

```
string_view boost::beast::http::basic_fields::get_reason_impl() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623174)

<a id="sym-1622995"></a>

## boost::beast::http::basic_fields::get_chunked_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 750 · prototype

```
bool boost::beast::http::basic_fields::get_chunked_impl() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623175)

<a id="sym-1622996"></a>

## boost::beast::http::basic_fields::get_keep_alive_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 755 · prototype

```
bool boost::beast::http::basic_fields::get_keep_alive_impl(unsigned version) const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623176)

<a id="sym-1622997"></a>

## boost::beast::http::basic_fields::has_content_length_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 760 · prototype

```
bool boost::beast::http::basic_fields::has_content_length_impl() const
```

[Разбор связанной реализации](symbols-1624.md#sym-1623177)

<a id="sym-1622998"></a>

## boost::beast::http::basic_fields::set_method_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 767 · prototype

```
void boost::beast::http::basic_fields::set_method_impl(string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623178)

<a id="sym-1622999"></a>

## boost::beast::http::basic_fields::set_target_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 774 · prototype

```
void boost::beast::http::basic_fields::set_target_impl(string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623179)

<a id="sym-1623000"></a>

## boost::beast::http::basic_fields::set_reason_impl

Source/ThirdParty/Boost/Deploy/boost-1.88.0/include/boost/beast/http/fields.hpp, строка 781 · prototype

```
void boost::beast::http::basic_fields::set_reason_impl(string_view s)
```

[Разбор связанной реализации](symbols-1624.md#sym-1623180)

