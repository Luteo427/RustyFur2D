# Записи 1790001–1791000

[По модулям](README.md) · [Предыдущий том](symbols-1790.md) · [Следующий том](symbols-1792.md)

<a id="sym-1790001"></a>

## Eigen::DenseCoeffsBase::copyPacket

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 280 · prototype

```
void Eigen::DenseCoeffsBase::copyPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790002"></a>

## Eigen::DenseCoeffsBase::copyPacketByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 281 · prototype

```
void Eigen::DenseCoeffsBase::copyPacketByOuterInner()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790003"></a>

## Eigen::DenseCoeffsBase::stride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 282 · prototype

```
void Eigen::DenseCoeffsBase::stride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790004"></a>

## Eigen::DenseCoeffsBase::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 283 · prototype

```
void Eigen::DenseCoeffsBase::innerStride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790005"></a>

## Eigen::DenseCoeffsBase::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 284 · prototype

```
void Eigen::DenseCoeffsBase::outerStride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790006"></a>

## Eigen::DenseCoeffsBase::rowStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 285 · prototype

```
void Eigen::DenseCoeffsBase::rowStride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790007"></a>

## Eigen::DenseCoeffsBase::colStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 286 · prototype

```
void Eigen::DenseCoeffsBase::colStride()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790008"></a>

## Eigen::DenseCoeffsBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 342 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::coeffRef(Index row,Index col)
```

Границы Ctags · строки 342–347

```
344 Вызывает eigen_internal_assert(row >= 0 && row < rows() && col >= 0 && col < cols())
346 Возвращает internal::evaluator<Derived>(derived()).coeffRef(row,col)
```

<a id="sym-1790009"></a>

## Eigen::DenseCoeffsBase::coeffRefByOuterInner

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 351 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::coeffRefByOuterInner(Index outer,Index inner)
```

AST · строки 351–355

```
353 Возвращает coeffRef(rowIndexByOuterInner(outer, inner), colIndexByOuterInner(outer, inner))
```

<a id="sym-1790010"></a>

## Eigen::DenseCoeffsBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 364 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::operator ()(Index row,Index col)
```

AST · строки 364–369

```
366 Вызывает eigen_assert(row >= 0 && row < rows() && col >= 0 && col < cols())
368 Возвращает coeffRef(row, col)
```

<a id="sym-1790011"></a>

## Eigen::DenseCoeffsBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 389 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::coeffRef(Index index)
```

AST с фрагментами · строки 389–395

```
391 Фрагмент с неоднозначным синтаксисом — EIGEN_STATIC_ASSERT(internal::evaluator<Derived>::Flags & LinearAccessBit, THIS_COEFFICIENT_ACCESSOR_TAKING_ONE_ACCESS_IS_ONLY_FOR_EXPRESSIONS_ALLOWING_LINEAR_ACCESS)
393 Вызывает eigen_internal_assert(index >= 0 && index < size())
394 Возвращает internal::evaluator<Derived>(derived()).coeffRef(index)
```

<a id="sym-1790012"></a>

## Eigen::DenseCoeffsBase::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 406 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::operator [](Index index)
```

AST с фрагментами · строки 406–412

```
408 Вызывает EIGEN_STATIC_ASSERT(Derived::IsVectorAtCompileTime, THE_BRACKET_OPERATOR_IS_ONLY_FOR_VECTORS__USE_THE_PARENTHESIS_OPERATOR_INSTEAD)
410 Вызывает eigen_assert(index >= 0 && index < size())
411 Возвращает coeffRef(index)
```

<a id="sym-1790013"></a>

## Eigen::DenseCoeffsBase::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 425 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::operator ()(Index index)
```

AST · строки 425–429

```
427 Вызывает eigen_assert(index >= 0 && index < size())
428 Возвращает coeffRef(index)
```

<a id="sym-1790014"></a>

## Eigen::DenseCoeffsBase::x

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 435 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::x()
```

AST · строки 435–435

```
435 Возвращает (*this)[0]
```

<a id="sym-1790015"></a>

## Eigen::DenseCoeffsBase::y

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 441 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::y()
```

AST · строки 441–445

```
443 Вызывает EIGEN_STATIC_ASSERT(Derived::SizeAtCompileTime==-1 || Derived::SizeAtCompileTime>=2, OUT_OF_RANGE_ACCESS)
444 Возвращает (*this)[1]
```

<a id="sym-1790016"></a>

## Eigen::DenseCoeffsBase::z

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 451 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::z()
```

AST · строки 451–455

```
453 Вызывает EIGEN_STATIC_ASSERT(Derived::SizeAtCompileTime==-1 || Derived::SizeAtCompileTime>=3, OUT_OF_RANGE_ACCESS)
454 Возвращает (*this)[2]
```

<a id="sym-1790017"></a>

## Eigen::DenseCoeffsBase::w

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 461 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::DenseCoeffsBase::w()
```

AST · строки 461–465

```
463 Вызывает EIGEN_STATIC_ASSERT(Derived::SizeAtCompileTime==-1 || Derived::SizeAtCompileTime>=4, OUT_OF_RANGE_ACCESS)
464 Возвращает (*this)[3]
```

<a id="sym-1790018"></a>

## Eigen::DenseCoeffsBase::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 499 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::innerStride() const
```

AST · строки 499–502

```
501 Возвращает derived().innerStride()
```

<a id="sym-1790019"></a>

## Eigen::DenseCoeffsBase::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 510 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::outerStride() const
```

AST · строки 510–513

```
512 Возвращает derived().outerStride()
```

<a id="sym-1790020"></a>

## Eigen::DenseCoeffsBase::stride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 516 · function

```
EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::stride() const
```

AST · строки 516–519

```
518 Возвращает Derived::IsVectorAtCompileTime ? innerStride() : outerStride()
```

<a id="sym-1790021"></a>

## Eigen::DenseCoeffsBase::rowStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 526 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::rowStride() const
```

AST · строки 526–529

```
528 Возвращает Derived::IsRowMajor ? outerStride() : innerStride()
```

<a id="sym-1790022"></a>

## Eigen::DenseCoeffsBase::colStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 536 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::colStride() const
```

AST · строки 536–539

```
538 Возвращает Derived::IsRowMajor ? innerStride() : outerStride()
```

<a id="sym-1790023"></a>

## Eigen::DenseCoeffsBase::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 574 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::innerStride() const
```

AST · строки 574–577

```
576 Возвращает derived().innerStride()
```

<a id="sym-1790024"></a>

## Eigen::DenseCoeffsBase::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 585 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::outerStride() const
```

AST · строки 585–588

```
587 Возвращает derived().outerStride()
```

<a id="sym-1790025"></a>

## Eigen::DenseCoeffsBase::stride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 591 · function

```
EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::stride() const
```

Границы Ctags · строки 591–594

```
593 Возвращает Derived::IsVectorAtCompileTime ? innerStride() : outerStride()
```

<a id="sym-1790026"></a>

## Eigen::DenseCoeffsBase::rowStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 601 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::rowStride() const
```

AST · строки 601–604

```
603 Возвращает Derived::IsRowMajor ? outerStride() : innerStride()
```

<a id="sym-1790027"></a>

## Eigen::DenseCoeffsBase::colStride

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 611 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseCoeffsBase::colStride() const
```

AST · строки 611–614

```
613 Возвращает Derived::IsRowMajor ? innerStride() : outerStride()
```

<a id="sym-1790028"></a>

## Eigen::internal::first_aligned_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 622 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::first_aligned_impl::run(const Derived &)
```

Границы Ctags · строки 622–623

```
623 Возвращает 0
```

<a id="sym-1790029"></a>

## Eigen::internal::first_aligned_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 629 · function

```
Index Eigen::internal::first_aligned_impl::run(const Derived & m)
```

AST · строки 629–632

```
631 Возвращает internal::first_aligned<Alignment>(m.data(), m.size())
```

<a id="sym-1790030"></a>

## Eigen::internal::first_aligned

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 643 · function

```
Index Eigen::internal::first_aligned(const DenseBase<Derived> & m)
```

AST · строки 643–647

```
645 Операция — enum { ReturnZero = (int(evaluator<Derived>::Alignment) >= Alignment) || !(Derived::Flags & DirectAccessBit) }
646 Возвращает first_aligned_impl<Alignment, Derived, ReturnZero>::run(m.derived())
```

<a id="sym-1790031"></a>

## Eigen::internal::first_default_aligned

Source/ThirdParty/Eigen/Eigen/src/Core/DenseCoeffsBase.h, строка 650 · function

```
Index Eigen::internal::first_default_aligned(const DenseBase<Derived> & m)
```

AST · строки 650–655

```
652 Операция — typedef typename Derived::Scalar Scalar;
653 Операция — typedef typename packet_traits<Scalar>::type DefaultPacketType;
654 Возвращает internal::first_aligned<int(unpacket_traits<DefaultPacketType>::alignment),Derived>(m)
```

<a id="sym-1790032"></a>

## Eigen::internal::check_static_allocation_size

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 29 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::check_static_allocation_size()
```

AST · строки 29–35

```
32 Ветка препроцессора — #if EIGEN_STACK_ALLOCATION_LIMIT
33   Вызывает EIGEN_STATIC_ASSERT(Size * sizeof(T) <= EIGEN_STACK_ALLOCATION_LIMIT, OBJECT_ALLOCATED_ON_STACK_IS_TOO_BIG)
```

<a id="sym-1790033"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 49 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array()
```

AST · строки 49–52

```
51 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790034"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 55 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array(constructor_without_unaligned_array_assert)
```

AST · строки 55–58

```
57 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790035"></a>

## Eigen::internal::eigen_unaligned_array_assert_workaround_gcc47

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 68 · function

```
EIGEN_ALWAYS_INLINE PtrType Eigen::internal::eigen_unaligned_array_assert_workaround_gcc47(PtrType array)
```

AST · строки 68–68

```
68 Возвращает array
```

<a id="sym-1790036"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 88 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array()
```

AST · строки 88–92

```
90 Вызывает EIGEN_MAKE_UNALIGNED_ARRAY_ASSERT(7)
91 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790037"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 95 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array(constructor_without_unaligned_array_assert)
```

AST · строки 95–98

```
97 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790038"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 107 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array()
```

AST · строки 107–111

```
109 Вызывает EIGEN_MAKE_UNALIGNED_ARRAY_ASSERT(15)
110 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790039"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 114 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array(constructor_without_unaligned_array_assert)
```

AST · строки 114–117

```
116 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790040"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 126 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array()
```

AST · строки 126–130

```
128 Вызывает EIGEN_MAKE_UNALIGNED_ARRAY_ASSERT(31)
129 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790041"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 133 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array(constructor_without_unaligned_array_assert)
```

AST · строки 133–136

```
135 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790042"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 145 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array()
```

AST · строки 145–149

```
147 Вызывает EIGEN_MAKE_UNALIGNED_ARRAY_ASSERT(63)
148 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790043"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 152 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array(constructor_without_unaligned_array_assert)
```

AST · строки 152–155

```
154 Вызывает check_static_allocation_size<T,Size>()
```

<a id="sym-1790044"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 162 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1790045"></a>

## Eigen::internal::plain_array::plain_array

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 163 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::plain_array::plain_array(constructor_without_unaligned_array_assert)
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1790046"></a>

## Eigen::internal::plain_array_helper::copy

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::plain_array_helper::copy(const plain_array<T,Size,MatrixOrArrayOptions,Alignment> & src,const Eigen::Index size,plain_array<T,Size,MatrixOrArrayOptions,Alignment> & dst)
```

Передаёт управление smart_copy с аргументами src.array, src.array + size, dst.array. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает smart_copy(src.array, src.array + size, dst.array)
```

<a id="sym-1790047"></a>

## Eigen::internal::plain_array_helper::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 176 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::plain_array_helper::swap(plain_array<T,Size,MatrixOrArrayOptions,Alignment> & a,const Eigen::Index a_size,plain_array<T,Size,MatrixOrArrayOptions,Alignment> & b,const Eigen::Index b_size)
```

AST · строки 176–187

```
178 Если (a_size < b_size)
179   Вызывает std::swap_ranges(b.array, b.array + a_size, a.array)
180   Вызывает smart_move(b.array + a_size, b.array + b_size, a.array + a_size)
181 Иначе
181   Если (a_size > b_size)
182     Вызывает std::swap_ranges(a.array, a.array + b_size, b.array)
183     Вызывает smart_move(a.array + b_size, a.array + a_size, b.array + b_size)
184   Иначе
185     Вызывает std::swap_ranges(a.array, a.array + a_size, b.array)
```

<a id="sym-1790048"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 211 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

AST с фрагментами · строки 211–213

```
212 Фрагмент с неоднозначным синтаксисом — EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN(Index size = Size)
```

<a id="sym-1790049"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 215 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

AST · строки 215–216

```
216 Инициализирует — : m_data(internal::constructor_without_unaligned_array_assert())
216 Пустое тело функции.
```

<a id="sym-1790050"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 219 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

AST с фрагментами · строки 219–221

```
219 Инициализирует — : m_data(other.m_data)
220 Фрагмент с неоднозначным синтаксисом — EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN(Index size = Size)
```

<a id="sym-1790051"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 223 · prototype

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage &)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790068)

<a id="sym-1790052"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 227 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 227–231

```
229 Если (this != &other)
229   Записывает в m_data значение other.m_data
230 Возвращает *this
```

<a id="sym-1790053"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 233 · prototype

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage &)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790069)

<a id="sym-1790054"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 237 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(DenseStorage && other)
```

Границы Ctags · строки 237–240

```
239 Пустое тело функции.
```

<a id="sym-1790055"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 241 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(DenseStorage && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIXSTORAGE_H
#if EIGEN_HAS_RVALUE_REFERENCES
#if !EIGEN_HAS_CXX11
```

Границы Ctags · строки 241–246

```
243 Если (this != &other)
244   Записывает в m_data значение std::move(other.m_data)
245 Возвращает *this
```

<a id="sym-1790056"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 248 · prototype

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(DenseStorage &&)
```

Явное объявление · строки 248–248

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1790057"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 249 · prototype

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(DenseStorage &&)
```

Явное объявление · строки 249–249

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1790058"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 252 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index size,Index rows,Index cols)
```

AST с фрагментами · строки 252–258

```
253 Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
254 Вызывает eigen_internal_assert(size==rows*cols && rows==_Rows && cols==_Cols)
255 Вызывает EIGEN_UNUSED_VARIABLE(size)
256 Вызывает EIGEN_UNUSED_VARIABLE(rows)
257 Вызывает EIGEN_UNUSED_VARIABLE(cols)
```

<a id="sym-1790059"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 259 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

Передаёт управление numext::swap с аргументами m_data, other.m_data. Сам вызов записан как отдельная инструкция.

AST · строки 259–261

```
260 Вызывает numext::swap(m_data, other.m_data)
```

<a id="sym-1790060"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 262 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::rows(void)
```

Границы Ctags · строки 262–262

```
262 Возвращает _Rows
```

<a id="sym-1790061"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 263 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::cols(void)
```

Границы Ctags · строки 263–263

```
263 Возвращает _Cols
```

<a id="sym-1790062"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 264 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::conservativeResize(Index,Index,Index)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-1790063"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 265 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::resize(Index,Index,Index)
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-1790064"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 266 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 266–266

```
266 Возвращает m_data.array
```

<a id="sym-1790065"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 267 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 267–267

```
267 Возвращает m_data.array
```

<a id="sym-1790066"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 274 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

AST · строки 274–274

```
274 Пустое тело функции.
```

<a id="sym-1790067"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 275 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

AST · строки 275–275

```
275 Пустое тело функции.
```

<a id="sym-1790068"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 276 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage &)
```

AST · строки 276–276

```
276 Пустое тело функции.
```

<a id="sym-1790069"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 277 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 277–277

```
277 Возвращает *this
```

<a id="sym-1790070"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 278 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index,Index,Index)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-1790071"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 279 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage &)
```

AST · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1790072"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 280 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::rows(void)
```

Границы Ctags · строки 280–280

```
280 Возвращает _Rows
```

<a id="sym-1790073"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 281 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::cols(void)
```

Границы Ctags · строки 281–281

```
281 Возвращает _Cols
```

<a id="sym-1790074"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 282 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::conservativeResize(Index,Index,Index)
```

AST · строки 282–282

```
282 Пустое тело функции.
```

<a id="sym-1790075"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 283 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::resize(Index,Index,Index)
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1790076"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 284 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 284–284

```
284 Возвращает 0
```

<a id="sym-1790077"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 285 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 285–285

```
285 Возвращает 0
```

<a id="sym-1790078"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 305 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

Границы Ctags · строки 305–305

```
305 Пустое тело функции.
```

<a id="sym-1790079"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 306 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

Границы Ctags · строки 306–307

```
307 Пустое тело функции.
```

<a id="sym-1790080"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 308 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

Передаёт управление internal::plain_array_helper::copy с аргументами other.m_data, m_rows * m_cols, m_data. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 308–312

```
311 Вызывает internal::plain_array_helper::copy(other.m_data, m_rows * m_cols, m_data)
```

<a id="sym-1790081"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 313 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 313–322

```
315 Если (this != &other)
317   Записывает в m_rows значение other.m_rows
318   Записывает в m_cols значение other.m_cols
319   Вызывает internal::plain_array_helper::copy(other.m_data, m_rows * m_cols, m_data)
321 Возвращает *this
```

<a id="sym-1790082"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 323 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index,Index rows,Index cols)
```

Границы Ctags · строки 323–323

```
323 Пустое тело функции.
```

<a id="sym-1790083"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 324 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

AST · строки 324–329

```
326 Вызывает internal::plain_array_helper::swap(m_data, m_rows * m_cols, other.m_data, other.m_rows * other.m_cols)
327 Вызывает numext::swap(m_rows,other.m_rows)
328 Вызывает numext::swap(m_cols,other.m_cols)
```

<a id="sym-1790084"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 330 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::rows() const
```

AST · строки 330–330

```
330 Возвращает m_rows
```

<a id="sym-1790085"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 331 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::cols() const
```

AST · строки 331–331

```
331 Возвращает m_cols
```

<a id="sym-1790086"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 332 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::conservativeResize(Index,Index rows,Index cols)
```

AST · строки 332–332

```
332 Записывает в m_rows значение rows
332 Записывает в m_cols значение cols
```

<a id="sym-1790087"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 333 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::resize(Index,Index rows,Index cols)
```

AST · строки 333–333

```
333 Записывает в m_rows значение rows
333 Записывает в m_cols значение cols
```

<a id="sym-1790088"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 334 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 334–334

```
334 Возвращает m_data.array
```

<a id="sym-1790089"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 335 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 335–335

```
335 Возвращает m_data.array
```

<a id="sym-1790090"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 344 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

Границы Ctags · строки 344–344

```
344 Пустое тело функции.
```

<a id="sym-1790091"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 345 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

Границы Ctags · строки 345–346

```
346 Пустое тело функции.
```

<a id="sym-1790092"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 347 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

Передаёт управление internal::plain_array_helper::copy с аргументами other.m_data, m_rows * _Cols, m_data. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 347–351

```
350 Вызывает internal::plain_array_helper::copy(other.m_data, m_rows * _Cols, m_data)
```

<a id="sym-1790093"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 353 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 353–361

```
355 Если (this != &other)
357   Записывает в m_rows значение other.m_rows
358   Вызывает internal::plain_array_helper::copy(other.m_data, m_rows * _Cols, m_data)
360 Возвращает *this
```

<a id="sym-1790094"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 362 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index,Index rows,Index)
```

Границы Ctags · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-1790095"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 363 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

AST · строки 363–367

```
365 Вызывает internal::plain_array_helper::swap(m_data, m_rows * _Cols, other.m_data, other.m_rows * _Cols)
366 Вызывает numext::swap(m_rows, other.m_rows)
```

<a id="sym-1790096"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 368 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::rows(void) const
```

Границы Ctags · строки 368–368

```
368 Возвращает m_rows
```

<a id="sym-1790097"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 369 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::cols(void) const
```

Границы Ctags · строки 369–369

```
369 Возвращает _Cols
```

<a id="sym-1790098"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 370 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::conservativeResize(Index,Index rows,Index)
```

Выполняет присваивание m_rows из rows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–370

```
370 Записывает в m_rows значение rows
```

<a id="sym-1790099"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 371 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::resize(Index,Index rows,Index)
```

Выполняет присваивание m_rows из rows. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 371–371

```
371 Записывает в m_rows значение rows
```

<a id="sym-1790100"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 372 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 372–372

```
372 Возвращает m_data.array
```

<a id="sym-1790101"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 373 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 373–373

```
373 Возвращает m_data.array
```

<a id="sym-1790102"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 382 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

Границы Ctags · строки 382–382

```
382 Пустое тело функции.
```

<a id="sym-1790103"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 383 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

Границы Ctags · строки 383–384

```
384 Пустое тело функции.
```

<a id="sym-1790104"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 385 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

Передаёт управление internal::plain_array_helper::copy с аргументами other.m_data, _Rows * m_cols, m_data. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 385–389

```
388 Вызывает internal::plain_array_helper::copy(other.m_data, _Rows * m_cols, m_data)
```

<a id="sym-1790105"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 390 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 390–398

```
392 Если (this != &other)
394   Записывает в m_cols значение other.m_cols
395   Вызывает internal::plain_array_helper::copy(other.m_data, _Rows * m_cols, m_data)
397 Возвращает *this
```

<a id="sym-1790106"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 399 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index,Index,Index cols)
```

Границы Ctags · строки 399–399

```
399 Пустое тело функции.
```

<a id="sym-1790107"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 400 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

AST · строки 400–403

```
401 Вызывает internal::plain_array_helper::swap(m_data, _Rows * m_cols, other.m_data, _Rows * other.m_cols)
402 Вызывает numext::swap(m_cols, other.m_cols)
```

<a id="sym-1790108"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 404 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::rows(void) const
```

Границы Ctags · строки 404–404

```
404 Возвращает _Rows
```

<a id="sym-1790109"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 405 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::cols(void) const
```

Границы Ctags · строки 405–405

```
405 Возвращает m_cols
```

<a id="sym-1790110"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 406 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::conservativeResize(Index,Index,Index cols)
```

Выполняет присваивание m_cols из cols. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 406–406

```
406 Записывает в m_cols значение cols
```

<a id="sym-1790111"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 407 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::resize(Index,Index,Index cols)
```

Выполняет присваивание m_cols из cols. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 407–407

```
407 Записывает в m_cols значение cols
```

<a id="sym-1790112"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 408 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 408–408

```
408 Возвращает m_data.array
```

<a id="sym-1790113"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 409 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 409–409

```
409 Возвращает m_data.array
```

<a id="sym-1790114"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 419 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

Границы Ctags · строки 419–419

```
419 Пустое тело функции.
```

<a id="sym-1790115"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 420 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

Границы Ctags · строки 420–421

```
421 Пустое тело функции.
```

<a id="sym-1790116"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 422 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index size,Index rows,Index cols)
```

Границы Ctags с фрагментами · строки 422–427

```
425 Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
426 Вызывает eigen_internal_assert(size==rows*cols && rows>=0 && cols >=0)
```

<a id="sym-1790117"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 428 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

Границы Ctags с фрагментами · строки 428–435

```
433 Фрагмент с неоднозначным синтаксисом — EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN(Index size = m_rows*m_cols)
434 Вызывает internal::smart_copy(other.m_data, other.m_data+other.m_rows*other.m_cols, m_data)
```

<a id="sym-1790118"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 436 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 436–444

```
438 Если (this != &other)
440   Объявляет — DenseStorage tmp(other);
441   Вызывает this->swap(tmp)
443 Возвращает *this
```

<a id="sym-1790119"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 447 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(DenseStorage && other)
```

AST · строки 447–455

```
448 Инициализирует — : m_data(std::move(other.m_data)) , m_rows(std::move(other.m_rows)) , m_cols(std::move(other.m_cols))
452 Записывает в other.m_data значение nullptr
453 Записывает в other.m_rows значение 0
454 Записывает в other.m_cols значение 0
```

<a id="sym-1790120"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 457 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(DenseStorage && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIXSTORAGE_H
#if EIGEN_HAS_RVALUE_REFERENCES
```

Границы Ctags · строки 457–463

```
459 Вызывает numext::swap(m_data, other.m_data)
460 Вызывает numext::swap(m_rows, other.m_rows)
461 Вызывает numext::swap(m_cols, other.m_cols)
462 Возвращает *this
```

<a id="sym-1790121"></a>

## Eigen::DenseStorage::~DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 465 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::~DenseStorage()
```

AST · строки 465–465

```
465 Вызывает internal::conditional_aligned_delete_auto<T,(_Options&DontAlign)==0>(m_data, m_rows*m_cols)
```

<a id="sym-1790122"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 466 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

AST · строки 466–471

```
468 Вызывает numext::swap(m_data,other.m_data)
469 Вызывает numext::swap(m_rows,other.m_rows)
470 Вызывает numext::swap(m_cols,other.m_cols)
```

<a id="sym-1790123"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 472 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::rows(void) const
```

Границы Ctags · строки 472–472

```
472 Возвращает m_rows
```

<a id="sym-1790124"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 473 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::cols(void) const
```

Границы Ctags · строки 473–473

```
473 Возвращает m_cols
```

<a id="sym-1790125"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 474 · function

```
void Eigen::DenseStorage::conservativeResize(Index size,Index rows,Index cols)
```

AST · строки 474–479

```
476 Записывает в m_data значение internal::conditional_aligned_realloc_new_auto<T,(_Options&DontAlign)==0>(m_data, size, m_rows*m_cols)
477 Записывает в m_rows значение rows
478 Записывает в m_cols значение cols
```

<a id="sym-1790126"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 480 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::resize(Index size,Index rows,Index cols)
```

AST с фрагментами · строки 480–493

```
482 Если (size != m_rows*m_cols)
484   Вызывает internal::conditional_aligned_delete_auto<T,(_Options&DontAlign)==0>(m_data, m_rows*m_cols)
485   Если (size>0)
486     Записывает в m_data значение internal::conditional_aligned_new_auto<T,(_Options&DontAlign)==0>(size)
487   Иначе
488     Записывает в m_data значение 0
489   Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
491 Записывает в m_rows значение rows
492 Записывает в m_cols значение cols
```

<a id="sym-1790127"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 494 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 494–494

```
494 Возвращает m_data
```

<a id="sym-1790128"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 495 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 495–495

```
495 Возвращает m_data
```

<a id="sym-1790129"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 504 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

Границы Ctags · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1790130"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 505 · function

```
Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

AST · строки 505–505

```
505 Инициализирует — : m_data(0), m_cols(0)
505 Пустое тело функции.
```

<a id="sym-1790131"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 506 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index size,Index rows,Index cols)
```

Границы Ctags с фрагментами · строки 506–511

```
508 Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
509 Вызывает eigen_internal_assert(size==rows*cols && rows==_Rows && cols >=0)
510 Вызывает EIGEN_UNUSED_VARIABLE(rows)
```

<a id="sym-1790132"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 512 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

Границы Ctags с фрагментами · строки 512–518

```
516 Фрагмент с неоднозначным синтаксисом — EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN(Index size = m_cols*_Rows)
517 Вызывает internal::smart_copy(other.m_data, other.m_data+_Rows*m_cols, m_data)
```

<a id="sym-1790133"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 519 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 519–527

```
521 Если (this != &other)
523   Объявляет — DenseStorage tmp(other);
524   Вызывает this->swap(tmp)
526 Возвращает *this
```

<a id="sym-1790134"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 530 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(DenseStorage && other)
```

AST · строки 530–536

```
531 Инициализирует — : m_data(std::move(other.m_data)) , m_cols(std::move(other.m_cols))
534 Записывает в other.m_data значение nullptr
535 Записывает в other.m_cols значение 0
```

<a id="sym-1790135"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 538 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(DenseStorage && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIXSTORAGE_H
#if EIGEN_HAS_RVALUE_REFERENCES
```

Границы Ctags · строки 538–543

```
540 Вызывает numext::swap(m_data, other.m_data)
541 Вызывает numext::swap(m_cols, other.m_cols)
542 Возвращает *this
```

<a id="sym-1790136"></a>

## Eigen::DenseStorage::~DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 545 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::~DenseStorage()
```

AST · строки 545–545

```
545 Вызывает internal::conditional_aligned_delete_auto<T,(_Options&DontAlign)==0>(m_data, _Rows*m_cols)
```

<a id="sym-1790137"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 546 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

AST · строки 546–549

```
547 Вызывает numext::swap(m_data,other.m_data)
548 Вызывает numext::swap(m_cols,other.m_cols)
```

<a id="sym-1790138"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 550 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::rows(void)
```

Границы Ctags · строки 550–550

```
550 Возвращает _Rows
```

<a id="sym-1790139"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 551 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::cols(void) const
```

Границы Ctags · строки 551–551

```
551 Возвращает m_cols
```

<a id="sym-1790140"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 552 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::conservativeResize(Index size,Index,Index cols)
```

AST · строки 552–556

```
554 Записывает в m_data значение internal::conditional_aligned_realloc_new_auto<T,(_Options&DontAlign)==0>(m_data, size, _Rows*m_cols)
555 Записывает в m_cols значение cols
```

<a id="sym-1790141"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 557 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DenseStorage::resize(Index size,Index,Index cols)
```

AST с фрагментами · строки 557–569

```
559 Если (size != _Rows*m_cols)
561   Вызывает internal::conditional_aligned_delete_auto<T,(_Options&DontAlign)==0>(m_data, _Rows*m_cols)
562   Если (size>0)
563     Записывает в m_data значение internal::conditional_aligned_new_auto<T,(_Options&DontAlign)==0>(size)
564   Иначе
565     Записывает в m_data значение 0
566   Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
568 Записывает в m_cols значение cols
```

<a id="sym-1790142"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 570 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 570–570

```
570 Возвращает m_data
```

<a id="sym-1790143"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 571 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 571–571

```
571 Возвращает m_data
```

<a id="sym-1790144"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 580 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage()
```

Границы Ctags · строки 580–580

```
580 Пустое тело функции.
```

<a id="sym-1790145"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 581 · function

```
Eigen::DenseStorage::DenseStorage(internal::constructor_without_unaligned_array_assert)
```

AST · строки 581–581

```
581 Инициализирует — : m_data(0), m_rows(0)
581 Пустое тело функции.
```

<a id="sym-1790146"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 582 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(Index size,Index rows,Index cols)
```

Границы Ctags с фрагментами · строки 582–587

```
584 Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
585 Вызывает eigen_internal_assert(size==rows*cols && rows>=0 && cols == _Cols)
586 Вызывает EIGEN_UNUSED_VARIABLE(cols)
```

<a id="sym-1790147"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 588 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(const DenseStorage & other)
```

Границы Ctags с фрагментами · строки 588–594

```
592 Фрагмент с неоднозначным синтаксисом — EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN(Index size = m_rows*_Cols)
593 Вызывает internal::smart_copy(other.m_data, other.m_data+other.m_rows*_Cols, m_data)
```

<a id="sym-1790148"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 595 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(const DenseStorage & other)
```

Границы Ctags · строки 595–603

```
597 Если (this != &other)
599   Объявляет — DenseStorage tmp(other);
600   Вызывает this->swap(tmp)
602 Возвращает *this
```

<a id="sym-1790149"></a>

## Eigen::DenseStorage::DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 606 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::DenseStorage(DenseStorage && other)
```

AST · строки 606–612

```
607 Инициализирует — : m_data(std::move(other.m_data)) , m_rows(std::move(other.m_rows))
610 Записывает в other.m_data значение nullptr
611 Записывает в other.m_rows значение 0
```

<a id="sym-1790150"></a>

## Eigen::DenseStorage::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 614 · function

```
EIGEN_DEVICE_FUNC DenseStorage & Eigen::DenseStorage::operator =(DenseStorage && other)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATRIXSTORAGE_H
#if EIGEN_HAS_RVALUE_REFERENCES
```

Границы Ctags · строки 614–619

```
616 Вызывает numext::swap(m_data, other.m_data)
617 Вызывает numext::swap(m_rows, other.m_rows)
618 Возвращает *this
```

<a id="sym-1790151"></a>

## Eigen::DenseStorage::~DenseStorage

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 621 · function

```
EIGEN_DEVICE_FUNC Eigen::DenseStorage::~DenseStorage()
```

AST · строки 621–621

```
621 Вызывает internal::conditional_aligned_delete_auto<T,(_Options&DontAlign)==0>(m_data, _Cols*m_rows)
```

<a id="sym-1790152"></a>

## Eigen::DenseStorage::swap

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 622 · function

```
EIGEN_DEVICE_FUNC void Eigen::DenseStorage::swap(DenseStorage & other)
```

AST · строки 622–625

```
623 Вызывает numext::swap(m_data,other.m_data)
624 Вызывает numext::swap(m_rows,other.m_rows)
```

<a id="sym-1790153"></a>

## Eigen::DenseStorage::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 626 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DenseStorage::rows(void) const
```

Границы Ctags · строки 626–626

```
626 Возвращает m_rows
```

<a id="sym-1790154"></a>

## Eigen::DenseStorage::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 627 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::DenseStorage::cols(void)
```

AST · строки 627–627

```
627 Возвращает _Cols
```

<a id="sym-1790155"></a>

## Eigen::DenseStorage::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 628 · function

```
void Eigen::DenseStorage::conservativeResize(Index size,Index rows,Index)
```

AST · строки 628–632

```
630 Записывает в m_data значение internal::conditional_aligned_realloc_new_auto<T,(_Options&DontAlign)==0>(m_data, size, m_rows*_Cols)
631 Записывает в m_rows значение rows
```

<a id="sym-1790156"></a>

## Eigen::DenseStorage::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 633 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::DenseStorage::resize(Index size,Index rows,Index)
```

AST с фрагментами · строки 633–645

```
635 Если (size != m_rows*_Cols)
637   Вызывает internal::conditional_aligned_delete_auto<T,(_Options&DontAlign)==0>(m_data, _Cols*m_rows)
638   Если (size>0)
639     Записывает в m_data значение internal::conditional_aligned_new_auto<T,(_Options&DontAlign)==0>(size)
640   Иначе
641     Записывает в m_data значение 0
642   Вызывает EIGEN_INTERNAL_DENSE_STORAGE_CTOR_PLUGIN({})
644 Записывает в m_rows значение rows
```

<a id="sym-1790157"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 646 · function

```
EIGEN_DEVICE_FUNC const T * Eigen::DenseStorage::data() const
```

AST · строки 646–646

```
646 Возвращает m_data
```

<a id="sym-1790158"></a>

## Eigen::DenseStorage::data

Source/ThirdParty/Eigen/Eigen/src/Core/DenseStorage.h, строка 647 · function

```
EIGEN_DEVICE_FUNC T * Eigen::DenseStorage::data()
```

AST · строки 647–647

```
647 Возвращает m_data
```

<a id="sym-1790159"></a>

## Eigen::Diagonal::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 70 · function

```
Eigen::Diagonal::EIGEN_DENSE_PUBLIC_INTERFACE(Diagonal)
```

Границы Ctags · строки 70–76

```
75 Вызывает eigen_assert( a_index <= m_matrix.cols() && -a_index <= m_matrix.rows() )
```

<a id="sym-1790160"></a>

## Eigen::Diagonal::EIGEN_INHERIT_ASSIGNMENT_OPERATORS

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 78 · function

```
Eigen::Diagonal::EIGEN_INHERIT_ASSIGNMENT_OPERATORS(Diagonal)
```

Границы Ctags · строки 78–85

```
83 Возвращает m_index.value()<0 ? numext::mini<Index>(m_matrix.cols(),m_matrix.rows()+m_index.value()) : numext::mini<Index>(m_matrix.rows(),m_matrix.cols()-m_index.value())
```

<a id="sym-1790161"></a>

## Eigen::Diagonal::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 88 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Diagonal::cols() const
```

Границы Ctags · строки 88–88

```
88 Возвращает 1
```

<a id="sym-1790162"></a>

## Eigen::Diagonal::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 91 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Diagonal::innerStride() const
```

AST · строки 91–93

```
92 Возвращает m_matrix.outerStride() + 1
```

<a id="sym-1790163"></a>

## Eigen::Diagonal::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 96 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Diagonal::outerStride() const
```

AST · строки 96–96

```
96 Возвращает 0
```

<a id="sym-1790164"></a>

## Eigen::Diagonal::data

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 105 · function

```
EIGEN_DEVICE_FUNC ScalarWithConstIfNotLvalue * Eigen::Diagonal::data()
```

AST · строки 105–105

```
105 Возвращает &(m_matrix.coeffRef(rowOffset(), colOffset()))
```

<a id="sym-1790165"></a>

## Eigen::Diagonal::data

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 107 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::Diagonal::data() const
```

AST · строки 107–107

```
107 Возвращает &(m_matrix.coeffRef(rowOffset(), colOffset()))
```

<a id="sym-1790166"></a>

## Eigen::Diagonal::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 110 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Diagonal::coeffRef(Index row,Index)
```

Границы Ctags с фрагментами · строки 110–114

```
112 Вызывает EIGEN_STATIC_ASSERT_LVALUE(MatrixType)
113 Возвращает m_matrix.coeffRef(row+rowOffset(), row+colOffset())
```

<a id="sym-1790167"></a>

## Eigen::Diagonal::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 117 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::Diagonal::coeffRef(Index row,Index) const
```

Границы Ctags · строки 117–120

```
119 Возвращает m_matrix.coeffRef(row+rowOffset(), row+colOffset())
```

<a id="sym-1790168"></a>

## Eigen::Diagonal::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 123 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::Diagonal::coeff(Index row,Index) const
```

AST · строки 123–126

```
125 Возвращает m_matrix.coeff(row+rowOffset(), row+colOffset())
```

<a id="sym-1790169"></a>

## Eigen::Diagonal::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 129 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Diagonal::coeffRef(Index idx)
```

Границы Ctags с фрагментами · строки 129–133

```
131 Вызывает EIGEN_STATIC_ASSERT_LVALUE(MatrixType)
132 Возвращает m_matrix.coeffRef(idx+rowOffset(), idx+colOffset())
```

<a id="sym-1790170"></a>

## Eigen::Diagonal::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 136 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::Diagonal::coeffRef(Index idx) const
```

Границы Ctags · строки 136–139

```
138 Возвращает m_matrix.coeffRef(idx+rowOffset(), idx+colOffset())
```

<a id="sym-1790171"></a>

## Eigen::Diagonal::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 142 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::Diagonal::coeff(Index idx) const
```

AST · строки 142–145

```
144 Возвращает m_matrix.coeff(idx+rowOffset(), idx+colOffset())
```

<a id="sym-1790172"></a>

## Eigen::Diagonal::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 149 · function

```
EIGEN_DEVICE_FUNC const typename internal::remove_all<typename MatrixType::Nested>::type & Eigen::Diagonal::nestedExpression() const
```

AST · строки 149–152

```
151 Возвращает m_matrix
```

<a id="sym-1790173"></a>

## Eigen::Diagonal::index

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 155 · function

```
EIGEN_DEVICE_FUNC Index Eigen::Diagonal::index() const
```

Возвращает результат m_index.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает m_index.value()
```

<a id="sym-1790174"></a>

## Eigen::Diagonal::absDiagIndex

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 167 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::Diagonal::absDiagIndex() const
```

AST · строки 167–167

```
167 Возвращает m_index.value()>0 ? m_index.value() : -m_index.value()
```

<a id="sym-1790175"></a>

## Eigen::Diagonal::rowOffset

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 169 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::Diagonal::rowOffset() const
```

AST · строки 169–169

```
169 Возвращает m_index.value()>0 ? 0 : -m_index.value()
```

<a id="sym-1790176"></a>

## Eigen::Diagonal::colOffset

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 171 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::Diagonal::colOffset() const
```

AST · строки 171–171

```
171 Возвращает m_index.value()>0 ? m_index.value() : 0
```

<a id="sym-1790177"></a>

## Eigen::Diagonal::packet

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 173 · prototype

```
MatrixType::PacketReturnType Eigen::Diagonal::packet(Index) const
```

Комментарий исходника

```
trigger a compile-time error if someone try to call packet
```

<a id="sym-1790178"></a>

## Eigen::Diagonal::packet

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 174 · prototype

```
MatrixType::PacketReturnType Eigen::Diagonal::packet(Index,Index) const
```

Комментарий исходника

```
trigger a compile-time error if someone try to call packet
```

<a id="sym-1790179"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 187 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::DiagonalReturnType Eigen::MatrixBase::diagonal()
```

AST · строки 187–190

```
189 Возвращает DiagonalReturnType(derived())
```

<a id="sym-1790180"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 195 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::ConstDiagonalReturnType Eigen::MatrixBase::diagonal() const
```

AST · строки 195–198

```
197 Возвращает ConstDiagonalReturnType(derived())
```

<a id="sym-1790181"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 213 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::DiagonalDynamicIndexReturnType Eigen::MatrixBase::diagonal(Index index)
```

AST · строки 213–216

```
215 Возвращает DiagonalDynamicIndexReturnType(derived(), index)
```

<a id="sym-1790182"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 221 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::ConstDiagonalDynamicIndexReturnType Eigen::MatrixBase::diagonal(Index index) const
```

AST · строки 221–224

```
223 Возвращает ConstDiagonalDynamicIndexReturnType(derived(), index)
```

<a id="sym-1790183"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 241 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::DiagonalIndexReturnType::Type Eigen::MatrixBase::diagonal()
```

AST с фрагментами · строки 241–244

```
243 Возвращает typename DiagonalIndexReturnType<Index_>::Type(derived())
```

<a id="sym-1790184"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/Diagonal.h, строка 251 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::ConstDiagonalIndexReturnType::Type Eigen::MatrixBase::diagonal() const
```

AST с фрагментами · строки 251–254

```
253 Возвращает typename ConstDiagonalIndexReturnType<Index_>::Type(derived())
```

<a id="sym-1790185"></a>

## Eigen::DiagonalBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 41 · function

```
EIGEN_DEVICE_FUNC const Derived & Eigen::DiagonalBase::derived() const
```

Границы Ctags · строки 41–41

```
41 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1790186"></a>

## Eigen::DiagonalBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 43 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::DiagonalBase::derived()
```

Границы Ctags · строки 43–43

```
43 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1790187"></a>

## Eigen::DiagonalBase::toDenseMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 46 · function

```
EIGEN_DEVICE_FUNC DenseMatrixType Eigen::DiagonalBase::toDenseMatrix() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает derived()
```

<a id="sym-1790188"></a>

## Eigen::DiagonalBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 49 · function

```
EIGEN_DEVICE_FUNC const DiagonalVectorType & Eigen::DiagonalBase::diagonal() const
```

Границы Ctags · строки 49–49

```
49 Возвращает derived().diagonal()
```

<a id="sym-1790189"></a>

## Eigen::DiagonalBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 51 · function

```
EIGEN_DEVICE_FUNC DiagonalVectorType & Eigen::DiagonalBase::diagonal()
```

Границы Ctags · строки 51–51

```
51 Возвращает derived().diagonal()
```

<a id="sym-1790190"></a>

## Eigen::DiagonalBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 54 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DiagonalBase::rows() const
```

AST · строки 54–54

```
54 Возвращает diagonal().size()
```

<a id="sym-1790191"></a>

## Eigen::DiagonalBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 56 · function

```
EIGEN_DEVICE_FUNC Index Eigen::DiagonalBase::cols() const
```

AST · строки 56–56

```
56 Возвращает diagonal().size()
```

<a id="sym-1790192"></a>

## Eigen::DiagonalBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 61 · function

```
EIGEN_DEVICE_FUNC const Product<Derived,MatrixDerived,LazyProduct> Eigen::DiagonalBase::operator *(const MatrixBase<MatrixDerived> & matrix) const
```

AST · строки 61–64

```
63 Возвращает Product<Derived, MatrixDerived, LazyProduct>(derived(),matrix.derived())
```

<a id="sym-1790193"></a>

## Eigen::DiagonalBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 69 · function

```
EIGEN_DEVICE_FUNC const InverseReturnType Eigen::DiagonalBase::inverse() const
```

AST · строки 69–72

```
71 Возвращает InverseReturnType(diagonal().cwiseInverse())
```

<a id="sym-1790194"></a>

## Eigen::DiagonalBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 76 · function

```
EIGEN_DEVICE_FUNC const DiagonalWrapper<const EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE (DiagonalVectorType,Scalar,product)> Eigen::DiagonalBase::operator *(const Scalar & scalar) const
```

AST · строки 76–79

```
78 Возвращает DiagonalWrapper<const EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE(DiagonalVectorType,Scalar,product) >(diagonal() * scalar)
```

<a id="sym-1790195"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 82 · function

```
EIGEN_DEVICE_FUNC const DiagonalWrapper<const EIGEN_SCALAR_BINARYOP_EXPR_RETURN_TYPE (Scalar,DiagonalVectorType,product)> Eigen::operator *(const Scalar & scalar,const DiagonalBase & other)
```

AST · строки 82–85

```
84 Возвращает DiagonalWrapper<const EIGEN_SCALAR_BINARYOP_EXPR_RETURN_TYPE(Scalar,DiagonalVectorType,product) >(scalar * other.diagonal())
```

<a id="sym-1790196"></a>

## Eigen::DiagonalBase::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 94 · function

```
EIGEN_DEVICE_FUNC unspecified_expression_type Eigen::DiagonalBase::operator +(const DiagonalBase<OtherDerived> & other) const
```

AST · строки 94–97

```
96 Возвращает (diagonal() + other.diagonal()).asDiagonal()
```

<a id="sym-1790197"></a>

## Eigen::DiagonalBase::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 106 · function

```
EIGEN_DEVICE_FUNC unspecified_expression_type Eigen::DiagonalBase::operator -(const DiagonalBase<OtherDerived> & other) const
```

AST · строки 106–109

```
108 Возвращает (diagonal() - other.diagonal()).asDiagonal()
```

<a id="sym-1790198"></a>

## Eigen::DiagonalMatrix::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 160 · function

```
EIGEN_DEVICE_FUNC const DiagonalVectorType & Eigen::DiagonalMatrix::diagonal() const
```

Границы Ctags · строки 160–160

```
160 Возвращает m_diagonal
```

<a id="sym-1790199"></a>

## Eigen::DiagonalMatrix::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 163 · function

```
EIGEN_DEVICE_FUNC DiagonalVectorType & Eigen::DiagonalMatrix::diagonal()
```

Границы Ctags · строки 163–163

```
163 Возвращает m_diagonal
```

<a id="sym-1790200"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 167 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalMatrix::DiagonalMatrix()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1790201"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 171 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalMatrix::DiagonalMatrix(Index dim)
```

AST · строки 171–171

```
171 Инициализирует — : m_diagonal(dim)
171 Пустое тело функции.
```

<a id="sym-1790202"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 175 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalMatrix::DiagonalMatrix(const Scalar & x,const Scalar & y)
```

AST · строки 175–175

```
175 Инициализирует — : m_diagonal(x,y)
175 Пустое тело функции.
```

<a id="sym-1790203"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 179 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalMatrix::DiagonalMatrix(const Scalar & x,const Scalar & y,const Scalar & z)
```

AST · строки 179–179

```
179 Инициализирует — : m_diagonal(x,y,z)
179 Пустое тело функции.
```

<a id="sym-1790204"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 194 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::DiagonalMatrix::DiagonalMatrix(const Scalar & a0,const Scalar & a1,const Scalar & a2,const ArgTypes &...args)
```

AST · строки 194–195

```
195 Инициализирует — : m_diagonal(a0, a1, a2, args...)
195 Пустое тело функции.
```

<a id="sym-1790205"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 201 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::DiagonalMatrix::DiagonalMatrix(const std::initializer_list<std::initializer_list<Scalar>> & list)
```

AST · строки 201–202

```
202 Инициализирует — : m_diagonal(list)
202 Пустое тело функции.
```

<a id="sym-1790206"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 208 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalMatrix::DiagonalMatrix(const DiagonalBase<OtherDerived> & other)
```

AST · строки 208–208

```
208 Инициализирует — : m_diagonal(other.diagonal())
208 Пустое тело функции.
```

<a id="sym-1790207"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 212 · function

```
Eigen::DiagonalMatrix::DiagonalMatrix(const DiagonalMatrix & other)
```

AST · строки 212–212

```
212 Инициализирует — : m_diagonal(other.diagonal())
212 Пустое тело функции.
```

<a id="sym-1790208"></a>

## Eigen::DiagonalMatrix::DiagonalMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 218 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalMatrix::DiagonalMatrix(const MatrixBase<OtherDerived> & other)
```

AST · строки 218–219

```
218 Инициализирует — : m_diagonal(other)
219 Пустое тело функции.
```

<a id="sym-1790209"></a>

## Eigen::DiagonalMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 224 · function

```
EIGEN_DEVICE_FUNC DiagonalMatrix & Eigen::DiagonalMatrix::operator =(const DiagonalBase<OtherDerived> & other)
```

Границы Ctags · строки 224–228

```
226 Записывает в m_diagonal значение other.diagonal()
227 Возвращает *this
```

<a id="sym-1790210"></a>

## Eigen::DiagonalMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 235 · function

```
EIGEN_DEVICE_FUNC DiagonalMatrix & Eigen::DiagonalMatrix::operator =(const DiagonalMatrix & other)
```

Границы Ctags · строки 235–239

```
237 Записывает в m_diagonal значение other.diagonal()
238 Возвращает *this
```

<a id="sym-1790211"></a>

## Eigen::DiagonalMatrix::resize

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 244 · function

```
EIGEN_DEVICE_FUNC void Eigen::DiagonalMatrix::resize(Index size)
```

Передаёт управление m_diagonal.resize с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 244–244

```
244 Вызывает m_diagonal.resize(size)
```

<a id="sym-1790212"></a>

## Eigen::DiagonalMatrix::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 247 · function

```
EIGEN_DEVICE_FUNC void Eigen::DiagonalMatrix::setZero()
```

Передаёт управление m_diagonal.setZero без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 247–247

```
247 Вызывает m_diagonal.setZero()
```

<a id="sym-1790213"></a>

## Eigen::DiagonalMatrix::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 250 · function

```
EIGEN_DEVICE_FUNC void Eigen::DiagonalMatrix::setZero(Index size)
```

Передаёт управление m_diagonal.setZero с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 250–250

```
250 Вызывает m_diagonal.setZero(size)
```

<a id="sym-1790214"></a>

## Eigen::DiagonalMatrix::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 253 · function

```
EIGEN_DEVICE_FUNC void Eigen::DiagonalMatrix::setIdentity()
```

Передаёт управление m_diagonal.setOnes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–253

```
253 Вызывает m_diagonal.setOnes()
```

<a id="sym-1790215"></a>

## Eigen::DiagonalMatrix::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 256 · function

```
EIGEN_DEVICE_FUNC void Eigen::DiagonalMatrix::setIdentity(Index size)
```

Передаёт управление m_diagonal.setOnes с аргументами size. Сам вызов записан как отдельная инструкция.

AST · строки 256–256

```
256 Вызывает m_diagonal.setOnes(size)
```

<a id="sym-1790216"></a>

## Eigen::DiagonalWrapper::DiagonalWrapper

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 304 · function

```
EIGEN_DEVICE_FUNC Eigen::DiagonalWrapper::DiagonalWrapper(DiagonalVectorType & a_diagonal)
```

AST · строки 304–304

```
304 Инициализирует — : m_diagonal(a_diagonal)
304 Пустое тело функции.
```

<a id="sym-1790217"></a>

## Eigen::DiagonalWrapper::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 308 · function

```
EIGEN_DEVICE_FUNC const DiagonalVectorType & Eigen::DiagonalWrapper::diagonal() const
```

Границы Ctags · строки 308–308

```
308 Возвращает m_diagonal
```

<a id="sym-1790218"></a>

## Eigen::MatrixBase::asDiagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 325 · function

```
EIGEN_DEVICE_FUNC const DiagonalWrapper<const Derived> Eigen::MatrixBase::asDiagonal() const
```

AST · строки 325–328

```
327 Возвращает DiagonalWrapper<const Derived>(derived())
```

<a id="sym-1790219"></a>

## Eigen::MatrixBase::isDiagonal

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 339 · function

```
bool Eigen::MatrixBase::isDiagonal(const RealScalar & prec) const
```

AST · строки 339–355

```
341 Если (cols() != rows())
341   Возвращает false
342 Объявляет — RealScalar maxAbsOnDiagonal = static_cast<RealScalar>(-1);
343 Цикл — for(Index j = 0; j < cols(); ++j)
345   Объявляет — RealScalar absOnDiagonal = numext::abs(coeff(j,j));
346   Если (absOnDiagonal > maxAbsOnDiagonal)
346     Записывает в maxAbsOnDiagonal значение absOnDiagonal
348 Цикл — for(Index j = 0; j < cols(); ++j)
349   Цикл — for(Index i = 0; i < j; ++i)
351     Если (!internal::isMuchSmallerThan(coeff(i, j), maxAbsOnDiagonal, prec))
351       Возвращает false
352     Если (!internal::isMuchSmallerThan(coeff(j, i), maxAbsOnDiagonal, prec))
352       Возвращает false
354 Возвращает true
```

<a id="sym-1790220"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 369 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 369–378

```
371 Объявляет — Index dstRows = src.rows();
372 Объявляет — Index dstCols = src.cols();
373 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
374   Вызывает dst.resize(dstRows, dstCols)
376 Вызывает dst.setZero()
377 Записывает в dst.diagonal() значение src.diagonal()
```

<a id="sym-1790221"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 380 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::add_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 380–381

```
381 Обновляет dst.diagonal() операцией += с src.diagonal()
```

<a id="sym-1790222"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalMatrix.h, строка 383 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::sub_assign_op<typename DstXprType::Scalar,typename SrcXprType::Scalar> &)
```

AST · строки 383–384

```
384 Обновляет dst.diagonal() операцией -= с src.diagonal()
```

<a id="sym-1790223"></a>

## Eigen::MatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/DiagonalProduct.h, строка 21 · function

```
EIGEN_DEVICE_FUNC const Product<Derived,DiagonalDerived,LazyProduct> Eigen::MatrixBase::operator *(const DiagonalBase<DiagonalDerived> & a_diagonal) const
```

AST · строки 21–24

```
23 Возвращает Product<Derived, DiagonalDerived, LazyProduct>(derived(),a_diagonal.derived())
```

<a id="sym-1790224"></a>

## Eigen::internal::dot_nocheck::run

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 35 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResScalar Eigen::internal::dot_nocheck::run(const MatrixBase<T> & a,const MatrixBase<U> & b)
```

AST · строки 35–38

```
37 Возвращает a.template binaryExpr<conj_prod>(b).sum()
```

<a id="sym-1790225"></a>

## Eigen::internal::dot_nocheck::run

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 48 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResScalar Eigen::internal::dot_nocheck::run(const MatrixBase<T> & a,const MatrixBase<U> & b)
```

AST · строки 48–51

```
50 Возвращает a.transpose().template binaryExpr<conj_prod>(b).sum()
```

<a id="sym-1790226"></a>

## Eigen::MatrixBase::dot

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 72 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename ScalarBinaryOpTraits<typename internal::traits<Derived>::Scalar,typename internal::traits<OtherDerived>::Scalar>::ReturnType Eigen::MatrixBase::dot(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 72–85

```
74 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
75 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(OtherDerived)
76 Вызывает EIGEN_STATIC_ASSERT_SAME_VECTOR_SIZE(Derived,OtherDerived)
77 Ветка препроцессора — #if !(defined(EIGEN_NO_STATIC_ASSERT) && defined(EIGEN_NO_DEBUG))
78   Операция — typedef internal::scalar_conj_product_op<Scalar,typename OtherDerived::Scalar> func;
79   Фрагмент с неоднозначным синтаксисом — EIGEN_CHECK_BINARY_COMPATIBILIY(func,Scalar,typename OtherDerived::Scalar)
79   Операция — ;
82 Вызывает eigen_assert(size() == other.size())
84 Возвращает internal::dot_nocheck<Derived,OtherDerived>::run(*this, other)
```

<a id="sym-1790227"></a>

## Eigen::MatrixBase::squaredNorm

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 96 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::MatrixBase::squaredNorm() const
```

Границы Ctags · строки 96–99

```
98 Возвращает numext::real((*this).cwiseAbs2().sum())
```

<a id="sym-1790228"></a>

## Eigen::MatrixBase::norm

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 108 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::MatrixBase::norm() const
```

Границы Ctags · строки 108–111

```
110 Возвращает numext::sqrt(squaredNorm())
```

<a id="sym-1790229"></a>

## Eigen::MatrixBase::normalized

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 124 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::PlainObject Eigen::MatrixBase::normalized() const
```

AST · строки 124–134

```
126 Операция — typedef typename internal::nested_eval<Derived,2>::type _Nested;
127 Объявляет — _Nested n(derived());
128 Объявляет — RealScalar z = n.squaredNorm();
130 Если (z>RealScalar(0))
131   Возвращает n / numext::sqrt(z)
132 Иначе
133   Возвращает n
```

<a id="sym-1790230"></a>

## Eigen::MatrixBase::normalize

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 145 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::MatrixBase::normalize()
```

AST · строки 145–151

```
147 Объявляет — RealScalar z = squaredNorm();
149 Если (z>RealScalar(0))
150   Обновляет derived() операцией /= с numext::sqrt(z)
```

<a id="sym-1790231"></a>

## Eigen::MatrixBase::stableNormalized

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 167 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename MatrixBase<Derived>::PlainObject Eigen::MatrixBase::stableNormalized() const
```

AST · строки 167–177

```
169 Операция — typedef typename internal::nested_eval<Derived,3>::type _Nested;
170 Объявляет — _Nested n(derived());
171 Объявляет — RealScalar w = n.cwiseAbs().maxCoeff();
172 Объявляет — RealScalar z = (n/w).squaredNorm();
173 Если (z>RealScalar(0))
174   Возвращает n / (numext::sqrt(z)*w)
175 Иначе
176   Возвращает n
```

<a id="sym-1790232"></a>

## Eigen::MatrixBase::stableNormalize

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 191 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::MatrixBase::stableNormalize()
```

AST · строки 191–197

```
193 Объявляет — RealScalar w = cwiseAbs().maxCoeff();
194 Объявляет — RealScalar z = (derived()/w).squaredNorm();
195 Если (z>RealScalar(0))
196   Обновляет derived() операцией /= с numext::sqrt(z)*w
```

<a id="sym-1790233"></a>

## Eigen::internal::lpNorm_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 208 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::lpNorm_selector::run(const MatrixBase<Derived> & m)
```

AST с фрагментами · строки 208–212

```
210 Вызывает EIGEN_USING_STD(pow)
211 Возвращает pow(m.cwiseAbs().array().pow(p).sum(), RealScalar(1)/p)
```

<a id="sym-1790234"></a>

## Eigen::internal::lpNorm_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 219 · function

```
EIGEN_DEVICE_FUNC typename NumTraits<typename traits<Derived>::Scalar>::Real Eigen::internal::lpNorm_selector::run(const MatrixBase<Derived> & m)
```

AST · строки 219–222

```
221 Возвращает m.cwiseAbs().sum()
```

<a id="sym-1790235"></a>

## Eigen::internal::lpNorm_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 229 · function

```
EIGEN_DEVICE_FUNC typename NumTraits<typename traits<Derived>::Scalar>::Real Eigen::internal::lpNorm_selector::run(const MatrixBase<Derived> & m)
```

Возвращает результат m.norm без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает m.norm()
```

<a id="sym-1790236"></a>

## Eigen::internal::lpNorm_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 240 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::lpNorm_selector::run(const MatrixBase<Derived> & m)
```

AST · строки 240–245

```
242 Если (Derived::SizeAtCompileTime==0 || (Derived::SizeAtCompileTime==Dynamic && m.size()==0))
243   Возвращает RealScalar(0)
244 Возвращает m.cwiseAbs().maxCoeff()
```

<a id="sym-1790237"></a>

## Eigen::MatrixBase::lpNorm

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 267 · function

```
EIGEN_DEVICE_FUNC typename NumTraits<typename internal::traits<Derived>::Scalar>::Real Eigen::MatrixBase::lpNorm() const
```

AST · строки 267–270

```
269 Возвращает internal::lpNorm_selector<Derived, p>::run(*this)
```

<a id="sym-1790238"></a>

## Eigen::MatrixBase::isOrthogonal

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 282 · function

```
bool Eigen::MatrixBase::isOrthogonal(const MatrixBase<OtherDerived> & other,const RealScalar & prec) const
```

AST · строки 282–288

```
285 Объявляет — typename internal::nested_eval<Derived,2>::type nested(derived());
286 Объявляет — typename internal::nested_eval<OtherDerived,2>::type otherNested(other.derived());
287 Возвращает numext::abs2(nested.dot(otherNested)) <= prec * prec * nested.squaredNorm() * otherNested.squaredNorm()
```

<a id="sym-1790239"></a>

## Eigen::MatrixBase::isUnitary

Source/ThirdParty/Eigen/Eigen/src/Core/Dot.h, строка 302 · function

```
bool Eigen::MatrixBase::isUnitary(const RealScalar & prec) const
```

AST · строки 302–314

```
304 Объявляет — typename internal::nested_eval<Derived,1>::type self(derived());
305 Цикл — for(Index i = 0; i < cols(); ++i)
307   Если (!internal::isApprox(self.col(i).squaredNorm(), static_cast<RealScalar>(1), prec))
308     Возвращает false
309   Цикл — for(Index j = 0; j < i; ++j)
310     Если (!internal::isMuchSmallerThan(self.col(i).dot(self.col(j)), static_cast<Scalar>(1), prec))
311       Возвращает false
313 Возвращает true
```

<a id="sym-1790240"></a>

## Eigen::EigenBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 46 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::EigenBase::derived()
```

Границы Ctags · строки 46–46

```
46 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1790241"></a>

## Eigen::EigenBase::derived

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 49 · function

```
EIGEN_DEVICE_FUNC const Derived & Eigen::EigenBase::derived() const
```

Границы Ctags · строки 49–49

```
49 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1790242"></a>

## Eigen::EigenBase::const_cast_derived

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 52 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::EigenBase::const_cast_derived() const
```

Границы Ctags · строки 52–53

```
53 Возвращает *static_cast<Derived*>(const_cast<EigenBase*>(this))
```

<a id="sym-1790243"></a>

## Eigen::EigenBase::const_derived

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 55 · function

```
EIGEN_DEVICE_FUNC const Derived & Eigen::EigenBase::const_derived() const
```

Границы Ctags · строки 55–56

```
56 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1790244"></a>

## Eigen::EigenBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 60 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::EigenBase::rows() const
```

Границы Ctags · строки 60–60

```
60 Возвращает derived().rows()
```

<a id="sym-1790245"></a>

## Eigen::EigenBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::EigenBase::cols() const
```

Границы Ctags · строки 63–63

```
63 Возвращает derived().cols()
```

<a id="sym-1790246"></a>

## Eigen::EigenBase::size

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 67 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::EigenBase::size() const
```

Границы Ctags · строки 67–67

```
67 Возвращает rows() * cols()
```

<a id="sym-1790247"></a>

## Eigen::EigenBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 72 · function

```
EIGEN_DEVICE_FUNC void Eigen::EigenBase::evalTo(Dest & dst) const
```

AST · строки 72–73

```
73 Вызывает derived().evalTo(dst)
```

<a id="sym-1790248"></a>

## Eigen::EigenBase::addTo

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 78 · function

```
EIGEN_DEVICE_FUNC void Eigen::EigenBase::addTo(Dest & dst) const
```

AST · строки 78–85

```
82 Объявляет — typename Dest::PlainObject res(rows(),cols());
83 Вызывает evalTo(res)
84 Обновляет dst операцией += с res
```

<a id="sym-1790249"></a>

## Eigen::EigenBase::subTo

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 90 · function

```
EIGEN_DEVICE_FUNC void Eigen::EigenBase::subTo(Dest & dst) const
```

AST · строки 90–97

```
94 Объявляет — typename Dest::PlainObject res(rows(),cols());
95 Вызывает evalTo(res)
96 Обновляет dst операцией -= с res
```

<a id="sym-1790250"></a>

## Eigen::EigenBase::applyThisOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 101 · function

```
EIGEN_DEVICE_FUNC void Eigen::EigenBase::applyThisOnTheRight(Dest & dst) const
```

AST · строки 101–106

```
105 Записывает в dst значение dst * this->derived()
```

<a id="sym-1790251"></a>

## Eigen::EigenBase::applyThisOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 110 · function

```
EIGEN_DEVICE_FUNC void Eigen::EigenBase::applyThisOnTheLeft(Dest & dst) const
```

AST · строки 110–115

```
114 Записывает в dst значение this->derived() * dst
```

<a id="sym-1790252"></a>

## Eigen::DenseBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 134 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 134–138

```
136 Вызывает call_assignment(derived(), other.derived())
137 Возвращает derived()
```

<a id="sym-1790253"></a>

## Eigen::DenseBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 143 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator +=(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 143–147

```
145 Вызывает call_assignment(derived(), other.derived(), internal::add_assign_op<Scalar,typename OtherDerived::Scalar>())
146 Возвращает derived()
```

<a id="sym-1790254"></a>

## Eigen::DenseBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/EigenBase.h, строка 152 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::DenseBase::operator -=(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 152–156

```
154 Вызывает call_assignment(derived(), other.derived(), internal::sub_assign_op<Scalar,typename OtherDerived::Scalar>())
155 Возвращает derived()
```

<a id="sym-1790255"></a>

## Eigen::ForceAlignedAccess::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 40 · function

```
Eigen::ForceAlignedAccess::EIGEN_DENSE_PUBLIC_INTERFACE(ForceAlignedAccess)
```

Границы Ctags · строки 40–42

```
42 Пустое тело функции.
```

<a id="sym-1790256"></a>

## Eigen::ForceAlignedAccess::rows

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 45 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ForceAlignedAccess::rows() const
```

Возвращает результат m_expression.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–45

```
45 Возвращает m_expression.rows()
```

<a id="sym-1790257"></a>

## Eigen::ForceAlignedAccess::cols

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 47 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ForceAlignedAccess::cols() const
```

Возвращает результат m_expression.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает m_expression.cols()
```

<a id="sym-1790258"></a>

## Eigen::ForceAlignedAccess::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 49 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ForceAlignedAccess::outerStride() const
```

Возвращает результат m_expression.outerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает m_expression.outerStride()
```

<a id="sym-1790259"></a>

## Eigen::ForceAlignedAccess::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 51 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::ForceAlignedAccess::innerStride() const
```

Возвращает результат m_expression.innerStride без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает m_expression.innerStride()
```

<a id="sym-1790260"></a>

## Eigen::ForceAlignedAccess::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 53 · function

```
EIGEN_DEVICE_FUNC const CoeffReturnType Eigen::ForceAlignedAccess::coeff(Index row,Index col) const
```

Возвращает результат m_expression.coeff с аргументами row, col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает m_expression.coeff(row, col)
```

<a id="sym-1790261"></a>

## Eigen::ForceAlignedAccess::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 58 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::ForceAlignedAccess::coeffRef(Index row,Index col)
```

Границы Ctags · строки 58–61

```
60 Возвращает m_expression.const_cast_derived().coeffRef(row, col)
```

<a id="sym-1790262"></a>

## Eigen::ForceAlignedAccess::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 63 · function

```
EIGEN_DEVICE_FUNC const CoeffReturnType Eigen::ForceAlignedAccess::coeff(Index index) const
```

Возвращает результат m_expression.coeff с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает m_expression.coeff(index)
```

<a id="sym-1790263"></a>

## Eigen::ForceAlignedAccess::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 68 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::ForceAlignedAccess::coeffRef(Index index)
```

Границы Ctags · строки 68–71

```
70 Возвращает m_expression.const_cast_derived().coeffRef(index)
```

<a id="sym-1790264"></a>

## Eigen::ForceAlignedAccess::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 74 · function

```
const PacketScalar Eigen::ForceAlignedAccess::packet(Index row,Index col) const
```

AST · строки 74–77

```
76 Возвращает m_expression.template packet<Aligned>(row, col)
```

<a id="sym-1790265"></a>

## Eigen::ForceAlignedAccess::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 80 · function

```
void Eigen::ForceAlignedAccess::writePacket(Index row,Index col,const PacketScalar & x)
```

AST · строки 80–83

```
82 Вызывает m_expression.const_cast_derived().template writePacket<Aligned>(row, col, x)
```

<a id="sym-1790266"></a>

## Eigen::ForceAlignedAccess::packet

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 86 · function

```
const PacketScalar Eigen::ForceAlignedAccess::packet(Index index) const
```

AST · строки 86–89

```
88 Возвращает m_expression.template packet<Aligned>(index)
```

<a id="sym-1790267"></a>

## Eigen::ForceAlignedAccess::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 92 · function

```
void Eigen::ForceAlignedAccess::writePacket(Index index,const PacketScalar & x)
```

AST · строки 92–95

```
94 Вызывает m_expression.const_cast_derived().template writePacket<Aligned>(index, x)
```

<a id="sym-1790268"></a>

## Eigen::ForceAlignedAccess::operator const ExpressionType&

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 97 · function

```
EIGEN_DEVICE_FUNC Eigen::ForceAlignedAccess::operator const ExpressionType&() const
```

Границы Ctags · строки 97–97

```
97 Возвращает m_expression
```

<a id="sym-1790269"></a>

## Eigen::ForceAlignedAccess::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 103 · prototype

```
ForceAlignedAccess & Eigen::ForceAlignedAccess::operator =(const ForceAlignedAccess &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790270"></a>

## Eigen::MatrixBase::forceAlignedAccess

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 111 · function

```
const ForceAlignedAccess<Derived> Eigen::MatrixBase::forceAlignedAccess() const
```

AST · строки 111–114

```
113 Возвращает ForceAlignedAccess<Derived>(derived())
```

<a id="sym-1790271"></a>

## Eigen::MatrixBase::forceAlignedAccess

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 121 · function

```
ForceAlignedAccess<Derived> Eigen::MatrixBase::forceAlignedAccess()
```

AST · строки 121–124

```
123 Возвращает ForceAlignedAccess<Derived>(derived())
```

<a id="sym-1790272"></a>

## Eigen::MatrixBase::forceAlignedAccessIf

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 132 · function

```
internal::add_const_on_value_type<typename internal::conditional<Enable,ForceAlignedAccess<Derived>,Derived &>::type>::type Eigen::MatrixBase::forceAlignedAccessIf() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает derived()
```

<a id="sym-1790273"></a>

## Eigen::MatrixBase::forceAlignedAccessIf

Source/ThirdParty/Eigen/Eigen/src/Core/ForceAlignedAccess.h, строка 143 · function

```
internal::conditional<Enable,ForceAlignedAccess<Derived>,Derived &>::type Eigen::MatrixBase::forceAlignedAccessIf()
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает derived()
```

<a id="sym-1790274"></a>

## Eigen::internal::isApprox_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 23 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isApprox_selector::run(const Derived & x,const OtherDerived & y,const typename Derived::RealScalar & prec)
```

AST · строки 23–28

```
25 Объявляет — typename internal::nested_eval<Derived,2>::type nested(x);
26 Объявляет — typename internal::nested_eval<OtherDerived,2>::type otherNested(y);
27 Возвращает (nested - otherNested).cwiseAbs2().sum() <= prec * prec * numext::mini(nested.cwiseAbs2().sum(), otherNested.cwiseAbs2().sum())
```

<a id="sym-1790275"></a>

## Eigen::internal::isApprox_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 35 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isApprox_selector::run(const Derived & x,const OtherDerived & y,const typename Derived::RealScalar &)
```

AST · строки 35–38

```
37 Возвращает x.matrix() == y.matrix()
```

<a id="sym-1790276"></a>

## Eigen::internal::isMuchSmallerThan_object_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 45 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isMuchSmallerThan_object_selector::run(const Derived & x,const OtherDerived & y,const typename Derived::RealScalar & prec)
```

AST · строки 45–48

```
47 Возвращает x.cwiseAbs2().sum() <= numext::abs2(prec) * y.cwiseAbs2().sum()
```

<a id="sym-1790277"></a>

## Eigen::internal::isMuchSmallerThan_object_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 55 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isMuchSmallerThan_object_selector::run(const Derived & x,const OtherDerived &,const typename Derived::RealScalar &)
```

AST · строки 55–58

```
57 Возвращает x.matrix() == Derived::Zero(x.rows(), x.cols()).matrix()
```

<a id="sym-1790278"></a>

## Eigen::internal::isMuchSmallerThan_scalar_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 65 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isMuchSmallerThan_scalar_selector::run(const Derived & x,const typename Derived::RealScalar & y,const typename Derived::RealScalar & prec)
```

AST · строки 65–68

```
67 Возвращает x.cwiseAbs2().sum() <= numext::abs2(prec * y)
```

<a id="sym-1790279"></a>

## Eigen::internal::isMuchSmallerThan_scalar_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 75 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isMuchSmallerThan_scalar_selector::run(const Derived & x,const typename Derived::RealScalar &,const typename Derived::RealScalar &)
```

AST · строки 75–78

```
77 Возвращает x.matrix() == Derived::Zero(x.rows(), x.cols()).matrix()
```

<a id="sym-1790280"></a>

## Eigen::DenseBase::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 103 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isApprox(const DenseBase<OtherDerived> & other,const RealScalar & prec) const
```

AST · строки 103–109

```
108 Возвращает internal::isApprox_selector<Derived, OtherDerived>::run(derived(), other.derived(), prec)
```

<a id="sym-1790281"></a>

## Eigen::DenseBase::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 125 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isMuchSmallerThan(const typename NumTraits<Scalar>::Real & other,const RealScalar & prec) const
```

AST · строки 125–131

```
130 Возвращает internal::isMuchSmallerThan_scalar_selector<Derived>::run(derived(), other, prec)
```

<a id="sym-1790282"></a>

## Eigen::DenseBase::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/Fuzzy.h, строка 145 · function

```
EIGEN_DEVICE_FUNC bool Eigen::DenseBase::isMuchSmallerThan(const DenseBase<OtherDerived> & other,const RealScalar & prec) const
```

AST · строки 145–151

```
150 Возвращает internal::isMuchSmallerThan_object_selector<Derived, OtherDerived>::run(derived(), other.derived(), prec)
```

<a id="sym-1790283"></a>

## Eigen::internal::product_type::debug

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 82 · function

```
void Eigen::internal::product_type::debug()
```

AST · строки 82–91

```
84 Вызывает EIGEN_DEBUG_VAR(Rows)
85 Вызывает EIGEN_DEBUG_VAR(Cols)
86 Вызывает EIGEN_DEBUG_VAR(Depth)
87 Вызывает EIGEN_DEBUG_VAR(rows_select)
88 Вызывает EIGEN_DEBUG_VAR(cols_select)
89 Вызывает EIGEN_DEBUG_VAR(depth_select)
90 Вызывает EIGEN_DEBUG_VAR(value)
```

<a id="sym-1790284"></a>

## Eigen::internal::gemv_static_vector_if::data

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 166 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Scalar * Eigen::internal::gemv_static_vector_if::data()
```

AST · строки 166–166

```
166 Вызывает eigen_internal_assert(false && "should never be called")
166 Возвращает 0
```

<a id="sym-1790285"></a>

## Eigen::internal::gemv_static_vector_if::data

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 172 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Scalar * Eigen::internal::gemv_static_vector_if::data()
```

AST · строки 172–172

```
172 Возвращает 0
```

<a id="sym-1790286"></a>

## Eigen::internal::gemv_static_vector_if::data

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 184 · function

```
EIGEN_STRONG_INLINE Scalar * Eigen::internal::gemv_static_vector_if::data()
```

AST · строки 184–184

```
184 Возвращает m_data.array
```

<a id="sym-1790287"></a>

## Eigen::internal::gemv_static_vector_if::data

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 189 · function

```
EIGEN_STRONG_INLINE Scalar * Eigen::internal::gemv_static_vector_if::data()
```

AST · строки 189–193

```
190 Возвращает ForceAlignment ? reinterpret_cast<Scalar*>((internal::UIntPtr(m_data.array) & ~(std::size_t(EIGEN_MAX_ALIGN_BYTES-1))) + EIGEN_MAX_ALIGN_BYTES) : m_data.array
```

<a id="sym-1790288"></a>

## Eigen::internal::gemv_dense_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 202 · function

```
void Eigen::internal::gemv_dense_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST · строки 202–208

```
204 Объявляет — Transpose<Dest> destT(dest);
205 Операция — enum { OtherStorageOrder = StorageOrder == RowMajor ? ColMajor : RowMajor }
206 Вызывает gemv_dense_selector<OnTheRight,OtherStorageOrder,BlasCompatible> ::run(rhs.transpose(), lhs.transpose(), destT, alpha)
```

<a id="sym-1790289"></a>

## Eigen::internal::gemv_dense_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 214 · function

```
void Eigen::internal::gemv_dense_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST с фрагментами · строки 214–301

```
216 Операция — typedef typename Lhs::Scalar LhsScalar;
217 Операция — typedef typename Rhs::Scalar RhsScalar;
218 Операция — typedef typename Dest::Scalar ResScalar;
219 Операция — typedef typename Dest::RealScalar RealScalar;
221 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
222 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhsType;
223 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
224 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhsType;
226 Операция — typedef Map<Matrix<ResScalar,Dynamic,1>, EIGEN_PLAIN_ENUM_MIN(AlignedMax,internal::packet_traits<ResScalar>::size)> MappedDest;
228 Объявляет — ActualLhsType actualLhs = LhsBlasTraits::extract(lhs);
229 Объявляет — ActualRhsType actualRhs = RhsBlasTraits::extract(rhs);
231 Объявляет — ResScalar actualAlpha = combine_scalar_factors(alpha, lhs, rhs);
234 Операция — typedef typename conditional<Dest::IsVectorAtCompileTime, Dest, typename Dest::ColXpr>::type ActualDest;
236 Операция — enum { // FIXME find a way to allow an inner stride on the result if packet_traits<Scalar>::size==1 // on, the other hand it is good for the cache to pack the vector anyways... EvalToDestAtCompileTime = (ActualDest::InnerStrideAtCompileTime==1), ComplexByReal = (NumTraits<LhsScalar>::IsComplex) && (!NumTraits<RhsScalar>::IsComplex), MightCannotUseDest = ((!EvalToDestAtCompileTime) || ComplexByReal) && (ActualDest::MaxSizeAtCompileTime!=0) }
244 Операция — typedef const_blas_data_mapper<LhsScalar,Index,ColMajor> LhsMapper;
245 Операция — typedef const_blas_data_mapper<RhsScalar,Index,RowMajor> RhsMapper;
246 Объявляет — RhsScalar compatibleAlpha = get_factor<ResScalar,RhsScalar>::run(actualAlpha);
248 Если (!MightCannotUseDest)
252   Вызывает general_matrix_vector_product <Index,LhsScalar,LhsMapper,ColMajor,LhsBlasTraits::NeedToConjugate,RhsScalar,RhsMapper,RhsBlasTraits::NeedToConjugate>::run( actualLhs.rows(), actualLhs.cols(), LhsMapper(actualLhs.data(), actualLhs.outerStride()), RhsMapper(actualRhs.data(), actualRhs.innerStride()), dest.data(), 1, compatibleAlpha)
260 Иначе
262   Объявляет — gemv_static_vector_if<ResScalar,ActualDest::SizeAtCompileTime,ActualDest::MaxSizeAtCompileTime,MightCannotUseDest> static_dest;
264   Объявляет — const bool alphaIsCompatible = (!ComplexByReal) || (numext::imag(actualAlpha)==RealScalar(0));
265   Объявляет — const bool evalToDest = EvalToDestAtCompileTime && alphaIsCompatible;
267   Вызывает ei_declare_aligned_stack_constructed_variable(ResScalar,actualDestPtr,dest.size(), evalToDest ? dest.data() : static_dest.data())
270   Если (!evalToDest)
272     Ветка препроцессора — #ifdef EIGEN_DENSE_STORAGE_CTOR_PLUGIN
273       Объявляет — Index size = dest.size();
274       Операция — EIGEN_DENSE_STORAGE_CTOR_PLUGIN
276     Если (!alphaIsCompatible)
278       Вызывает MappedDest(actualDestPtr, dest.size()).setZero()
279       Записывает в compatibleAlpha значение RhsScalar(1)
281     Иначе
282       Записывает в MappedDest(actualDestPtr, dest.size()) значение dest
285   Вызывает general_matrix_vector_product <Index,LhsScalar,LhsMapper,ColMajor,LhsBlasTraits::NeedToConjugate,RhsScalar,RhsMapper,RhsBlasTraits::NeedToConjugate>::run( actualLhs.rows(), actualLhs.cols(), LhsMapper(actualLhs.data(), actualLhs.outerStride()), RhsMapper(actualRhs.data(), actualRhs.innerStride()), actualDestPtr, 1, compatibleAlpha)
293   Если (!evalToDest)
295     Если (!alphaIsCompatible)
296       Обновляет dest.matrix() операцией += с actualAlpha * MappedDest(actualDestPtr, dest.size())
297     Иначе
298       Записывает в dest значение MappedDest(actualDestPtr, dest.size())
```

<a id="sym-1790290"></a>

## Eigen::internal::gemv_dense_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 307 · function

```
void Eigen::internal::gemv_dense_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST с фрагментами · строки 307–353

```
309 Операция — typedef typename Lhs::Scalar LhsScalar;
310 Операция — typedef typename Rhs::Scalar RhsScalar;
311 Операция — typedef typename Dest::Scalar ResScalar;
313 Операция — typedef internal::blas_traits<Lhs> LhsBlasTraits;
314 Операция — typedef typename LhsBlasTraits::DirectLinearAccessType ActualLhsType;
315 Операция — typedef internal::blas_traits<Rhs> RhsBlasTraits;
316 Операция — typedef typename RhsBlasTraits::DirectLinearAccessType ActualRhsType;
317 Операция — typedef typename internal::remove_all<ActualRhsType>::type ActualRhsTypeCleaned;
319 Объявляет — typename add_const<ActualLhsType>::type actualLhs = LhsBlasTraits::extract(lhs);
320 Объявляет — typename add_const<ActualRhsType>::type actualRhs = RhsBlasTraits::extract(rhs);
322 Объявляет — ResScalar actualAlpha = combine_scalar_factors(alpha, lhs, rhs);
324 Операция — enum { // FIXME find a way to allow an inner stride on the result if packet_traits<Scalar>::size==1 // on, the other hand it is good for the cache to pack the vector anyways... DirectlyUseRhs = ActualRhsTypeCleaned::InnerStrideAtCompileTime==1 || ActualRhsTypeCleaned::MaxSizeAtCompileTime==0 }
330 Объявляет — gemv_static_vector_if<RhsScalar,ActualRhsTypeCleaned::SizeAtCompileTime,ActualRhsTypeCleaned::MaxSizeAtCompileTime,!DirectlyUseRhs> static_rhs;
332 Вызывает ei_declare_aligned_stack_constructed_variable(RhsScalar,actualRhsPtr,actualRhs.size(), DirectlyUseRhs ? const_cast<RhsScalar*>(actualRhs.data()) : static_rhs.data())
335 Если (!DirectlyUseRhs)
337   Ветка препроцессора — #ifdef EIGEN_DENSE_STORAGE_CTOR_PLUGIN
338     Объявляет — Index size = actualRhs.size();
339     Операция — EIGEN_DENSE_STORAGE_CTOR_PLUGIN
341   Записывает в Map<typename ActualRhsTypeCleaned::PlainObject>(actualRhsPtr, actualRhs.size()) значение actualRhs
344 Операция — typedef const_blas_data_mapper<LhsScalar,Index,RowMajor> LhsMapper;
345 Операция — typedef const_blas_data_mapper<RhsScalar,Index,ColMajor> RhsMapper;
346 Вызывает general_matrix_vector_product <Index,LhsScalar,LhsMapper,RowMajor,LhsBlasTraits::NeedToConjugate,RhsScalar,RhsMapper,RhsBlasTraits::NeedToConjugate>::run( actualLhs.rows(), actualLhs.cols(), LhsMapper(actualLhs.data(), actualLhs.outerStride()), RhsMapper(actualRhsPtr, 1), dest.data(), dest.col(0).innerStride(), //NOTE if dest is not a vector at compile-time, then dest.innerStride() might be wrong. (bug 1166) actualAlpha)
```

<a id="sym-1790291"></a>

## Eigen::internal::gemv_dense_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 359 · function

```
void Eigen::internal::gemv_dense_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST · строки 359–367

```
361 Вызывает EIGEN_STATIC_ASSERT((!nested_eval<Lhs,1>::Evaluate),EIGEN_INTERNAL_COMPILATION_ERROR_OR_YOU_MADE_A_PROGRAMMING_MISTAKE)
363 Объявляет — typename nested_eval<Rhs,1>::type actual_rhs(rhs);
364 Объявляет — const Index size = rhs.rows();
365 Цикл — for(Index k=0; k<size; ++k)
366   Обновляет dest операцией += с (alpha*actual_rhs.coeff(k)) * lhs.col(k)
```

<a id="sym-1790292"></a>

## Eigen::internal::gemv_dense_selector::run

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 373 · function

```
void Eigen::internal::gemv_dense_selector::run(const Lhs & lhs,const Rhs & rhs,Dest & dest,const typename Dest::Scalar & alpha)
```

AST · строки 373–380

```
375 Вызывает EIGEN_STATIC_ASSERT((!nested_eval<Lhs,1>::Evaluate),EIGEN_INTERNAL_COMPILATION_ERROR_OR_YOU_MADE_A_PROGRAMMING_MISTAKE)
376 Объявляет — typename nested_eval<Rhs,Lhs::RowsAtCompileTime>::type actual_rhs(rhs);
377 Объявляет — const Index rows = dest.rows();
378 Цикл — for(Index i=0; i<rows; ++i)
379   Обновляет dest.coeffRef(i) операцией += с alpha * (lhs.row(i).cwiseProduct(actual_rhs.transpose())).sum()
```

<a id="sym-1790293"></a>

## Eigen::MatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 399 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Product<Derived,OtherDerived> Eigen::MatrixBase::operator *(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 399–425

```
405 Операция — enum { ProductIsValid = Derived::ColsAtCompileTime==Dynamic || OtherDerived::RowsAtCompileTime==Dynamic || int(Derived::ColsAtCompileTime)==int(OtherDerived::RowsAtCompileTime), AreVectors = Derived::IsVectorAtCompileTime && OtherDerived::IsVectorAtCompileTime, SameSizes = EIGEN_PREDICATE_SAME_MATRIX_SIZE(Derived,OtherDerived) }
415 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || !(AreVectors && SameSizes), INVALID_VECTOR_VECTOR_PRODUCT__IF_YOU_WANTED_A_DOT_OR_COEFF_WISE_PRODUCT_YOU_MUST_USE_THE_EXPLICIT_FUNCTIONS)
417 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || !(SameSizes && !AreVectors), INVALID_MATRIX_PRODUCT__IF_YOU_WANTED_A_COEFF_WISE_PRODUCT_YOU_MUST_USE_THE_EXPLICIT_FUNCTION)
419 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || SameSizes, INVALID_MATRIX_PRODUCT)
420 Ветка препроцессора — #ifdef EIGEN_DEBUG_PRODUCT
421   Вызывает internal::product_type<Derived,OtherDerived>::debug()
424 Возвращает Product<Derived, OtherDerived>(derived(), other.derived())
```

<a id="sym-1790294"></a>

## Eigen::MatrixBase::lazyProduct

Source/ThirdParty/Eigen/Eigen/src/Core/GeneralProduct.h, строка 442 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Product<Derived,OtherDerived,LazyProduct> Eigen::MatrixBase::lazyProduct(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 442–461

```
444 Операция — enum { ProductIsValid = Derived::ColsAtCompileTime==Dynamic || OtherDerived::RowsAtCompileTime==Dynamic || int(Derived::ColsAtCompileTime)==int(OtherDerived::RowsAtCompileTime), AreVectors = Derived::IsVectorAtCompileTime && OtherDerived::IsVectorAtCompileTime, SameSizes = EIGEN_PREDICATE_SAME_MATRIX_SIZE(Derived,OtherDerived) }
454 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || !(AreVectors && SameSizes), INVALID_VECTOR_VECTOR_PRODUCT__IF_YOU_WANTED_A_DOT_OR_COEFF_WISE_PRODUCT_YOU_MUST_USE_THE_EXPLICIT_FUNCTIONS)
456 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || !(SameSizes && !AreVectors), INVALID_MATRIX_PRODUCT__IF_YOU_WANTED_A_COEFF_WISE_PRODUCT_YOU_MUST_USE_THE_EXPLICIT_FUNCTION)
458 Вызывает EIGEN_STATIC_ASSERT(ProductIsValid || SameSizes, INVALID_MATRIX_PRODUCT)
460 Возвращает Product<Derived,OtherDerived,LazyProduct>(derived(), other.derived())
```

<a id="sym-1790295"></a>

## Eigen::internal::eigen_packet_wrapper::operator T&

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 161 · function

```
EIGEN_ALWAYS_INLINE Eigen::internal::eigen_packet_wrapper::operator T&()
```

AST · строки 161–161

```
161 Возвращает m_val
```

<a id="sym-1790296"></a>

## Eigen::internal::eigen_packet_wrapper::operator const T&

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 162 · function

```
EIGEN_ALWAYS_INLINE Eigen::internal::eigen_packet_wrapper::operator const T&() const
```

AST · строки 162–162

```
162 Возвращает m_val
```

<a id="sym-1790297"></a>

## Eigen::internal::eigen_packet_wrapper::eigen_packet_wrapper

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 163 · function

```
EIGEN_ALWAYS_INLINE Eigen::internal::eigen_packet_wrapper::eigen_packet_wrapper()
```

AST · строки 163–163

```
163 Пустое тело функции.
```

<a id="sym-1790298"></a>

## Eigen::internal::eigen_packet_wrapper::eigen_packet_wrapper

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 164 · function

```
EIGEN_ALWAYS_INLINE Eigen::internal::eigen_packet_wrapper::eigen_packet_wrapper(const T & v)
```

Границы Ctags · строки 164–164

```
164 Пустое тело функции.
```

<a id="sym-1790299"></a>

## Eigen::internal::eigen_packet_wrapper::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 165 · function

```
EIGEN_ALWAYS_INLINE eigen_packet_wrapper & Eigen::internal::eigen_packet_wrapper::operator =(const T & v)
```

Границы Ctags · строки 165–168

```
166 Записывает в m_val значение v
167 Возвращает *this
```

<a id="sym-1790300"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 188 · function

```
EIGEN_DEVICE_FUNC TgtPacket Eigen::internal::pcast(const SrcPacket & a)
```

AST · строки 188–190

```
189 Возвращает static_cast<TgtPacket>(a)
```

<a id="sym-1790301"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 193 · function

```
EIGEN_DEVICE_FUNC TgtPacket Eigen::internal::pcast(const SrcPacket & a,const SrcPacket &)
```

AST · строки 193–195

```
194 Возвращает static_cast<TgtPacket>(a)
```

<a id="sym-1790302"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 198 · function

```
EIGEN_DEVICE_FUNC TgtPacket Eigen::internal::pcast(const SrcPacket & a,const SrcPacket &,const SrcPacket &,const SrcPacket &)
```

AST · строки 198–200

```
199 Возвращает static_cast<TgtPacket>(a)
```

<a id="sym-1790303"></a>

## Eigen::internal::pcast

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 203 · function

```
EIGEN_DEVICE_FUNC TgtPacket Eigen::internal::pcast(const SrcPacket & a,const SrcPacket &,const SrcPacket &,const SrcPacket &,const SrcPacket &,const SrcPacket &,const SrcPacket &,const SrcPacket &)
```

AST · строки 203–206

```
205 Возвращает static_cast<TgtPacket>(a)
```

<a id="sym-1790304"></a>

## Eigen::internal::preinterpret

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 211 · prototype

```
EIGEN_DEVICE_FUNC Target Eigen::internal::preinterpret(const Packet & a)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790305"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 215 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::padd(const Packet & a,const Packet & b)
```

AST · строки 215–215

```
215 Возвращает a+b
```

<a id="sym-1790306"></a>

## Eigen::internal::padd

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 218 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::padd(const bool & a,const bool & b)
```

AST · строки 218–218

```
218 Возвращает a || b
```

<a id="sym-1790307"></a>

## Eigen::internal::psub

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 222 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::psub(const Packet & a,const Packet & b)
```

AST · строки 222–222

```
222 Возвращает a-b
```

<a id="sym-1790308"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 226 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pnegate(const Packet & a)
```

AST · строки 226–226

```
226 Возвращает -a
```

<a id="sym-1790309"></a>

## Eigen::internal::pnegate

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 229 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::pnegate(const bool & a)
```

Возвращает результат применения оператора ! к a.

AST · строки 229–229

```
229 Возвращает !a
```

<a id="sym-1790310"></a>

## Eigen::internal::pconj

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 233 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pconj(const Packet & a)
```

Возвращает результат numext::conj с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–233

```
233 Возвращает numext::conj(a)
```

<a id="sym-1790311"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 237 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pmul(const Packet & a,const Packet & b)
```

AST · строки 237–237

```
237 Возвращает a*b
```

<a id="sym-1790312"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 240 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::pmul(const bool & a,const bool & b)
```

AST · строки 240–240

```
240 Возвращает a && b
```

<a id="sym-1790313"></a>

## Eigen::internal::pdiv

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 244 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pdiv(const Packet & a,const Packet & b)
```

AST · строки 244–244

```
244 Возвращает a/b
```

<a id="sym-1790314"></a>

## Eigen::internal::ptrue_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 249 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::ptrue_impl::run(const Packet &)
```

AST · строки 249–253

```
250 Объявляет — Packet b;
251 Вызывает memset(static_cast<void*>(&b), 0xff, sizeof(Packet))
252 Возвращает b
```

<a id="sym-1790315"></a>

## Eigen::internal::ptrue_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 263 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::ptrue_impl::run(const T &)
```

Возвращает результат T с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает T(1)
```

<a id="sym-1790316"></a>

## Eigen::internal::ptrue

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 270 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::ptrue(const Packet & a)
```

AST · строки 270–272

```
271 Возвращает ptrue_impl<Packet>::run(a)
```

<a id="sym-1790317"></a>

## Eigen::internal::pzero_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 277 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pzero_impl::run(const Packet &)
```

AST · строки 277–281

```
278 Объявляет — Packet b;
279 Вызывает memset(static_cast<void*>(&b), 0x00, sizeof(Packet))
280 Возвращает b
```

<a id="sym-1790318"></a>

## Eigen::internal::pzero_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 289 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::pzero_impl::run(const T &)
```

Возвращает результат T с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–291

```
290 Возвращает T(0)
```

<a id="sym-1790319"></a>

## Eigen::internal::pzero

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 296 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pzero(const Packet & a)
```

AST · строки 296–298

```
297 Возвращает pzero_impl<Packet>::run(a)
```

<a id="sym-1790320"></a>

## Eigen::internal::pcmp_le

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 302 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pcmp_le(const Packet & a,const Packet & b)
```

AST · строки 302–302

```
302 Возвращает a<=b ? ptrue(a) : pzero(a)
```

<a id="sym-1790321"></a>

## Eigen::internal::pcmp_lt

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 306 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pcmp_lt(const Packet & a,const Packet & b)
```

AST · строки 306–306

```
306 Возвращает a<b ? ptrue(a) : pzero(a)
```

<a id="sym-1790322"></a>

## Eigen::internal::pcmp_eq

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 310 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pcmp_eq(const Packet & a,const Packet & b)
```

AST · строки 310–310

```
310 Возвращает a==b ? ptrue(a) : pzero(a)
```

<a id="sym-1790323"></a>

## Eigen::internal::pcmp_lt_or_nan

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 314 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pcmp_lt_or_nan(const Packet & a,const Packet & b)
```

AST · строки 314–314

```
314 Возвращает a>=b ? pzero(a) : ptrue(a)
```

<a id="sym-1790324"></a>

## Eigen::internal::bit_and::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 318 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_ALWAYS_INLINE T Eigen::internal::bit_and::operator ()(const T & a,const T & b) const
```

AST · строки 318–320

```
319 Возвращает a & b
```

<a id="sym-1790325"></a>

## Eigen::internal::bit_or::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 325 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_ALWAYS_INLINE T Eigen::internal::bit_or::operator ()(const T & a,const T & b) const
```

AST · строки 325–327

```
326 Возвращает a | b
```

<a id="sym-1790326"></a>

## Eigen::internal::bit_xor::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 332 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_ALWAYS_INLINE T Eigen::internal::bit_xor::operator ()(const T & a,const T & b) const
```

AST · строки 332–334

```
333 Возвращает a ^ b
```

<a id="sym-1790327"></a>

## Eigen::internal::bit_not::operator ()

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 339 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR EIGEN_ALWAYS_INLINE T Eigen::internal::bit_not::operator ()(const T & a) const
```

AST · строки 339–341

```
340 Возвращает ~a
```

<a id="sym-1790328"></a>

## Eigen::internal::operator_bitwise_helper::bitwise_and

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 347 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::operator_bitwise_helper::bitwise_and(const T & a,const T & b)
```

AST · строки 347–347

```
347 Возвращает bit_and<T>()(a, b)
```

<a id="sym-1790329"></a>

## Eigen::internal::operator_bitwise_helper::bitwise_or

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 348 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::operator_bitwise_helper::bitwise_or(const T & a,const T & b)
```

AST · строки 348–348

```
348 Возвращает bit_or<T>()(a, b)
```

<a id="sym-1790330"></a>

## Eigen::internal::operator_bitwise_helper::bitwise_xor

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 349 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::operator_bitwise_helper::bitwise_xor(const T & a,const T & b)
```

AST · строки 349–349

```
349 Возвращает bit_xor<T>()(a, b)
```

<a id="sym-1790331"></a>

## Eigen::internal::operator_bitwise_helper::bitwise_not

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 350 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::operator_bitwise_helper::bitwise_not(const T & a)
```

AST · строки 350–350

```
350 Возвращает bit_not<T>()(a)
```

<a id="sym-1790332"></a>

## Eigen::internal::bytewise_bitwise_helper::bitwise_and

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 356 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::bytewise_bitwise_helper::bitwise_and(const T & a,const T & b)
```

AST · строки 356–358

```
357 Возвращает binary(a, b, bit_and<unsigned char>())
```

<a id="sym-1790333"></a>

## Eigen::internal::bytewise_bitwise_helper::bitwise_or

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 359 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::bytewise_bitwise_helper::bitwise_or(const T & a,const T & b)
```

AST · строки 359–361

```
360 Возвращает binary(a, b, bit_or<unsigned char>())
```

<a id="sym-1790334"></a>

## Eigen::internal::bytewise_bitwise_helper::bitwise_xor

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 362 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::bytewise_bitwise_helper::bitwise_xor(const T & a,const T & b)
```

AST · строки 362–364

```
363 Возвращает binary(a, b, bit_xor<unsigned char>())
```

<a id="sym-1790335"></a>

## Eigen::internal::bytewise_bitwise_helper::bitwise_not

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 365 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::bytewise_bitwise_helper::bitwise_not(const T & a)
```

AST · строки 365–367

```
366 Возвращает unary(a,bit_not<unsigned char>())
```

<a id="sym-1790336"></a>

## Eigen::internal::bytewise_bitwise_helper::unary

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 371 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::bytewise_bitwise_helper::unary(const T & a,Op op)
```

AST · строки 371–379

```
372 Объявляет — const unsigned char* a_ptr = reinterpret_cast<const unsigned char*>(&a);
373 Объявляет — T c;
374 Объявляет — unsigned char* c_ptr = reinterpret_cast<unsigned char*>(&c);
375 Цикл — for (size_t i = 0; i < sizeof(T); ++i)
376   Записывает в *c_ptr++ значение op(*a_ptr++)
378 Возвращает c
```

<a id="sym-1790337"></a>

## Eigen::internal::bytewise_bitwise_helper::binary

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 382 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::bytewise_bitwise_helper::binary(const T & a,const T & b,Op op)
```

AST · строки 382–391

```
383 Объявляет — const unsigned char* a_ptr = reinterpret_cast<const unsigned char*>(&a);
384 Объявляет — const unsigned char* b_ptr = reinterpret_cast<const unsigned char*>(&b);
385 Объявляет — T c;
386 Объявляет — unsigned char* c_ptr = reinterpret_cast<unsigned char*>(&c);
387 Цикл — for (size_t i = 0; i < sizeof(T); ++i)
388   Записывает в *c_ptr++ значение op(*a_ptr++, *b_ptr++)
390 Возвращает c
```

<a id="sym-1790338"></a>

## Eigen::internal::pand

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 407 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pand(const Packet & a,const Packet & b)
```

AST · строки 407–409

```
408 Возвращает bitwise_helper<Packet>::bitwise_and(a, b)
```

<a id="sym-1790339"></a>

## Eigen::internal::por

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 413 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::por(const Packet & a,const Packet & b)
```

AST · строки 413–415

```
414 Возвращает bitwise_helper<Packet>::bitwise_or(a, b)
```

<a id="sym-1790340"></a>

## Eigen::internal::pxor

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 419 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pxor(const Packet & a,const Packet & b)
```

AST · строки 419–421

```
420 Возвращает bitwise_helper<Packet>::bitwise_xor(a, b)
```

<a id="sym-1790341"></a>

## Eigen::internal::pnot

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 425 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pnot(const Packet & a)
```

AST · строки 425–427

```
426 Возвращает bitwise_helper<Packet>::bitwise_not(a)
```

<a id="sym-1790342"></a>

## Eigen::internal::pandnot

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 431 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pandnot(const Packet & a,const Packet & b)
```

AST · строки 431–431

```
431 Возвращает pand(a, pnot(b))
```

<a id="sym-1790343"></a>

## Eigen::internal::pselect_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 436 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pselect_impl::run(const Packet & mask,const Packet & a,const Packet & b)
```

AST · строки 436–438

```
437 Возвращает por(pand(a,mask),pandnot(b,mask))
```

<a id="sym-1790344"></a>

## Eigen::internal::pselect_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 445 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pselect_impl::run(const Packet & mask,const Packet & a,const Packet & b)
```

AST · строки 445–447

```
446 Возвращает numext::equal_strict(mask, Packet(0)) ? b : a
```

<a id="sym-1790345"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 452 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pselect(const Packet & mask,const Packet & a,const Packet & b)
```

AST · строки 452–454

```
453 Возвращает pselect_impl<Packet>::run(mask, a, b)
```

<a id="sym-1790346"></a>

## Eigen::internal::pselect

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 456 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::pselect(const bool & cond,const bool & a,const bool & b)
```

Выбирает возвращаемое выражение по условию cond. При истинном условии вычисляется a, при ложном — b.

AST · строки 456–459

```
458 Возвращает cond ? a : b
```

<a id="sym-1790347"></a>

## Eigen::internal::pminmax_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 466 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pminmax_impl::run(const Packet & a,const Packet & b,Op op)
```

Возвращает результат op с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–468

```
467 Возвращает op(a,b)
```

<a id="sym-1790348"></a>

## Eigen::internal::pminmax_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 476 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pminmax_impl::run(const Packet & a,const Packet & b,Op op)
```

AST · строки 476–482

```
477 Объявляет — Packet not_nan_mask_a = pcmp_eq(a, a);
478 Объявляет — Packet not_nan_mask_b = pcmp_eq(b, b);
479 Возвращает pselect(not_nan_mask_a, pselect(not_nan_mask_b, op(a, b), b), a)
```

<a id="sym-1790349"></a>

## Eigen::internal::pminmax_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 491 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pminmax_impl::run(const Packet & a,const Packet & b,Op op)
```

AST · строки 491–497

```
492 Объявляет — Packet not_nan_mask_a = pcmp_eq(a, a);
493 Объявляет — Packet not_nan_mask_b = pcmp_eq(b, b);
494 Возвращает pselect(not_nan_mask_a, pselect(not_nan_mask_b, op(a, b), a), b)
```

<a id="sym-1790350"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 512 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pmin(const Packet & a,const Packet & b)
```

Возвращает результат numext::mini с аргументами a,b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–512

```
512 Возвращает numext::mini(a,b)
```

<a id="sym-1790351"></a>

## Eigen::internal::pmin

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 517 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pmin(const Packet & a,const Packet & b)
```

AST · строки 517–519

```
518 Возвращает pminmax_impl<NaNPropagation>::run(a, b, EIGEN_BINARY_OP_NAN_PROPAGATION(Packet, (pmin<Packet>)))
```

<a id="sym-1790352"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 524 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pmax(const Packet & a,const Packet & b)
```

Возвращает результат numext::maxi с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 524–524

```
524 Возвращает numext::maxi(a, b)
```

<a id="sym-1790353"></a>

## Eigen::internal::pmax

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 529 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pmax(const Packet & a,const Packet & b)
```

AST · строки 529–531

```
530 Возвращает pminmax_impl<NaNPropagation>::run(a, b, EIGEN_BINARY_OP_NAN_PROPAGATION(Packet,(pmax<Packet>)))
```

<a id="sym-1790354"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 535 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pabs(const Packet & a)
```

Возвращает результат numext::abs с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–535

```
535 Возвращает numext::abs(a)
```

<a id="sym-1790355"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 537 · function

```
EIGEN_DEVICE_FUNC unsigned int Eigen::internal::pabs(const unsigned int & a)
```

AST · строки 537–537

```
537 Возвращает a
```

<a id="sym-1790356"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 539 · function

```
EIGEN_DEVICE_FUNC unsigned long Eigen::internal::pabs(const unsigned long & a)
```

AST · строки 539–539

```
539 Возвращает a
```

<a id="sym-1790357"></a>

## Eigen::internal::pabs

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 541 · function

```
EIGEN_DEVICE_FUNC unsigned long long Eigen::internal::pabs(const unsigned long long & a)
```

AST · строки 541–541

```
541 Возвращает a
```

<a id="sym-1790358"></a>

## Eigen::internal::paddsub

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 545 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::paddsub(const Packet & a,const Packet & b)
```

AST · строки 545–547

```
546 Возвращает pselect(peven_mask(a), padd(a, b), psub(a, b))
```

<a id="sym-1790359"></a>

## Eigen::internal::parg

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 551 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::parg(const Packet & a)
```

AST · строки 551–551

```
551 Объявляет — using numext::arg;
551 Возвращает arg(a)
```

<a id="sym-1790360"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 556 · function

```
EIGEN_DEVICE_FUNC int Eigen::internal::parithmetic_shift_right(const int & a)
```

AST · строки 556–556

```
556 Возвращает a >> N
```

<a id="sym-1790361"></a>

## Eigen::internal::parithmetic_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 558 · function

```
EIGEN_DEVICE_FUNC long int Eigen::internal::parithmetic_shift_right(const long int & a)
```

AST · строки 558–558

```
558 Возвращает a >> N
```

<a id="sym-1790362"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 562 · function

```
EIGEN_DEVICE_FUNC int Eigen::internal::plogical_shift_right(const int & a)
```

AST · строки 562–562

```
562 Возвращает static_cast<int>(static_cast<unsigned int>(a) >> N)
```

<a id="sym-1790363"></a>

## Eigen::internal::plogical_shift_right

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 564 · function

```
EIGEN_DEVICE_FUNC long int Eigen::internal::plogical_shift_right(const long int & a)
```

AST · строки 564–564

```
564 Возвращает static_cast<long>(static_cast<unsigned long>(a) >> N)
```

<a id="sym-1790364"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 568 · function

```
EIGEN_DEVICE_FUNC int Eigen::internal::plogical_shift_left(const int & a)
```

AST · строки 568–568

```
568 Возвращает a << N
```

<a id="sym-1790365"></a>

## Eigen::internal::plogical_shift_left

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 570 · function

```
EIGEN_DEVICE_FUNC long int Eigen::internal::plogical_shift_left(const long int & a)
```

AST · строки 570–570

```
570 Возвращает a << N
```

<a id="sym-1790366"></a>

## Eigen::internal::pfrexp

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 576 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pfrexp(const Packet & a,Packet & exponent)
```

AST · строки 576–582

```
577 Объявляет — int exp;
578 Вызывает EIGEN_USING_STD(frexp)
579 Объявляет — Packet result = static_cast<Packet>(frexp(a, &exp));
580 Записывает в exponent значение static_cast<Packet>(exp)
581 Возвращает result
```

<a id="sym-1790367"></a>

## Eigen::internal::pldexp

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 588 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pldexp(const Packet & a,const Packet & exponent)
```

AST с фрагментами · строки 588–591

```
589 Вызывает EIGEN_USING_STD(ldexp)
590 Возвращает static_cast<Packet>(ldexp(a, static_cast<int>(exponent)))
```

<a id="sym-1790368"></a>

## Eigen::internal::pabsdiff

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 595 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pabsdiff(const Packet & a,const Packet & b)
```

AST · строки 595–595

```
595 Возвращает pselect(pcmp_lt(a, b), psub(b, a), psub(a, b))
```

<a id="sym-1790369"></a>

## Eigen::internal::pload

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 599 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pload(const typename unpacket_traits<Packet>::type * from)
```

AST · строки 599–599

```
599 Возвращает *from
```

<a id="sym-1790370"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 603 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::ploadu(const typename unpacket_traits<Packet>::type * from)
```

AST · строки 603–603

```
603 Возвращает *from
```

<a id="sym-1790371"></a>

## Eigen::internal::ploadu

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 611 · prototype

```
EIGEN_DEVICE_FUNC typename enable_if<unpacket_traits<Packet>::masked_load_available,Packet>::type Eigen::internal::ploadu(const typename unpacket_traits<Packet>::type * from,typename unpacket_traits<Packet>::mask_t umask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790372"></a>

## Eigen::internal::pset1

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 615 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pset1(const typename unpacket_traits<Packet>::type & a)
```

AST · строки 615–615

```
615 Возвращает a
```

<a id="sym-1790373"></a>

## Eigen::internal::pset1frombits

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 619 · prototype

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pset1frombits(BitsType a)
```

Комментарий исходника

```
\internal \returns a packet with constant coefficients set from bits
```

<a id="sym-1790374"></a>

## Eigen::internal::pload1

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 623 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pload1(const typename unpacket_traits<Packet>::type * a)
```

AST · строки 623–623

```
623 Возвращает pset1<Packet>(*a)
```

<a id="sym-1790375"></a>

## Eigen::internal::ploaddup

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 631 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::ploaddup(const typename unpacket_traits<Packet>::type * from)
```

AST · строки 631–631

```
631 Возвращает *from
```

<a id="sym-1790376"></a>

## Eigen::internal::ploadquad

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 640 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::ploadquad(const typename unpacket_traits<Packet>::type * from)
```

AST · строки 640–641

```
641 Возвращает pload1<Packet>(from)
```

<a id="sym-1790377"></a>

## Eigen::internal::pbroadcast4

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 653 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pbroadcast4(const typename unpacket_traits<Packet>::type * a,Packet & a0,Packet & a1,Packet & a2,Packet & a3)
```

AST · строки 653–660

```
656 Записывает в a0 значение pload1<Packet>(a+0)
657 Записывает в a1 значение pload1<Packet>(a+1)
658 Записывает в a2 значение pload1<Packet>(a+2)
659 Записывает в a3 значение pload1<Packet>(a+3)
```

<a id="sym-1790378"></a>

## Eigen::internal::pbroadcast2

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 670 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pbroadcast2(const typename unpacket_traits<Packet>::type * a,Packet & a0,Packet & a1)
```

AST · строки 670–675

```
673 Записывает в a0 значение pload1<Packet>(a+0)
674 Записывает в a1 значение pload1<Packet>(a+1)
```

<a id="sym-1790379"></a>

## Eigen::internal::plset

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 679 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Packet Eigen::internal::plset(const typename unpacket_traits<Packet>::type & a)
```

AST · строки 679–679

```
679 Возвращает a
```

<a id="sym-1790380"></a>

## Eigen::internal::peven_mask

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 684 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::peven_mask(const Packet &)
```

AST с фрагментами · строки 684–692

```
685 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
686 Объявляет — const size_t n = unpacket_traits<Packet>::size;
687 Объявляет — EIGEN_ALIGN_TO_BOUNDARY(sizeof(Packet))
687 Объявляет — Scalar elements[n];
688 Цикл — for(size_t i = 0; i < n; ++i)
689   Вызывает memset(elements+i, ((i & 1) == 0 ? 0xff : 0), sizeof(Scalar))
691 Возвращает ploadu<Packet>(elements)
```

<a id="sym-1790381"></a>

## Eigen::internal::pstore

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 696 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pstore(Scalar * to,const Packet & from)
```

AST · строки 696–697

```
697 Записывает в (*to) значение from
```

<a id="sym-1790382"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 700 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pstoreu(Scalar * to,const Packet & from)
```

AST · строки 700–701

```
701 Записывает в (*to) значение from
```

<a id="sym-1790383"></a>

## Eigen::internal::pstoreu

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 710 · prototype

```
EIGEN_DEVICE_FUNC typename enable_if<unpacket_traits<Packet>::masked_store_available,void>::type Eigen::internal::pstoreu(Scalar * to,const Packet & from,typename unpacket_traits<Packet>::mask_t umask)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 980](symbols-1791.md#sym-1790423) · [строка 689](symbols-1794.md#sym-1793047)

<a id="sym-1790384"></a>

## Eigen::internal::pgather

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 712 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pgather(const Scalar * from,Index)
```

AST · строки 712–713

```
713 Возвращает ploadu<Packet>(from)
```

<a id="sym-1790385"></a>

## Eigen::internal::pscatter

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 715 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::pscatter(Scalar * to,const Packet & from,Index)
```

Передаёт управление pstore с аргументами to, from. Сам вызов записан как отдельная инструкция.

AST · строки 715–716

```
716 Вызывает pstore(to, from)
```

<a id="sym-1790386"></a>

## Eigen::internal::prefetch

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 719 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::prefetch(const Scalar * addr)
```

AST · строки 719–734

```
721 Ветка препроцессора — #if defined(EIGEN_HIP_DEVICE_COMPILE)
723   Ветка препроцессора — #elif defined(EIGEN_CUDA_ARCH)
724     Ветка препроцессора — #if defined(__LP64__) || EIGEN_OS_WIN64
726       Операция — asm(" prefetch.L1 [ %1 ];" : "=l"(addr) : "l"(addr))
727       Ветка препроцессора — #else
729         Операция — asm(" prefetch.L1 [ %1 ];" : "=r"(addr) : "r"(addr))
731     Ветка препроцессора — #elif (!EIGEN_COMP_MSVC) && (EIGEN_COMP_GNUC || EIGEN_COMP_CLANG || EIGEN_COMP_ICC)
732       Вызывает __builtin_prefetch(addr)
```

<a id="sym-1790387"></a>

## Eigen::internal::preverse

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 737 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::preverse(const Packet & a)
```

AST · строки 737–738

```
738 Возвращает a
```

<a id="sym-1790388"></a>

## Eigen::internal::pcplxflip

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 741 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pcplxflip(const Packet & a)
```

AST · строки 741–744

```
743 Возвращает Packet(numext::imag(a),numext::real(a))
```

<a id="sym-1790389"></a>

## Eigen::internal::psin

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 752 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::psin(const Packet & a)
```

AST · строки 752–752

```
752 Вызывает EIGEN_USING_STD(sin)
752 Возвращает sin(a)
```

<a id="sym-1790390"></a>

## Eigen::internal::pcos

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 756 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pcos(const Packet & a)
```

AST · строки 756–756

```
756 Вызывает EIGEN_USING_STD(cos)
756 Возвращает cos(a)
```

<a id="sym-1790391"></a>

## Eigen::internal::ptan

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 760 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::ptan(const Packet & a)
```

AST · строки 760–760

```
760 Вызывает EIGEN_USING_STD(tan)
760 Возвращает tan(a)
```

<a id="sym-1790392"></a>

## Eigen::internal::pasin

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 764 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pasin(const Packet & a)
```

AST · строки 764–764

```
764 Вызывает EIGEN_USING_STD(asin)
764 Возвращает asin(a)
```

<a id="sym-1790393"></a>

## Eigen::internal::pacos

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 768 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pacos(const Packet & a)
```

AST · строки 768–768

```
768 Вызывает EIGEN_USING_STD(acos)
768 Возвращает acos(a)
```

<a id="sym-1790394"></a>

## Eigen::internal::patan

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 772 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::patan(const Packet & a)
```

AST · строки 772–772

```
772 Вызывает EIGEN_USING_STD(atan)
772 Возвращает atan(a)
```

<a id="sym-1790395"></a>

## Eigen::internal::psinh

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 776 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::psinh(const Packet & a)
```

AST · строки 776–776

```
776 Вызывает EIGEN_USING_STD(sinh)
776 Возвращает sinh(a)
```

<a id="sym-1790396"></a>

## Eigen::internal::pcosh

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 780 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pcosh(const Packet & a)
```

AST · строки 780–780

```
780 Вызывает EIGEN_USING_STD(cosh)
780 Возвращает cosh(a)
```

<a id="sym-1790397"></a>

## Eigen::internal::ptanh

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 784 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::ptanh(const Packet & a)
```

AST · строки 784–784

```
784 Вызывает EIGEN_USING_STD(tanh)
784 Возвращает tanh(a)
```

<a id="sym-1790398"></a>

## Eigen::internal::pexp

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 788 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pexp(const Packet & a)
```

AST · строки 788–788

```
788 Вызывает EIGEN_USING_STD(exp)
788 Возвращает exp(a)
```

<a id="sym-1790399"></a>

## Eigen::internal::pexpm1

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 792 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pexpm1(const Packet & a)
```

Возвращает результат numext::expm1 с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 792–792

```
792 Возвращает numext::expm1(a)
```

<a id="sym-1790400"></a>

## Eigen::internal::plog

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 796 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::plog(const Packet & a)
```

AST · строки 796–796

```
796 Вызывает EIGEN_USING_STD(log)
796 Возвращает log(a)
```

<a id="sym-1790401"></a>

## Eigen::internal::plog1p

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 800 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::plog1p(const Packet & a)
```

Возвращает результат numext::log1p с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 800–800

```
800 Возвращает numext::log1p(a)
```

<a id="sym-1790402"></a>

## Eigen::internal::plog10

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 804 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::plog10(const Packet & a)
```

AST · строки 804–804

```
804 Вызывает EIGEN_USING_STD(log10)
804 Возвращает log10(a)
```

<a id="sym-1790403"></a>

## Eigen::internal::plog2

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 808 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::plog2(const Packet & a)
```

AST · строки 808–811

```
809 Операция — typedef typename internal::unpacket_traits<Packet>::type Scalar;
810 Возвращает pmul(pset1<Packet>(Scalar(EIGEN_LOG2E)), plog(a))
```

<a id="sym-1790404"></a>

## Eigen::internal::psqrt

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 815 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::psqrt(const Packet & a)
```

Возвращает результат numext::sqrt с аргументами a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 815–815

```
815 Возвращает numext::sqrt(a)
```

<a id="sym-1790405"></a>

## Eigen::internal::prsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 819 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::prsqrt(const Packet & a)
```

AST · строки 819–822

```
820 Операция — typedef typename internal::unpacket_traits<Packet>::type Scalar;
821 Возвращает pdiv(pset1<Packet>(Scalar(1)), psqrt(a))
```

<a id="sym-1790406"></a>

## Eigen::internal::pround

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 826 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pround(const Packet & a)
```

AST · строки 826–826

```
826 Объявляет — using numext::round;
826 Возвращает round(a)
```

<a id="sym-1790407"></a>

## Eigen::internal::pfloor

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 830 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pfloor(const Packet & a)
```

AST · строки 830–830

```
830 Объявляет — using numext::floor;
830 Возвращает floor(a)
```

<a id="sym-1790408"></a>

## Eigen::internal::print

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 835 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::print(const Packet & a)
```

AST · строки 835–835

```
835 Объявляет — using numext::rint;
835 Возвращает rint(a)
```

<a id="sym-1790409"></a>

## Eigen::internal::pceil

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 839 · function

```
EIGEN_DECLARE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS Packet Eigen::internal::pceil(const Packet & a)
```

AST · строки 839–839

```
839 Объявляет — using numext::ceil;
839 Возвращает ceil(a)
```

<a id="sym-1790410"></a>

## Eigen::internal::pfirst

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 844 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::pfirst(const Packet & a)
```

AST · строки 844–845

```
845 Возвращает a
```

<a id="sym-1790411"></a>

## Eigen::internal::predux_half_dowto4

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 853 · function

```
EIGEN_DEVICE_FUNC typename conditional<(unpacket_traits<Packet>::size%8)==0,typename unpacket_traits<Packet>::half,Packet>::type Eigen::internal::predux_half_dowto4(const Packet & a)
```

AST · строки 853–854

```
854 Возвращает a
```

<a id="sym-1790412"></a>

## Eigen::internal::predux_helper

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 859 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux_helper(const Packet & a,Op op)
```

AST с фрагментами · строки 859–870

```
860 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
861 Объявляет — const size_t n = unpacket_traits<Packet>::size;
862 Объявляет — EIGEN_ALIGN_TO_BOUNDARY(sizeof(Packet))
862 Объявляет — Scalar elements[n];
863 Вызывает pstoreu<Scalar>(elements, a)
864 Цикл — for(size_t k = n / 2; k > 0; k /= 2)
865   Цикл — for(size_t i = 0; i < k; ++i)
866     Записывает в elements[i] значение op(elements[i], elements[i + k])
869 Возвращает elements[0]
```

<a id="sym-1790413"></a>

## Eigen::internal::predux

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 875 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux(const Packet & a)
```

AST · строки 875–878

```
877 Возвращает a
```

<a id="sym-1790414"></a>

## Eigen::internal::predux_mul

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 882 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux_mul(const Packet & a)
```

AST · строки 882–886

```
884 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
885 Возвращает predux_helper(a, EIGEN_BINARY_OP_NAN_PROPAGATION(Scalar, (pmul<Scalar>)))
```

<a id="sym-1790415"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 890 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux_min(const Packet & a)
```

AST · строки 890–894

```
892 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
893 Возвращает predux_helper(a, EIGEN_BINARY_OP_NAN_PROPAGATION(Scalar, (pmin<PropagateFast, Scalar>)))
```

<a id="sym-1790416"></a>

## Eigen::internal::predux_min

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 897 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux_min(const Packet & a)
```

AST · строки 897–901

```
899 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
900 Возвращает predux_helper(a, EIGEN_BINARY_OP_NAN_PROPAGATION(Scalar, (pmin<NaNPropagation, Scalar>)))
```

<a id="sym-1790417"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 905 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux_max(const Packet & a)
```

AST · строки 905–909

```
907 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
908 Возвращает predux_helper(a, EIGEN_BINARY_OP_NAN_PROPAGATION(Scalar, (pmax<PropagateFast, Scalar>)))
```

<a id="sym-1790418"></a>

## Eigen::internal::predux_max

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 912 · function

```
EIGEN_DEVICE_FUNC typename unpacket_traits<Packet>::type Eigen::internal::predux_max(const Packet & a)
```

AST · строки 912–916

```
914 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
915 Возвращает predux_helper(a, EIGEN_BINARY_OP_NAN_PROPAGATION(Scalar, (pmax<NaNPropagation, Scalar>)))
```

<a id="sym-1790419"></a>

## Eigen::internal::predux_any

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 930 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::predux_any(const Packet & a)
```

AST · строки 930–940

```
938 Операция — typedef typename unpacket_traits<Packet>::type Scalar;
939 Возвращает numext::not_equal_strict(predux(a), Scalar(0))
```

<a id="sym-1790420"></a>

## Eigen::internal::pstore1

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 949 · function

```
void Eigen::internal::pstore1(typename unpacket_traits<Packet>::type * to,const typename unpacket_traits<Packet>::type & a)
```

AST · строки 949–952

```
951 Вызывает pstore(to, pset1<Packet>(a))
```

<a id="sym-1790421"></a>

## Eigen::internal::pmadd

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 956 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pmadd(const Packet & a,const Packet & b,const Packet & c)
```

AST · строки 956–959

```
959 Возвращает padd(pmul(a, b),c)
```

<a id="sym-1790422"></a>

## Eigen::internal::ploadt

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 964 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet Eigen::internal::ploadt(const typename unpacket_traits<Packet>::type * from)
```

AST · строки 964–970

```
966 Если (Alignment >= unpacket_traits<Packet>::alignment)
967   Возвращает pload<Packet>(from)
968 Иначе
969   Возвращает ploadu<Packet>(from)
```

<a id="sym-1790423"></a>

## Eigen::internal::pstoret

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 975 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::pstoret(Scalar * to,const Packet & from)
```

AST · строки 975–981

```
977 Если (Alignment >= unpacket_traits<Packet>::alignment)
978   Вызывает pstore(to, from)
979 Иначе
980   Вызывает pstoreu(to, from)
```

<a id="sym-1790424"></a>

## Eigen::internal::ploadt_ro

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 989 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Packet Eigen::internal::ploadt_ro(const typename unpacket_traits<Packet>::type * from)
```

AST · строки 989–992

```
991 Возвращает ploadt<Packet, LoadMode>(from)
```

<a id="sym-1790425"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 1001 · function

```
std::complex<float> Eigen::internal::pmul(const std::complex<float> & a,const std::complex<float> & b)
```

AST · строки 1001–1002

```
1002 Возвращает std::complex<float>(a.real()*b.real() - a.imag()*b.imag(), a.imag()*b.real() + a.real()*b.imag())
```

<a id="sym-1790426"></a>

## Eigen::internal::pmul

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 1004 · function

```
std::complex<double> Eigen::internal::pmul(const std::complex<double> & a,const std::complex<double> & b)
```

AST · строки 1004–1005

```
1005 Возвращает std::complex<double>(a.real()*b.real() - a.imag()*b.imag(), a.imag()*b.real() + a.real()*b.imag())
```

<a id="sym-1790427"></a>

## Eigen::internal::ptranspose

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 1019 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::ptranspose(PacketBlock<Packet,1> &)
```

AST · строки 1019–1021

```
1019 Пустое тело функции.
```

<a id="sym-1790428"></a>

## Eigen::internal::pblend

Source/ThirdParty/Eigen/Eigen/src/Core/GenericPacketMath.h, строка 1032 · function

```
EIGEN_DEVICE_FUNC Packet Eigen::internal::pblend(const Selector<unpacket_traits<Packet>::size> & ifPacket,const Packet & thenPacket,const Packet & elsePacket)
```

AST · строки 1032–1034

```
1033 Возвращает ifPacket.select[0] ? thenPacket : elsePacket
```

<a id="sym-1790429"></a>

## Eigen::pow

Source/ThirdParty/Eigen/Eigen/src/Core/GlobalFunctions.h, строка 113 · prototype

```
Eigen::pow(const Eigen::ArrayBase<Derived> & x,const ScalarExponent & exponent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790430"></a>

## Eigen::pow

Source/ThirdParty/Eigen/Eigen/src/Core/GlobalFunctions.h, строка 143 · function

```
const Eigen::CwiseBinaryOp<Eigen::internal::scalar_pow_op<typename Derived::Scalar,typename ExponentDerived::Scalar>,const Derived,const ExponentDerived> Eigen::pow(const Eigen::ArrayBase<Derived> & x,const Eigen::ArrayBase<ExponentDerived> & exponents)
```

AST · строки 143–149

```
145 Возвращает Eigen::CwiseBinaryOp<Eigen::internal::scalar_pow_op<typename Derived::Scalar, typename ExponentDerived::Scalar>, const Derived, const ExponentDerived>( x.derived(), exponents.derived() )
```

<a id="sym-1790431"></a>

## Eigen::pow

Source/ThirdParty/Eigen/Eigen/src/Core/GlobalFunctions.h, строка 167 · prototype

```
const CwiseBinaryOp<internal::scalar_pow_op<Scalar,Derived::Scalar>,Constant<Scalar>,Derived> Eigen::pow(const Scalar & x,const Eigen::ArrayBase<Derived> & x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790432"></a>

## Eigen::EIGEN_MSVC10_WORKAROUND_BINARYOP_RETURN_TYPE

Source/ThirdParty/Eigen/Eigen/src/Core/GlobalFunctions.h, строка 171 · function

```
EIGEN_DEVICE_FUNC Eigen::EIGEN_MSVC10_WORKAROUND_BINARYOP_RETURN_TYPE(const EIGEN_SCALAR_BINARYOP_EXPR_RETURN_TYPE (typename internal::promote_scalar_arg<typename Derived::Scalar EIGEN_COMMA Scalar EIGEN_COMMA EIGEN_SCALAR_BINARY_SUPPORTED (pow,Scalar,typename Derived::Scalar)>::type,Derived,pow))
```

Границы Ctags с фрагментами · строки 171–180

```
176 Операция — typedef typename internal::promote_scalar_arg<typename Derived::Scalar,Scalar, EIGEN_SCALAR_BINARY_SUPPORTED(pow,Scalar,typename Derived::Scalar)>::type PromotedScalar;
178 Возвращает EIGEN_SCALAR_BINARYOP_EXPR_RETURN_TYPE(PromotedScalar,Derived,pow)( typename internal::plain_constant_type<Derived,PromotedScalar>::type(exponents.derived().rows(), exponents.derived().cols(), internal::scalar_constant_op<PromotedScalar>(x)), exponents.derived())
```

<a id="sym-1790433"></a>

## Eigen::internal::print_matrix

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 22 · prototype

```
std::ostream & Eigen::internal::print_matrix(std::ostream & s,const Derived & _m,const IOFormat & fmt)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790438)

<a id="sym-1790434"></a>

## Eigen::IOFormat::IOFormat

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 54 · function

```
Eigen::IOFormat::IOFormat(int _precision=StreamPrecision,int _flags=0,const std::string & _coeffSeparator=" ",const std::string & _rowSeparator="\n",const std::string & _rowPrefix="",const std::string & _rowSuffix="",const std::string & _matPrefix="",const std::string & _matSuffix="",const char _fill=' ')
```

AST · строки 54–71

```
58 Инициализирует — : matPrefix(_matPrefix), matSuffix(_matSuffix), rowPrefix(_rowPrefix), rowSuffix(_rowSuffix), rowSeparator(_rowSeparator), rowSpacer(""), coeffSeparator(_coeffSeparator), fill(_fill), precision(_precision), flags(_flags)
63 Если ((flags & DontAlignCols))
64   Завершает вызов без значения
65 Объявляет — int i = int(matSuffix.length())-1;
66 Цикл с условием — while (i>=0 && matSuffix[i]!='\n')
68   Обновляет rowSpacer операцией += с ' '
69   Операция — i--
```

<a id="sym-1790435"></a>

## Eigen::WithFormat::WithFormat

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 100 · function

```
Eigen::WithFormat::WithFormat(const ExpressionType & matrix,const IOFormat & format)
```

AST · строки 100–102

```
101 Инициализирует — : m_matrix(matrix), m_format(format)
102 Пустое тело функции.
```

<a id="sym-1790436"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 104 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const WithFormat & wf)
```

Границы Ctags · строки 104–107

```
106 Возвращает internal::print_matrix(s, wf.m_matrix.eval(), wf.m_format)
```

<a id="sym-1790437"></a>

## Eigen::internal::significant_decimals_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 122 · function

```
int Eigen::internal::significant_decimals_impl::run()
```

AST · строки 122–125

```
124 Возвращает NumTraits<Scalar>::digits10()
```

<a id="sym-1790438"></a>

## Eigen::internal::print_matrix

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 131 · function

```
std::ostream & Eigen::internal::print_matrix(std::ostream & s,const Derived & _m,const IOFormat & fmt)
```

Границы Ctags · строки 131–233

```
133 Объявляет — using internal::is_same;
134 Объявляет — using internal::conditional;
136 Если (_m.size() == 0)
138   Операция — s << fmt.matPrefix << fmt.matSuffix
139   Возвращает s
142 Объявляет — typename Derived::Nested m = _m;
143 Операция — typedef typename Derived::Scalar Scalar;
144 Операция — typedef typename conditional< is_same<Scalar, char>::value || is_same<Scalar, unsigned char>::value || is_same<Scalar, numext::int8_t>::value || is_same<Scalar, numext::uint8_t>::value, int, typename conditional< is_same<Scalar, std::complex<char> >::value || is_same<Scalar, std::complex<unsigned char> >::value || is_same<Scalar, std::complex<numext::int8_t> >::value || is_same<Scalar, std::complex<numext::uint8_t> >::value, std::complex<int>, const Scalar& >::type >::type PrintType;
161 Объявляет — Index width = 0;
163 Объявляет — std::streamsize explicit_precision;
164 Если (fmt.precision == StreamPrecision)
166   Записывает в explicit_precision значение 0
168 Иначе
168   Если (fmt.precision == FullPrecision)
170     Если (NumTraits<Scalar>::IsInteger)
172       Записывает в explicit_precision значение 0
174     Иначе
176       Записывает в explicit_precision значение significant_decimals_impl<Scalar>::run()
179   Иначе
181     Записывает в explicit_precision значение fmt.precision
184 Объявляет — std::streamsize old_precision = 0;
185 Если (explicit_precision)
185   Записывает в old_precision значение s.precision(explicit_precision)
187 Объявляет — bool align_cols = !(fmt.flags & DontAlignCols);
188 Если (align_cols)
191   Цикл — for(Index j = 0; j < m.cols(); ++j)
192     Цикл — for(Index i = 0; i < m.rows(); ++i)
194       Объявляет — std::stringstream sstr;
195       Вызывает sstr.copyfmt(s)
196       Операция — sstr << static_cast<PrintType>(m.coeff(i,j))
197       Записывает в width значение std::max<Index>(width, Index(sstr.str().length()))
200 Объявляет — std::streamsize old_width = s.width();
201 Объявляет — char old_fill_character = s.fill();
202 Операция — s << fmt.matPrefix
203 Цикл — for(Index i = 0; i < m.rows(); ++i)
205   Если (i)
206     Операция — s << fmt.rowSpacer
207   Операция — s << fmt.rowPrefix
208   Если (width)
209     Вызывает s.fill(fmt.fill)
210     Вызывает s.width(width)
212   Операция — s << static_cast<PrintType>(m.coeff(i, 0))
213   Цикл — for(Index j = 1; j < m.cols(); ++j)
215     Операция — s << fmt.coeffSeparator
216     Если (width)
217       Вызывает s.fill(fmt.fill)
218       Вызывает s.width(width)
220     Операция — s << static_cast<PrintType>(m.coeff(i, j))
222   Операция — s << fmt.rowSuffix
223   Если ( i < m.rows() - 1)
224     Операция — s << fmt.rowSeparator
226 Операция — s << fmt.matSuffix
227 Если (explicit_precision)
227   Вызывает s.precision(old_precision)
228 Если (width)
229   Вызывает s.fill(old_fill_character)
230   Вызывает s.width(old_width)
232 Возвращает s
```

<a id="sym-1790439"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/Eigen/src/Core/IO.h, строка 249 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const DenseBase<Derived> & m)
```

Границы Ctags · строки 249–254

```
253 Возвращает internal::print_matrix(s, m.eval(), EIGEN_DEFAULT_IO_FORMAT)
```

<a id="sym-1790440"></a>

## Eigen::IndexedView::IndexedView

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 120 · function

```
Eigen::IndexedView::IndexedView(XprType & xpr,const T0 & rowIndices,const T1 & colIndices)
```

AST · строки 120–122

```
121 Инициализирует — : m_xpr(xpr), m_rowIndices(rowIndices), m_colIndices(colIndices)
122 Пустое тело функции.
```

<a id="sym-1790441"></a>

## Eigen::IndexedView::rows

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 125 · function

```
Index Eigen::IndexedView::rows() const
```

Возвращает результат internal::size с аргументами m_rowIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–125

```
125 Возвращает internal::size(m_rowIndices)
```

<a id="sym-1790442"></a>

## Eigen::IndexedView::cols

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 128 · function

```
Index Eigen::IndexedView::cols() const
```

Возвращает результат internal::size с аргументами m_colIndices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает internal::size(m_colIndices)
```

<a id="sym-1790443"></a>

## Eigen::IndexedView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 132 · function

```
const typename internal::remove_all<XprType>::type & Eigen::IndexedView::nestedExpression() const
```

AST · строки 132–132

```
132 Возвращает m_xpr
```

<a id="sym-1790444"></a>

## Eigen::IndexedView::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 136 · function

```
internal::remove_reference<XprType>::type & Eigen::IndexedView::nestedExpression()
```

AST · строки 136–136

```
136 Возвращает m_xpr
```

<a id="sym-1790445"></a>

## Eigen::IndexedView::rowIndices

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 139 · function

```
const RowIndices & Eigen::IndexedView::rowIndices() const
```

Границы Ctags · строки 139–139

```
139 Возвращает m_rowIndices
```

<a id="sym-1790446"></a>

## Eigen::IndexedView::colIndices

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 142 · function

```
const ColIndices & Eigen::IndexedView::colIndices() const
```

Границы Ctags · строки 142–142

```
142 Возвращает m_colIndices
```

<a id="sym-1790447"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 181 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::unary_evaluator::unary_evaluator(const XprType & xpr)
```

Передаёт управление EIGEN_INTERNAL_CHECK_COST_VALUE с аргументами CoeffReadCost. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 181–184

```
183 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1790448"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 190 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index row,Index col) const
```

AST · строки 190–193

```
192 Возвращает m_argImpl.coeff(m_xpr.rowIndices()[row], m_xpr.colIndices()[col])
```

<a id="sym-1790449"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 196 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index row,Index col)
```

Границы Ctags · строки 196–199

```
198 Возвращает m_argImpl.coeffRef(m_xpr.rowIndices()[row], m_xpr.colIndices()[col])
```

<a id="sym-1790450"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 202 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::internal::unary_evaluator::coeffRef(Index index)
```

Границы Ctags с фрагментами · строки 202–208

```
204 Вызывает EIGEN_STATIC_ASSERT_LVALUE(XprType)
205 Объявляет — Index row = XprType::RowsAtCompileTime == 1 ? 0 : index;
206 Объявляет — Index col = XprType::RowsAtCompileTime == 1 ? index : 0;
207 Возвращает m_argImpl.coeffRef( m_xpr.rowIndices()[row], m_xpr.colIndices()[col])
```

<a id="sym-1790451"></a>

## Eigen::internal::unary_evaluator::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 211 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::internal::unary_evaluator::coeffRef(Index index) const
```

Границы Ctags · строки 211–216

```
213 Объявляет — Index row = XprType::RowsAtCompileTime == 1 ? 0 : index;
214 Объявляет — Index col = XprType::RowsAtCompileTime == 1 ? index : 0;
215 Возвращает m_argImpl.coeffRef( m_xpr.rowIndices()[row], m_xpr.colIndices()[col])
```

<a id="sym-1790452"></a>

## Eigen::internal::unary_evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/IndexedView.h, строка 219 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const CoeffReturnType Eigen::internal::unary_evaluator::coeff(Index index) const
```

AST · строки 219–224

```
221 Объявляет — Index row = XprType::RowsAtCompileTime == 1 ? 0 : index;
222 Объявляет — Index col = XprType::RowsAtCompileTime == 1 ? index : 0;
223 Возвращает m_argImpl.coeff( m_xpr.rowIndices()[row], m_xpr.colIndices()[col])
```

<a id="sym-1790453"></a>

## Eigen::Inverse::Inverse

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 53 · function

```
EIGEN_DEVICE_FUNC Eigen::Inverse::Inverse(const XprType & xpr)
```

AST · строки 53–55

```
54 Инициализирует — : m_xpr(xpr)
55 Пустое тело функции.
```

<a id="sym-1790454"></a>

## Eigen::Inverse::rows

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Inverse::rows() const
```

Возвращает результат m_xpr.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–57

```
57 Возвращает m_xpr.cols()
```

<a id="sym-1790455"></a>

## Eigen::Inverse::cols

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 58 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Inverse::cols() const
```

Возвращает результат m_xpr.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 58–58

```
58 Возвращает m_xpr.rows()
```

<a id="sym-1790456"></a>

## Eigen::Inverse::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 60 · function

```
EIGEN_DEVICE_FUNC const XprTypeNestedCleaned & Eigen::Inverse::nestedExpression() const
```

Границы Ctags · строки 60–60

```
60 Возвращает m_xpr
```

<a id="sym-1790457"></a>

## Eigen::InverseImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 76 · prototype

```
Scalar Eigen::InverseImpl::coeff(Index row,Index col) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790458"></a>

## Eigen::InverseImpl::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 77 · prototype

```
Scalar Eigen::InverseImpl::coeff(Index i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790459"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/Inverse.h, строка 102 · function

```
Eigen::internal::unary_evaluator::unary_evaluator(const InverseType & inv_xpr)
```

AST · строки 102–107

```
103 Инициализирует — : m_result(inv_xpr.rows(), inv_xpr.cols())
105 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
106 Вызывает internal::call_assignment_no_alias(m_result, inv_xpr)
```

<a id="sym-1790460"></a>

## Eigen::Map::cast_to_pointer_type

Source/ThirdParty/Eigen/Eigen/src/Core/Map.h, строка 105 · function

```
EIGEN_DEVICE_FUNC PointerType Eigen::Map::cast_to_pointer_type(PointerArgType ptr)
```

AST · строки 105–105

```
105 Возвращает ptr
```

<a id="sym-1790461"></a>

## Eigen::Map::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Map.h, строка 108 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Map::innerStride() const
```

AST · строки 108–111

```
110 Возвращает StrideType::InnerStrideAtCompileTime != 0 ? m_stride.inner() : 1
```

<a id="sym-1790462"></a>

## Eigen::Map::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Map.h, строка 114 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Map::outerStride() const
```

AST · строки 114–121

```
116 Возвращает StrideType::OuterStrideAtCompileTime != 0 ? m_stride.outer() : internal::traits<Map>::OuterStrideAtCompileTime != Dynamic ? Index(internal::traits<Map>::OuterStrideAtCompileTime) : IsVectorAtCompileTime ? (this->size() * innerStride()) : int(Flags)&RowMajorBit ? (this->cols() * innerStride()) : (this->rows() * innerStride())
```

<a id="sym-1790463"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/Map.h, строка 129 · function

```
EIGEN_DEVICE_FUNC Eigen::Map::Map(PointerArgType dataPtr,const StrideType & stride=StrideType ())
```

AST · строки 129–133

```
130 Инициализирует — : Base(cast_to_pointer_type(dataPtr)), m_stride(stride)
132 Вызывает PlainObjectType::Base::_check_template_params()
```

<a id="sym-1790464"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/Map.h, строка 142 · function

```
EIGEN_DEVICE_FUNC Eigen::Map::Map(PointerArgType dataPtr,Index size,const StrideType & stride=StrideType ())
```

AST · строки 142–146

```
143 Инициализирует — : Base(cast_to_pointer_type(dataPtr), size), m_stride(stride)
145 Вызывает PlainObjectType::Base::_check_template_params()
```

<a id="sym-1790465"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/Map.h, строка 156 · function

```
EIGEN_DEVICE_FUNC Eigen::Map::Map(PointerArgType dataPtr,Index rows,Index cols,const StrideType & stride=StrideType ())
```

AST · строки 156–160

```
157 Инициализирует — : Base(cast_to_pointer_type(dataPtr), rows, cols), m_stride(stride)
159 Вызывает PlainObjectType::Base::_check_template_params()
```

<a id="sym-1790466"></a>

## Eigen::MapBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 91 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::MapBase::rows() const
```

Возвращает результат m_rows.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает m_rows.value()
```

<a id="sym-1790467"></a>

## Eigen::MapBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 94 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::MapBase::cols() const
```

Возвращает результат m_cols.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает m_cols.value()
```

<a id="sym-1790468"></a>

## Eigen::MapBase::data

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 102 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::MapBase::data() const
```

AST · строки 102–102

```
102 Возвращает m_data
```

<a id="sym-1790469"></a>

## Eigen::MapBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 106 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::MapBase::coeff(Index rowId,Index colId) const
```

Границы Ctags · строки 106–109

```
108 Возвращает m_data[colId * colStride() + rowId * rowStride()]
```

<a id="sym-1790470"></a>

## Eigen::MapBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 113 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::MapBase::coeff(Index index) const
```

Границы Ctags с фрагментами · строки 113–117

```
115 Вызывает EIGEN_STATIC_ASSERT_INDEX_BASED_ACCESS(Derived)
116 Возвращает m_data[index * innerStride()]
```

<a id="sym-1790471"></a>

## Eigen::MapBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 121 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::MapBase::coeffRef(Index rowId,Index colId) const
```

Границы Ctags · строки 121–124

```
123 Возвращает this->m_data[colId * colStride() + rowId * rowStride()]
```

<a id="sym-1790472"></a>

## Eigen::MapBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 128 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::MapBase::coeffRef(Index index) const
```

Границы Ctags с фрагментами · строки 128–132

```
130 Вызывает EIGEN_STATIC_ASSERT_INDEX_BASED_ACCESS(Derived)
131 Возвращает this->m_data[index * innerStride()]
```

<a id="sym-1790473"></a>

## Eigen::MapBase::packet

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 136 · function

```
PacketScalar Eigen::MapBase::packet(Index rowId,Index colId) const
```

AST · строки 136–140

```
138 Возвращает internal::ploadt<PacketScalar, LoadMode> (m_data + (colId * colStride() + rowId * rowStride()))
```

<a id="sym-1790474"></a>

## Eigen::MapBase::packet

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 144 · function

```
PacketScalar Eigen::MapBase::packet(Index index) const
```

AST с фрагментами · строки 144–148

```
146 Вызывает EIGEN_STATIC_ASSERT_INDEX_BASED_ACCESS(Derived)
147 Возвращает internal::ploadt<PacketScalar, LoadMode>(m_data + index * innerStride())
```

<a id="sym-1790475"></a>

## Eigen::MapBase::MapBase

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 152 · function

```
EIGEN_DEVICE_FUNC Eigen::MapBase::MapBase(PointerType dataPtr)
```

AST с фрагментами · строки 152–156

```
152 Инициализирует — : m_data(dataPtr), m_rows(RowsAtCompileTime), m_cols(ColsAtCompileTime)
154 Вызывает EIGEN_STATIC_ASSERT_FIXED_SIZE(Derived)
155 Вызывает checkSanity<Derived>()
```

<a id="sym-1790476"></a>

## Eigen::MapBase::MapBase

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 160 · function

```
EIGEN_DEVICE_FUNC Eigen::MapBase::MapBase(PointerType dataPtr,Index vecSize)
```

AST с фрагментами · строки 160–169

```
161 Инициализирует — : m_data(dataPtr), m_rows(RowsAtCompileTime == Dynamic ? vecSize : Index(RowsAtCompileTime)), m_cols(ColsAtCompileTime == Dynamic ? vecSize : Index(ColsAtCompileTime))
165 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
166 Вызывает eigen_assert(vecSize >= 0)
167 Вызывает eigen_assert(dataPtr == 0 || SizeAtCompileTime == Dynamic || SizeAtCompileTime == vecSize)
168 Вызывает checkSanity<Derived>()
```

<a id="sym-1790477"></a>

## Eigen::MapBase::MapBase

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 173 · function

```
EIGEN_DEVICE_FUNC Eigen::MapBase::MapBase(PointerType dataPtr,Index rows,Index cols)
```

AST · строки 173–180

```
174 Инициализирует — : m_data(dataPtr), m_rows(rows), m_cols(cols)
176 Вызывает eigen_assert( (dataPtr == 0) || ( rows >= 0 && (RowsAtCompileTime == Dynamic || RowsAtCompileTime == rows) && cols >= 0 && (ColsAtCompileTime == Dynamic || ColsAtCompileTime == cols)))
179 Вызывает checkSanity<Derived>()
```

<a id="sym-1790478"></a>

## Eigen::MapBase::EIGEN_DEFAULT_EMPTY_CONSTRUCTOR_AND_DESTRUCTOR

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 188 · function

```
MapBase Eigen::MapBase::EIGEN_DEFAULT_EMPTY_CONSTRUCTOR_AND_DESTRUCTOR(MapBase)
```

Границы Ctags · строки 188–201

```
194 Ветка препроцессора — #if EIGEN_MAX_ALIGN_BYTES>0
196   Объявляет — const Index minInnerStride = InnerStrideAtCompileTime == Dynamic ? 1 : Index(InnerStrideAtCompileTime);
197   Вызывает EIGEN_ONLY_USED_FOR_DEBUG(minInnerStride)
198   Вызывает eigen_assert(( ((internal::UIntPtr(m_data) % internal::traits<Derived>::Alignment) == 0) || (cols() * rows() * minInnerStride * sizeof(Scalar)) < internal::traits<Derived>::Alignment ) && "data is not aligned")
```

<a id="sym-1790479"></a>

## Eigen::MapBase::checkSanity

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 205 · function

```
EIGEN_DEVICE_FUNC void Eigen::MapBase::checkSanity(typename internal::enable_if<internal::traits<T>::Alignment==0,void * >::type=0) const
```

AST · строки 205–206

```
206 Пустое тело функции.
```

<a id="sym-1790480"></a>

## Eigen::MapBase::data

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 255 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::MapBase::data() const
```

AST · строки 255–255

```
255 Возвращает this->m_data
```

<a id="sym-1790481"></a>

## Eigen::MapBase::data

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 257 · function

```
EIGEN_DEVICE_FUNC ScalarWithConstIfNotLvalue * Eigen::MapBase::data()
```

AST · строки 257–257

```
257 Возвращает this->m_data
```

<a id="sym-1790482"></a>

## Eigen::MapBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 260 · function

```
EIGEN_DEVICE_FUNC ScalarWithConstIfNotLvalue & Eigen::MapBase::coeffRef(Index row,Index col)
```

Границы Ctags · строки 260–263

```
262 Возвращает this->m_data[col * colStride() + row * rowStride()]
```

<a id="sym-1790483"></a>

## Eigen::MapBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 266 · function

```
EIGEN_DEVICE_FUNC ScalarWithConstIfNotLvalue & Eigen::MapBase::coeffRef(Index index)
```

Границы Ctags с фрагментами · строки 266–270

```
268 Вызывает EIGEN_STATIC_ASSERT_INDEX_BASED_ACCESS(Derived)
269 Возвращает this->m_data[index * innerStride()]
```

<a id="sym-1790484"></a>

## Eigen::MapBase::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 273 · function

```
void Eigen::MapBase::writePacket(Index row,Index col,const PacketScalar & val)
```

AST · строки 273–277

```
275 Вызывает internal::pstoret<Scalar, PacketScalar, StoreMode> (this->m_data + (col * colStride() + row * rowStride()), val)
```

<a id="sym-1790485"></a>

## Eigen::MapBase::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 280 · function

```
void Eigen::MapBase::writePacket(Index index,const PacketScalar & val)
```

AST с фрагментами · строки 280–285

```
282 Вызывает EIGEN_STATIC_ASSERT_INDEX_BASED_ACCESS(Derived)
283 Вызывает internal::pstoret<Scalar, PacketScalar, StoreMode> (this->m_data + index * innerStride(), val)
```

<a id="sym-1790486"></a>

## Eigen::MapBase::MapBase

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 287 · function

```
EIGEN_DEVICE_FUNC Eigen::MapBase::MapBase(PointerType dataPtr)
```

Границы Ctags · строки 287–287

```
287 Пустое тело функции.
```

<a id="sym-1790487"></a>

## Eigen::MapBase::MapBase

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 288 · function

```
EIGEN_DEVICE_FUNC Eigen::MapBase::MapBase(PointerType dataPtr,Index vecSize)
```

Границы Ctags · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1790488"></a>

## Eigen::MapBase::MapBase

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 289 · function

```
EIGEN_DEVICE_FUNC Eigen::MapBase::MapBase(PointerType dataPtr,Index rows,Index cols)
```

Границы Ctags · строки 289–289

```
289 Пустое тело функции.
```

<a id="sym-1790489"></a>

## Eigen::MapBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/MapBase.h, строка 292 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::MapBase::operator =(const MapBase & other)
```

Границы Ctags · строки 292–296

```
294 Вызывает ReadOnlyMapBase::Base::operator=(other)
295 Возвращает derived()
```

<a id="sym-1790490"></a>

## Eigen::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 25 · function

```
long Eigen::abs(long x)
```

AST · строки 25–25

```
25 Возвращает (labs(x))
```

<a id="sym-1790491"></a>

## Eigen::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 26 · function

```
double Eigen::abs(double x)
```

AST · строки 26–26

```
26 Возвращает (fabs(x))
```

<a id="sym-1790492"></a>

## Eigen::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 27 · function

```
float Eigen::abs(float x)
```

AST · строки 27–27

```
27 Возвращает (fabsf(x))
```

<a id="sym-1790493"></a>

## Eigen::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 28 · function

```
long double Eigen::abs(long double x)
```

AST · строки 28–28

```
28 Возвращает (fabsl(x))
```

<a id="sym-1790494"></a>

## Eigen::internal::real_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 82 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::real_default_impl::run(const Scalar & x)
```

AST · строки 82–85

```
84 Возвращает x
```

<a id="sym-1790495"></a>

## Eigen::internal::real_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 93 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::real_default_impl::run(const Scalar & x)
```

AST · строки 93–97

```
95 Объявляет — using std::real;
96 Возвращает real(x)
```

<a id="sym-1790496"></a>

## Eigen::internal::real_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 108 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::real_impl::run(const std::complex<T> & x)
```

Возвращает результат x.real без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает x.real()
```

<a id="sym-1790497"></a>

## Eigen::internal::imag_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 130 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::imag_default_impl::run(const Scalar &)
```

Возвращает результат RealScalar с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает RealScalar(0)
```

<a id="sym-1790498"></a>

## Eigen::internal::imag_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 141 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::imag_default_impl::run(const Scalar & x)
```

AST · строки 141–145

```
143 Объявляет — using std::imag;
144 Возвращает imag(x)
```

<a id="sym-1790499"></a>

## Eigen::internal::imag_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 156 · function

```
EIGEN_DEVICE_FUNC T Eigen::internal::imag_impl::run(const std::complex<T> & x)
```

Возвращает результат x.imag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает x.imag()
```

<a id="sym-1790500"></a>

## Eigen::internal::real_ref_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 178 · function

```
EIGEN_DEVICE_FUNC RealScalar & Eigen::internal::real_ref_impl::run(Scalar & x)
```

Границы Ctags · строки 178–181

```
180 Возвращает reinterpret_cast<RealScalar*>(&x)[0]
```

<a id="sym-1790501"></a>

## Eigen::internal::real_ref_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 183 · function

```
EIGEN_DEVICE_FUNC const RealScalar & Eigen::internal::real_ref_impl::run(const Scalar & x)
```

Границы Ctags · строки 183–186

```
185 Возвращает reinterpret_cast<const RealScalar*>(&x)[0]
```

<a id="sym-1790502"></a>

## Eigen::internal::imag_ref_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 204 · function

```
EIGEN_DEVICE_FUNC RealScalar & Eigen::internal::imag_ref_default_impl::run(Scalar & x)
```

Границы Ctags · строки 204–207

```
206 Возвращает reinterpret_cast<RealScalar*>(&x)[1]
```

<a id="sym-1790503"></a>

## Eigen::internal::imag_ref_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 209 · function

```
EIGEN_DEVICE_FUNC const RealScalar & Eigen::internal::imag_ref_default_impl::run(const Scalar & x)
```

Границы Ctags · строки 209–212

```
211 Возвращает reinterpret_cast<RealScalar*>(&x)[1]
```

<a id="sym-1790504"></a>

## Eigen::internal::imag_ref_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 219 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Scalar Eigen::internal::imag_ref_default_impl::run(Scalar &)
```

Возвращает результат Scalar с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает Scalar(0)
```

<a id="sym-1790505"></a>

## Eigen::internal::imag_ref_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 224 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR const Scalar Eigen::internal::imag_ref_default_impl::run(const Scalar &)
```

Возвращает результат Scalar с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает Scalar(0)
```

<a id="sym-1790506"></a>

## Eigen::internal::conj_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 247 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::conj_default_impl::run(const Scalar & x)
```

AST · строки 247–250

```
249 Возвращает x
```

<a id="sym-1790507"></a>

## Eigen::internal::conj_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 257 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::conj_default_impl::run(const Scalar & x)
```

AST · строки 257–261

```
259 Объявляет — using std::conj;
260 Возвращает conj(x)
```

<a id="sym-1790508"></a>

## Eigen::internal::abs2_impl_default::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 282 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::abs2_impl_default::run(const Scalar & x)
```

AST · строки 282–285

```
284 Возвращает x*x
```

<a id="sym-1790509"></a>

## Eigen::internal::abs2_impl_default::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 293 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::abs2_impl_default::run(const Scalar & x)
```

AST · строки 293–296

```
295 Возвращает x.real()*x.real() + x.imag()*x.imag()
```

<a id="sym-1790510"></a>

## Eigen::internal::abs2_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 304 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::abs2_impl::run(const Scalar & x)
```

AST · строки 304–307

```
306 Возвращает abs2_impl_default<Scalar,NumTraits<Scalar>::IsComplex>::run(x)
```

<a id="sym-1790511"></a>

## Eigen::internal::sqrt_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 324 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Scalar Eigen::internal::sqrt_impl::run(const Scalar & x)
```

AST · строки 324–328

```
326 Вызывает EIGEN_USING_STD(sqrt)
327 Возвращает sqrt(x)
```

<a id="sym-1790512"></a>

## Eigen::internal::complex_sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 332 · prototype

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::complex_sqrt(const std::complex<T> & a_x)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790685)

Комментарий исходника

```
Complex sqrt defined in MathFunctionsImpl.h.
```

<a id="sym-1790513"></a>

## Eigen::internal::sqrt_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 340 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE std::complex<T> Eigen::internal::sqrt_impl::run(const std::complex<T> & x)
```

Границы Ctags · строки 340–343

```
342 Возвращает complex_sqrt<T>(x)
```

<a id="sym-1790514"></a>

## Eigen::internal::complex_rsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 357 · prototype

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::complex_rsqrt(const std::complex<T> & a_x)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790686)

Комментарий исходника

```
Complex rsqrt defined in MathFunctionsImpl.h.
```

<a id="sym-1790515"></a>

## Eigen::internal::rsqrt_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 363 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE std::complex<T> Eigen::internal::rsqrt_impl::run(const std::complex<T> & x)
```

Границы Ctags · строки 363–366

```
365 Возвращает complex_rsqrt<T>(x)
```

<a id="sym-1790516"></a>

## Eigen::internal::norm1_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 387 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::norm1_default_impl::run(const Scalar & x)
```

AST · строки 387–391

```
389 Вызывает EIGEN_USING_STD(abs)
390 Возвращает abs(x.real()) + abs(x.imag())
```

<a id="sym-1790517"></a>

## Eigen::internal::norm1_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 398 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::norm1_default_impl::run(const Scalar & x)
```

AST · строки 398–402

```
400 Вызывает EIGEN_USING_STD(abs)
401 Возвращает abs(x)
```

<a id="sym-1790518"></a>

## Eigen::internal::cast_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 434 · function

```
EIGEN_DEVICE_FUNC NewType Eigen::internal::cast_impl::run(const OldType & x)
```

AST · строки 434–437

```
436 Возвращает static_cast<NewType>(x)
```

<a id="sym-1790519"></a>

## Eigen::internal::cast_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 449 · function

```
EIGEN_DEVICE_FUNC NewType Eigen::internal::cast_impl::run(const OldType & x)
```

AST · строки 449–453

```
451 Операция — typedef typename NumTraits<NewType>::Real NewReal;
452 Возвращает static_cast<NewType>(static_cast<NewReal>(x))
```

<a id="sym-1790520"></a>

## Eigen::internal::cast

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 460 · function

```
EIGEN_DEVICE_FUNC NewType Eigen::internal::cast(const OldType & x)
```

AST · строки 460–463

```
462 Возвращает cast_impl<OldType, NewType>::run(x)
```

<a id="sym-1790521"></a>

## Eigen::internal::round_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 473 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::round_impl::run(const Scalar & x)
```

AST с фрагментами · строки 473–480

```
475 Вызывает EIGEN_STATIC_ASSERT((!NumTraits<Scalar>::IsComplex), NUMERIC_TYPE_MUST_BE_REAL)
476 Ветка препроцессора — #if EIGEN_HAS_CXX11_MATH
477   Вызывает EIGEN_USING_STD(round)
479 Возвращает Scalar(round(x))
```

<a id="sym-1790522"></a>

## Eigen::internal::round_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 489 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::round_impl::run(const float & x)
```

AST · строки 489–492

```
491 Возвращает ::roundf(x)
```

<a id="sym-1790523"></a>

## Eigen::internal::round_using_floor_ceil_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 499 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::round_using_floor_ceil_impl::run(const Scalar & x)
```

AST с фрагментами · строки 499–512

```
501 Вызывает EIGEN_STATIC_ASSERT((!NumTraits<Scalar>::IsComplex), NUMERIC_TYPE_MUST_BE_REAL)
503 Вызывает EIGEN_USING_STD(floor)
504 Вызывает EIGEN_USING_STD(ceil)
507 Объявляет — const Scalar limit = Scalar(1ull << (NumTraits<Scalar>::digits() - 1));
508 Если (x >= limit || x <= -limit)
509   Возвращает x
511 Возвращает (x > Scalar(0)) ? Scalar(floor(x + Scalar(0.5))) : Scalar(ceil(x - Scalar(0.5)))
```

<a id="sym-1790524"></a>

## Eigen::internal::rint_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 536 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::rint_impl::run(const Scalar & x)
```

AST с фрагментами · строки 536–543

```
538 Вызывает EIGEN_STATIC_ASSERT((!NumTraits<Scalar>::IsComplex), NUMERIC_TYPE_MUST_BE_REAL)
539 Ветка препроцессора — #if EIGEN_HAS_CXX11_MATH
540   Вызывает EIGEN_USING_STD(rint)
542 Возвращает rint(x)
```

<a id="sym-1790525"></a>

## Eigen::internal::rint_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 550 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::rint_impl::run(const double & x)
```

AST · строки 550–553

```
552 Возвращает ::rint(x)
```

<a id="sym-1790526"></a>

## Eigen::internal::rint_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 558 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::rint_impl::run(const float & x)
```

AST · строки 558–561

```
560 Возвращает ::rintf(x)
```

<a id="sym-1790527"></a>

## Eigen::internal::arg_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 589 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::arg_default_impl::run(const Scalar & x)
```

AST · строки 589–598

```
591 Ветка препроцессора — #if defined(EIGEN_HIP_DEVICE_COMPILE)
593   Объявляет — using std::arg;
594   Ветка препроцессора — #else
595     Вызывает EIGEN_USING_STD(arg)
597 Возвращает static_cast<RealScalar>(arg(x))
```

<a id="sym-1790528"></a>

## Eigen::internal::arg_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 606 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::arg_default_impl::run(const Scalar & x)
```

AST · строки 606–609

```
608 Возвращает (x < Scalar(0)) ? RealScalar(EIGEN_PI) : RealScalar(0)
```

<a id="sym-1790529"></a>

## Eigen::internal::arg_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 617 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::arg_default_impl::run(const Scalar & x)
```

AST · строки 617–620

```
619 Возвращает (x < RealScalar(0)) ? RealScalar(EIGEN_PI) : RealScalar(0)
```

<a id="sym-1790530"></a>

## Eigen::internal::arg_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 628 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::arg_default_impl::run(const Scalar & x)
```

AST · строки 628–632

```
630 Вызывает EIGEN_USING_STD(arg)
631 Возвращает arg(x)
```

<a id="sym-1790531"></a>

## Eigen::internal::std_fallback::expm1

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 653 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::std_fallback::expm1(const Scalar & x)
```

AST с фрагментами · строки 653–670

```
654 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
655 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
657 Вызывает EIGEN_USING_STD(exp)
658 Объявляет — Scalar u = exp(x);
659 Если (numext::equal_strict(u, Scalar(1)))
660   Возвращает x
662 Объявляет — Scalar um1 = u - RealScalar(1);
663 Если (numext::equal_strict(um1, Scalar(-1)))
664   Возвращает RealScalar(-1)
667 Вызывает EIGEN_USING_STD(log)
668 Объявляет — Scalar logu = log(u);
669 Возвращает numext::equal_strict(u, logu) ? u : (u - RealScalar(1)) * x / logu
```

<a id="sym-1790532"></a>

## Eigen::internal::expm1_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 675 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::expm1_impl::run(const Scalar & x)
```

AST с фрагментами · строки 675–684

```
677 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
678 Ветка препроцессора — #if EIGEN_HAS_CXX11_MATH
679   Объявляет — using std::expm1;
680   Ветка препроцессора — #else
681     Объявляет — using std_fallback::expm1;
683 Возвращает expm1(x)
```

<a id="sym-1790533"></a>

## Eigen::internal::complex_log

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 698 · prototype

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::complex_log(const std::complex<T> & z)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790687)

Комментарий исходника

```
Complex log defined in MathFunctionsImpl.h.
```

<a id="sym-1790534"></a>

## Eigen::internal::log_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 702 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::log_impl::run(const Scalar & x)
```

AST · строки 702–706

```
704 Вызывает EIGEN_USING_STD(log)
705 Возвращает static_cast<Scalar>(log(x))
```

<a id="sym-1790535"></a>

## Eigen::internal::log_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 711 · function

```
EIGEN_DEVICE_FUNC std::complex<Scalar> Eigen::internal::log_impl::run(const std::complex<Scalar> & z)
```

Возвращает результат complex_log с аргументами z. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 711–714

```
713 Возвращает complex_log(z)
```

<a id="sym-1790536"></a>

## Eigen::internal::std_fallback::log1p

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 725 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::std_fallback::log1p(const Scalar & x)
```

AST с фрагментами · строки 725–734

```
726 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
727 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
728 Вызывает EIGEN_USING_STD(log)
729 Объявляет — Scalar x1p = RealScalar(1) + x;
730 Объявляет — Scalar log_1p = log_impl<Scalar>::run(x1p);
731 Объявляет — const bool is_small = numext::equal_strict(x1p, Scalar(1));
732 Объявляет — const bool is_inf = numext::equal_strict(x1p, log_1p);
733 Возвращает (is_small || is_inf) ? x : x * (log_1p / (x1p - RealScalar(1)))
```

<a id="sym-1790537"></a>

## Eigen::internal::log1p_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 739 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::internal::log1p_impl::run(const Scalar & x)
```

AST с фрагментами · строки 739–748

```
741 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
742 Ветка препроцессора — #if EIGEN_HAS_CXX11_MATH
743   Объявляет — using std::log1p;
744   Ветка препроцессора — #else
745     Объявляет — using std_fallback::log1p;
747 Возвращает log1p(x)
```

<a id="sym-1790538"></a>

## Eigen::internal::log1p_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 754 · function

```
EIGEN_DEVICE_FUNC std::complex<RealScalar> Eigen::internal::log1p_impl::run(const std::complex<RealScalar> & x)
```

Границы Ctags с фрагментами · строки 754–758

```
756 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(RealScalar)
757 Возвращает std_fallback::log1p(x)
```

<a id="sym-1790539"></a>

## Eigen::internal::pow_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 776 · function

```
EIGEN_DEVICE_FUNC result_type Eigen::internal::pow_impl::run(const ScalarX & x,const ScalarY & y)
```

AST · строки 776–780

```
778 Вызывает EIGEN_USING_STD(pow)
779 Возвращает pow(x, y)
```

<a id="sym-1790540"></a>

## Eigen::internal::pow_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 787 · function

```
EIGEN_DEVICE_FUNC ScalarX Eigen::internal::pow_impl::run(ScalarX x,ScalarY y)
```

AST · строки 787–800

```
789 Объявляет — ScalarX res(1);
790 Вызывает eigen_assert(!NumTraits<ScalarY>::IsSigned || y >= 0)
791 Если (y & 1)
791   Обновляет res операцией *= с x
792 Обновляет y операцией >>= с 1
793 Цикл с условием — while(y)
795   Обновляет x операцией *= с x
796   Если (y&1)
796     Обновляет res операцией *= с x
797   Обновляет y операцией >>= с 1
799 Возвращает res
```

<a id="sym-1790541"></a>

## Eigen::internal::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 821 · prototype

```
Eigen::internal::EIGEN_MATHFUNC_RETVAL(random,Scalar)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1791.md#sym-1790549) · [вариант 2](symbols-1791.md#sym-1790550)

<a id="sym-1790542"></a>

## Eigen::internal::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 822 · prototype

```
Eigen::internal::EIGEN_MATHFUNC_RETVAL(random,Scalar)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1791.md#sym-1790549) · [вариант 2](symbols-1791.md#sym-1790550)

<a id="sym-1790543"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 827 · function

```
Scalar Eigen::internal::random_default_impl::run(const Scalar & x,const Scalar & y)
```

AST · строки 827–830

```
829 Возвращает x + (y-x) * Scalar(std::rand()) / Scalar(RAND_MAX)
```

<a id="sym-1790544"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 831 · function

```
Scalar Eigen::internal::random_default_impl::run()
```

AST · строки 831–834

```
833 Возвращает run(Scalar(NumTraits<Scalar>::IsSigned ? -1 : 0), Scalar(1))
```

<a id="sym-1790545"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 887 · function

```
Scalar Eigen::internal::random_default_impl::run(const Scalar & x,const Scalar & y)
```

AST с фрагментами · строки 887–912

```
889 Если (y <= x)
890   Возвращает x
892 Операция — typedef typename make_unsigned<Scalar>::type ScalarU;
896 Операция — typedef typename conditional<(ScalarU(-1) > unsigned(-1)), ScalarU, unsigned>::type ScalarX;
900 Объявляет — ScalarX range = ScalarX(y) - ScalarX(x);
901 Объявляет — ScalarX offset = 0;
902 Объявляет — ScalarX divisor = 1;
903 Объявляет — ScalarX multiplier = 1;
904 Объявляет — const unsigned rand_max = RAND_MAX;
905 Если (range <= rand_max)
905   Записывает в divisor значение (rand_max + 1) / (range + 1)
906 Иначе
906   Записывает в multiplier значение 1 + range / (rand_max + 1)
908 Тело цикла — do
909   Записывает в offset значение (unsigned(std::rand()) * multiplier) / divisor
908 Условие продолжения — (offset > range)
911 Возвращает Scalar(ScalarX(x) + offset)
```

<a id="sym-1790546"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 914 · function

```
Scalar Eigen::internal::random_default_impl::run()
```

AST · строки 914–926

```
916 Ветка препроцессора — #ifdef EIGEN_MAKING_DOCS
917   Возвращает run(Scalar(NumTraits<Scalar>::IsSigned ? -10 : 0), Scalar(10))
918   Ветка препроцессора — #else
919     Операция — enum { rand_bits = meta_floor_log2<(unsigned int)(RAND_MAX)+1>::value, scalar_bits = sizeof(Scalar) * CHAR_BIT, shift = EIGEN_PLAIN_ENUM_MAX(0, int(rand_bits) - int(scalar_bits)), offset = NumTraits<Scalar>::IsSigned ? (1 << (EIGEN_PLAIN_ENUM_MIN(rand_bits,scalar_bits)-1)) : 0 }
924     Возвращает Scalar((std::rand() >> shift) - offset)
```

<a id="sym-1790547"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 932 · function

```
Scalar Eigen::internal::random_default_impl::run(const Scalar & x,const Scalar & y)
```

AST · строки 932–936

```
934 Возвращает Scalar(random(x.real(), y.real()), random(x.imag(), y.imag()))
```

<a id="sym-1790548"></a>

## Eigen::internal::random_default_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 937 · function

```
Scalar Eigen::internal::random_default_impl::run()
```

AST · строки 937–941

```
939 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
940 Возвращает Scalar(random<RealScalar>(), random<RealScalar>())
```

<a id="sym-1790549"></a>

## Eigen::internal::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 945 · function

```
Eigen::internal::EIGEN_MATHFUNC_RETVAL(random,Scalar)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATHFUNCTIONS_H
```

Границы Ctags с фрагментами · строки 945–948

```
947 Возвращает EIGEN_MATHFUNC_IMPL(random, Scalar)::run(x, y)
```

<a id="sym-1790550"></a>

## Eigen::internal::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 951 · function

```
Eigen::internal::EIGEN_MATHFUNC_RETVAL(random,Scalar)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef EIGEN_MATHFUNCTIONS_H
```

Границы Ctags с фрагментами · строки 951–954

```
953 Возвращает EIGEN_MATHFUNC_IMPL(random, Scalar)::run()
```

<a id="sym-1790551"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 968 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<internal::is_integral<T>::value,bool>::type Eigen::internal::isnan_impl(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 968–968

```
968 Возвращает false
```

<a id="sym-1790552"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 973 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<internal::is_integral<T>::value,bool>::type Eigen::internal::isinf_impl(const T &)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 973–973

```
973 Возвращает false
```

<a id="sym-1790553"></a>

## Eigen::internal::isfinite_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 978 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<internal::is_integral<T>::value,bool>::type Eigen::internal::isfinite_impl(const T &)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 978–978

```
978 Возвращает true
```

<a id="sym-1790554"></a>

## Eigen::internal::isfinite_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 983 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<(!internal::is_integral<T>::value)&& (!NumTraits<T>::IsComplex),bool>::type Eigen::internal::isfinite_impl(const T & x)
```

AST с фрагментами · строки 983–993

```
985 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
986   Возвращает (::isfinite)(x)
987   Ветка препроцессора — #elif EIGEN_USE_STD_FPCLASSIFY
988     Объявляет — using std::isfinite;
989     Возвращает isfinite EIGEN_NOT_A_MACRO (x)
990     Ветка препроцессора — #else
991       Возвращает x<=NumTraits<T>::highest() && x>=NumTraits<T>::lowest()
```

<a id="sym-1790555"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 998 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<(!internal::is_integral<T>::value)&& (!NumTraits<T>::IsComplex),bool>::type Eigen::internal::isinf_impl(const T & x)
```

AST с фрагментами · строки 998–1008

```
1000 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
1001   Возвращает (::isinf)(x)
1002   Ветка препроцессора — #elif EIGEN_USE_STD_FPCLASSIFY
1003     Объявляет — using std::isinf;
1004     Возвращает isinf EIGEN_NOT_A_MACRO (x)
1005     Ветка препроцессора — #else
1006       Возвращает x>NumTraits<T>::highest() || x<NumTraits<T>::lowest()
```

<a id="sym-1790556"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1013 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<(!internal::is_integral<T>::value)&& (!NumTraits<T>::IsComplex),bool>::type Eigen::internal::isnan_impl(const T & x)
```

AST с фрагментами · строки 1013–1023

```
1015 Ветка препроцессора — #if defined(EIGEN_GPU_COMPILE_PHASE)
1016   Возвращает (::isnan)(x)
1017   Ветка препроцессора — #elif EIGEN_USE_STD_FPCLASSIFY
1018     Объявляет — using std::isnan;
1019     Возвращает isnan EIGEN_NOT_A_MACRO (x)
1020     Ветка препроцессора — #else
1021       Возвращает x != x
```

<a id="sym-1790557"></a>

## Eigen::internal::isinf_msvc_helper

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1029 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isinf_msvc_helper(T x)
```

AST · строки 1029–1032

```
1031 Возвращает _fpclass(x)==_FPCLASS_NINF || _fpclass(x)==_FPCLASS_PINF
```

<a id="sym-1790558"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1035 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isnan_impl(const long double & x)
```

AST · строки 1035–1035

```
1035 Возвращает _isnan(x)!=0
```

<a id="sym-1790559"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1036 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isnan_impl(const double & x)
```

AST · строки 1036–1036

```
1036 Возвращает _isnan(x)!=0
```

<a id="sym-1790560"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1037 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isnan_impl(const float & x)
```

AST · строки 1037–1037

```
1037 Возвращает _isnan(x)!=0
```

<a id="sym-1790561"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1039 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isinf_impl(const long double & x)
```

Возвращает результат isinf_msvc_helper с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1039

```
1039 Возвращает isinf_msvc_helper(x)
```

<a id="sym-1790562"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1040 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isinf_impl(const double & x)
```

Возвращает результат isinf_msvc_helper с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1040–1040

```
1040 Возвращает isinf_msvc_helper(x)
```

<a id="sym-1790563"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1041 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isinf_impl(const float & x)
```

Возвращает результат isinf_msvc_helper с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1041–1041

```
1041 Возвращает isinf_msvc_helper(x)
```

<a id="sym-1790564"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1053 · function

```
EIGEN_TMP_NOOPT_ATTRIB bool Eigen::internal::isnan_impl(const long double & x)
```

Возвращает результат __builtin_isnan с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1053–1053

```
1053 Возвращает __builtin_isnan(x)
```

<a id="sym-1790565"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1054 · function

```
EIGEN_TMP_NOOPT_ATTRIB bool Eigen::internal::isnan_impl(const double & x)
```

Возвращает результат __builtin_isnan с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1054

```
1054 Возвращает __builtin_isnan(x)
```

<a id="sym-1790566"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1055 · function

```
EIGEN_TMP_NOOPT_ATTRIB bool Eigen::internal::isnan_impl(const float & x)
```

Возвращает результат __builtin_isnan с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1055–1055

```
1055 Возвращает __builtin_isnan(x)
```

<a id="sym-1790567"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1056 · function

```
EIGEN_TMP_NOOPT_ATTRIB bool Eigen::internal::isinf_impl(const double & x)
```

Возвращает результат __builtin_isinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1056–1056

```
1056 Возвращает __builtin_isinf(x)
```

<a id="sym-1790568"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1057 · function

```
EIGEN_TMP_NOOPT_ATTRIB bool Eigen::internal::isinf_impl(const float & x)
```

Возвращает результат __builtin_isinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1057–1057

```
1057 Возвращает __builtin_isinf(x)
```

<a id="sym-1790569"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1058 · function

```
EIGEN_TMP_NOOPT_ATTRIB bool Eigen::internal::isinf_impl(const long double & x)
```

Возвращает результат __builtin_isinf с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1058–1058

```
1058 Возвращает __builtin_isinf(x)
```

<a id="sym-1790570"></a>

## Eigen::internal::isfinite_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1067 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isfinite_impl(const std::complex<T> & x)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790660)

Комментарий исходника

```
The following overload are defined at the end of this file
```

<a id="sym-1790571"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1068 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isnan_impl(const std::complex<T> & x)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790661)

Комментарий исходника

```
The following overload are defined at the end of this file
```

<a id="sym-1790572"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1069 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isinf_impl(const std::complex<T> & x)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790662)

Комментарий исходника

```
The following overload are defined at the end of this file
```

<a id="sym-1790573"></a>

## Eigen::internal::generic_fast_tanh_float

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1071 · prototype

```
T Eigen::internal::generic_fast_tanh_float(const T & a_x)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790682)

<a id="sym-1790574"></a>

## Eigen::numext::mini

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1083 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::mini(const T & x,const T & y)
```

AST с фрагментами · строки 1083–1087

```
1085 Вызывает EIGEN_USING_STD(min)
1086 Возвращает min EIGEN_NOT_A_MACRO (x,y)
```

<a id="sym-1790575"></a>

## Eigen::numext::maxi

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1091 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::maxi(const T & x,const T & y)
```

AST с фрагментами · строки 1091–1095

```
1093 Вызывает EIGEN_USING_STD(max)
1094 Возвращает max EIGEN_NOT_A_MACRO (x,y)
```

<a id="sym-1790576"></a>

## Eigen::numext::SYCL_SPECIALIZE_INTEGER_TYPES_BINARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1220 · function

```
Eigen::numext::SYCL_SPECIALIZE_INTEGER_TYPES_BINARY(mini,min)
```

Границы Ctags с фрагментами · строки 1220–1233

```
1232 Возвращает EIGEN_MATHFUNC_IMPL(real, Scalar)::run(x)
```

<a id="sym-1790577"></a>

## Eigen::numext::real_ref

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1237 · function

```
EIGEN_DEVICE_FUNC typename internal::add_const_on_value_type<EIGEN_MATHFUNC_RETVAL (real_ref,Scalar)>::type Eigen::numext::real_ref(const Scalar & x)
```

AST · строки 1237–1240

```
1239 Возвращает internal::real_ref_impl<Scalar>::run(x)
```

<a id="sym-1790578"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1244 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(real_ref,Scalar)
```

Границы Ctags с фрагментами · строки 1244–1247

```
1246 Возвращает EIGEN_MATHFUNC_IMPL(real_ref, Scalar)::run(x)
```

<a id="sym-1790579"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1251 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(imag,Scalar)
```

Границы Ctags с фрагментами · строки 1251–1254

```
1253 Возвращает EIGEN_MATHFUNC_IMPL(imag, Scalar)::run(x)
```

<a id="sym-1790580"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1258 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(arg,Scalar)
```

Границы Ctags с фрагментами · строки 1258–1261

```
1260 Возвращает EIGEN_MATHFUNC_IMPL(arg, Scalar)::run(x)
```

<a id="sym-1790581"></a>

## Eigen::numext::imag_ref

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1265 · function

```
EIGEN_DEVICE_FUNC typename internal::add_const_on_value_type<EIGEN_MATHFUNC_RETVAL (imag_ref,Scalar)>::type Eigen::numext::imag_ref(const Scalar & x)
```

AST · строки 1265–1268

```
1267 Возвращает internal::imag_ref_impl<Scalar>::run(x)
```

<a id="sym-1790582"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1272 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(imag_ref,Scalar)
```

Границы Ctags с фрагментами · строки 1272–1275

```
1274 Возвращает EIGEN_MATHFUNC_IMPL(imag_ref, Scalar)::run(x)
```

<a id="sym-1790583"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1279 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(conj,Scalar)
```

Границы Ctags с фрагментами · строки 1279–1282

```
1281 Возвращает EIGEN_MATHFUNC_IMPL(conj, Scalar)::run(x)
```

<a id="sym-1790584"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1286 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(abs2,Scalar)
```

Границы Ctags с фрагментами · строки 1286–1289

```
1288 Возвращает EIGEN_MATHFUNC_IMPL(abs2, Scalar)::run(x)
```

<a id="sym-1790585"></a>

## Eigen::numext::abs2

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1292 · function

```
EIGEN_DEVICE_FUNC bool Eigen::numext::abs2(bool x)
```

AST · строки 1292–1292

```
1292 Возвращает x
```

<a id="sym-1790586"></a>

## Eigen::numext::absdiff

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1296 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::absdiff(const T & x,const T & y)
```

AST · строки 1296–1299

```
1298 Возвращает x > y ? x - y : y - x
```

<a id="sym-1790587"></a>

## Eigen::numext::absdiff

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1302 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::numext::absdiff(const float & x,const float & y)
```

Возвращает результат fabsf с аргументами x - y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1302–1305

```
1304 Возвращает fabsf(x - y)
```

<a id="sym-1790588"></a>

## Eigen::numext::absdiff

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1308 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::absdiff(const double & x,const double & y)
```

Возвращает результат fabs с аргументами x - y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1308–1311

```
1310 Возвращает fabs(x - y)
```

<a id="sym-1790589"></a>

## Eigen::numext::absdiff

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1317 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE long double Eigen::numext::absdiff(const long double & x,const long double & y)
```

Возвращает результат fabsl с аргументами x - y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1317–1319

```
1318 Возвращает fabsl(x - y)
```

<a id="sym-1790590"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1324 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(norm1,Scalar)
```

Границы Ctags с фрагментами · строки 1324–1327

```
1326 Возвращает EIGEN_MATHFUNC_IMPL(norm1, Scalar)::run(x)
```

<a id="sym-1790591"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1331 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(hypot,Scalar)
```

Границы Ctags с фрагментами · строки 1331–1334

```
1333 Возвращает EIGEN_MATHFUNC_IMPL(hypot, Scalar)::run(x, y)
```

<a id="sym-1790592"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_BINARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1337 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_BINARY(hypot,hypot)
```

Границы Ctags с фрагментами · строки 1337–1345

```
1344 Возвращает EIGEN_MATHFUNC_IMPL(log1p, Scalar)::run(x)
```

<a id="sym-1790593"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1348 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(log1p,log1p)
```

Границы Ctags · строки 1348–1353

```
1353 Возвращает ::log1pf(x)
```

<a id="sym-1790594"></a>

## Eigen::numext::log1p

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1356 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::log1p(const double & x)
```

AST · строки 1356–1356

```
1356 Возвращает ::log1p(x)
```

<a id="sym-1790595"></a>

## Eigen::numext::pow

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1361 · function

```
EIGEN_DEVICE_FUNC typename internal::pow_impl<ScalarX,ScalarY>::result_type Eigen::numext::pow(const ScalarX & x,const ScalarY & y)
```

AST · строки 1361–1364

```
1363 Возвращает internal::pow_impl<ScalarX,ScalarY>::run(x, y)
```

<a id="sym-1790596"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_BINARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1367 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_BINARY(pow,pow)
```

Возвращает результат internal::isnan_impl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1367–1370

```
1370 Возвращает internal::isnan_impl(x)
```

<a id="sym-1790597"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY_FUNC_RET_TYPE

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1375 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY_FUNC_RET_TYPE(isnan,isnan,bool)
```

Границы Ctags с фрагментами · строки 1375–1385

```
1384 Возвращает EIGEN_MATHFUNC_IMPL(rint, Scalar)::run(x)
```

<a id="sym-1790598"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1389 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(round,Scalar)
```

Границы Ctags с фрагментами · строки 1389–1392

```
1391 Возвращает EIGEN_MATHFUNC_IMPL(round, Scalar)::run(x)
```

<a id="sym-1790599"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1395 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(round,round)
```

Границы Ctags с фрагментами · строки 1395–1404

```
1402 Вызывает EIGEN_USING_STD(floor)
1403 Возвращает floor(x)
```

<a id="sym-1790600"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1407 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(floor,floor)
```

Границы Ctags · строки 1407–1412

```
1412 Возвращает ::floorf(x)
```

<a id="sym-1790601"></a>

## Eigen::numext::floor

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1415 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::floor(const double & x)
```

AST · строки 1415–1415

```
1415 Возвращает ::floor(x)
```

<a id="sym-1790602"></a>

## Eigen::numext::T

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1420 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::T(ceil)
```

AST · строки 1420–1424

```
1422 Вызывает EIGEN_USING_STD(ceil)
1423 Возвращает ceil(x)
```

<a id="sym-1790603"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1427 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(ceil,ceil)
```

Границы Ctags · строки 1427–1432

```
1432 Возвращает ::ceilf(x)
```

<a id="sym-1790604"></a>

## Eigen::numext::ceil

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1435 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::ceil(const double & x)
```

AST · строки 1435–1435

```
1435 Возвращает ::ceil(x)
```

<a id="sym-1790605"></a>

## Eigen::numext::log2

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1441 · function

```
int Eigen::numext::log2(int x)
```

AST · строки 1441–1452

```
1443 Вызывает eigen_assert(x>=0)
1444 Объявляет — unsigned int v(x);
1445 Объявляет — static const int table[32] = { 0, 9, 1, 10, 13, 21, 2, 29, 11, 14, 16, 18, 22, 25, 3, 30, 8, 12, 20, 28, 15, 17, 24, 7, 19, 27, 23, 6, 26, 5, 4, 31 };
1446 Обновляет v операцией |= с v >> 1
1447 Обновляет v операцией |= с v >> 2
1448 Обновляет v операцией |= с v >> 4
1449 Обновляет v операцией |= с v >> 8
1450 Обновляет v операцией |= с v >> 16
1451 Возвращает table[(v * 0x07C4ACDDU) >> 27]
```

<a id="sym-1790606"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1465 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE Eigen::numext::EIGEN_MATHFUNC_RETVAL(sqrt,Scalar)
```

Границы Ctags с фрагментами · строки 1465–1468

```
1467 Возвращает EIGEN_MATHFUNC_IMPL(sqrt, Scalar)::run(x)
```

<a id="sym-1790607"></a>

## Eigen::numext::sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1473 · function

```
EIGEN_DEFINE_FUNCTION_ALLOWING_MULTIPLE_DEFINITIONS EIGEN_DEVICE_FUNC bool Eigen::numext::sqrt(const bool & x)
```

AST · строки 1473–1473

```
1473 Возвращает x
```

<a id="sym-1790608"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1476 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(sqrt,sqrt)
```

Границы Ctags · строки 1476–1485

```
1484 Возвращает internal::rsqrt_impl<T>::run(x)
```

<a id="sym-1790609"></a>

## Eigen::numext::log

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1489 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::log(const T & x)
```

AST · строки 1489–1491

```
1490 Возвращает internal::log_impl<T>::run(x)
```

<a id="sym-1790610"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1494 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(log,log)
```

Границы Ctags · строки 1494–1500

```
1500 Возвращает ::logf(x)
```

<a id="sym-1790611"></a>

## Eigen::numext::log

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1503 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::log(const double & x)
```

AST · строки 1503–1503

```
1503 Возвращает ::log(x)
```

<a id="sym-1790612"></a>

## Eigen::numext::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1509 · function

```
Eigen::numext::abs(const T & x)
```

AST · строки 1509–1512

```
1510 Вызывает EIGEN_USING_STD(abs)
1511 Возвращает abs(x)
```

<a id="sym-1790613"></a>

## Eigen::numext::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1517 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE typename internal::enable_if<!(NumTraits<T>::IsSigned||NumTraits<T>::IsComplex),typename NumTraits<T>::Real>::type Eigen::numext::abs(const T & x)
```

AST · строки 1517–1519

```
1518 Возвращает x
```

<a id="sym-1790614"></a>

## Eigen::numext::SYCL_SPECIALIZE_INTEGER_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1522 · function

```
Eigen::numext::SYCL_SPECIALIZE_INTEGER_TYPES_UNARY(abs,abs)
```

Границы Ctags · строки 1522–1528

```
1528 Возвращает ::fabsf(x)
```

<a id="sym-1790615"></a>

## Eigen::numext::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1531 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::abs(const double & x)
```

AST · строки 1531–1531

```
1531 Возвращает ::fabs(x)
```

<a id="sym-1790616"></a>

## Eigen::numext::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1534 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::numext::abs(const std::complex<float> & x)
```

AST · строки 1534–1536

```
1535 Возвращает ::hypotf(x.real(), x.imag())
```

<a id="sym-1790617"></a>

## Eigen::numext::abs

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1539 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::abs(const std::complex<double> & x)
```

AST · строки 1539–1541

```
1540 Возвращает ::hypot(x.real(), x.imag())
```

<a id="sym-1790618"></a>

## Eigen::numext::exp

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1546 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::exp(const T & x)
```

AST · строки 1546–1549

```
1547 Вызывает EIGEN_USING_STD(exp)
1548 Возвращает exp(x)
```

<a id="sym-1790619"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1552 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(exp,exp)
```

Границы Ctags · строки 1552–1557

```
1557 Возвращает ::expf(x)
```

<a id="sym-1790620"></a>

## Eigen::numext::exp

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1560 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::exp(const double & x)
```

AST · строки 1560–1560

```
1560 Возвращает ::exp(x)
```

<a id="sym-1790621"></a>

## Eigen::numext::exp

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1563 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE std::complex<float> Eigen::numext::exp(const std::complex<float> & x)
```

AST · строки 1563–1568

```
1564 Объявляет — float com = ::expf(x.real());
1565 Объявляет — float res_real = com * ::cosf(x.imag());
1566 Объявляет — float res_imag = com * ::sinf(x.imag());
1567 Возвращает std::complex<float>(res_real, res_imag)
```

<a id="sym-1790622"></a>

## Eigen::numext::exp

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1571 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE std::complex<double> Eigen::numext::exp(const std::complex<double> & x)
```

AST · строки 1571–1576

```
1572 Объявляет — double com = ::exp(x.real());
1573 Объявляет — double res_real = com * ::cos(x.imag());
1574 Объявляет — double res_imag = com * ::sin(x.imag());
1575 Возвращает std::complex<double>(res_real, res_imag)
```

<a id="sym-1790623"></a>

## Eigen::numext::EIGEN_MATHFUNC_RETVAL

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1581 · function

```
EIGEN_DEVICE_FUNC Eigen::numext::EIGEN_MATHFUNC_RETVAL(expm1,Scalar)
```

Границы Ctags с фрагментами · строки 1581–1584

```
1583 Возвращает EIGEN_MATHFUNC_IMPL(expm1, Scalar)::run(x)
```

<a id="sym-1790624"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1587 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(expm1,expm1)
```

Границы Ctags · строки 1587–1592

```
1592 Возвращает ::expm1f(x)
```

<a id="sym-1790625"></a>

## Eigen::numext::expm1

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1595 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::expm1(const double & x)
```

AST · строки 1595–1595

```
1595 Возвращает ::expm1(x)
```

<a id="sym-1790626"></a>

## Eigen::numext::cos

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1600 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::cos(const T & x)
```

AST · строки 1600–1603

```
1601 Вызывает EIGEN_USING_STD(cos)
1602 Возвращает cos(x)
```

<a id="sym-1790627"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1606 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(cos,cos)
```

Границы Ctags · строки 1606–1611

```
1611 Возвращает ::cosf(x)
```

<a id="sym-1790628"></a>

## Eigen::numext::cos

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1614 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::cos(const double & x)
```

AST · строки 1614–1614

```
1614 Возвращает ::cos(x)
```

<a id="sym-1790629"></a>

## Eigen::numext::sin

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1619 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::sin(const T & x)
```

AST · строки 1619–1622

```
1620 Вызывает EIGEN_USING_STD(sin)
1621 Возвращает sin(x)
```

<a id="sym-1790630"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1625 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(sin,sin)
```

Границы Ctags · строки 1625–1630

```
1630 Возвращает ::sinf(x)
```

<a id="sym-1790631"></a>

## Eigen::numext::sin

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1633 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::sin(const double & x)
```

AST · строки 1633–1633

```
1633 Возвращает ::sin(x)
```

<a id="sym-1790632"></a>

## Eigen::numext::tan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1638 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::tan(const T & x)
```

AST · строки 1638–1641

```
1639 Вызывает EIGEN_USING_STD(tan)
1640 Возвращает tan(x)
```

<a id="sym-1790633"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1644 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(tan,tan)
```

Границы Ctags · строки 1644–1649

```
1649 Возвращает ::tanf(x)
```

<a id="sym-1790634"></a>

## Eigen::numext::tan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1652 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::tan(const double & x)
```

AST · строки 1652–1652

```
1652 Возвращает ::tan(x)
```

<a id="sym-1790635"></a>

## Eigen::numext::acos

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1657 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::acos(const T & x)
```

AST · строки 1657–1660

```
1658 Вызывает EIGEN_USING_STD(acos)
1659 Возвращает acos(x)
```

<a id="sym-1790636"></a>

## Eigen::numext::acosh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1665 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::acosh(const T & x)
```

AST · строки 1665–1668

```
1666 Вызывает EIGEN_USING_STD(acosh)
1667 Возвращает static_cast<T>(acosh(x))
```

<a id="sym-1790637"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1672 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(acos,acos)
```

Границы Ctags · строки 1672–1678

```
1678 Возвращает ::acosf(x)
```

<a id="sym-1790638"></a>

## Eigen::numext::acos

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1681 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::acos(const double & x)
```

AST · строки 1681–1681

```
1681 Возвращает ::acos(x)
```

<a id="sym-1790639"></a>

## Eigen::numext::asin

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1686 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::asin(const T & x)
```

AST · строки 1686–1689

```
1687 Вызывает EIGEN_USING_STD(asin)
1688 Возвращает asin(x)
```

<a id="sym-1790640"></a>

## Eigen::numext::asinh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1694 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::asinh(const T & x)
```

AST · строки 1694–1697

```
1695 Вызывает EIGEN_USING_STD(asinh)
1696 Возвращает static_cast<T>(asinh(x))
```

<a id="sym-1790641"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1701 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(asin,asin)
```

Границы Ctags · строки 1701–1707

```
1707 Возвращает ::asinf(x)
```

<a id="sym-1790642"></a>

## Eigen::numext::asin

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1710 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::asin(const double & x)
```

AST · строки 1710–1710

```
1710 Возвращает ::asin(x)
```

<a id="sym-1790643"></a>

## Eigen::numext::atan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1715 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::atan(const T & x)
```

AST · строки 1715–1718

```
1716 Вызывает EIGEN_USING_STD(atan)
1717 Возвращает static_cast<T>(atan(x))
```

<a id="sym-1790644"></a>

## Eigen::numext::atanh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1723 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::atanh(const T & x)
```

AST · строки 1723–1726

```
1724 Вызывает EIGEN_USING_STD(atanh)
1725 Возвращает static_cast<T>(atanh(x))
```

<a id="sym-1790645"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1730 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(atan,atan)
```

Границы Ctags · строки 1730–1736

```
1736 Возвращает ::atanf(x)
```

<a id="sym-1790646"></a>

## Eigen::numext::atan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1739 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::atan(const double & x)
```

AST · строки 1739–1739

```
1739 Возвращает ::atan(x)
```

<a id="sym-1790647"></a>

## Eigen::numext::cosh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1745 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::cosh(const T & x)
```

AST · строки 1745–1748

```
1746 Вызывает EIGEN_USING_STD(cosh)
1747 Возвращает static_cast<T>(cosh(x))
```

<a id="sym-1790648"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1751 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(cosh,cosh)
```

Границы Ctags · строки 1751–1756

```
1756 Возвращает ::coshf(x)
```

<a id="sym-1790649"></a>

## Eigen::numext::cosh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1759 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::cosh(const double & x)
```

AST · строки 1759–1759

```
1759 Возвращает ::cosh(x)
```

<a id="sym-1790650"></a>

## Eigen::numext::sinh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1764 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::sinh(const T & x)
```

AST · строки 1764–1767

```
1765 Вызывает EIGEN_USING_STD(sinh)
1766 Возвращает static_cast<T>(sinh(x))
```

<a id="sym-1790651"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1770 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(sinh,sinh)
```

Границы Ctags · строки 1770–1775

```
1775 Возвращает ::sinhf(x)
```

<a id="sym-1790652"></a>

## Eigen::numext::sinh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1778 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::sinh(const double & x)
```

AST · строки 1778–1778

```
1778 Возвращает ::sinh(x)
```

<a id="sym-1790653"></a>

## Eigen::numext::tanh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1783 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::tanh(const T & x)
```

AST · строки 1783–1786

```
1784 Вызывает EIGEN_USING_STD(tanh)
1785 Возвращает tanh(x)
```

<a id="sym-1790654"></a>

## Eigen::numext::tanh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1790 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE float Eigen::numext::tanh(float x)
```

Возвращает результат internal::generic_fast_tanh_float с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1790–1790

```
1790 Возвращает internal::generic_fast_tanh_float(x)
```

<a id="sym-1790655"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1794 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_UNARY(tanh,tanh)
```

Границы Ctags · строки 1794–1799

```
1799 Возвращает ::tanhf(x)
```

<a id="sym-1790656"></a>

## Eigen::numext::tanh

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1802 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::tanh(const double & x)
```

AST · строки 1802–1802

```
1802 Возвращает ::tanh(x)
```

<a id="sym-1790657"></a>

## Eigen::numext::fmod

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1807 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::numext::fmod(const T & a,const T & b)
```

AST · строки 1807–1810

```
1808 Вызывает EIGEN_USING_STD(fmod)
1809 Возвращает fmod(a, b)
```

<a id="sym-1790658"></a>

## Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_BINARY

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1813 · function

```
Eigen::numext::SYCL_SPECIALIZE_FLOATING_TYPES_BINARY(fmod,fmod)
```

Границы Ctags · строки 1813–1821

```
1820 Возвращает ::fmodf(a, b)
```

<a id="sym-1790659"></a>

## Eigen::numext::fmod

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1825 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE double Eigen::numext::fmod(const double & a,const double & b)
```

AST · строки 1825–1827

```
1826 Возвращает ::fmod(a, b)
```

<a id="sym-1790660"></a>

## Eigen::internal::isfinite_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1852 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isfinite_impl(const std::complex<T> & x)
```

AST · строки 1852–1855

```
1854 Возвращает (numext::isfinite)(numext::real(x)) && (numext::isfinite)(numext::imag(x))
```

<a id="sym-1790661"></a>

## Eigen::internal::isnan_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1858 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isnan_impl(const std::complex<T> & x)
```

AST · строки 1858–1861

```
1860 Возвращает (numext::isnan)(numext::real(x)) || (numext::isnan)(numext::imag(x))
```

<a id="sym-1790662"></a>

## Eigen::internal::isinf_impl

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1864 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isinf_impl(const std::complex<T> & x)
```

AST · строки 1864–1867

```
1866 Возвращает ((numext::isinf)(numext::real(x)) || (numext::isinf)(numext::imag(x))) && (!(numext::isnan)(x))
```

<a id="sym-1790663"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1883 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isMuchSmallerThan(const Scalar & x,const OtherScalar & y,const RealScalar & prec)
```

AST · строки 1883–1886

```
1885 Возвращает numext::abs(x) <= numext::abs(y) * prec
```

<a id="sym-1790664"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1888 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isApprox(const Scalar & x,const Scalar & y,const RealScalar & prec)
```

AST · строки 1888–1891

```
1890 Возвращает numext::abs(x - y) <= numext::mini(numext::abs(x), numext::abs(y)) * prec
```

<a id="sym-1790665"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isApproxOrLessThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1893 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isApproxOrLessThan(const Scalar & x,const Scalar & y,const RealScalar & prec)
```

AST · строки 1893–1896

```
1895 Возвращает x <= y || isApprox(x, y, prec)
```

<a id="sym-1790666"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1904 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isMuchSmallerThan(const Scalar & x,const Scalar &,const RealScalar &)
```

AST · строки 1904–1907

```
1906 Возвращает x == Scalar(0)
```

<a id="sym-1790667"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1909 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isApprox(const Scalar & x,const Scalar & y,const RealScalar &)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 1909–1912

```
1911 Возвращает x == y
```

<a id="sym-1790668"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isApproxOrLessThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1914 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isApproxOrLessThan(const Scalar & x,const Scalar & y,const RealScalar &)
```

Результат определяет оператор <= для левого операнда x и правого операнда y.

AST · строки 1914–1917

```
1916 Возвращает x <= y
```

<a id="sym-1790669"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1925 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isMuchSmallerThan(const Scalar & x,const OtherScalar & y,const RealScalar & prec)
```

AST · строки 1925–1928

```
1927 Возвращает numext::abs2(x) <= numext::abs2(y) * prec * prec
```

<a id="sym-1790670"></a>

## Eigen::internal::scalar_fuzzy_default_impl::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1930 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_default_impl::isApprox(const Scalar & x,const Scalar & y,const RealScalar & prec)
```

AST · строки 1930–1933

```
1932 Возвращает numext::abs2(x - y) <= numext::mini(numext::abs2(x), numext::abs2(y)) * prec * prec
```

<a id="sym-1790671"></a>

## Eigen::internal::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1940 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isMuchSmallerThan(const Scalar & x,const OtherScalar & y,const typename NumTraits<Scalar>::Real & precision=NumTraits<Scalar>::dummy_precision ())
```

AST · строки 1940–1944

```
1943 Возвращает scalar_fuzzy_impl<Scalar>::template isMuchSmallerThan<OtherScalar>(x, y, precision)
```

<a id="sym-1790672"></a>

## Eigen::internal::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1947 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isApprox(const Scalar & x,const Scalar & y,const typename NumTraits<Scalar>::Real & precision=NumTraits<Scalar>::dummy_precision ())
```

AST · строки 1947–1951

```
1950 Возвращает scalar_fuzzy_impl<Scalar>::isApprox(x, y, precision)
```

<a id="sym-1790673"></a>

## Eigen::internal::isApproxOrLessThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1954 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::isApproxOrLessThan(const Scalar & x,const Scalar & y,const typename NumTraits<Scalar>::Real & precision=NumTraits<Scalar>::dummy_precision ())
```

AST · строки 1954–1958

```
1957 Возвращает scalar_fuzzy_impl<Scalar>::isApproxOrLessThan(x, y, precision)
```

<a id="sym-1790674"></a>

## Eigen::internal::random_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1966 · function

```
bool Eigen::internal::random_impl::run()
```

AST · строки 1966–1969

```
1968 Возвращает random<int>(0,1)==0 ? false : true
```

<a id="sym-1790675"></a>

## Eigen::internal::random_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1971 · function

```
bool Eigen::internal::random_impl::run(const bool & a,const bool & b)
```

AST · строки 1971–1974

```
1973 Возвращает random<int>(a, b)==0 ? false : true
```

<a id="sym-1790676"></a>

## Eigen::internal::scalar_fuzzy_impl::isMuchSmallerThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1982 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_impl::isMuchSmallerThan(const bool & x,const bool &,const bool &)
```

Возвращает результат применения оператора ! к x.

AST · строки 1982–1985

```
1984 Возвращает !x
```

<a id="sym-1790677"></a>

## Eigen::internal::scalar_fuzzy_impl::isApprox

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1988 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_impl::isApprox(bool x,bool y,bool)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 1988–1991

```
1990 Возвращает x == y
```

<a id="sym-1790678"></a>

## Eigen::internal::scalar_fuzzy_impl::isApproxOrLessThan

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 1994 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::scalar_fuzzy_impl::isApproxOrLessThan(const bool & x,const bool & y,const bool &)
```

AST · строки 1994–1997

```
1996 Возвращает (!x) || y
```

<a id="sym-1790679"></a>

## Eigen::internal::expm1_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 2009 · function

```
EIGEN_DEVICE_FUNC std::complex<RealScalar> Eigen::internal::expm1_impl::run(const std::complex<RealScalar> & x)
```

Границы Ctags с фрагментами · строки 2009–2030

```
2011 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(RealScalar)
2012 Объявляет — RealScalar xr = x.real();
2013 Объявляет — RealScalar xi = x.imag();
2023 Объявляет — RealScalar erm1 = numext::expm1<RealScalar>(xr);
2024 Объявляет — RealScalar er = erm1 + RealScalar(1.);
2025 Объявляет — RealScalar sin2 = numext::sin(xi / RealScalar(2.));
2026 Записывает в sin2 значение sin2 * sin2
2027 Объявляет — RealScalar s = numext::sin(xi);
2028 Объявляет — RealScalar real_part = erm1 - RealScalar(2.) * er * sin2;
2029 Возвращает std::complex<RealScalar>(real_part, er * s)
```

<a id="sym-1790680"></a>

## Eigen::internal::rsqrt_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 2036 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE T Eigen::internal::rsqrt_impl::run(const T & x)
```

AST · строки 2036–2038

```
2037 Возвращает T(1)/numext::sqrt(x)
```

<a id="sym-1790681"></a>

## Eigen::internal::conj_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctions.h, строка 2046 · function

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::conj_impl::run(const std::complex<T> & x)
```

AST · строки 2046–2049

```
2048 Возвращает std::complex<T>(numext::real(x), -numext::imag(x))
```

<a id="sym-1790682"></a>

## Eigen::internal::generic_fast_tanh_float

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctionsImpl.h, строка 29 · function

```
T Eigen::internal::generic_fast_tanh_float(const T & a_x)
```

AST · строки 29–76

```
32 Ветка препроцессора — #ifdef EIGEN_VECTORIZE_FMA
33   Объявляет — const T plus_clamp = pset1<T>(7.99881172180175781f);
34   Объявляет — const T minus_clamp = pset1<T>(-7.99881172180175781f);
35   Ветка препроцессора — #else
36     Объявляет — const T plus_clamp = pset1<T>(7.90531110763549805f);
37     Объявляет — const T minus_clamp = pset1<T>(-7.90531110763549805f);
39 Объявляет — const T tiny = pset1<T>(0.0004f);
40 Объявляет — const T x = pmax(pmin(a_x, plus_clamp), minus_clamp);
41 Объявляет — const T tiny_mask = pcmp_lt(pabs(a_x), tiny);
43 Объявляет — const T alpha_1 = pset1<T>(4.89352455891786e-03f);
44 Объявляет — const T alpha_3 = pset1<T>(6.37261928875436e-04f);
45 Объявляет — const T alpha_5 = pset1<T>(1.48572235717979e-05f);
46 Объявляет — const T alpha_7 = pset1<T>(5.12229709037114e-08f);
47 Объявляет — const T alpha_9 = pset1<T>(-8.60467152213735e-11f);
48 Объявляет — const T alpha_11 = pset1<T>(2.00018790482477e-13f);
49 Объявляет — const T alpha_13 = pset1<T>(-2.76076847742355e-16f);
52 Объявляет — const T beta_0 = pset1<T>(4.89352518554385e-03f);
53 Объявляет — const T beta_2 = pset1<T>(2.26843463243900e-03f);
54 Объявляет — const T beta_4 = pset1<T>(1.18534705686654e-04f);
55 Объявляет — const T beta_6 = pset1<T>(1.19825839466702e-06f);
58 Объявляет — const T x2 = pmul(x, x);
61 Объявляет — T p = pmadd(x2, alpha_13, alpha_11);
62 Записывает в p значение pmadd(x2, p, alpha_9)
63 Записывает в p значение pmadd(x2, p, alpha_7)
64 Записывает в p значение pmadd(x2, p, alpha_5)
65 Записывает в p значение pmadd(x2, p, alpha_3)
66 Записывает в p значение pmadd(x2, p, alpha_1)
67 Записывает в p значение pmul(x, p)
70 Объявляет — T q = pmadd(x2, beta_6, beta_4);
71 Записывает в q значение pmadd(x2, q, beta_2)
72 Записывает в q значение pmadd(x2, q, beta_0)
75 Возвращает pselect(tiny_mask, x, pdiv(p, q))
```

<a id="sym-1790683"></a>

## Eigen::internal::positive_real_hypot

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctionsImpl.h, строка 80 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE RealScalar Eigen::internal::positive_real_hypot(const RealScalar & x,const RealScalar & y)
```

AST · строки 80–94

```
83 Если ((numext::isinf)(x) || (numext::isinf)(y))
84   Возвращает NumTraits<RealScalar>::infinity()
85 Если ((numext::isnan)(x) || (numext::isnan)(y))
86   Возвращает NumTraits<RealScalar>::quiet_NaN()
88 Вызывает EIGEN_USING_STD(sqrt)
89 Объявляет — RealScalar p, qp;
90 Записывает в p значение numext::maxi(x,y)
91 Если (p==RealScalar(0))
91   Возвращает RealScalar(0)
92 Записывает в qp значение numext::mini(y,x) / p
93 Возвращает p * sqrt(RealScalar(1) + qp*qp)
```

<a id="sym-1790684"></a>

## Eigen::internal::hypot_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctionsImpl.h, строка 101 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::internal::hypot_impl::run(const Scalar & x,const Scalar & y)
```

AST · строки 101–105

```
103 Вызывает EIGEN_USING_STD(abs)
104 Возвращает positive_real_hypot<RealScalar>(abs(x), abs(y))
```

<a id="sym-1790685"></a>

## Eigen::internal::complex_sqrt

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctionsImpl.h, строка 111 · function

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::complex_sqrt(const std::complex<T> & z)
```

Границы Ctags · строки 111–144

```
134 Объявляет — const T x = numext::real(z);
135 Объявляет — const T y = numext::imag(z);
136 Объявляет — const T zero = T(0);
137 Объявляет — const T w = numext::sqrt(T(0.5) * (numext::abs(x) + numext::hypot(x, y)));
139 Возвращает (numext::isinf)(y) ? std::complex<T>(NumTraits<T>::infinity(), y) : x == zero ? std::complex<T>(w, y < zero ? -w : w) : x > zero ? std::complex<T>(w, y / (2 * w)) : std::complex<T>(numext::abs(y) / (2 * w), y < zero ? -w : w )
```

<a id="sym-1790686"></a>

## Eigen::internal::complex_rsqrt

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctionsImpl.h, строка 148 · function

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::complex_rsqrt(const std::complex<T> & z)
```

Границы Ctags · строки 148–185

```
171 Объявляет — const T x = numext::real(z);
172 Объявляет — const T y = numext::imag(z);
173 Объявляет — const T zero = T(0);
175 Объявляет — const T abs_z = numext::hypot(x, y);
176 Объявляет — const T w = numext::sqrt(T(0.5) * (numext::abs(x) + abs_z));
177 Объявляет — const T woz = w / abs_z;
179 Возвращает abs_z == zero ? std::complex<T>(NumTraits<T>::infinity(), NumTraits<T>::quiet_NaN()) : ((numext::isinf)(x) || (numext::isinf)(y)) ? std::complex<T>(zero, zero) : x == zero ? std::complex<T>(woz, y < zero ? woz : -woz) : x > zero ? std::complex<T>(woz, -y / (2 * w * abs_z)) : std::complex<T>(numext::abs(y) / (2 * w * abs_z), y < zero ? woz : -woz )
```

<a id="sym-1790687"></a>

## Eigen::internal::complex_log

Source/ThirdParty/Eigen/Eigen/src/Core/MathFunctionsImpl.h, строка 188 · function

```
EIGEN_DEVICE_FUNC std::complex<T> Eigen::internal::complex_log(const std::complex<T> & z)
```

Границы Ctags · строки 188–194

```
190 Объявляет — T a = numext::abs(z);
191 Вызывает EIGEN_USING_STD(atan2)
192 Объявляет — T b = atan2(z.imag(), z.real());
193 Возвращает std::complex<T>(numext::log(a), b)
```

<a id="sym-1790688"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 206 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Matrix & Eigen::Matrix::operator =(const Matrix & other)
```

Возвращает результат Base::_set с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 206–209

```
208 Возвращает Base::_set(other)
```

<a id="sym-1790689"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 223 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Matrix & Eigen::Matrix::operator =(const DenseBase<OtherDerived> & other)
```

Возвращает результат Base::_set с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 223–226

```
225 Возвращает Base::_set(other)
```

<a id="sym-1790690"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 236 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Matrix & Eigen::Matrix::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 236–239

```
238 Возвращает Base::operator=(other)
```

<a id="sym-1790691"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 243 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Matrix & Eigen::Matrix::operator =(const ReturnByValue<OtherDerived> & func)
```

Границы Ctags · строки 243–246

```
245 Возвращает Base::operator=(func)
```

<a id="sym-1790692"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 259 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix()
```

AST с фрагментами · строки 259–263

```
259 Инициализирует — : Base()
261 Вызывает Base::_check_template_params()
262 Операция — EIGEN_INITIALIZE_COEFFS_IF_THAT_OPTION_IS_ENABLED
```

<a id="sym-1790693"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 267 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(internal::constructor_without_unaligned_array_assert)
```

AST с фрагментами · строки 267–269

```
268 Инициализирует — : Base(internal::constructor_without_unaligned_array_assert())
269 Вызывает Base::_check_template_params()
269 Операция — EIGEN_INITIALIZE_COEFFS_IF_THAT_OPTION_IS_ENABLED
```

<a id="sym-1790694"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 273 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(Matrix && other)
```

Передаёт управление Base::_check_template_params без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 273–277

```
276 Вызывает Base::_check_template_params()
```

<a id="sym-1790695"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 279 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Matrix & Eigen::Matrix::operator =(Matrix && other)
```

Границы Ctags · строки 279–283

```
281 Вызывает Base::operator=(std::move(other))
282 Возвращает *this
```

<a id="sym-1790696"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 296 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const Scalar & a0,const Scalar & a1,const Scalar & a2,const Scalar & a3,const ArgTypes &...args)
```

AST · строки 296–297

```
297 Инициализирует — : Base(a0, a1, a2, a3, args...)
297 Пустое тело функции.
```

<a id="sym-1790697"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 321 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const std::initializer_list<std::initializer_list<Scalar>> & list)
```

AST · строки 321–321

```
321 Инициализирует — : Base(list)
321 Пустое тело функции.
```

<a id="sym-1790698"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 329 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const T & x)
```

AST · строки 329–333

```
331 Вызывает Base::_check_template_params()
332 Вызывает Base::template _init1<T>(x)
```

<a id="sym-1790699"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 337 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const T0 & x,const T1 & y)
```

AST · строки 337–341

```
339 Вызывает Base::_check_template_params()
340 Вызывает Base::template _init2<T0,T1>(x, y)
```

<a id="sym-1790700"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 347 · prototype

```
EIGEN_DEVICE_FUNC Eigen::Matrix::Matrix(const Scalar * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790701"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 361 · prototype

```
EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(Index dim)
```

Комментарий исходника

```
\brief Constructs a vector or row-vector with given dimension. \only_for_vectors

This is useful for dynamic-size vectors. For fixed-size vectors,
it is redundant to pass these parameters, so one should use the default constructor
Matrix() instead.

\warning This constructor is disabled for fixed-size \c 1x1 matrices. For instance,
calling Matrix<double,1,1>(1) will call the initialization constructor: Matrix(const Scalar&).
For fixed-size \c 1x1 matrices it is therefore recommended to use the default
constructor Matrix() instead, especially when using one of the non standard
\c EIGEN_INITIALIZE_MATRICES_BY_{ZERO,\c NAN} macros (see \ref TopicPreprocessorDirectives).
```

<a id="sym-1790702"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 364 · prototype

```
Eigen::Matrix::Matrix(const Scalar & x)
```

Комментарий исходника

```
\brief Constructs an initialized 1x1 matrix with the given coefficient
\sa Matrix(const Scalar&, const Scalar&, const Scalar&,  const Scalar&, const ArgTypes&...)
```

<a id="sym-1790703"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 378 · prototype

```
EIGEN_DEVICE_FUNC Eigen::Matrix::Matrix(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790704"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 382 · prototype

```
Eigen::Matrix::Matrix(const Scalar & x,const Scalar & y)
```

Комментарий исходника

```
\brief Constructs an initialized 2D vector with given coefficients
\sa Matrix(const Scalar&, const Scalar&, const Scalar&,  const Scalar&, const ArgTypes&...)
```

<a id="sym-1790705"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 389 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const Scalar & x,const Scalar & y,const Scalar & z)
```

AST с фрагментами · строки 389–396

```
391 Вызывает Base::_check_template_params()
392 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(Matrix, 3) m_storage.data()[0] значение x
394 Записывает в m_storage.data()[1] значение y
395 Записывает в m_storage.data()[2] значение z
```

<a id="sym-1790706"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 401 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const Scalar & x,const Scalar & y,const Scalar & z,const Scalar & w)
```

AST с фрагментами · строки 401–409

```
403 Вызывает Base::_check_template_params()
404 Записывает в EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(Matrix, 4) m_storage.data()[0] значение x
406 Записывает в m_storage.data()[1] значение y
407 Записывает в m_storage.data()[2] значение z
408 Записывает в m_storage.data()[3] значение w
```

<a id="sym-1790707"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 414 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const Matrix & other)
```

Границы Ctags · строки 414–415

```
415 Пустое тело функции.
```

<a id="sym-1790708"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 422 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Matrix::Matrix(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 422–424

```
424 Пустое тело функции.
```

<a id="sym-1790709"></a>

## Eigen::Matrix::innerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 427 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Matrix::innerStride() const
```

AST · строки 427–427

```
427 Возвращает 1
```

<a id="sym-1790710"></a>

## Eigen::Matrix::outerStride

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 429 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Matrix::outerStride() const
```

Возвращает результат this->innerSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 429–429

```
429 Возвращает this->innerSize()
```

<a id="sym-1790711"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 435 · prototype

```
EIGEN_DEVICE_FUNC Eigen::Matrix::Matrix(const RotationBase<OtherDerived,ColsAtCompileTime> & r)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796624)

<a id="sym-1790712"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/Matrix.h, строка 438 · prototype

```
EIGEN_DEVICE_FUNC Matrix & Eigen::Matrix::operator =(const RotationBase<OtherDerived,ColsAtCompileTime> & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790713"></a>

## Eigen::MatrixBase::diagonalSize

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 102 · function

```
EIGEN_DEVICE_FUNC Index Eigen::MatrixBase::diagonalSize() const
```

AST · строки 102–102

```
102 Возвращает (numext::mini)(rows(),cols())
```

<a id="sym-1790714"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 139 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator =(const MatrixBase & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789448)

<a id="sym-1790715"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 146 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator =(const DenseBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789449)

<a id="sym-1790716"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 150 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::MatrixBase::operator =(const EigenBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790717"></a>

## Eigen::MatrixBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 154 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::MatrixBase::operator =(const ReturnByValue<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790718"></a>

## Eigen::MatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 158 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator +=(const MatrixBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789788)

<a id="sym-1790719"></a>

## Eigen::MatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 161 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::MatrixBase::operator -=(const MatrixBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1790.md#sym-1789787)

<a id="sym-1790720"></a>

## Eigen::MatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 166 · prototype

```
EIGEN_DEVICE_FUNC const Product<Derived,OtherDerived> Eigen::MatrixBase::operator *(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790721"></a>

## Eigen::MatrixBase::lazyProduct

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 171 · prototype

```
EIGEN_DEVICE_FUNC const Product<Derived,OtherDerived,LazyProduct> Eigen::MatrixBase::lazyProduct(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790722"></a>

## Eigen::MatrixBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 174 · prototype

```
Derived & Eigen::MatrixBase::operator *=(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790818)

<a id="sym-1790723"></a>

## Eigen::MatrixBase::applyOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 177 · prototype

```
void Eigen::MatrixBase::applyOnTheLeft(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790820)

<a id="sym-1790724"></a>

## Eigen::MatrixBase::applyOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 180 · prototype

```
void Eigen::MatrixBase::applyOnTheRight(const EigenBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1791.md#sym-1790819)

<a id="sym-1790725"></a>

## Eigen::MatrixBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 185 · prototype

```
EIGEN_DEVICE_FUNC const Product<Derived,DiagonalDerived,LazyProduct> Eigen::MatrixBase::operator *(const DiagonalBase<DiagonalDerived> & diagonal) const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790223)

<a id="sym-1790726"></a>

## Eigen::MatrixBase::dot

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 190 · prototype

```
EIGEN_DEVICE_FUNC typename ScalarBinaryOpTraits<typename internal::traits<Derived>::Scalar,typename internal::traits<OtherDerived>::Scalar>::ReturnType Eigen::MatrixBase::dot(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790727"></a>

## Eigen::MatrixBase::squaredNorm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 192 · prototype

```
EIGEN_DEVICE_FUNC RealScalar Eigen::MatrixBase::squaredNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790728"></a>

## Eigen::MatrixBase::norm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 193 · prototype

```
EIGEN_DEVICE_FUNC RealScalar Eigen::MatrixBase::norm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790729"></a>

## Eigen::MatrixBase::stableNorm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 194 · prototype

```
RealScalar Eigen::MatrixBase::stableNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790730"></a>

## Eigen::MatrixBase::blueNorm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 195 · prototype

```
RealScalar Eigen::MatrixBase::blueNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790731"></a>

## Eigen::MatrixBase::hypotNorm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 196 · prototype

```
RealScalar Eigen::MatrixBase::hypotNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790732"></a>

## Eigen::MatrixBase::normalized

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 197 · prototype

```
EIGEN_DEVICE_FUNC const PlainObject Eigen::MatrixBase::normalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790733"></a>

## Eigen::MatrixBase::stableNormalized

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 198 · prototype

```
EIGEN_DEVICE_FUNC const PlainObject Eigen::MatrixBase::stableNormalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790734"></a>

## Eigen::MatrixBase::normalize

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 199 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::normalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790735"></a>

## Eigen::MatrixBase::stableNormalize

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 200 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::stableNormalize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790736"></a>

## Eigen::MatrixBase::adjoint

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 202 · prototype

```
EIGEN_DEVICE_FUNC const AdjointReturnType Eigen::MatrixBase::adjoint() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790737"></a>

## Eigen::MatrixBase::adjointInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 203 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::adjointInPlace()
```

[Разбор связанной реализации](symbols-1792.md#sym-1791465)

<a id="sym-1790738"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 207 · prototype

```
EIGEN_DEVICE_FUNC DiagonalReturnType Eigen::MatrixBase::diagonal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790739"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 211 · prototype

```
EIGEN_DEVICE_FUNC ConstDiagonalReturnType Eigen::MatrixBase::diagonal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790740"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 218 · prototype

```
EIGEN_DEVICE_FUNC typename DiagonalIndexReturnType<Index>::Type Eigen::MatrixBase::diagonal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790741"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 222 · prototype

```
EIGEN_DEVICE_FUNC typename ConstDiagonalIndexReturnType<Index>::Type Eigen::MatrixBase::diagonal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790742"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 228 · prototype

```
EIGEN_DEVICE_FUNC DiagonalDynamicIndexReturnType Eigen::MatrixBase::diagonal(Index index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790743"></a>

## Eigen::MatrixBase::diagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 230 · prototype

```
EIGEN_DEVICE_FUNC ConstDiagonalDynamicIndexReturnType Eigen::MatrixBase::diagonal(Index index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790744"></a>

## Eigen::MatrixBase::triangularView

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 237 · prototype

```
EIGEN_DEVICE_FUNC typename TriangularViewReturnType<Mode>::Type Eigen::MatrixBase::triangularView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790745"></a>

## Eigen::MatrixBase::triangularView

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 240 · prototype

```
EIGEN_DEVICE_FUNC typename ConstTriangularViewReturnType<Mode>::Type Eigen::MatrixBase::triangularView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790746"></a>

## Eigen::MatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 247 · prototype

```
EIGEN_DEVICE_FUNC typename SelfAdjointViewReturnType<UpLo>::Type Eigen::MatrixBase::selfadjointView()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790747"></a>

## Eigen::MatrixBase::selfadjointView

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 250 · prototype

```
EIGEN_DEVICE_FUNC typename ConstSelfAdjointViewReturnType<UpLo>::Type Eigen::MatrixBase::selfadjointView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790748"></a>

## Eigen::MatrixBase::sparseView

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 252 · prototype

```
const SparseView<Derived> Eigen::MatrixBase::sparseView(const Scalar & m_reference=Scalar (0),const typename NumTraits<Scalar>::Real & m_epsilon=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1799.md#sym-1798336)

<a id="sym-1790749"></a>

## Eigen::MatrixBase::Identity

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 254 · prototype

```
EIGEN_DEVICE_FUNC const IdentityReturnType Eigen::MatrixBase::Identity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790750"></a>

## Eigen::MatrixBase::Identity

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 255 · prototype

```
EIGEN_DEVICE_FUNC const IdentityReturnType Eigen::MatrixBase::Identity(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790751"></a>

## Eigen::MatrixBase::Unit

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 256 · prototype

```
EIGEN_DEVICE_FUNC const BasisReturnType Eigen::MatrixBase::Unit(Index size,Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790752"></a>

## Eigen::MatrixBase::Unit

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 257 · prototype

```
EIGEN_DEVICE_FUNC const BasisReturnType Eigen::MatrixBase::Unit(Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790753"></a>

## Eigen::MatrixBase::UnitX

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 258 · prototype

```
EIGEN_DEVICE_FUNC const BasisReturnType Eigen::MatrixBase::UnitX()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790754"></a>

## Eigen::MatrixBase::UnitY

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 259 · prototype

```
EIGEN_DEVICE_FUNC const BasisReturnType Eigen::MatrixBase::UnitY()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790755"></a>

## Eigen::MatrixBase::UnitZ

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 260 · prototype

```
EIGEN_DEVICE_FUNC const BasisReturnType Eigen::MatrixBase::UnitZ()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790756"></a>

## Eigen::MatrixBase::UnitW

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 261 · prototype

```
EIGEN_DEVICE_FUNC const BasisReturnType Eigen::MatrixBase::UnitW()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790757"></a>

## Eigen::MatrixBase::asDiagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 264 · prototype

```
EIGEN_DEVICE_FUNC const DiagonalWrapper<const Derived> Eigen::MatrixBase::asDiagonal() const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790218)

<a id="sym-1790758"></a>

## Eigen::MatrixBase::asPermutation

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 265 · prototype

```
const PermutationWrapper<const Derived> Eigen::MatrixBase::asPermutation() const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790927)

<a id="sym-1790759"></a>

## Eigen::MatrixBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 268 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::MatrixBase::setIdentity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790760"></a>

## Eigen::MatrixBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 270 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::MatrixBase::setIdentity(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790761"></a>

## Eigen::MatrixBase::setUnit

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 271 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::MatrixBase::setUnit(Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790762"></a>

## Eigen::MatrixBase::setUnit

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 272 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::MatrixBase::setUnit(Index newSize,Index i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790763"></a>

## Eigen::MatrixBase::isIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 274 · prototype

```
bool Eigen::MatrixBase::isIdentity(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1790.md#sym-1789833)

<a id="sym-1790764"></a>

## Eigen::MatrixBase::isDiagonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 275 · prototype

```
bool Eigen::MatrixBase::isDiagonal(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790219)

<a id="sym-1790765"></a>

## Eigen::MatrixBase::isUpperTriangular

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 277 · prototype

```
bool Eigen::MatrixBase::isUpperTriangular(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791582)

<a id="sym-1790766"></a>

## Eigen::MatrixBase::isLowerTriangular

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 278 · prototype

```
bool Eigen::MatrixBase::isLowerTriangular(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1792.md#sym-1791583)

<a id="sym-1790767"></a>

## Eigen::MatrixBase::isOrthogonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 281 · prototype

```
bool Eigen::MatrixBase::isOrthogonal(const MatrixBase<OtherDerived> & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790238)

<a id="sym-1790768"></a>

## Eigen::MatrixBase::isUnitary

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 283 · prototype

```
bool Eigen::MatrixBase::isUnitary(const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1791.md#sym-1790239)

<a id="sym-1790769"></a>

## Eigen::MatrixBase::operator ==

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 290 · function

```
EIGEN_DEVICE_FUNC bool Eigen::MatrixBase::operator ==(const MatrixBase<OtherDerived> & other) const
```

AST · строки 290–291

```
291 Возвращает cwiseEqual(other).all()
```

<a id="sym-1790770"></a>

## Eigen::MatrixBase::operator !=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 298 · function

```
EIGEN_DEVICE_FUNC bool Eigen::MatrixBase::operator !=(const MatrixBase<OtherDerived> & other) const
```

AST · строки 298–299

```
299 Возвращает cwiseNotEqual(other).any()
```

<a id="sym-1790771"></a>

## Eigen::MatrixBase::noalias

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 301 · prototype

```
NoAlias<Derived,Eigen::MatrixBase> EIGEN_DEVICE_FUNC Eigen::MatrixBase::noalias()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790772"></a>

## Eigen::MatrixBase::forceAlignedAccess

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 305 · function

```
const Derived & Eigen::MatrixBase::forceAlignedAccess() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–305

```
305 Возвращает derived()
```

<a id="sym-1790773"></a>

## Eigen::MatrixBase::forceAlignedAccess

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 306 · function

```
Derived & Eigen::MatrixBase::forceAlignedAccess()
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 306–306

```
306 Возвращает derived()
```

<a id="sym-1790774"></a>

## Eigen::MatrixBase::forceAlignedAccessIf

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 307 · function

```
const Derived & Eigen::MatrixBase::forceAlignedAccessIf() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–307

```
307 Возвращает derived()
```

<a id="sym-1790775"></a>

## Eigen::MatrixBase::forceAlignedAccessIf

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 308 · function

```
Derived & Eigen::MatrixBase::forceAlignedAccessIf()
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 308–308

```
308 Возвращает derived()
```

<a id="sym-1790776"></a>

## Eigen::MatrixBase::trace

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 310 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::MatrixBase::trace() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790777"></a>

## Eigen::MatrixBase::lpNorm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 312 · prototype

```
EIGEN_DEVICE_FUNC RealScalar Eigen::MatrixBase::lpNorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790778"></a>

## Eigen::MatrixBase::matrix

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 314 · function

```
EIGEN_DEVICE_FUNC MatrixBase<Derived> & Eigen::MatrixBase::matrix()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 314–314

```
314 Возвращает *this
```

<a id="sym-1790779"></a>

## Eigen::MatrixBase::matrix

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 315 · function

```
EIGEN_DEVICE_FUNC const MatrixBase<Derived> & Eigen::MatrixBase::matrix() const
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 315–315

```
315 Возвращает *this
```

<a id="sym-1790780"></a>

## Eigen::MatrixBase::array

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 319 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ArrayWrapper<Derived> Eigen::MatrixBase::array()
```

Границы Ctags · строки 319–319

```
319 Возвращает ArrayWrapper<Derived>(derived())
```

<a id="sym-1790781"></a>

## Eigen::MatrixBase::array

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 322 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const ArrayWrapper<const Derived> Eigen::MatrixBase::array() const
```

AST · строки 322–322

```
322 Возвращает ArrayWrapper<const Derived>(derived())
```

<a id="sym-1790782"></a>

## Eigen::MatrixBase::fullPivLu

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 326 · prototype

```
const FullPivLU<PlainObject> Eigen::MatrixBase::fullPivLu() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790783"></a>

## Eigen::MatrixBase::partialPivLu

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 327 · prototype

```
const PartialPivLU<PlainObject> Eigen::MatrixBase::partialPivLu() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790784"></a>

## Eigen::MatrixBase::lu

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 329 · prototype

```
const PartialPivLU<PlainObject> Eigen::MatrixBase::lu() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790785"></a>

## Eigen::MatrixBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 332 · prototype

```
EIGEN_DEVICE_FUNC const Inverse<Derived> Eigen::MatrixBase::inverse() const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797082)

<a id="sym-1790786"></a>

## Eigen::MatrixBase::computeInverseAndDetWithCheck

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 335 · prototype

```
void Eigen::MatrixBase::computeInverseAndDetWithCheck(ResultType & inverse,typename ResultType::Scalar & determinant,bool & invertible,const RealScalar & absDeterminantThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797083)

<a id="sym-1790787"></a>

## Eigen::MatrixBase::computeInverseWithCheck

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 343 · prototype

```
void Eigen::MatrixBase::computeInverseWithCheck(ResultType & inverse,bool & invertible,const RealScalar & absDeterminantThreshold=NumTraits<Scalar>::dummy_precision ()) const
```

[Разбор связанной реализации](symbols-1798.md#sym-1797084)

<a id="sym-1790788"></a>

## Eigen::MatrixBase::determinant

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 350 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::MatrixBase::determinant() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790789"></a>

## Eigen::MatrixBase::llt

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 354 · prototype

```
const LLT<PlainObject> Eigen::MatrixBase::llt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790790"></a>

## Eigen::MatrixBase::ldlt

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 355 · prototype

```
const LDLT<PlainObject> Eigen::MatrixBase::ldlt() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790791"></a>

## Eigen::MatrixBase::householderQr

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 359 · prototype

```
const HouseholderQR<PlainObject> Eigen::MatrixBase::householderQr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790792"></a>

## Eigen::MatrixBase::colPivHouseholderQr

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 360 · prototype

```
const ColPivHouseholderQR<PlainObject> Eigen::MatrixBase::colPivHouseholderQr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790793"></a>

## Eigen::MatrixBase::fullPivHouseholderQr

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 361 · prototype

```
const FullPivHouseholderQR<PlainObject> Eigen::MatrixBase::fullPivHouseholderQr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790794"></a>

## Eigen::MatrixBase::completeOrthogonalDecomposition

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 362 · prototype

```
const CompleteOrthogonalDecomposition<PlainObject> Eigen::MatrixBase::completeOrthogonalDecomposition() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790795"></a>

## Eigen::MatrixBase::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 366 · prototype

```
EigenvaluesReturnType Eigen::MatrixBase::eigenvalues() const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796255)

<a id="sym-1790796"></a>

## Eigen::MatrixBase::operatorNorm

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 367 · prototype

```
RealScalar Eigen::MatrixBase::operatorNorm() const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796257)

<a id="sym-1790797"></a>

## Eigen::MatrixBase::jacobiSvd

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 371 · prototype

```
JacobiSVD<PlainObject> Eigen::MatrixBase::jacobiSvd(unsigned int computationOptions=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790798"></a>

## Eigen::MatrixBase::bdcSvd

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 372 · prototype

```
BDCSVD<PlainObject> Eigen::MatrixBase::bdcSvd(unsigned int computationOptions=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790799"></a>

## Eigen::MatrixBase::cross

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 390 · prototype

```
EIGEN_DEVICE_FUNC typename cross_product_return_type<OtherDerived>::type Eigen::MatrixBase::cross(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790800"></a>

## Eigen::MatrixBase::cross3

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 394 · prototype

```
EIGEN_DEVICE_FUNC PlainObject Eigen::MatrixBase::cross3(const MatrixBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790801"></a>

## Eigen::MatrixBase::unitOrthogonal

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 397 · prototype

```
EIGEN_DEVICE_FUNC PlainObject Eigen::MatrixBase::unitOrthogonal(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790802"></a>

## Eigen::MatrixBase::eulerAngles

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 400 · prototype

```
EIGEN_DEVICE_FUNC Matrix<Scalar,3,1> Eigen::MatrixBase::eulerAngles(Index a0,Index a1,Index a2) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790803"></a>

## Eigen::MatrixBase::homogeneous

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 407 · prototype

```
EIGEN_DEVICE_FUNC HomogeneousReturnType Eigen::MatrixBase::homogeneous() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790804"></a>

## Eigen::MatrixBase::hnormalized

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 417 · prototype

```
EIGEN_DEVICE_FUNC const HNormalizedReturnType Eigen::MatrixBase::hnormalized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1790805"></a>

## Eigen::MatrixBase::makeHouseholderInPlace

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 422 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::makeHouseholderInPlace(Scalar & tau,RealScalar & beta)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796813)

<a id="sym-1790806"></a>

## Eigen::MatrixBase::makeHouseholder

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 425 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::makeHouseholder(EssentialPart & essential,Scalar & tau,RealScalar & beta) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796814)

<a id="sym-1790807"></a>

## Eigen::MatrixBase::applyHouseholderOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 429 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyHouseholderOnTheLeft(const EssentialPart & essential,const Scalar & tau,Scalar * workspace)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796815)

<a id="sym-1790808"></a>

## Eigen::MatrixBase::applyHouseholderOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 434 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyHouseholderOnTheRight(const EssentialPart & essential,const Scalar & tau,Scalar * workspace)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796816)

<a id="sym-1790809"></a>

## Eigen::MatrixBase::applyOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 442 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyOnTheLeft(Index p,Index q,const JacobiRotation<OtherScalar> & j)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796984)

<a id="sym-1790810"></a>

## Eigen::MatrixBase::applyOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 445 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyOnTheRight(Index p,Index q,const JacobiRotation<OtherScalar> & j)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796985)

<a id="sym-1790811"></a>

## Eigen::MatrixBase::cwiseProduct

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 451 · function

```
EIGEN_STRONG_INLINE const typename SparseMatrixBase<OtherDerived>::CwiseProductDenseReturnType::Type Eigen::MatrixBase::cwiseProduct(const SparseMatrixBase<OtherDerived> & other) const
```

AST · строки 451–454

```
453 Возвращает other.cwiseProduct(derived())
```

<a id="sym-1790812"></a>

## Eigen::MatrixBase::EIGEN_MATRIX_FUNCTION

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 466 · prototype

```
Eigen::MatrixBase::EIGEN_MATRIX_FUNCTION(MatrixExponentialReturnValue,exp,exponential) const
```

[Одноимённые определения макроса](macros.md#macro-499)

<a id="sym-1790813"></a>

## Eigen::MatrixBase::MatrixBase

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 488 · prototype

```
EIGEN_DEVICE_FUNC Eigen::MatrixBase::MatrixBase(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790814"></a>

## Eigen::MatrixBase::MatrixBase

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 489 · prototype

```
EIGEN_DEVICE_FUNC Eigen::MatrixBase::MatrixBase(int,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790815"></a>

## Eigen::MatrixBase::MatrixBase

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 490 · prototype

```
EIGEN_DEVICE_FUNC Eigen::MatrixBase::MatrixBase(const MatrixBase<OtherDerived> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1790816"></a>

## Eigen::MatrixBase::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 493 · function

```
Derived & Eigen::MatrixBase::operator +=(const ArrayBase<OtherDerived> &)
```

Границы Ctags · строки 493–494

```
494 Вызывает EIGEN_STATIC_ASSERT(std::ptrdiff_t(sizeof(typename OtherDerived::Scalar))==-1,YOU_CANNOT_MIX_ARRAYS_AND_MATRICES)
494 Возвращает *this
```

<a id="sym-1790817"></a>

## Eigen::MatrixBase::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 496 · function

```
Derived & Eigen::MatrixBase::operator -=(const ArrayBase<OtherDerived> &)
```

Границы Ctags · строки 496–497

```
497 Вызывает EIGEN_STATIC_ASSERT(std::ptrdiff_t(sizeof(typename OtherDerived::Scalar))==-1,YOU_CANNOT_MIX_ARRAYS_AND_MATRICES)
497 Возвращает *this
```

<a id="sym-1790818"></a>

## Eigen::MatrixBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 515 · function

```
Derived & Eigen::MatrixBase::operator *=(const EigenBase<OtherDerived> & other)
```

AST · строки 515–519

```
517 Вызывает other.derived().applyThisOnTheRight(derived())
518 Возвращает derived()
```

<a id="sym-1790819"></a>

## Eigen::MatrixBase::applyOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 528 · function

```
void Eigen::MatrixBase::applyOnTheRight(const EigenBase<OtherDerived> & other)
```

AST · строки 528–531

```
530 Вызывает other.derived().applyThisOnTheRight(derived())
```

<a id="sym-1790820"></a>

## Eigen::MatrixBase::applyOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Core/MatrixBase.h, строка 540 · function

```
void Eigen::MatrixBase::applyOnTheLeft(const EigenBase<OtherDerived> & other)
```

AST · строки 540–543

```
542 Вызывает other.derived().applyThisOnTheLeft(derived())
```

<a id="sym-1790821"></a>

## Eigen::NestByValue::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 44 · function

```
Eigen::NestByValue::EIGEN_DENSE_PUBLIC_INTERFACE(NestByValue)
```

Границы Ctags · строки 44–46

```
46 Пустое тело функции.
```

<a id="sym-1790822"></a>

## Eigen::NestByValue::rows

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 48 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::NestByValue::rows() const
```

Возвращает результат m_expression.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает m_expression.rows()
```

<a id="sym-1790823"></a>

## Eigen::NestByValue::cols

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 49 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::NestByValue::cols() const
```

Возвращает результат m_expression.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает m_expression.cols()
```

<a id="sym-1790824"></a>

## Eigen::NestByValue::operator const ExpressionType&

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 51 · function

```
EIGEN_DEVICE_FUNC Eigen::NestByValue::operator const ExpressionType&() const
```

Границы Ctags · строки 51–51

```
51 Возвращает m_expression
```

<a id="sym-1790825"></a>

## Eigen::NestByValue::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 53 · function

```
EIGEN_DEVICE_FUNC const ExpressionType & Eigen::NestByValue::nestedExpression() const
```

Границы Ctags · строки 53–53

```
53 Возвращает m_expression
```

<a id="sym-1790826"></a>

## Eigen::DenseBase::nestByValue

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 63 · function

```
EIGEN_DEVICE_FUNC const NestByValue<Derived> Eigen::DenseBase::nestByValue() const
```

AST · строки 63–66

```
65 Возвращает NestByValue<Derived>(derived())
```

<a id="sym-1790827"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/NestByValue.h, строка 77 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const NestByValue<ArgType> & xpr)
```

Границы Ctags · строки 77–79

```
79 Пустое тело функции.
```

<a id="sym-1790828"></a>

## Eigen::NoAlias::NoAlias

Source/ThirdParty/Eigen/Eigen/src/Core/NoAlias.h, строка 37 · function

```
EIGEN_DEVICE_FUNC Eigen::NoAlias::NoAlias(ExpressionType & expression)
```

AST · строки 37–37

```
37 Инициализирует — : m_expression(expression)
37 Пустое тело функции.
```

<a id="sym-1790829"></a>

## Eigen::NoAlias::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/NoAlias.h, строка 41 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ExpressionType & Eigen::NoAlias::operator =(const StorageBase<OtherDerived> & other)
```

Границы Ctags · строки 41–45

```
43 Вызывает call_assignment_no_alias(m_expression, other.derived(), internal::assign_op<Scalar,typename OtherDerived::Scalar>())
44 Возвращает m_expression
```

<a id="sym-1790830"></a>

## Eigen::NoAlias::operator +=

Source/ThirdParty/Eigen/Eigen/src/Core/NoAlias.h, строка 49 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ExpressionType & Eigen::NoAlias::operator +=(const StorageBase<OtherDerived> & other)
```

Границы Ctags · строки 49–53

```
51 Вызывает call_assignment_no_alias(m_expression, other.derived(), internal::add_assign_op<Scalar,typename OtherDerived::Scalar>())
52 Возвращает m_expression
```

<a id="sym-1790831"></a>

## Eigen::NoAlias::operator -=

Source/ThirdParty/Eigen/Eigen/src/Core/NoAlias.h, строка 57 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ExpressionType & Eigen::NoAlias::operator -=(const StorageBase<OtherDerived> & other)
```

Границы Ctags · строки 57–61

```
59 Вызывает call_assignment_no_alias(m_expression, other.derived(), internal::sub_assign_op<Scalar,typename OtherDerived::Scalar>())
60 Возвращает m_expression
```

<a id="sym-1790832"></a>

## Eigen::NoAlias::expression

Source/ThirdParty/Eigen/Eigen/src/Core/NoAlias.h, строка 64 · function

```
EIGEN_DEVICE_FUNC ExpressionType & Eigen::NoAlias::expression() const
```

Границы Ctags · строки 64–67

```
66 Возвращает m_expression
```

<a id="sym-1790833"></a>

## Eigen::MatrixBase::noalias

Source/ThirdParty/Eigen/Eigen/src/Core/NoAlias.h, строка 102 · function

```
NoAlias<Derived,MatrixBase> EIGEN_DEVICE_FUNC Eigen::MatrixBase::noalias()
```

AST · строки 102–105

```
104 Возвращает NoAlias<Derived, Eigen::MatrixBase >(derived())
```

<a id="sym-1790834"></a>

## Eigen::internal::default_digits10_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 25 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::default_digits10_impl::run()
```

AST · строки 25–25

```
25 Возвращает std::numeric_limits<T>::digits10
```

<a id="sym-1790835"></a>

## Eigen::internal::default_digits10_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 32 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::default_digits10_impl::run()
```

AST · строки 32–37

```
33 Объявляет — using std::log10;
34 Объявляет — using std::ceil;
35 Операция — typedef typename NumTraits<T>::Real Real;
36 Возвращает int(ceil(-log10(NumTraits<Real>::epsilon())))
```

<a id="sym-1790836"></a>

## Eigen::internal::default_digits10_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 44 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::default_digits10_impl::run()
```

AST · строки 44–44

```
44 Возвращает 0
```

<a id="sym-1790837"></a>

## Eigen::internal::default_digits_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 56 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::default_digits_impl::run()
```

AST · строки 56–56

```
56 Возвращает std::numeric_limits<T>::digits
```

<a id="sym-1790838"></a>

## Eigen::internal::default_digits_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 63 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::default_digits_impl::run()
```

AST · строки 63–68

```
64 Объявляет — using std::log;
65 Объявляет — using std::ceil;
66 Операция — typedef typename NumTraits<T>::Real Real;
67 Возвращает int(ceil(-log(NumTraits<Real>::epsilon())/log(static_cast<Real>(2))))
```

<a id="sym-1790839"></a>

## Eigen::internal::default_digits_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 75 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::default_digits_impl::run()
```

AST · строки 75–75

```
75 Возвращает 0
```

<a id="sym-1790840"></a>

## Eigen::numext::bit_cast

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 85 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC Tgt Eigen::numext::bit_cast(const Src & src)
```

AST с фрагментами · строки 85–98

```
86 Ветка препроцессора — #if EIGEN_HAS_TYPE_TRAITS
88   Вызывает EIGEN_STATIC_ASSERT(std::is_trivially_copyable<Src>::value, THIS_TYPE_IS_NOT_SUPPORTED)
89   Вызывает EIGEN_STATIC_ASSERT(std::is_trivially_copyable<Tgt>::value && std::is_default_constructible<Tgt>::value, THIS_TYPE_IS_NOT_SUPPORTED)
93 Вызывает EIGEN_STATIC_ASSERT(sizeof(Src) == sizeof(Tgt), THIS_TYPE_IS_NOT_SUPPORTED)
94 Объявляет — Tgt tgt;
95 Вызывает EIGEN_USING_STD(memcpy)
96 Вызывает memcpy(&tgt, &src, sizeof(Tgt))
97 Возвращает tgt
```

<a id="sym-1790841"></a>

## Eigen::GenericNumTraits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 174 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Real Eigen::GenericNumTraits::epsilon()
```

AST · строки 174–177

```
176 Возвращает numext::numeric_limits<T>::epsilon()
```

<a id="sym-1790842"></a>

## Eigen::GenericNumTraits::digits10

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 180 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::GenericNumTraits::digits10()
```

AST · строки 180–183

```
182 Возвращает internal::default_digits10_impl<T>::run()
```

<a id="sym-1790843"></a>

## Eigen::GenericNumTraits::digits

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 186 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::GenericNumTraits::digits()
```

AST · строки 186–189

```
188 Возвращает internal::default_digits_impl<T>::run()
```

<a id="sym-1790844"></a>

## Eigen::GenericNumTraits::min_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 192 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::GenericNumTraits::min_exponent()
```

AST · строки 192–195

```
194 Возвращает numext::numeric_limits<T>::min_exponent
```

<a id="sym-1790845"></a>

## Eigen::GenericNumTraits::max_exponent

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 198 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::GenericNumTraits::max_exponent()
```

AST · строки 198–201

```
200 Возвращает numext::numeric_limits<T>::max_exponent
```

<a id="sym-1790846"></a>

## Eigen::GenericNumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 204 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Real Eigen::GenericNumTraits::dummy_precision()
```

Возвращает результат Real с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–208

```
207 Возвращает Real(0)
```

<a id="sym-1790847"></a>

## Eigen::GenericNumTraits::highest

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 211 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR T Eigen::GenericNumTraits::highest()
```

AST · строки 211–213

```
212 Возвращает (numext::numeric_limits<T>::max)()
```

<a id="sym-1790848"></a>

## Eigen::GenericNumTraits::lowest

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 216 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR T Eigen::GenericNumTraits::lowest()
```

AST · строки 216–219

```
217 Возвращает IsInteger ? (numext::numeric_limits<T>::min)() : static_cast<T>(-(numext::numeric_limits<T>::max)())
```

<a id="sym-1790849"></a>

## Eigen::GenericNumTraits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 222 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR T Eigen::GenericNumTraits::infinity()
```

AST · строки 222–224

```
223 Возвращает numext::numeric_limits<T>::infinity()
```

<a id="sym-1790850"></a>

## Eigen::GenericNumTraits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 227 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR T Eigen::GenericNumTraits::quiet_NaN()
```

AST · строки 227–229

```
228 Возвращает numext::numeric_limits<T>::quiet_NaN()
```

<a id="sym-1790851"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 239 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR float Eigen::NumTraits::dummy_precision()
```

AST · строки 239–239

```
239 Возвращает 1e-5f
```

<a id="sym-1790852"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 245 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR double Eigen::NumTraits::dummy_precision()
```

AST · строки 245–245

```
245 Возвращает 1e-12
```

<a id="sym-1790853"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 252 · function

```
EIGEN_CONSTEXPR long double Eigen::NumTraits::dummy_precision()
```

AST · строки 252–252

```
252 Возвращает 1e-15l
```

<a id="sym-1790854"></a>

## Eigen::NumTraits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 269 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Real Eigen::NumTraits::epsilon()
```

AST · строки 269–269

```
269 Возвращает NumTraits<Real>::epsilon()
```

<a id="sym-1790855"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 271 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Real Eigen::NumTraits::dummy_precision()
```

AST · строки 271–271

```
271 Возвращает NumTraits<Real>::dummy_precision()
```

<a id="sym-1790856"></a>

## Eigen::NumTraits::digits10

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 273 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::NumTraits::digits10()
```

AST · строки 273–273

```
273 Возвращает NumTraits<Real>::digits10()
```

<a id="sym-1790857"></a>

## Eigen::NumTraits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 298 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR RealScalar Eigen::NumTraits::epsilon()
```

AST · строки 298–298

```
298 Возвращает NumTraits<RealScalar>::epsilon()
```

<a id="sym-1790858"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 300 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR RealScalar Eigen::NumTraits::dummy_precision()
```

AST · строки 300–300

```
300 Возвращает NumTraits<RealScalar>::dummy_precision()
```

<a id="sym-1790859"></a>

## Eigen::NumTraits::digits10

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 303 · function

```
EIGEN_CONSTEXPR int Eigen::NumTraits::digits10()
```

AST · строки 303–303

```
303 Возвращает NumTraits<Scalar>::digits10()
```

<a id="sym-1790860"></a>

## Eigen::NumTraits::digits10

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 317 · function

```
EIGEN_CONSTEXPR int Eigen::NumTraits::digits10()
```

AST · строки 317–317

```
317 Возвращает 0
```

<a id="sym-1790861"></a>

## Eigen::NumTraits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 320 · prototype

```
std::string Eigen::NumTraits::epsilon()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790862"></a>

## Eigen::NumTraits::dummy_precision

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 321 · prototype

```
std::string Eigen::NumTraits::dummy_precision()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790863"></a>

## Eigen::NumTraits::lowest

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 322 · prototype

```
std::string Eigen::NumTraits::lowest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790864"></a>

## Eigen::NumTraits::highest

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 323 · prototype

```
std::string Eigen::NumTraits::highest()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790865"></a>

## Eigen::NumTraits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 324 · prototype

```
std::string Eigen::NumTraits::infinity()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790866"></a>

## Eigen::NumTraits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/NumTraits.h, строка 325 · prototype

```
std::string Eigen::NumTraits::quiet_NaN()
```

Реализация для этой записи пока не установлена.

<a id="sym-1790867"></a>

## Eigen::internal::packetwise_redux_empty_value

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 59 · function

```
EIGEN_DEVICE_FUNC PacketType Eigen::internal::packetwise_redux_empty_value(const Func &)
```

AST · строки 59–63

```
61 Объявляет — const typename unpacket_traits<PacketType>::type zero(0);
62 Возвращает pset1<PacketType>(zero)
```

<a id="sym-1790868"></a>

## Eigen::internal::packetwise_redux_empty_value

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 69 · function

```
EIGEN_DEVICE_FUNC PacketType Eigen::internal::packetwise_redux_empty_value(const scalar_product_op<Scalar,Scalar> &)
```

AST · строки 69–69

```
69 Возвращает pset1<PacketType>(1)
```

<a id="sym-1790869"></a>

## Eigen::internal::packetwise_redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 86 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketType Eigen::internal::packetwise_redux_impl::run(const Evaluator & eval,const Func & func,Index)
```

AST · строки 86–89

```
88 Возвращает redux_vec_unroller<Func, Evaluator, 0, packetwise_redux_traits<Func, Evaluator>::OuterSize>::template run<PacketType>(eval,func)
```

<a id="sym-1790870"></a>

## Eigen::internal::redux_vec_unroller::run

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 101 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketType Eigen::internal::redux_vec_unroller::run(const Evaluator &,const Func & f)
```

AST · строки 101–104

```
103 Возвращает packetwise_redux_empty_value<PacketType>(f)
```

<a id="sym-1790871"></a>

## Eigen::internal::packetwise_redux_impl::run

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 116 · function

```
EIGEN_DEVICE_FUNC PacketType Eigen::internal::packetwise_redux_impl::run(const Evaluator & eval,const Func & func,Index size)
```

AST · строки 116–135

```
118 Если (size==0)
119   Возвращает packetwise_redux_empty_value<PacketType>(func)
121 Объявляет — const Index size4 = (size-1)&(~3);
122 Объявляет — PacketType p = eval.template packetByOuterInner<Unaligned,PacketType>(0,0);
123 Объявляет — Index i = 1;
127 Цикл — for(; i<size4; i+=4)
128   Записывает в p значение func.packetOp(p, func.packetOp( func.packetOp(eval.template packetByOuterInner<Unaligned,PacketType>(i+0,0),eval.template packetByOuterInner<Unaligned,PacketType>(i+1,0)), func.packetOp(eval.template packetByOuterInner<Unaligned,PacketType>(i+2,0),eval.template packetByOuterInner<Unaligned,PacketType>(i+3,0))))
132 Цикл — for(; i<size; ++i)
133   Записывает в p значение func.packetOp(p, eval.template packetByOuterInner<Unaligned,PacketType>(i,0))
134 Возвращает p
```

<a id="sym-1790872"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 172 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::evaluator::evaluator(const XprType xpr)
```

Границы Ctags · строки 172–177

```
175 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(TraversalSize==Dynamic ? HugeCost : (TraversalSize==0 ? 1 : int(CostOpType::value)))
176 Вызывает EIGEN_INTERNAL_CHECK_COST_VALUE(CoeffReadCost)
```

<a id="sym-1790873"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 182 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::evaluator::coeff(Index i,Index j) const
```

Возвращает результат coeff с аргументами Direction==Vertical ? j : i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает coeff(Direction==Vertical ? j : i)
```

<a id="sym-1790874"></a>

## Eigen::internal::evaluator::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 188 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar Eigen::internal::evaluator::coeff(Index index) const
```

AST · строки 188–191

```
190 Возвращает m_functor(m_arg.template subVector<DirectionType(Direction)>(index))
```

<a id="sym-1790875"></a>

## Eigen::internal::evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 195 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE PacketType Eigen::internal::evaluator::packet(Index i,Index j) const
```

AST · строки 195–198

```
197 Возвращает packet<LoadMode,PacketType>(Direction==Vertical ? j : i)
```

<a id="sym-1790876"></a>

## Eigen::internal::evaluator::packet

Source/ThirdParty/Eigen/Eigen/src/Core/PartialReduxEvaluator.h, строка 202 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC PacketType Eigen::internal::evaluator::packet(Index idx) const
```

AST · строки 202–228

```
204 Операция — enum { PacketSize = internal::unpacket_traits<PacketType>::size }
205 Операция — typedef Block<const ArgTypeNestedCleaned, Direction==Vertical ? int(ArgType::RowsAtCompileTime) : int(PacketSize), Direction==Vertical ? int(PacketSize) : int(ArgType::ColsAtCompileTime), true /* InnerPanel */> PanelType;
210 Объявляет — PanelType panel(m_arg, Direction==Vertical ? 0 : idx, Direction==Vertical ? idx : 0, Direction==Vertical ? m_arg.rows() : Index(PacketSize), Direction==Vertical ? Index(PacketSize) : m_arg.cols());
220 Если (PacketSize==1)
221   Возвращает internal::pset1<PacketType>(coeff(idx))
223 Операция — typedef typename internal::redux_evaluator<PanelType> PanelEvaluator;
224 Объявляет — PanelEvaluator panel_eval(panel);
225 Операция — typedef typename MemberOp::BinaryOp BinaryOp;
226 Объявляет — PacketType p = internal::packetwise_redux_impl<BinaryOp,PanelEvaluator>::template run<PacketType>(panel_eval,m_functor.binaryFunc(),m_arg.outerSize());
227 Возвращает p
```

<a id="sym-1790877"></a>

## Eigen::PermutationBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 74 · function

```
Derived & Eigen::PermutationBase::operator =(const PermutationBase<OtherDerived> & other)
```

Границы Ctags · строки 74–78

```
76 Записывает в indices() значение other.indices()
77 Возвращает derived()
```

<a id="sym-1790878"></a>

## Eigen::PermutationBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 82 · function

```
Derived & Eigen::PermutationBase::operator =(const TranspositionsBase<OtherDerived> & tr)
```

Границы Ctags · строки 82–88

```
84 Вызывает setIdentity(tr.size())
85 Цикл — for(Index k=size()-1; k>=0; --k)
86   Вызывает applyTranspositionOnTheRight(k,tr.coeff(k))
87 Возвращает derived()
```

<a id="sym-1790879"></a>

## Eigen::PermutationBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 91 · function

```
EIGEN_DEVICE_FUNC Index Eigen::PermutationBase::rows() const
```

AST · строки 91–91

```
91 Возвращает Index(indices().size())
```

<a id="sym-1790880"></a>

## Eigen::PermutationBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 94 · function

```
EIGEN_DEVICE_FUNC Index Eigen::PermutationBase::cols() const
```

AST · строки 94–94

```
94 Возвращает Index(indices().size())
```

<a id="sym-1790881"></a>

## Eigen::PermutationBase::size

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 97 · function

```
EIGEN_DEVICE_FUNC Index Eigen::PermutationBase::size() const
```

AST · строки 97–97

```
97 Возвращает Index(indices().size())
```

<a id="sym-1790882"></a>

## Eigen::PermutationBase::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 101 · function

```
void Eigen::PermutationBase::evalTo(MatrixBase<DenseDerived> & other) const
```

AST с фрагментами · строки 101–106

```
103 Вызывает other.setZero()
104 Цикл — for (Index i=0; i<rows(); ++i)
105   Обновляет other.coeffRef(indices().coeff(i),i) операцией = typename с DenseDerived::Scalar(1)
```

<a id="sym-1790883"></a>

## Eigen::PermutationBase::toDenseMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 113 · function

```
DenseMatrixType Eigen::PermutationBase::toDenseMatrix() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает derived()
```

<a id="sym-1790884"></a>

## Eigen::PermutationBase::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 119 · function

```
const IndicesType & Eigen::PermutationBase::indices() const
```

Границы Ctags · строки 119–119

```
119 Возвращает derived().indices()
```

<a id="sym-1790885"></a>

## Eigen::PermutationBase::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 121 · function

```
IndicesType & Eigen::PermutationBase::indices()
```

Границы Ctags · строки 121–121

```
121 Возвращает derived().indices()
```

<a id="sym-1790886"></a>

## Eigen::PermutationBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 125 · function

```
void Eigen::PermutationBase::resize(Index newSize)
```

AST · строки 125–128

```
127 Вызывает indices().resize(newSize)
```

<a id="sym-1790887"></a>

## Eigen::PermutationBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 131 · function

```
void Eigen::PermutationBase::setIdentity()
```

AST · строки 131–136

```
133 Объявляет — StorageIndex n = StorageIndex(size());
134 Цикл — for(StorageIndex i = 0; i < n; ++i)
135   Записывает в indices().coeffRef(i) значение i
```

<a id="sym-1790888"></a>

## Eigen::PermutationBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 140 · function

```
void Eigen::PermutationBase::setIdentity(Index newSize)
```

AST · строки 140–144

```
142 Вызывает resize(newSize)
143 Вызывает setIdentity()
```

<a id="sym-1790889"></a>

## Eigen::PermutationBase::applyTranspositionOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 155 · function

```
Derived & Eigen::PermutationBase::applyTranspositionOnTheLeft(Index i,Index j)
```

Границы Ctags · строки 155–164

```
157 Вызывает eigen_assert(i>=0 && j>=0 && i<size() && j<size())
158 Цикл — for(Index k = 0; k < size(); ++k)
160   Если (indices().coeff(k) == i)
160     Записывает в indices().coeffRef(k) значение StorageIndex(j)
161   Иначе
161     Если (indices().coeff(k) == j)
161       Записывает в indices().coeffRef(k) значение StorageIndex(i)
163 Возвращает derived()
```

<a id="sym-1790890"></a>

## Eigen::PermutationBase::applyTranspositionOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 174 · function

```
Derived & Eigen::PermutationBase::applyTranspositionOnTheRight(Index i,Index j)
```

Границы Ctags · строки 174–179

```
176 Вызывает eigen_assert(i>=0 && j>=0 && i<size() && j<size())
177 Вызывает std::swap(indices().coeffRef(i), indices().coeffRef(j))
178 Возвращает derived()
```

<a id="sym-1790891"></a>

## Eigen::PermutationBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 185 · function

```
InverseReturnType Eigen::PermutationBase::inverse() const
```

AST · строки 185–186

```
186 Возвращает InverseReturnType(derived())
```

<a id="sym-1790892"></a>

## Eigen::PermutationBase::transpose

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 191 · function

```
InverseReturnType Eigen::PermutationBase::transpose() const
```

AST · строки 191–192

```
192 Возвращает InverseReturnType(derived())
```

<a id="sym-1790893"></a>

## Eigen::PermutationBase::assignTranspose

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 200 · function

```
void Eigen::PermutationBase::assignTranspose(const PermutationBase<OtherDerived> & other)
```

AST · строки 200–203

```
202 Цикл — for (Index i=0; i<rows();++i)
202   Записывает в indices().coeffRef(other.indices().coeff(i)) значение i
```

<a id="sym-1790894"></a>

## Eigen::PermutationBase::assignProduct

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 205 · function

```
void Eigen::PermutationBase::assignProduct(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 205–209

```
207 Вызывает eigen_assert(lhs.cols() == rhs.rows())
208 Цикл — for (Index i=0; i<rows();++i)
208   Записывает в indices().coeffRef(i) значение lhs.indices().coeff(rhs.indices().coeff(i))
```

<a id="sym-1790895"></a>

## Eigen::PermutationBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 219 · function

```
PlainPermutationType Eigen::PermutationBase::operator *(const PermutationBase<Other> & other) const
```

AST · строки 219–220

```
220 Возвращает PlainPermutationType(internal::PermPermProduct, derived(), other.derived())
```

<a id="sym-1790896"></a>

## Eigen::PermutationBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 227 · function

```
PlainPermutationType Eigen::PermutationBase::operator *(const InverseImpl<Other,PermutationStorage> & other) const
```

AST · строки 227–228

```
228 Возвращает PlainPermutationType(internal::PermPermProduct, *this, other.eval())
```

<a id="sym-1790897"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 235 · function

```
PlainPermutationType Eigen::operator *(const InverseImpl<Other,PermutationStorage> & other,const PermutationBase & perm)
```

AST · строки 235–236

```
236 Возвращает PlainPermutationType(internal::PermPermProduct, other.eval(), perm)
```

<a id="sym-1790898"></a>

## Eigen::PermutationBase::determinant

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 242 · function

```
Index Eigen::PermutationBase::determinant() const
```

AST · строки 242–265

```
244 Объявляет — Index res = 1;
245 Объявляет — Index n = size();
246 Объявляет — Matrix<bool,RowsAtCompileTime,1,0,MaxRowsAtCompileTime> mask(n);
247 Вызывает mask.fill(false)
248 Объявляет — Index r = 0;
249 Цикл с условием — while(r < n)
252   Цикл с условием — while(r<n && mask[r])
252     Операция — r++
253   Если (r>=n)
254     Выходит из ближайшего цикла или switch — break;
256   Объявляет — Index k0 = r++;
257   Записывает в mask.coeffRef(k0) значение true
258   Цикл — for(Index k=indices().coeff(k0); k!=k0; k=indices().coeff(k))
260     Записывает в mask.coeffRef(k) значение true
261     Записывает в res значение -res
264 Возвращает res
```

<a id="sym-1790899"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 310 · function

```
Eigen::PermutationMatrix::PermutationMatrix()
```

AST · строки 310–311

```
311 Пустое тело функции.
```

<a id="sym-1790900"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 315 · function

```
Eigen::PermutationMatrix::PermutationMatrix(Index size)
```

AST · строки 315–318

```
315 Инициализирует — : m_indices(size)
317 Вызывает eigen_internal_assert(size <= NumTraits<StorageIndex>::highest())
```

<a id="sym-1790901"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 322 · function

```
Eigen::PermutationMatrix::PermutationMatrix(const PermutationBase<OtherDerived> & other)
```

AST · строки 322–323

```
323 Инициализирует — : m_indices(other.indices())
323 Пустое тело функции.
```

<a id="sym-1790902"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 333 · function

```
Eigen::PermutationMatrix::PermutationMatrix(const MatrixBase<Other> & indices)
```

AST · строки 333–334

```
333 Инициализирует — : m_indices(indices)
334 Пустое тело функции.
```

<a id="sym-1790903"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 338 · function

```
Eigen::PermutationMatrix::PermutationMatrix(const TranspositionsBase<Other> & tr)
```

AST · строки 338–342

```
339 Инициализирует — : m_indices(tr.size())
341 Записывает в *this значение tr
```

<a id="sym-1790904"></a>

## Eigen::PermutationMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 346 · function

```
PermutationMatrix & Eigen::PermutationMatrix::operator =(const PermutationBase<Other> & other)
```

Границы Ctags · строки 346–350

```
348 Записывает в m_indices значение other.indices()
349 Возвращает *this
```

<a id="sym-1790905"></a>

## Eigen::PermutationMatrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 354 · function

```
PermutationMatrix & Eigen::PermutationMatrix::operator =(const TranspositionsBase<Other> & tr)
```

Границы Ctags · строки 354–357

```
356 Возвращает Base::operator=(tr.derived())
```

<a id="sym-1790906"></a>

## Eigen::PermutationMatrix::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 360 · function

```
const IndicesType & Eigen::PermutationMatrix::indices() const
```

Границы Ctags · строки 360–360

```
360 Возвращает m_indices
```

<a id="sym-1790907"></a>

## Eigen::PermutationMatrix::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 362 · function

```
IndicesType & Eigen::PermutationMatrix::indices()
```

Границы Ctags · строки 362–362

```
362 Возвращает m_indices
```

<a id="sym-1790908"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 369 · function

```
Eigen::PermutationMatrix::PermutationMatrix(const InverseImpl<Other,PermutationStorage> & other)
```

AST · строки 369–376

```
370 Инициализирует — : m_indices(other.derived().nestedExpression().size())
372 Вызывает eigen_internal_assert(m_indices.size() <= NumTraits<StorageIndex>::highest())
373 Объявляет — StorageIndex end = StorageIndex(m_indices.size());
374 Цикл — for (StorageIndex i=0; i<end;++i)
375   Записывает в m_indices.coeffRef(other.derived().nestedExpression().indices().coeff(i)) значение i
```

<a id="sym-1790909"></a>

## Eigen::PermutationMatrix::PermutationMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 378 · function

```
Eigen::PermutationMatrix::PermutationMatrix(internal::PermPermProduct_t,const Lhs & lhs,const Rhs & rhs)
```

AST · строки 378–382

```
379 Инициализирует — : m_indices(lhs.indices().size())
381 Вызывает Base::assignProduct(lhs,rhs)
```

<a id="sym-1790910"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 416 · function

```
Eigen::Map::Map(const StorageIndex * indicesPtr)
```

AST · строки 416–418

```
417 Инициализирует — : m_indices(indicesPtr)
418 Пустое тело функции.
```

<a id="sym-1790911"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 420 · function

```
Eigen::Map::Map(const StorageIndex * indicesPtr,Index size)
```

AST · строки 420–422

```
421 Инициализирует — : m_indices(indicesPtr,size)
422 Пустое тело функции.
```

<a id="sym-1790912"></a>

## Eigen::Map::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 426 · function

```
Map & Eigen::Map::operator =(const PermutationBase<Other> & other)
```

Границы Ctags · строки 426–427

```
427 Возвращает Base::operator=(other.derived())
```

<a id="sym-1790913"></a>

## Eigen::Map::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 431 · function

```
Map & Eigen::Map::operator =(const TranspositionsBase<Other> & tr)
```

Границы Ctags · строки 431–432

```
432 Возвращает Base::operator=(tr.derived())
```

<a id="sym-1790914"></a>

## Eigen::Map::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 438 · function

```
Map & Eigen::Map::operator =(const Map & other)
```

Границы Ctags · строки 438–442

```
440 Записывает в m_indices значение other.m_indices
441 Возвращает *this
```

<a id="sym-1790915"></a>

## Eigen::Map::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 446 · function

```
const IndicesType & Eigen::Map::indices() const
```

Границы Ctags · строки 446–446

```
446 Возвращает m_indices
```

<a id="sym-1790916"></a>

## Eigen::Map::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 448 · function

```
IndicesType & Eigen::Map::indices()
```

Границы Ctags · строки 448–448

```
448 Возвращает m_indices
```

<a id="sym-1790917"></a>

## Eigen::PermutationWrapper::PermutationWrapper

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 496 · function

```
Eigen::PermutationWrapper::PermutationWrapper(const IndicesType & indices)
```

AST · строки 496–498

```
497 Инициализирует — : m_indices(indices)
498 Пустое тело функции.
```

<a id="sym-1790918"></a>

## Eigen::PermutationWrapper::indices

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 502 · function

```
const typename internal::remove_all<typename IndicesType::Nested>::type & Eigen::PermutationWrapper::indices() const
```

AST · строки 502–502

```
502 Возвращает m_indices
```

<a id="sym-1790919"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 515 · function

```
EIGEN_DEVICE_FUNC const Product<MatrixDerived,PermutationDerived,AliasFreeProduct> Eigen::operator *(const MatrixBase<MatrixDerived> & matrix,const PermutationBase<PermutationDerived> & permutation)
```

AST · строки 515–520

```
518 Возвращает Product<MatrixDerived, PermutationDerived, AliasFreeProduct> (matrix.derived(), permutation.derived())
```

<a id="sym-1790920"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 527 · function

```
EIGEN_DEVICE_FUNC const Product<PermutationDerived,MatrixDerived,AliasFreeProduct> Eigen::operator *(const PermutationBase<PermutationDerived> & permutation,const MatrixBase<MatrixDerived> & matrix)
```

AST · строки 527–532

```
530 Возвращает Product<PermutationDerived, MatrixDerived, AliasFreeProduct> (permutation.derived(), matrix.derived())
```

<a id="sym-1790921"></a>

## Eigen::InverseImpl::InverseImpl

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 542 · function

```
Eigen::InverseImpl::InverseImpl()
```

AST · строки 542–542

```
542 Пустое тело функции.
```

<a id="sym-1790922"></a>

## Eigen::InverseImpl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 559 · function

```
void Eigen::InverseImpl::evalTo(MatrixBase<DenseDerived> & other) const
```

AST с фрагментами · строки 559–564

```
561 Вызывает other.setZero()
562 Цикл — for (Index i=0; i<derived().rows();++i)
563   Обновляет other.coeffRef(i, derived().nestedExpression().indices().coeff(i)) операцией = typename с DenseDerived::Scalar(1)
```

<a id="sym-1790923"></a>

## Eigen::InverseImpl::eval

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 568 · function

```
PlainPermutationType Eigen::InverseImpl::eval() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–568

```
568 Возвращает derived()
```

<a id="sym-1790924"></a>

## Eigen::InverseImpl::toDenseMatrix

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 570 · function

```
DenseMatrixType Eigen::InverseImpl::toDenseMatrix() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 570–570

```
570 Возвращает derived()
```

<a id="sym-1790925"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 576 · function

```
const Product<OtherDerived,InverseType,AliasFreeProduct> Eigen::operator *(const MatrixBase<OtherDerived> & matrix,const InverseType & trPerm)
```

AST · строки 576–579

```
578 Возвращает Product<OtherDerived, InverseType, AliasFreeProduct>(matrix.derived(), trPerm.derived())
```

<a id="sym-1790926"></a>

## Eigen::InverseImpl::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 585 · function

```
const Product<InverseType,OtherDerived,AliasFreeProduct> Eigen::InverseImpl::operator *(const MatrixBase<OtherDerived> & matrix) const
```

AST · строки 585–588

```
587 Возвращает Product<InverseType, OtherDerived, AliasFreeProduct>(derived(), matrix.derived())
```

<a id="sym-1790927"></a>

## Eigen::MatrixBase::asPermutation

Source/ThirdParty/Eigen/Eigen/src/Core/PermutationMatrix.h, строка 592 · function

```
const PermutationWrapper<const Derived> Eigen::MatrixBase::asPermutation() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–595

```
594 Возвращает derived()
```

<a id="sym-1790928"></a>

## Eigen::internal::check_rows_cols_for_overflow::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 32 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::check_rows_cols_for_overflow::run(Index,Index)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1790929"></a>

## Eigen::internal::check_rows_cols_for_overflow::run

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 40 · function

```
EIGEN_DEVICE_FUNC EIGEN_ALWAYS_INLINE void Eigen::internal::check_rows_cols_for_overflow::run(Index rows,Index cols)
```

AST · строки 40–49

```
44 Объявляет — Index max_index = (std::size_t(1) << (8 * sizeof(Index) - 1)) - 1;
45 Объявляет — bool error = (rows == 0 || cols == 0) ? false : (rows > max_index / cols);
47 Если (error)
48   Вызывает throw_std_bad_alloc()
```

<a id="sym-1790930"></a>

## Eigen::PlainObjectBase::EIGEN_MAKE_ALIGNED_OPERATOR_NEW_IF

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 135 · function

```
Eigen::PlainObjectBase::EIGEN_MAKE_ALIGNED_OPERATOR_NEW_IF(NeedsToAlign)
```

Границы Ctags · строки 135–138

```
138 Возвращает *static_cast<Base*>(this)
```

<a id="sym-1790931"></a>

## Eigen::PlainObjectBase::base

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 140 · function

```
EIGEN_DEVICE_FUNC const Base & Eigen::PlainObjectBase::base() const
```

Границы Ctags · строки 140–140

```
140 Возвращает *static_cast<const Base*>(this)
```

<a id="sym-1790932"></a>

## Eigen::PlainObjectBase::rows

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 143 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::PlainObjectBase::rows() const
```

Возвращает результат m_storage.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 143–143

```
143 Возвращает m_storage.rows()
```

<a id="sym-1790933"></a>

## Eigen::PlainObjectBase::cols

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 145 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Index Eigen::PlainObjectBase::cols() const
```

Возвращает результат m_storage.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 145–145

```
145 Возвращает m_storage.cols()
```

<a id="sym-1790934"></a>

## Eigen::PlainObjectBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 152 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::PlainObjectBase::coeff(Index rowId,Index colId) const
```

Границы Ctags · строки 152–158

```
154 Если (Flags & RowMajorBit)
155   Возвращает m_storage.data()[colId + rowId * m_storage.cols()]
156 Иначе
157   Возвращает m_storage.data()[rowId + colId * m_storage.rows()]
```

<a id="sym-1790935"></a>

## Eigen::PlainObjectBase::coeff

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 165 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::PlainObjectBase::coeff(Index index) const
```

Границы Ctags · строки 165–168

```
167 Возвращает m_storage.data()[index]
```

<a id="sym-1790936"></a>

## Eigen::PlainObjectBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 175 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::PlainObjectBase::coeffRef(Index rowId,Index colId)
```

Границы Ctags · строки 175–181

```
177 Если (Flags & RowMajorBit)
178   Возвращает m_storage.data()[colId + rowId * m_storage.cols()]
179 Иначе
180   Возвращает m_storage.data()[rowId + colId * m_storage.rows()]
```

<a id="sym-1790937"></a>

## Eigen::PlainObjectBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 188 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar & Eigen::PlainObjectBase::coeffRef(Index index)
```

Границы Ctags · строки 188–191

```
190 Возвращает m_storage.data()[index]
```

<a id="sym-1790938"></a>

## Eigen::PlainObjectBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 196 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::PlainObjectBase::coeffRef(Index rowId,Index colId) const
```

Границы Ctags · строки 196–202

```
198 Если (Flags & RowMajorBit)
199   Возвращает m_storage.data()[colId + rowId * m_storage.cols()]
200 Иначе
201   Возвращает m_storage.data()[rowId + colId * m_storage.rows()]
```

<a id="sym-1790939"></a>

## Eigen::PlainObjectBase::coeffRef

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 207 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar & Eigen::PlainObjectBase::coeffRef(Index index) const
```

Границы Ctags · строки 207–210

```
209 Возвращает m_storage.data()[index]
```

<a id="sym-1790940"></a>

## Eigen::PlainObjectBase::packet

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 214 · function

```
EIGEN_STRONG_INLINE PacketScalar Eigen::PlainObjectBase::packet(Index rowId,Index colId) const
```

AST · строки 214–220

```
216 Возвращает internal::ploadt<PacketScalar, LoadMode> (m_storage.data() + (Flags & RowMajorBit ? colId + rowId * m_storage.cols() : rowId + colId * m_storage.rows()))
```

<a id="sym-1790941"></a>

## Eigen::PlainObjectBase::packet

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 224 · function

```
EIGEN_STRONG_INLINE PacketScalar Eigen::PlainObjectBase::packet(Index index) const
```

AST · строки 224–227

```
226 Возвращает internal::ploadt<PacketScalar, LoadMode>(m_storage.data() + index)
```

<a id="sym-1790942"></a>

## Eigen::PlainObjectBase::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 231 · function

```
EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::writePacket(Index rowId,Index colId,const PacketScalar & val)
```

AST · строки 231–237

```
233 Вызывает internal::pstoret<Scalar, PacketScalar, StoreMode> (m_storage.data() + (Flags & RowMajorBit ? colId + rowId * m_storage.cols() : rowId + colId * m_storage.rows()), val)
```

<a id="sym-1790943"></a>

## Eigen::PlainObjectBase::writePacket

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 241 · function

```
EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::writePacket(Index index,const PacketScalar & val)
```

AST · строки 241–244

```
243 Вызывает internal::pstoret<Scalar, PacketScalar, StoreMode>(m_storage.data() + index, val)
```

<a id="sym-1790944"></a>

## Eigen::PlainObjectBase::data

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 247 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const Scalar * Eigen::PlainObjectBase::data() const
```

Возвращает результат m_storage.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–248

```
248 Возвращает m_storage.data()
```

<a id="sym-1790945"></a>

## Eigen::PlainObjectBase::data

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 251 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Scalar * Eigen::PlainObjectBase::data()
```

Возвращает результат m_storage.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–252

```
252 Возвращает m_storage.data()
```

<a id="sym-1790946"></a>

## Eigen::PlainObjectBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 271 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::resize(Index rows,Index cols)
```

AST с фрагментами · строки 271–287

```
273 Вызывает eigen_assert( EIGEN_IMPLIES(RowsAtCompileTime!=Dynamic,rows==RowsAtCompileTime) && EIGEN_IMPLIES(ColsAtCompileTime!=Dynamic,cols==ColsAtCompileTime) && EIGEN_IMPLIES(RowsAtCompileTime==Dynamic && MaxRowsAtCompileTime!=Dynamic,rows<=MaxRowsAtCompileTime) && EIGEN_IMPLIES(ColsAtCompileTime==Dynamic && MaxColsAtCompileTime!=Dynamic,cols<=MaxColsAtCompileTime) && rows>=0 && cols>=0 && "Invalid sizes when resizing a matrix or array.")
278 Вызывает internal::check_rows_cols_for_overflow<MaxSizeAtCompileTime>::run(rows, cols)
279 Ветка препроцессора — #ifdef EIGEN_INITIALIZE_COEFFS
280   Объявляет — Index size = rows*cols;
281   Объявляет — bool size_changed = size != this->size();
282   Вызывает m_storage.resize(size, rows, cols)
283   Если (size_changed)
283     Операция — EIGEN_INITIALIZE_COEFFS_IF_THAT_OPTION_IS_ENABLED
284   Ветка препроцессора — #else
285     Вызывает m_storage.resize(rows*cols, rows, cols)
```

<a id="sym-1790947"></a>

## Eigen::PlainObjectBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 301 · function

```
EIGEN_DEVICE_FUNC void Eigen::PlainObjectBase::resize(Index size)
```

AST с фрагментами · строки 301–315

```
303 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(PlainObjectBase)
304 Вызывает eigen_assert(((SizeAtCompileTime == Dynamic && (MaxSizeAtCompileTime==Dynamic || size<=MaxSizeAtCompileTime)) || SizeAtCompileTime == size) && size>=0)
305 Ветка препроцессора — #ifdef EIGEN_INITIALIZE_COEFFS
306   Объявляет — bool size_changed = size != this->size();
308 Если (RowsAtCompileTime == 1)
309   Вызывает m_storage.resize(size, 1, size)
310 Иначе
311   Вызывает m_storage.resize(size, size, 1)
312 Ветка препроцессора — #ifdef EIGEN_INITIALIZE_COEFFS
313   Если (size_changed)
313     Операция — EIGEN_INITIALIZE_COEFFS_IF_THAT_OPTION_IS_ENABLED
```

<a id="sym-1790948"></a>

## Eigen::PlainObjectBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 326 · function

```
EIGEN_DEVICE_FUNC void Eigen::PlainObjectBase::resize(NoChange_t,Index cols)
```

AST · строки 326–329

```
328 Вызывает resize(rows(), cols)
```

<a id="sym-1790949"></a>

## Eigen::PlainObjectBase::resize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 340 · function

```
EIGEN_DEVICE_FUNC void Eigen::PlainObjectBase::resize(Index rows,NoChange_t)
```

AST · строки 340–343

```
342 Вызывает resize(rows, cols())
```

<a id="sym-1790950"></a>

## Eigen::PlainObjectBase::resizeLike

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 354 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::resizeLike(const EigenBase<OtherDerived> & _other)
```

AST · строки 354–370

```
356 Объявляет — const OtherDerived& other = _other.derived();
357 Вызывает internal::check_rows_cols_for_overflow<MaxSizeAtCompileTime>::run(other.rows(), other.cols())
358 Объявляет — const Index othersize = other.rows()*other.cols();
359 Если (RowsAtCompileTime == 1)
361   Вызывает eigen_assert(other.rows() == 1 || other.cols() == 1)
362   Вызывает resize(1, othersize)
364 Иначе
364   Если (ColsAtCompileTime == 1)
366     Вызывает eigen_assert(other.rows() == 1 || other.cols() == 1)
367     Вызывает resize(othersize, 1)
369   Иначе
369     Вызывает resize(other.rows(), other.cols())
```

<a id="sym-1790951"></a>

## Eigen::PlainObjectBase::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 382 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::conservativeResize(Index rows,Index cols)
```

AST · строки 382–385

```
384 Вызывает internal::conservative_resize_like_impl<Derived>::run(*this, rows, cols)
```

<a id="sym-1790952"></a>

## Eigen::PlainObjectBase::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 395 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::conservativeResize(Index rows,NoChange_t)
```

AST · строки 395–399

```
398 Вызывает conservativeResize(rows, cols())
```

<a id="sym-1790953"></a>

## Eigen::PlainObjectBase::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 409 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::conservativeResize(NoChange_t,Index cols)
```

AST · строки 409–413

```
412 Вызывает conservativeResize(rows(), cols)
```

<a id="sym-1790954"></a>

## Eigen::PlainObjectBase::conservativeResize

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 424 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::conservativeResize(Index size)
```

AST · строки 424–427

```
426 Вызывает internal::conservative_resize_like_impl<Derived>::run(*this, size)
```

<a id="sym-1790955"></a>

## Eigen::PlainObjectBase::conservativeResizeLike

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 440 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::PlainObjectBase::conservativeResizeLike(const DenseBase<OtherDerived> & other)
```

AST · строки 440–443

```
442 Вызывает internal::conservative_resize_like_impl<Derived,OtherDerived>::run(*this, other)
```

<a id="sym-1790956"></a>

## Eigen::PlainObjectBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 449 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::operator =(const PlainObjectBase & other)
```

Возвращает результат _set с аргументами other. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 449–452

```
451 Возвращает _set(other)
```

<a id="sym-1790957"></a>

## Eigen::PlainObjectBase::lazyAssign

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 457 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::lazyAssign(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 457–461

```
459 Вызывает _resize_to_match(other)
460 Возвращает Base::lazyAssign(other.derived())
```

<a id="sym-1790958"></a>

## Eigen::PlainObjectBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 465 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::operator =(const ReturnByValue<OtherDerived> & func)
```

Границы Ctags · строки 465–469

```
467 Вызывает resize(func.rows(), func.cols())
468 Возвращает Base::operator=(func)
```

<a id="sym-1790959"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 476 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase()
```

Границы Ctags · строки 476–480

```
477 Пустое тело функции.
```

<a id="sym-1790960"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 486 · function

```
EIGEN_DEVICE_FUNC Eigen::PlainObjectBase::PlainObjectBase(internal::constructor_without_unaligned_array_assert)
```

AST · строки 486–490

```
487 Инициализирует — : m_storage(internal::constructor_without_unaligned_array_assert())
488 Пустое тело функции.
```

<a id="sym-1790961"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 495 · function

```
EIGEN_DEVICE_FUNC Eigen::PlainObjectBase::PlainObjectBase(PlainObjectBase && other)
```

AST · строки 495–498

```
496 Инициализирует — : m_storage( std::move(other.m_storage) )
497 Пустое тело функции.
```

<a id="sym-1790962"></a>

## Eigen::PlainObjectBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 501 · function

```
EIGEN_DEVICE_FUNC PlainObjectBase & Eigen::PlainObjectBase::operator =(PlainObjectBase && other)
```

Границы Ctags · строки 501–506

```
503 Вызывает _check_template_params()
504 Записывает в m_storage значение std::move(other.m_storage)
505 Возвращает *this
```

<a id="sym-1790963"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 511 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(const PlainObjectBase & other)
```

Границы Ctags · строки 511–512

```
512 Пустое тело функции.
```

<a id="sym-1790964"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 514 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(Index size,Index rows,Index cols)
```

Границы Ctags · строки 514–519

```
516 Пустое тело функции.
```

<a id="sym-1790965"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 534 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(const Scalar & a0,const Scalar & a1,const Scalar & a2,const Scalar & a3,const ArgTypes &...args)
```

AST с фрагментами · строки 534–546

```
535 Инициализирует — : m_storage()
537 Вызывает _check_template_params()
538 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(PlainObjectBase, sizeof...(args) + 4)
539 Записывает в m_storage.data()[0] значение a0
540 Записывает в m_storage.data()[1] значение a1
541 Записывает в m_storage.data()[2] значение a2
542 Записывает в m_storage.data()[3] значение a3
543 Объявляет — Index i = 4;
544 Объявляет — auto x = {(m_storage.data()[i++] = args, 0)...};
545 Вызывает static_cast<void>(x)
```

<a id="sym-1790966"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 552 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(const std::initializer_list<std::initializer_list<Scalar>> & list)
```

AST · строки 552–583

```
553 Инициализирует — : m_storage()
555 Вызывает _check_template_params()
557 Объявляет — size_t list_size = 0;
558 Если (list.begin() != list.end())
559   Записывает в list_size значение list.begin()->size()
563 Если (ColsAtCompileTime == 1 && list.size() == 1)
564   Вызывает eigen_assert(list_size == static_cast<size_t>(RowsAtCompileTime) || RowsAtCompileTime == Dynamic)
565   Вызывает resize(list_size, ColsAtCompileTime)
566   Вызывает std::copy(list.begin()->begin(), list.begin()->end(), m_storage.data())
567 Иначе
568   Вызывает eigen_assert(list.size() == static_cast<size_t>(RowsAtCompileTime) || RowsAtCompileTime == Dynamic)
569   Вызывает eigen_assert(list_size == static_cast<size_t>(ColsAtCompileTime) || ColsAtCompileTime == Dynamic)
570   Вызывает resize(list.size(), list_size)
572   Объявляет — Index row_index = 0;
573   Перебор — for (const std::initializer_list<Scalar>& row : list)
574     Вызывает eigen_assert(list_size == row.size())
575     Объявляет — Index col_index = 0;
576     Перебор — for (const Scalar& e : row)
577       Записывает в coeffRef(row_index, col_index) значение e
578       Операция — ++col_index
580     Операция — ++row_index
```

<a id="sym-1790967"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 589 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(const DenseBase<OtherDerived> & other)
```

Границы Ctags · строки 589–595

```
592 Вызывает _check_template_params()
593 Вызывает resizeLike(other)
594 Вызывает _set_noalias(other)
```

<a id="sym-1790968"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 600 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 600–606

```
603 Вызывает _check_template_params()
604 Вызывает resizeLike(other)
605 Записывает в *this значение other.derived()
```

<a id="sym-1790969"></a>

## Eigen::PlainObjectBase::PlainObjectBase

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 610 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::PlainObjectBase::PlainObjectBase(const ReturnByValue<OtherDerived> & other)
```

AST · строки 610–616

```
612 Вызывает _check_template_params()
614 Вызывает resize(other.rows(), other.cols())
615 Вызывает other.evalTo(this->derived())
```

<a id="sym-1790970"></a>

## Eigen::PlainObjectBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 625 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::PlainObjectBase::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 625–630

```
627 Вызывает _resize_to_match(other)
628 Вызывает Base::operator=(other.derived())
629 Возвращает this->derived()
```

<a id="sym-1790971"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 644 · function

```
ConstMapType Eigen::PlainObjectBase::Map(const Scalar * data)
```

Возвращает результат ConstMapType с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 644–645

```
645 Возвращает ConstMapType(data)
```

<a id="sym-1790972"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 646 · function

```
MapType Eigen::PlainObjectBase::Map(Scalar * data)
```

Возвращает результат MapType с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–647

```
647 Возвращает MapType(data)
```

<a id="sym-1790973"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 648 · function

```
ConstMapType Eigen::PlainObjectBase::Map(const Scalar * data,Index size)
```

Возвращает результат ConstMapType с аргументами data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–649

```
649 Возвращает ConstMapType(data, size)
```

<a id="sym-1790974"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 650 · function

```
MapType Eigen::PlainObjectBase::Map(Scalar * data,Index size)
```

Возвращает результат MapType с аргументами data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–651

```
651 Возвращает MapType(data, size)
```

<a id="sym-1790975"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 652 · function

```
ConstMapType Eigen::PlainObjectBase::Map(const Scalar * data,Index rows,Index cols)
```

Возвращает результат ConstMapType с аргументами data, rows, cols. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 652–653

```
653 Возвращает ConstMapType(data, rows, cols)
```

<a id="sym-1790976"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 654 · function

```
MapType Eigen::PlainObjectBase::Map(Scalar * data,Index rows,Index cols)
```

Возвращает результат MapType с аргументами data, rows, cols. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–655

```
655 Возвращает MapType(data, rows, cols)
```

<a id="sym-1790977"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 657 · function

```
ConstAlignedMapType Eigen::PlainObjectBase::MapAligned(const Scalar * data)
```

Возвращает результат ConstAlignedMapType с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 657–658

```
658 Возвращает ConstAlignedMapType(data)
```

<a id="sym-1790978"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 659 · function

```
AlignedMapType Eigen::PlainObjectBase::MapAligned(Scalar * data)
```

Возвращает результат AlignedMapType с аргументами data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–660

```
660 Возвращает AlignedMapType(data)
```

<a id="sym-1790979"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 661 · function

```
ConstAlignedMapType Eigen::PlainObjectBase::MapAligned(const Scalar * data,Index size)
```

Возвращает результат ConstAlignedMapType с аргументами data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 661–662

```
662 Возвращает ConstAlignedMapType(data, size)
```

<a id="sym-1790980"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 663 · function

```
AlignedMapType Eigen::PlainObjectBase::MapAligned(Scalar * data,Index size)
```

Возвращает результат AlignedMapType с аргументами data, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 663–664

```
664 Возвращает AlignedMapType(data, size)
```

<a id="sym-1790981"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 665 · function

```
ConstAlignedMapType Eigen::PlainObjectBase::MapAligned(const Scalar * data,Index rows,Index cols)
```

Возвращает результат ConstAlignedMapType с аргументами data, rows, cols. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 665–666

```
666 Возвращает ConstAlignedMapType(data, rows, cols)
```

<a id="sym-1790982"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 667 · function

```
AlignedMapType Eigen::PlainObjectBase::MapAligned(Scalar * data,Index rows,Index cols)
```

Возвращает результат AlignedMapType с аргументами data, rows, cols. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–668

```
668 Возвращает AlignedMapType(data, rows, cols)
```

<a id="sym-1790983"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 671 · function

```
StridedConstMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::Map(const Scalar * data,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 671–672

```
672 Возвращает typename StridedConstMapType<Stride<Outer, Inner> >::type(data, stride)
```

<a id="sym-1790984"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 674 · function

```
StridedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::Map(Scalar * data,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 674–675

```
675 Возвращает typename StridedMapType<Stride<Outer, Inner> >::type(data, stride)
```

<a id="sym-1790985"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 677 · function

```
StridedConstMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::Map(const Scalar * data,Index size,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 677–678

```
678 Возвращает typename StridedConstMapType<Stride<Outer, Inner> >::type(data, size, stride)
```

<a id="sym-1790986"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 680 · function

```
StridedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::Map(Scalar * data,Index size,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 680–681

```
681 Возвращает typename StridedMapType<Stride<Outer, Inner> >::type(data, size, stride)
```

<a id="sym-1790987"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 683 · function

```
StridedConstMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::Map(const Scalar * data,Index rows,Index cols,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 683–684

```
684 Возвращает typename StridedConstMapType<Stride<Outer, Inner> >::type(data, rows, cols, stride)
```

<a id="sym-1790988"></a>

## Eigen::PlainObjectBase::Map

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 686 · function

```
StridedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::Map(Scalar * data,Index rows,Index cols,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 686–687

```
687 Возвращает typename StridedMapType<Stride<Outer, Inner> >::type(data, rows, cols, stride)
```

<a id="sym-1790989"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 690 · function

```
StridedConstAlignedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::MapAligned(const Scalar * data,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 690–691

```
691 Возвращает typename StridedConstAlignedMapType<Stride<Outer, Inner> >::type(data, stride)
```

<a id="sym-1790990"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 693 · function

```
StridedAlignedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::MapAligned(Scalar * data,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 693–694

```
694 Возвращает typename StridedAlignedMapType<Stride<Outer, Inner> >::type(data, stride)
```

<a id="sym-1790991"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 696 · function

```
StridedConstAlignedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::MapAligned(const Scalar * data,Index size,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 696–697

```
697 Возвращает typename StridedConstAlignedMapType<Stride<Outer, Inner> >::type(data, size, stride)
```

<a id="sym-1790992"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 699 · function

```
StridedAlignedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::MapAligned(Scalar * data,Index size,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 699–700

```
700 Возвращает typename StridedAlignedMapType<Stride<Outer, Inner> >::type(data, size, stride)
```

<a id="sym-1790993"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 702 · function

```
StridedConstAlignedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::MapAligned(const Scalar * data,Index rows,Index cols,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 702–703

```
703 Возвращает typename StridedConstAlignedMapType<Stride<Outer, Inner> >::type(data, rows, cols, stride)
```

<a id="sym-1790994"></a>

## Eigen::PlainObjectBase::MapAligned

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 705 · function

```
StridedAlignedMapType<Stride<Outer,Inner>>::type Eigen::PlainObjectBase::MapAligned(Scalar * data,Index rows,Index cols,const Stride<Outer,Inner> & stride)
```

AST с фрагментами · строки 705–706

```
706 Возвращает typename StridedAlignedMapType<Stride<Outer, Inner> >::type(data, rows, cols, stride)
```

<a id="sym-1790995"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 710 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setConstant(Index size,const Scalar & val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 565](symbols-1790.md#sym-1789818) · [строка 583](symbols-1790.md#sym-1789819) · [строка 717](symbols-1790.md#sym-1789827) · [строка 735](symbols-1790.md#sym-1789828)

<a id="sym-1790996"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 711 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setConstant(Index rows,Index cols,const Scalar & val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 565](symbols-1790.md#sym-1789818) · [строка 583](symbols-1790.md#sym-1789819) · [строка 717](symbols-1790.md#sym-1789827) · [строка 735](symbols-1790.md#sym-1789828)

<a id="sym-1790997"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 712 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setConstant(NoChange_t,Index cols,const Scalar & val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 565](symbols-1790.md#sym-1789818) · [строка 583](symbols-1790.md#sym-1789819) · [строка 717](symbols-1790.md#sym-1789827) · [строка 735](symbols-1790.md#sym-1789828)

<a id="sym-1790998"></a>

## Eigen::PlainObjectBase::setConstant

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 713 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setConstant(Index rows,NoChange_t,const Scalar & val)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 565](symbols-1790.md#sym-1789818) · [строка 583](symbols-1790.md#sym-1789819) · [строка 717](symbols-1790.md#sym-1789827) · [строка 735](symbols-1790.md#sym-1789828)

<a id="sym-1790999"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 716 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setZero(Index size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1791000"></a>

## Eigen::PlainObjectBase::setZero

Source/ThirdParty/Eigen/Eigen/src/Core/PlainObjectBase.h, строка 717 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::PlainObjectBase::setZero(Index rows,Index cols)
```

Реализация для этой записи пока не установлена.

