# Записи 1796001–1797000

[По модулям](README.md) · [Предыдущий том](symbols-1796.md) · [Следующий том](symbols-1798.md)

<a id="sym-1796001"></a>

## Eigen::internal::first_default_aligned

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 532 · function

```
EIGEN_DEVICE_FUNC Index Eigen::internal::first_default_aligned(const Scalar * array,Index size)
```

AST · строки 532–536

```
534 Операция — typedef typename packet_traits<Scalar>::type DefaultPacketType;
535 Возвращает first_aligned<unpacket_traits<DefaultPacketType>::alignment>(array, size)
```

<a id="sym-1796002"></a>

## Eigen::internal::first_multiple

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 541 · function

```
Index Eigen::internal::first_multiple(Index size,Index base)
```

AST · строки 541–544

```
543 Возвращает ((size+base-1)/base)*base
```

<a id="sym-1796003"></a>

## Eigen::internal::smart_copy

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 550 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::smart_copy(const T * start,const T * end,T * target)
```

AST · строки 550–553

```
552 Вызывает smart_copy_helper<T,!NumTraits<T>::RequireInitialization>::run(start, end, target)
```

<a id="sym-1796004"></a>

## Eigen::internal::smart_copy_helper::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 556 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::smart_copy_helper::run(const T * start,const T * end,T * target)
```

AST с фрагментами · строки 556–563

```
558 Объявляет — IntPtr size = IntPtr(end)-IntPtr(start);
559 Если (size==0)
559   Завершает вызов без значения
560 Вызывает eigen_internal_assert(start!=0 && end!=0 && target!=0)
561 Вызывает EIGEN_USING_STD(memcpy)
562 Вызывает memcpy(target, start, size)
```

<a id="sym-1796005"></a>

## Eigen::internal::smart_copy_helper::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 567 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::smart_copy_helper::run(const T * start,const T * end,T * target)
```

Передаёт управление std::copy с аргументами start, end, target. Сам вызов записан как отдельная инструкция.

AST · строки 567–568

```
568 Вызывает std::copy(start, end, target)
```

<a id="sym-1796006"></a>

## Eigen::internal::smart_memmove

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 574 · function

```
void Eigen::internal::smart_memmove(const T * start,const T * end,T * target)
```

AST · строки 574–577

```
576 Вызывает smart_memmove_helper<T,!NumTraits<T>::RequireInitialization>::run(start, end, target)
```

<a id="sym-1796007"></a>

## Eigen::internal::smart_memmove_helper::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 580 · function

```
void Eigen::internal::smart_memmove_helper::run(const T * start,const T * end,T * target)
```

AST · строки 580–586

```
582 Объявляет — IntPtr size = IntPtr(end)-IntPtr(start);
583 Если (size==0)
583   Завершает вызов без значения
584 Вызывает eigen_internal_assert(start!=0 && end!=0 && target!=0)
585 Вызывает std::memmove(target, start, size)
```

<a id="sym-1796008"></a>

## Eigen::internal::smart_memmove_helper::run

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 590 · function

```
void Eigen::internal::smart_memmove_helper::run(const T * start,const T * end,T * target)
```

AST · строки 590–601

```
592 Если (UIntPtr(target) < UIntPtr(start))
594   Вызывает std::copy(start, end, target)
596 Иначе
598   Объявляет — std::ptrdiff_t count = (std::ptrdiff_t(end)-std::ptrdiff_t(start)) / sizeof(T);
599   Вызывает std::copy_backward(start, end, target + count)
```

<a id="sym-1796009"></a>

## Eigen::internal::smart_move

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 605 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::smart_move(T * start,T * end,T * target)
```

Возвращает результат std::move с аргументами start, end, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–608

```
607 Возвращает std::move(start, end, target)
```

<a id="sym-1796010"></a>

## Eigen::internal::smart_move

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 610 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::smart_move(T * start,T * end,T * target)
```

Возвращает результат std::copy с аргументами start, end, target. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 610–613

```
612 Возвращает std::copy(start, end, target)
```

<a id="sym-1796011"></a>

## Eigen::internal::aligned_stack_memory_handler::aligned_stack_memory_handler

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 651 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::aligned_stack_memory_handler::aligned_stack_memory_handler(T * ptr,std::size_t size,bool dealloc)
```

AST · строки 651–656

```
652 Инициализирует — : m_ptr(ptr), m_size(size), m_deallocate(dealloc)
654 Если (NumTraits<T>::RequireInitialization && m_ptr)
655   Вызывает Eigen::internal::construct_elements_of_array(m_ptr, size)
```

<a id="sym-1796012"></a>

## Eigen::internal::aligned_stack_memory_handler::~aligned_stack_memory_handler

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 658 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::aligned_stack_memory_handler::~aligned_stack_memory_handler()
```

AST · строки 658–664

```
660 Если (NumTraits<T>::RequireInitialization && m_ptr)
661   Вызывает Eigen::internal::destruct_elements_of_array<T>(m_ptr, m_size)
662 Если (m_deallocate)
663   Вызывает Eigen::internal::aligned_free(m_ptr)
```

<a id="sym-1796013"></a>

## Eigen::internal::local_nested_eval_wrapper::local_nested_eval_wrapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 684 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::local_nested_eval_wrapper::local_nested_eval_wrapper(const Xpr & xpr,Scalar * ptr)
```

AST · строки 684–688

```
684 Инициализирует — : object(xpr)
686 Вызывает EIGEN_UNUSED_VARIABLE(ptr)
687 Вызывает eigen_internal_assert(ptr==0)
```

<a id="sym-1796014"></a>

## Eigen::internal::local_nested_eval_wrapper::local_nested_eval_wrapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 701 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::local_nested_eval_wrapper::local_nested_eval_wrapper(const Xpr & xpr,Scalar * ptr)
```

AST · строки 701–708

```
702 Инициализирует — : object(ptr==0 ? reinterpret_cast<Scalar*>(Eigen::internal::aligned_malloc(sizeof(Scalar)*xpr.size())) : ptr, xpr.rows(), xpr.cols()), m_deallocate(ptr==0)
705 Если (NumTraits<Scalar>::RequireInitialization && object.data())
706   Вызывает Eigen::internal::construct_elements_of_array(object.data(), object.size())
707 Записывает в object значение xpr
```

<a id="sym-1796015"></a>

## Eigen::internal::local_nested_eval_wrapper::~local_nested_eval_wrapper

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 711 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::local_nested_eval_wrapper::~local_nested_eval_wrapper()
```

AST · строки 711–717

```
713 Если (NumTraits<Scalar>::RequireInitialization && object.data())
714   Вызывает Eigen::internal::destruct_elements_of_array(object.data(), object.size())
715 Если (m_deallocate)
716   Вызывает Eigen::internal::aligned_free(object.data())
```

<a id="sym-1796016"></a>

## Eigen::internal::scoped_array::scoped_array

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 729 · function

```
Eigen::internal::scoped_array::scoped_array(std::ptrdiff_t size)
```

AST · строки 729–732

```
731 Записывает в m_ptr значение new T[size]
```

<a id="sym-1796017"></a>

## Eigen::internal::scoped_array::~scoped_array

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 733 · function

```
Eigen::internal::scoped_array::~scoped_array()
```

AST · строки 733–736

```
735 Операция — delete[] m_ptr
```

<a id="sym-1796018"></a>

## Eigen::internal::scoped_array::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 737 · function

```
T & Eigen::internal::scoped_array::operator [](std::ptrdiff_t i)
```

Возвращает результат индексирования m_ptr значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_ptr.

Границы Ctags · строки 737–737

```
737 Возвращает m_ptr[i]
```

<a id="sym-1796019"></a>

## Eigen::internal::scoped_array::operator []

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 738 · function

```
const T & Eigen::internal::scoped_array::operator [](std::ptrdiff_t i) const
```

Возвращает результат индексирования m_ptr значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_ptr.

Границы Ctags · строки 738–738

```
738 Возвращает m_ptr[i]
```

<a id="sym-1796020"></a>

## Eigen::internal::scoped_array::ptr

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 739 · function

```
T * & Eigen::internal::scoped_array::ptr()
```

Границы Ctags · строки 739–739

```
739 Возвращает m_ptr
```

<a id="sym-1796021"></a>

## Eigen::internal::scoped_array::ptr

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 740 · function

```
const T * Eigen::internal::scoped_array::ptr() const
```

AST · строки 740–740

```
740 Возвращает m_ptr
```

<a id="sym-1796022"></a>

## Eigen::internal::scoped_array::operator const T*

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 741 · function

```
Eigen::internal::scoped_array::operator const T*() const
```

Границы Ctags · строки 741–741

```
741 Возвращает m_ptr
```

<a id="sym-1796023"></a>

## Eigen::internal::swap

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 744 · function

```
void Eigen::internal::swap(scoped_array<T> & a,scoped_array<T> & b)
```

AST · строки 744–747

```
746 Вызывает std::swap(a.ptr(),b.ptr())
```

<a id="sym-1796024"></a>

## Eigen::aligned_allocator::aligned_allocator

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 930 · function

```
Eigen::aligned_allocator::aligned_allocator()
```

AST · строки 930–930

```
930 Инициализирует — : std::allocator<T>()
930 Пустое тело функции.
```

<a id="sym-1796025"></a>

## Eigen::aligned_allocator::aligned_allocator

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 932 · function

```
Eigen::aligned_allocator::aligned_allocator(const aligned_allocator & other)
```

AST · строки 932–932

```
932 Инициализирует — : std::allocator<T>(other)
932 Пустое тело функции.
```

<a id="sym-1796026"></a>

## Eigen::aligned_allocator::aligned_allocator

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 935 · function

```
Eigen::aligned_allocator::aligned_allocator(const aligned_allocator<U> & other)
```

AST · строки 935–935

```
935 Инициализирует — : std::allocator<T>(other)
935 Пустое тело функции.
```

<a id="sym-1796027"></a>

## Eigen::aligned_allocator::~aligned_allocator

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 937 · function

```
Eigen::aligned_allocator::~aligned_allocator()
```

AST · строки 937–937

```
937 Пустое тело функции.
```

<a id="sym-1796028"></a>

## Eigen::aligned_allocator::max_size

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 943 · function

```
size_type Eigen::aligned_allocator::max_size() const
```

AST · строки 943–945

```
944 Возвращает (std::numeric_limits<std::ptrdiff_t>::max)()/sizeof(T)
```

<a id="sym-1796029"></a>

## Eigen::aligned_allocator::allocate

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 948 · function

```
pointer Eigen::aligned_allocator::allocate(size_type num,const void * =0)
```

AST · строки 948–952

```
950 Вызывает internal::check_size_for_overflow<T>(num)
951 Возвращает static_cast<pointer>( internal::aligned_malloc(num * sizeof(T)) )
```

<a id="sym-1796030"></a>

## Eigen::aligned_allocator::deallocate

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 954 · function

```
void Eigen::aligned_allocator::deallocate(pointer p,size_type)
```

Передаёт управление internal::aligned_free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 954–957

```
956 Вызывает internal::aligned_free(p)
```

<a id="sym-1796031"></a>

## Eigen::internal::cpuid_is_vendor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 989 · function

```
bool Eigen::internal::cpuid_is_vendor(int abcd[4],const int vendor[3])
```

AST · строки 989–992

```
991 Возвращает abcd[1]==vendor[0] && abcd[3]==vendor[1] && abcd[2]==vendor[2]
```

<a id="sym-1796032"></a>

## Eigen::internal::queryCacheSizes_intel_direct

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 994 · function

```
void Eigen::internal::queryCacheSizes_intel_direct(int & l1,int & l2,int & l3)
```

AST · строки 994–1024

```
996 Объявляет — int abcd[4];
997 Записывает в l1 значение l2 = l3 = 0
998 Объявляет — int cache_id = 0;
999 Объявляет — int cache_type = 0;
1000 Тело цикла — do
1001   Записывает в abcd[0] значение abcd[1] = abcd[2] = abcd[3] = 0
1002   Вызывает EIGEN_CPUID(abcd,0x4,cache_id)
1003   Записывает в cache_type значение (abcd[0] & 0x0F) >> 0
1004   Если (cache_type==1||cache_type==3)
1006     Объявляет — int cache_level = (abcd[0] & 0xE0) >> 5;
1007     Объявляет — int ways = (abcd[1] & 0xFFC00000) >> 22;
1008     Объявляет — int partitions = (abcd[1] & 0x003FF000) >> 12;
1009     Объявляет — int line_size = (abcd[1] & 0x00000FFF) >> 0;
1010     Объявляет — int sets = (abcd[2]);
1012     Объявляет — int cache_size = (ways+1) * (partitions+1) * (line_size+1) * (sets+1);
1014     Выбор ветви — switch(cache_level)
1016       Ветка 1
1016         Записывает в l1 значение cache_size
1016         Выходит из ближайшего цикла или switch — break;
1017       Ветка 2
1017         Записывает в l2 значение cache_size
1017         Выходит из ближайшего цикла или switch — break;
1018       Ветка 3
1018         Записывает в l3 значение cache_size
1018         Выходит из ближайшего цикла или switch — break;
1019       Ветка default
1019         Выходит из ближайшего цикла или switch — break;
1022   Операция — cache_id++
1000 Условие продолжения — (cache_type>0 && cache_id<16)
```

<a id="sym-1796033"></a>

## Eigen::internal::queryCacheSizes_intel_codes

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 1026 · function

```
void Eigen::internal::queryCacheSizes_intel_codes(int & l1,int & l2,int & l3)
```

AST · строки 1026–1104

```
1028 Объявляет — int abcd[4];
1029 Записывает в abcd[0] значение abcd[1] = abcd[2] = abcd[3] = 0
1030 Записывает в l1 значение l2 = l3 = 0
1031 Вызывает EIGEN_CPUID(abcd,0x00000002,0)
1032 Объявляет — unsigned char * bytes = reinterpret_cast<unsigned char *>(abcd)+2;
1033 Объявляет — bool check_for_p2_core2 = false;
1034 Цикл — for(int i=0; i<14; ++i)
1036   Выбор ветви — switch(bytes[i])
1038     Ветка 0x0A
1038       Записывает в l1 значение 8
1038       Выходит из ближайшего цикла или switch — break;
1039     Ветка 0x0C
1039       Записывает в l1 значение 16
1039       Выходит из ближайшего цикла или switch — break;
1040     Ветка 0x0E
1040       Записывает в l1 значение 24
1040       Выходит из ближайшего цикла или switch — break;
1041     Ветка 0x10
1041       Записывает в l1 значение 16
1041       Выходит из ближайшего цикла или switch — break;
1042     Ветка 0x15
1042       Записывает в l1 значение 16
1042       Выходит из ближайшего цикла или switch — break;
1043     Ветка 0x2C
1043       Записывает в l1 значение 32
1043       Выходит из ближайшего цикла или switch — break;
1044     Ветка 0x30
1044       Записывает в l1 значение 32
1044       Выходит из ближайшего цикла или switch — break;
1045     Ветка 0x60
1045       Записывает в l1 значение 16
1045       Выходит из ближайшего цикла или switch — break;
1046     Ветка 0x66
1046       Записывает в l1 значение 8
1046       Выходит из ближайшего цикла или switch — break;
1047     Ветка 0x67
1047       Записывает в l1 значение 16
1047       Выходит из ближайшего цикла или switch — break;
1048     Ветка 0x68
1048       Записывает в l1 значение 32
1048       Выходит из ближайшего цикла или switch — break;
1049     Ветка 0x1A
1049       Записывает в l2 значение 96
1049       Выходит из ближайшего цикла или switch — break;
1050     Ветка 0x22
1050       Записывает в l3 значение 512
1050       Выходит из ближайшего цикла или switch — break;
1051     Ветка 0x23
1051       Записывает в l3 значение 1024
1051       Выходит из ближайшего цикла или switch — break;
1052     Ветка 0x25
1052       Записывает в l3 значение 2048
1052       Выходит из ближайшего цикла или switch — break;
1053     Ветка 0x29
1053       Записывает в l3 значение 4096
1053       Выходит из ближайшего цикла или switch — break;
1054     Ветка 0x39
1054       Записывает в l2 значение 128
1054       Выходит из ближайшего цикла или switch — break;
1055     Ветка 0x3A
1055       Записывает в l2 значение 192
1055       Выходит из ближайшего цикла или switch — break;
1056     Ветка 0x3B
1056       Записывает в l2 значение 128
1056       Выходит из ближайшего цикла или switch — break;
1057     Ветка 0x3C
1057       Записывает в l2 значение 256
1057       Выходит из ближайшего цикла или switch — break;
1058     Ветка 0x3D
1058       Записывает в l2 значение 384
1058       Выходит из ближайшего цикла или switch — break;
1059     Ветка 0x3E
1059       Записывает в l2 значение 512
1059       Выходит из ближайшего цикла или switch — break;
1060     Ветка 0x40
1060       Записывает в l2 значение 0
1060       Выходит из ближайшего цикла или switch — break;
1061     Ветка 0x41
1061       Записывает в l2 значение 128
1061       Выходит из ближайшего цикла или switch — break;
1062     Ветка 0x42
1062       Записывает в l2 значение 256
1062       Выходит из ближайшего цикла или switch — break;
1063     Ветка 0x43
1063       Записывает в l2 значение 512
1063       Выходит из ближайшего цикла или switch — break;
1064     Ветка 0x44
1064       Записывает в l2 значение 1024
1064       Выходит из ближайшего цикла или switch — break;
1065     Ветка 0x45
1065       Записывает в l2 значение 2048
1065       Выходит из ближайшего цикла или switch — break;
1066     Ветка 0x46
1066       Записывает в l3 значение 4096
1066       Выходит из ближайшего цикла или switch — break;
1067     Ветка 0x47
1067       Записывает в l3 значение 8192
1067       Выходит из ближайшего цикла или switch — break;
1068     Ветка 0x48
1068       Записывает в l2 значение 3072
1068       Выходит из ближайшего цикла или switch — break;
1069     Ветка 0x49
1069       Если (l2!=0)
1069         Записывает в l3 значение 4096
1069       Иначе
1069         Записывает в check_for_p2_core2 значение true
1069         Записывает в l3 значение l2 = 4096
1069       Выходит из ближайшего цикла или switch — break;
1070     Ветка 0x4A
1070       Записывает в l3 значение 6144
1070       Выходит из ближайшего цикла или switch — break;
1071     Ветка 0x4B
1071       Записывает в l3 значение 8192
1071       Выходит из ближайшего цикла или switch — break;
1072     Ветка 0x4C
1072       Записывает в l3 значение 12288
1072       Выходит из ближайшего цикла или switch — break;
1073     Ветка 0x4D
1073       Записывает в l3 значение 16384
1073       Выходит из ближайшего цикла или switch — break;
1074     Ветка 0x4E
1074       Записывает в l2 значение 6144
1074       Выходит из ближайшего цикла или switch — break;
1075     Ветка 0x78
1075       Записывает в l2 значение 1024
1075       Выходит из ближайшего цикла или switch — break;
1076     Ветка 0x79
1076       Записывает в l2 значение 128
1076       Выходит из ближайшего цикла или switch — break;
1077     Ветка 0x7A
1077       Записывает в l2 значение 256
1077       Выходит из ближайшего цикла или switch — break;
1078     Ветка 0x7B
1078       Записывает в l2 значение 512
1078       Выходит из ближайшего цикла или switch — break;
1079     Ветка 0x7C
1079       Записывает в l2 значение 1024
1079       Выходит из ближайшего цикла или switch — break;
1080     Ветка 0x7D
1080       Записывает в l2 значение 2048
1080       Выходит из ближайшего цикла или switch — break;
1081     Ветка 0x7E
1081       Записывает в l2 значение 256
1081       Выходит из ближайшего цикла или switch — break;
1082     Ветка 0x7F
1082       Записывает в l2 значение 512
1082       Выходит из ближайшего цикла или switch — break;
1083     Ветка 0x80
1083       Записывает в l2 значение 512
1083       Выходит из ближайшего цикла или switch — break;
1084     Ветка 0x81
1084       Записывает в l2 значение 128
1084       Выходит из ближайшего цикла или switch — break;
1085     Ветка 0x82
1085       Записывает в l2 значение 256
1085       Выходит из ближайшего цикла или switch — break;
1086     Ветка 0x83
1086       Записывает в l2 значение 512
1086       Выходит из ближайшего цикла или switch — break;
1087     Ветка 0x84
1087       Записывает в l2 значение 1024
1087       Выходит из ближайшего цикла или switch — break;
1088     Ветка 0x85
1088       Записывает в l2 значение 2048
1088       Выходит из ближайшего цикла или switch — break;
1089     Ветка 0x86
1089       Записывает в l2 значение 512
1089       Выходит из ближайшего цикла или switch — break;
1090     Ветка 0x87
1090       Записывает в l2 значение 1024
1090       Выходит из ближайшего цикла или switch — break;
1091     Ветка 0x88
1091       Записывает в l3 значение 2048
1091       Выходит из ближайшего цикла или switch — break;
1092     Ветка 0x89
1092       Записывает в l3 значение 4096
1092       Выходит из ближайшего цикла или switch — break;
1093     Ветка 0x8A
1093       Записывает в l3 значение 8192
1093       Выходит из ближайшего цикла или switch — break;
1094     Ветка 0x8D
1094       Записывает в l3 значение 3072
1094       Выходит из ближайшего цикла или switch — break;
1096     Ветка default
1096       Выходит из ближайшего цикла или switch — break;
1099 Если (check_for_p2_core2 && l2 == l3)
1100   Записывает в l3 значение 0
1101 Обновляет l1 операцией *= с 1024
1102 Обновляет l2 операцией *= с 1024
1103 Обновляет l3 операцией *= с 1024
```

<a id="sym-1796034"></a>

## Eigen::internal::queryCacheSizes_intel

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 1106 · function

```
void Eigen::internal::queryCacheSizes_intel(int & l1,int & l2,int & l3,int max_std_funcs)
```

AST · строки 1106–1114

```
1108 Если (max_std_funcs>=4)
1109   Вызывает queryCacheSizes_intel_direct(l1,l2,l3)
1110 Иначе
1110   Если (max_std_funcs>=2)
1111     Вызывает queryCacheSizes_intel_codes(l1,l2,l3)
1112   Иначе
1113     Записывает в l1 значение l2 = l3 = 0
```

<a id="sym-1796035"></a>

## Eigen::internal::queryCacheSizes_amd

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 1116 · function

```
void Eigen::internal::queryCacheSizes_amd(int & l1,int & l2,int & l3)
```

AST · строки 1116–1136

```
1118 Объявляет — int abcd[4];
1119 Записывает в abcd[0] значение abcd[1] = abcd[2] = abcd[3] = 0
1122 Вызывает EIGEN_CPUID(abcd,0x80000000,0)
1123 Если (static_cast<numext::uint32_t>(abcd[0]) >= static_cast<numext::uint32_t>(0x80000006))
1125   Вызывает EIGEN_CPUID(abcd,0x80000005,0)
1126   Записывает в l1 значение (abcd[2] >> 24) * 1024
1127   Записывает в abcd[0] значение abcd[1] = abcd[2] = abcd[3] = 0
1128   Вызывает EIGEN_CPUID(abcd,0x80000006,0)
1129   Записывает в l2 значение (abcd[2] >> 16) * 1024
1130   Записывает в l3 значение ((abcd[3] & 0xFFFC000) >> 18) * 512 * 1024
1132 Иначе
1134   Записывает в l1 значение l2 = l3 = 0
```

<a id="sym-1796036"></a>

## Eigen::internal::queryCacheSizes

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 1141 · function

```
void Eigen::internal::queryCacheSizes(int & l1,int & l2,int & l3)
```

AST · строки 1141–1174

```
1143 Ветка препроцессора — #ifdef EIGEN_CPUID
1144   Объявляет — int abcd[4];
1145   Объявляет — const int GenuineIntel[] = {0x756e6547, 0x49656e69, 0x6c65746e};
1146   Объявляет — const int AuthenticAMD[] = {0x68747541, 0x69746e65, 0x444d4163};
1147   Объявляет — const int AMDisbetter_[] = {0x69444d41, 0x74656273, 0x21726574};
1150   Вызывает EIGEN_CPUID(abcd,0x0,0)
1151   Объявляет — int max_std_funcs = abcd[0];
1152   Если (cpuid_is_vendor(abcd,GenuineIntel))
1153     Вызывает queryCacheSizes_intel(l1,l2,l3,max_std_funcs)
1154   Иначе
1154     Если (cpuid_is_vendor(abcd,AuthenticAMD) || cpuid_is_vendor(abcd,AMDisbetter_))
1155       Вызывает queryCacheSizes_amd(l1,l2,l3)
1156     Иначе
1158       Вызывает queryCacheSizes_intel(l1,l2,l3,max_std_funcs)
1171   Ветка препроцессора — #else
1172     Записывает в l1 значение l2 = l3 = -1
```

<a id="sym-1796037"></a>

## Eigen::internal::queryL1CacheSize

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 1178 · function

```
int Eigen::internal::queryL1CacheSize()
```

AST · строки 1178–1183

```
1180 Объявляет — int l1(-1), l2, l3;
1181 Вызывает queryCacheSizes(l1,l2,l3)
1182 Возвращает l1
```

<a id="sym-1796038"></a>

## Eigen::internal::queryTopLevelCacheSize

Source/ThirdParty/Eigen/Eigen/src/Core/util/Memory.h, строка 1187 · function

```
int Eigen::internal::queryTopLevelCacheSize()
```

AST · строки 1187–1192

```
1189 Объявляет — int l1, l2(-1), l3(-1);
1190 Вызывает queryCacheSizes(l1,l2,l3)
1191 Возвращает (std::max)(l2,l3)
```

<a id="sym-1796039"></a>

## Eigen::internal::is_convertible_impl::any_conversion::any_conversion

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 232 · prototype

```
Eigen::internal::is_convertible_impl::any_conversion::any_conversion(const volatile T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796040"></a>

## Eigen::internal::is_convertible_impl::any_conversion::any_conversion

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 233 · prototype

```
Eigen::internal::is_convertible_impl::any_conversion::any_conversion(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796041"></a>

## Eigen::internal::is_convertible_impl::test

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 239 · prototype

```
yes Eigen::internal::is_convertible_impl::test(T,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796042"></a>

## Eigen::internal::is_convertible_impl::test

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 242 · prototype

```
no Eigen::internal::is_convertible_impl::test(any_conversion,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796043"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 289 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR T Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 289–289

```
289 Возвращает 0
```

<a id="sym-1796044"></a>

## Eigen::internal::device::numeric_limits::T

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 290 · function

```
Eigen::internal::device::numeric_limits::T(max)
```

Передаёт управление assert с аргументами false && "Highest not supported for this type". Сам вызов записан как отдельная инструкция.

AST · строки 290–290

```
290 Вызывает assert(false && "Highest not supported for this type")
```

<a id="sym-1796045"></a>

## Eigen::internal::device::numeric_limits::T

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 291 · function

```
Eigen::internal::device::numeric_limits::T(min)
```

Передаёт управление assert с аргументами false && "Lowest not supported for this type". Сам вызов записан как отдельная инструкция.

AST · строки 291–291

```
291 Вызывает assert(false && "Lowest not supported for this type")
```

<a id="sym-1796046"></a>

## Eigen::internal::device::numeric_limits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 292 · function

```
T Eigen::internal::device::numeric_limits::infinity()
```

Передаёт управление assert с аргументами false && "Infinity not supported for this type". Сам вызов записан как отдельная инструкция.

AST · строки 292–292

```
292 Вызывает assert(false && "Infinity not supported for this type")
```

<a id="sym-1796047"></a>

## Eigen::internal::device::numeric_limits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 293 · function

```
T Eigen::internal::device::numeric_limits::quiet_NaN()
```

Передаёт управление assert с аргументами false && "quiet_NaN not supported for this type". Сам вызов записан как отдельная инструкция.

AST · строки 293–293

```
293 Вызывает assert(false && "quiet_NaN not supported for this type")
```

<a id="sym-1796048"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 298 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR float Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 298–298

```
298 Возвращает __FLT_EPSILON__
```

<a id="sym-1796049"></a>

## Eigen::internal::device::numeric_limits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 310 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::device::numeric_limits::infinity()
```

AST · строки 310–316

```
311 Ветка препроцессора — #if defined(EIGEN_CUDA_ARCH)
312   Возвращает CUDART_INF_F
313   Ветка препроцессора — #else
314     Возвращает HIPRT_INF_F
```

<a id="sym-1796050"></a>

## Eigen::internal::device::numeric_limits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 318 · function

```
EIGEN_DEVICE_FUNC float Eigen::internal::device::numeric_limits::quiet_NaN()
```

AST · строки 318–324

```
319 Ветка препроцессора — #if defined(EIGEN_CUDA_ARCH)
320   Возвращает CUDART_NAN_F
321   Ветка препроцессора — #else
322     Возвращает HIPRT_NAN_F
```

<a id="sym-1796051"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 329 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR double Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 329–329

```
329 Возвращает __DBL_EPSILON__
```

<a id="sym-1796052"></a>

## Eigen::internal::device::numeric_limits::infinity

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 335 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::device::numeric_limits::infinity()
```

AST · строки 335–341

```
336 Ветка препроцессора — #if defined(EIGEN_CUDA_ARCH)
337   Возвращает CUDART_INF
338   Ветка препроцессора — #else
339     Возвращает HIPRT_INF
```

<a id="sym-1796053"></a>

## Eigen::internal::device::numeric_limits::quiet_NaN

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 343 · function

```
EIGEN_DEVICE_FUNC double Eigen::internal::device::numeric_limits::quiet_NaN()
```

AST · строки 343–349

```
344 Ветка препроцессора — #if defined(EIGEN_CUDA_ARCH)
345   Возвращает CUDART_NAN
346   Ветка препроцессора — #else
347     Возвращает HIPRT_NAN
```

<a id="sym-1796054"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 354 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR int Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 354–354

```
354 Возвращает 0
```

<a id="sym-1796055"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 363 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR unsigned int Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 363–363

```
363 Возвращает 0
```

<a id="sym-1796056"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 372 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR long Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 372–372

```
372 Возвращает 0
```

<a id="sym-1796057"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 381 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR unsigned long Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 381–381

```
381 Возвращает 0
```

<a id="sym-1796058"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 390 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR long long Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 390–390

```
390 Возвращает 0
```

<a id="sym-1796059"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 399 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR unsigned long long Eigen::internal::device::numeric_limits::epsilon()
```

AST · строки 399–399

```
399 Возвращает 0
```

<a id="sym-1796060"></a>

## Eigen::internal::device::numeric_limits::epsilon

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 408 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR bool Eigen::internal::device::numeric_limits::epsilon()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 408–408

```
408 Возвращает false
```

<a id="sym-1796061"></a>

## Eigen::internal::noncopyable::noncopyable

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 424 · prototype

```
EIGEN_DEVICE_FUNC Eigen::internal::noncopyable::noncopyable(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796062"></a>

## Eigen::internal::noncopyable::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 425 · prototype

```
EIGEN_DEVICE_FUNC const noncopyable & Eigen::internal::noncopyable::operator =(const noncopyable &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796063"></a>

## Eigen::internal::noncopyable::noncopyable

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 427 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::noncopyable::noncopyable()
```

AST · строки 427–427

```
427 Пустое тело функции.
```

<a id="sym-1796064"></a>

## Eigen::internal::noncopyable::~noncopyable

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 428 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::noncopyable::~noncopyable()
```

AST · строки 428–428

```
428 Пустое тело функции.
```

<a id="sym-1796065"></a>

## Eigen::internal::size

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 479 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::size(const T & x)
```

Возвращает результат x.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 479–479

```
479 Возвращает x.size()
```

<a id="sym-1796066"></a>

## Eigen::internal::size

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 482 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::size(const T (&)[N])
```

AST · строки 482–482

```
482 Возвращает N
```

<a id="sym-1796067"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 531 · prototype

```
has_std_result_type Eigen::internal::result_of::testFunctor(T const *,typename T::result_type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796068"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 533 · prototype

```
has_tr1_result Eigen::internal::result_of::testFunctor(T const *,typename T::template result<T ()>::type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796069"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 534 · prototype

```
has_none Eigen::internal::result_of::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796070"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 553 · prototype

```
has_std_result_type Eigen::internal::result_of::testFunctor(T const *,typename T::result_type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796071"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 555 · prototype

```
has_tr1_result Eigen::internal::result_of::testFunctor(T const *,typename T::template result<T (ArgType)>::type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796072"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 556 · prototype

```
has_none Eigen::internal::result_of::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796073"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 577 · prototype

```
has_std_result_type Eigen::internal::result_of::testFunctor(T const *,typename T::result_type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796074"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 579 · prototype

```
has_tr1_result Eigen::internal::result_of::testFunctor(T const *,typename T::template result<T (ArgType0,ArgType1)>::type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796075"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 580 · prototype

```
has_none Eigen::internal::result_of::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796076"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 601 · prototype

```
has_std_result_type Eigen::internal::result_of::testFunctor(T const *,typename T::result_type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796077"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 603 · prototype

```
has_tr1_result Eigen::internal::result_of::testFunctor(T const *,typename T::template result<T (ArgType0,ArgType1,ArgType2)>::type const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796078"></a>

## Eigen::internal::result_of::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 604 · prototype

```
has_none Eigen::internal::result_of::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796079"></a>

## Eigen::internal::has_ReturnType::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 658 · prototype

```
meta_yes Eigen::internal::has_ReturnType::testFunctor(C const *,typename C::ReturnType const * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796080"></a>

## Eigen::internal::has_ReturnType::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 659 · prototype

```
meta_no Eigen::internal::has_ReturnType::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796081"></a>

## Eigen::internal::return_ptr

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 664 · prototype

```
const T * Eigen::internal::return_ptr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1796082"></a>

## Eigen::internal::has_nullary_operator::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 669 · prototype

```
meta_yes Eigen::internal::has_nullary_operator::testFunctor(C const *,typename enable_if<(sizeof (return_ptr<C> ()->operator ()())>0)>::type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796083"></a>

## Eigen::internal::has_nullary_operator::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 670 · prototype

```
meta_no Eigen::internal::has_nullary_operator::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796084"></a>

## Eigen::internal::has_unary_operator::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 678 · prototype

```
meta_yes Eigen::internal::has_unary_operator::testFunctor(C const *,typename enable_if<(sizeof (return_ptr<C> ()->operator ()(IndexType (0)))>0)>::type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796085"></a>

## Eigen::internal::has_unary_operator::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 679 · prototype

```
meta_no Eigen::internal::has_unary_operator::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796086"></a>

## Eigen::internal::has_binary_operator::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 687 · prototype

```
meta_yes Eigen::internal::has_binary_operator::testFunctor(C const *,typename enable_if<(sizeof (return_ptr<C> ()->operator ()(IndexType (0),IndexType (0)))>0)>::type * =0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796087"></a>

## Eigen::internal::has_binary_operator::testFunctor

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 688 · prototype

```
meta_no Eigen::internal::has_binary_operator::testFunctor(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796088"></a>

## Eigen::internal::aligned_storage::type::EIGEN_ALIGN_TO_BOUNDARY

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 755 · prototype

```
Eigen::internal::aligned_storage::type::EIGEN_ALIGN_TO_BOUNDARY(Align)
```

[Одноимённые определения макроса](macros.md#macro-494)

<a id="sym-1796089"></a>

## Eigen::numext::swap

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 764 · function

```
EIGEN_DEVICE_FUNC void Eigen::numext::swap(T & a,T & b)
```

AST · строки 764–764

```
764 Объявляет — T tmp = b;
764 Записывает в b значение a
764 Записывает в a значение tmp
```

<a id="sym-1796090"></a>

## Eigen::numext::div_ceil

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 779 · function

```
EIGEN_DEVICE_FUNC T Eigen::numext::div_ceil(const T & a,const T & b)
```

AST · строки 779–782

```
781 Возвращает (a+b-1) / b
```

<a id="sym-1796091"></a>

## Eigen::numext::equal_strict

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 787 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::numext::equal_strict(const X & x,const Y & y)
```

Результат определяет оператор == для левого операнда x и правого операнда y.

AST · строки 787–787

```
787 Возвращает x == y
```

<a id="sym-1796092"></a>

## Eigen::numext::equal_strict

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 791 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::numext::equal_strict(const float & x,const float & y)
```

AST · строки 791–791

```
791 Возвращает std::equal_to<float>()(x,y)
```

<a id="sym-1796093"></a>

## Eigen::numext::equal_strict

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 794 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::numext::equal_strict(const double & x,const double & y)
```

AST · строки 794–794

```
794 Возвращает std::equal_to<double>()(x,y)
```

<a id="sym-1796094"></a>

## Eigen::numext::not_equal_strict

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 798 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::numext::not_equal_strict(const X & x,const Y & y)
```

Результат определяет оператор != для левого операнда x и правого операнда y.

AST · строки 798–798

```
798 Возвращает x != y
```

<a id="sym-1796095"></a>

## Eigen::numext::not_equal_strict

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 802 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::numext::not_equal_strict(const float & x,const float & y)
```

AST · строки 802–802

```
802 Возвращает std::not_equal_to<float>()(x,y)
```

<a id="sym-1796096"></a>

## Eigen::numext::not_equal_strict

Source/ThirdParty/Eigen/Eigen/src/Core/util/Meta.h, строка 805 · function

```
EIGEN_STRONG_INLINE EIGEN_DEVICE_FUNC bool Eigen::numext::not_equal_strict(const double & x,const double & y)
```

AST · строки 805–805

```
805 Возвращает std::not_equal_to<double>()(x,y)
```

<a id="sym-1796097"></a>

## Eigen::internal::get_runtime_reshape_size

Source/ThirdParty/Eigen/Eigen/src/Core/util/ReshapedHelper.h, строка 27 · function

```
Index Eigen::internal::get_runtime_reshape_size(SizeType size,Index,Index)
```

Возвращает результат internal::get_runtime_value с аргументами size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–29

```
28 Возвращает internal::get_runtime_value(size)
```

<a id="sym-1796098"></a>

## Eigen::internal::get_runtime_reshape_size

Source/ThirdParty/Eigen/Eigen/src/Core/util/ReshapedHelper.h, строка 38 · function

```
Index Eigen::internal::get_runtime_reshape_size(AutoSize_t,Index other,Index total)
```

AST · строки 38–40

```
39 Возвращает total/other
```

<a id="sym-1796099"></a>

## Eigen::symbolic::ValueExpr::ValueExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 54 · function

```
Eigen::symbolic::ValueExpr::ValueExpr(IndexType val)
```

AST · строки 54–54

```
54 Инициализирует — : m_value(val)
54 Пустое тело функции.
```

<a id="sym-1796100"></a>

## Eigen::symbolic::ValueExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 56 · function

```
IndexType Eigen::symbolic::ValueExpr::eval_impl(const T &) const
```

AST · строки 56–56

```
56 Возвращает m_value
```

<a id="sym-1796101"></a>

## Eigen::symbolic::ValueExpr::ValueExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 66 · function

```
Eigen::symbolic::ValueExpr::ValueExpr()
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1796102"></a>

## Eigen::symbolic::ValueExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 68 · function

```
EIGEN_CONSTEXPR Index Eigen::symbolic::ValueExpr::eval_impl(const T &) const
```

AST · строки 68–68

```
68 Возвращает N
```

<a id="sym-1796103"></a>

## Eigen::symbolic::BaseExpr::derived

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 80 · function

```
const Derived & Eigen::symbolic::BaseExpr::derived() const
```

Границы Ctags · строки 80–80

```
80 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1796104"></a>

## Eigen::symbolic::BaseExpr::eval

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 89 · function

```
Index Eigen::symbolic::BaseExpr::eval(const T & values) const
```

AST · строки 89–89

```
89 Возвращает derived().eval_impl(values)
```

<a id="sym-1796105"></a>

## Eigen::symbolic::BaseExpr::eval

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 93 · function

```
Index Eigen::symbolic::BaseExpr::eval(Types &&...values) const
```

AST · строки 93–93

```
93 Возвращает derived().eval_impl(std::make_tuple(values...))
```

<a id="sym-1796106"></a>

## Eigen::symbolic::BaseExpr::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 96 · function

```
NegateExpr<Derived> Eigen::symbolic::BaseExpr::operator -() const
```

AST · строки 96–96

```
96 Возвращает NegateExpr<Derived>(derived())
```

<a id="sym-1796107"></a>

## Eigen::symbolic::BaseExpr::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 98 · function

```
AddExpr<Derived,ValueExpr<>> Eigen::symbolic::BaseExpr::operator +(Index b) const
```

AST · строки 98–99

```
99 Возвращает AddExpr<Derived,ValueExpr<> >(derived(), b)
```

<a id="sym-1796108"></a>

## Eigen::symbolic::BaseExpr::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 100 · function

```
AddExpr<Derived,ValueExpr<>> Eigen::symbolic::BaseExpr::operator -(Index a) const
```

AST · строки 100–101

```
101 Возвращает AddExpr<Derived,ValueExpr<> >(derived(), -a)
```

<a id="sym-1796109"></a>

## Eigen::symbolic::BaseExpr::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 102 · function

```
ProductExpr<Derived,ValueExpr<>> Eigen::symbolic::BaseExpr::operator *(Index a) const
```

AST · строки 102–103

```
103 Возвращает ProductExpr<Derived,ValueExpr<> >(derived(),a)
```

<a id="sym-1796110"></a>

## Eigen::symbolic::BaseExpr::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 104 · function

```
QuotientExpr<Derived,ValueExpr<>> Eigen::symbolic::BaseExpr::operator /(Index a) const
```

AST · строки 104–105

```
105 Возвращает QuotientExpr<Derived,ValueExpr<> >(derived(),a)
```

<a id="sym-1796111"></a>

## Eigen::symbolic::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 107 · function

```
AddExpr<Derived,ValueExpr<>> Eigen::symbolic::operator +(Index a,const BaseExpr & b)
```

AST · строки 107–108

```
108 Возвращает AddExpr<Derived,ValueExpr<> >(b.derived(), a)
```

<a id="sym-1796112"></a>

## Eigen::symbolic::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 109 · function

```
AddExpr<NegateExpr<Derived>,ValueExpr<>> Eigen::symbolic::operator -(Index a,const BaseExpr & b)
```

AST · строки 109–110

```
110 Возвращает AddExpr<NegateExpr<Derived>,ValueExpr<> >(-b.derived(), a)
```

<a id="sym-1796113"></a>

## Eigen::symbolic::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 111 · function

```
ProductExpr<ValueExpr<>,Derived> Eigen::symbolic::operator *(Index a,const BaseExpr & b)
```

AST · строки 111–112

```
112 Возвращает ProductExpr<ValueExpr<>,Derived>(a,b.derived())
```

<a id="sym-1796114"></a>

## Eigen::symbolic::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 113 · function

```
QuotientExpr<ValueExpr<>,Derived> Eigen::symbolic::operator /(Index a,const BaseExpr & b)
```

AST · строки 113–114

```
114 Возвращает QuotientExpr<ValueExpr<>,Derived>(a,b.derived())
```

<a id="sym-1796115"></a>

## Eigen::symbolic::BaseExpr::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 117 · function

```
AddExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::BaseExpr::operator +(internal::FixedInt<N>) const
```

AST · строки 117–118

```
118 Возвращает AddExpr<Derived,ValueExpr<internal::FixedInt<N> > >(derived(), ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796116"></a>

## Eigen::symbolic::BaseExpr::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 120 · function

```
AddExpr<Derived,ValueExpr<internal::FixedInt<-N>>> Eigen::symbolic::BaseExpr::operator -(internal::FixedInt<N>) const
```

AST · строки 120–121

```
121 Возвращает AddExpr<Derived,ValueExpr<internal::FixedInt<-N> > >(derived(), ValueExpr<internal::FixedInt<-N> >())
```

<a id="sym-1796117"></a>

## Eigen::symbolic::BaseExpr::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 123 · function

```
ProductExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::BaseExpr::operator *(internal::FixedInt<N>) const
```

AST · строки 123–124

```
124 Возвращает ProductExpr<Derived,ValueExpr<internal::FixedInt<N> > >(derived(),ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796118"></a>

## Eigen::symbolic::BaseExpr::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 126 · function

```
QuotientExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::BaseExpr::operator /(internal::FixedInt<N>) const
```

AST · строки 126–127

```
127 Возвращает QuotientExpr<Derived,ValueExpr<internal::FixedInt<N> > >(derived(),ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796119"></a>

## Eigen::symbolic::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 130 · function

```
AddExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::operator +(internal::FixedInt<N>,const BaseExpr & b)
```

AST · строки 130–131

```
131 Возвращает AddExpr<Derived,ValueExpr<internal::FixedInt<N> > >(b.derived(), ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796120"></a>

## Eigen::symbolic::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 133 · function

```
AddExpr<NegateExpr<Derived>,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::operator -(internal::FixedInt<N>,const BaseExpr & b)
```

AST · строки 133–134

```
134 Возвращает AddExpr<NegateExpr<Derived>,ValueExpr<internal::FixedInt<N> > >(-b.derived(), ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796121"></a>

## Eigen::symbolic::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 136 · function

```
ProductExpr<ValueExpr<internal::FixedInt<N>>,Derived> Eigen::symbolic::operator *(internal::FixedInt<N>,const BaseExpr & b)
```

AST · строки 136–137

```
137 Возвращает ProductExpr<ValueExpr<internal::FixedInt<N> >,Derived>(ValueExpr<internal::FixedInt<N> >(),b.derived())
```

<a id="sym-1796122"></a>

## Eigen::symbolic::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 139 · function

```
QuotientExpr<ValueExpr<internal::FixedInt<N>>,Derived> Eigen::symbolic::operator /(internal::FixedInt<N>,const BaseExpr & b)
```

AST · строки 139–140

```
140 Возвращает QuotientExpr<ValueExpr<internal::FixedInt<N> > ,Derived>(ValueExpr<internal::FixedInt<N> >(),b.derived())
```

<a id="sym-1796123"></a>

## Eigen::symbolic::BaseExpr::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 144 · function

```
AddExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::BaseExpr::operator +(internal::FixedInt<N> (*)()) const
```

AST · строки 144–145

```
145 Возвращает AddExpr<Derived,ValueExpr<internal::FixedInt<N> > >(derived(), ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796124"></a>

## Eigen::symbolic::BaseExpr::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 147 · function

```
AddExpr<Derived,ValueExpr<internal::FixedInt<-N>>> Eigen::symbolic::BaseExpr::operator -(internal::FixedInt<N> (*)()) const
```

AST · строки 147–148

```
148 Возвращает AddExpr<Derived,ValueExpr<internal::FixedInt<-N> > >(derived(), ValueExpr<internal::FixedInt<-N> >())
```

<a id="sym-1796125"></a>

## Eigen::symbolic::BaseExpr::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 150 · function

```
ProductExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::BaseExpr::operator *(internal::FixedInt<N> (*)()) const
```

AST · строки 150–151

```
151 Возвращает ProductExpr<Derived,ValueExpr<internal::FixedInt<N> > >(derived(),ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796126"></a>

## Eigen::symbolic::BaseExpr::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 153 · function

```
QuotientExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::BaseExpr::operator /(internal::FixedInt<N> (*)()) const
```

AST · строки 153–154

```
154 Возвращает QuotientExpr<Derived,ValueExpr<internal::FixedInt<N> > >(derived(),ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796127"></a>

## Eigen::symbolic::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 157 · function

```
AddExpr<Derived,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::operator +(internal::FixedInt<N> (*)(),const BaseExpr & b)
```

AST · строки 157–158

```
158 Возвращает AddExpr<Derived,ValueExpr<internal::FixedInt<N> > >(b.derived(), ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796128"></a>

## Eigen::symbolic::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 160 · function

```
AddExpr<NegateExpr<Derived>,ValueExpr<internal::FixedInt<N>>> Eigen::symbolic::operator -(internal::FixedInt<N> (*)(),const BaseExpr & b)
```

AST · строки 160–161

```
161 Возвращает AddExpr<NegateExpr<Derived>,ValueExpr<internal::FixedInt<N> > >(-b.derived(), ValueExpr<internal::FixedInt<N> >())
```

<a id="sym-1796129"></a>

## Eigen::symbolic::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 163 · function

```
ProductExpr<ValueExpr<internal::FixedInt<N>>,Derived> Eigen::symbolic::operator *(internal::FixedInt<N> (*)(),const BaseExpr & b)
```

AST · строки 163–164

```
164 Возвращает ProductExpr<ValueExpr<internal::FixedInt<N> >,Derived>(ValueExpr<internal::FixedInt<N> >(),b.derived())
```

<a id="sym-1796130"></a>

## Eigen::symbolic::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 166 · function

```
QuotientExpr<ValueExpr<internal::FixedInt<N>>,Derived> Eigen::symbolic::operator /(internal::FixedInt<N> (*)(),const BaseExpr & b)
```

AST · строки 166–167

```
167 Возвращает QuotientExpr<ValueExpr<internal::FixedInt<N> > ,Derived>(ValueExpr<internal::FixedInt<N> >(),b.derived())
```

<a id="sym-1796131"></a>

## Eigen::symbolic::BaseExpr::operator +

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 172 · function

```
AddExpr<Derived,OtherDerived> Eigen::symbolic::BaseExpr::operator +(const BaseExpr<OtherDerived> & b) const
```

AST · строки 172–173

```
173 Возвращает AddExpr<Derived,OtherDerived>(derived(), b.derived())
```

<a id="sym-1796132"></a>

## Eigen::symbolic::BaseExpr::operator -

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 176 · function

```
AddExpr<Derived,NegateExpr<OtherDerived>> Eigen::symbolic::BaseExpr::operator -(const BaseExpr<OtherDerived> & b) const
```

AST · строки 176–177

```
177 Возвращает AddExpr<Derived,NegateExpr<OtherDerived> >(derived(), -b.derived())
```

<a id="sym-1796133"></a>

## Eigen::symbolic::BaseExpr::operator *

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 180 · function

```
ProductExpr<Derived,OtherDerived> Eigen::symbolic::BaseExpr::operator *(const BaseExpr<OtherDerived> & b) const
```

AST · строки 180–181

```
181 Возвращает ProductExpr<Derived,OtherDerived>(derived(), b.derived())
```

<a id="sym-1796134"></a>

## Eigen::symbolic::BaseExpr::operator /

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 184 · function

```
QuotientExpr<Derived,OtherDerived> Eigen::symbolic::BaseExpr::operator /(const BaseExpr<OtherDerived> & b) const
```

AST · строки 184–185

```
185 Возвращает QuotientExpr<Derived,OtherDerived>(derived(), b.derived())
```

<a id="sym-1796135"></a>

## Eigen::symbolic::SymbolValue::SymbolValue

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 203 · function

```
Eigen::symbolic::SymbolValue::SymbolValue(Index val)
```

AST · строки 203–203

```
203 Инициализирует — : m_value(val)
203 Пустое тело функции.
```

<a id="sym-1796136"></a>

## Eigen::symbolic::SymbolValue::value

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 206 · function

```
Index Eigen::symbolic::SymbolValue::value() const
```

AST · строки 206–206

```
206 Возвращает m_value
```

<a id="sym-1796137"></a>

## Eigen::symbolic::SymbolExpr::SymbolExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 219 · function

```
Eigen::symbolic::SymbolExpr::SymbolExpr()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1796138"></a>

## Eigen::symbolic::SymbolExpr::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 225 · function

```
SymbolValue<Tag> Eigen::symbolic::SymbolExpr::operator =(Index val) const
```

AST · строки 225–227

```
226 Возвращает SymbolValue<Tag>(val)
```

<a id="sym-1796139"></a>

## Eigen::symbolic::SymbolExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 229 · function

```
Index Eigen::symbolic::SymbolExpr::eval_impl(const SymbolValue<Tag> & values) const
```

Возвращает результат values.value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает values.value()
```

<a id="sym-1796140"></a>

## Eigen::symbolic::SymbolExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 234 · function

```
Index Eigen::symbolic::SymbolExpr::eval_impl(const std::tuple<Types...> & values) const
```

AST · строки 234–234

```
234 Возвращает std::get<SymbolValue<Tag> >(values).value()
```

<a id="sym-1796141"></a>

## Eigen::symbolic::NegateExpr::NegateExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 242 · function

```
Eigen::symbolic::NegateExpr::NegateExpr(const Arg0 & arg0)
```

AST · строки 242–242

```
242 Инициализирует — : m_arg0(arg0)
242 Пустое тело функции.
```

<a id="sym-1796142"></a>

## Eigen::symbolic::NegateExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 245 · function

```
Index Eigen::symbolic::NegateExpr::eval_impl(const T & values) const
```

AST · строки 245–245

```
245 Возвращает -m_arg0.eval_impl(values)
```

<a id="sym-1796143"></a>

## Eigen::symbolic::AddExpr::AddExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 254 · function

```
Eigen::symbolic::AddExpr::AddExpr(const Arg0 & arg0,const Arg1 & arg1)
```

AST · строки 254–254

```
254 Инициализирует — : m_arg0(arg0), m_arg1(arg1)
254 Пустое тело функции.
```

<a id="sym-1796144"></a>

## Eigen::symbolic::AddExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 257 · function

```
Index Eigen::symbolic::AddExpr::eval_impl(const T & values) const
```

AST · строки 257–257

```
257 Возвращает m_arg0.eval_impl(values) + m_arg1.eval_impl(values)
```

<a id="sym-1796145"></a>

## Eigen::symbolic::ProductExpr::ProductExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 267 · function

```
Eigen::symbolic::ProductExpr::ProductExpr(const Arg0 & arg0,const Arg1 & arg1)
```

AST · строки 267–267

```
267 Инициализирует — : m_arg0(arg0), m_arg1(arg1)
267 Пустое тело функции.
```

<a id="sym-1796146"></a>

## Eigen::symbolic::ProductExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 270 · function

```
Index Eigen::symbolic::ProductExpr::eval_impl(const T & values) const
```

AST · строки 270–270

```
270 Возвращает m_arg0.eval_impl(values) * m_arg1.eval_impl(values)
```

<a id="sym-1796147"></a>

## Eigen::symbolic::QuotientExpr::QuotientExpr

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 280 · function

```
Eigen::symbolic::QuotientExpr::QuotientExpr(const Arg0 & arg0,const Arg1 & arg1)
```

AST · строки 280–280

```
280 Инициализирует — : m_arg0(arg0), m_arg1(arg1)
280 Пустое тело функции.
```

<a id="sym-1796148"></a>

## Eigen::symbolic::QuotientExpr::eval_impl

Source/ThirdParty/Eigen/Eigen/src/Core/util/SymbolicIndex.h, строка 283 · function

```
Index Eigen::symbolic::QuotientExpr::eval_impl(const T & values) const
```

AST · строки 283–283

```
283 Возвращает m_arg0.eval_impl(values) / m_arg1.eval_impl(values)
```

<a id="sym-1796149"></a>

## Eigen::internal::convert_index

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 31 · function

```
EIGEN_DEVICE_FUNC IndexDest Eigen::internal::convert_index(const IndexSrc & idx)
```

AST · строки 31–35

```
33 Вызывает eigen_internal_assert(idx <= NumTraits<IndexDest>::highest() && "Index value to big for target type")
34 Возвращает IndexDest(idx)
```

<a id="sym-1796150"></a>

## Eigen::internal::no_assignment_operator::operator =

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 112 · prototype

```
no_assignment_operator & Eigen::internal::no_assignment_operator::operator =(const no_assignment_operator &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796151"></a>

## Eigen::internal::variable_if_dynamic::EIGEN_DEFAULT_EMPTY_CONSTRUCTOR_AND_DESTRUCTOR

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 132 · function

```
Eigen::internal::variable_if_dynamic::EIGEN_DEFAULT_EMPTY_CONSTRUCTOR_AND_DESTRUCTOR(variable_if_dynamic)
```

Границы Ctags · строки 132–133

```
133 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(v)
133 Вызывает eigen_assert(v == T(Value))
```

<a id="sym-1796152"></a>

## Eigen::internal::variable_if_dynamic::value

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 135 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR T Eigen::internal::variable_if_dynamic::value()
```

Возвращает результат T с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–135

```
135 Возвращает T(Value)
```

<a id="sym-1796153"></a>

## Eigen::internal::variable_if_dynamic::operator T

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 137 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR Eigen::internal::variable_if_dynamic::operator T() const
```

Возвращает результат T с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 137–137

```
137 Возвращает T(Value)
```

<a id="sym-1796154"></a>

## Eigen::internal::variable_if_dynamic::setValue

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 139 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::variable_if_dynamic::setValue(T v) const
```

AST · строки 139–139

```
139 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(v)
139 Вызывает eigen_assert(v == T(Value))
```

<a id="sym-1796155"></a>

## Eigen::internal::variable_if_dynamic::variable_if_dynamic

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 146 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::variable_if_dynamic::variable_if_dynamic(T value=0)
```

Границы Ctags · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-1796156"></a>

## Eigen::internal::variable_if_dynamic::value

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 147 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE T Eigen::internal::variable_if_dynamic::value() const
```

AST · строки 147–147

```
147 Возвращает m_value
```

<a id="sym-1796157"></a>

## Eigen::internal::variable_if_dynamic::operator T

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 148 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::variable_if_dynamic::operator T() const
```

Границы Ctags · строки 148–148

```
148 Возвращает m_value
```

<a id="sym-1796158"></a>

## Eigen::internal::variable_if_dynamic::setValue

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 149 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::variable_if_dynamic::setValue(T value)
```

Выполняет присваивание m_value из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–149

```
149 Записывает в m_value значение value
```

<a id="sym-1796159"></a>

## Eigen::internal::variable_if_dynamicindex::EIGEN_EMPTY_STRUCT_CTOR

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 157 · function

```
Eigen::internal::variable_if_dynamicindex::EIGEN_EMPTY_STRUCT_CTOR(variable_if_dynamicindex)
```

Границы Ctags · строки 157–158

```
158 Вызывает EIGEN_ONLY_USED_FOR_DEBUG(v)
158 Вызывает eigen_assert(v == T(Value))
```

<a id="sym-1796160"></a>

## Eigen::internal::variable_if_dynamicindex::value

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 160 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE EIGEN_CONSTEXPR T Eigen::internal::variable_if_dynamicindex::value()
```

Возвращает результат T с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает T(Value)
```

<a id="sym-1796161"></a>

## Eigen::internal::variable_if_dynamicindex::setValue

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 162 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::variable_if_dynamicindex::setValue(T)
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1796162"></a>

## Eigen::internal::variable_if_dynamicindex::variable_if_dynamicindex

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 168 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::variable_if_dynamicindex::variable_if_dynamicindex()
```

Передаёт управление eigen_assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает eigen_assert(false)
```

<a id="sym-1796163"></a>

## Eigen::internal::variable_if_dynamicindex::variable_if_dynamicindex

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 170 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::internal::variable_if_dynamicindex::variable_if_dynamicindex(T value)
```

Границы Ctags · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-1796164"></a>

## Eigen::internal::variable_if_dynamicindex::value

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 171 · function

```
EIGEN_DEVICE_FUNC T EIGEN_STRONG_INLINE Eigen::internal::variable_if_dynamicindex::value() const
```

AST · строки 171–171

```
171 Возвращает m_value
```

<a id="sym-1796165"></a>

## Eigen::internal::variable_if_dynamicindex::setValue

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 172 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::internal::variable_if_dynamicindex::setValue(T value)
```

Выполняет присваивание m_value из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–172

```
172 Записывает в m_value значение value
```

<a id="sym-1796166"></a>

## Eigen::internal::const_cast_ptr

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 477 · function

```
EIGEN_DEVICE_FUNC T * Eigen::internal::const_cast_ptr(const T * ptr)
```

AST · строки 477–480

```
479 Возвращает const_cast<T*>(ptr)
```

<a id="sym-1796167"></a>

## Eigen::internal::is_same_dense

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 695 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::is_same_dense(const T1 & mat1,const T2 & mat2,typename enable_if<possibly_same_dense<T1,T2>::value>::type * =0)
```

AST · строки 695–698

```
697 Возвращает (mat1.data()==mat2.data()) && (mat1.innerStride()==mat2.innerStride()) && (mat1.outerStride()==mat2.outerStride())
```

<a id="sym-1796168"></a>

## Eigen::internal::is_same_dense

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 702 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::is_same_dense(const T1 &,const T2 &,typename enable_if<!possibly_same_dense<T1,T2>::value>::type * =0)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 702–705

```
704 Возвращает false
```

<a id="sym-1796169"></a>

## Eigen::internal::demangle_traversal

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 730 · function

```
std::string Eigen::internal::demangle_traversal(int t)
```

AST · строки 730–738

```
732 Если (t==DefaultTraversal)
732   Возвращает "DefaultTraversal"
733 Если (t==LinearTraversal)
733   Возвращает "LinearTraversal"
734 Если (t==InnerVectorizedTraversal)
734   Возвращает "InnerVectorizedTraversal"
735 Если (t==LinearVectorizedTraversal)
735   Возвращает "LinearVectorizedTraversal"
736 Если (t==SliceVectorizedTraversal)
736   Возвращает "SliceVectorizedTraversal"
737 Возвращает "?"
```

<a id="sym-1796170"></a>

## Eigen::internal::demangle_unrolling

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 739 · function

```
std::string Eigen::internal::demangle_unrolling(int t)
```

AST · строки 739–745

```
741 Если (t==NoUnrolling)
741   Возвращает "NoUnrolling"
742 Если (t==InnerUnrolling)
742   Возвращает "InnerUnrolling"
743 Если (t==CompleteUnrolling)
743   Возвращает "CompleteUnrolling"
744 Возвращает "?"
```

<a id="sym-1796171"></a>

## Eigen::internal::demangle_flags

Source/ThirdParty/Eigen/Eigen/src/Core/util/XprHelper.h, строка 746 · function

```
std::string Eigen::internal::demangle_flags(int f)
```

AST · строки 746–758

```
748 Объявляет — std::string res;
749 Если (f&RowMajorBit)
749   Обновляет res операцией += с " | RowMajor"
750 Если (f&PacketAccessBit)
750   Обновляет res операцией += с " | Packet"
751 Если (f&LinearAccessBit)
751   Обновляет res операцией += с " | Linear"
752 Если (f&LvalueBit)
752   Обновляет res операцией += с " | Lvalue"
753 Если (f&DirectAccessBit)
753   Обновляет res операцией += с " | Direct"
754 Если (f&NestByRefBit)
754   Обновляет res операцией += с " | NestByRef"
755 Если (f&NoPreferredStorageOrderBit)
755   Обновляет res операцией += с " | NoPreferredStorageOrderBit"
757 Возвращает res
```

<a id="sym-1796172"></a>

## Eigen::ComplexEigenSolver::ComplexEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 92 · function

```
Eigen::ComplexEigenSolver::ComplexEigenSolver()
```

AST · строки 92–99

```
93 Инициализирует — : m_eivec(), m_eivalues(), m_schur(), m_isInitialized(false), m_eigenvectorsOk(false), m_matX()
99 Пустое тело функции.
```

<a id="sym-1796173"></a>

## Eigen::ComplexEigenSolver::ComplexEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 107 · function

```
Eigen::ComplexEigenSolver::ComplexEigenSolver(Index size)
```

AST · строки 107–114

```
108 Инициализирует — : m_eivec(size, size), m_eivalues(size), m_schur(size), m_isInitialized(false), m_eigenvectorsOk(false), m_matX(size, size)
114 Пустое тело функции.
```

<a id="sym-1796174"></a>

## Eigen::ComplexEigenSolver::ComplexEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 126 · function

```
Eigen::ComplexEigenSolver::ComplexEigenSolver(const EigenBase<InputType> & matrix,bool computeEigenvectors=true)
```

AST · строки 126–135

```
127 Инициализирует — : m_eivec(matrix.rows(),matrix.cols()), m_eivalues(matrix.cols()), m_schur(matrix.rows()), m_isInitialized(false), m_eigenvectorsOk(false), m_matX(matrix.rows(),matrix.cols())
134 Вызывает compute(matrix.derived(), computeEigenvectors)
```

<a id="sym-1796175"></a>

## Eigen::ComplexEigenSolver::eigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 157 · function

```
const EigenvectorType & Eigen::ComplexEigenSolver::eigenvectors() const
```

Границы Ctags · строки 157–162

```
159 Вызывает eigen_assert(m_isInitialized && "ComplexEigenSolver is not initialized.")
160 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
161 Возвращает m_eivec
```

<a id="sym-1796176"></a>

## Eigen::ComplexEigenSolver::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 182 · function

```
const EigenvalueType & Eigen::ComplexEigenSolver::eigenvalues() const
```

Границы Ctags · строки 182–186

```
184 Вызывает eigen_assert(m_isInitialized && "ComplexEigenSolver is not initialized.")
185 Возвращает m_eivalues
```

<a id="sym-1796177"></a>

## Eigen::ComplexEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 213 · prototype

```
ComplexEigenSolver & Eigen::ComplexEigenSolver::compute(const EigenBase<InputType> & matrix,bool computeEigenvectors=true)
```

Комментарий исходника

```
\brief Computes eigendecomposition of given matrix.

\param[in]  matrix  Square matrix whose eigendecomposition is to be computed.
\param[in]  computeEigenvectors  If true, both the eigenvectors and the
   eigenvalues are computed; if false, only the eigenvalues are
   computed.
\returns    Reference to \c *this

This function computes the eigenvalues of the complex matrix \p matrix.
The eigenvalues() function can be used to retrieve them.  If
\p computeEigenvectors is true, then the eigenvectors are also computed
and can be retrieved by calling eigenvectors().

The matrix is first reduced to Schur form using the
ComplexSchur class. The Schur decomposition is then used to
compute the eigenvalues and eigenvectors.

The cost of the computation is dominated by the cost of the
Schur decomposition, which is \f$ O(n^3) \f$ where \f$ n \f$
is the size of the matrix.

Example: \include ComplexEigenSolver_compute.cpp
Output: \verbinclude ComplexEigenSolver_compute.out
```

<a id="sym-1796178"></a>

## Eigen::ComplexEigenSolver::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 219 · function

```
ComputationInfo Eigen::ComplexEigenSolver::info() const
```

AST · строки 219–223

```
221 Вызывает eigen_assert(m_isInitialized && "ComplexEigenSolver is not initialized.")
222 Возвращает m_schur.info()
```

<a id="sym-1796179"></a>

## Eigen::ComplexEigenSolver::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 226 · function

```
ComplexEigenSolver & Eigen::ComplexEigenSolver::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 226–230

```
228 Вызывает m_schur.setMaxIterations(maxIters)
229 Возвращает *this
```

<a id="sym-1796180"></a>

## Eigen::ComplexEigenSolver::getMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 233 · function

```
Index Eigen::ComplexEigenSolver::getMaxIterations()
```

Возвращает результат m_schur.getMaxIterations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает m_schur.getMaxIterations()
```

<a id="sym-1796181"></a>

## Eigen::ComplexEigenSolver::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 240 · function

```
void Eigen::ComplexEigenSolver::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1796182"></a>

## Eigen::ComplexEigenSolver::doComputeEigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 253 · prototype

```
void Eigen::ComplexEigenSolver::doComputeEigenvectors(RealScalar matrixnorm)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796185)

<a id="sym-1796183"></a>

## Eigen::ComplexEigenSolver::sortEigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 254 · prototype

```
void Eigen::ComplexEigenSolver::sortEigenvalues(bool computeEigenvectors)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796186)

<a id="sym-1796184"></a>

## Eigen::ComplexEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 261 · function

```
ComplexEigenSolver<MatrixType> & Eigen::ComplexEigenSolver::compute(const EigenBase<InputType> & matrix,bool computeEigenvectors)
```

AST · строки 261–283

```
263 Вызывает check_template_parameters()
266 Вызывает eigen_assert(matrix.cols() == matrix.rows())
270 Вызывает m_schur.compute(matrix.derived(), computeEigenvectors)
272 Если (m_schur.info() == Success)
274   Записывает в m_eivalues значение m_schur.matrixT().diagonal()
275   Если (computeEigenvectors)
276     Вызывает doComputeEigenvectors(m_schur.matrixT().norm())
277   Вызывает sortEigenvalues(computeEigenvectors)
280 Записывает в m_isInitialized значение true
281 Записывает в m_eigenvectorsOk значение computeEigenvectors
282 Возвращает *this
```

<a id="sym-1796185"></a>

## Eigen::ComplexEigenSolver::doComputeEigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 287 · function

```
void Eigen::ComplexEigenSolver::doComputeEigenvectors(RealScalar matrixnorm)
```

AST · строки 287–323

```
289 Объявляет — const Index n = m_eivalues.size();
291 Записывает в matrixnorm значение numext::maxi(matrixnorm,(std::numeric_limits<RealScalar>::min)())
295 Записывает в m_matX значение EigenvectorType::Zero(n, n)
296 Цикл — for(Index k=n-1 ; k>=0 ; k--)
298   Записывает в m_matX.coeffRef(k,k) значение ComplexScalar(1.0,0.0)
300   Цикл — for(Index i=k-1 ; i>=0 ; i--)
302     Записывает в m_matX.coeffRef(i,k) значение -m_schur.matrixT().coeff(i,k)
303     Если (k-i-1>0)
304       Обновляет m_matX.coeffRef(i,k) операцией -= с (m_schur.matrixT().row(i).segment(i+1,k-i-1) * m_matX.col(k).segment(i+1,k-i-1)).value()
305     Объявляет — ComplexScalar z = m_schur.matrixT().coeff(i,i) - m_schur.matrixT().coeff(k,k);
306     Если (z==ComplexScalar(0))
310       Записывает в numext::real_ref(z) значение NumTraits<RealScalar>::epsilon() * matrixnorm
312     Записывает в m_matX.coeffRef(i,k) значение m_matX.coeff(i,k) / z
317 Записывает в m_eivec.noalias() значение m_schur.matrixU() * m_matX
319 Цикл — for(Index k=0 ; k<n ; k++)
321   Вызывает m_eivec.col(k).normalize()
```

<a id="sym-1796186"></a>

## Eigen::ComplexEigenSolver::sortEigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexEigenSolver.h, строка 327 · function

```
void Eigen::ComplexEigenSolver::sortEigenvalues(bool computeEigenvectors)
```

AST · строки 327–342

```
329 Объявляет — const Index n = m_eivalues.size();
330 Цикл — for (Index i=0; i<n; i++)
332   Объявляет — Index k;
333   Вызывает m_eivalues.cwiseAbs().tail(n-i).minCoeff(&k)
334   Если (k != 0)
336     Обновляет k операцией += с i
337     Вызывает std::swap(m_eivalues[k],m_eivalues[i])
338     Если (computeEigenvectors)
339       Вызывает m_eivec.col(i).swap(m_eivec.col(k))
```

<a id="sym-1796187"></a>

## Eigen::ComplexSchur::ComplexSchur

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 94 · function

```
Eigen::ComplexSchur::ComplexSchur(Index size=RowsAtCompileTime==Dynamic?1:RowsAtCompileTime)
```

AST · строки 94–101

```
95 Инициализирует — : m_matT(size,size), m_matU(size,size), m_hess(size), m_isInitialized(false), m_matUisUptodate(false), m_maxIters(-1)
101 Пустое тело функции.
```

<a id="sym-1796188"></a>

## Eigen::ComplexSchur::ComplexSchur

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 113 · function

```
Eigen::ComplexSchur::ComplexSchur(const EigenBase<InputType> & matrix,bool computeU=true)
```

AST · строки 113–122

```
114 Инициализирует — : m_matT(matrix.rows(),matrix.cols()), m_matU(matrix.rows(),matrix.cols()), m_hess(matrix.rows()), m_isInitialized(false), m_matUisUptodate(false), m_maxIters(-1)
121 Вызывает compute(matrix.derived(), computeU)
```

<a id="sym-1796189"></a>

## Eigen::ComplexSchur::matrixU

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 138 · function

```
const ComplexMatrixType & Eigen::ComplexSchur::matrixU() const
```

Границы Ctags · строки 138–143

```
140 Вызывает eigen_assert(m_isInitialized && "ComplexSchur is not initialized.")
141 Вызывает eigen_assert(m_matUisUptodate && "The matrix U has not been computed during the ComplexSchur decomposition.")
142 Возвращает m_matU
```

<a id="sym-1796190"></a>

## Eigen::ComplexSchur::matrixT

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 162 · function

```
const ComplexMatrixType & Eigen::ComplexSchur::matrixT() const
```

Границы Ctags · строки 162–166

```
164 Вызывает eigen_assert(m_isInitialized && "ComplexSchur is not initialized.")
165 Возвращает m_matT
```

<a id="sym-1796191"></a>

## Eigen::ComplexSchur::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 191 · prototype

```
ComplexSchur & Eigen::ComplexSchur::compute(const EigenBase<InputType> & matrix,bool computeU=true)
```

Комментарий исходника

```
\brief Computes Schur decomposition of given matrix. 

\param[in]  matrix  Square matrix whose Schur decomposition is to be computed.
\param[in]  computeU  If true, both T and U are computed; if false, only T is computed.

\returns    Reference to \c *this

The Schur decomposition is computed by first reducing the
matrix to Hessenberg form using the class
HessenbergDecomposition. The Hessenberg matrix is then reduced
to triangular form by performing QR iterations with a single
shift. The cost of computing the Schur decomposition depends
on the number of iterations; as a rough guide, it may be taken
on the number of iterations; as a rough guide, it may be taken
to be \f$25n^3\f$ complex flops, or \f$10n^3\f$ complex flops
if \a computeU is false.

Example: \include ComplexSchur_compute.cpp
Output: \verbinclude ComplexSchur_compute.out

\sa compute(const MatrixType&, bool, Index)
```

<a id="sym-1796192"></a>

## Eigen::ComplexSchur::computeFromHessenberg

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 211 · prototype

```
ComplexSchur & Eigen::ComplexSchur::computeFromHessenberg(const HessMatrixType & matrixH,const OrthMatrixType & matrixQ,bool computeU=true)
```

Комментарий исходника

```
\brief Compute Schur decomposition from a given Hessenberg matrix
 \param[in] matrixH Matrix in Hessenberg form H
 \param[in] matrixQ orthogonal matrix Q that transform a matrix A to H : A = Q H Q^T
 \param computeU Computes the matriX U of the Schur vectors
\return Reference to \c *this

 This routine assumes that the matrix is already reduced in Hessenberg form matrixH
 using either the class HessenbergDecomposition or another mean. 
 It computes the upper quasi-triangular matrix T of the Schur decomposition of H
 When computeU is true, this routine computes the matrix U such that 
 A = U T U^T =  (QZ) T (QZ)^T = Q H Q^T where A is the initial matrix

NOTE Q is referenced if computeU is true; so, if the initial orthogonal matrix
is not available, the user should give an identity matrix (Q.setIdentity())

\sa compute(const MatrixType&, bool)
```

<a id="sym-1796193"></a>

## Eigen::ComplexSchur::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 217 · function

```
ComputationInfo Eigen::ComplexSchur::info() const
```

AST · строки 217–221

```
219 Вызывает eigen_assert(m_isInitialized && "ComplexSchur is not initialized.")
220 Возвращает m_info
```

<a id="sym-1796194"></a>

## Eigen::ComplexSchur::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 228 · function

```
ComplexSchur & Eigen::ComplexSchur::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 228–232

```
230 Записывает в m_maxIters значение maxIters
231 Возвращает *this
```

<a id="sym-1796195"></a>

## Eigen::ComplexSchur::getMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 235 · function

```
Index Eigen::ComplexSchur::getMaxIterations()
```

AST · строки 235–238

```
237 Возвращает m_maxIters
```

<a id="sym-1796196"></a>

## Eigen::ComplexSchur::subdiagonalEntryIsNeglegible

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 256 · prototype

```
bool Eigen::ComplexSchur::subdiagonalEntryIsNeglegible(Index i)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796199)

<a id="sym-1796197"></a>

## Eigen::ComplexSchur::computeShift

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 257 · prototype

```
ComplexScalar Eigen::ComplexSchur::computeShift(Index iu,Index iter)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796200)

<a id="sym-1796198"></a>

## Eigen::ComplexSchur::reduceToTriangularForm

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 258 · prototype

```
void Eigen::ComplexSchur::reduceToTriangularForm(bool computeU)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796205)

<a id="sym-1796199"></a>

## Eigen::ComplexSchur::subdiagonalEntryIsNeglegible

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 266 · function

```
bool Eigen::ComplexSchur::subdiagonalEntryIsNeglegible(Index i)
```

AST · строки 266–276

```
268 Объявляет — RealScalar d = numext::norm1(m_matT.coeff(i,i)) + numext::norm1(m_matT.coeff(i+1,i+1));
269 Объявляет — RealScalar sd = numext::norm1(m_matT.coeff(i+1,i));
270 Если (internal::isMuchSmallerThan(sd, d, NumTraits<RealScalar>::epsilon()))
272   Записывает в m_matT.coeffRef(i+1,i) значение ComplexScalar(0)
273   Возвращает true
275 Возвращает false
```

<a id="sym-1796200"></a>

## Eigen::ComplexSchur::computeShift

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 281 · function

```
ComplexSchur<MatrixType>::ComplexScalar Eigen::ComplexSchur::computeShift(Index iu,Index iter)
```

AST · строки 281–317

```
283 Объявляет — using std::abs;
284 Если (iter == 10 || iter == 20)
287   Возвращает abs(numext::real(m_matT.coeff(iu,iu-1))) + abs(numext::real(m_matT.coeff(iu-1,iu-2)))
292 Объявляет — Matrix<ComplexScalar,2,2> t = m_matT.template block<2,2>(iu-1,iu-1);
293 Объявляет — RealScalar normt = t.cwiseAbs().sum();
294 Обновляет t операцией /= с normt
296 Объявляет — ComplexScalar b = t.coeff(0,1) * t.coeff(1,0);
297 Объявляет — ComplexScalar c = t.coeff(0,0) - t.coeff(1,1);
298 Объявляет — ComplexScalar disc = sqrt(c*c + RealScalar(4)*b);
299 Объявляет — ComplexScalar det = t.coeff(0,0) * t.coeff(1,1) - b;
300 Объявляет — ComplexScalar trace = t.coeff(0,0) + t.coeff(1,1);
301 Объявляет — ComplexScalar eival1 = (trace + disc) / RealScalar(2);
302 Объявляет — ComplexScalar eival2 = (trace - disc) / RealScalar(2);
303 Объявляет — RealScalar eival1_norm = numext::norm1(eival1);
304 Объявляет — RealScalar eival2_norm = numext::norm1(eival2);
307 Если (eival1_norm > eival2_norm)
308   Записывает в eival2 значение det / eival1
309 Иначе
309   Если (eival2_norm!=RealScalar(0))
310     Записывает в eival1 значение det / eival2
313 Если (numext::norm1(eival1-t.coeff(1,1)) < numext::norm1(eival2-t.coeff(1,1)))
314   Возвращает normt * eival1
315 Иначе
316   Возвращает normt * eival2
```

<a id="sym-1796201"></a>

## Eigen::ComplexSchur::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 322 · function

```
ComplexSchur<MatrixType> & Eigen::ComplexSchur::compute(const EigenBase<InputType> & matrix,bool computeU)
```

Границы Ctags · строки 322–340

```
324 Записывает в m_matUisUptodate значение false
325 Вызывает eigen_assert(matrix.cols() == matrix.rows())
327 Если (matrix.cols() == 1)
329   Записывает в m_matT значение matrix.derived().template cast<ComplexScalar>()
330   Если (computeU)
330     Записывает в m_matU значение ComplexMatrixType::Identity(1,1)
331   Записывает в m_info значение Success
332   Записывает в m_isInitialized значение true
333   Записывает в m_matUisUptodate значение computeU
334   Возвращает *this
337 Вызывает internal::complex_schur_reduce_to_hessenberg<MatrixType, NumTraits<Scalar>::IsComplex>::run(*this, matrix.derived(), computeU)
338 Вызывает computeFromHessenberg(m_matT, m_matU, computeU)
339 Возвращает *this
```

<a id="sym-1796202"></a>

## Eigen::ComplexSchur::computeFromHessenberg

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 344 · function

```
ComplexSchur<MatrixType> & Eigen::ComplexSchur::computeFromHessenberg(const HessMatrixType & matrixH,const OrthMatrixType & matrixQ,bool computeU)
```

Границы Ctags · строки 344–351

```
346 Записывает в m_matT значение matrixH
347 Если (computeU)
348   Записывает в m_matU значение matrixQ
349 Вызывает reduceToTriangularForm(computeU)
350 Возвращает *this
```

<a id="sym-1796203"></a>

## Eigen::internal::complex_schur_reduce_to_hessenberg::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 359 · function

```
void Eigen::internal::complex_schur_reduce_to_hessenberg::run(ComplexSchur<MatrixType> & _this,const MatrixType & matrix,bool computeU)
```

AST · строки 359–364

```
361 Вызывает _this.m_hess.compute(matrix)
362 Записывает в _this.m_matT значение _this.m_hess.matrixH()
363 Если (computeU)
363   Записывает в _this.m_matU значение _this.m_hess.matrixQ()
```

<a id="sym-1796204"></a>

## Eigen::internal::complex_schur_reduce_to_hessenberg::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 370 · function

```
void Eigen::internal::complex_schur_reduce_to_hessenberg::run(ComplexSchur<MatrixType> & _this,const MatrixType & matrix,bool computeU)
```

AST · строки 370–383

```
372 Операция — typedef typename ComplexSchur<MatrixType>::ComplexScalar ComplexScalar;
375 Вызывает _this.m_hess.compute(matrix)
376 Записывает в _this.m_matT значение _this.m_hess.matrixH().template cast<ComplexScalar>()
377 Если (computeU)
380   Объявляет — MatrixType Q = _this.m_hess.matrixQ();
381   Записывает в _this.m_matU значение Q.template cast<ComplexScalar>()
```

<a id="sym-1796205"></a>

## Eigen::ComplexSchur::reduceToTriangularForm

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/ComplexSchur.h, строка 390 · function

```
void Eigen::ComplexSchur::reduceToTriangularForm(bool computeU)
```

AST · строки 390–458

```
392 Объявляет — Index maxIters = m_maxIters;
393 Если (maxIters == -1)
394   Записывает в maxIters значение m_maxIterationsPerRow * m_matT.rows()
400 Объявляет — Index iu = m_matT.cols() - 1;
401 Объявляет — Index il;
402 Объявляет — Index iter = 0;
403 Объявляет — Index totalIter = 0;
405 Цикл с условием — while(true)
408   Цикл с условием — while(iu > 0)
410     Если (!subdiagonalEntryIsNeglegible(iu-1))
410       Выходит из ближайшего цикла или switch — break;
411     Записывает в iter значение 0
412     Операция — --iu
416   Если (iu==0)
416     Выходит из ближайшего цикла или switch — break;
419   Операция — iter++
420   Операция — totalIter++
421   Если (totalIter > maxIters)
421     Выходит из ближайшего цикла или switch — break;
424   Записывает в il значение iu-1
425   Цикл с условием — while(il > 0 && !subdiagonalEntryIsNeglegible(il-1))
427     Операция — --il
434   Объявляет — ComplexScalar shift = computeShift(iu, iter);
435   Объявляет — JacobiRotation<ComplexScalar> rot;
436   Вызывает rot.makeGivens(m_matT.coeff(il,il) - shift, m_matT.coeff(il+1,il))
437   Вызывает m_matT.rightCols(m_matT.cols()-il).applyOnTheLeft(il, il+1, rot.adjoint())
438   Вызывает m_matT.topRows((std::min)(il+2,iu)+1).applyOnTheRight(il, il+1, rot)
439   Если (computeU)
439     Вызывает m_matU.applyOnTheRight(il, il+1, rot)
441   Цикл — for(Index i=il+1 ; i<iu ; i++)
443     Вызывает rot.makeGivens(m_matT.coeffRef(i,i-1), m_matT.coeffRef(i+1,i-1), &m_matT.coeffRef(i,i-1))
444     Записывает в m_matT.coeffRef(i+1,i-1) значение ComplexScalar(0)
445     Вызывает m_matT.rightCols(m_matT.cols()-i).applyOnTheLeft(i, i+1, rot.adjoint())
446     Вызывает m_matT.topRows((std::min)(i+2,iu)+1).applyOnTheRight(i, i+1, rot)
447     Если (computeU)
447       Вызывает m_matU.applyOnTheRight(i, i+1, rot)
451 Если (totalIter <= maxIters)
452   Записывает в m_info значение Success
453 Иначе
454   Записывает в m_info значение NoConvergence
456 Записывает в m_isInitialized значение true
457 Записывает в m_matUisUptodate значение computeU
```

<a id="sym-1796206"></a>

## Eigen::EigenSolver::EigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 113 · function

```
Eigen::EigenSolver::EigenSolver()
```

AST · строки 113–113

```
113 Инициализирует — : m_eivec(), m_eivalues(), m_isInitialized(false), m_eigenvectorsOk(false), m_realSchur(), m_matT(), m_tmp()
113 Пустое тело функции.
```

<a id="sym-1796207"></a>

## Eigen::EigenSolver::EigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 121 · function

```
Eigen::EigenSolver::EigenSolver(Index size)
```

AST · строки 121–129

```
122 Инициализирует — : m_eivec(size, size), m_eivalues(size), m_isInitialized(false), m_eigenvectorsOk(false), m_realSchur(size), m_matT(size, size), m_tmp(size)
129 Пустое тело функции.
```

<a id="sym-1796208"></a>

## Eigen::EigenSolver::EigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 147 · function

```
Eigen::EigenSolver::EigenSolver(const EigenBase<InputType> & matrix,bool computeEigenvectors=true)
```

AST · строки 147–157

```
148 Инициализирует — : m_eivec(matrix.rows(), matrix.cols()), m_eivalues(matrix.cols()), m_isInitialized(false), m_eigenvectorsOk(false), m_realSchur(matrix.cols()), m_matT(matrix.rows(), matrix.cols()), m_tmp(matrix.cols())
156 Вызывает compute(matrix.derived(), computeEigenvectors)
```

<a id="sym-1796209"></a>

## Eigen::EigenSolver::eigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 179 · prototype

```
EigenvectorsType Eigen::EigenSolver::eigenvectors() const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796220)

Комментарий исходника

```
\brief Returns the eigenvectors of given matrix. 

\returns  %Matrix whose columns are the (possibly complex) eigenvectors.

\pre Either the constructor 
EigenSolver(const MatrixType&,bool) or the member function
compute(const MatrixType&, bool) has been called before, and
\p computeEigenvectors was set to true (the default).

Column \f$ k \f$ of the returned matrix is an eigenvector corresponding
to eigenvalue number \f$ k \f$ as returned by eigenvalues().  The
eigenvectors are normalized to have (Euclidean) norm equal to one. The
matrix returned by this function is the matrix \f$ V \f$ in the
eigendecomposition \f$ A = V D V^{-1} \f$, if it exists.

Example: \include EigenSolver_eigenvectors.cpp
Output: \verbinclude EigenSolver_eigenvectors.out

\sa eigenvalues(), pseudoEigenvectors()
```

<a id="sym-1796210"></a>

## Eigen::EigenSolver::pseudoEigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 199 · function

```
const MatrixType & Eigen::EigenSolver::pseudoEigenvectors() const
```

Границы Ctags · строки 199–204

```
201 Вызывает eigen_assert(m_isInitialized && "EigenSolver is not initialized.")
202 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
203 Возвращает m_eivec
```

<a id="sym-1796211"></a>

## Eigen::EigenSolver::pseudoEigenvalueMatrix

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 224 · prototype

```
MatrixType Eigen::EigenSolver::pseudoEigenvalueMatrix() const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796219)

Комментарий исходника

```
\brief Returns the block-diagonal matrix in the pseudo-eigendecomposition.

\returns  A block-diagonal matrix.

\pre Either the constructor 
EigenSolver(const MatrixType&,bool) or the member function
compute(const MatrixType&, bool) has been called before.

The matrix \f$ D \f$ returned by this function is real and
block-diagonal. The blocks on the diagonal are either 1-by-1 or 2-by-2
blocks of the form
\f$ \begin{bmatrix} u & v \\ -v & u \end{bmatrix} \f$.
These blocks are not sorted in any particular order.
The matrix \f$ D \f$ and the matrix \f$ V \f$ returned by
pseudoEigenvectors() satisfy \f$ AV = VD \f$.

\sa pseudoEigenvectors() for an example, eigenvalues()
```

<a id="sym-1796212"></a>

## Eigen::EigenSolver::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 244 · function

```
const EigenvalueType & Eigen::EigenSolver::eigenvalues() const
```

Границы Ctags · строки 244–248

```
246 Вызывает eigen_assert(m_isInitialized && "EigenSolver is not initialized.")
247 Возвращает m_eivalues
```

<a id="sym-1796213"></a>

## Eigen::EigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 278 · prototype

```
EigenSolver & Eigen::EigenSolver::compute(const EigenBase<InputType> & matrix,bool computeEigenvectors=true)
```

Комментарий исходника

```
\brief Computes eigendecomposition of given matrix. 

\param[in]  matrix  Square matrix whose eigendecomposition is to be computed.
\param[in]  computeEigenvectors  If true, both the eigenvectors and the
   eigenvalues are computed; if false, only the eigenvalues are
   computed. 
\returns    Reference to \c *this

This function computes the eigenvalues of the real matrix \p matrix.
The eigenvalues() function can be used to retrieve them.  If 
\p computeEigenvectors is true, then the eigenvectors are also computed
and can be retrieved by calling eigenvectors().

The matrix is first reduced to real Schur form using the RealSchur
class. The Schur decomposition is then used to compute the eigenvalues
and eigenvectors.

The cost of the computation is dominated by the cost of the
Schur decomposition, which is very approximately \f$ 25n^3 \f$
(where \f$ n \f$ is the size of the matrix) if \p computeEigenvectors 
is true, and \f$ 10n^3 \f$ if \p computeEigenvectors is false.

This method reuses of the allocated data in the EigenSolver object.

Example: \include EigenSolver_compute.cpp
Output: \verbinclude EigenSolver_compute.out
```

<a id="sym-1796214"></a>

## Eigen::EigenSolver::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 281 · function

```
ComputationInfo Eigen::EigenSolver::info() const
```

AST · строки 281–285

```
283 Вызывает eigen_assert(m_isInitialized && "EigenSolver is not initialized.")
284 Возвращает m_info
```

<a id="sym-1796215"></a>

## Eigen::EigenSolver::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 288 · function

```
EigenSolver & Eigen::EigenSolver::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 288–292

```
290 Вызывает m_realSchur.setMaxIterations(maxIters)
291 Возвращает *this
```

<a id="sym-1796216"></a>

## Eigen::EigenSolver::getMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 295 · function

```
Index Eigen::EigenSolver::getMaxIterations()
```

Возвращает результат m_realSchur.getMaxIterations без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает m_realSchur.getMaxIterations()
```

<a id="sym-1796217"></a>

## Eigen::EigenSolver::doComputeEigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 301 · prototype

```
void Eigen::EigenSolver::doComputeEigenvectors()
```

[Разбор связанной реализации](symbols-1797.md#sym-1796222)

<a id="sym-1796218"></a>

## Eigen::EigenSolver::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 305 · function

```
void Eigen::EigenSolver::check_template_parameters()
```

AST · строки 305–309

```
307 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
308 Вызывает EIGEN_STATIC_ASSERT(!NumTraits<Scalar>::IsComplex, NUMERIC_TYPE_MUST_BE_REAL)
```

<a id="sym-1796219"></a>

## Eigen::EigenSolver::pseudoEigenvalueMatrix

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 324 · function

```
MatrixType Eigen::EigenSolver::pseudoEigenvalueMatrix() const
```

AST · строки 324–342

```
326 Вызывает eigen_assert(m_isInitialized && "EigenSolver is not initialized.")
327 Объявляет — const RealScalar precision = RealScalar(2)*NumTraits<RealScalar>::epsilon();
328 Объявляет — Index n = m_eivalues.rows();
329 Объявляет — MatrixType matD = MatrixType::Zero(n,n);
330 Цикл — for (Index i=0; i<n; ++i)
332   Если (internal::isMuchSmallerThan(numext::imag(m_eivalues.coeff(i)), numext::real(m_eivalues.coeff(i)), precision))
333     Записывает в matD.coeffRef(i,i) значение numext::real(m_eivalues.coeff(i))
334   Иначе
336     Операция — matD.template block<2,2>(i,i) << numext::real(m_eivalues.coeff(i)), numext::imag(m_eivalues.coeff(i)), -numext::imag(m_eivalues.coeff(i)), numext::real(m_eivalues.coeff(i))
338     Операция — ++i
341 Возвращает matD
```

<a id="sym-1796220"></a>

## Eigen::EigenSolver::eigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 345 · function

```
EigenSolver<MatrixType>::EigenvectorsType Eigen::EigenSolver::eigenvectors() const
```

AST · строки 345–374

```
347 Вызывает eigen_assert(m_isInitialized && "EigenSolver is not initialized.")
348 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
349 Объявляет — const RealScalar precision = RealScalar(2)*NumTraits<RealScalar>::epsilon();
350 Объявляет — Index n = m_eivec.cols();
351 Объявляет — EigenvectorsType matV(n,n);
352 Цикл — for (Index j=0; j<n; ++j)
354   Если (internal::isMuchSmallerThan(numext::imag(m_eivalues.coeff(j)), numext::real(m_eivalues.coeff(j)), precision) || j+1==n)
357     Записывает в matV.col(j) значение m_eivec.col(j).template cast<ComplexScalar>()
358     Вызывает matV.col(j).normalize()
360   Иначе
363     Цикл — for (Index i=0; i<n; ++i)
365       Записывает в matV.coeffRef(i,j) значение ComplexScalar(m_eivec.coeff(i,j), m_eivec.coeff(i,j+1))
366       Записывает в matV.coeffRef(i,j+1) значение ComplexScalar(m_eivec.coeff(i,j), -m_eivec.coeff(i,j+1))
368     Вызывает matV.col(j).normalize()
369     Вызывает matV.col(j+1).normalize()
370     Операция — ++j
373 Возвращает matV
```

<a id="sym-1796221"></a>

## Eigen::EigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 379 · function

```
EigenSolver<MatrixType> & Eigen::EigenSolver::compute(const EigenBase<InputType> & matrix,bool computeEigenvectors)
```

AST · строки 379–454

```
381 Вызывает check_template_parameters()
383 Объявляет — using std::sqrt;
384 Объявляет — using std::abs;
385 Объявляет — using numext::isfinite;
386 Вызывает eigen_assert(matrix.cols() == matrix.rows())
389 Вызывает m_realSchur.compute(matrix.derived(), computeEigenvectors)
391 Записывает в m_info значение m_realSchur.info()
393 Если (m_info == Success)
395   Записывает в m_matT значение m_realSchur.matrixT()
396   Если (computeEigenvectors)
397     Записывает в m_eivec значение m_realSchur.matrixU()
400   Вызывает m_eivalues.resize(matrix.cols())
401   Объявляет — Index i = 0;
402   Цикл с условием — while (i < matrix.cols())
404     Если (i == matrix.cols() - 1 || m_matT.coeff(i+1, i) == Scalar(0))
406       Записывает в m_eivalues.coeffRef(i) значение m_matT.coeff(i, i)
407       Если (!(isfinite)(m_eivalues.coeffRef(i)))
409         Записывает в m_isInitialized значение true
410         Записывает в m_eigenvectorsOk значение false
411         Записывает в m_info значение NumericalIssue
412         Возвращает *this
414       Операция — ++i
416     Иначе
418       Объявляет — Scalar p = Scalar(0.5) * (m_matT.coeff(i, i) - m_matT.coeff(i+1, i+1));
419       Объявляет — Scalar z;
423       Объявляет — Scalar t0 = m_matT.coeff(i+1, i);
424       Объявляет — Scalar t1 = m_matT.coeff(i, i+1);
425       Объявляет — Scalar maxval = numext::maxi<Scalar>(abs(p),numext::maxi<Scalar>(abs(t0),abs(t1)));
426       Обновляет t0 операцией /= с maxval
427       Обновляет t1 операцией /= с maxval
428       Объявляет — Scalar p0 = p/maxval;
429       Записывает в z значение maxval * sqrt(abs(p0 * p0 + t0 * t1))
432       Записывает в m_eivalues.coeffRef(i) значение ComplexScalar(m_matT.coeff(i+1, i+1) + p, z)
433       Записывает в m_eivalues.coeffRef(i+1) значение ComplexScalar(m_matT.coeff(i+1, i+1) + p, -z)
434       Если (!((isfinite)(m_eivalues.coeffRef(i)) && (isfinite)(m_eivalues.coeffRef(i+1))))
436         Записывает в m_isInitialized значение true
437         Записывает в m_eigenvectorsOk значение false
438         Записывает в m_info значение NumericalIssue
439         Возвращает *this
441       Обновляет i операцией += с 2
446   Если (computeEigenvectors)
447     Вызывает doComputeEigenvectors()
450 Записывает в m_isInitialized значение true
451 Записывает в m_eigenvectorsOk значение computeEigenvectors
453 Возвращает *this
```

<a id="sym-1796222"></a>

## Eigen::EigenSolver::doComputeEigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/EigenSolver.h, строка 458 · function

```
void Eigen::EigenSolver::doComputeEigenvectors()
```

AST · строки 458–618

```
460 Объявляет — using std::abs;
461 Объявляет — const Index size = m_eivec.cols();
462 Объявляет — const Scalar eps = NumTraits<Scalar>::epsilon();
465 Объявляет — Scalar norm(0);
466 Цикл — for (Index j = 0; j < size; ++j)
468   Обновляет norm операцией += с m_matT.row(j).segment((std::max)(j-1,Index(0)), size-(std::max)(j-1,Index(0))).cwiseAbs().sum()
472 Если (norm == Scalar(0))
474   Завершает вызов без значения
477 Цикл — for (Index n = size-1; n >= 0; n--)
479   Объявляет — Scalar p = m_eivalues.coeff(n).real();
480   Объявляет — Scalar q = m_eivalues.coeff(n).imag();
483   Если (q == Scalar(0))
485     Объявляет — Scalar lastr(0), lastw(0);
486     Объявляет — Index l = n;
488     Записывает в m_matT.coeffRef(n,n) значение Scalar(1)
489     Цикл — for (Index i = n-1; i >= 0; i--)
491       Объявляет — Scalar w = m_matT.coeff(i,i) - p;
492       Объявляет — Scalar r = m_matT.row(i).segment(l,n-l+1).dot(m_matT.col(n).segment(l, n-l+1));
494       Если (m_eivalues.coeff(i).imag() < Scalar(0))
496         Записывает в lastw значение w
497         Записывает в lastr значение r
499       Иначе
501         Записывает в l значение i
502         Если (m_eivalues.coeff(i).imag() == Scalar(0))
504           Если (w != Scalar(0))
505             Записывает в m_matT.coeffRef(i,n) значение -r / w
506           Иначе
507             Записывает в m_matT.coeffRef(i,n) значение -r / (eps * norm)
509         Иначе
511           Объявляет — Scalar x = m_matT.coeff(i,i+1);
512           Объявляет — Scalar y = m_matT.coeff(i+1,i);
513           Объявляет — Scalar denom = (m_eivalues.coeff(i).real() - p) * (m_eivalues.coeff(i).real() - p) + m_eivalues.coeff(i).imag() * m_eivalues.coeff(i).imag();
514           Объявляет — Scalar t = (x * lastr - lastw * r) / denom;
515           Записывает в m_matT.coeffRef(i,n) значение t
516           Если (abs(x) > abs(lastw))
517             Записывает в m_matT.coeffRef(i+1,n) значение (-r - w * t) / x
518           Иначе
519             Записывает в m_matT.coeffRef(i+1,n) значение (-lastr - y * t) / lastw
523         Объявляет — Scalar t = abs(m_matT.coeff(i,n));
524         Если ((eps * t) * t > Scalar(1))
525           Обновляет m_matT.col(n).tail(size-i) операцией /= с t
529   Иначе
529     Если (q < Scalar(0) && n > 0)
531       Объявляет — Scalar lastra(0), lastsa(0), lastw(0);
532       Объявляет — Index l = n-1;
535       Если (abs(m_matT.coeff(n,n-1)) > abs(m_matT.coeff(n-1,n)))
537         Записывает в m_matT.coeffRef(n-1,n-1) значение q / m_matT.coeff(n,n-1)
538         Записывает в m_matT.coeffRef(n-1,n) значение -(m_matT.coeff(n,n) - p) / m_matT.coeff(n,n-1)
540       Иначе
542         Объявляет — ComplexScalar cc = ComplexScalar(Scalar(0),-m_matT.coeff(n-1,n)) / ComplexScalar(m_matT.coeff(n-1,n-1)-p,q);
543         Записывает в m_matT.coeffRef(n-1,n-1) значение numext::real(cc)
544         Записывает в m_matT.coeffRef(n-1,n) значение numext::imag(cc)
546       Записывает в m_matT.coeffRef(n,n-1) значение Scalar(0)
547       Записывает в m_matT.coeffRef(n,n) значение Scalar(1)
548       Цикл — for (Index i = n-2; i >= 0; i--)
550         Объявляет — Scalar ra = m_matT.row(i).segment(l, n-l+1).dot(m_matT.col(n-1).segment(l, n-l+1));
551         Объявляет — Scalar sa = m_matT.row(i).segment(l, n-l+1).dot(m_matT.col(n).segment(l, n-l+1));
552         Объявляет — Scalar w = m_matT.coeff(i,i) - p;
554         Если (m_eivalues.coeff(i).imag() < Scalar(0))
556           Записывает в lastw значение w
557           Записывает в lastra значение ra
558           Записывает в lastsa значение sa
560         Иначе
562           Записывает в l значение i
563           Если (m_eivalues.coeff(i).imag() == RealScalar(0))
565             Объявляет — ComplexScalar cc = ComplexScalar(-ra,-sa) / ComplexScalar(w,q);
566             Записывает в m_matT.coeffRef(i,n-1) значение numext::real(cc)
567             Записывает в m_matT.coeffRef(i,n) значение numext::imag(cc)
569           Иначе
572             Объявляет — Scalar x = m_matT.coeff(i,i+1);
573             Объявляет — Scalar y = m_matT.coeff(i+1,i);
574             Объявляет — Scalar vr = (m_eivalues.coeff(i).real() - p) * (m_eivalues.coeff(i).real() - p) + m_eivalues.coeff(i).imag() * m_eivalues.coeff(i).imag() - q * q;
575             Объявляет — Scalar vi = (m_eivalues.coeff(i).real() - p) * Scalar(2) * q;
576             Если ((vr == Scalar(0)) && (vi == Scalar(0)))
577               Записывает в vr значение eps * norm * (abs(w) + abs(q) + abs(x) + abs(y) + abs(lastw))
579             Объявляет — ComplexScalar cc = ComplexScalar(x*lastra-lastw*ra+q*sa,x*lastsa-lastw*sa-q*ra) / ComplexScalar(vr,vi);
580             Записывает в m_matT.coeffRef(i,n-1) значение numext::real(cc)
581             Записывает в m_matT.coeffRef(i,n) значение numext::imag(cc)
582             Если (abs(x) > (abs(lastw) + abs(q)))
584               Записывает в m_matT.coeffRef(i+1,n-1) значение (-ra - w * m_matT.coeff(i,n-1) + q * m_matT.coeff(i,n)) / x
585               Записывает в m_matT.coeffRef(i+1,n) значение (-sa - w * m_matT.coeff(i,n) - q * m_matT.coeff(i,n-1)) / x
587             Иначе
589               Записывает в cc значение ComplexScalar(-lastra-y*m_matT.coeff(i,n-1),-lastsa-y*m_matT.coeff(i,n)) / ComplexScalar(lastw,q)
590               Записывает в m_matT.coeffRef(i+1,n-1) значение numext::real(cc)
591               Записывает в m_matT.coeffRef(i+1,n) значение numext::imag(cc)
596           Объявляет — Scalar t = numext::maxi<Scalar>(abs(m_matT.coeff(i,n-1)),abs(m_matT.coeff(i,n)));
597           Если ((eps * t) * t > Scalar(1))
598             Обновляет m_matT.block(i, n-1, size-i, 2) операцией /= с t
604       Операция — n--
606     Иначе
608       Вызывает eigen_assert(0 && "Internal bug in EigenSolver (INF or NaN has not been detected)")
613 Цикл — for (Index j = size-1; j >= 0; j--)
615   Записывает в m_tmp.noalias() значение m_eivec.leftCols(j+1) * m_matT.col(j).segment(0, j+1)
616   Записывает в m_eivec.col(j) значение m_tmp
```

<a id="sym-1796223"></a>

## Eigen::GeneralizedEigenSolver::GeneralizedEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 118 · function

```
Eigen::GeneralizedEigenSolver::GeneralizedEigenSolver()
```

AST · строки 118–125

```
119 Инициализирует — : m_eivec(), m_alphas(), m_betas(), m_valuesOkay(false), m_vectorsOkay(false), m_realQZ()
125 Пустое тело функции.
```

<a id="sym-1796224"></a>

## Eigen::GeneralizedEigenSolver::GeneralizedEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 133 · function

```
Eigen::GeneralizedEigenSolver::GeneralizedEigenSolver(Index size)
```

AST · строки 133–141

```
134 Инициализирует — : m_eivec(size, size), m_alphas(size), m_betas(size), m_valuesOkay(false), m_vectorsOkay(false), m_realQZ(size), m_tmp(size)
141 Пустое тело функции.
```

<a id="sym-1796225"></a>

## Eigen::GeneralizedEigenSolver::GeneralizedEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 155 · function

```
Eigen::GeneralizedEigenSolver::GeneralizedEigenSolver(const MatrixType & A,const MatrixType & B,bool computeEigenvectors=true)
```

AST · строки 155–165

```
156 Инициализирует — : m_eivec(A.rows(), A.cols()), m_alphas(A.cols()), m_betas(A.cols()), m_valuesOkay(false), m_vectorsOkay(false), m_realQZ(A.cols()), m_tmp(A.cols())
164 Вызывает compute(A, B, computeEigenvectors)
```

<a id="sym-1796226"></a>

## Eigen::GeneralizedEigenSolver::eigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 179 · function

```
EigenvectorsType Eigen::GeneralizedEigenSolver::eigenvectors() const
```

AST · строки 179–182

```
180 Вызывает eigen_assert(m_vectorsOkay && "Eigenvectors for GeneralizedEigenSolver were not calculated.")
181 Возвращает m_eivec
```

<a id="sym-1796227"></a>

## Eigen::GeneralizedEigenSolver::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 202 · function

```
EigenvalueType Eigen::GeneralizedEigenSolver::eigenvalues() const
```

AST · строки 202–206

```
204 Вызывает eigen_assert(m_valuesOkay && "GeneralizedEigenSolver is not initialized.")
205 Возвращает EigenvalueType(m_alphas,m_betas)
```

<a id="sym-1796228"></a>

## Eigen::GeneralizedEigenSolver::alphas

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 213 · function

```
ComplexVectorType Eigen::GeneralizedEigenSolver::alphas() const
```

AST · строки 213–217

```
215 Вызывает eigen_assert(m_valuesOkay && "GeneralizedEigenSolver is not initialized.")
216 Возвращает m_alphas
```

<a id="sym-1796229"></a>

## Eigen::GeneralizedEigenSolver::betas

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 224 · function

```
VectorType Eigen::GeneralizedEigenSolver::betas() const
```

AST · строки 224–228

```
226 Вызывает eigen_assert(m_valuesOkay && "GeneralizedEigenSolver is not initialized.")
227 Возвращает m_betas
```

<a id="sym-1796230"></a>

## Eigen::GeneralizedEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 253 · prototype

```
GeneralizedEigenSolver & Eigen::GeneralizedEigenSolver::compute(const MatrixType & A,const MatrixType & B,bool computeEigenvectors=true)
```

Комментарий исходника

```
\brief Computes generalized eigendecomposition of given matrix.

\param[in]  A  Square matrix whose eigendecomposition is to be computed.
\param[in]  B  Square matrix whose eigendecomposition is to be computed.
\param[in]  computeEigenvectors  If true, both the eigenvectors and the
   eigenvalues are computed; if false, only the eigenvalues are
   computed. 
\returns    Reference to \c *this

This function computes the eigenvalues of the real matrix \p matrix.
The eigenvalues() function can be used to retrieve them.  If 
\p computeEigenvectors is true, then the eigenvectors are also computed
and can be retrieved by calling eigenvectors().

The matrix is first reduced to real generalized Schur form using the RealQZ
class. The generalized Schur decomposition is then used to compute the eigenvalues
and eigenvectors.

The cost of the computation is dominated by the cost of the
generalized Schur decomposition.

This method reuses of the allocated data in the GeneralizedEigenSolver object.
```

<a id="sym-1796231"></a>

## Eigen::GeneralizedEigenSolver::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 255 · function

```
ComputationInfo Eigen::GeneralizedEigenSolver::info() const
```

AST · строки 255–259

```
257 Вызывает eigen_assert(m_valuesOkay && "EigenSolver is not initialized.")
258 Возвращает m_realQZ.info()
```

<a id="sym-1796232"></a>

## Eigen::GeneralizedEigenSolver::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 263 · function

```
GeneralizedEigenSolver & Eigen::GeneralizedEigenSolver::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 263–267

```
265 Вызывает m_realQZ.setMaxIterations(maxIters)
266 Возвращает *this
```

<a id="sym-1796233"></a>

## Eigen::GeneralizedEigenSolver::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 271 · function

```
void Eigen::GeneralizedEigenSolver::check_template_parameters()
```

AST · строки 271–275

```
273 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
274 Вызывает EIGEN_STATIC_ASSERT(!NumTraits<Scalar>::IsComplex, NUMERIC_TYPE_MUST_BE_REAL)
```

<a id="sym-1796234"></a>

## Eigen::GeneralizedEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedEigenSolver.h, строка 287 · function

```
GeneralizedEigenSolver<MatrixType> & Eigen::GeneralizedEigenSolver::compute(const MatrixType & A,const MatrixType & B,bool computeEigenvectors)
```

AST · строки 287–414

```
289 Вызывает check_template_parameters()
291 Объявляет — using std::sqrt;
292 Объявляет — using std::abs;
293 Вызывает eigen_assert(A.cols() == A.rows() && B.cols() == A.rows() && B.cols() == B.rows())
294 Объявляет — Index size = A.cols();
295 Записывает в m_valuesOkay значение false
296 Записывает в m_vectorsOkay значение false
299 Вызывает m_realQZ.compute(A, B, computeEigenvectors)
300 Если (m_realQZ.info() == Success)
303   Вызывает m_alphas.resize(size)
304   Вызывает m_betas.resize(size)
305   Если (computeEigenvectors)
307     Вызывает m_eivec.resize(size,size)
308     Вызывает m_tmp.resize(size)
312   Объявляет — Map<VectorType> v(reinterpret_cast<Scalar*>(m_tmp.data()), size);
313   Объявляет — ComplexVectorType &cv = m_tmp;
314   Объявляет — const MatrixType &mS = m_realQZ.matrixS();
315   Объявляет — const MatrixType &mT = m_realQZ.matrixT();
317   Объявляет — Index i = 0;
318   Цикл с условием — while (i < size)
320     Если (i == size - 1 || mS.coeff(i+1, i) == Scalar(0))
323       Записывает в m_alphas.coeffRef(i) значение mS.diagonal().coeff(i)
324       Записывает в m_betas.coeffRef(i) значение mT.diagonal().coeff(i)
325       Если (computeEigenvectors)
327         Вызывает v.setConstant(Scalar(0.0))
328         Записывает в v.coeffRef(i) значение Scalar(1.0)
330         Если (abs(m_betas.coeffRef(i)) >= (std::numeric_limits<RealScalar>::min)())
333           Объявляет — const Scalar alpha = real(m_alphas.coeffRef(i));
334           Объявляет — const Scalar beta = m_betas.coeffRef(i);
335           Цикл — for (Index j = i-1; j >= 0; j--)
337             Объявляет — const Index st = j+1;
338             Объявляет — const Index sz = i-j;
339             Если (j > 0 && mS.coeff(j, j-1) != Scalar(0))
342               Объявляет — Matrix<Scalar, 2, 1> rhs = (alpha*mT.template block<2,Dynamic>(j-1,st,2,sz) - beta*mS.template block<2,Dynamic>(j-1,st,2,sz)) .lazyProduct( v.segment(st,sz) );
343               Объявляет — Matrix<Scalar, 2, 2> lhs = beta * mS.template block<2,2>(j-1,j-1) - alpha * mT.template block<2,2>(j-1,j-1);
344               Записывает в v.template segment<2>(j-1) значение lhs.partialPivLu().solve(rhs)
345               Операция — j--
347             Иначе
349               Записывает в v.coeffRef(j) значение -v.segment(st,sz).transpose().cwiseProduct(beta*mS.block(j,st,1,sz) - alpha*mT.block(j,st,1,sz)).sum() / (beta*mS.coeffRef(j,j) - alpha*mT.coeffRef(j,j))
353         Записывает в m_eivec.col(i).real().noalias() значение m_realQZ.matrixZ().transpose() * v
354         Вызывает m_eivec.col(i).real().normalize()
355         Вызывает m_eivec.col(i).imag().setConstant(0)
357       Операция — ++i
359     Иначе
366       Объявляет — RealScalar a = mT.diagonal().coeff(i), b = mT.diagonal().coeff(i+1);
368       Объявляет — const RealScalar beta = m_betas.coeffRef(i) = m_betas.coeffRef(i+1) = a*b;
371       Объявляет — Matrix<RealScalar,2,2> S2 = mS.template block<2,2>(i,i) * Matrix<Scalar,2,1>(b,a).asDiagonal();
373       Объявляет — Scalar p = Scalar(0.5) * (S2.coeff(0,0) - S2.coeff(1,1));
374       Объявляет — Scalar z = sqrt(abs(p * p + S2.coeff(1,0) * S2.coeff(0,1)));
375       Объявляет — const ComplexScalar alpha = ComplexScalar(S2.coeff(1,1) + p, (beta > 0) ? z : -z);
376       Записывает в m_alphas.coeffRef(i) значение conj(alpha)
377       Записывает в m_alphas.coeffRef(i+1) значение alpha
379       Если (computeEigenvectors)
381         Вызывает cv.setZero()
382         Записывает в cv.coeffRef(i+1) значение Scalar(1.0)
384         Записывает в cv.coeffRef(i) значение -(static_cast<Scalar>(beta*mS.coeffRef(i,i+1)) - alpha*mT.coeffRef(i,i+1)) / (static_cast<Scalar>(beta*mS.coeffRef(i,i)) - alpha*mT.coeffRef(i,i))
386         Цикл — for (Index j = i-1; j >= 0; j--)
388           Объявляет — const Index st = j+1;
389           Объявляет — const Index sz = i+1-j;
390           Если (j > 0 && mS.coeff(j, j-1) != Scalar(0))
393             Объявляет — Matrix<ComplexScalar, 2, 1> rhs = (alpha*mT.template block<2,Dynamic>(j-1,st,2,sz) - beta*mS.template block<2,Dynamic>(j-1,st,2,sz)) .lazyProduct( cv.segment(st,sz) );
394             Объявляет — Matrix<ComplexScalar, 2, 2> lhs = beta * mS.template block<2,2>(j-1,j-1) - alpha * mT.template block<2,2>(j-1,j-1);
395             Записывает в cv.template segment<2>(j-1) значение lhs.partialPivLu().solve(rhs)
396             Операция — j--
397           Иначе
398             Записывает в cv.coeffRef(j) значение cv.segment(st,sz).transpose().cwiseProduct(beta*mS.block(j,st,1,sz) - alpha*mT.block(j,st,1,sz)).sum() / (alpha*mT.coeffRef(j,j) - static_cast<Scalar>(beta*mS.coeffRef(j,j)))
402         Записывает в m_eivec.col(i+1).noalias() значение (m_realQZ.matrixZ().transpose() * cv)
403         Вызывает m_eivec.col(i+1).normalize()
404         Записывает в m_eivec.col(i) значение m_eivec.col(i+1).conjugate()
406       Обновляет i операцией += с 2
410   Записывает в m_valuesOkay значение true
411   Записывает в m_vectorsOkay значение computeEigenvectors
413 Возвращает *this
```

<a id="sym-1796235"></a>

## Eigen::GeneralizedSelfAdjointEigenSolver::GeneralizedSelfAdjointEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedSelfAdjointEigenSolver.h, строка 62 · function

```
Eigen::GeneralizedSelfAdjointEigenSolver::GeneralizedSelfAdjointEigenSolver()
```

AST · строки 62–62

```
62 Инициализирует — : Base()
62 Пустое тело функции.
```

<a id="sym-1796236"></a>

## Eigen::GeneralizedSelfAdjointEigenSolver::GeneralizedSelfAdjointEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedSelfAdjointEigenSolver.h, строка 76 · function

```
Eigen::GeneralizedSelfAdjointEigenSolver::GeneralizedSelfAdjointEigenSolver(Index size)
```

AST · строки 76–78

```
77 Инициализирует — : Base(size)
78 Пустое тело функции.
```

<a id="sym-1796237"></a>

## Eigen::GeneralizedSelfAdjointEigenSolver::GeneralizedSelfAdjointEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedSelfAdjointEigenSolver.h, строка 106 · function

```
Eigen::GeneralizedSelfAdjointEigenSolver::GeneralizedSelfAdjointEigenSolver(const MatrixType & matA,const MatrixType & matB,int options=ComputeEigenvectors|Ax_lBx)
```

AST · строки 106–111

```
108 Инициализирует — : Base(matA.cols())
110 Вызывает compute(matA, matB, options)
```

<a id="sym-1796238"></a>

## Eigen::GeneralizedSelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedSelfAdjointEigenSolver.h, строка 153 · prototype

```
GeneralizedSelfAdjointEigenSolver & Eigen::GeneralizedSelfAdjointEigenSolver::compute(const MatrixType & matA,const MatrixType & matB,int options=ComputeEigenvectors|Ax_lBx)
```

Комментарий исходника

```
\brief Computes generalized eigendecomposition of given matrix pencil.

\param[in]  matA  Selfadjoint matrix in matrix pencil.
                  Only the lower triangular part of the matrix is referenced.
\param[in]  matB  Positive-definite matrix in matrix pencil.
                  Only the lower triangular part of the matrix is referenced.
\param[in]  options A or-ed set of flags {#ComputeEigenvectors,#EigenvaluesOnly} | {#Ax_lBx,#ABx_lx,#BAx_lx}.
                    Default is #ComputeEigenvectors|#Ax_lBx.

\returns    Reference to \c *this

According to \p options, this function computes eigenvalues and (if requested)
the eigenvectors of one of the following three generalized eigenproblems:
- \c Ax_lBx: \f$ Ax = \lambda B x \f$
- \c ABx_lx: \f$ ABx = \lambda x \f$
- \c BAx_lx: \f$ BAx = \lambda x \f$
with \a matA the selfadjoint matrix \f$ A \f$ and \a matB the positive definite
matrix \f$ B \f$.
In addition, each eigenvector \f$ x \f$ satisfies the property \f$ x^* B x = 1 \f$.

The eigenvalues() function can be used to retrieve
the eigenvalues. If \p options contains ComputeEigenvectors, then the
eigenvectors are also computed and can be retrieved by calling
eigenvectors().

The implementation uses LLT to compute the Cholesky decomposition
\f$ B = LL^* \f$ and computes the classical eigendecomposition
of the selfadjoint matrix \f$ L^{-1} A (L^*)^{-1} \f$ if \p options contains Ax_lBx
and of \f$ L^{*} A L \f$ otherwise. This solves the
generalized eigenproblem, because any solution of the generalized
eigenproblem \f$ Ax = \lambda B x \f$ corresponds to a solution
\f$ L^{-1} A (L^*)^{-1} (L^* x) = \lambda (L^* x) \f$ of the
eigenproblem for \f$ L^{-1} A (L^*)^{-1} \f$. Similar statements
can be made for the two other variants.

Example: \include SelfAdjointEigenSolver_compute_MatrixType2.cpp
Output: \verbinclude SelfAdjointEigenSolver_compute_MatrixType2.out

\sa GeneralizedSelfAdjointEigenSolver(const MatrixType&, const MatrixType&, int)
```

<a id="sym-1796239"></a>

## Eigen::GeneralizedSelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/GeneralizedSelfAdjointEigenSolver.h, строка 163 · function

```
GeneralizedSelfAdjointEigenSolver<MatrixType> & Eigen::GeneralizedSelfAdjointEigenSolver::compute(const MatrixType & matA,const MatrixType & matB,int options)
```

AST · строки 163–222

```
165 Вызывает eigen_assert(matA.cols()==matA.rows() && matB.rows()==matA.rows() && matB.cols()==matB.rows())
166 Вызывает eigen_assert((options&~(EigVecMask|GenEigMask))==0 && (options&EigVecMask)!=EigVecMask && ((options&GenEigMask)==0 || (options&GenEigMask)==Ax_lBx || (options&GenEigMask)==ABx_lx || (options&GenEigMask)==BAx_lx) && "invalid option parameter")
172 Объявляет — bool computeEigVecs = ((options&EigVecMask)==0) || ((options&EigVecMask)==ComputeEigenvectors);
175 Объявляет — LLT<MatrixType> cholB(matB);
177 Объявляет — int type = (options&GenEigMask);
178 Если (type==0)
179   Записывает в type значение Ax_lBx
181 Если (type==Ax_lBx)
184   Объявляет — MatrixType matC = matA.template selfadjointView<Lower>();
185   Вызывает cholB.matrixL().template solveInPlace<OnTheLeft>(matC)
186   Вызывает cholB.matrixU().template solveInPlace<OnTheRight>(matC)
188   Вызывает Base::compute(matC, computeEigVecs ? ComputeEigenvectors : EigenvaluesOnly )
191   Если (computeEigVecs)
192     Вызывает cholB.matrixU().solveInPlace(Base::m_eivec)
194 Иначе
194   Если (type==ABx_lx)
197     Объявляет — MatrixType matC = matA.template selfadjointView<Lower>();
198     Записывает в matC значение matC * cholB.matrixL()
199     Записывает в matC значение cholB.matrixU() * matC
201     Вызывает Base::compute(matC, computeEigVecs ? ComputeEigenvectors : EigenvaluesOnly)
204     Если (computeEigVecs)
205       Вызывает cholB.matrixU().solveInPlace(Base::m_eivec)
207   Иначе
207     Если (type==BAx_lx)
210       Объявляет — MatrixType matC = matA.template selfadjointView<Lower>();
211       Записывает в matC значение matC * cholB.matrixL()
212       Записывает в matC значение cholB.matrixU() * matC
214       Вызывает Base::compute(matC, computeEigVecs ? ComputeEigenvectors : EigenvaluesOnly)
217       Если (computeEigVecs)
218         Записывает в Base::m_eivec значение cholB.matrixL() * Base::m_eivec
221 Возвращает *this
```

<a id="sym-1796240"></a>

## Eigen::HessenbergDecomposition::HessenbergDecomposition

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 100 · function

```
Eigen::HessenbergDecomposition::HessenbergDecomposition(Index size=Size==Dynamic?2:Size)
```

AST · строки 100–107

```
101 Инициализирует — : m_matrix(size,size), m_temp(size), m_isInitialized(false)
105 Если (size>1)
106   Вызывает m_hCoeffs.resize(size-1)
```

<a id="sym-1796241"></a>

## Eigen::HessenbergDecomposition::HessenbergDecomposition

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 119 · function

```
Eigen::HessenbergDecomposition::HessenbergDecomposition(const EigenBase<InputType> & matrix)
```

AST · строки 119–132

```
120 Инициализирует — : m_matrix(matrix.derived()), m_temp(matrix.rows()), m_isInitialized(false)
124 Если (matrix.rows()<2)
126   Записывает в m_isInitialized значение true
127   Завершает вызов без значения
129 Вызывает m_hCoeffs.resize(matrix.rows()-1,1)
130 Вызывает _compute(m_matrix, m_hCoeffs, m_temp)
131 Записывает в m_isInitialized значение true
```

<a id="sym-1796242"></a>

## Eigen::HessenbergDecomposition::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 152 · function

```
HessenbergDecomposition & Eigen::HessenbergDecomposition::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 152–164

```
154 Записывает в m_matrix значение matrix.derived()
155 Если (matrix.rows()<2)
157   Записывает в m_isInitialized значение true
158   Возвращает *this
160 Вызывает m_hCoeffs.resize(matrix.rows()-1,1)
161 Вызывает _compute(m_matrix, m_hCoeffs, m_temp)
162 Записывает в m_isInitialized значение true
163 Возвращает *this
```

<a id="sym-1796243"></a>

## Eigen::HessenbergDecomposition::householderCoefficients

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 179 · function

```
const CoeffVectorType & Eigen::HessenbergDecomposition::householderCoefficients() const
```

Границы Ctags · строки 179–183

```
181 Вызывает eigen_assert(m_isInitialized && "HessenbergDecomposition is not initialized.")
182 Возвращает m_hCoeffs
```

<a id="sym-1796244"></a>

## Eigen::HessenbergDecomposition::packedMatrix

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 214 · function

```
const MatrixType & Eigen::HessenbergDecomposition::packedMatrix() const
```

Границы Ctags · строки 214–218

```
216 Вызывает eigen_assert(m_isInitialized && "HessenbergDecomposition is not initialized.")
217 Возвращает m_matrix
```

<a id="sym-1796245"></a>

## Eigen::HessenbergDecomposition::matrixQ

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 234 · function

```
HouseholderSequenceType Eigen::HessenbergDecomposition::matrixQ() const
```

AST · строки 234–240

```
236 Вызывает eigen_assert(m_isInitialized && "HessenbergDecomposition is not initialized.")
237 Возвращает HouseholderSequenceType(m_matrix, m_hCoeffs.conjugate()) .setLength(m_matrix.rows() - 1) .setShift(1)
```

<a id="sym-1796246"></a>

## Eigen::HessenbergDecomposition::matrixH

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 262 · function

```
MatrixHReturnType Eigen::HessenbergDecomposition::matrixH() const
```

AST · строки 262–266

```
264 Вызывает eigen_assert(m_isInitialized && "HessenbergDecomposition is not initialized.")
265 Возвращает MatrixHReturnType(*this)
```

<a id="sym-1796247"></a>

## Eigen::HessenbergDecomposition::_compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 272 · prototype

```
void Eigen::HessenbergDecomposition::_compute(MatrixType & matA,CoeffVectorType & hCoeffs,VectorType & temp)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796248)

<a id="sym-1796248"></a>

## Eigen::HessenbergDecomposition::_compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 294 · function

```
void Eigen::HessenbergDecomposition::_compute(MatrixType & matA,CoeffVectorType & hCoeffs,VectorType & temp)
```

AST · строки 294–320

```
296 Вызывает eigen_assert(matA.rows()==matA.cols())
297 Объявляет — Index n = matA.rows();
298 Вызывает temp.resize(n)
299 Цикл — for (Index i = 0; i<n-1; ++i)
302   Объявляет — Index remainingSize = n-i-1;
303   Объявляет — RealScalar beta;
304   Объявляет — Scalar h;
305   Вызывает matA.col(i).tail(remainingSize).makeHouseholderInPlace(h, beta)
306   Записывает в matA.col(i).coeffRef(i+1) значение beta
307   Записывает в hCoeffs.coeffRef(i) значение h
313   Вызывает matA.bottomRightCorner(remainingSize, remainingSize) .applyHouseholderOnTheLeft(matA.col(i).tail(remainingSize-1), h, &temp.coeffRef(0))
317   Вызывает matA.rightCols(remainingSize) .applyHouseholderOnTheRight(matA.col(i).tail(remainingSize-1), numext::conj(h), &temp.coeffRef(0))
```

<a id="sym-1796249"></a>

## Eigen::internal::HessenbergDecompositionMatrixHReturnType::HessenbergDecompositionMatrixHReturnType

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 347 · function

```
Eigen::internal::HessenbergDecompositionMatrixHReturnType::HessenbergDecompositionMatrixHReturnType(const HessenbergDecomposition<MatrixType> & hess)
```

AST · строки 347–347

```
347 Инициализирует — : m_hess(hess)
347 Пустое тело функции.
```

<a id="sym-1796250"></a>

## Eigen::internal::HessenbergDecompositionMatrixHReturnType::evalTo

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 355 · function

```
void Eigen::internal::HessenbergDecompositionMatrixHReturnType::evalTo(ResultType & result) const
```

AST · строки 355–361

```
357 Записывает в result значение m_hess.packedMatrix()
358 Объявляет — Index n = result.rows();
359 Если (n>2)
360   Вызывает result.bottomLeftCorner(n-2, n-2).template triangularView<Lower>().setZero()
```

<a id="sym-1796251"></a>

## Eigen::internal::HessenbergDecompositionMatrixHReturnType::rows

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 363 · function

```
Index Eigen::internal::HessenbergDecompositionMatrixHReturnType::rows() const
```

AST · строки 363–363

```
363 Возвращает m_hess.packedMatrix().rows()
```

<a id="sym-1796252"></a>

## Eigen::internal::HessenbergDecompositionMatrixHReturnType::cols

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/HessenbergDecomposition.h, строка 364 · function

```
Index Eigen::internal::HessenbergDecompositionMatrixHReturnType::cols() const
```

AST · строки 364–364

```
364 Возвращает m_hess.packedMatrix().cols()
```

<a id="sym-1796253"></a>

## Eigen::internal::eigenvalues_selector::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/MatrixBaseEigenvalues.h, строка 23 · function

```
MatrixBase<Derived>::EigenvaluesReturnType const Eigen::internal::eigenvalues_selector::run(const MatrixBase<Derived> & m)
```

AST · строки 23–28

```
25 Операция — typedef typename Derived::PlainObject PlainObject;
26 Объявляет — PlainObject m_eval(m);
27 Возвращает ComplexEigenSolver<PlainObject>(m_eval, false).eigenvalues()
```

<a id="sym-1796254"></a>

## Eigen::internal::eigenvalues_selector::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/MatrixBaseEigenvalues.h, строка 35 · function

```
MatrixBase<Derived>::EigenvaluesReturnType const Eigen::internal::eigenvalues_selector::run(const MatrixBase<Derived> & m)
```

AST · строки 35–40

```
37 Операция — typedef typename Derived::PlainObject PlainObject;
38 Объявляет — PlainObject m_eval(m);
39 Возвращает EigenSolver<PlainObject>(m_eval, false).eigenvalues()
```

<a id="sym-1796255"></a>

## Eigen::MatrixBase::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/MatrixBaseEigenvalues.h, строка 67 · function

```
MatrixBase<Derived>::EigenvaluesReturnType Eigen::MatrixBase::eigenvalues() const
```

AST · строки 67–70

```
69 Возвращает internal::eigenvalues_selector<Derived, NumTraits<Scalar>::IsComplex>::run(derived())
```

<a id="sym-1796256"></a>

## Eigen::SelfAdjointView::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/MatrixBaseEigenvalues.h, строка 88 · function

```
EIGEN_DEVICE_FUNC typename SelfAdjointView<MatrixType,UpLo>::EigenvaluesReturnType Eigen::SelfAdjointView::eigenvalues() const
```

AST · строки 88–92

```
90 Объявляет — PlainObject thisAsMatrix(*this);
91 Возвращает SelfAdjointEigenSolver<PlainObject>(thisAsMatrix, false).eigenvalues()
```

<a id="sym-1796257"></a>

## Eigen::MatrixBase::operatorNorm

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/MatrixBaseEigenvalues.h, строка 120 · function

```
MatrixBase<Derived>::RealScalar Eigen::MatrixBase::operatorNorm() const
```

AST · строки 120–132

```
122 Объявляет — using std::sqrt;
123 Объявляет — typename Derived::PlainObject m_eval(derived());
126 Возвращает sqrt((m_eval*m_eval.adjoint()) .eval() .template selfadjointView<Lower>() .eigenvalues() .maxCoeff() )
```

<a id="sym-1796258"></a>

## Eigen::SelfAdjointView::operatorNorm

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/MatrixBaseEigenvalues.h, строка 151 · function

```
EIGEN_DEVICE_FUNC typename SelfAdjointView<MatrixType,UpLo>::RealScalar Eigen::SelfAdjointView::operatorNorm() const
```

AST · строки 151–154

```
153 Возвращает eigenvalues().cwiseAbs().maxCoeff()
```

<a id="sym-1796259"></a>

## Eigen::RealQZ::RealQZ

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 86 · function

```
Eigen::RealQZ::RealQZ(Index size=RowsAtCompileTime==Dynamic?1:RowsAtCompileTime)
```

AST · строки 86–95

```
86 Инициализирует — : m_S(size, size), m_T(size, size), m_Q(size, size), m_Z(size, size), m_workspace(size*2), m_maxIters(400), m_isInitialized(false), m_computeQZ(true)
95 Пустое тело функции.
```

<a id="sym-1796260"></a>

## Eigen::RealQZ::RealQZ

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 105 · function

```
Eigen::RealQZ::RealQZ(const MatrixType & A,const MatrixType & B,bool computeQZ=true)
```

AST · строки 105–116

```
105 Инициализирует — : m_S(A.rows(),A.cols()), m_T(A.rows(),A.cols()), m_Q(A.rows(),A.cols()), m_Z(A.rows(),A.cols()), m_workspace(A.rows()*2), m_maxIters(400), m_isInitialized(false), m_computeQZ(true)
115 Вызывает compute(A, B, computeQZ)
```

<a id="sym-1796261"></a>

## Eigen::RealQZ::matrixQ

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 122 · function

```
const MatrixType & Eigen::RealQZ::matrixQ() const
```

Границы Ctags · строки 122–126

```
123 Вызывает eigen_assert(m_isInitialized && "RealQZ is not initialized.")
124 Вызывает eigen_assert(m_computeQZ && "The matrices Q and Z have not been computed during the QZ decomposition.")
125 Возвращает m_Q
```

<a id="sym-1796262"></a>

## Eigen::RealQZ::matrixZ

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 132 · function

```
const MatrixType & Eigen::RealQZ::matrixZ() const
```

Границы Ctags · строки 132–136

```
133 Вызывает eigen_assert(m_isInitialized && "RealQZ is not initialized.")
134 Вызывает eigen_assert(m_computeQZ && "The matrices Q and Z have not been computed during the QZ decomposition.")
135 Возвращает m_Z
```

<a id="sym-1796263"></a>

## Eigen::RealQZ::matrixS

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 142 · function

```
const MatrixType & Eigen::RealQZ::matrixS() const
```

Границы Ctags · строки 142–145

```
143 Вызывает eigen_assert(m_isInitialized && "RealQZ is not initialized.")
144 Возвращает m_S
```

<a id="sym-1796264"></a>

## Eigen::RealQZ::matrixT

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 151 · function

```
const MatrixType & Eigen::RealQZ::matrixT() const
```

Границы Ctags · строки 151–154

```
152 Вызывает eigen_assert(m_isInitialized && "RealQZ is not initialized.")
153 Возвращает m_T
```

<a id="sym-1796265"></a>

## Eigen::RealQZ::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 163 · prototype

```
RealQZ & Eigen::RealQZ::compute(const MatrixType & A,const MatrixType & B,bool computeQZ=true)
```

Комментарий исходника

```
\brief Computes QZ decomposition of given matrix. 

\param[in]  A          Matrix A.
\param[in]  B          Matrix B.
\param[in]  computeQZ  If false, A and Z are not computed.
\returns    Reference to \c *this
```

<a id="sym-1796266"></a>

## Eigen::RealQZ::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 169 · function

```
ComputationInfo Eigen::RealQZ::info() const
```

AST · строки 169–173

```
171 Вызывает eigen_assert(m_isInitialized && "RealQZ is not initialized.")
172 Возвращает m_info
```

<a id="sym-1796267"></a>

## Eigen::RealQZ::iterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 177 · function

```
Index Eigen::RealQZ::iterations() const
```

AST · строки 177–181

```
179 Вызывает eigen_assert(m_isInitialized && "RealQZ is not initialized.")
180 Возвращает m_global_iter
```

<a id="sym-1796268"></a>

## Eigen::RealQZ::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 186 · function

```
RealQZ & Eigen::RealQZ::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 186–190

```
188 Записывает в m_maxIters значение maxIters
189 Возвращает *this
```

<a id="sym-1796269"></a>

## Eigen::RealQZ::hessenbergTriangular

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 208 · prototype

```
void Eigen::RealQZ::hessenbergTriangular()
```

[Разбор связанной реализации](symbols-1797.md#sym-1796276)

<a id="sym-1796270"></a>

## Eigen::RealQZ::computeNorms

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 209 · prototype

```
void Eigen::RealQZ::computeNorms()
```

[Разбор связанной реализации](symbols-1797.md#sym-1796277)

<a id="sym-1796271"></a>

## Eigen::RealQZ::findSmallSubdiagEntry

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 210 · prototype

```
Index Eigen::RealQZ::findSmallSubdiagEntry(Index iu)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796278)

<a id="sym-1796272"></a>

## Eigen::RealQZ::findSmallDiagEntry

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 211 · prototype

```
Index Eigen::RealQZ::findSmallDiagEntry(Index f,Index l)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796279)

<a id="sym-1796273"></a>

## Eigen::RealQZ::splitOffTwoRows

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 212 · prototype

```
void Eigen::RealQZ::splitOffTwoRows(Index i)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796280)

<a id="sym-1796274"></a>

## Eigen::RealQZ::pushDownZero

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 213 · prototype

```
void Eigen::RealQZ::pushDownZero(Index z,Index f,Index l)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796281)

<a id="sym-1796275"></a>

## Eigen::RealQZ::step

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 214 · prototype

```
void Eigen::RealQZ::step(Index f,Index l,Index iter)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796282)

<a id="sym-1796276"></a>

## Eigen::RealQZ::hessenbergTriangular

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 220 · function

```
void Eigen::RealQZ::hessenbergTriangular()
```

AST · строки 220–263

```
223 Объявляет — const Index dim = m_S.cols();
226 Объявляет — HouseholderQR<MatrixType> qrT(m_T);
227 Записывает в m_T значение qrT.matrixQR()
228 Вызывает m_T.template triangularView<StrictlyLower>().setZero()
229 Записывает в m_Q значение qrT.householderQ()
231 Вызывает m_S.applyOnTheLeft(m_Q.adjoint())
233 Если (m_computeQZ)
234   Записывает в m_Z значение MatrixType::Identity(dim,dim)
236 Цикл — for (Index j=0; j<=dim-3; j++)
237   Цикл — for (Index i=dim-1; i>=j+2; i--)
238     Объявляет — JRs G;
240     Если (m_S.coeff(i,j) != 0)
242       Вызывает G.makeGivens(m_S.coeff(i-1,j), m_S.coeff(i,j), &m_S.coeffRef(i-1, j))
243       Записывает в m_S.coeffRef(i,j) значение Scalar(0.0)
244       Вызывает m_S.rightCols(dim-j-1).applyOnTheLeft(i-1,i,G.adjoint())
245       Вызывает m_T.rightCols(dim-i+1).applyOnTheLeft(i-1,i,G.adjoint())
247       Если (m_computeQZ)
248         Вызывает m_Q.applyOnTheRight(i-1,i,G)
251     Если (m_T.coeff(i,i-1)!=Scalar(0))
253       Вызывает G.makeGivens(m_T.coeff(i,i), m_T.coeff(i,i-1), &m_T.coeffRef(i,i))
254       Записывает в m_T.coeffRef(i,i-1) значение Scalar(0.0)
255       Вызывает m_S.applyOnTheRight(i,i-1,G)
256       Вызывает m_T.topRows(i).applyOnTheRight(i,i-1,G)
258       Если (m_computeQZ)
259         Вызывает m_Z.applyOnTheLeft(i,i-1,G.adjoint())
```

<a id="sym-1796277"></a>

## Eigen::RealQZ::computeNorms

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 267 · function

```
void Eigen::RealQZ::computeNorms()
```

AST · строки 267–277

```
269 Объявляет — const Index size = m_S.cols();
270 Записывает в m_normOfS значение Scalar(0.0)
271 Записывает в m_normOfT значение Scalar(0.0)
272 Цикл — for (Index j = 0; j < size; ++j)
274   Обновляет m_normOfS операцией += с m_S.col(j).segment(0, (std::min)(size,j+2)).cwiseAbs().sum()
275   Обновляет m_normOfT операцией += с m_T.row(j).segment(j, size - j).cwiseAbs().sum()
```

<a id="sym-1796278"></a>

## Eigen::RealQZ::findSmallSubdiagEntry

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 282 · function

```
Index Eigen::RealQZ::findSmallSubdiagEntry(Index iu)
```

AST · строки 282–296

```
284 Объявляет — using std::abs;
285 Объявляет — Index res = iu;
286 Цикл с условием — while (res > 0)
288   Объявляет — Scalar s = abs(m_S.coeff(res-1,res-1)) + abs(m_S.coeff(res,res));
289   Если (s == Scalar(0.0))
290     Записывает в s значение m_normOfS
291   Если (abs(m_S.coeff(res,res-1)) < NumTraits<Scalar>::epsilon() * s)
292     Выходит из ближайшего цикла или switch — break;
293   Операция — res--
295 Возвращает res
```

<a id="sym-1796279"></a>

## Eigen::RealQZ::findSmallDiagEntry

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 300 · function

```
Index Eigen::RealQZ::findSmallDiagEntry(Index f,Index l)
```

AST · строки 300–310

```
302 Объявляет — using std::abs;
303 Объявляет — Index res = l;
304 Цикл с условием — while (res >= f)
305   Если (abs(m_T.coeff(res,res)) <= NumTraits<Scalar>::epsilon() * m_normOfT)
306     Выходит из ближайшего цикла или switch — break;
307   Операция — res--
309 Возвращает res
```

<a id="sym-1796280"></a>

## Eigen::RealQZ::splitOffTwoRows

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 314 · function

```
void Eigen::RealQZ::splitOffTwoRows(Index i)
```

AST · строки 314–360

```
316 Объявляет — using std::abs;
317 Объявляет — using std::sqrt;
318 Объявляет — const Index dim=m_S.cols();
319 Если (abs(m_S.coeff(i+1,i))==Scalar(0))
320   Завершает вызов без значения
321 Объявляет — Index j = findSmallDiagEntry(i,i+1);
322 Если (j==i-1)
325   Объявляет — Matrix2s STi = m_T.template block<2,2>(i,i).template triangularView<Upper>(). template solve<OnTheRight>(m_S.template block<2,2>(i,i));
327   Объявляет — Scalar p = Scalar(0.5)*(STi(0,0)-STi(1,1));
328   Объявляет — Scalar q = p*p + STi(1,0)*STi(0,1);
329   Если (q>=0)
330     Объявляет — Scalar z = sqrt(q);
334     Объявляет — JRs G;
335     Если (p>=0)
336       Вызывает G.makeGivens(p + z, STi(1,0))
337     Иначе
338       Вызывает G.makeGivens(p - z, STi(1,0))
339     Вызывает m_S.rightCols(dim-i).applyOnTheLeft(i,i+1,G.adjoint())
340     Вызывает m_T.rightCols(dim-i).applyOnTheLeft(i,i+1,G.adjoint())
342     Если (m_computeQZ)
343       Вызывает m_Q.applyOnTheRight(i,i+1,G)
345     Вызывает G.makeGivens(m_T.coeff(i+1,i+1), m_T.coeff(i+1,i))
346     Вызывает m_S.topRows(i+2).applyOnTheRight(i+1,i,G)
347     Вызывает m_T.topRows(i+2).applyOnTheRight(i+1,i,G)
349     Если (m_computeQZ)
350       Вызывает m_Z.applyOnTheLeft(i+1,i,G.adjoint())
352     Записывает в m_S.coeffRef(i+1,i) значение Scalar(0.0)
353     Записывает в m_T.coeffRef(i+1,i) значение Scalar(0.0)
356 Иначе
358   Вызывает pushDownZero(j,i,i+1)
```

<a id="sym-1796281"></a>

## Eigen::RealQZ::pushDownZero

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 364 · function

```
void Eigen::RealQZ::pushDownZero(Index z,Index f,Index l)
```

AST · строки 364–399

```
366 Объявляет — JRs G;
367 Объявляет — const Index dim = m_S.cols();
368 Цикл — for (Index zz=z; zz<l; zz++)
371   Объявляет — Index firstColS = zz>f ? (zz-1) : zz;
372   Вызывает G.makeGivens(m_T.coeff(zz, zz+1), m_T.coeff(zz+1, zz+1))
373   Вызывает m_S.rightCols(dim-firstColS).applyOnTheLeft(zz,zz+1,G.adjoint())
374   Вызывает m_T.rightCols(dim-zz).applyOnTheLeft(zz,zz+1,G.adjoint())
375   Записывает в m_T.coeffRef(zz+1,zz+1) значение Scalar(0.0)
377   Если (m_computeQZ)
378     Вызывает m_Q.applyOnTheRight(zz,zz+1,G)
380   Если (zz>f)
382     Вызывает G.makeGivens(m_S.coeff(zz+1, zz), m_S.coeff(zz+1,zz-1))
383     Вызывает m_S.topRows(zz+2).applyOnTheRight(zz, zz-1,G)
384     Вызывает m_T.topRows(zz+1).applyOnTheRight(zz, zz-1,G)
385     Записывает в m_S.coeffRef(zz+1,zz-1) значение Scalar(0.0)
387     Если (m_computeQZ)
388       Вызывает m_Z.applyOnTheLeft(zz,zz-1,G.adjoint())
392 Вызывает G.makeGivens(m_S.coeff(l,l), m_S.coeff(l,l-1))
393 Вызывает m_S.applyOnTheRight(l,l-1,G)
394 Вызывает m_T.applyOnTheRight(l,l-1,G)
395 Записывает в m_S.coeffRef(l,l-1) значение Scalar(0.0)
397 Если (m_computeQZ)
398   Вызывает m_Z.applyOnTheLeft(l,l-1,G.adjoint())
```

<a id="sym-1796282"></a>

## Eigen::RealQZ::step

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 403 · function

```
void Eigen::RealQZ::step(Index f,Index l,Index iter)
```

AST · строки 403–556

```
405 Объявляет — using std::abs;
406 Объявляет — const Index dim = m_S.cols();
409 Объявляет — Scalar x, y, z;
410 Если (iter==10)
413   Объявляет — const Scalar a11=m_S.coeff(f+0,f+0), a12=m_S.coeff(f+0,f+1), a21=m_S.coeff(f+1,f+0), a22=m_S.coeff(f+1,f+1), a32=m_S.coeff(f+2,f+1), b12=m_T.coeff(f+0,f+1), b11i=Scalar(1.0)/m_T.coeff(f+0,f+0), b22i=Scalar(1.0)/m_T.coeff(f+1,f+1), a87=m_S.coeff(l-1,l-2), a98=m_S.coeff(l-0,l-1), b77i=Scalar(1.0)/m_T.coeff(l-2,l-2), b88i=Scalar(1.0)/m_T.coeff(l-1,l-1);
423   Объявляет — Scalar ss = abs(a87*b77i) + abs(a98*b88i), lpl = Scalar(1.5)*ss, ll = ss*ss;
426   Записывает в x значение ll + a11*a11*b11i*b11i - lpl*a11*b11i + a12*a21*b11i*b22i - a11*a21*b12*b11i*b11i*b22i
428   Записывает в y значение a11*a21*b11i*b11i - lpl*a21*b11i + a21*a22*b11i*b22i - a21*a21*b12*b11i*b11i*b22i
430   Записывает в z значение a21*a32*b11i*b22i
432 Иначе
432   Если (iter==16)
435     Записывает в x значение m_S.coeff(f,f)/m_T.coeff(f,f)-m_S.coeff(l,l)/m_T.coeff(l,l) + m_S.coeff(l,l-1)*m_T.coeff(l-1,l) / (m_T.coeff(l-1,l-1)*m_T.coeff(l,l))
437     Записывает в y значение m_S.coeff(f+1,f)/m_T.coeff(f,f)
438     Записывает в z значение 0
440   Иначе
440     Если (iter>23 && !(iter%8))
443       Записывает в x значение internal::random<Scalar>(-1.0,1.0)
444       Записывает в y значение internal::random<Scalar>(-1.0,1.0)
445       Записывает в z значение internal::random<Scalar>(-1.0,1.0)
447     Иначе
455       Объявляет — const Scalar a11 = m_S.coeff(f,f), a12 = m_S.coeff(f,f+1), a21 = m_S.coeff(f+1,f), a22 = m_S.coeff(f+1,f+1), a32 = m_S.coeff(f+2,f+1), a88 = m_S.coeff(l-1,l-1), a89 = m_S.coeff(l-1,l), a98 = m_S.coeff(l,l-1), a99 = m_S.coeff(l,l), b11 = m_T.coeff(f,f), b12 = m_T.coeff(f,f+1), b22 = m_T.coeff(f+1,f+1), b88 = m_T.coeff(l-1,l-1), b89 = m_T.coeff(l-1,l), b99 = m_T.coeff(l,l);
469       Записывает в x значение ( (a88/b88 - a11/b11)*(a99/b99 - a11/b11) - (a89/b99)*(a98/b88) + (a98/b88)*(b89/b99)*(a11/b11) ) * (b11/a21) + a12/b22 - (a11/b11)*(b12/b22)
471       Записывает в y значение (a22/b22-a11/b11) - (a21/b11)*(b12/b22) - (a88/b88-a11/b11) - (a99/b99-a11/b11) + (a98/b88)*(b89/b99)
472       Записывает в z значение a32/b22
475 Объявляет — JRs G;
477 Цикл — for (Index k=f; k<=l-2; k++)
480   Объявляет — Vector2s essential2;
481   Объявляет — Scalar tau, beta;
483   Объявляет — Vector3s hr(x,y,z);
486   Вызывает hr.makeHouseholderInPlace(tau, beta)
487   Записывает в essential2 значение hr.template bottomRows<2>()
488   Объявляет — Index fc=(std::max)(k-1,Index(0));
489   Вызывает m_S.template middleRows<3>(k).rightCols(dim-fc).applyHouseholderOnTheLeft(essential2, tau, m_workspace.data())
490   Вызывает m_T.template middleRows<3>(k).rightCols(dim-fc).applyHouseholderOnTheLeft(essential2, tau, m_workspace.data())
491   Если (m_computeQZ)
492     Вызывает m_Q.template middleCols<3>(k).applyHouseholderOnTheRight(essential2, tau, m_workspace.data())
493   Если (k>f)
494     Записывает в m_S.coeffRef(k+2,k-1) значение m_S.coeffRef(k+1,k-1) = Scalar(0.0)
497   Операция — hr << m_T.coeff(k+2,k+2),m_T.coeff(k+2,k),m_T.coeff(k+2,k+1)
498   Вызывает hr.makeHouseholderInPlace(tau, beta)
499   Записывает в essential2 значение hr.template bottomRows<2>()
501   Объявляет — Index lr = (std::min)(k+4,dim);
502   Объявляет — Map<Matrix<Scalar,Dynamic,1> > tmp(m_workspace.data(),lr);
504   Записывает в tmp значение m_S.template middleCols<2>(k).topRows(lr) * essential2
505   Обновляет tmp операцией += с m_S.col(k+2).head(lr)
506   Обновляет m_S.col(k+2).head(lr) операцией -= с tau*tmp
507   Обновляет m_S.template middleCols<2>(k).topRows(lr) операцией -= с (tau*tmp) * essential2.adjoint()
509   Записывает в tmp значение m_T.template middleCols<2>(k).topRows(lr) * essential2
510   Обновляет tmp операцией += с m_T.col(k+2).head(lr)
511   Обновляет m_T.col(k+2).head(lr) операцией -= с tau*tmp
512   Обновляет m_T.template middleCols<2>(k).topRows(lr) операцией -= с (tau*tmp) * essential2.adjoint()
514   Если (m_computeQZ)
517     Объявляет — Map<Matrix<Scalar,1,Dynamic> > tmp(m_workspace.data(),dim);
518     Записывает в tmp значение essential2.adjoint()*(m_Z.template middleRows<2>(k))
519     Обновляет tmp операцией += с m_Z.row(k+2)
520     Обновляет m_Z.row(k+2) операцией -= с tau*tmp
521     Обновляет m_Z.template middleRows<2>(k) операцией -= с essential2 * (tau*tmp)
523   Записывает в m_T.coeffRef(k+2,k) значение m_T.coeffRef(k+2,k+1) = Scalar(0.0)
526   Вызывает G.makeGivens(m_T.coeff(k+1,k+1), m_T.coeff(k+1,k))
527   Вызывает m_S.applyOnTheRight(k+1,k,G)
528   Вызывает m_T.applyOnTheRight(k+1,k,G)
530   Если (m_computeQZ)
531     Вызывает m_Z.applyOnTheLeft(k+1,k,G.adjoint())
532   Записывает в m_T.coeffRef(k+1,k) значение Scalar(0.0)
535   Записывает в x значение m_S.coeff(k+1,k)
536   Записывает в y значение m_S.coeff(k+2,k)
537   Если (k < l-2)
538     Записывает в z значение m_S.coeff(k+3,k)
542 Вызывает G.makeGivens(x,y)
543 Вызывает m_S.applyOnTheLeft(l-1,l,G.adjoint())
544 Вызывает m_T.applyOnTheLeft(l-1,l,G.adjoint())
545 Если (m_computeQZ)
546   Вызывает m_Q.applyOnTheRight(l-1,l,G)
547 Записывает в m_S.coeffRef(l,l-2) значение Scalar(0.0)
550 Вызывает G.makeGivens(m_T.coeff(l,l),m_T.coeff(l,l-1))
551 Вызывает m_S.applyOnTheRight(l,l-1,G)
552 Вызывает m_T.applyOnTheRight(l,l-1,G)
553 Если (m_computeQZ)
554   Вызывает m_Z.applyOnTheLeft(l,l-1,G.adjoint())
555 Записывает в m_T.coeffRef(l,l-1) значение Scalar(0.0)
```

<a id="sym-1796283"></a>

## Eigen::RealQZ::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealQZ.h, строка 559 · function

```
RealQZ<MatrixType> & Eigen::RealQZ::compute(const MatrixType & A_in,const MatrixType & B_in,bool computeQZ)
```

Границы Ctags · строки 559–653

```
562 Объявляет — const Index dim = A_in.cols();
564 Вызывает eigen_assert (A_in.rows()==dim && A_in.cols()==dim && B_in.rows()==dim && B_in.cols()==dim && "Need square matrices of the same dimension")
568 Записывает в m_isInitialized значение true
569 Записывает в m_computeQZ значение computeQZ
570 Записывает в m_S значение A_in
570 Записывает в m_T значение B_in
571 Вызывает m_workspace.resize(dim*2)
572 Записывает в m_global_iter значение 0
575 Вызывает hessenbergTriangular()
577 Вызывает computeNorms()
579 Объявляет — Index l = dim-1, f, local_iter = 0;
583 Цикл с условием — while (l>0 && local_iter<m_maxIters)
585   Записывает в f значение findSmallSubdiagEntry(l)
587   Если (f>0)
587     Записывает в m_S.coeffRef(f,f-1) значение Scalar(0.0)
588   Если (f == l)
590     Операция — l--
591     Записывает в local_iter значение 0
593   Иначе
593     Если (f == l-1)
595       Вызывает splitOffTwoRows(f)
596       Обновляет l операцией -= с 2
597       Записывает в local_iter значение 0
599     Иначе
602       Объявляет — Index z = findSmallDiagEntry(f,l);
603       Если (z>=f)
606         Вызывает pushDownZero(z,f,l)
608       Иначе
613         Вызывает step(f,l, local_iter)
614         Операция — local_iter++
615         Операция — m_global_iter++
620 Записывает в m_info значение (local_iter<m_maxIters) ? Success : NoConvergence
626 Если (m_info==Success)
628   Цикл — for(Index i=0; i<dim-1; ++i)
630     Если (m_S.coeff(i+1, i) != Scalar(0))
632       Объявляет — JacobiRotation<Scalar> j_left, j_right;
633       Вызывает internal::real_2x2_jacobi_svd(m_T, i, i+1, &j_left, &j_right)
636       Вызывает m_S.applyOnTheLeft(i,i+1,j_left)
637       Вызывает m_S.applyOnTheRight(i,i+1,j_right)
638       Вызывает m_T.applyOnTheLeft(i,i+1,j_left)
639       Вызывает m_T.applyOnTheRight(i,i+1,j_right)
640       Записывает в m_T(i+1,i) значение m_T(i,i+1) = Scalar(0)
642       Если (m_computeQZ)
643         Вызывает m_Q.applyOnTheRight(i,i+1,j_left.transpose())
644         Вызывает m_Z.applyOnTheLeft(i,i+1,j_right.transpose())
647       Операция — i++
652 Возвращает *this
```

<a id="sym-1796284"></a>

## Eigen::RealSchur::RealSchur

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 83 · function

```
Eigen::RealSchur::RealSchur(Index size=RowsAtCompileTime==Dynamic?1:RowsAtCompileTime)
```

AST · строки 83–91

```
84 Инициализирует — : m_matT(size, size), m_matU(size, size), m_workspaceVector(size), m_hess(size), m_isInitialized(false), m_matUisUptodate(false), m_maxIters(-1)
91 Пустое тело функции.
```

<a id="sym-1796285"></a>

## Eigen::RealSchur::RealSchur

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 104 · function

```
Eigen::RealSchur::RealSchur(const EigenBase<InputType> & matrix,bool computeU=true)
```

AST · строки 104–114

```
105 Инициализирует — : m_matT(matrix.rows(),matrix.cols()), m_matU(matrix.rows(),matrix.cols()), m_workspaceVector(matrix.rows()), m_hess(matrix.rows()), m_isInitialized(false), m_matUisUptodate(false), m_maxIters(-1)
113 Вызывает compute(matrix.derived(), computeU)
```

<a id="sym-1796286"></a>

## Eigen::RealSchur::matrixU

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 127 · function

```
const MatrixType & Eigen::RealSchur::matrixU() const
```

Границы Ctags · строки 127–132

```
129 Вызывает eigen_assert(m_isInitialized && "RealSchur is not initialized.")
130 Вызывает eigen_assert(m_matUisUptodate && "The matrix U has not been computed during the RealSchur decomposition.")
131 Возвращает m_matU
```

<a id="sym-1796287"></a>

## Eigen::RealSchur::matrixT

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 144 · function

```
const MatrixType & Eigen::RealSchur::matrixT() const
```

Границы Ctags · строки 144–148

```
146 Вызывает eigen_assert(m_isInitialized && "RealSchur is not initialized.")
147 Возвращает m_matT
```

<a id="sym-1796288"></a>

## Eigen::RealSchur::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 170 · prototype

```
RealSchur & Eigen::RealSchur::compute(const EigenBase<InputType> & matrix,bool computeU=true)
```

Комментарий исходника

```
\brief Computes Schur decomposition of given matrix. 

\param[in]  matrix    Square matrix whose Schur decomposition is to be computed.
\param[in]  computeU  If true, both T and U are computed; if false, only T is computed.
\returns    Reference to \c *this

The Schur decomposition is computed by first reducing the matrix to
Hessenberg form using the class HessenbergDecomposition. The Hessenberg
matrix is then reduced to triangular form by performing Francis QR
iterations with implicit double shift. The cost of computing the Schur
decomposition depends on the number of iterations; as a rough guide, it
may be taken to be \f$25n^3\f$ flops if \a computeU is true and
\f$10n^3\f$ flops if \a computeU is false.

Example: \include RealSchur_compute.cpp
Output: \verbinclude RealSchur_compute.out

\sa compute(const MatrixType&, bool, Index)
```

<a id="sym-1796289"></a>

## Eigen::RealSchur::computeFromHessenberg

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 190 · prototype

```
RealSchur & Eigen::RealSchur::computeFromHessenberg(const HessMatrixType & matrixH,const OrthMatrixType & matrixQ,bool computeU)
```

Комментарий исходника

```
\brief Computes Schur decomposition of a Hessenberg matrix H = Z T Z^T
 \param[in] matrixH Matrix in Hessenberg form H
 \param[in] matrixQ orthogonal matrix Q that transform a matrix A to H : A = Q H Q^T
 \param computeU Computes the matriX U of the Schur vectors
\return Reference to \c *this

 This routine assumes that the matrix is already reduced in Hessenberg form matrixH
 using either the class HessenbergDecomposition or another mean. 
 It computes the upper quasi-triangular matrix T of the Schur decomposition of H
 When computeU is true, this routine computes the matrix U such that 
 A = U T U^T =  (QZ) T (QZ)^T = Q H Q^T where A is the initial matrix

NOTE Q is referenced if computeU is true; so, if the initial orthogonal matrix
is not available, the user should give an identity matrix (Q.setIdentity())

\sa compute(const MatrixType&, bool)
```

<a id="sym-1796290"></a>

## Eigen::RealSchur::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 195 · function

```
ComputationInfo Eigen::RealSchur::info() const
```

AST · строки 195–199

```
197 Вызывает eigen_assert(m_isInitialized && "RealSchur is not initialized.")
198 Возвращает m_info
```

<a id="sym-1796291"></a>

## Eigen::RealSchur::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 206 · function

```
RealSchur & Eigen::RealSchur::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 206–210

```
208 Записывает в m_maxIters значение maxIters
209 Возвращает *this
```

<a id="sym-1796292"></a>

## Eigen::RealSchur::getMaxIterations

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 213 · function

```
Index Eigen::RealSchur::getMaxIterations()
```

AST · строки 213–216

```
215 Возвращает m_maxIters
```

<a id="sym-1796293"></a>

## Eigen::RealSchur::computeNormOfT

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 238 · prototype

```
Scalar Eigen::RealSchur::computeNormOfT()
```

[Разбор связанной реализации](symbols-1797.md#sym-1796301)

<a id="sym-1796294"></a>

## Eigen::RealSchur::findSmallSubdiagEntry

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 239 · prototype

```
Index Eigen::RealSchur::findSmallSubdiagEntry(Index iu,const Scalar & considerAsZero)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796302)

<a id="sym-1796295"></a>

## Eigen::RealSchur::splitOffTwoRows

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 240 · prototype

```
void Eigen::RealSchur::splitOffTwoRows(Index iu,bool computeU,const Scalar & exshift)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796303)

<a id="sym-1796296"></a>

## Eigen::RealSchur::computeShift

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 241 · prototype

```
void Eigen::RealSchur::computeShift(Index iu,Index iter,Scalar & exshift,Vector3s & shiftInfo)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796304)

<a id="sym-1796297"></a>

## Eigen::RealSchur::initFrancisQRStep

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 242 · prototype

```
void Eigen::RealSchur::initFrancisQRStep(Index il,Index iu,const Vector3s & shiftInfo,Index & im,Vector3s & firstHouseholderVector)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796305)

<a id="sym-1796298"></a>

## Eigen::RealSchur::performFrancisQRStep

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 243 · prototype

```
void Eigen::RealSchur::performFrancisQRStep(Index il,Index im,Index iu,bool computeU,const Vector3s & firstHouseholderVector,Scalar * workspace)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796306)

<a id="sym-1796299"></a>

## Eigen::RealSchur::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 249 · function

```
RealSchur<MatrixType> & Eigen::RealSchur::compute(const EigenBase<InputType> & matrix,bool computeU)
```

Границы Ctags · строки 249–284

```
251 Объявляет — const Scalar considerAsZero = (std::numeric_limits<Scalar>::min)();
253 Вызывает eigen_assert(matrix.cols() == matrix.rows())
254 Объявляет — Index maxIters = m_maxIters;
255 Если (maxIters == -1)
256   Записывает в maxIters значение m_maxIterationsPerRow * matrix.rows()
258 Объявляет — Scalar scale = matrix.derived().cwiseAbs().maxCoeff();
259 Если (scale<considerAsZero)
261   Вызывает m_matT.setZero(matrix.rows(),matrix.cols())
262   Если (computeU)
263     Вызывает m_matU.setIdentity(matrix.rows(),matrix.cols())
264   Записывает в m_info значение Success
265   Записывает в m_isInitialized значение true
266   Записывает в m_matUisUptodate значение computeU
267   Возвращает *this
271 Вызывает m_hess.compute(matrix.derived()/scale)
276 Вызывает m_workspaceVector.resize(matrix.cols())
277 Если (computeU)
278   Вызывает m_hess.matrixQ().evalTo(m_matU, m_workspaceVector)
279 Вызывает computeFromHessenberg(m_hess.matrixH(), m_matU, computeU)
281 Обновляет m_matT операцией *= с scale
283 Возвращает *this
```

<a id="sym-1796300"></a>

## Eigen::RealSchur::computeFromHessenberg

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 287 · function

```
RealSchur<MatrixType> & Eigen::RealSchur::computeFromHessenberg(const HessMatrixType & matrixH,const OrthMatrixType & matrixQ,bool computeU)
```

Границы Ctags · строки 287–358

```
289 Объявляет — using std::abs;
291 Записывает в m_matT значение matrixH
292 Вызывает m_workspaceVector.resize(m_matT.cols())
293 Если (computeU && !internal::is_same_dense(m_matU,matrixQ))
294   Записывает в m_matU значение matrixQ
296 Объявляет — Index maxIters = m_maxIters;
297 Если (maxIters == -1)
298   Записывает в maxIters значение m_maxIterationsPerRow * matrixH.rows()
299 Объявляет — Scalar* workspace = &m_workspaceVector.coeffRef(0);
305 Объявляет — Index iu = m_matT.cols() - 1;
306 Объявляет — Index iter = 0;
307 Объявляет — Index totalIter = 0;
308 Объявляет — Scalar exshift(0);
309 Объявляет — Scalar norm = computeNormOfT();
312 Объявляет — Scalar considerAsZero = numext::maxi<Scalar>( norm * numext::abs2(NumTraits<Scalar>::epsilon()), (std::numeric_limits<Scalar>::min)() );
315 Если (norm!=Scalar(0))
317   Цикл с условием — while (iu >= 0)
319     Объявляет — Index il = findSmallSubdiagEntry(iu,considerAsZero);
322     Если (il == iu)
324       Записывает в m_matT.coeffRef(iu,iu) значение m_matT.coeff(iu,iu) + exshift
325       Если (iu > 0)
326         Записывает в m_matT.coeffRef(iu, iu-1) значение Scalar(0)
327       Операция — iu--
328       Записывает в iter значение 0
330     Иначе
330       Если (il == iu-1)
332         Вызывает splitOffTwoRows(iu, computeU, exshift)
333         Обновляет iu операцией -= с 2
334         Записывает в iter значение 0
336       Иначе
339         Объявляет — Vector3s firstHouseholderVector = Vector3s::Zero(), shiftInfo;
340         Вызывает computeShift(iu, iter, exshift, shiftInfo)
341         Записывает в iter значение iter + 1
342         Записывает в totalIter значение totalIter + 1
343         Если (totalIter > maxIters)
343           Выходит из ближайшего цикла или switch — break;
344         Объявляет — Index im;
345         Вызывает initFrancisQRStep(il, iu, shiftInfo, im, firstHouseholderVector)
346         Вызывает performFrancisQRStep(il, im, iu, computeU, firstHouseholderVector, workspace)
350 Если (totalIter <= maxIters)
351   Записывает в m_info значение Success
352 Иначе
353   Записывает в m_info значение NoConvergence
355 Записывает в m_isInitialized значение true
356 Записывает в m_matUisUptodate значение computeU
357 Возвращает *this
```

<a id="sym-1796301"></a>

## Eigen::RealSchur::computeNormOfT

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 362 · function

```
MatrixType::Scalar Eigen::RealSchur::computeNormOfT()
```

AST · строки 362–372

```
364 Объявляет — const Index size = m_matT.cols();
368 Объявляет — Scalar norm(0);
369 Цикл — for (Index j = 0; j < size; ++j)
370   Обновляет norm операцией += с m_matT.col(j).segment(0, (std::min)(size,j+2)).cwiseAbs().sum()
371 Возвращает norm
```

<a id="sym-1796302"></a>

## Eigen::RealSchur::findSmallSubdiagEntry

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 376 · function

```
Index Eigen::RealSchur::findSmallSubdiagEntry(Index iu,const Scalar & considerAsZero)
```

AST · строки 376–391

```
378 Объявляет — using std::abs;
379 Объявляет — Index res = iu;
380 Цикл с условием — while (res > 0)
382   Объявляет — Scalar s = abs(m_matT.coeff(res-1,res-1)) + abs(m_matT.coeff(res,res));
384   Записывает в s значение numext::maxi<Scalar>(s * NumTraits<Scalar>::epsilon(), considerAsZero)
386   Если (abs(m_matT.coeff(res,res-1)) <= s)
387     Выходит из ближайшего цикла или switch — break;
388   Операция — res--
390 Возвращает res
```

<a id="sym-1796303"></a>

## Eigen::RealSchur::splitOffTwoRows

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 395 · function

```
void Eigen::RealSchur::splitOffTwoRows(Index iu,bool computeU,const Scalar & exshift)
```

AST · строки 395–426

```
397 Объявляет — using std::sqrt;
398 Объявляет — using std::abs;
399 Объявляет — const Index size = m_matT.cols();
403 Объявляет — Scalar p = Scalar(0.5) * (m_matT.coeff(iu-1,iu-1) - m_matT.coeff(iu,iu));
404 Объявляет — Scalar q = p * p + m_matT.coeff(iu,iu-1) * m_matT.coeff(iu-1,iu);
405 Обновляет m_matT.coeffRef(iu,iu) операцией += с exshift
406 Обновляет m_matT.coeffRef(iu-1,iu-1) операцией += с exshift
408 Если (q >= Scalar(0))
410   Объявляет — Scalar z = sqrt(abs(q));
411   Объявляет — JacobiRotation<Scalar> rot;
412   Если (p >= Scalar(0))
413     Вызывает rot.makeGivens(p + z, m_matT.coeff(iu, iu-1))
414   Иначе
415     Вызывает rot.makeGivens(p - z, m_matT.coeff(iu, iu-1))
417   Вызывает m_matT.rightCols(size-iu+1).applyOnTheLeft(iu-1, iu, rot.adjoint())
418   Вызывает m_matT.topRows(iu+1).applyOnTheRight(iu-1, iu, rot)
419   Записывает в m_matT.coeffRef(iu, iu-1) значение Scalar(0)
420   Если (computeU)
421     Вызывает m_matU.applyOnTheRight(iu-1, iu, rot)
424 Если (iu > 1)
425   Записывает в m_matT.coeffRef(iu-1, iu-2) значение Scalar(0)
```

<a id="sym-1796304"></a>

## Eigen::RealSchur::computeShift

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 430 · function

```
void Eigen::RealSchur::computeShift(Index iu,Index iter,Scalar & exshift,Vector3s & shiftInfo)
```

AST · строки 430–468

```
432 Объявляет — using std::sqrt;
433 Объявляет — using std::abs;
434 Записывает в shiftInfo.coeffRef(0) значение m_matT.coeff(iu,iu)
435 Записывает в shiftInfo.coeffRef(1) значение m_matT.coeff(iu-1,iu-1)
436 Записывает в shiftInfo.coeffRef(2) значение m_matT.coeff(iu,iu-1) * m_matT.coeff(iu-1,iu)
439 Если (iter == 10)
441   Обновляет exshift операцией += с shiftInfo.coeff(0)
442   Цикл — for (Index i = 0; i <= iu; ++i)
443     Обновляет m_matT.coeffRef(i,i) операцией -= с shiftInfo.coeff(0)
444   Объявляет — Scalar s = abs(m_matT.coeff(iu,iu-1)) + abs(m_matT.coeff(iu-1,iu-2));
445   Записывает в shiftInfo.coeffRef(0) значение Scalar(0.75) * s
446   Записывает в shiftInfo.coeffRef(1) значение Scalar(0.75) * s
447   Записывает в shiftInfo.coeffRef(2) значение Scalar(-0.4375) * s * s
451 Если (iter == 30)
453   Объявляет — Scalar s = (shiftInfo.coeff(1) - shiftInfo.coeff(0)) / Scalar(2.0);
454   Записывает в s значение s * s + shiftInfo.coeff(2)
455   Если (s > Scalar(0))
457     Записывает в s значение sqrt(s)
458     Если (shiftInfo.coeff(1) < shiftInfo.coeff(0))
459       Записывает в s значение -s
460     Записывает в s значение s + (shiftInfo.coeff(1) - shiftInfo.coeff(0)) / Scalar(2.0)
461     Записывает в s значение shiftInfo.coeff(0) - shiftInfo.coeff(2) / s
462     Обновляет exshift операцией += с s
463     Цикл — for (Index i = 0; i <= iu; ++i)
464       Обновляет m_matT.coeffRef(i,i) операцией -= с s
465     Вызывает shiftInfo.setConstant(Scalar(0.964))
```

<a id="sym-1796305"></a>

## Eigen::RealSchur::initFrancisQRStep

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 472 · function

```
void Eigen::RealSchur::initFrancisQRStep(Index il,Index iu,const Vector3s & shiftInfo,Index & im,Vector3s & firstHouseholderVector)
```

AST · строки 472–493

```
474 Объявляет — using std::abs;
475 Объявляет — Vector3s& v = firstHouseholderVector;
477 Цикл — for (im = iu-2; im >= il; --im)
479   Объявляет — const Scalar Tmm = m_matT.coeff(im,im);
480   Объявляет — const Scalar r = shiftInfo.coeff(0) - Tmm;
481   Объявляет — const Scalar s = shiftInfo.coeff(1) - Tmm;
482   Записывает в v.coeffRef(0) значение (r * s - shiftInfo.coeff(2)) / m_matT.coeff(im+1,im) + m_matT.coeff(im,im+1)
483   Записывает в v.coeffRef(1) значение m_matT.coeff(im+1,im+1) - Tmm - r - s
484   Записывает в v.coeffRef(2) значение m_matT.coeff(im+2,im+1)
485   Если (im == il)
486     Выходит из ближайшего цикла или switch — break;
488   Объявляет — const Scalar lhs = m_matT.coeff(im,im-1) * (abs(v.coeff(1)) + abs(v.coeff(2)));
489   Объявляет — const Scalar rhs = v.coeff(0) * (abs(m_matT.coeff(im-1,im-1)) + abs(Tmm) + abs(m_matT.coeff(im+1,im+1)));
490   Если (abs(lhs) < NumTraits<Scalar>::epsilon() * rhs)
491     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1796306"></a>

## Eigen::RealSchur::performFrancisQRStep

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/RealSchur.h, строка 497 · function

```
void Eigen::RealSchur::performFrancisQRStep(Index il,Index im,Index iu,bool computeU,const Vector3s & firstHouseholderVector,Scalar * workspace)
```

AST · строки 497–554

```
499 Вызывает eigen_assert(im >= il)
500 Вызывает eigen_assert(im <= iu-2)
502 Объявляет — const Index size = m_matT.cols();
504 Цикл — for (Index k = im; k <= iu-2; ++k)
506   Объявляет — bool firstIteration = (k == im);
508   Объявляет — Vector3s v;
509   Если (firstIteration)
510     Записывает в v значение firstHouseholderVector
511   Иначе
512     Записывает в v значение m_matT.template block<3,1>(k,k-1)
514   Объявляет — Scalar tau, beta;
515   Объявляет — Matrix<Scalar, 2, 1> ess;
516   Вызывает v.makeHouseholder(ess, tau, beta)
518   Если (beta != Scalar(0))
520     Если (firstIteration && k > il)
521       Записывает в m_matT.coeffRef(k,k-1) значение -m_matT.coeff(k,k-1)
522     Иначе
522       Если (!firstIteration)
523         Записывает в m_matT.coeffRef(k,k-1) значение beta
526     Вызывает m_matT.block(k, k, 3, size-k).applyHouseholderOnTheLeft(ess, tau, workspace)
527     Вызывает m_matT.block(0, k, (std::min)(iu,k+3) + 1, 3).applyHouseholderOnTheRight(ess, tau, workspace)
528     Если (computeU)
529       Вызывает m_matU.block(0, k, size, 3).applyHouseholderOnTheRight(ess, tau, workspace)
533 Объявляет — Matrix<Scalar, 2, 1> v = m_matT.template block<2,1>(iu-1, iu-2);
534 Объявляет — Scalar tau, beta;
535 Объявляет — Matrix<Scalar, 1, 1> ess;
536 Вызывает v.makeHouseholder(ess, tau, beta)
538 Если (beta != Scalar(0))
540   Записывает в m_matT.coeffRef(iu-1, iu-2) значение beta
541   Вызывает m_matT.block(iu-1, iu-1, 2, size-iu+1).applyHouseholderOnTheLeft(ess, tau, workspace)
542   Вызывает m_matT.block(0, iu-1, iu+1, 2).applyHouseholderOnTheRight(ess, tau, workspace)
543   Если (computeU)
544     Вызывает m_matU.block(0, iu-1, size, 2).applyHouseholderOnTheRight(ess, tau, workspace)
548 Цикл — for (Index i = im+2; i <= iu; ++i)
550   Записывает в m_matT.coeffRef(i,i-2) значение Scalar(0)
551   Если (i > im+2)
552     Записывает в m_matT.coeffRef(i,i-3) значение Scalar(0)
```

<a id="sym-1796307"></a>

## Eigen::internal::computeFromTridiagonal_impl

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 26 · prototype

```
EIGEN_DEVICE_FUNC ComputationInfo Eigen::internal::computeFromTridiagonal_impl(DiagType & diag,SubDiagType & subdiag,const Index maxIterations,bool computeEigenvectors,MatrixType & eivec)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796323)

<a id="sym-1796308"></a>

## Eigen::SelfAdjointEigenSolver::SelfAdjointEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 124 · function

```
EIGEN_DEVICE_FUNC Eigen::SelfAdjointEigenSolver::SelfAdjointEigenSolver()
```

AST · строки 124–132

```
125 Инициализирует — : m_eivec(), m_eivalues(), m_subdiag(), m_hcoeffs(), m_info(InvalidInput), m_isInitialized(false), m_eigenvectorsOk(false)
132 Пустое тело функции.
```

<a id="sym-1796309"></a>

## Eigen::SelfAdjointEigenSolver::SelfAdjointEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 147 · function

```
EIGEN_DEVICE_FUNC Eigen::SelfAdjointEigenSolver::SelfAdjointEigenSolver(Index size)
```

AST · строки 147–154

```
148 Инициализирует — : m_eivec(size, size), m_eivalues(size), m_subdiag(size > 1 ? size - 1 : 1), m_hcoeffs(size > 1 ? size - 1 : 1), m_isInitialized(false), m_eigenvectorsOk(false)
154 Пустое тело функции.
```

<a id="sym-1796310"></a>

## Eigen::SelfAdjointEigenSolver::SelfAdjointEigenSolver

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 173 · function

```
EIGEN_DEVICE_FUNC Eigen::SelfAdjointEigenSolver::SelfAdjointEigenSolver(const EigenBase<InputType> & matrix,int options=ComputeEigenvectors)
```

AST · строки 173–182

```
174 Инициализирует — : m_eivec(matrix.rows(), matrix.cols()), m_eivalues(matrix.cols()), m_subdiag(matrix.rows() > 1 ? matrix.rows() - 1 : 1), m_hcoeffs(matrix.cols() > 1 ? matrix.cols() - 1 : 1), m_isInitialized(false), m_eigenvectorsOk(false)
181 Вызывает compute(matrix.derived(), options)
```

<a id="sym-1796311"></a>

## Eigen::SelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 216 · prototype

```
EIGEN_DEVICE_FUNC SelfAdjointEigenSolver & Eigen::SelfAdjointEigenSolver::compute(const EigenBase<InputType> & matrix,int options=ComputeEigenvectors)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 181](symbols-1797.md#sym-1796310)

<a id="sym-1796312"></a>

## Eigen::SelfAdjointEigenSolver::computeDirect

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 237 · prototype

```
EIGEN_DEVICE_FUNC SelfAdjointEigenSolver & Eigen::SelfAdjointEigenSolver::computeDirect(const MatrixType & matrix,int options=ComputeEigenvectors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796313"></a>

## Eigen::SelfAdjointEigenSolver::computeFromTridiagonal

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 251 · prototype

```
SelfAdjointEigenSolver & Eigen::SelfAdjointEigenSolver::computeFromTridiagonal(const RealVectorType & diag,const SubDiagonalType & subdiag,int options=ComputeEigenvectors)
```

Комментарий исходника

```
\brief Computes the eigen decomposition from a tridiagonal symmetric matrix

\param[in] diag The vector containing the diagonal of the matrix.
\param[in] subdiag The subdiagonal of the matrix.
\param[in] options Can be #ComputeEigenvectors (default) or #EigenvaluesOnly.
\returns Reference to \c *this

This function assumes that the matrix has been reduced to tridiagonal form.

\sa compute(const MatrixType&, int) for more information
```

<a id="sym-1796314"></a>

## Eigen::SelfAdjointEigenSolver::eigenvectors

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 277 · function

```
EIGEN_DEVICE_FUNC const EigenvectorsType & Eigen::SelfAdjointEigenSolver::eigenvectors() const
```

Границы Ctags · строки 277–282

```
279 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
280 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
281 Возвращает m_eivec
```

<a id="sym-1796315"></a>

## Eigen::SelfAdjointEigenSolver::eigenvalues

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 300 · function

```
EIGEN_DEVICE_FUNC const RealVectorType & Eigen::SelfAdjointEigenSolver::eigenvalues() const
```

Границы Ctags · строки 300–304

```
302 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
303 Возвращает m_eivalues
```

<a id="sym-1796316"></a>

## Eigen::SelfAdjointEigenSolver::operatorSqrt

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 324 · function

```
EIGEN_DEVICE_FUNC MatrixType Eigen::SelfAdjointEigenSolver::operatorSqrt() const
```

AST · строки 324–329

```
326 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
327 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
328 Возвращает m_eivec * m_eivalues.cwiseSqrt().asDiagonal() * m_eivec.adjoint()
```

<a id="sym-1796317"></a>

## Eigen::SelfAdjointEigenSolver::operatorInverseSqrt

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 349 · function

```
EIGEN_DEVICE_FUNC MatrixType Eigen::SelfAdjointEigenSolver::operatorInverseSqrt() const
```

AST · строки 349–354

```
351 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
352 Вызывает eigen_assert(m_eigenvectorsOk && "The eigenvectors have not been computed together with the eigenvalues.")
353 Возвращает m_eivec * m_eivalues.cwiseInverse().cwiseSqrt().asDiagonal() * m_eivec.adjoint()
```

<a id="sym-1796318"></a>

## Eigen::SelfAdjointEigenSolver::info

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 361 · function

```
EIGEN_DEVICE_FUNC ComputationInfo Eigen::SelfAdjointEigenSolver::info() const
```

AST · строки 361–365

```
363 Вызывает eigen_assert(m_isInitialized && "SelfAdjointEigenSolver is not initialized.")
364 Возвращает m_info
```

<a id="sym-1796319"></a>

## Eigen::SelfAdjointEigenSolver::check_template_parameters

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 376 · function

```
EIGEN_DEVICE_FUNC void Eigen::SelfAdjointEigenSolver::check_template_parameters()
```

Передаёт управление EIGEN_STATIC_ASSERT_NON_INTEGER с аргументами Scalar. Сам вызов записан как отдельная инструкция.

AST · строки 376–379

```
378 Вызывает EIGEN_STATIC_ASSERT_NON_INTEGER(Scalar)
```

<a id="sym-1796320"></a>

## Eigen::internal::tridiagonal_qr_step

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 413 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonal_qr_step(RealScalar * diag,RealScalar * subdiag,Index start,Index end,Scalar * matrixQ,Index n)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796331)

<a id="sym-1796321"></a>

## Eigen::SelfAdjointEigenSolver::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 420 · function

```
EIGEN_DEVICE_FUNC SelfAdjointEigenSolver<MatrixType> & Eigen::SelfAdjointEigenSolver::compute(const EigenBase<InputType> & a_matrix,int options)
```

AST с фрагментами · строки 420–468

```
422 Вызывает check_template_parameters()
424 Объявляет — const InputType &matrix(a_matrix.derived());
426 Вызывает EIGEN_USING_STD(abs)
427 Вызывает eigen_assert(matrix.cols() == matrix.rows())
428 Вызывает eigen_assert((options&~(EigVecMask|GenEigMask))==0 && (options&EigVecMask)!=EigVecMask && "invalid option parameter")
431 Объявляет — bool computeEigenvectors = (options&ComputeEigenvectors)==ComputeEigenvectors;
432 Объявляет — Index n = matrix.cols();
433 Вызывает m_eivalues.resize(n,1)
435 Если (n==1)
437   Записывает в m_eivec значение matrix
438   Записывает в m_eivalues.coeffRef(0,0) значение numext::real(m_eivec.coeff(0,0))
439   Если (computeEigenvectors)
440     Вызывает m_eivec.setOnes(n,n)
441   Записывает в m_info значение Success
442   Записывает в m_isInitialized значение true
443   Записывает в m_eigenvectorsOk значение computeEigenvectors
444   Возвращает *this
448 Объявляет — RealVectorType& diag = m_eivalues;
449 Объявляет — EigenvectorsType& mat = m_eivec;
452 Записывает в mat значение matrix.template triangularView<Lower>()
453 Объявляет — RealScalar scale = mat.cwiseAbs().maxCoeff();
454 Если (scale==RealScalar(0))
454   Записывает в scale значение RealScalar(1)
455 Обновляет mat.template triangularView<Lower>() операцией /= с scale
456 Вызывает m_subdiag.resize(n-1)
457 Вызывает m_hcoeffs.resize(n-1)
458 Вызывает internal::tridiagonalization_inplace(mat, diag, m_subdiag, m_hcoeffs, computeEigenvectors)
460 Записывает в m_info значение internal::computeFromTridiagonal_impl(diag, m_subdiag, m_maxIterations, computeEigenvectors, m_eivec)
463 Обновляет m_eivalues операцией *= с scale
465 Записывает в m_isInitialized значение true
466 Записывает в m_eigenvectorsOk значение computeEigenvectors
467 Возвращает *this
```

<a id="sym-1796322"></a>

## Eigen::SelfAdjointEigenSolver::computeFromTridiagonal

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 472 · function

```
SelfAdjointEigenSolver<MatrixType> & Eigen::SelfAdjointEigenSolver::computeFromTridiagonal(const RealVectorType & diag,const SubDiagonalType & subdiag,int options)
```

AST · строки 472–488

```
475 Объявляет — bool computeEigenvectors = (options&ComputeEigenvectors)==ComputeEigenvectors;
477 Записывает в m_eivalues значение diag
478 Записывает в m_subdiag значение subdiag
479 Если (computeEigenvectors)
481   Вызывает m_eivec.setIdentity(diag.size(), diag.size())
483 Записывает в m_info значение internal::computeFromTridiagonal_impl(m_eivalues, m_subdiag, m_maxIterations, computeEigenvectors, m_eivec)
485 Записывает в m_isInitialized значение true
486 Записывает в m_eigenvectorsOk значение computeEigenvectors
487 Возвращает *this
```

<a id="sym-1796323"></a>

## Eigen::internal::computeFromTridiagonal_impl

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 504 · function

```
EIGEN_DEVICE_FUNC ComputationInfo Eigen::internal::computeFromTridiagonal_impl(DiagType & diag,SubDiagType & subdiag,const Index maxIterations,bool computeEigenvectors,MatrixType & eivec)
```

AST · строки 504–573

```
506 Объявляет — ComputationInfo info;
507 Операция — typedef typename MatrixType::Scalar Scalar;
509 Объявляет — Index n = diag.size();
510 Объявляет — Index end = n-1;
511 Объявляет — Index start = 0;
512 Объявляет — Index iter = 0;
514 Операция — typedef typename DiagType::RealScalar RealScalar;
515 Объявляет — const RealScalar considerAsZero = (std::numeric_limits<RealScalar>::min)();
516 Объявляет — const RealScalar precision_inv = RealScalar(1)/NumTraits<RealScalar>::epsilon();
517 Цикл с условием — while (end>0)
519   Цикл — for (Index i = start; i<end; ++i)
520     Если (numext::abs(subdiag[i]) < considerAsZero)
521       Записывает в subdiag[i] значение RealScalar(0)
522     Иначе
525       Объявляет — const RealScalar scaled_subdiag = precision_inv * subdiag[i];
526       Если (scaled_subdiag * scaled_subdiag <= (numext::abs(diag[i])+numext::abs(diag[i+1])))
527         Записывает в subdiag[i] значение RealScalar(0)
533   Цикл с условием — while (end>0 && subdiag[end-1]==RealScalar(0))
535     Операция — end--
537   Если (end<=0)
538     Выходит из ближайшего цикла или switch — break;
541   Операция — iter++
542   Если (iter > maxIterations * n)
542     Выходит из ближайшего цикла или switch — break;
544   Записывает в start значение end - 1
545   Цикл с условием — while (start>0 && subdiag[start-1]!=0)
546     Операция — start--
548   Вызывает internal::tridiagonal_qr_step<MatrixType::Flags&RowMajorBit ? RowMajor : ColMajor>(diag.data(), subdiag.data(), start, end, computeEigenvectors ? eivec.data() : (Scalar*)0, n)
550 Если (iter <= maxIterations * n)
551   Записывает в info значение Success
552 Иначе
553   Записывает в info значение NoConvergence
558 Если (info == Success)
560   Цикл — for (Index i = 0; i < n-1; ++i)
562     Объявляет — Index k;
563     Вызывает diag.segment(i,n-i).minCoeff(&k)
564     Если (k > 0)
566       Вызывает numext::swap(diag[i], diag[k+i])
567       Если (computeEigenvectors)
568         Вызывает eivec.col(i).swap(eivec.col(k+i))
572 Возвращает info
```

<a id="sym-1796324"></a>

## Eigen::internal::direct_selfadjoint_eigenvalues::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 578 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::direct_selfadjoint_eigenvalues::run(SolverType & eig,const typename SolverType::MatrixType & A,int options)
```

Передаёт управление eig.compute с аргументами A,options. Сам вызов записан как отдельная инструкция.

AST · строки 578–579

```
579 Вызывает eig.compute(A,options)
```

<a id="sym-1796325"></a>

## Eigen::internal::direct_selfadjoint_eigenvalues::computeRoots

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 595 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::direct_selfadjoint_eigenvalues::computeRoots(const MatrixType & m,VectorType & roots)
```

AST с фрагментами · строки 595–631

```
597 Вызывает EIGEN_USING_STD(sqrt)
598 Вызывает EIGEN_USING_STD(atan2)
599 Вызывает EIGEN_USING_STD(cos)
600 Фрагмент с неоднозначным синтаксисом — EIGEN_USING_STD(sin) const
601 Объявляет — Scalar s_inv3 = Scalar(1)/Scalar(3);
602 Объявляет — const Scalar s_sqrt3 = sqrt(Scalar(3));
607 Объявляет — Scalar c0 = m(0,0)*m(1,1)*m(2,2) + Scalar(2)*m(1,0)*m(2,0)*m(2,1) - m(0,0)*m(2,1)*m(2,1) - m(1,1)*m(2,0)*m(2,0) - m(2,2)*m(1,0)*m(1,0);
608 Объявляет — Scalar c1 = m(0,0)*m(1,1) - m(1,0)*m(1,0) + m(0,0)*m(2,2) - m(2,0)*m(2,0) + m(1,1)*m(2,2) - m(2,1)*m(2,1);
609 Объявляет — Scalar c2 = m(0,0) + m(1,1) + m(2,2);
613 Объявляет — Scalar c2_over_3 = c2*s_inv3;
614 Объявляет — Scalar a_over_3 = (c2*c2_over_3 - c1)*s_inv3;
615 Записывает в a_over_3 значение numext::maxi(a_over_3, Scalar(0))
617 Объявляет — Scalar half_b = Scalar(0.5)*(c0 + c2_over_3*(Scalar(2)*c2_over_3*c2_over_3 - c1));
619 Объявляет — Scalar q = a_over_3*a_over_3*a_over_3 - half_b*half_b;
620 Записывает в q значение numext::maxi(q, Scalar(0))
623 Объявляет — Scalar rho = sqrt(a_over_3);
624 Объявляет — Scalar theta = atan2(sqrt(q),half_b)*s_inv3;
625 Объявляет — Scalar cos_theta = cos(theta);
626 Объявляет — Scalar sin_theta = sin(theta);
628 Записывает в roots(0) значение c2_over_3 - rho*(cos_theta + s_sqrt3*sin_theta)
629 Записывает в roots(1) значение c2_over_3 - rho*(cos_theta - s_sqrt3*sin_theta)
630 Записывает в roots(2) значение c2_over_3 + Scalar(2)*rho*cos_theta
```

<a id="sym-1796326"></a>

## Eigen::internal::direct_selfadjoint_eigenvalues::extract_kernel

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 634 · function

```
EIGEN_DEVICE_FUNC bool Eigen::internal::direct_selfadjoint_eigenvalues::extract_kernel(MatrixType & mat,Ref<VectorType> res,Ref<VectorType> representative)
```

AST · строки 634–652

```
636 Вызывает EIGEN_USING_STD(abs)
637 Вызывает EIGEN_USING_STD(sqrt)
638 Объявляет — Index i0;
640 Вызывает mat.diagonal().cwiseAbs().maxCoeff(&i0)
643 Записывает в representative значение mat.col(i0)
644 Объявляет — Scalar n0, n1;
645 Объявляет — VectorType c0, c1;
646 Записывает в n0 значение (c0 = representative.cross(mat.col((i0+1)%3))).squaredNorm()
647 Записывает в n1 значение (c1 = representative.cross(mat.col((i0+2)%3))).squaredNorm()
648 Если (n0>n1)
648   Записывает в res значение c0/sqrt(n0)
649 Иначе
649   Записывает в res значение c1/sqrt(n1)
651 Возвращает true
```

<a id="sym-1796327"></a>

## Eigen::internal::direct_selfadjoint_eigenvalues::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 655 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::direct_selfadjoint_eigenvalues::run(SolverType & solver,const MatrixType & mat,int options)
```

AST · строки 655–736

```
657 Вызывает eigen_assert(mat.cols() == 3 && mat.cols() == mat.rows())
658 Вызывает eigen_assert((options&~(EigVecMask|GenEigMask))==0 && (options&EigVecMask)!=EigVecMask && "invalid option parameter")
661 Объявляет — bool computeEigenvectors = (options&ComputeEigenvectors)==ComputeEigenvectors;
663 Объявляет — EigenvectorsType& eivecs = solver.m_eivec;
664 Объявляет — VectorType& eivals = solver.m_eivalues;
667 Объявляет — Scalar shift = mat.trace() / Scalar(3);
669 Объявляет — MatrixType scaledMat = mat.template selfadjointView<Lower>();
670 Обновляет scaledMat.diagonal().array() операцией -= с shift
671 Объявляет — Scalar scale = scaledMat.cwiseAbs().maxCoeff();
672 Если (scale > 0)
672   Обновляет scaledMat операцией /= с scale
675 Вызывает computeRoots(scaledMat,eivals)
678 Если (computeEigenvectors)
680   Если ((eivals(2)-eivals(0))<=Eigen::NumTraits<Scalar>::epsilon())
683     Вызывает eivecs.setIdentity()
685   Иначе
687     Объявляет — MatrixType tmp;
688     Записывает в tmp значение scaledMat
691     Объявляет — Scalar d0 = eivals(2) - eivals(1);
692     Объявляет — Scalar d1 = eivals(1) - eivals(0);
693     Объявляет — Index k(0), l(2);
694     Если (d0 > d1)
696       Вызывает numext::swap(k,l)
697       Записывает в d0 значение d1
702     Обновляет tmp.diagonal().array () операцией -= с eivals(k)
704     Вызывает extract_kernel(tmp, eivecs.col(k), eivecs.col(l))
708     Если (d0<=2*Eigen::NumTraits<Scalar>::epsilon()*d1)
712       Обновляет eivecs.col(l) операцией -= с eivecs.col(k).dot(eivecs.col(l))*eivecs.col(l)
713       Вызывает eivecs.col(l).normalize()
715     Иначе
717       Записывает в tmp значение scaledMat
718       Обновляет tmp.diagonal().array () операцией -= с eivals(l)
720       Объявляет — VectorType dummy;
721       Вызывает extract_kernel(tmp, eivecs.col(l), dummy)
725     Записывает в eivecs.col(1) значение eivecs.col(2).cross(eivecs.col(0)).normalized()
730 Обновляет eivals операцией *= с scale
731 Обновляет eivals.array() операцией += с shift
733 Записывает в solver.m_info значение Success
734 Записывает в solver.m_isInitialized значение true
735 Записывает в solver.m_eigenvectorsOk значение computeEigenvectors
```

<a id="sym-1796328"></a>

## Eigen::internal::direct_selfadjoint_eigenvalues::computeRoots

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 749 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::direct_selfadjoint_eigenvalues::computeRoots(const MatrixType & m,VectorType & roots)
```

AST · строки 749–756

```
751 Вызывает EIGEN_USING_STD(sqrt)
752 Объявляет — const Scalar t0 = Scalar(0.5) * sqrt( numext::abs2(m(0,0)-m(1,1)) + Scalar(4)*numext::abs2(m(1,0)));
753 Объявляет — const Scalar t1 = Scalar(0.5) * (m(0,0) + m(1,1));
754 Записывает в roots(0) значение t1 - t0
755 Записывает в roots(1) значение t1 + t0
```

<a id="sym-1796329"></a>

## Eigen::internal::direct_selfadjoint_eigenvalues::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 759 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::direct_selfadjoint_eigenvalues::run(SolverType & solver,const MatrixType & mat,int options)
```

AST · строки 759–820

```
761 Вызывает EIGEN_USING_STD(sqrt)
762 Вызывает EIGEN_USING_STD(abs)
764 Вызывает eigen_assert(mat.cols() == 2 && mat.cols() == mat.rows())
765 Вызывает eigen_assert((options&~(EigVecMask|GenEigMask))==0 && (options&EigVecMask)!=EigVecMask && "invalid option parameter")
768 Объявляет — bool computeEigenvectors = (options&ComputeEigenvectors)==ComputeEigenvectors;
770 Объявляет — EigenvectorsType& eivecs = solver.m_eivec;
771 Объявляет — VectorType& eivals = solver.m_eivalues;
774 Объявляет — Scalar shift = mat.trace() / Scalar(2);
775 Объявляет — MatrixType scaledMat = mat;
776 Записывает в scaledMat.coeffRef(0,1) значение mat.coeff(1,0)
777 Обновляет scaledMat.diagonal().array() операцией -= с shift
778 Объявляет — Scalar scale = scaledMat.cwiseAbs().maxCoeff();
779 Если (scale > Scalar(0))
780   Обновляет scaledMat операцией /= с scale
783 Вызывает computeRoots(scaledMat,eivals)
786 Если (computeEigenvectors)
788   Если ((eivals(1)-eivals(0))<=abs(eivals(1))*Eigen::NumTraits<Scalar>::epsilon())
790     Вызывает eivecs.setIdentity()
792   Иначе
794     Обновляет scaledMat.diagonal().array () операцией -= с eivals(1)
795     Объявляет — Scalar a2 = numext::abs2(scaledMat(0,0));
796     Объявляет — Scalar c2 = numext::abs2(scaledMat(1,1));
797     Объявляет — Scalar b2 = numext::abs2(scaledMat(1,0));
798     Если (a2>c2)
800       Операция — eivecs.col(1) << -scaledMat(1,0), scaledMat(0,0)
801       Обновляет eivecs.col(1) операцией /= с sqrt(a2+b2)
803     Иначе
805       Операция — eivecs.col(1) << -scaledMat(1,1), scaledMat(1,0)
806       Обновляет eivecs.col(1) операцией /= с sqrt(c2+b2)
809     Операция — eivecs.col(0) << eivecs.col(1).unitOrthogonal()
814 Обновляет eivals операцией *= с scale
815 Обновляет eivals.array() операцией += с shift
817 Записывает в solver.m_info значение Success
818 Записывает в solver.m_isInitialized значение true
819 Записывает в solver.m_eigenvectorsOk значение computeEigenvectors
```

<a id="sym-1796330"></a>

## Eigen::SelfAdjointEigenSolver::computeDirect

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 828 · function

```
EIGEN_DEVICE_FUNC SelfAdjointEigenSolver<MatrixType> & Eigen::SelfAdjointEigenSolver::computeDirect(const MatrixType & matrix,int options)
```

AST · строки 828–832

```
830 Вызывает internal::direct_selfadjoint_eigenvalues<SelfAdjointEigenSolver,Size,NumTraits<Scalar>::IsComplex>::run(*this,matrix,options)
831 Возвращает *this
```

<a id="sym-1796331"></a>

## Eigen::internal::tridiagonal_qr_step

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/SelfAdjointEigenSolver.h, строка 839 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonal_qr_step(RealScalar * diag,RealScalar * subdiag,Index start,Index end,Scalar * matrixQ,Index n)
```

AST · строки 839–898

```
842 Объявляет — RealScalar td = (diag[end-1] - diag[end])*RealScalar(0.5);
843 Объявляет — RealScalar e = subdiag[end-1];
849 Объявляет — RealScalar mu = diag[end];
850 Если (td==RealScalar(0))
851   Обновляет mu операцией -= с numext::abs(e)
852 Иначе
852   Если (e != RealScalar(0))
853     Объявляет — const RealScalar e2 = numext::abs2(e);
854     Объявляет — const RealScalar h = numext::hypot(td,e);
855     Если (e2 == RealScalar(0))
856       Обновляет mu операцией -= с e / ((td + (td>RealScalar(0) ? h : -h)) / e)
857     Иначе
858       Обновляет mu операцией -= с e2 / (td + (td>RealScalar(0) ? h : -h))
862 Объявляет — RealScalar x = diag[start] - mu;
863 Объявляет — RealScalar z = subdiag[start];
866 Цикл — for (Index k = start; k < end && z != RealScalar(0); ++k)
868   Объявляет — JacobiRotation<RealScalar> rot;
869   Вызывает rot.makeGivens(x, z)
872   Объявляет — RealScalar sdk = rot.s() * diag[k] + rot.c() * subdiag[k];
873   Объявляет — RealScalar dkp1 = rot.s() * subdiag[k] + rot.c() * diag[k+1];
875   Записывает в diag[k] значение rot.c() * (rot.c() * diag[k] - rot.s() * subdiag[k]) - rot.s() * (rot.c() * subdiag[k] - rot.s() * diag[k+1])
876   Записывает в diag[k+1] значение rot.s() * sdk + rot.c() * dkp1
877   Записывает в subdiag[k] значение rot.c() * sdk - rot.s() * dkp1
879   Если (k > start)
880     Записывает в subdiag[k - 1] значение rot.c() * subdiag[k-1] - rot.s() * z
883   Записывает в x значение subdiag[k]
884   Если (k < end - 1)
886     Записывает в z значение -rot.s() * subdiag[k+1]
887     Записывает в subdiag[k + 1] значение rot.c() * subdiag[k+1]
891   Если (matrixQ)
894     Объявляет — Map<Matrix<Scalar,Dynamic,Dynamic,StorageOrder> > q(matrixQ,n,n);
895     Вызывает q.applyOnTheRight(k,k+1,rot)
```

<a id="sym-1796332"></a>

## Eigen::internal::tridiagonalization_inplace

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 29 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonalization_inplace(MatrixType & matA,CoeffVectorType & hCoeffs)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796344)

<a id="sym-1796333"></a>

## Eigen::Tridiagonalization::Tridiagonalization

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 114 · function

```
Eigen::Tridiagonalization::Tridiagonalization(Index size=Size==Dynamic?2:Size)
```

AST · строки 114–118

```
115 Инициализирует — : m_matrix(size,size), m_hCoeffs(size > 1 ? size-1 : 1), m_isInitialized(false)
118 Пустое тело функции.
```

<a id="sym-1796334"></a>

## Eigen::Tridiagonalization::Tridiagonalization

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 131 · function

```
Eigen::Tridiagonalization::Tridiagonalization(const EigenBase<InputType> & matrix)
```

AST · строки 131–138

```
132 Инициализирует — : m_matrix(matrix.derived()), m_hCoeffs(matrix.cols() > 1 ? matrix.cols()-1 : 1), m_isInitialized(false)
136 Вызывает internal::tridiagonalization_inplace(m_matrix, m_hCoeffs)
137 Записывает в m_isInitialized значение true
```

<a id="sym-1796335"></a>

## Eigen::Tridiagonalization::compute

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 158 · function

```
Tridiagonalization & Eigen::Tridiagonalization::compute(const EigenBase<InputType> & matrix)
```

Границы Ctags · строки 158–165

```
160 Записывает в m_matrix значение matrix.derived()
161 Вызывает m_hCoeffs.resize(matrix.rows()-1, 1)
162 Вызывает internal::tridiagonalization_inplace(m_matrix, m_hCoeffs)
163 Записывает в m_isInitialized значение true
164 Возвращает *this
```

<a id="sym-1796336"></a>

## Eigen::Tridiagonalization::householderCoefficients

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 183 · function

```
CoeffVectorType Eigen::Tridiagonalization::householderCoefficients() const
```

AST · строки 183–187

```
185 Вызывает eigen_assert(m_isInitialized && "Tridiagonalization is not initialized.")
186 Возвращает m_hCoeffs
```

<a id="sym-1796337"></a>

## Eigen::Tridiagonalization::packedMatrix

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 220 · function

```
const MatrixType & Eigen::Tridiagonalization::packedMatrix() const
```

Границы Ctags · строки 220–224

```
222 Вызывает eigen_assert(m_isInitialized && "Tridiagonalization is not initialized.")
223 Возвращает m_matrix
```

<a id="sym-1796338"></a>

## Eigen::Tridiagonalization::matrixQ

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 241 · function

```
HouseholderSequenceType Eigen::Tridiagonalization::matrixQ() const
```

AST · строки 241–247

```
243 Вызывает eigen_assert(m_isInitialized && "Tridiagonalization is not initialized.")
244 Возвращает HouseholderSequenceType(m_matrix, m_hCoeffs.conjugate()) .setLength(m_matrix.rows() - 1) .setShift(1)
```

<a id="sym-1796339"></a>

## Eigen::Tridiagonalization::matrixT

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 266 · function

```
MatrixTReturnType Eigen::Tridiagonalization::matrixT() const
```

AST · строки 266–270

```
268 Вызывает eigen_assert(m_isInitialized && "Tridiagonalization is not initialized.")
269 Возвращает MatrixTReturnType(m_matrix.real())
```

<a id="sym-1796340"></a>

## Eigen::Tridiagonalization::diagonal

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 285 · prototype

```
DiagonalReturnType Eigen::Tridiagonalization::diagonal() const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796342)

Комментарий исходника

```
\brief Returns the diagonal of the tridiagonal matrix T in the decomposition.

\returns expression representing the diagonal of T

\pre Either the constructor Tridiagonalization(const MatrixType&) or
the member function compute(const MatrixType&) has been called before
to compute the tridiagonal decomposition of a matrix.

Example: \include Tridiagonalization_diagonal.cpp
Output: \verbinclude Tridiagonalization_diagonal.out

\sa matrixT(), subDiagonal()
```

<a id="sym-1796341"></a>

## Eigen::Tridiagonalization::subDiagonal

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 297 · prototype

```
SubDiagonalReturnType Eigen::Tridiagonalization::subDiagonal() const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796343)

Комментарий исходника

```
\brief Returns the subdiagonal of the tridiagonal matrix T in the decomposition.

\returns expression representing the subdiagonal of T

\pre Either the constructor Tridiagonalization(const MatrixType&) or
the member function compute(const MatrixType&) has been called before
to compute the tridiagonal decomposition of a matrix.

\sa diagonal() for an example, matrixT()
```

<a id="sym-1796342"></a>

## Eigen::Tridiagonalization::diagonal

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 308 · function

```
Tridiagonalization<MatrixType>::DiagonalReturnType Eigen::Tridiagonalization::diagonal() const
```

AST · строки 308–312

```
310 Вызывает eigen_assert(m_isInitialized && "Tridiagonalization is not initialized.")
311 Возвращает m_matrix.diagonal().real()
```

<a id="sym-1796343"></a>

## Eigen::Tridiagonalization::subDiagonal

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 316 · function

```
Tridiagonalization<MatrixType>::SubDiagonalReturnType Eigen::Tridiagonalization::subDiagonal() const
```

AST · строки 316–320

```
318 Вызывает eigen_assert(m_isInitialized && "Tridiagonalization is not initialized.")
319 Возвращает m_matrix.template diagonal<-1>().real()
```

<a id="sym-1796344"></a>

## Eigen::internal::tridiagonalization_inplace

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 349 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonalization_inplace(MatrixType & matA,CoeffVectorType & hCoeffs)
```

AST · строки 349–380

```
351 Объявляет — using numext::conj;
352 Операция — typedef typename MatrixType::Scalar Scalar;
353 Операция — typedef typename MatrixType::RealScalar RealScalar;
354 Объявляет — Index n = matA.rows();
355 Вызывает eigen_assert(n==matA.cols())
356 Вызывает eigen_assert(n==hCoeffs.size()+1 || n==1)
358 Цикл — for (Index i = 0; i<n-1; ++i)
360   Объявляет — Index remainingSize = n-i-1;
361   Объявляет — RealScalar beta;
362   Объявляет — Scalar h;
363   Вызывает matA.col(i).tail(remainingSize).makeHouseholderInPlace(h, beta)
367   Записывает в matA.col(i).coeffRef(i+1) значение 1
369   Записывает в hCoeffs.tail(n-i-1).noalias() значение (matA.bottomRightCorner(remainingSize,remainingSize).template selfadjointView<Lower>() * (conj(h) * matA.col(i).tail(remainingSize)))
372   Обновляет hCoeffs.tail(n-i-1) операцией += с (conj(h)*RealScalar(-0.5)*(hCoeffs.tail(remainingSize).dot(matA.col(i).tail(remainingSize)))) * matA.col(i).tail(n-i-1)
374   Вызывает matA.bottomRightCorner(remainingSize, remainingSize).template selfadjointView<Lower>() .rankUpdate(matA.col(i).tail(remainingSize), hCoeffs.tail(remainingSize), Scalar(-1))
377   Записывает в matA.col(i).coeffRef(i+1) значение beta
378   Записывает в hCoeffs.coeffRef(i) значение h
```

<a id="sym-1796345"></a>

## Eigen::internal::tridiagonalization_inplace

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 430 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonalization_inplace(MatrixType & mat,DiagonalType & diag,SubDiagonalType & subdiag,CoeffVectorType & hcoeffs,bool extractQ)
```

AST · строки 430–435

```
433 Вызывает eigen_assert(mat.cols()==mat.rows() && diag.size()==mat.rows() && subdiag.size()==mat.rows()-1)
434 Вызывает tridiagonalization_inplace_selector<MatrixType>::run(mat, diag, subdiag, hcoeffs, extractQ)
```

<a id="sym-1796346"></a>

## Eigen::internal::tridiagonalization_inplace_selector::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 447 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonalization_inplace_selector::run(MatrixType & mat,DiagonalType & diag,SubDiagonalType & subdiag,CoeffVectorType & hCoeffs,bool extractQ)
```

AST · строки 447–456

```
449 Вызывает tridiagonalization_inplace(mat, hCoeffs)
450 Записывает в diag значение mat.diagonal().real()
451 Записывает в subdiag значение mat.template diagonal<-1>().real()
452 Если (extractQ)
453   Записывает в mat значение HouseholderSequenceType(mat, hCoeffs.conjugate()) .setLength(mat.rows() - 1) .setShift(1)
```

<a id="sym-1796347"></a>

## Eigen::internal::tridiagonalization_inplace_selector::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 470 · function

```
void Eigen::internal::tridiagonalization_inplace_selector::run(MatrixType & mat,DiagonalType & diag,SubDiagonalType & subdiag,CoeffVectorType &,bool extractQ)
```

AST · строки 470–503

```
472 Объявляет — using std::sqrt;
473 Объявляет — const RealScalar tol = (std::numeric_limits<RealScalar>::min)();
474 Записывает в diag[0] значение mat(0,0)
475 Объявляет — RealScalar v1norm2 = numext::abs2(mat(2,0));
476 Если (v1norm2 <= tol)
478   Записывает в diag[1] значение mat(1,1)
479   Записывает в diag[2] значение mat(2,2)
480   Записывает в subdiag[0] значение mat(1,0)
481   Записывает в subdiag[1] значение mat(2,1)
482   Если (extractQ)
483     Вызывает mat.setIdentity()
485 Иначе
487   Объявляет — RealScalar beta = sqrt(numext::abs2(mat(1,0)) + v1norm2);
488   Объявляет — RealScalar invBeta = RealScalar(1)/beta;
489   Объявляет — Scalar m01 = mat(1,0) * invBeta;
490   Объявляет — Scalar m02 = mat(2,0) * invBeta;
491   Объявляет — Scalar q = RealScalar(2)*m01*mat(2,1) + m02*(mat(2,2) - mat(1,1));
492   Записывает в diag[1] значение mat(1,1) + m02*q
493   Записывает в diag[2] значение mat(2,2) - m02*q
494   Записывает в subdiag[0] значение beta
495   Записывает в subdiag[1] значение mat(2,1) - m01 * q
496   Если (extractQ)
498     Операция — mat << 1, 0, 0, 0, m01, m02, 0, m02, -m01
```

<a id="sym-1796348"></a>

## Eigen::internal::tridiagonalization_inplace_selector::run

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 516 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::tridiagonalization_inplace_selector::run(MatrixType & mat,DiagonalType & diag,SubDiagonalType &,CoeffVectorType &,bool extractQ)
```

AST · строки 516–521

```
518 Записывает в diag(0,0) значение numext::real(mat(0,0))
519 Если (extractQ)
520   Записывает в mat(0,0) значение Scalar(1)
```

<a id="sym-1796349"></a>

## Eigen::internal::TridiagonalizationMatrixTReturnType::TridiagonalizationMatrixTReturnType

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 539 · function

```
Eigen::internal::TridiagonalizationMatrixTReturnType::TridiagonalizationMatrixTReturnType(const MatrixType & mat)
```

AST · строки 539–539

```
539 Инициализирует — : m_matrix(mat)
539 Пустое тело функции.
```

<a id="sym-1796350"></a>

## Eigen::internal::TridiagonalizationMatrixTReturnType::evalTo

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 542 · function

```
void Eigen::internal::TridiagonalizationMatrixTReturnType::evalTo(ResultType & result) const
```

AST · строки 542–548

```
544 Вызывает result.setZero()
545 Записывает в result.template diagonal<1>() значение m_matrix.template diagonal<-1>().conjugate()
546 Записывает в result.diagonal() значение m_matrix.diagonal()
547 Записывает в result.template diagonal<-1>() значение m_matrix.template diagonal<-1>()
```

<a id="sym-1796351"></a>

## Eigen::internal::TridiagonalizationMatrixTReturnType::rows

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 550 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::TridiagonalizationMatrixTReturnType::rows() const
```

Возвращает результат m_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 550–550

```
550 Возвращает m_matrix.rows()
```

<a id="sym-1796352"></a>

## Eigen::internal::TridiagonalizationMatrixTReturnType::cols

Source/ThirdParty/Eigen/Eigen/src/Eigenvalues/Tridiagonalization.h, строка 551 · function

```
EIGEN_CONSTEXPR Index Eigen::internal::TridiagonalizationMatrixTReturnType::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 551–551

```
551 Возвращает m_matrix.cols()
```

<a id="sym-1796353"></a>

## Eigen::AlignedBox::AlignedBox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 101 · function

```
EIGEN_DEVICE_FUNC Eigen::AlignedBox::AlignedBox()
```

AST · строки 101–102

```
102 Если (EIGEN_CONST_CONDITIONAL(AmbientDimAtCompileTime!=Dynamic))
102   Вызывает setEmpty()
```

<a id="sym-1796354"></a>

## Eigen::AlignedBox::AlignedBox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 105 · function

```
EIGEN_DEVICE_FUNC Eigen::AlignedBox::AlignedBox(Index _dim)
```

Передаёт управление setEmpty без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 105–106

```
106 Вызывает setEmpty()
```

<a id="sym-1796355"></a>

## Eigen::AlignedBox::AlignedBox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 111 · function

```
EIGEN_DEVICE_FUNC Eigen::AlignedBox::AlignedBox(const OtherVectorType1 & _min,const OtherVectorType2 & _max)
```

Границы Ctags · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-1796356"></a>

## Eigen::AlignedBox::AlignedBox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 115 · function

```
EIGEN_DEVICE_FUNC Eigen::AlignedBox::AlignedBox(const MatrixBase<Derived> & p)
```

Границы Ctags · строки 115–116

```
116 Пустое тело функции.
```

<a id="sym-1796357"></a>

## Eigen::AlignedBox::~AlignedBox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 118 · function

```
EIGEN_DEVICE_FUNC Eigen::AlignedBox::~AlignedBox()
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1796358"></a>

## Eigen::AlignedBox::dim

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 121 · function

```
EIGEN_DEVICE_FUNC Index Eigen::AlignedBox::dim() const
```

AST · строки 121–121

```
121 Возвращает AmbientDimAtCompileTime==Dynamic ? m_min.size() : Index(AmbientDimAtCompileTime)
```

<a id="sym-1796359"></a>

## Eigen::AlignedBox::isNull

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 124 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AlignedBox::isNull() const
```

Возвращает результат isEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–124

```
124 Возвращает isEmpty()
```

<a id="sym-1796360"></a>

## Eigen::AlignedBox::setNull

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 127 · function

```
EIGEN_DEVICE_FUNC void Eigen::AlignedBox::setNull()
```

Передаёт управление setEmpty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 127–127

```
127 Вызывает setEmpty()
```

<a id="sym-1796361"></a>

## Eigen::AlignedBox::isEmpty

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 131 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AlignedBox::isEmpty() const
```

AST · строки 131–131

```
131 Возвращает (m_min.array() > m_max.array()).any()
```

<a id="sym-1796362"></a>

## Eigen::AlignedBox::setEmpty

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 135 · function

```
EIGEN_DEVICE_FUNC void Eigen::AlignedBox::setEmpty()
```

AST · строки 135–139

```
137 Вызывает m_min.setConstant( ScalarTraits::highest() )
138 Вызывает m_max.setConstant( ScalarTraits::lowest() )
```

<a id="sym-1796363"></a>

## Eigen::AlignedBox::EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 151 · function

```
EIGEN_DEVICE_FUNC const Eigen::AlignedBox::EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE(VectorTypeSum,RealScalar,quotient)
```

Границы Ctags · строки 151–153

```
153 Возвращает (m_min+m_max)/RealScalar(2)
```

<a id="sym-1796364"></a>

## Eigen::AlignedBox::sizes

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 159 · function

```
EIGEN_DEVICE_FUNC const CwiseBinaryOp<internal::scalar_difference_op<Scalar,Scalar>,const VectorType,const VectorType> Eigen::AlignedBox::sizes() const
```

AST · строки 159–160

```
160 Возвращает m_max - m_min
```

<a id="sym-1796365"></a>

## Eigen::AlignedBox::volume

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 163 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::AlignedBox::volume() const
```

AST · строки 163–164

```
164 Возвращает sizes().prod()
```

<a id="sym-1796366"></a>

## Eigen::AlignedBox::diagonal

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 170 · function

```
EIGEN_DEVICE_FUNC CwiseBinaryOp<internal::scalar_difference_op<Scalar,Scalar>,const VectorType,const VectorType> Eigen::AlignedBox::diagonal() const
```

Возвращает результат sizes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–171

```
171 Возвращает sizes()
```

<a id="sym-1796367"></a>

## Eigen::AlignedBox::corner

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 182 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::AlignedBox::corner(CornerType corner) const
```

AST · строки 182–196

```
184 Вызывает EIGEN_STATIC_ASSERT(_AmbientDim <= 3, THIS_METHOD_IS_ONLY_FOR_VECTORS_OF_A_SPECIFIC_SIZE)
186 Объявляет — VectorType res;
188 Объявляет — Index mult = 1;
189 Цикл — for(Index d=0; d<dim(); ++d)
191   Если ( mult & corner )
191     Записывает в res[d] значение m_max[d]
192   Иначе
192     Записывает в res[d] значение m_min[d]
193   Обновляет mult операцией *= с 2
195 Возвращает res
```

<a id="sym-1796368"></a>

## Eigen::AlignedBox::sample

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 200 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::AlignedBox::sample() const
```

AST · строки 200–214

```
202 Объявляет — VectorType r(dim());
203 Цикл — for(Index d=0; d<dim(); ++d)
205   Если (!ScalarTraits::IsInteger)
207     Записывает в r[d] значение m_min[d] + (m_max[d]-m_min[d]) * internal::random<Scalar>(Scalar(0), Scalar(1))
210   Иначе
211     Записывает в r[d] значение internal::random(m_min[d], m_max[d])
213 Возвращает r
```

<a id="sym-1796369"></a>

## Eigen::AlignedBox::contains

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 218 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AlignedBox::contains(const MatrixBase<Derived> & p) const
```

AST · строки 218–222

```
220 Объявляет — typename internal::nested_eval<Derived,2>::type p_n(p.derived());
221 Возвращает (m_min.array()<=p_n.array()).all() && (p_n.array()<=m_max.array()).all()
```

<a id="sym-1796370"></a>

## Eigen::AlignedBox::contains

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 225 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AlignedBox::contains(const AlignedBox & b) const
```

AST · строки 225–226

```
226 Возвращает (m_min.array()<=(b.min)().array()).all() && ((b.max)().array()<=m_max.array()).all()
```

<a id="sym-1796371"></a>

## Eigen::AlignedBox::intersects

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 230 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AlignedBox::intersects(const AlignedBox & b) const
```

AST · строки 230–231

```
231 Возвращает (m_min.array()<=(b.max)().array()).all() && ((b.min)().array()<=m_max.array()).all()
```

<a id="sym-1796372"></a>

## Eigen::AlignedBox::extend

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 236 · function

```
EIGEN_DEVICE_FUNC AlignedBox & Eigen::AlignedBox::extend(const MatrixBase<Derived> & p)
```

Границы Ctags · строки 236–242

```
238 Объявляет — typename internal::nested_eval<Derived,2>::type p_n(p.derived());
239 Записывает в m_min значение m_min.cwiseMin(p_n)
240 Записывает в m_max значение m_max.cwiseMax(p_n)
241 Возвращает *this
```

<a id="sym-1796373"></a>

## Eigen::AlignedBox::extend

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 246 · function

```
EIGEN_DEVICE_FUNC AlignedBox & Eigen::AlignedBox::extend(const AlignedBox & b)
```

Границы Ctags · строки 246–251

```
248 Записывает в m_min значение m_min.cwiseMin(b.m_min)
249 Записывает в m_max значение m_max.cwiseMax(b.m_max)
250 Возвращает *this
```

<a id="sym-1796374"></a>

## Eigen::AlignedBox::clamp

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 256 · function

```
EIGEN_DEVICE_FUNC AlignedBox & Eigen::AlignedBox::clamp(const AlignedBox & b)
```

Границы Ctags · строки 256–261

```
258 Записывает в m_min значение m_min.cwiseMax(b.m_min)
259 Записывает в m_max значение m_max.cwiseMin(b.m_max)
260 Возвращает *this
```

<a id="sym-1796375"></a>

## Eigen::AlignedBox::intersection

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 266 · function

```
EIGEN_DEVICE_FUNC AlignedBox Eigen::AlignedBox::intersection(const AlignedBox & b) const
```

AST · строки 266–267

```
267 Возвращает AlignedBox(m_min.cwiseMax(b.m_min), m_max.cwiseMin(b.m_max))
```

<a id="sym-1796376"></a>

## Eigen::AlignedBox::merged

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 272 · function

```
EIGEN_DEVICE_FUNC AlignedBox Eigen::AlignedBox::merged(const AlignedBox & b) const
```

AST · строки 272–273

```
273 Возвращает AlignedBox(m_min.cwiseMin(b.m_min), m_max.cwiseMax(b.m_max))
```

<a id="sym-1796377"></a>

## Eigen::AlignedBox::translate

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 277 · function

```
EIGEN_DEVICE_FUNC AlignedBox & Eigen::AlignedBox::translate(const MatrixBase<Derived> & a_t)
```

Границы Ctags · строки 277–283

```
279 Объявляет — const typename internal::nested_eval<Derived,2>::type t(a_t.derived());
280 Обновляет m_min операцией += с t
281 Обновляет m_max операцией += с t
282 Возвращает *this
```

<a id="sym-1796378"></a>

## Eigen::AlignedBox::translated

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 287 · function

```
EIGEN_DEVICE_FUNC AlignedBox Eigen::AlignedBox::translated(const MatrixBase<Derived> & a_t) const
```

AST · строки 287–292

```
289 Объявляет — AlignedBox result(m_min, m_max);
290 Вызывает result.translate(a_t)
291 Возвращает result
```

<a id="sym-1796379"></a>

## Eigen::AlignedBox::squaredExteriorDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 299 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::AlignedBox::squaredExteriorDistance(const MatrixBase<Derived> & p) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796389)

Комментарий исходника

```
\returns the squared distance between the point \a p and the box \c *this,
and zero if \a p is inside the box.
\sa exteriorDistance(const MatrixBase&), squaredExteriorDistance(const AlignedBox&)
```

<a id="sym-1796380"></a>

## Eigen::AlignedBox::squaredExteriorDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 305 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::AlignedBox::squaredExteriorDistance(const AlignedBox & b) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796390)

Комментарий исходника

```
\returns the squared distance between the boxes \a b and \c *this,
and zero if the boxes intersect.
\sa exteriorDistance(const AlignedBox&), squaredExteriorDistance(const MatrixBase&)
```

<a id="sym-1796381"></a>

## Eigen::AlignedBox::exteriorDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 312 · function

```
EIGEN_DEVICE_FUNC NonInteger Eigen::AlignedBox::exteriorDistance(const MatrixBase<Derived> & p) const
```

AST с фрагментами · строки 312–313

```
313 Вызывает EIGEN_USING_STD(sqrt)
313 Возвращает sqrt(NonInteger(squaredExteriorDistance(p)))
```

<a id="sym-1796382"></a>

## Eigen::AlignedBox::exteriorDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 319 · function

```
EIGEN_DEVICE_FUNC NonInteger Eigen::AlignedBox::exteriorDistance(const AlignedBox & b) const
```

AST с фрагментами · строки 319–320

```
320 Вызывает EIGEN_USING_STD(sqrt)
320 Возвращает sqrt(NonInteger(squaredExteriorDistance(b)))
```

<a id="sym-1796383"></a>

## Eigen::AlignedBox::transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 326 · function

```
EIGEN_DEVICE_FUNC void Eigen::AlignedBox::transform(const typename Transform<Scalar,AmbientDimAtCompileTime,Mode,Options>::TranslationType & translation)
```

Передаёт управление this->translate с аргументами translation. Сам вызов записан как отдельная инструкция.

AST · строки 326–330

```
329 Вызывает this->translate(translation)
```

<a id="sym-1796384"></a>

## Eigen::AlignedBox::transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 339 · function

```
EIGEN_DEVICE_FUNC void Eigen::AlignedBox::transform(const Transform<Scalar,AmbientDimAtCompileTime,Mode,Options> & transform)
```

AST · строки 339–357

```
342 Вызывает EIGEN_STATIC_ASSERT(Mode == Affine || Mode == AffineCompact || Mode == Isometry, THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS)
350 Объявляет — const VectorType rotated_extent_2 = transform.linear().cwiseAbs() * sizes();
352 Объявляет — const VectorType rotated_center_2 = transform.linear() * (this->m_max + this->m_min) + Scalar(2) * transform.translation();
355 Записывает в this->m_max значение (rotated_center_2 + rotated_extent_2) / Scalar(2)
356 Записывает в this->m_min значение (rotated_center_2 - rotated_extent_2) / Scalar(2)
```

<a id="sym-1796385"></a>

## Eigen::AlignedBox::transformed

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 364 · function

```
EIGEN_DEVICE_FUNC AlignedBox Eigen::AlignedBox::transformed(const Transform<Scalar,AmbientDimAtCompileTime,Mode,Options> & transform) const
```

AST · строки 364–369

```
366 Объявляет — AlignedBox result(m_min, m_max);
367 Вызывает result.transform(transform)
368 Возвращает result
```

<a id="sym-1796386"></a>

## Eigen::AlignedBox::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 378 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<AlignedBox,AlignedBox<NewScalarType,AmbientDimAtCompileTime>>::type Eigen::AlignedBox::cast() const
```

Границы Ctags с фрагментами · строки 378–382

```
380 Возвращает typename internal::cast_return_type<AlignedBox, AlignedBox<NewScalarType,AmbientDimAtCompileTime> >::type(*this)
```

<a id="sym-1796387"></a>

## Eigen::AlignedBox::AlignedBox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 386 · function

```
EIGEN_DEVICE_FUNC Eigen::AlignedBox::AlignedBox(const AlignedBox<OtherScalarType,AmbientDimAtCompileTime> & other)
```

AST · строки 386–390

```
388 Записывает в m_min значение (other.min)().template cast<Scalar>()
389 Записывает в m_max значение (other.max)().template cast<Scalar>()
```

<a id="sym-1796388"></a>

## Eigen::AlignedBox::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 396 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AlignedBox::isApprox(const AlignedBox & other,const RealScalar & prec=ScalarTraits::dummy_precision ()) const
```

AST · строки 396–397

```
397 Возвращает m_min.isApprox(other.m_min, prec) && m_max.isApprox(other.m_max, prec)
```

<a id="sym-1796389"></a>

## Eigen::AlignedBox::squaredExteriorDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 408 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::AlignedBox::squaredExteriorDistance(const MatrixBase<Derived> & a_p) const
```

AST · строки 408–427

```
410 Объявляет — typename internal::nested_eval<Derived,2*AmbientDim>::type p(a_p.derived());
411 Объявляет — Scalar dist2(0);
412 Объявляет — Scalar aux;
413 Цикл — for (Index k=0; k<dim(); ++k)
415   Если ( m_min[k] > p[k] )
417     Записывает в aux значение m_min[k] - p[k]
418     Обновляет dist2 операцией += с aux*aux
420   Иначе
420     Если ( p[k] > m_max[k] )
422       Записывает в aux значение p[k] - m_max[k]
423       Обновляет dist2 операцией += с aux*aux
426 Возвращает dist2
```

<a id="sym-1796390"></a>

## Eigen::AlignedBox::squaredExteriorDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/AlignedBox.h, строка 430 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::AlignedBox::squaredExteriorDistance(const AlignedBox & b) const
```

AST · строки 430–448

```
432 Объявляет — Scalar dist2(0);
433 Объявляет — Scalar aux;
434 Цикл — for (Index k=0; k<dim(); ++k)
436   Если ( m_min[k] > b.m_max[k] )
438     Записывает в aux значение m_min[k] - b.m_max[k]
439     Обновляет dist2 операцией += с aux*aux
441   Иначе
441     Если ( b.m_min[k] > m_max[k] )
443       Записывает в aux значение b.m_min[k] - m_max[k]
444       Обновляет dist2 операцией += с aux*aux
447 Возвращает dist2
```

<a id="sym-1796391"></a>

## Eigen::AngleAxis::AngleAxis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 72 · function

```
EIGEN_DEVICE_FUNC Eigen::AngleAxis::AngleAxis()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1796392"></a>

## Eigen::AngleAxis::AngleAxis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 80 · function

```
EIGEN_DEVICE_FUNC Eigen::AngleAxis::AngleAxis(const Scalar & angle,const MatrixBase<Derived> & axis)
```

AST · строки 80–80

```
80 Инициализирует — : m_axis(axis), m_angle(angle)
80 Пустое тело функции.
```

<a id="sym-1796393"></a>

## Eigen::AngleAxis::AngleAxis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 85 · function

```
EIGEN_DEVICE_FUNC Eigen::AngleAxis::AngleAxis(const QuaternionBase<QuatDerived> & q)
```

AST · строки 85–85

```
85 Записывает в *this значение q
```

<a id="sym-1796394"></a>

## Eigen::AngleAxis::AngleAxis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 88 · function

```
EIGEN_DEVICE_FUNC Eigen::AngleAxis::AngleAxis(const MatrixBase<Derived> & m)
```

AST · строки 88–88

```
88 Записывает в *this значение m
```

<a id="sym-1796395"></a>

## Eigen::AngleAxis::angle

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 91 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::AngleAxis::angle() const
```

AST · строки 91–91

```
91 Возвращает m_angle
```

<a id="sym-1796396"></a>

## Eigen::AngleAxis::angle

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 93 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::AngleAxis::angle()
```

Границы Ctags · строки 93–93

```
93 Возвращает m_angle
```

<a id="sym-1796397"></a>

## Eigen::AngleAxis::axis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 96 · function

```
EIGEN_DEVICE_FUNC const Vector3 & Eigen::AngleAxis::axis() const
```

Границы Ctags · строки 96–96

```
96 Возвращает m_axis
```

<a id="sym-1796398"></a>

## Eigen::AngleAxis::axis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 101 · function

```
EIGEN_DEVICE_FUNC Vector3 & Eigen::AngleAxis::axis()
```

Границы Ctags · строки 101–101

```
101 Возвращает m_axis
```

<a id="sym-1796399"></a>

## Eigen::AngleAxis::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 104 · function

```
EIGEN_DEVICE_FUNC QuaternionType Eigen::AngleAxis::operator *(const AngleAxis & other) const
```

AST · строки 104–105

```
105 Возвращает QuaternionType(*this) * QuaternionType(other)
```

<a id="sym-1796400"></a>

## Eigen::AngleAxis::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 108 · function

```
EIGEN_DEVICE_FUNC QuaternionType Eigen::AngleAxis::operator *(const QuaternionType & other) const
```

AST · строки 108–109

```
109 Возвращает QuaternionType(*this) * other
```

<a id="sym-1796401"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 112 · function

```
EIGEN_DEVICE_FUNC QuaternionType Eigen::operator *(const QuaternionType & a,const AngleAxis & b)
```

AST · строки 112–113

```
113 Возвращает a * QuaternionType(b)
```

<a id="sym-1796402"></a>

## Eigen::AngleAxis::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 116 · function

```
EIGEN_DEVICE_FUNC AngleAxis Eigen::AngleAxis::inverse() const
```

Возвращает результат AngleAxis с аргументами -m_angle, m_axis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–117

```
117 Возвращает AngleAxis(-m_angle, m_axis)
```

<a id="sym-1796403"></a>

## Eigen::AngleAxis::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 120 · prototype

```
EIGEN_DEVICE_FUNC AngleAxis & Eigen::AngleAxis::operator =(const QuaternionBase<QuatDerived> & q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796404"></a>

## Eigen::AngleAxis::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 122 · prototype

```
EIGEN_DEVICE_FUNC AngleAxis & Eigen::AngleAxis::operator =(const MatrixBase<Derived> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796405"></a>

## Eigen::AngleAxis::fromRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 125 · prototype

```
EIGEN_DEVICE_FUNC AngleAxis & Eigen::AngleAxis::fromRotationMatrix(const MatrixBase<Derived> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796406"></a>

## Eigen::AngleAxis::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 126 · prototype

```
EIGEN_DEVICE_FUNC Matrix3 Eigen::AngleAxis::toRotationMatrix(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796407"></a>

## Eigen::AngleAxis::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 134 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<AngleAxis,AngleAxis<NewScalarType>>::type Eigen::AngleAxis::cast() const
```

AST с фрагментами · строки 134–135

```
135 Возвращает typename internal::cast_return_type<AngleAxis,AngleAxis<NewScalarType> >::type(*this)
```

<a id="sym-1796408"></a>

## Eigen::AngleAxis::AngleAxis

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 139 · function

```
EIGEN_DEVICE_FUNC Eigen::AngleAxis::AngleAxis(const AngleAxis<OtherScalarType> & other)
```

AST · строки 139–143

```
141 Записывает в m_axis значение other.axis().template cast<Scalar>()
142 Записывает в m_angle значение Scalar(other.angle())
```

<a id="sym-1796409"></a>

## Eigen::AngleAxis::Identity

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 145 · function

```
EIGEN_DEVICE_FUNC const AngleAxis Eigen::AngleAxis::Identity()
```

AST · строки 145–145

```
145 Возвращает AngleAxis(Scalar(0), Vector3::UnitX())
```

<a id="sym-1796410"></a>

## Eigen::AngleAxis::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 151 · function

```
EIGEN_DEVICE_FUNC bool Eigen::AngleAxis::isApprox(const AngleAxis & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 151–152

```
152 Возвращает m_axis.isApprox(other.m_axis, prec) && internal::isApprox(m_angle,other.m_angle, prec)
```

<a id="sym-1796411"></a>

## Eigen::AngleAxis::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 170 · function

```
EIGEN_DEVICE_FUNC AngleAxis<Scalar> & Eigen::AngleAxis::operator =(const QuaternionBase<QuatDerived> & q)
```

Границы Ctags с фрагментами · строки 170–191

```
172 Вызывает EIGEN_USING_STD(atan2)
173 Вызывает EIGEN_USING_STD(abs)
174 Объявляет — Scalar n = q.vec().norm();
175 Если (n<NumTraits<Scalar>::epsilon())
176   Записывает в n значение q.vec().stableNorm()
178 Если (n != Scalar(0))
180   Записывает в m_angle значение Scalar(2)*atan2(n, abs(q.w()))
181   Если (q.w() < Scalar(0))
182     Записывает в n значение -n
183   Записывает в m_axis значение q.vec() / n
185 Иначе
187   Записывает в m_angle значение Scalar(0)
188   Операция — m_axis << Scalar(1), Scalar(0), Scalar(0)
190 Возвращает *this
```

<a id="sym-1796412"></a>

## Eigen::AngleAxis::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 197 · function

```
EIGEN_DEVICE_FUNC AngleAxis<Scalar> & Eigen::AngleAxis::operator =(const MatrixBase<Derived> & mat)
```

Границы Ctags · строки 197–202

```
201 Возвращает *this = QuaternionType(mat)
```

<a id="sym-1796413"></a>

## Eigen::AngleAxis::fromRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 209 · function

```
EIGEN_DEVICE_FUNC AngleAxis<Scalar> & Eigen::AngleAxis::fromRotationMatrix(const MatrixBase<Derived> & mat)
```

Границы Ctags · строки 209–212

```
211 Возвращает *this = QuaternionType(mat)
```

<a id="sym-1796414"></a>

## Eigen::AngleAxis::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/AngleAxis.h, строка 218 · function

```
AngleAxis<Scalar>::Matrix3 EIGEN_DEVICE_FUNC Eigen::AngleAxis::toRotationMatrix(void) const
```

AST с фрагментами · строки 218–243

```
220 Вызывает EIGEN_USING_STD(sin)
221 Вызывает EIGEN_USING_STD(cos)
222 Объявляет — Matrix3 res;
223 Объявляет — Vector3 sin_axis = sin(m_angle) * m_axis;
224 Объявляет — Scalar c = cos(m_angle);
225 Объявляет — Vector3 cos1_axis = (Scalar(1)-c) * m_axis;
227 Объявляет — Scalar tmp;
228 Записывает в tmp значение cos1_axis.x() * m_axis.y()
229 Записывает в res.coeffRef(0,1) значение tmp - sin_axis.z()
230 Записывает в res.coeffRef(1,0) значение tmp + sin_axis.z()
232 Записывает в tmp значение cos1_axis.x() * m_axis.z()
233 Записывает в res.coeffRef(0,2) значение tmp + sin_axis.y()
234 Записывает в res.coeffRef(2,0) значение tmp - sin_axis.y()
236 Записывает в tmp значение cos1_axis.y() * m_axis.z()
237 Записывает в res.coeffRef(1,2) значение tmp - sin_axis.x()
238 Записывает в res.coeffRef(2,1) значение tmp + sin_axis.x()
240 Записывает в res.diagonal() значение (cos1_axis.cwiseProduct(m_axis)).array() + c
242 Возвращает res
```

<a id="sym-1796415"></a>

## Eigen::MatrixBase::eulerAngles

Source/ThirdParty/Eigen/Eigen/src/Geometry/EulerAngles.h, строка 37 · function

```
EIGEN_DEVICE_FUNC Matrix<typename MatrixBase<Derived>::Scalar,3,1> Eigen::MatrixBase::eulerAngles(Index a0,Index a1,Index a2) const
```

AST с фрагментами · строки 37–110

```
39 Вызывает EIGEN_USING_STD(atan2)
40 Вызывает EIGEN_USING_STD(sin)
41 Вызывает EIGEN_USING_STD(cos)
43 Операция — EIGEN_STATIC_ASSERT_MATRIX_SPECIFIC_SIZE(Derived,3,3) Matrix<Scalar,3,1> res
46 Операция — typedef Matrix<typename Derived::Scalar,2,1> Vector2;
48 Объявляет — const Index odd = ((a0+1)%3 == a1) ? 0 : 1;
49 Объявляет — const Index i = a0;
50 Объявляет — const Index j = (a0 + 1 + odd)%3;
51 Объявляет — const Index k = (a0 + 2 - odd)%3;
53 Если (a0==a2)
55   Записывает в res[0] значение atan2(coeff(j,i), coeff(k,i))
56   Если ((odd && res[0]<Scalar(0)) || ((!odd) && res[0]>Scalar(0)))
58     Если (res[0] > Scalar(0))
59       Обновляет res[0] операцией -= с Scalar(EIGEN_PI)
61     Иначе
62       Обновляет res[0] операцией += с Scalar(EIGEN_PI)
64     Объявляет — Scalar s2 = Vector2(coeff(j,i), coeff(k,i)).norm();
65     Записывает в res[1] значение -atan2(s2, coeff(i,i))
67   Иначе
69     Объявляет — Scalar s2 = Vector2(coeff(j,i), coeff(k,i)).norm();
70     Записывает в res[1] значение atan2(s2, coeff(i,i))
83   Объявляет — Scalar s1 = sin(res[0]);
84   Объявляет — Scalar c1 = cos(res[0]);
85   Записывает в res[2] значение atan2(c1*coeff(j,k)-s1*coeff(k,k), c1*coeff(j,j) - s1 * coeff(k,j))
87 Иначе
89   Записывает в res[0] значение atan2(coeff(j,k), coeff(k,k))
90   Объявляет — Scalar c2 = Vector2(coeff(i,i), coeff(i,j)).norm();
91   Если ((odd && res[0]<Scalar(0)) || ((!odd) && res[0]>Scalar(0)))
92     Если (res[0] > Scalar(0))
93       Обновляет res[0] операцией -= с Scalar(EIGEN_PI)
95     Иначе
96       Обновляет res[0] операцией += с Scalar(EIGEN_PI)
98     Записывает в res[1] значение atan2(-coeff(i,k), -c2)
100   Иначе
101     Записывает в res[1] значение atan2(-coeff(i,k), c2)
102   Объявляет — Scalar s1 = sin(res[0]);
103   Объявляет — Scalar c1 = cos(res[0]);
104   Записывает в res[2] значение atan2(s1*coeff(k,i)-c1*coeff(j,i), c1*coeff(j,j) - s1 * coeff(k,j))
106 Если (!odd)
107   Записывает в res значение -res
109 Возвращает res
```

<a id="sym-1796416"></a>

## Eigen::Homogeneous::EIGEN_DENSE_PUBLIC_INTERFACE

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 69 · function

```
Eigen::Homogeneous::EIGEN_DENSE_PUBLIC_INTERFACE(Homogeneous)
```

Границы Ctags · строки 69–73

```
73 Пустое тело функции.
```

<a id="sym-1796417"></a>

## Eigen::Homogeneous::rows

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 76 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Homogeneous::rows() const
```

Границы Ctags · строки 76–76

```
76 Возвращает m_matrix.rows() + (int(Direction)==Vertical ? 1 : 0)
```

<a id="sym-1796418"></a>

## Eigen::Homogeneous::cols

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 78 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Homogeneous::cols() const
```

Границы Ctags · строки 78–78

```
78 Возвращает m_matrix.cols() + (int(Direction)==Horizontal ? 1 : 0)
```

<a id="sym-1796419"></a>

## Eigen::Homogeneous::nestedExpression

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 80 · function

```
EIGEN_DEVICE_FUNC const NestedExpression & Eigen::Homogeneous::nestedExpression() const
```

Границы Ctags · строки 80–80

```
80 Возвращает m_matrix
```

<a id="sym-1796420"></a>

## Eigen::Homogeneous::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 84 · function

```
EIGEN_DEVICE_FUNC const Product<Homogeneous,Rhs> Eigen::Homogeneous::operator *(const MatrixBase<Rhs> & rhs) const
```

AST · строки 84–88

```
86 Вызывает eigen_assert(int(Direction)==Horizontal)
87 Возвращает Product<Homogeneous,Rhs>(*this,rhs.derived())
```

<a id="sym-1796421"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 92 · function

```
EIGEN_DEVICE_FUNC const Product<Lhs,Homogeneous> Eigen::operator *(const MatrixBase<Lhs> & lhs,const Homogeneous & rhs)
```

AST · строки 92–96

```
94 Вызывает eigen_assert(int(Direction)==Vertical)
95 Возвращает Product<Lhs,Homogeneous>(lhs.derived(),rhs)
```

<a id="sym-1796422"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 100 · function

```
EIGEN_DEVICE_FUNC const Product<Transform<Scalar,Dim,Mode,Options>,Homogeneous> Eigen::operator *(const Transform<Scalar,Dim,Mode,Options> & lhs,const Homogeneous & rhs)
```

AST · строки 100–104

```
102 Вызывает eigen_assert(int(Direction)==Vertical)
103 Возвращает Product<Transform<Scalar,Dim,Mode,Options>, Homogeneous>(lhs,rhs)
```

<a id="sym-1796423"></a>

## Eigen::Homogeneous::redux

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 108 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::result_of<Func (Scalar,Scalar)>::type Eigen::Homogeneous::redux(const Func & func) const
```

AST · строки 108–111

```
110 Возвращает func(m_matrix.redux(func), Scalar(1))
```

<a id="sym-1796424"></a>

## Eigen::MatrixBase::homogeneous

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 132 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::HomogeneousReturnType Eigen::MatrixBase::homogeneous() const
```

AST · строки 132–136

```
134 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
135 Возвращает HomogeneousReturnType(derived())
```

<a id="sym-1796425"></a>

## Eigen::VectorwiseOp::homogeneous

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 150 · function

```
EIGEN_DEVICE_FUNC Homogeneous<ExpressionType,Direction> Eigen::VectorwiseOp::homogeneous() const
```

AST · строки 150–153

```
152 Возвращает HomogeneousReturnType(_expression())
```

<a id="sym-1796426"></a>

## Eigen::MatrixBase::hnormalized

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 174 · function

```
EIGEN_DEVICE_FUNC const typename MatrixBase<Derived>::HNormalizedReturnType Eigen::MatrixBase::hnormalized() const
```

AST · строки 174–180

```
176 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
177 Возвращает ConstStartMinusOne(derived(),0,0, ColsAtCompileTime==1?size()-1:1, ColsAtCompileTime==1?1:size()-1) / coeff(size()-1)
```

<a id="sym-1796427"></a>

## Eigen::VectorwiseOp::hnormalized

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 198 · function

```
EIGEN_DEVICE_FUNC const typename VectorwiseOp<ExpressionType,Direction>::HNormalizedReturnType Eigen::VectorwiseOp::hnormalized() const
```

AST · строки 198–213

```
200 Возвращает HNormalized_Block(_expression(),0,0, Direction==Vertical ? _expression().rows()-1 : _expression().rows(), Direction==Horizontal ? _expression().cols()-1 : _expression().cols()).cwiseQuotient( Replicate<HNormalized_Factors, Direction==Vertical ? HNormalized_SizeMinusOne : 1, Direction==Horizontal ? HNormalized_SizeMinusOne : 1> (HNormalized_Factors(_expression(), Direction==Vertical ? _expression().rows()-1:0, Direction==Horizontal ? _expression().cols()-1:0, Direction==Vertical ? 1 : _expression().rows(), Direction==Horizontal ? 1 : _expression().cols()), Direction==Vertical ? _expression().rows()-1 : 1, Direction==Horizontal ? _expression().cols()-1 : 1))
```

<a id="sym-1796428"></a>

## Eigen::internal::take_matrix_for_product::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 221 · function

```
EIGEN_DEVICE_FUNC const type & Eigen::internal::take_matrix_for_product::run(const type & x)
```

Границы Ctags · строки 221–221

```
221 Возвращает x
```

<a id="sym-1796429"></a>

## Eigen::internal::take_matrix_for_product::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 229 · function

```
EIGEN_DEVICE_FUNC type Eigen::internal::take_matrix_for_product::run(const TransformType & x)
```

Возвращает результат x.affine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–229

```
229 Возвращает x.affine()
```

<a id="sym-1796430"></a>

## Eigen::internal::take_matrix_for_product::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 237 · function

```
EIGEN_DEVICE_FUNC const type & Eigen::internal::take_matrix_for_product::run(const TransformType & x)
```

Возвращает результат x.matrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–237

```
237 Возвращает x.matrix()
```

<a id="sym-1796431"></a>

## Eigen::internal::homogeneous_left_product_impl::homogeneous_left_product_impl

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 262 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::homogeneous_left_product_impl::homogeneous_left_product_impl(const Lhs & lhs,const MatrixType & rhs)
```

Границы Ctags · строки 262–265

```
265 Пустое тело функции.
```

<a id="sym-1796432"></a>

## Eigen::internal::homogeneous_left_product_impl::rows

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 268 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::homogeneous_left_product_impl::rows() const
```

Возвращает результат m_lhs.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 268–268

```
268 Возвращает m_lhs.rows()
```

<a id="sym-1796433"></a>

## Eigen::internal::homogeneous_left_product_impl::cols

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 270 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::homogeneous_left_product_impl::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 270–270

```
270 Возвращает m_rhs.cols()
```

<a id="sym-1796434"></a>

## Eigen::internal::homogeneous_left_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 272 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::homogeneous_left_product_impl::evalTo(Dest & dst) const
```

AST · строки 272–281

```
275 Записывает в dst значение Block<const LhsMatrixTypeNested, LhsMatrixTypeNested::RowsAtCompileTime, LhsMatrixTypeNested::ColsAtCompileTime==Dynamic?Dynamic:LhsMatrixTypeNested::ColsAtCompileTime-1> (m_lhs,0,0,m_lhs.rows(),m_lhs.cols()-1) * m_rhs
279 Обновляет dst операцией += с m_lhs.col(m_lhs.cols()-1).rowwise() .template replicate<MatrixType::ColsAtCompileTime>(m_rhs.cols())
```

<a id="sym-1796435"></a>

## Eigen::internal::homogeneous_right_product_impl::homogeneous_right_product_impl

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 303 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::homogeneous_right_product_impl::homogeneous_right_product_impl(const MatrixType & lhs,const Rhs & rhs)
```

Границы Ctags · строки 303–305

```
305 Пустое тело функции.
```

<a id="sym-1796436"></a>

## Eigen::internal::homogeneous_right_product_impl::rows

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 307 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::homogeneous_right_product_impl::rows() const
```

Возвращает результат m_lhs.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 307–307

```
307 Возвращает m_lhs.rows()
```

<a id="sym-1796437"></a>

## Eigen::internal::homogeneous_right_product_impl::cols

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 308 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::internal::homogeneous_right_product_impl::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 308–308

```
308 Возвращает m_rhs.cols()
```

<a id="sym-1796438"></a>

## Eigen::internal::homogeneous_right_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 310 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::homogeneous_right_product_impl::evalTo(Dest & dst) const
```

AST · строки 310–319

```
313 Записывает в dst значение m_lhs * Block<const RhsNested, RhsNested::RowsAtCompileTime==Dynamic?Dynamic:RhsNested::RowsAtCompileTime-1, RhsNested::ColsAtCompileTime> (m_rhs,0,0,m_rhs.rows()-1,m_rhs.cols())
317 Обновляет dst операцией += с m_rhs.row(m_rhs.rows()-1).colwise() .template replicate<MatrixType::RowsAtCompileTime>(m_lhs.rows())
```

<a id="sym-1796439"></a>

## Eigen::internal::unary_evaluator::unary_evaluator

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 343 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::unary_evaluator::unary_evaluator(const XprType & op)
```

Границы Ctags · строки 343–347

```
346 Операция — ::new (static_cast<Base*>(this)) Base(m_temp)
```

<a id="sym-1796440"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 358 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,typename ArgType::Scalar> &)
```

AST · строки 358–367

```
360 Объявляет — Index dstRows = src.rows();
361 Объявляет — Index dstCols = src.cols();
362 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
363   Вызывает dst.resize(dstRows, dstCols)
365 Записывает в dst.template topRows<ArgType::RowsAtCompileTime>(src.nestedExpression().rows()) значение src.nestedExpression()
366 Вызывает dst.row(dst.rows()-1).setOnes()
```

<a id="sym-1796441"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 375 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,typename ArgType::Scalar> &)
```

AST · строки 375–384

```
377 Объявляет — Index dstRows = src.rows();
378 Объявляет — Index dstCols = src.cols();
379 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
380   Вызывает dst.resize(dstRows, dstCols)
382 Записывает в dst.template leftCols<ArgType::ColsAtCompileTime>(src.nestedExpression().cols()) значение src.nestedExpression()
383 Вызывает dst.col(dst.cols()-1).setOnes()
```

<a id="sym-1796442"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 391 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Homogeneous<LhsArg,Horizontal> & lhs,const Rhs & rhs)
```

AST · строки 391–394

```
393 Вызывает homogeneous_right_product_impl<Homogeneous<LhsArg,Horizontal>, Rhs>(lhs.nestedExpression(), rhs).evalTo(dst)
```

<a id="sym-1796443"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 422 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

Границы Ctags · строки 422–425

```
425 Пустое тело функции.
```

<a id="sym-1796444"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 432 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Homogeneous<RhsArg,Vertical> & rhs)
```

AST · строки 432–435

```
434 Вызывает homogeneous_left_product_impl<Homogeneous<RhsArg,Vertical>, Lhs>(lhs, rhs.nestedExpression()).evalTo(dst)
```

<a id="sym-1796445"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 444 · function

```
void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const Lhs & lhs,const Homogeneous<RhsArg,Vertical> & rhs)
```

AST · строки 444–447

```
446 Записывает в dst.noalias() значение lhs * rhs.eval()
```

<a id="sym-1796446"></a>

## Eigen::internal::product_evaluator::product_evaluator

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 475 · function

```
EIGEN_DEVICE_FUNC Eigen::internal::product_evaluator::product_evaluator(const XprType & xpr)
```

Границы Ctags · строки 475–478

```
478 Пустое тело функции.
```

<a id="sym-1796447"></a>

## Eigen::internal::generic_product_impl::evalTo

Source/ThirdParty/Eigen/Eigen/src/Geometry/Homogeneous.h, строка 486 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::generic_product_impl::evalTo(Dest & dst,const TransformType & lhs,const Homogeneous<RhsArg,Vertical> & rhs)
```

AST · строки 486–489

```
488 Вызывает homogeneous_left_product_impl<Homogeneous<RhsArg,Vertical>, TransformType>(lhs, rhs.nestedExpression()).evalTo(dst)
```

<a id="sym-1796448"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 53 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1796449"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 56 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane(const Hyperplane<Scalar,AmbientDimAtCompileTime,OtherOptions> & other)
```

Границы Ctags · строки 56–58

```
58 Пустое тело функции.
```

<a id="sym-1796450"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 62 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane(Index _dim)
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1796451"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 67 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane(const VectorType & n,const VectorType & e)
```

Границы Ctags · строки 67–72

```
70 Записывает в normal() значение n
71 Записывает в offset() значение -n.dot(e)
```

<a id="sym-1796452"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 78 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane(const VectorType & n,const Scalar & d)
```

Границы Ctags · строки 78–83

```
81 Записывает в normal() значение n
82 Записывает в offset() значение d
```

<a id="sym-1796453"></a>

## Eigen::Hyperplane::Through

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 88 · function

```
EIGEN_DEVICE_FUNC Hyperplane Eigen::Hyperplane::Through(const VectorType & p0,const VectorType & p1)
```

AST · строки 88–94

```
90 Объявляет — Hyperplane result(p0.size());
91 Записывает в result.normal() значение (p1 - p0).unitOrthogonal()
92 Записывает в result.offset() значение -p0.dot(result.normal())
93 Возвращает result
```

<a id="sym-1796454"></a>

## Eigen::Hyperplane::Through

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 99 · function

```
EIGEN_DEVICE_FUNC Hyperplane Eigen::Hyperplane::Through(const VectorType & p0,const VectorType & p1,const VectorType & p2)
```

AST с фрагментами · строки 99–116

```
101 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(VectorType, 3)
102 Объявляет — Hyperplane result(p0.size());
103 Объявляет — VectorType v0(p2 - p0), v1(p1 - p0);
104 Записывает в result.normal() значение v0.cross(v1)
105 Объявляет — RealScalar norm = result.normal().norm();
106 Если (norm <= v0.norm() * v1.norm() * NumTraits<RealScalar>::epsilon())
108   Объявляет — Matrix<Scalar,2,3> m;
108   Операция — m << v0.transpose(), v1.transpose()
109   Объявляет — JacobiSVD<Matrix<Scalar,2,3> > svd(m, ComputeFullV);
110   Записывает в result.normal() значение svd.matrixV().col(2)
112 Иначе
113   Обновляет result.normal() операцией /= с norm
114 Записывает в result.offset() значение -p0.dot(result.normal())
115 Возвращает result
```

<a id="sym-1796455"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 123 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane(const ParametrizedLine<Scalar,AmbientDimAtCompileTime> & parametrized)
```

AST · строки 123–127

```
125 Записывает в normal() значение parametrized.direction().unitOrthogonal()
126 Записывает в offset() значение -parametrized.origin().dot(normal())
```

<a id="sym-1796456"></a>

## Eigen::Hyperplane::~Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 129 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::~Hyperplane()
```

AST · строки 129–129

```
129 Пустое тело функции.
```

<a id="sym-1796457"></a>

## Eigen::Hyperplane::dim

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 132 · function

```
EIGEN_DEVICE_FUNC Index Eigen::Hyperplane::dim() const
```

AST · строки 132–132

```
132 Возвращает AmbientDimAtCompileTime==Dynamic ? m_coeffs.size()-1 : Index(AmbientDimAtCompileTime)
```

<a id="sym-1796458"></a>

## Eigen::Hyperplane::normalize

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 135 · function

```
EIGEN_DEVICE_FUNC void Eigen::Hyperplane::normalize(void)
```

AST · строки 135–138

```
137 Обновляет m_coeffs операцией /= с normal().norm()
```

<a id="sym-1796459"></a>

## Eigen::Hyperplane::signedDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 143 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Hyperplane::signedDistance(const VectorType & p) const
```

AST · строки 143–143

```
143 Возвращает normal().dot(p) + offset()
```

<a id="sym-1796460"></a>

## Eigen::Hyperplane::absDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 148 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Hyperplane::absDistance(const VectorType & p) const
```

AST · строки 148–148

```
148 Возвращает numext::abs(signedDistance(p))
```

<a id="sym-1796461"></a>

## Eigen::Hyperplane::projection

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 152 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::Hyperplane::projection(const VectorType & p) const
```

AST · строки 152–152

```
152 Возвращает p - signedDistance(p) * normal()
```

<a id="sym-1796462"></a>

## Eigen::Hyperplane::normal

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 157 · function

```
EIGEN_DEVICE_FUNC ConstNormalReturnType Eigen::Hyperplane::normal() const
```

AST · строки 157–157

```
157 Возвращает ConstNormalReturnType(m_coeffs,0,0,dim(),1)
```

<a id="sym-1796463"></a>

## Eigen::Hyperplane::normal

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 162 · function

```
EIGEN_DEVICE_FUNC NormalReturnType Eigen::Hyperplane::normal()
```

AST · строки 162–162

```
162 Возвращает NormalReturnType(m_coeffs,0,0,dim(),1)
```

<a id="sym-1796464"></a>

## Eigen::Hyperplane::offset

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 167 · function

```
EIGEN_DEVICE_FUNC const Scalar & Eigen::Hyperplane::offset() const
```

Границы Ctags · строки 167–167

```
167 Возвращает m_coeffs.coeff(dim())
```

<a id="sym-1796465"></a>

## Eigen::Hyperplane::offset

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 171 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Hyperplane::offset()
```

Границы Ctags · строки 171–171

```
171 Возвращает m_coeffs(dim())
```

<a id="sym-1796466"></a>

## Eigen::Hyperplane::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 176 · function

```
EIGEN_DEVICE_FUNC const Coefficients & Eigen::Hyperplane::coeffs() const
```

Границы Ctags · строки 176–176

```
176 Возвращает m_coeffs
```

<a id="sym-1796467"></a>

## Eigen::Hyperplane::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 181 · function

```
EIGEN_DEVICE_FUNC Coefficients & Eigen::Hyperplane::coeffs()
```

Границы Ctags · строки 181–181

```
181 Возвращает m_coeffs
```

<a id="sym-1796468"></a>

## Eigen::Hyperplane::intersection

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 189 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::Hyperplane::intersection(const Hyperplane & other) const
```

AST с фрагментами · строки 189–208

```
191 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(VectorType, 2)
192 Объявляет — Scalar det = coeffs().coeff(0) * other.coeffs().coeff(1) - coeffs().coeff(1) * other.coeffs().coeff(0);
195 Если (internal::isMuchSmallerThan(det, Scalar(1)))
197   Если (numext::abs(coeffs().coeff(1))>numext::abs(coeffs().coeff(0)))
198     Возвращает VectorType(coeffs().coeff(1), -coeffs().coeff(2)/coeffs().coeff(1)-coeffs().coeff(0))
199   Иначе
200     Возвращает VectorType(-coeffs().coeff(2)/coeffs().coeff(0)-coeffs().coeff(1), coeffs().coeff(0))
202 Иначе
204   Объявляет — Scalar invdet = Scalar(1) / det;
205   Возвращает VectorType(invdet*(coeffs().coeff(1)*other.coeffs().coeff(2)-other.coeffs().coeff(1)*coeffs().coeff(2)), invdet*(other.coeffs().coeff(0)*coeffs().coeff(2)-coeffs().coeff(0)*other.coeffs().coeff(2)))
```

<a id="sym-1796469"></a>

## Eigen::Hyperplane::transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 217 · function

```
EIGEN_DEVICE_FUNC Hyperplane & Eigen::Hyperplane::transform(const MatrixBase<XprType> & mat,TransformTraits traits=Affine)
```

Границы Ctags · строки 217–231

```
219 Если (traits==Affine)
221   Записывает в normal() значение mat.inverse().transpose() * normal()
222   Обновляет m_coeffs операцией /= с normal().norm()
224 Иначе
224   Если (traits==Isometry)
225     Записывает в normal() значение mat * normal()
226   Иначе
228     Вызывает eigen_assert(0 && "invalid traits value in Hyperplane::transform()")
230 Возвращает *this
```

<a id="sym-1796470"></a>

## Eigen::Hyperplane::transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 241 · function

```
EIGEN_DEVICE_FUNC Hyperplane & Eigen::Hyperplane::transform(const Transform<Scalar,AmbientDimAtCompileTime,Affine,TrOptions> & t,TransformTraits traits=Affine)
```

Границы Ctags · строки 241–247

```
244 Вызывает transform(t.linear(), traits)
245 Обновляет offset() операцией -= с normal().dot(t.translation())
246 Возвращает *this
```

<a id="sym-1796471"></a>

## Eigen::Hyperplane::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 256 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<Hyperplane,Hyperplane<NewScalarType,AmbientDimAtCompileTime,Options>>::type Eigen::Hyperplane::cast() const
```

Границы Ctags с фрагментами · строки 256–260

```
258 Возвращает typename internal::cast_return_type<Hyperplane, Hyperplane<NewScalarType,AmbientDimAtCompileTime,Options> >::type(*this)
```

<a id="sym-1796472"></a>

## Eigen::Hyperplane::Hyperplane

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 264 · function

```
EIGEN_DEVICE_FUNC Eigen::Hyperplane::Hyperplane(const Hyperplane<OtherScalarType,AmbientDimAtCompileTime,OtherOptions> & other)
```

AST · строки 264–265

```
265 Записывает в m_coeffs значение other.coeffs().template cast<Scalar>()
```

<a id="sym-1796473"></a>

## Eigen::Hyperplane::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/Hyperplane.h, строка 272 · function

```
EIGEN_DEVICE_FUNC bool Eigen::Hyperplane::isApprox(const Hyperplane<Scalar,AmbientDimAtCompileTime,OtherOptions> & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

Возвращает результат m_coeffs.isApprox с аргументами other.m_coeffs, prec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–273

```
273 Возвращает m_coeffs.isApprox(other.m_coeffs, prec)
```

<a id="sym-1796474"></a>

## Eigen::MatrixBase::cross

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 35 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename MatrixBase<Derived>::cross_product_return_type::type Eigen::MatrixBase::cross(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 35–49

```
37 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(Derived,3)
38 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,3)
42 Объявляет — typename internal::nested_eval<Derived,2>::type lhs(derived());
43 Объявляет — typename internal::nested_eval<OtherDerived,2>::type rhs(other.derived());
44 Возвращает typename cross_product_return_type<OtherDerived>::type( numext::conj(lhs.coeff(1) * rhs.coeff(2) - lhs.coeff(2) * rhs.coeff(1)), numext::conj(lhs.coeff(2) * rhs.coeff(0) - lhs.coeff(0) * rhs.coeff(2)), numext::conj(lhs.coeff(0) * rhs.coeff(1) - lhs.coeff(1) * rhs.coeff(0)) )
```

<a id="sym-1796475"></a>

## Eigen::internal::cross3_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 58 · function

```
EIGEN_DEVICE_FUNC typename internal::plain_matrix_type<VectorLhs>::type Eigen::internal::cross3_impl::run(const VectorLhs & lhs,const VectorRhs & rhs)
```

AST с фрагментами · строки 58–66

```
60 Возвращает typename internal::plain_matrix_type<VectorLhs>::type( numext::conj(lhs.coeff(1) * rhs.coeff(2) - lhs.coeff(2) * rhs.coeff(1)), numext::conj(lhs.coeff(2) * rhs.coeff(0) - lhs.coeff(0) * rhs.coeff(2)), numext::conj(lhs.coeff(0) * rhs.coeff(1) - lhs.coeff(1) * rhs.coeff(0)), 0 )
```

<a id="sym-1796476"></a>

## Eigen::MatrixBase::cross3

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 83 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::PlainObject Eigen::MatrixBase::cross3(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 83–96

```
85 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(Derived,4)
86 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,4)
88 Операция — typedef typename internal::nested_eval<Derived,2>::type DerivedNested;
89 Операция — typedef typename internal::nested_eval<OtherDerived,2>::type OtherDerivedNested;
90 Объявляет — DerivedNested lhs(derived());
91 Объявляет — OtherDerivedNested rhs(other.derived());
93 Возвращает internal::cross3_impl<Architecture::Target, typename internal::remove_all<DerivedNested>::type, typename internal::remove_all<OtherDerivedNested>::type>::run(lhs,rhs)
```

<a id="sym-1796477"></a>

## Eigen::VectorwiseOp::cross

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 111 · function

```
EIGEN_DEVICE_FUNC const typename VectorwiseOp<ExpressionType,Direction>::CrossReturnType Eigen::VectorwiseOp::cross(const MatrixBase<OtherDerived> & other) const
```

AST с фрагментами · строки 111–136

```
113 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,3)
114 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
117 Объявляет — typename internal::nested_eval<ExpressionType,2>::type mat(_expression());
118 Объявляет — typename internal::nested_eval<OtherDerived,2>::type vec(other.derived());
120 Объявляет — CrossReturnType res(_expression().rows(),_expression().cols());
121 Если (Direction==Vertical)
123   Вызывает eigen_assert(CrossReturnType::RowsAtCompileTime==3 && "the matrix must have exactly 3 rows")
124   Записывает в res.row(0) значение (mat.row(1) * vec.coeff(2) - mat.row(2) * vec.coeff(1)).conjugate()
125   Записывает в res.row(1) значение (mat.row(2) * vec.coeff(0) - mat.row(0) * vec.coeff(2)).conjugate()
126   Записывает в res.row(2) значение (mat.row(0) * vec.coeff(1) - mat.row(1) * vec.coeff(0)).conjugate()
128 Иначе
130   Вызывает eigen_assert(CrossReturnType::ColsAtCompileTime==3 && "the matrix must have exactly 3 columns")
131   Записывает в res.col(0) значение (mat.col(1) * vec.coeff(2) - mat.col(2) * vec.coeff(1)).conjugate()
132   Записывает в res.col(1) значение (mat.col(2) * vec.coeff(0) - mat.col(0) * vec.coeff(2)).conjugate()
133   Записывает в res.col(2) значение (mat.col(0) * vec.coeff(1) - mat.col(1) * vec.coeff(0)).conjugate()
135 Возвращает res
```

<a id="sym-1796478"></a>

## Eigen::internal::unitOrthogonal_selector::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 148 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::internal::unitOrthogonal_selector::run(const Derived & src)
```

AST · строки 148–161

```
150 Объявляет — VectorType perp = VectorType::Zero(src.size());
151 Объявляет — Index maxi = 0;
152 Объявляет — Index sndi = 0;
153 Вызывает src.cwiseAbs().maxCoeff(&maxi)
154 Если (maxi==0)
155   Записывает в sndi значение 1
156 Объявляет — RealScalar invnm = RealScalar(1)/(Vector2() << src.coeff(sndi),src.coeff(maxi)).finished().norm();
157 Записывает в perp.coeffRef(maxi) значение -numext::conj(src.coeff(sndi)) * invnm
158 Записывает в perp.coeffRef(sndi) значение numext::conj(src.coeff(maxi)) * invnm
160 Возвращает perp
```

<a id="sym-1796479"></a>

## Eigen::internal::unitOrthogonal_selector::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 171 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::internal::unitOrthogonal_selector::run(const Derived & src)
```

AST · строки 171–202

```
173 Объявляет — VectorType perp;
181 Если ((!isMuchSmallerThan(src.x(), src.z())) || (!isMuchSmallerThan(src.y(), src.z())))
184   Объявляет — RealScalar invnm = RealScalar(1)/src.template head<2>().norm();
185   Записывает в perp.coeffRef(0) значение -numext::conj(src.y())*invnm
186   Записывает в perp.coeffRef(1) значение numext::conj(src.x())*invnm
187   Записывает в perp.coeffRef(2) значение 0
193 Иначе
195   Объявляет — RealScalar invnm = RealScalar(1)/src.template tail<2>().norm();
196   Записывает в perp.coeffRef(0) значение 0
197   Записывает в perp.coeffRef(1) значение -numext::conj(src.z())*invnm
198   Записывает в perp.coeffRef(2) значение numext::conj(src.y())*invnm
201 Возвращает perp
```

<a id="sym-1796480"></a>

## Eigen::internal::unitOrthogonal_selector::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 210 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::internal::unitOrthogonal_selector::run(const Derived & src)
```

AST · строки 210–211

```
211 Возвращает VectorType(-numext::conj(src.y()), numext::conj(src.x())).normalized()
```

<a id="sym-1796481"></a>

## Eigen::MatrixBase::unitOrthogonal

Source/ThirdParty/Eigen/Eigen/src/Geometry/OrthoMethods.h, строка 227 · function

```
EIGEN_DEVICE_FUNC typename MatrixBase<Derived>::PlainObject Eigen::MatrixBase::unitOrthogonal() const
```

AST с фрагментами · строки 227–231

```
229 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(Derived)
230 Возвращает internal::unitOrthogonal_selector<Derived>::run(derived())
```

<a id="sym-1796482"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 44 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1796483"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 47 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine(const ParametrizedLine<Scalar,AmbientDimAtCompileTime,OtherOptions> & other)
```

Границы Ctags · строки 47–49

```
49 Пустое тело функции.
```

<a id="sym-1796484"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 53 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine(Index _dim)
```

Границы Ctags · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1796485"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 58 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine(const VectorType & origin,const VectorType & direction)
```

Границы Ctags · строки 58–59

```
59 Пустое тело функции.
```

<a id="sym-1796486"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 62 · prototype

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796506)

<a id="sym-1796487"></a>

## Eigen::ParametrizedLine::Through

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 65 · function

```
EIGEN_DEVICE_FUNC ParametrizedLine Eigen::ParametrizedLine::Through(const VectorType & p0,const VectorType & p1)
```

AST · строки 65–66

```
66 Возвращает ParametrizedLine(p0, (p1-p0).normalized())
```

<a id="sym-1796488"></a>

## Eigen::ParametrizedLine::~ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 68 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::~ParametrizedLine()
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1796489"></a>

## Eigen::ParametrizedLine::dim

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 71 · function

```
EIGEN_DEVICE_FUNC Index Eigen::ParametrizedLine::dim() const
```

Возвращает результат m_direction.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает m_direction.size()
```

<a id="sym-1796490"></a>

## Eigen::ParametrizedLine::origin

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 73 · function

```
EIGEN_DEVICE_FUNC const VectorType & Eigen::ParametrizedLine::origin() const
```

Границы Ctags · строки 73–73

```
73 Возвращает m_origin
```

<a id="sym-1796491"></a>

## Eigen::ParametrizedLine::origin

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 74 · function

```
EIGEN_DEVICE_FUNC VectorType & Eigen::ParametrizedLine::origin()
```

Границы Ctags · строки 74–74

```
74 Возвращает m_origin
```

<a id="sym-1796492"></a>

## Eigen::ParametrizedLine::direction

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 76 · function

```
EIGEN_DEVICE_FUNC const VectorType & Eigen::ParametrizedLine::direction() const
```

Границы Ctags · строки 76–76

```
76 Возвращает m_direction
```

<a id="sym-1796493"></a>

## Eigen::ParametrizedLine::direction

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 77 · function

```
EIGEN_DEVICE_FUNC VectorType & Eigen::ParametrizedLine::direction()
```

Границы Ctags · строки 77–77

```
77 Возвращает m_direction
```

<a id="sym-1796494"></a>

## Eigen::ParametrizedLine::squaredDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 82 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::ParametrizedLine::squaredDistance(const VectorType & p) const
```

AST · строки 82–86

```
84 Объявляет — VectorType diff = p - origin();
85 Возвращает (diff - direction().dot(diff) * direction()).squaredNorm()
```

<a id="sym-1796495"></a>

## Eigen::ParametrizedLine::distance

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 90 · function

```
EIGEN_DEVICE_FUNC RealScalar Eigen::ParametrizedLine::distance(const VectorType & p) const
```

AST с фрагментами · строки 90–90

```
90 Вызывает EIGEN_USING_STD(sqrt)
90 Возвращает sqrt(squaredDistance(p))
```

<a id="sym-1796496"></a>

## Eigen::ParametrizedLine::projection

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 93 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::ParametrizedLine::projection(const VectorType & p) const
```

AST · строки 93–94

```
94 Возвращает origin() + direction().dot(p-origin()) * direction()
```

<a id="sym-1796497"></a>

## Eigen::ParametrizedLine::pointAt

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 96 · prototype

```
EIGEN_DEVICE_FUNC VectorType Eigen::ParametrizedLine::pointAt(const Scalar & t) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 227](symbols-1797.md#sym-1796510)

<a id="sym-1796498"></a>

## Eigen::ParametrizedLine::intersectionParameter

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 99 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::ParametrizedLine::intersectionParameter(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 217](symbols-1797.md#sym-1796509)

<a id="sym-1796499"></a>

## Eigen::ParametrizedLine::intersection

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 102 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::ParametrizedLine::intersection(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796500"></a>

## Eigen::ParametrizedLine::intersectionPoint

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 105 · prototype

```
EIGEN_DEVICE_FUNC VectorType Eigen::ParametrizedLine::intersectionPoint(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796501"></a>

## Eigen::ParametrizedLine::transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 114 · function

```
EIGEN_DEVICE_FUNC ParametrizedLine & Eigen::ParametrizedLine::transform(const MatrixBase<XprType> & mat,TransformTraits traits=Affine)
```

Границы Ctags · строки 114–126

```
116 Если (traits==Affine)
117   Записывает в direction() значение (mat * direction()).normalized()
118 Иначе
118   Если (traits==Isometry)
119     Записывает в direction() значение mat * direction()
120   Иначе
122     Вызывает eigen_assert(0 && "invalid traits value in ParametrizedLine::transform()")
124 Записывает в origin() значение mat * origin()
125 Возвращает *this
```

<a id="sym-1796502"></a>

## Eigen::ParametrizedLine::transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 136 · function

```
EIGEN_DEVICE_FUNC ParametrizedLine & Eigen::ParametrizedLine::transform(const Transform<Scalar,AmbientDimAtCompileTime,Affine,TrOptions> & t,TransformTraits traits=Affine)
```

Границы Ctags · строки 136–142

```
139 Вызывает transform(t.linear(), traits)
140 Обновляет origin() операцией += с t.translation()
141 Возвращает *this
```

<a id="sym-1796503"></a>

## Eigen::ParametrizedLine::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 151 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<ParametrizedLine,ParametrizedLine<NewScalarType,AmbientDimAtCompileTime,Options>>::type Eigen::ParametrizedLine::cast() const
```

Границы Ctags с фрагментами · строки 151–155

```
153 Возвращает typename internal::cast_return_type<ParametrizedLine, ParametrizedLine<NewScalarType,AmbientDimAtCompileTime,Options> >::type(*this)
```

<a id="sym-1796504"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 159 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine(const ParametrizedLine<OtherScalarType,AmbientDimAtCompileTime,OtherOptions> & other)
```

AST · строки 159–163

```
161 Записывает в m_origin значение other.origin().template cast<Scalar>()
162 Записывает в m_direction значение other.direction().template cast<Scalar>()
```

<a id="sym-1796505"></a>

## Eigen::ParametrizedLine::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 169 · function

```
EIGEN_DEVICE_FUNC bool Eigen::ParametrizedLine::isApprox(const ParametrizedLine & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 169–170

```
170 Возвращает m_origin.isApprox(other.m_origin, prec) && m_direction.isApprox(other.m_direction, prec)
```

<a id="sym-1796506"></a>

## Eigen::ParametrizedLine::ParametrizedLine

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 183 · function

```
EIGEN_DEVICE_FUNC Eigen::ParametrizedLine::ParametrizedLine(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane)
```

AST с фрагментами · строки 183–188

```
185 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(VectorType, 2)
186 Записывает в direction() значение hyperplane.normal().unitOrthogonal()
187 Записывает в origin() значение -hyperplane.normal()*hyperplane.offset()
```

<a id="sym-1796507"></a>

## Eigen::ParametrizedLine::pointAt

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 194 · function

```
EIGEN_DEVICE_FUNC typename ParametrizedLine<_Scalar,_AmbientDim,_Options>::VectorType Eigen::ParametrizedLine::pointAt(const _Scalar & t) const
```

AST · строки 194–197

```
196 Возвращает origin() + (direction()*t)
```

<a id="sym-1796508"></a>

## Eigen::ParametrizedLine::intersectionParameter

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 203 · function

```
EIGEN_DEVICE_FUNC _Scalar Eigen::ParametrizedLine::intersectionParameter(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane) const
```

AST · строки 203–207

```
205 Возвращает -(hyperplane.offset()+hyperplane.normal().dot(origin())) / hyperplane.normal().dot(direction())
```

<a id="sym-1796509"></a>

## Eigen::ParametrizedLine::intersection

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 215 · function

```
EIGEN_DEVICE_FUNC _Scalar Eigen::ParametrizedLine::intersection(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane) const
```

Возвращает результат intersectionParameter с аргументами hyperplane. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает intersectionParameter(hyperplane)
```

<a id="sym-1796510"></a>

## Eigen::ParametrizedLine::intersectionPoint

Source/ThirdParty/Eigen/Eigen/src/Geometry/ParametrizedLine.h, строка 225 · function

```
EIGEN_DEVICE_FUNC typename ParametrizedLine<_Scalar,_AmbientDim,_Options>::VectorType Eigen::ParametrizedLine::intersectionPoint(const Hyperplane<_Scalar,_AmbientDim,OtherOptions> & hyperplane) const
```

AST · строки 225–228

```
227 Возвращает pointAt(intersectionParameter(hyperplane))
```

<a id="sym-1796511"></a>

## Eigen::QuaternionBase::x

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 66 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::QuaternionBase::x() const
```

AST · строки 66–66

```
66 Возвращает this->derived().coeffs().coeff(0)
```

<a id="sym-1796512"></a>

## Eigen::QuaternionBase::y

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 68 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::QuaternionBase::y() const
```

AST · строки 68–68

```
68 Возвращает this->derived().coeffs().coeff(1)
```

<a id="sym-1796513"></a>

## Eigen::QuaternionBase::z

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 70 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::QuaternionBase::z() const
```

AST · строки 70–70

```
70 Возвращает this->derived().coeffs().coeff(2)
```

<a id="sym-1796514"></a>

## Eigen::QuaternionBase::w

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 72 · function

```
EIGEN_DEVICE_FUNC CoeffReturnType Eigen::QuaternionBase::w() const
```

AST · строки 72–72

```
72 Возвращает this->derived().coeffs().coeff(3)
```

<a id="sym-1796515"></a>

## Eigen::QuaternionBase::x

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 75 · function

```
EIGEN_DEVICE_FUNC NonConstCoeffReturnType Eigen::QuaternionBase::x()
```

AST · строки 75–75

```
75 Возвращает this->derived().coeffs().x()
```

<a id="sym-1796516"></a>

## Eigen::QuaternionBase::y

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 77 · function

```
EIGEN_DEVICE_FUNC NonConstCoeffReturnType Eigen::QuaternionBase::y()
```

AST · строки 77–77

```
77 Возвращает this->derived().coeffs().y()
```

<a id="sym-1796517"></a>

## Eigen::QuaternionBase::z

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 79 · function

```
EIGEN_DEVICE_FUNC NonConstCoeffReturnType Eigen::QuaternionBase::z()
```

AST · строки 79–79

```
79 Возвращает this->derived().coeffs().z()
```

<a id="sym-1796518"></a>

## Eigen::QuaternionBase::w

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 81 · function

```
EIGEN_DEVICE_FUNC NonConstCoeffReturnType Eigen::QuaternionBase::w()
```

AST · строки 81–81

```
81 Возвращает this->derived().coeffs().w()
```

<a id="sym-1796519"></a>

## Eigen::QuaternionBase::vec

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 84 · function

```
EIGEN_DEVICE_FUNC const VectorBlock<const Coefficients,3> Eigen::QuaternionBase::vec() const
```

AST · строки 84–84

```
84 Возвращает coeffs().template head<3>()
```

<a id="sym-1796520"></a>

## Eigen::QuaternionBase::vec

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 87 · function

```
EIGEN_DEVICE_FUNC VectorBlock<Coefficients,3> Eigen::QuaternionBase::vec()
```

AST · строки 87–87

```
87 Возвращает coeffs().template head<3>()
```

<a id="sym-1796521"></a>

## Eigen::QuaternionBase::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 90 · function

```
EIGEN_DEVICE_FUNC const typename internal::traits<Derived>::Coefficients & Eigen::QuaternionBase::coeffs() const
```

Границы Ctags · строки 90–90

```
90 Возвращает derived().coeffs()
```

<a id="sym-1796522"></a>

## Eigen::QuaternionBase::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 93 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Coefficients & Eigen::QuaternionBase::coeffs()
```

Границы Ctags · строки 93–93

```
93 Возвращает derived().coeffs()
```

<a id="sym-1796523"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 95 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE QuaternionBase<Derived> & Eigen::QuaternionBase::operator =(const QuaternionBase<Derived> & other)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796573)

<a id="sym-1796524"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 96 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::QuaternionBase::operator =(const QuaternionBase<OtherDerived> & other)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796574)

<a id="sym-1796525"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 105 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::QuaternionBase::operator =(const AngleAxisType & aa)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796526"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 106 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::QuaternionBase::operator =(const MatrixBase<OtherDerived> & m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796527"></a>

## Eigen::QuaternionBase::Identity

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 111 · function

```
EIGEN_DEVICE_FUNC Quaternion<Scalar> Eigen::QuaternionBase::Identity()
```

AST · строки 111–111

```
111 Возвращает Quaternion<Scalar>(Scalar(1), Scalar(0), Scalar(0), Scalar(0))
```

<a id="sym-1796528"></a>

## Eigen::QuaternionBase::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 115 · function

```
EIGEN_DEVICE_FUNC QuaternionBase & Eigen::QuaternionBase::setIdentity()
```

Границы Ctags · строки 115–115

```
115 Операция — coeffs() << Scalar(0), Scalar(0), Scalar(0), Scalar(1)
115 Возвращает *this
```

<a id="sym-1796529"></a>

## Eigen::QuaternionBase::squaredNorm

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 120 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::QuaternionBase::squaredNorm() const
```

AST · строки 120–120

```
120 Возвращает coeffs().squaredNorm()
```

<a id="sym-1796530"></a>

## Eigen::QuaternionBase::norm

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 125 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::QuaternionBase::norm() const
```

AST · строки 125–125

```
125 Возвращает coeffs().norm()
```

<a id="sym-1796531"></a>

## Eigen::QuaternionBase::normalize

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 129 · function

```
EIGEN_DEVICE_FUNC void Eigen::QuaternionBase::normalize()
```

AST · строки 129–129

```
129 Вызывает coeffs().normalize()
```

<a id="sym-1796532"></a>

## Eigen::QuaternionBase::normalized

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 132 · function

```
EIGEN_DEVICE_FUNC Quaternion<Scalar> Eigen::QuaternionBase::normalized() const
```

AST · строки 132–132

```
132 Возвращает Quaternion<Scalar>(coeffs().normalized())
```

<a id="sym-1796533"></a>

## Eigen::QuaternionBase::dot

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 139 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::QuaternionBase::dot(const QuaternionBase<OtherDerived> & other) const
```

AST · строки 139–139

```
139 Возвращает coeffs().dot(other.coeffs())
```

<a id="sym-1796534"></a>

## Eigen::QuaternionBase::angularDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 141 · prototype

```
EIGEN_DEVICE_FUNC Scalar Eigen::QuaternionBase::angularDistance(const QuaternionBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796535"></a>

## Eigen::QuaternionBase::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 144 · prototype

```
EIGEN_DEVICE_FUNC Matrix3 Eigen::QuaternionBase::toRotationMatrix() const
```

Комментарий исходника

```
\returns an equivalent 3x3 rotation matrix
```

<a id="sym-1796536"></a>

## Eigen::QuaternionBase::setFromTwoVectors

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 148 · prototype

```
EIGEN_DEVICE_FUNC Derived & Eigen::QuaternionBase::setFromTwoVectors(const MatrixBase<Derived1> & a,const MatrixBase<Derived2> & b)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796578)

Комментарий исходника

```
\returns the quaternion which transform \a a into \a b through a rotation
```

<a id="sym-1796537"></a>

## Eigen::QuaternionBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 150 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Quaternion<Scalar> Eigen::QuaternionBase::operator *(const QuaternionBase<OtherDerived> & q) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796538"></a>

## Eigen::QuaternionBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 151 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::QuaternionBase::operator *=(const QuaternionBase<OtherDerived> & q)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796571)

<a id="sym-1796539"></a>

## Eigen::QuaternionBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 154 · prototype

```
EIGEN_DEVICE_FUNC Quaternion<Scalar> Eigen::QuaternionBase::inverse() const
```

Комментарий исходника

```
\returns the quaternion describing the inverse rotation
```

<a id="sym-1796540"></a>

## Eigen::QuaternionBase::conjugate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 157 · prototype

```
EIGEN_DEVICE_FUNC Quaternion<Scalar> Eigen::QuaternionBase::conjugate() const
```

Комментарий исходника

```
\returns the conjugated quaternion
```

<a id="sym-1796541"></a>

## Eigen::QuaternionBase::slerp

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 159 · prototype

```
EIGEN_DEVICE_FUNC Quaternion<Scalar> Eigen::QuaternionBase::slerp(const Scalar & t,const QuaternionBase<OtherDerived> & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796542"></a>

## Eigen::QuaternionBase::operator ==

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 166 · function

```
EIGEN_DEVICE_FUNC bool Eigen::QuaternionBase::operator ==(const QuaternionBase<OtherDerived> & other) const
```

AST · строки 166–167

```
167 Возвращает coeffs() == other.coeffs()
```

<a id="sym-1796543"></a>

## Eigen::QuaternionBase::operator !=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 174 · function

```
EIGEN_DEVICE_FUNC bool Eigen::QuaternionBase::operator !=(const QuaternionBase<OtherDerived> & other) const
```

AST · строки 174–175

```
175 Возвращает coeffs() != other.coeffs()
```

<a id="sym-1796544"></a>

## Eigen::QuaternionBase::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 182 · function

```
EIGEN_DEVICE_FUNC bool Eigen::QuaternionBase::isApprox(const QuaternionBase<OtherDerived> & other,const RealScalar & prec=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 182–183

```
183 Возвращает coeffs().isApprox(other.coeffs(), prec)
```

<a id="sym-1796545"></a>

## Eigen::QuaternionBase::_transformVector

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 186 · prototype

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Vector3 Eigen::QuaternionBase::_transformVector(const Vector3 & v) const
```

Комментарий исходника

```
return the result vector of \a v through the rotation
```

<a id="sym-1796546"></a>

## Eigen::QuaternionBase::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 195 · prototype

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<Derived,Quaternion<NewScalarType>>::type Eigen::QuaternionBase::cast() const
```

Комментарий исходника

```
\returns \c *this with scalar type casted to \a NewScalarType

Note that if \a NewScalarType is equal to the current scalar type of \c *this
then this function smartly returns a const reference to \c *this.
```

<a id="sym-1796547"></a>

## Eigen::QuaternionBase::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 201 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<internal::is_same<Scalar,NewScalarType>::value,const Derived &>::type Eigen::QuaternionBase::cast() const
```

Возвращает результат derived без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–204

```
203 Возвращает derived()
```

<a id="sym-1796548"></a>

## Eigen::QuaternionBase::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 208 · function

```
EIGEN_DEVICE_FUNC typename internal::enable_if<!internal::is_same<Scalar,NewScalarType>::value,Quaternion<NewScalarType>>::type Eigen::QuaternionBase::cast() const
```

AST · строки 208–211

```
210 Возвращает Quaternion<NewScalarType>(coeffs().template cast<NewScalarType>())
```

<a id="sym-1796549"></a>

## Eigen::operator <<

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 215 · function

```
std::ostream & Eigen::operator <<(std::ostream & s,const QuaternionBase<Derived> & q)
```

Границы Ctags · строки 215–218

```
216 Операция — s << q.x() << "i + " << q.y() << "j + " << q.z() << "k" << " + " << q.w()
217 Возвращает s
```

<a id="sym-1796550"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 288 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1796551"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 297 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion(const Scalar & w,const Scalar & x,const Scalar & y,const Scalar & z)
```

Границы Ctags · строки 297–297

```
297 Пустое тело функции.
```

<a id="sym-1796552"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 300 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion(const Scalar * data)
```

Границы Ctags · строки 300–300

```
300 Пустое тело функции.
```

<a id="sym-1796553"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 303 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Quaternion::Quaternion(const QuaternionBase<Derived> & other)
```

AST с фрагментами · строки 303–303

```
303 Вызывает this->Base::operator=(other)
```

<a id="sym-1796554"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 306 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion(const AngleAxisType & aa)
```

AST · строки 306–306

```
306 Записывает в *this значение aa
```

<a id="sym-1796555"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 313 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion(const MatrixBase<Derived> & other)
```

AST · строки 313–313

```
313 Записывает в *this значение other
```

<a id="sym-1796556"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 317 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion(const Quaternion<OtherScalar,OtherOptions> & other)
```

AST · строки 317–318

```
318 Записывает в m_coeffs значение other.coeffs().template cast<Scalar>()
```

<a id="sym-1796557"></a>

## Eigen::Quaternion::Quaternion

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 323 · function

```
EIGEN_DEVICE_FUNC Eigen::Quaternion::Quaternion(Quaternion && other)
```

Границы Ctags · строки 323–325

```
325 Пустое тело функции.
```

<a id="sym-1796558"></a>

## Eigen::Quaternion::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 328 · function

```
EIGEN_DEVICE_FUNC Quaternion & Eigen::Quaternion::operator =(Quaternion && other)
```

Границы Ctags · строки 328–332

```
330 Записывает в m_coeffs значение std::move(other.coeffs())
331 Возвращает *this
```

<a id="sym-1796559"></a>

## Eigen::Quaternion::UnitRandom

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 335 · prototype

```
EIGEN_DEVICE_FUNC Quaternion Eigen::Quaternion::UnitRandom()
```

Реализация для этой записи пока не установлена.

<a id="sym-1796560"></a>

## Eigen::Quaternion::FromTwoVectors

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 338 · prototype

```
EIGEN_DEVICE_FUNC Quaternion Eigen::Quaternion::FromTwoVectors(const MatrixBase<Derived1> & a,const MatrixBase<Derived2> & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796561"></a>

## Eigen::Quaternion::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 340 · function

```
EIGEN_DEVICE_FUNC Coefficients & Eigen::Quaternion::coeffs()
```

Границы Ctags · строки 340–340

```
340 Возвращает m_coeffs
```

<a id="sym-1796562"></a>

## Eigen::Quaternion::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 341 · function

```
EIGEN_DEVICE_FUNC const Coefficients & Eigen::Quaternion::coeffs() const
```

Границы Ctags · строки 341–341

```
341 Возвращает m_coeffs
```

<a id="sym-1796563"></a>

## Eigen::Quaternion::_check_template_params

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 353 · function

```
EIGEN_STRONG_INLINE void Eigen::Quaternion::_check_template_params()
```

Текст тела в диапазоне Ctags · строки 353–357

```
355 Строка реализации — EIGEN_STATIC_ASSERT( (_Options & DontAlign) == _Options,
356 Строка реализации — INVALID_MATRIX_TEMPLATE_PARAMETERS)
```

<a id="sym-1796564"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 421 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Map::Map(const Scalar * coeffs)
```

Границы Ctags · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-1796565"></a>

## Eigen::Map::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 423 · function

```
EIGEN_DEVICE_FUNC const Coefficients & Eigen::Map::coeffs() const
```

Границы Ctags · строки 423–423

```
423 Возвращает m_coeffs
```

<a id="sym-1796566"></a>

## Eigen::Map::Map

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 458 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Eigen::Map::Map(Scalar * coeffs)
```

Границы Ctags · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-1796567"></a>

## Eigen::Map::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 460 · function

```
EIGEN_DEVICE_FUNC Coefficients & Eigen::Map::coeffs()
```

Границы Ctags · строки 460–460

```
460 Возвращает m_coeffs
```

<a id="sym-1796568"></a>

## Eigen::Map::coeffs

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 461 · function

```
EIGEN_DEVICE_FUNC const Coefficients & Eigen::Map::coeffs() const
```

Границы Ctags · строки 461–461

```
461 Возвращает m_coeffs
```

<a id="sym-1796569"></a>

## Eigen::internal::quat_product::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 489 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Quaternion<Scalar> Eigen::internal::quat_product::run(const QuaternionBase<Derived1> & a,const QuaternionBase<Derived2> & b)
```

AST · строки 489–497

```
490 Возвращает Quaternion<Scalar> ( a.w() * b.w() - a.x() * b.x() - a.y() * b.y() - a.z() * b.z(), a.w() * b.x() + a.x() * b.w() + a.y() * b.z() - a.z() * b.y(), a.w() * b.y() + a.y() * b.w() + a.z() * b.x() - a.x() * b.z(), a.w() * b.z() + a.z() * b.w() + a.x() * b.y() - a.y() * b.x() )
```

<a id="sym-1796570"></a>

## Eigen::QuaternionBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 505 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Quaternion<typename internal::traits<Derived>::Scalar> Eigen::QuaternionBase::operator *(const QuaternionBase<OtherDerived> & other) const
```

AST с фрагментами · строки 505–511

```
507 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename Derived::Scalar, typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
509 Возвращает internal::quat_product<Architecture::Target, Derived, OtherDerived, typename internal::traits<Derived>::Scalar>::run(*this, other)
```

<a id="sym-1796571"></a>

## Eigen::QuaternionBase::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 516 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::QuaternionBase::operator *=(const QuaternionBase<OtherDerived> & other)
```

Границы Ctags · строки 516–520

```
518 Записывает в derived() значение derived() * other.derived()
519 Возвращает derived()
```

<a id="sym-1796572"></a>

## Eigen::QuaternionBase::_transformVector

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 531 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename QuaternionBase<Derived>::Vector3 Eigen::QuaternionBase::_transformVector(const Vector3 & v) const
```

AST · строки 531–541

```
538 Объявляет — Vector3 uv = this->vec().cross(v);
539 Обновляет uv операцией += с uv
540 Возвращает v + this->w() * uv + this->vec().cross(uv)
```

<a id="sym-1796573"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 544 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE QuaternionBase<Derived> & Eigen::QuaternionBase::operator =(const QuaternionBase<Derived> & other)
```

Границы Ctags · строки 544–548

```
546 Записывает в coeffs() значение other.coeffs()
547 Возвращает derived()
```

<a id="sym-1796574"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 552 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::QuaternionBase::operator =(const QuaternionBase<OtherDerived> & other)
```

Границы Ctags · строки 552–556

```
554 Записывает в coeffs() значение other.coeffs()
555 Возвращает derived()
```

<a id="sym-1796575"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 561 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Derived & Eigen::QuaternionBase::operator =(const AngleAxisType & aa)
```

Границы Ctags с фрагментами · строки 561–569

```
563 Вызывает EIGEN_USING_STD(cos)
564 Вызывает EIGEN_USING_STD(sin)
565 Объявляет — Scalar ha = Scalar(0.5)*aa.angle();
566 Записывает в this->w() значение cos(ha)
567 Записывает в this->vec() значение sin(ha) * aa.axis()
568 Возвращает derived()
```

<a id="sym-1796576"></a>

## Eigen::QuaternionBase::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 579 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::QuaternionBase::operator =(const MatrixBase<MatrixDerived> & xpr)
```

Границы Ctags с фрагментами · строки 579–585

```
581 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<typename Derived::Scalar, typename MatrixDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
583 Вызывает internal::quaternionbase_assign_impl<MatrixDerived>::run(*this, xpr.derived())
584 Возвращает derived()
```

<a id="sym-1796577"></a>

## Eigen::QuaternionBase::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 592 · function

```
EIGEN_DEVICE_FUNC typename QuaternionBase<Derived>::Matrix3 Eigen::QuaternionBase::toRotationMatrix(void) const
```

AST · строки 592–624

```
598 Объявляет — Matrix3 res;
600 Объявляет — const Scalar tx = Scalar(2)*this->x();
601 Объявляет — const Scalar ty = Scalar(2)*this->y();
602 Объявляет — const Scalar tz = Scalar(2)*this->z();
603 Объявляет — const Scalar twx = tx*this->w();
604 Объявляет — const Scalar twy = ty*this->w();
605 Объявляет — const Scalar twz = tz*this->w();
606 Объявляет — const Scalar txx = tx*this->x();
607 Объявляет — const Scalar txy = ty*this->x();
608 Объявляет — const Scalar txz = tz*this->x();
609 Объявляет — const Scalar tyy = ty*this->y();
610 Объявляет — const Scalar tyz = tz*this->y();
611 Объявляет — const Scalar tzz = tz*this->z();
613 Записывает в res.coeffRef(0,0) значение Scalar(1)-(tyy+tzz)
614 Записывает в res.coeffRef(0,1) значение txy-twz
615 Записывает в res.coeffRef(0,2) значение txz+twy
616 Записывает в res.coeffRef(1,0) значение txy+twz
617 Записывает в res.coeffRef(1,1) значение Scalar(1)-(txx+tzz)
618 Записывает в res.coeffRef(1,2) значение tyz-twx
619 Записывает в res.coeffRef(2,0) значение txz-twy
620 Записывает в res.coeffRef(2,1) значение tyz+twx
621 Записывает в res.coeffRef(2,2) значение Scalar(1)-(txx+tyy)
623 Возвращает res
```

<a id="sym-1796578"></a>

## Eigen::QuaternionBase::setFromTwoVectors

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 638 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::QuaternionBase::setFromTwoVectors(const MatrixBase<Derived1> & a,const MatrixBase<Derived2> & b)
```

Границы Ctags с фрагментами · строки 638–672

```
640 Вызывает EIGEN_USING_STD(sqrt)
641 Объявляет — Vector3 v0 = a.normalized();
642 Объявляет — Vector3 v1 = b.normalized();
643 Объявляет — Scalar c = v1.dot(v0);
653 Если (c < Scalar(-1)+NumTraits<Scalar>::dummy_precision())
655   Записывает в c значение numext::maxi(c,Scalar(-1))
656   Объявляет — Matrix<Scalar,2,3> m;
656   Операция — m << v0.transpose(), v1.transpose()
657   Объявляет — JacobiSVD<Matrix<Scalar,2,3> > svd(m, ComputeFullV);
658   Объявляет — Vector3 axis = svd.matrixV().col(2);
660   Объявляет — Scalar w2 = (Scalar(1)+c)*Scalar(0.5);
661   Записывает в this->w() значение sqrt(w2)
662   Записывает в this->vec() значение axis * sqrt(Scalar(1) - w2)
663   Возвращает derived()
665 Объявляет — Vector3 axis = v0.cross(v1);
666 Объявляет — Scalar s = sqrt((Scalar(1)+c)*Scalar(2));
667 Объявляет — Scalar invs = Scalar(1)/s;
668 Записывает в this->vec() значение axis * invs
669 Записывает в this->w() значение s * Scalar(0.5)
671 Возвращает derived()
```

<a id="sym-1796579"></a>

## Eigen::Quaternion::UnitRandom

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 679 · function

```
EIGEN_DEVICE_FUNC Quaternion<Scalar,Options> Eigen::Quaternion::UnitRandom()
```

Границы Ctags с фрагментами · строки 679–690

```
681 Вызывает EIGEN_USING_STD(sqrt)
682 Вызывает EIGEN_USING_STD(sin)
683 Фрагмент с неоднозначным синтаксисом — EIGEN_USING_STD(cos) const
684 Объявляет — Scalar u1 = internal::random<Scalar>(0, 1), u2 = internal::random<Scalar>(0, 2*EIGEN_PI), u3 = internal::random<Scalar>(0, 2*EIGEN_PI);
687 Объявляет — const Scalar a = sqrt(Scalar(1) - u1), b = sqrt(u1);
689 Возвращает Quaternion (a * sin(u2), a * cos(u2), b * sin(u3), b * cos(u3))
```

<a id="sym-1796580"></a>

## Eigen::Quaternion::FromTwoVectors

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 705 · function

```
EIGEN_DEVICE_FUNC Quaternion<Scalar,Options> Eigen::Quaternion::FromTwoVectors(const MatrixBase<Derived1> & a,const MatrixBase<Derived2> & b)
```

Границы Ctags · строки 705–710

```
707 Объявляет — Quaternion quat;
708 Вызывает quat.setFromTwoVectors(a, b)
709 Возвращает quat
```

<a id="sym-1796581"></a>

## Eigen::QuaternionBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 720 · function

```
EIGEN_DEVICE_FUNC Quaternion<typename internal::traits<Derived>::Scalar> Eigen::QuaternionBase::inverse() const
```

Границы Ctags · строки 720–731

```
723 Объявляет — Scalar n2 = this->squaredNorm();
724 Если (n2 > Scalar(0))
725   Возвращает Quaternion<Scalar>(conjugate().coeffs() / n2)
726 Иначе
729   Возвращает Quaternion<Scalar>(Coefficients::Zero())
```

<a id="sym-1796582"></a>

## Eigen::internal::quat_conj::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 737 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE Quaternion<Scalar> Eigen::internal::quat_conj::run(const QuaternionBase<Derived> & q)
```

AST · строки 737–739

```
738 Возвращает Quaternion<Scalar>(q.w(),-q.x(),-q.y(),-q.z())
```

<a id="sym-1796583"></a>

## Eigen::QuaternionBase::conjugate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 751 · function

```
EIGEN_DEVICE_FUNC Quaternion<typename internal::traits<Derived>::Scalar> Eigen::QuaternionBase::conjugate() const
```

AST · строки 751–756

```
753 Возвращает internal::quat_conj<Architecture::Target, Derived, typename internal::traits<Derived>::Scalar>::run(*this)
```

<a id="sym-1796584"></a>

## Eigen::QuaternionBase::angularDistance

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 764 · function

```
EIGEN_DEVICE_FUNC typename internal::traits<Derived>::Scalar Eigen::QuaternionBase::angularDistance(const QuaternionBase<OtherDerived> & other) const
```

AST с фрагментами · строки 764–769

```
766 Вызывает EIGEN_USING_STD(atan2)
767 Объявляет — Quaternion<Scalar> d = (*this) * other.conjugate();
768 Возвращает Scalar(2) * atan2( d.vec().norm(), numext::abs(d.w()) )
```

<a id="sym-1796585"></a>

## Eigen::QuaternionBase::slerp

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 782 · function

```
EIGEN_DEVICE_FUNC Quaternion<typename internal::traits<Derived>::Scalar> Eigen::QuaternionBase::slerp(const Scalar & t,const QuaternionBase<OtherDerived> & other) const
```

AST с фрагментами · строки 782–810

```
784 Вызывает EIGEN_USING_STD(acos)
785 Фрагмент с неоднозначным синтаксисом — EIGEN_USING_STD(sin) const
786 Объявляет — Scalar one = Scalar(1) - NumTraits<Scalar>::epsilon();
787 Объявляет — Scalar d = this->dot(other);
788 Объявляет — Scalar absD = numext::abs(d);
790 Объявляет — Scalar scale0;
791 Объявляет — Scalar scale1;
793 Если (absD>=one)
795   Записывает в scale0 значение Scalar(1) - t
796   Записывает в scale1 значение t
798 Иначе
801   Объявляет — Scalar theta = acos(absD);
802   Объявляет — Scalar sinTheta = sin(theta);
804   Записывает в scale0 значение sin( ( Scalar(1) - t ) * theta) / sinTheta
805   Записывает в scale1 значение sin( ( t * theta) ) / sinTheta
807 Если (d<Scalar(0))
807   Записывает в scale1 значение -scale1
809 Возвращает Quaternion<Scalar>(scale0 * coeffs() + scale1 * other.coeffs())
```

<a id="sym-1796586"></a>

## Eigen::internal::quaternionbase_assign_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 819 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::quaternionbase_assign_impl::run(QuaternionBase<Derived> & q,const Other & a_mat)
```

AST с фрагментами · строки 819–852

```
821 Объявляет — const typename internal::nested_eval<Other,2>::type mat(a_mat);
822 Вызывает EIGEN_USING_STD(sqrt)
825 Объявляет — Scalar t = mat.trace();
826 Если (t > Scalar(0))
828   Записывает в t значение sqrt(t + Scalar(1.0))
829   Записывает в q.w() значение Scalar(0.5)*t
830   Записывает в t значение Scalar(0.5)/t
831   Записывает в q.x() значение (mat.coeff(2,1) - mat.coeff(1,2)) * t
832   Записывает в q.y() значение (mat.coeff(0,2) - mat.coeff(2,0)) * t
833   Записывает в q.z() значение (mat.coeff(1,0) - mat.coeff(0,1)) * t
835 Иначе
837   Объявляет — Index i = 0;
838   Если (mat.coeff(1,1) > mat.coeff(0,0))
839     Записывает в i значение 1
840   Если (mat.coeff(2,2) > mat.coeff(i,i))
841     Записывает в i значение 2
842   Объявляет — Index j = (i+1)%3;
843   Объявляет — Index k = (j+1)%3;
845   Записывает в t значение sqrt(mat.coeff(i,i)-mat.coeff(j,j)-mat.coeff(k,k) + Scalar(1.0))
846   Записывает в q.coeffs().coeffRef(i) значение Scalar(0.5) * t
847   Записывает в t значение Scalar(0.5)/t
848   Записывает в q.w() значение (mat.coeff(k,j)-mat.coeff(j,k))*t
849   Записывает в q.coeffs().coeffRef(j) значение (mat.coeff(j,i)+mat.coeff(i,j))*t
850   Записывает в q.coeffs().coeffRef(k) значение (mat.coeff(k,i)+mat.coeff(i,k))*t
```

<a id="sym-1796587"></a>

## Eigen::internal::quaternionbase_assign_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Quaternion.h, строка 860 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::quaternionbase_assign_impl::run(QuaternionBase<Derived> & q,const Other & vec)
```

AST · строки 860–863

```
862 Записывает в q.coeffs() значение vec
```

<a id="sym-1796588"></a>

## Eigen::Rotation2D::Rotation2D

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 62 · function

```
EIGEN_DEVICE_FUNC Eigen::Rotation2D::Rotation2D(const Scalar & a)
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1796589"></a>

## Eigen::Rotation2D::Rotation2D

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 65 · function

```
EIGEN_DEVICE_FUNC Eigen::Rotation2D::Rotation2D()
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1796590"></a>

## Eigen::Rotation2D::Rotation2D

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 72 · function

```
EIGEN_DEVICE_FUNC Eigen::Rotation2D::Rotation2D(const MatrixBase<Derived> & m)
```

AST · строки 72–75

```
74 Вызывает fromRotationMatrix(m.derived())
```

<a id="sym-1796591"></a>

## Eigen::Rotation2D::angle

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 78 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Rotation2D::angle() const
```

AST · строки 78–78

```
78 Возвращает m_angle
```

<a id="sym-1796592"></a>

## Eigen::Rotation2D::angle

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 81 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Rotation2D::angle()
```

Границы Ctags · строки 81–81

```
81 Возвращает m_angle
```

<a id="sym-1796593"></a>

## Eigen::Rotation2D::smallestPositiveAngle

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 84 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Rotation2D::smallestPositiveAngle() const
```

AST · строки 84–87

```
85 Объявляет — Scalar tmp = numext::fmod(m_angle,Scalar(2*EIGEN_PI));
86 Возвращает tmp<Scalar(0) ? tmp + Scalar(2*EIGEN_PI) : tmp
```

<a id="sym-1796594"></a>

## Eigen::Rotation2D::smallestAngle

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 90 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Rotation2D::smallestAngle() const
```

AST · строки 90–95

```
91 Объявляет — Scalar tmp = numext::fmod(m_angle,Scalar(2*EIGEN_PI));
92 Если (tmp>Scalar(EIGEN_PI))
92   Обновляет tmp операцией -= с Scalar(2*EIGEN_PI)
93 Иначе
93   Если (tmp<-Scalar(EIGEN_PI))
93     Обновляет tmp операцией += с Scalar(2*EIGEN_PI)
94 Возвращает tmp
```

<a id="sym-1796595"></a>

## Eigen::Rotation2D::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 98 · function

```
EIGEN_DEVICE_FUNC Rotation2D Eigen::Rotation2D::inverse() const
```

Возвращает результат Rotation2D с аргументами -m_angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает Rotation2D(-m_angle)
```

<a id="sym-1796596"></a>

## Eigen::Rotation2D::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 101 · function

```
EIGEN_DEVICE_FUNC Rotation2D Eigen::Rotation2D::operator *(const Rotation2D & other) const
```

Возвращает результат Rotation2D с аргументами m_angle + other.m_angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–102

```
102 Возвращает Rotation2D(m_angle + other.m_angle)
```

<a id="sym-1796597"></a>

## Eigen::Rotation2D::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 105 · function

```
EIGEN_DEVICE_FUNC Rotation2D & Eigen::Rotation2D::operator *=(const Rotation2D & other)
```

Границы Ctags · строки 105–106

```
106 Обновляет m_angle операцией += с other.m_angle
106 Возвращает *this
```

<a id="sym-1796598"></a>

## Eigen::Rotation2D::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 109 · function

```
EIGEN_DEVICE_FUNC Vector2 Eigen::Rotation2D::operator *(const Vector2 & vec) const
```

AST · строки 109–110

```
110 Возвращает toRotationMatrix() * vec
```

<a id="sym-1796599"></a>

## Eigen::Rotation2D::fromRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 113 · prototype

```
EIGEN_DEVICE_FUNC Rotation2D & Eigen::Rotation2D::fromRotationMatrix(const MatrixBase<Derived> & m)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 74](symbols-1797.md#sym-1796590) · [строка 125](symbols-1797.md#sym-1796601)

<a id="sym-1796600"></a>

## Eigen::Rotation2D::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 114 · prototype

```
EIGEN_DEVICE_FUNC Matrix2 Eigen::Rotation2D::toRotationMatrix() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 110](symbols-1797.md#sym-1796598)

<a id="sym-1796601"></a>

## Eigen::Rotation2D::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 124 · function

```
EIGEN_DEVICE_FUNC Rotation2D & Eigen::Rotation2D::operator =(const MatrixBase<Derived> & m)
```

Границы Ctags · строки 124–125

```
125 Возвращает fromRotationMatrix(m.derived())
```

<a id="sym-1796602"></a>

## Eigen::Rotation2D::slerp

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 130 · function

```
EIGEN_DEVICE_FUNC Rotation2D Eigen::Rotation2D::slerp(const Scalar & t,const Rotation2D & other) const
```

AST · строки 130–134

```
132 Объявляет — Scalar dist = Rotation2D(other.m_angle-m_angle).smallestAngle();
133 Возвращает Rotation2D(m_angle + dist*t)
```

<a id="sym-1796603"></a>

## Eigen::Rotation2D::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 142 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<Rotation2D,Rotation2D<NewScalarType>>::type Eigen::Rotation2D::cast() const
```

AST с фрагментами · строки 142–143

```
143 Возвращает typename internal::cast_return_type<Rotation2D,Rotation2D<NewScalarType> >::type(*this)
```

<a id="sym-1796604"></a>

## Eigen::Rotation2D::Rotation2D

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 147 · function

```
EIGEN_DEVICE_FUNC Eigen::Rotation2D::Rotation2D(const Rotation2D<OtherScalarType> & other)
```

AST · строки 147–150

```
149 Записывает в m_angle значение Scalar(other.angle())
```

<a id="sym-1796605"></a>

## Eigen::Rotation2D::Identity

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 152 · function

```
EIGEN_DEVICE_FUNC Rotation2D Eigen::Rotation2D::Identity()
```

Возвращает результат Rotation2D с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает Rotation2D(0)
```

<a id="sym-1796606"></a>

## Eigen::Rotation2D::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 158 · function

```
EIGEN_DEVICE_FUNC bool Eigen::Rotation2D::isApprox(const Rotation2D & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

Возвращает результат internal::isApprox с аргументами m_angle,other.m_angle, prec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–159

```
159 Возвращает internal::isApprox(m_angle,other.m_angle, prec)
```

<a id="sym-1796607"></a>

## Eigen::Rotation2D::fromRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 176 · function

```
EIGEN_DEVICE_FUNC Rotation2D<Scalar> & Eigen::Rotation2D::fromRotationMatrix(const MatrixBase<Derived> & mat)
```

Границы Ctags с фрагментами · строки 176–182

```
178 Вызывает EIGEN_USING_STD(atan2)
179 Обновляет EIGEN_STATIC_ASSERT(Derived::RowsAtCompileTime==2 && Derived::ColsAtCompileTime==2,YOU_MADE_A_PROGRAMMING_MISTAKE) операцией m_angle = с atan2(mat.coeff(1,0), mat.coeff(0,0))
181 Возвращает *this
```

<a id="sym-1796608"></a>

## Eigen::Rotation2D::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Rotation2D.h, строка 188 · function

```
Rotation2D<Scalar>::Matrix2 EIGEN_DEVICE_FUNC Eigen::Rotation2D::toRotationMatrix(void) const
```

AST с фрагментами · строки 188–195

```
190 Вызывает EIGEN_USING_STD(sin)
191 Вызывает EIGEN_USING_STD(cos)
192 Объявляет — Scalar sinA = sin(m_angle);
193 Объявляет — Scalar cosA = cos(m_angle);
194 Возвращает (Matrix2() << cosA, -sinA, sinA, cosA).finished()
```

<a id="sym-1796609"></a>

## Eigen::RotationBase::derived

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 41 · function

```
EIGEN_DEVICE_FUNC const Derived & Eigen::RotationBase::derived() const
```

Границы Ctags · строки 41–41

```
41 Возвращает *static_cast<const Derived*>(this)
```

<a id="sym-1796610"></a>

## Eigen::RotationBase::derived

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 42 · function

```
EIGEN_DEVICE_FUNC Derived & Eigen::RotationBase::derived()
```

Границы Ctags · строки 42–42

```
42 Возвращает *static_cast<Derived*>(this)
```

<a id="sym-1796611"></a>

## Eigen::RotationBase::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 45 · function

```
EIGEN_DEVICE_FUNC RotationMatrixType Eigen::RotationBase::toRotationMatrix() const
```

AST · строки 45–45

```
45 Возвращает derived().toRotationMatrix()
```

<a id="sym-1796612"></a>

## Eigen::RotationBase::matrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 50 · function

```
EIGEN_DEVICE_FUNC RotationMatrixType Eigen::RotationBase::matrix() const
```

AST · строки 50–50

```
50 Возвращает derived().toRotationMatrix()
```

<a id="sym-1796613"></a>

## Eigen::RotationBase::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 53 · function

```
EIGEN_DEVICE_FUNC Derived Eigen::RotationBase::inverse() const
```

AST · строки 53–53

```
53 Возвращает derived().inverse()
```

<a id="sym-1796614"></a>

## Eigen::RotationBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 56 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Isometry> Eigen::RotationBase::operator *(const Translation<Scalar,Dim> & t) const
```

AST · строки 56–57

```
57 Возвращает Transform<Scalar,Dim,Isometry>(*this) * t
```

<a id="sym-1796615"></a>

## Eigen::RotationBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 60 · function

```
EIGEN_DEVICE_FUNC RotationMatrixType Eigen::RotationBase::operator *(const UniformScaling<Scalar> & s) const
```

AST · строки 60–61

```
61 Возвращает toRotationMatrix() * s.factor()
```

<a id="sym-1796616"></a>

## Eigen::RotationBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 71 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE typename internal::rotation_base_generic_product_selector<Derived,OtherDerived,OtherDerived::IsVectorAtCompileTime>::ReturnType Eigen::RotationBase::operator *(const EigenBase<OtherDerived> & e) const
```

AST · строки 71–72

```
72 Возвращает internal::rotation_base_generic_product_selector<Derived,OtherDerived>::run(derived(), e.derived())
```

<a id="sym-1796617"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 76 · function

```
EIGEN_DEVICE_FUNC RotationMatrixType Eigen::operator *(const EigenBase<OtherDerived> & l,const Derived & r)
```

AST · строки 76–77

```
77 Возвращает l.derived() * r.toRotationMatrix()
```

<a id="sym-1796618"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 80 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Affine> Eigen::operator *(const DiagonalMatrix<Scalar,Dim> & l,const Derived & r)
```

AST · строки 80–85

```
82 Объявляет — Transform<Scalar,Dim,Affine> res(r);
83 Вызывает res.linear().applyOnTheLeft(l)
84 Возвращает res
```

<a id="sym-1796619"></a>

## Eigen::RotationBase::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 89 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode> Eigen::RotationBase::operator *(const Transform<Scalar,Dim,Mode,Options> & t) const
```

AST · строки 89–90

```
90 Возвращает toRotationMatrix() * t
```

<a id="sym-1796620"></a>

## Eigen::RotationBase::_transformVector

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 93 · function

```
EIGEN_DEVICE_FUNC VectorType Eigen::RotationBase::_transformVector(const OtherVectorType & v) const
```

AST · строки 93–94

```
94 Возвращает toRotationMatrix() * v
```

<a id="sym-1796621"></a>

## Eigen::internal::rotation_base_generic_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 105 · function

```
EIGEN_DEVICE_FUNC ReturnType Eigen::internal::rotation_base_generic_product_selector::run(const RotationDerived & r,const MatrixType & m)
```

AST · строки 105–106

```
106 Возвращает r.toRotationMatrix() * m
```

<a id="sym-1796622"></a>

## Eigen::internal::rotation_base_generic_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 113 · function

```
EIGEN_DEVICE_FUNC ReturnType Eigen::internal::rotation_base_generic_product_selector::run(const RotationDerived & r,const DiagonalMatrix<Scalar,Dim,MaxDim> & m)
```

AST · строки 113–118

```
115 Объявляет — ReturnType res(r);
116 Обновляет res.linear() операцией *= с m
117 Возвращает res
```

<a id="sym-1796623"></a>

## Eigen::internal::rotation_base_generic_product_selector::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 126 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ReturnType Eigen::internal::rotation_base_generic_product_selector::run(const RotationDerived & r,const OtherVectorType & v)
```

Возвращает результат r._transformVector с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает r._transformVector(v)
```

<a id="sym-1796624"></a>

## Eigen::Matrix::Matrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 141 · function

```
EIGEN_DEVICE_FUNC Eigen::Matrix::Matrix(const RotationBase<OtherDerived,ColsAtCompileTime> & r)
```

AST с фрагментами · строки 141–145

```
143 Операция — EIGEN_STATIC_ASSERT_MATRIX_SPECIFIC_SIZE(Matrix,int(OtherDerived::Dim),int(OtherDerived::Dim)) *this = r.toRotationMatrix()
```

<a id="sym-1796625"></a>

## Eigen::Matrix::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 155 · function

```
EIGEN_DEVICE_FUNC Matrix<_Scalar,_Rows,_Cols,_Storage,_MaxRows,_MaxCols> & Eigen::Matrix::operator =(const RotationBase<OtherDerived,ColsAtCompileTime> & r)
```

AST с фрагментами · строки 155–159

```
157 Вызывает EIGEN_STATIC_ASSERT_MATRIX_SPECIFIC_SIZE(Matrix,int(OtherDerived::Dim),int(OtherDerived::Dim))
158 Возвращает *this = r.toRotationMatrix()
```

<a id="sym-1796626"></a>

## Eigen::internal::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 182 · function

```
EIGEN_DEVICE_FUNC Matrix<Scalar,2,2> Eigen::internal::toRotationMatrix(const Scalar & s)
```

AST с фрагментами · строки 182–186

```
184 Вызывает EIGEN_STATIC_ASSERT(Dim==2,YOU_MADE_A_PROGRAMMING_MISTAKE)
185 Возвращает Rotation2D<Scalar>(s).toRotationMatrix()
```

<a id="sym-1796627"></a>

## Eigen::internal::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 189 · function

```
EIGEN_DEVICE_FUNC Matrix<Scalar,Dim,Dim> Eigen::internal::toRotationMatrix(const RotationBase<OtherDerived,Dim> & r)
```

Возвращает результат r.toRotationMatrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает r.toRotationMatrix()
```

<a id="sym-1796628"></a>

## Eigen::internal::toRotationMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/RotationBase.h, строка 195 · function

```
EIGEN_DEVICE_FUNC const MatrixBase<OtherDerived> & Eigen::internal::toRotationMatrix(const MatrixBase<OtherDerived> & mat)
```

Границы Ctags с фрагментами · строки 195–200

```
197 Вызывает EIGEN_STATIC_ASSERT(OtherDerived::RowsAtCompileTime==Dim && OtherDerived::ColsAtCompileTime==Dim, YOU_MADE_A_PROGRAMMING_MISTAKE)
199 Возвращает mat
```

<a id="sym-1796629"></a>

## Eigen::UniformScaling::UniformScaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 62 · function

```
Eigen::UniformScaling::UniformScaling()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1796630"></a>

## Eigen::UniformScaling::UniformScaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 64 · function

```
Eigen::UniformScaling::UniformScaling(const Scalar & s)
```

AST · строки 64–64

```
64 Инициализирует — : m_factor(s)
64 Пустое тело функции.
```

<a id="sym-1796631"></a>

## Eigen::UniformScaling::factor

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 66 · function

```
const Scalar & Eigen::UniformScaling::factor() const
```

Границы Ctags · строки 66–66

```
66 Возвращает m_factor
```

<a id="sym-1796632"></a>

## Eigen::UniformScaling::factor

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 67 · function

```
Scalar & Eigen::UniformScaling::factor()
```

Границы Ctags · строки 67–67

```
67 Возвращает m_factor
```

<a id="sym-1796633"></a>

## Eigen::UniformScaling::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 70 · function

```
UniformScaling Eigen::UniformScaling::operator *(const UniformScaling & other) const
```

AST · строки 70–71

```
71 Возвращает UniformScaling(m_factor * other.factor())
```

<a id="sym-1796634"></a>

## Eigen::UniformScaling::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 75 · prototype

```
Transform<Scalar,Dim,Affine> Eigen::UniformScaling::operator *(const Translation<Scalar,Dim> & t) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796649)

Комментарий исходника

```
Concatenates a uniform scaling and a translation
```

<a id="sym-1796635"></a>

## Eigen::UniformScaling::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 81 · function

```
internal::uniformscaling_times_affine_returntype<Scalar,Dim,Mode>::type Eigen::UniformScaling::operator *(const Transform<Scalar,Dim,Mode,Options> & t) const
```

AST · строки 81–86

```
83 Объявляет — typename internal::uniformscaling_times_affine_returntype<Scalar,Dim,Mode>::type res = t;
84 Вызывает res.prescale(factor())
85 Возвращает res
```

<a id="sym-1796636"></a>

## Eigen::UniformScaling::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 91 · function

```
Eigen::internal::plain_matrix_type<Derived>::type Eigen::UniformScaling::operator *(const MatrixBase<Derived> & other) const
```

AST · строки 91–92

```
92 Возвращает other * m_factor
```

<a id="sym-1796637"></a>

## Eigen::UniformScaling::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 95 · function

```
Matrix<Scalar,Dim,Dim> Eigen::UniformScaling::operator *(const RotationBase<Derived,Dim> & r) const
```

AST · строки 95–96

```
96 Возвращает r.toRotationMatrix() * m_factor
```

<a id="sym-1796638"></a>

## Eigen::UniformScaling::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 99 · function

```
UniformScaling Eigen::UniformScaling::inverse() const
```

AST · строки 99–100

```
100 Возвращает UniformScaling(Scalar(1)/m_factor)
```

<a id="sym-1796639"></a>

## Eigen::UniformScaling::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 108 · function

```
UniformScaling<NewScalarType> Eigen::UniformScaling::cast() const
```

AST · строки 108–109

```
109 Возвращает UniformScaling<NewScalarType>(NewScalarType(m_factor))
```

<a id="sym-1796640"></a>

## Eigen::UniformScaling::UniformScaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 113 · function

```
Eigen::UniformScaling::UniformScaling(const UniformScaling<OtherScalarType> & other)
```

AST · строки 113–114

```
114 Записывает в m_factor значение Scalar(other.factor())
```

<a id="sym-1796641"></a>

## Eigen::UniformScaling::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 120 · function

```
bool Eigen::UniformScaling::isApprox(const UniformScaling & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

AST · строки 120–121

```
121 Возвращает internal::isApprox(m_factor, other.factor(), prec)
```

<a id="sym-1796642"></a>

## Eigen::EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 134 · function

```
Eigen::EIGEN_EXPR_BINARYOP_SCALAR_RETURN_TYPE(Derived,Scalar,product)
```

Границы Ctags · строки 134–136

```
136 Возвращает matrix.derived() * s.factor()
```

<a id="sym-1796643"></a>

## Eigen::Scaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 139 · function

```
UniformScaling<float> Eigen::Scaling(float s)
```

AST · строки 139–139

```
139 Возвращает UniformScaling<float>(s)
```

<a id="sym-1796644"></a>

## Eigen::Scaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 141 · function

```
UniformScaling<double> Eigen::Scaling(double s)
```

AST · строки 141–141

```
141 Возвращает UniformScaling<double>(s)
```

<a id="sym-1796645"></a>

## Eigen::Scaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 144 · function

```
UniformScaling<std::complex<RealScalar>> Eigen::Scaling(const std::complex<RealScalar> & s)
```

AST · строки 144–145

```
145 Возвращает UniformScaling<std::complex<RealScalar> >(s)
```

<a id="sym-1796646"></a>

## Eigen::Scaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 149 · function

```
DiagonalMatrix<Scalar,2> Eigen::Scaling(const Scalar & sx,const Scalar & sy)
```

AST · строки 149–150

```
150 Возвращает DiagonalMatrix<Scalar,2>(sx, sy)
```

<a id="sym-1796647"></a>

## Eigen::Scaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 153 · function

```
DiagonalMatrix<Scalar,3> Eigen::Scaling(const Scalar & sx,const Scalar & sy,const Scalar & sz)
```

AST · строки 153–154

```
154 Возвращает DiagonalMatrix<Scalar,3>(sx, sy, sz)
```

<a id="sym-1796648"></a>

## Eigen::Scaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 160 · function

```
const DiagonalWrapper<const Derived> Eigen::Scaling(const MatrixBase<Derived> & coeffs)
```

Возвращает результат coeffs.asDiagonal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–161

```
161 Возвращает coeffs.asDiagonal()
```

<a id="sym-1796649"></a>

## Eigen::UniformScaling::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Scaling.h, строка 176 · function

```
Transform<Scalar,Dim,Affine> Eigen::UniformScaling::operator *(const Translation<Scalar,Dim> & t) const
```

AST · строки 176–184

```
178 Объявляет — Transform<Scalar,Dim,Affine> res;
179 Вызывает res.matrix().setZero()
180 Вызывает res.linear().diagonal().fill(factor())
181 Записывает в res.translation() значение factor() * t.vector()
182 Записывает в res(Dim,Dim) значение Scalar(1)
183 Возвращает res
```

<a id="sym-1796650"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 259 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform()
```

AST · строки 259–263

```
261 Вызывает check_template_params()
262 Вызывает internal::transform_make_affine<(int(Mode)==Affine || int(Mode)==Isometry) ? Affine : AffineCompact>::run(m_matrix)
```

<a id="sym-1796651"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 265 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const TranslationType & t)
```

AST · строки 265–269

```
267 Вызывает check_template_params()
268 Записывает в *this значение t
```

<a id="sym-1796652"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 270 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const UniformScaling<Scalar> & s)
```

AST · строки 270–274

```
272 Вызывает check_template_params()
273 Записывает в *this значение s
```

<a id="sym-1796653"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 276 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const RotationBase<Derived,Dim> & r)
```

AST · строки 276–280

```
278 Вызывает check_template_params()
279 Записывает в *this значение r
```

<a id="sym-1796654"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 286 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const EigenBase<OtherDerived> & other)
```

AST · строки 286–293

```
288 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar,typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
291 Вызывает check_template_params()
292 Вызывает internal::transform_construct_from_matrix<OtherDerived,Mode,Options,Dim,HDim>::run(this, other.derived())
```

<a id="sym-1796655"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 297 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator =(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 297–304

```
299 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar,typename OtherDerived::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
302 Вызывает internal::transform_construct_from_matrix<OtherDerived,Mode,Options,Dim,HDim>::run(this, other.derived())
303 Возвращает *this
```

<a id="sym-1796656"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 307 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const Transform<Scalar,Dim,Mode,OtherOptions> & other)
```

AST · строки 307–312

```
309 Вызывает check_template_params()
311 Записывает в m_matrix значение other.matrix()
```

<a id="sym-1796657"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 315 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const Transform<Scalar,Dim,OtherMode,OtherOptions> & other)
```

AST с фрагментами · строки 315–353

```
317 Вызывает check_template_params()
320 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(OtherMode==int(Projective), Mode==int(Projective)), YOU_PERFORMED_AN_INVALID_TRANSFORMATION_CONVERSION)
325 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(OtherMode==int(Affine)||OtherMode==int(AffineCompact), Mode!=int(Isometry)), YOU_PERFORMED_AN_INVALID_TRANSFORMATION_CONVERSION)
328 Операция — enum { ModeIsAffineCompact = Mode == int(AffineCompact), OtherModeIsAffineCompact = OtherMode == int(AffineCompact) }
332 Если (EIGEN_CONST_CONDITIONAL(ModeIsAffineCompact == OtherModeIsAffineCompact))
337   Записывает в m_matrix.template block<Dim,Dim+1>(0,0) значение other.matrix().template block<Dim,Dim+1>(0,0)
338   Вызывает makeAffine()
340 Иначе
340   Если (EIGEN_CONST_CONDITIONAL(OtherModeIsAffineCompact))
342     Операция — typedef typename Transform<Scalar,Dim,OtherMode,OtherOptions>::MatrixType OtherMatrixType;
343     Вызывает internal::transform_construct_from_matrix<OtherMatrixType,Mode,Options,Dim,HDim>::run(this, other.matrix())
345   Иначе
350     Записывает в linear() значение other.linear()
351     Записывает в translation() значение other.translation()
```

<a id="sym-1796658"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 356 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const ReturnByValue<OtherDerived> & other)
```

AST · строки 356–360

```
358 Вызывает check_template_params()
359 Вызывает other.evalTo(*this)
```

<a id="sym-1796659"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 363 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator =(const ReturnByValue<OtherDerived> & other)
```

Границы Ctags · строки 363–367

```
365 Вызывает other.evalTo(*this)
366 Возвращает *this
```

<a id="sym-1796660"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 370 · prototype

```
Eigen::Transform::Transform(const QMatrix & other)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796724)

<a id="sym-1796661"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 371 · prototype

```
Transform & Eigen::Transform::operator =(const QMatrix & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796662"></a>

## Eigen::Transform::toQMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 372 · prototype

```
QMatrix Eigen::Transform::toQMatrix(void) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796726)

<a id="sym-1796663"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 373 · prototype

```
Eigen::Transform::Transform(const QTransform & other)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796727)

<a id="sym-1796664"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 374 · prototype

```
Transform & Eigen::Transform::operator =(const QTransform & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796665"></a>

## Eigen::Transform::toQTransform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 375 · prototype

```
QTransform Eigen::Transform::toQTransform(void) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796729)

<a id="sym-1796666"></a>

## Eigen::Transform::rows

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 378 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Transform::rows() const
```

Границы Ctags · строки 378–378

```
378 Возвращает int(Mode)==int(Projective) ? m_matrix.cols() : (m_matrix.cols()-1)
```

<a id="sym-1796667"></a>

## Eigen::Transform::cols

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 379 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::Transform::cols() const
```

Возвращает результат m_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 379–379

```
379 Возвращает m_matrix.cols()
```

<a id="sym-1796668"></a>

## Eigen::Transform::operator () 

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 383 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Transform::operator () (Index row,Index col) const
```

Возвращает результат m_matrix с аргументами row,col. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–383

```
383 Возвращает m_matrix(row,col)
```

<a id="sym-1796669"></a>

## Eigen::Transform::operator () 

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 386 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Transform::operator () (Index row,Index col)
```

Возвращает результат m_matrix с аргументами row,col. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 386–386

```
386 Возвращает m_matrix(row,col)
```

<a id="sym-1796670"></a>

## Eigen::Transform::matrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 389 · function

```
EIGEN_DEVICE_FUNC const MatrixType & Eigen::Transform::matrix() const
```

Границы Ctags · строки 389–389

```
389 Возвращает m_matrix
```

<a id="sym-1796671"></a>

## Eigen::Transform::matrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 391 · function

```
EIGEN_DEVICE_FUNC MatrixType & Eigen::Transform::matrix()
```

Границы Ctags · строки 391–391

```
391 Возвращает m_matrix
```

<a id="sym-1796672"></a>

## Eigen::Transform::linear

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 394 · function

```
EIGEN_DEVICE_FUNC ConstLinearPart Eigen::Transform::linear() const
```

Возвращает результат ConstLinearPart с аргументами m_matrix,0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–394

```
394 Возвращает ConstLinearPart(m_matrix,0,0)
```

<a id="sym-1796673"></a>

## Eigen::Transform::linear

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 396 · function

```
EIGEN_DEVICE_FUNC LinearPart Eigen::Transform::linear()
```

Возвращает результат LinearPart с аргументами m_matrix,0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 396–396

```
396 Возвращает LinearPart(m_matrix,0,0)
```

<a id="sym-1796674"></a>

## Eigen::Transform::affine

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 399 · function

```
EIGEN_DEVICE_FUNC ConstAffinePart Eigen::Transform::affine() const
```

Возвращает результат take_affine_part::run с аргументами m_matrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает take_affine_part::run(m_matrix)
```

<a id="sym-1796675"></a>

## Eigen::Transform::affine

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 401 · function

```
EIGEN_DEVICE_FUNC AffinePart Eigen::Transform::affine()
```

Возвращает результат take_affine_part::run с аргументами m_matrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–401

```
401 Возвращает take_affine_part::run(m_matrix)
```

<a id="sym-1796676"></a>

## Eigen::Transform::translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 404 · function

```
EIGEN_DEVICE_FUNC ConstTranslationPart Eigen::Transform::translation() const
```

Возвращает результат ConstTranslationPart с аргументами m_matrix,0,Dim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–404

```
404 Возвращает ConstTranslationPart(m_matrix,0,Dim)
```

<a id="sym-1796677"></a>

## Eigen::Transform::translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 406 · function

```
EIGEN_DEVICE_FUNC TranslationPart Eigen::Transform::translation()
```

Возвращает результат TranslationPart с аргументами m_matrix,0,Dim. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 406–406

```
406 Возвращает TranslationPart(m_matrix,0,Dim)
```

<a id="sym-1796678"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 435 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE const typename internal::transform_right_product_impl<Transform,OtherDerived>::ResultType Eigen::Transform::operator *(const EigenBase<OtherDerived> & other) const
```

AST · строки 435–436

```
436 Возвращает internal::transform_right_product_impl<Transform, OtherDerived>::run(*this,other.derived())
```

<a id="sym-1796679"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 447 · function

```
EIGEN_DEVICE_FUNC const typename internal::transform_left_product_impl<OtherDerived,Mode,Options,_Dim,_Dim+1>::ResultType Eigen::operator *(const EigenBase<OtherDerived> & a,const Transform & b)
```

AST · строки 447–448

```
448 Возвращает internal::transform_left_product_impl<OtherDerived,Mode,Options,Dim,HDim>::run(a.derived(),b)
```

<a id="sym-1796680"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 458 · function

```
EIGEN_DEVICE_FUNC const TransformTimeDiagonalReturnType Eigen::Transform::operator *(const DiagonalBase<DiagonalDerived> & b) const
```

AST · строки 458–463

```
460 Объявляет — TransformTimeDiagonalReturnType res(*this);
461 Обновляет res.linearExt() операцией *= с b
462 Возвращает res
```

<a id="sym-1796681"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 473 · function

```
EIGEN_DEVICE_FUNC TransformTimeDiagonalReturnType Eigen::operator *(const DiagonalBase<DiagonalDerived> & a,const Transform & b)
```

AST · строки 473–481

```
475 Объявляет — TransformTimeDiagonalReturnType res;
476 Записывает в res.linear().noalias() значение a*b.linear()
477 Записывает в res.translation().noalias() значение a*b.translation()
478 Если (EIGEN_CONST_CONDITIONAL(Mode!=int(AffineCompact)))
479   Записывает в res.matrix().row(Dim) значение b.matrix().row(Dim)
480 Возвращает res
```

<a id="sym-1796682"></a>

## Eigen::Transform::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 484 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator *=(const EigenBase<OtherDerived> & other)
```

Границы Ctags · строки 484–484

```
484 Возвращает *this = *this * other
```

<a id="sym-1796683"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 487 · function

```
EIGEN_DEVICE_FUNC const Transform Eigen::Transform::operator *(const Transform & other) const
```

AST · строки 487–490

```
489 Возвращает internal::transform_transform_product_impl<Transform,Transform>::run(*this,other)
```

<a id="sym-1796684"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 511 · function

```
icc_11_workaround<OtherMode,OtherOptions>::ResultType Eigen::Transform::operator *(const Transform<Scalar,Dim,OtherMode,OtherOptions> & other) const
```

AST · строки 511–515

```
513 Операция — typedef typename icc_11_workaround<OtherMode,OtherOptions>::ProductType ProductType;
514 Возвращает ProductType::run(*this,other)
```

<a id="sym-1796685"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 520 · function

```
EIGEN_DEVICE_FUNC typename internal::transform_transform_product_impl<Transform,Transform<Scalar,Dim,OtherMode,OtherOptions>>::ResultType Eigen::Transform::operator *(const Transform<Scalar,Dim,OtherMode,OtherOptions> & other) const
```

AST · строки 520–523

```
522 Возвращает internal::transform_transform_product_impl<Transform,Transform<Scalar,Dim,OtherMode,OtherOptions> >::run(*this,other)
```

<a id="sym-1796686"></a>

## Eigen::Transform::setIdentity

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 527 · function

```
EIGEN_DEVICE_FUNC void Eigen::Transform::setIdentity()
```

Передаёт управление m_matrix.setIdentity без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 527–527

```
527 Вызывает m_matrix.setIdentity()
```

<a id="sym-1796687"></a>

## Eigen::Transform::Identity

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 533 · function

```
EIGEN_DEVICE_FUNC const Transform Eigen::Transform::Identity()
```

AST · строки 533–536

```
535 Возвращает Transform(MatrixType::Identity())
```

<a id="sym-1796688"></a>

## Eigen::Transform::scale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 540 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::scale(const MatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 579](symbols-1797.md#sym-1796702)

<a id="sym-1796689"></a>

## Eigen::Transform::prescale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 544 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::prescale(const MatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796690"></a>

## Eigen::Transform::scale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 546 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::scale(const Scalar & s)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 579](symbols-1797.md#sym-1796702)

<a id="sym-1796691"></a>

## Eigen::Transform::prescale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 547 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::prescale(const Scalar & s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796692"></a>

## Eigen::Transform::translate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 551 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::translate(const MatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 571](symbols-1797.md#sym-1796699)

<a id="sym-1796693"></a>

## Eigen::Transform::pretranslate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 555 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::pretranslate(const MatrixBase<OtherDerived> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796694"></a>

## Eigen::Transform::rotate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 559 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::rotate(const RotationType & rotation)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 595](symbols-1797.md#sym-1796706)

<a id="sym-1796695"></a>

## Eigen::Transform::prerotate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 563 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::prerotate(const RotationType & rotation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796696"></a>

## Eigen::Transform::shear

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 565 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::shear(const Scalar & sx,const Scalar & sy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796697"></a>

## Eigen::Transform::preshear

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 566 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::preshear(const Scalar & sx,const Scalar & sy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796698"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 568 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator =(const TranslationType & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796699"></a>

## Eigen::Transform::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 571 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator *=(const TranslationType & t)
```

Границы Ctags · строки 571–571

```
571 Возвращает translate(t.vector())
```

<a id="sym-1796700"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 573 · prototype

```
EIGEN_DEVICE_FUNC Transform Eigen::Transform::operator *(const TranslationType & t) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796701"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 576 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator =(const UniformScaling<Scalar> & t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796702"></a>

## Eigen::Transform::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 579 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator *=(const UniformScaling<Scalar> & s)
```

Границы Ctags · строки 579–579

```
579 Возвращает scale(s.factor())
```

<a id="sym-1796703"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 582 · function

```
EIGEN_DEVICE_FUNC TransformTimeDiagonalReturnType Eigen::Transform::operator *(const UniformScaling<Scalar> & s) const
```

AST · строки 582–587

```
584 Объявляет — TransformTimeDiagonalReturnType res = *this;
585 Вызывает res.scale(s.factor())
586 Возвращает res
```

<a id="sym-1796704"></a>

## Eigen::Transform::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 590 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator *=(const DiagonalMatrix<Scalar,Dim> & s)
```

Границы Ctags · строки 590–590

```
590 Обновляет linearExt() операцией *= с s
590 Возвращает *this
```

<a id="sym-1796705"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 593 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator =(const RotationBase<Derived,Dim> & r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796706"></a>

## Eigen::Transform::operator *=

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 595 · function

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::operator *=(const RotationBase<Derived,Dim> & r)
```

Границы Ctags · строки 595–595

```
595 Возвращает rotate(r.toRotationMatrix())
```

<a id="sym-1796707"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 597 · prototype

```
EIGEN_DEVICE_FUNC Transform Eigen::Transform::operator *(const RotationBase<Derived,Dim> & r) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796708"></a>

## Eigen::Transform::rotation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 600 · prototype

```
EIGEN_DEVICE_FUNC RotationReturnType Eigen::Transform::rotation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796709"></a>

## Eigen::Transform::computeRotationScaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 604 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::Transform::computeRotationScaling(RotationMatrixType * rotation,ScalingMatrixType * scaling) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796748)

<a id="sym-1796710"></a>

## Eigen::Transform::computeScalingRotation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 607 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::Transform::computeScalingRotation(ScalingMatrixType * scaling,RotationMatrixType * rotation) const
```

[Разбор связанной реализации](symbols-1797.md#sym-1796749)

<a id="sym-1796711"></a>

## Eigen::Transform::fromPositionOrientationScale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 611 · prototype

```
EIGEN_DEVICE_FUNC Transform & Eigen::Transform::fromPositionOrientationScale(const MatrixBase<PositionDerived> & position,const OrientationType & orientation,const MatrixBase<ScaleDerived> & scale)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796712"></a>

## Eigen::Transform::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 615 · prototype

```
EIGEN_DEVICE_FUNC Transform Eigen::Transform::inverse(TransformTraits traits=(TransformTraits)Mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796713"></a>

## Eigen::Transform::data

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 618 · function

```
EIGEN_DEVICE_FUNC const Scalar * Eigen::Transform::data() const
```

Возвращает результат m_matrix.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 618–618

```
618 Возвращает m_matrix.data()
```

<a id="sym-1796714"></a>

## Eigen::Transform::data

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 620 · function

```
EIGEN_DEVICE_FUNC Scalar * Eigen::Transform::data()
```

Возвращает результат m_matrix.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 620–620

```
620 Возвращает m_matrix.data()
```

<a id="sym-1796715"></a>

## Eigen::Transform::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 628 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<Transform,Transform<NewScalarType,Dim,Mode,Options>>::type Eigen::Transform::cast() const
```

AST с фрагментами · строки 628–629

```
629 Возвращает typename internal::cast_return_type<Transform,Transform<NewScalarType,Dim,Mode,Options> >::type(*this)
```

<a id="sym-1796716"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 633 · function

```
EIGEN_DEVICE_FUNC Eigen::Transform::Transform(const Transform<OtherScalarType,Dim,Mode,Options> & other)
```

AST · строки 633–637

```
635 Вызывает check_template_params()
636 Записывает в m_matrix значение other.matrix().template cast<Scalar>()
```

<a id="sym-1796717"></a>

## Eigen::Transform::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 643 · function

```
EIGEN_DEVICE_FUNC bool Eigen::Transform::isApprox(const Transform & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

Возвращает результат m_matrix.isApprox с аргументами other.m_matrix, prec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 643–644

```
644 Возвращает m_matrix.isApprox(other.m_matrix, prec)
```

<a id="sym-1796718"></a>

## Eigen::Transform::makeAffine

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 648 · function

```
EIGEN_DEVICE_FUNC void Eigen::Transform::makeAffine()
```

AST · строки 648–651

```
650 Вызывает internal::transform_make_affine<int(Mode)>::run(m_matrix)
```

<a id="sym-1796719"></a>

## Eigen::Transform::linearExt

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 657 · function

```
EIGEN_DEVICE_FUNC Block<MatrixType,int (Mode)==int (Projective)?HDim:Dim,Dim> Eigen::Transform::linearExt()
```

AST · строки 657–658

```
658 Возвращает m_matrix.template block<int(Mode)==int(Projective)?HDim:Dim,Dim>(0,0)
```

<a id="sym-1796720"></a>

## Eigen::Transform::linearExt

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 663 · function

```
EIGEN_DEVICE_FUNC const Block<MatrixType,int (Mode)==int (Projective)?HDim:Dim,Dim> Eigen::Transform::linearExt() const
```

AST · строки 663–664

```
664 Возвращает m_matrix.template block<int(Mode)==int(Projective)?HDim:Dim,Dim>(0,0)
```

<a id="sym-1796721"></a>

## Eigen::Transform::translationExt

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 670 · function

```
EIGEN_DEVICE_FUNC Block<MatrixType,int (Mode)==int (Projective)?HDim:Dim,1> Eigen::Transform::translationExt()
```

AST · строки 670–671

```
671 Возвращает m_matrix.template block<int(Mode)==int(Projective)?HDim:Dim,1>(0,Dim)
```

<a id="sym-1796722"></a>

## Eigen::Transform::translationExt

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 676 · function

```
EIGEN_DEVICE_FUNC const Block<MatrixType,int (Mode)==int (Projective)?HDim:Dim,1> Eigen::Transform::translationExt() const
```

AST · строки 676–677

```
677 Возвращает m_matrix.template block<int(Mode)==int(Projective)?HDim:Dim,1>(0,Dim)
```

<a id="sym-1796723"></a>

## Eigen::Transform::check_template_params

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 686 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE void Eigen::Transform::check_template_params()
```

Текст тела в диапазоне Ctags · строки 686–689

```
688 Строка реализации — EIGEN_STATIC_ASSERT((Options & (DontAlign|RowMajor)) == Options, INVALID_MATRIX_TEMPLATE_PARAMETERS)
```

<a id="sym-1796724"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 740 · function

```
Eigen::Transform::Transform(const QMatrix & other)
```

AST · строки 740–744

```
742 Вызывает check_template_params()
743 Записывает в *this значение other
```

<a id="sym-1796725"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 751 · function

```
Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::operator =(const QMatrix & other)
```

Границы Ctags с фрагментами · строки 751–762

```
753 Вызывает EIGEN_STATIC_ASSERT(Dim==2, YOU_MADE_A_PROGRAMMING_MISTAKE)
754 Если (EIGEN_CONST_CONDITIONAL(Mode == int(AffineCompact)))
755   Операция — m_matrix << other.m11(), other.m21(), other.dx(), other.m12(), other.m22(), other.dy()
757 Иначе
758   Операция — m_matrix << other.m11(), other.m21(), other.dx(), other.m12(), other.m22(), other.dy(), 0, 0, 1
761 Возвращает *this
```

<a id="sym-1796726"></a>

## Eigen::Transform::toQMatrix

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 771 · function

```
QMatrix Eigen::Transform::toQMatrix(void) const
```

AST с фрагментами · строки 771–778

```
773 Вызывает check_template_params()
774 Вызывает EIGEN_STATIC_ASSERT(Dim==2, YOU_MADE_A_PROGRAMMING_MISTAKE)
775 Возвращает QMatrix(m_matrix.coeff(0,0), m_matrix.coeff(1,0), m_matrix.coeff(0,1), m_matrix.coeff(1,1), m_matrix.coeff(0,2), m_matrix.coeff(1,2))
```

<a id="sym-1796727"></a>

## Eigen::Transform::Transform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 785 · function

```
Eigen::Transform::Transform(const QTransform & other)
```

AST · строки 785–789

```
787 Вызывает check_template_params()
788 Записывает в *this значение other
```

<a id="sym-1796728"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 796 · function

```
Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::operator =(const QTransform & other)
```

Границы Ctags с фрагментами · строки 796–808

```
798 Вызывает check_template_params()
799 Вызывает EIGEN_STATIC_ASSERT(Dim==2, YOU_MADE_A_PROGRAMMING_MISTAKE)
800 Если (EIGEN_CONST_CONDITIONAL(Mode == int(AffineCompact)))
801   Операция — m_matrix << other.m11(), other.m21(), other.dx(), other.m12(), other.m22(), other.dy()
803 Иначе
804   Операция — m_matrix << other.m11(), other.m21(), other.dx(), other.m12(), other.m22(), other.dy(), other.m13(), other.m23(), other.m33()
807 Возвращает *this
```

<a id="sym-1796729"></a>

## Eigen::Transform::toQTransform

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 815 · function

```
QTransform Eigen::Transform::toQTransform(void) const
```

AST с фрагментами · строки 815–826

```
817 Вызывает EIGEN_STATIC_ASSERT(Dim==2, YOU_MADE_A_PROGRAMMING_MISTAKE)
818 Если (EIGEN_CONST_CONDITIONAL(Mode == int(AffineCompact)))
819   Возвращает QTransform(m_matrix.coeff(0,0), m_matrix.coeff(1,0), m_matrix.coeff(0,1), m_matrix.coeff(1,1), m_matrix.coeff(0,2), m_matrix.coeff(1,2))
822 Иначе
823   Возвращает QTransform(m_matrix.coeff(0,0), m_matrix.coeff(1,0), m_matrix.coeff(2,0), m_matrix.coeff(0,1), m_matrix.coeff(1,1), m_matrix.coeff(2,1), m_matrix.coeff(0,2), m_matrix.coeff(1,2), m_matrix.coeff(2,2))
```

<a id="sym-1796730"></a>

## Eigen::Transform::scale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 840 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::scale(const MatrixBase<OtherDerived> & other)
```

AST с фрагментами · строки 840–846

```
842 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,int(Dim))
843 Вызывает EIGEN_STATIC_ASSERT(Mode!=int(Isometry), THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS)
844 Записывает в linearExt().noalias() значение (linearExt() * other.asDiagonal())
845 Возвращает *this
```

<a id="sym-1796731"></a>

## Eigen::Transform::scale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 853 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::scale(const Scalar & s)
```

Границы Ctags с фрагментами · строки 853–858

```
855 Вызывает EIGEN_STATIC_ASSERT(Mode!=int(Isometry), THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS)
856 Обновляет linearExt() операцией *= с s
857 Возвращает *this
```

<a id="sym-1796732"></a>

## Eigen::Transform::prescale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 867 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::prescale(const MatrixBase<OtherDerived> & other)
```

AST с фрагментами · строки 867–873

```
869 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,int(Dim))
870 Вызывает EIGEN_STATIC_ASSERT(Mode!=int(Isometry), THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS)
871 Записывает в affine().noalias() значение (other.asDiagonal() * affine())
872 Возвращает *this
```

<a id="sym-1796733"></a>

## Eigen::Transform::prescale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 880 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::prescale(const Scalar & s)
```

Границы Ctags с фрагментами · строки 880–885

```
882 Обновляет EIGEN_STATIC_ASSERT(Mode!=int(Isometry), THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS) m_matrix.template topRows<Dim>() операцией *= с s
884 Возвращает *this
```

<a id="sym-1796734"></a>

## Eigen::Transform::translate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 894 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::translate(const MatrixBase<OtherDerived> & other)
```

AST с фрагментами · строки 894–899

```
896 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,int(Dim))
897 Обновляет translationExt() операцией += с linearExt() * other
898 Возвращает *this
```

<a id="sym-1796735"></a>

## Eigen::Transform::pretranslate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 908 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::pretranslate(const MatrixBase<OtherDerived> & other)
```

AST с фрагментами · строки 908–916

```
910 Вызывает EIGEN_STATIC_ASSERT_VECTOR_SPECIFIC_SIZE(OtherDerived,int(Dim))
911 Если (EIGEN_CONST_CONDITIONAL(int(Mode)==int(Projective)))
912   Обновляет affine() операцией += с other * m_matrix.row(Dim)
913 Иначе
914   Обновляет translation() операцией += с other
915 Возвращает *this
```

<a id="sym-1796736"></a>

## Eigen::Transform::rotate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 938 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::rotate(const RotationType & rotation)
```

AST · строки 938–942

```
940 Обновляет linearExt() операцией *= с internal::toRotationMatrix<Scalar,Dim>(rotation)
941 Возвращает *this
```

<a id="sym-1796737"></a>

## Eigen::Transform::prerotate

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 954 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::prerotate(const RotationType & rotation)
```

AST · строки 954–959

```
956 Записывает в m_matrix.template block<Dim,HDim>(0,0) значение internal::toRotationMatrix<Scalar,Dim>(rotation) * m_matrix.template block<Dim,HDim>(0,0)
958 Возвращает *this
```

<a id="sym-1796738"></a>

## Eigen::Transform::shear

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 968 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::shear(const Scalar & sx,const Scalar & sy)
```

AST с фрагментами · строки 968–975

```
970 Вызывает EIGEN_STATIC_ASSERT(int(Dim)==2, YOU_MADE_A_PROGRAMMING_MISTAKE)
971 Вызывает EIGEN_STATIC_ASSERT(Mode!=int(Isometry), THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS)
972 Объявляет — VectorType tmp = linear().col(0)*sy + linear().col(1);
973 Операция — linear() << linear().col(0) + linear().col(1)*sx, tmp
974 Возвращает *this
```

<a id="sym-1796739"></a>

## Eigen::Transform::preshear

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 984 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::preshear(const Scalar & sx,const Scalar & sy)
```

AST с фрагментами · строки 984–990

```
986 Вызывает EIGEN_STATIC_ASSERT(int(Dim)==2, YOU_MADE_A_PROGRAMMING_MISTAKE)
987 Записывает в EIGEN_STATIC_ASSERT(Mode!=int(Isometry), THIS_METHOD_IS_ONLY_FOR_SPECIFIC_TRANSFORMATIONS) m_matrix.template block<Dim,HDim>(0,0) значение LinearMatrixType(1, sx, sy, 1) * m_matrix.template block<Dim,HDim>(0,0)
989 Возвращает *this
```

<a id="sym-1796740"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 997 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::operator =(const TranslationType & t)
```

Границы Ctags · строки 997–1003

```
999 Вызывает linear().setIdentity()
1000 Записывает в translation() значение t.vector()
1001 Вызывает makeAffine()
1002 Возвращает *this
```

<a id="sym-1796741"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1006 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> Eigen::Transform::operator *(const TranslationType & t) const
```

Границы Ctags · строки 1006–1011

```
1008 Объявляет — Transform res = *this;
1009 Вызывает res.translate(t.vector())
1010 Возвращает res
```

<a id="sym-1796742"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1014 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::operator =(const UniformScaling<Scalar> & s)
```

Границы Ctags · строки 1014–1020

```
1016 Вызывает m_matrix.setZero()
1017 Вызывает linear().diagonal().fill(s.factor())
1018 Вызывает makeAffine()
1019 Возвращает *this
```

<a id="sym-1796743"></a>

## Eigen::Transform::operator =

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1024 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::operator =(const RotationBase<Derived,Dim> & r)
```

Границы Ctags · строки 1024–1030

```
1026 Записывает в linear() значение internal::toRotationMatrix<Scalar,Dim>(r)
1027 Вызывает translation().setZero()
1028 Вызывает makeAffine()
1029 Возвращает *this
```

<a id="sym-1796744"></a>

## Eigen::Transform::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1034 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> Eigen::Transform::operator *(const RotationBase<Derived,Dim> & r) const
```

Границы Ctags · строки 1034–1039

```
1036 Объявляет — Transform res = *this;
1037 Вызывает res.rotate(r.derived())
1038 Возвращает res
```

<a id="sym-1796745"></a>

## Eigen::internal::transform_rotation_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1049 · function

```
EIGEN_DEVICE_FUNC const typename TransformType::LinearMatrixType Eigen::internal::transform_rotation_impl::run(const TransformType & t)
```

AST · строки 1049–1055

```
1051 Операция — typedef typename TransformType::LinearMatrixType LinearMatrixType;
1052 Объявляет — LinearMatrixType result;
1053 Вызывает t.computeRotationScaling(&result, (LinearMatrixType*)0)
1054 Возвращает result
```

<a id="sym-1796746"></a>

## Eigen::internal::transform_rotation_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1060 · function

```
EIGEN_DEVICE_FUNC typename TransformType::ConstLinearPart Eigen::internal::transform_rotation_impl::run(const TransformType & t)
```

Возвращает результат t.linear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1060–1063

```
1062 Возвращает t.linear()
```

<a id="sym-1796747"></a>

## Eigen::Transform::rotation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1079 · function

```
EIGEN_DEVICE_FUNC typename Transform<Scalar,Dim,Mode,Options>::RotationReturnType Eigen::Transform::rotation() const
```

AST · строки 1079–1082

```
1081 Возвращает internal::transform_rotation_impl<Mode>::run(*this)
```

<a id="sym-1796748"></a>

## Eigen::Transform::computeRotationScaling

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1098 · function

```
EIGEN_DEVICE_FUNC void Eigen::Transform::computeRotationScaling(RotationMatrixType * rotation,ScalingMatrixType * scaling) const
```

AST · строки 1098–1113

```
1101 Объявляет — JacobiSVD<LinearMatrixType> svd(linear(), ComputeFullU | ComputeFullV);
1103 Объявляет — Scalar x = (svd.matrixU() * svd.matrixV().adjoint()).determinant() < Scalar(0) ? Scalar(-1) : Scalar(1);
1104 Объявляет — VectorType sv(svd.singularValues());
1105 Обновляет sv.coeffRef(Dim-1) операцией *= с x
1106 Если (scaling)
1106   Записывает в *scaling значение svd.matrixV() * sv.asDiagonal() * svd.matrixV().adjoint()
1107 Если (rotation)
1109   Объявляет — LinearMatrixType m(svd.matrixU());
1110   Обновляет m.col(Dim-1) операцией *= с x
1111   Записывает в *rotation значение m * svd.matrixV().adjoint()
```

<a id="sym-1796749"></a>

## Eigen::Transform::computeScalingRotation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1128 · function

```
EIGEN_DEVICE_FUNC void Eigen::Transform::computeScalingRotation(ScalingMatrixType * scaling,RotationMatrixType * rotation) const
```

AST · строки 1128–1143

```
1131 Объявляет — JacobiSVD<LinearMatrixType> svd(linear(), ComputeFullU | ComputeFullV);
1133 Объявляет — Scalar x = (svd.matrixU() * svd.matrixV().adjoint()).determinant() < Scalar(0) ? Scalar(-1) : Scalar(1);
1134 Объявляет — VectorType sv(svd.singularValues());
1135 Обновляет sv.coeffRef(Dim-1) операцией *= с x
1136 Если (scaling)
1136   Записывает в *scaling значение svd.matrixU() * sv.asDiagonal() * svd.matrixU().adjoint()
1137 Если (rotation)
1139   Объявляет — LinearMatrixType m(svd.matrixU());
1140   Обновляет m.col(Dim-1) операцией *= с x
1141   Записывает в *rotation значение m * svd.matrixV().adjoint()
```

<a id="sym-1796750"></a>

## Eigen::Transform::fromPositionOrientationScale

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1151 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> & Eigen::Transform::fromPositionOrientationScale(const MatrixBase<PositionDerived> & position,const OrientationType & orientation,const MatrixBase<ScaleDerived> & scale)
```

AST · строки 1151–1159

```
1154 Записывает в linear() значение internal::toRotationMatrix<Scalar,Dim>(orientation)
1155 Обновляет linear() операцией *= с scale.asDiagonal()
1156 Записывает в translation() значение position
1157 Вызывает makeAffine()
1158 Возвращает *this
```

<a id="sym-1796751"></a>

## Eigen::internal::transform_make_affine::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1167 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::transform_make_affine::run(MatrixType & mat)
```

AST с фрагментами · строки 1167–1172

```
1169 Объявляет — static const int Dim = MatrixType::ColsAtCompileTime-1;
1170 Вызывает mat.template block<1,Dim>(Dim,0).setZero()
1171 Обновляет mat.coeffRef(Dim,Dim) операцией = typename с MatrixType::Scalar(1)
```

<a id="sym-1796752"></a>

## Eigen::internal::transform_make_affine::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1178 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::transform_make_affine::run(MatrixType &)
```

AST · строки 1178–1178

```
1178 Пустое тело функции.
```

<a id="sym-1796753"></a>

## Eigen::internal::projective_transform_inverse::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1185 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::projective_transform_inverse::run(const TransformType &,TransformType &)
```

AST · строки 1185–1186

```
1186 Пустое тело функции.
```

<a id="sym-1796754"></a>

## Eigen::internal::projective_transform_inverse::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1192 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::projective_transform_inverse::run(const TransformType & m,TransformType & res)
```

AST · строки 1192–1195

```
1194 Записывает в res.matrix() значение m.matrix().inverse()
```

<a id="sym-1796755"></a>

## Eigen::Transform::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1223 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode,Options> Eigen::Transform::inverse(TransformTraits hint) const
```

AST · строки 1223–1250

```
1225 Объявляет — Transform res;
1226 Если (hint == Projective)
1228   Вызывает internal::projective_transform_inverse<Transform>::run(*this, res)
1230 Иначе
1232   Если (hint == Isometry)
1234     Записывает в res.matrix().template topLeftCorner<Dim,Dim>() значение linear().transpose()
1236   Иначе
1236     Если (hint&Affine)
1238       Записывает в res.matrix().template topLeftCorner<Dim,Dim>() значение linear().inverse()
1240     Иначе
1242       Вызывает eigen_assert(false && "Invalid transform traits in Transform::Inverse")
1245   Записывает в res.matrix().template topRightCorner<Dim,1>() значение - res.matrix().template topLeftCorner<Dim,Dim>() * translation()
1247   Вызывает res.makeAffine()
1249 Возвращает res
```

<a id="sym-1796756"></a>

## Eigen::internal::transform_take_affine_part::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1262 · function

```
AffinePart Eigen::internal::transform_take_affine_part::run(MatrixType & m)
```

AST · строки 1262–1263

```
1263 Возвращает m.template block<TransformType::Dim,TransformType::HDim>(0,0)
```

<a id="sym-1796757"></a>

## Eigen::internal::transform_take_affine_part::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1264 · function

```
ConstAffinePart Eigen::internal::transform_take_affine_part::run(const MatrixType & m)
```

AST · строки 1264–1265

```
1265 Возвращает m.template block<TransformType::Dim,TransformType::HDim>(0,0)
```

<a id="sym-1796758"></a>

## Eigen::internal::transform_take_affine_part::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1271 · function

```
MatrixType & Eigen::internal::transform_take_affine_part::run(MatrixType & m)
```

Границы Ctags · строки 1271–1271

```
1271 Возвращает m
```

<a id="sym-1796759"></a>

## Eigen::internal::transform_take_affine_part::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1272 · function

```
const MatrixType & Eigen::internal::transform_take_affine_part::run(const MatrixType & m)
```

Границы Ctags · строки 1272–1272

```
1272 Возвращает m
```

<a id="sym-1796760"></a>

## Eigen::internal::transform_construct_from_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1282 · function

```
void Eigen::internal::transform_construct_from_matrix::run(Transform<typename Other::Scalar,Dim,Mode,Options> * transform,const Other & other)
```

AST · строки 1282–1287

```
1284 Записывает в transform->linear() значение other
1285 Вызывает transform->translation().setZero()
1286 Вызывает transform->makeAffine()
```

<a id="sym-1796761"></a>

## Eigen::internal::transform_construct_from_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1293 · function

```
void Eigen::internal::transform_construct_from_matrix::run(Transform<typename Other::Scalar,Dim,Mode,Options> * transform,const Other & other)
```

AST · строки 1293–1297

```
1295 Записывает в transform->affine() значение other
1296 Вызывает transform->makeAffine()
```

<a id="sym-1796762"></a>

## Eigen::internal::transform_construct_from_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1303 · function

```
void Eigen::internal::transform_construct_from_matrix::run(Transform<typename Other::Scalar,Dim,Mode,Options> * transform,const Other & other)
```

AST · строки 1303–1304

```
1304 Записывает в transform->matrix() значение other
```

<a id="sym-1796763"></a>

## Eigen::internal::transform_construct_from_matrix::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1310 · function

```
void Eigen::internal::transform_construct_from_matrix::run(Transform<typename Other::Scalar,Dim,AffineCompact,Options> * transform,const Other & other)
```

AST · строки 1310–1311

```
1311 Записывает в transform->matrix() значение other.template block<Dim,HDim>(0,0)
```

<a id="sym-1796764"></a>

## Eigen::internal::transform_right_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1336 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::transform_right_product_impl::run(const TransformType & T,const MatrixType & other)
```

AST · строки 1336–1339

```
1338 Возвращает T.matrix() * other
```

<a id="sym-1796765"></a>

## Eigen::internal::transform_right_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1354 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::transform_right_product_impl::run(const TransformType & T,const MatrixType & other)
```

AST · строки 1354–1365

```
1356 Вызывает EIGEN_STATIC_ASSERT(OtherRows==HDim, YOU_MIXED_MATRICES_OF_DIFFERENT_SIZES)
1358 Операция — typedef Block<ResultType, Dim, OtherCols, int(MatrixType::RowsAtCompileTime)==Dim> TopLeftLhs;
1360 Объявляет — ResultType res(other.rows(),other.cols());
1361 Записывает в TopLeftLhs(res, 0, 0, Dim, other.cols()).noalias() значение T.affine() * other
1362 Записывает в res.row(OtherRows-1) значение other.row(OtherRows-1)
1364 Возвращает res
```

<a id="sym-1796766"></a>

## Eigen::internal::transform_right_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1380 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::transform_right_product_impl::run(const TransformType & T,const MatrixType & other)
```

AST · строки 1380–1389

```
1382 Вызывает EIGEN_STATIC_ASSERT(OtherRows==Dim, YOU_MIXED_MATRICES_OF_DIFFERENT_SIZES)
1384 Операция — typedef Block<ResultType, Dim, OtherCols, true> TopLeftLhs;
1385 Объявляет — ResultType res(Replicate<typename TransformType::ConstTranslationPart, 1, OtherCols>(T.translation(),1,other.cols()));
1386 Обновляет TopLeftLhs(res, 0, 0, Dim, other.cols()).noalias() операцией += с T.linear() * other
1388 Возвращает res
```

<a id="sym-1796767"></a>

## Eigen::internal::transform_right_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1405 · function

```
EIGEN_DEVICE_FUNC EIGEN_STRONG_INLINE ResultType Eigen::internal::transform_right_product_impl::run(const TransformType & T,const MatrixType & other)
```

AST с фрагментами · строки 1405–1413

```
1407 Вызывает EIGEN_STATIC_ASSERT(OtherRows==Dim, YOU_MIXED_MATRICES_OF_DIFFERENT_SIZES)
1409 Объявляет — Matrix<typename ResultType::Scalar, Dim+1, 1> rhs;
1410 Записывает в rhs.template head<Dim>() значение other
1410 Обновляет rhs[Dim] операцией = typename с ResultType::Scalar(1)
1411 Объявляет — Matrix<typename ResultType::Scalar, WorkingRows, 1> res(T.matrix() * rhs);
1412 Возвращает res.template head<Dim>()
```

<a id="sym-1796768"></a>

## Eigen::internal::transform_left_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1427 · function

```
ResultType Eigen::internal::transform_left_product_impl::run(const Other & other,const TransformType & tr)
```

AST · строки 1427–1428

```
1428 Возвращает ResultType(other * tr.matrix())
```

<a id="sym-1796769"></a>

## Eigen::internal::transform_left_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1438 · function

```
ResultType Eigen::internal::transform_left_product_impl::run(const Other & other,const TransformType & tr)
```

AST · строки 1438–1444

```
1440 Объявляет — ResultType res;
1441 Записывает в res.matrix().noalias() значение other.template block<HDim,Dim>(0,0) * tr.matrix()
1442 Обновляет res.matrix().col(Dim) операцией += с other.col(Dim)
1443 Возвращает res
```

<a id="sym-1796770"></a>

## Eigen::internal::transform_left_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1454 · function

```
ResultType Eigen::internal::transform_left_product_impl::run(const Other & other,const TransformType & tr)
```

AST · строки 1454–1460

```
1456 Объявляет — ResultType res;
1457 Записывает в res.affine().noalias() значение other * tr.matrix()
1458 Записывает в res.matrix().row(Dim) значение tr.matrix().row(Dim)
1459 Возвращает res
```

<a id="sym-1796771"></a>

## Eigen::internal::transform_left_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1470 · function

```
ResultType Eigen::internal::transform_left_product_impl::run(const Other & other,const TransformType & tr)
```

AST · строки 1470–1476

```
1472 Объявляет — ResultType res;
1473 Записывает в res.matrix().noalias() значение other.template block<Dim,Dim>(0,0) * tr.matrix()
1474 Обновляет res.translation() операцией += с other.col(Dim)
1475 Возвращает res
```

<a id="sym-1796772"></a>

## Eigen::internal::transform_left_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1486 · function

```
ResultType Eigen::internal::transform_left_product_impl::run(const Other & other,const TransformType & tr)
```

AST · строки 1486–1494

```
1488 Объявляет — TransformType res;
1489 Если (Mode!=int(AffineCompact))
1490   Записывает в res.matrix().row(Dim) значение tr.matrix().row(Dim)
1491 Записывает в res.matrix().template topRows<Dim>().noalias() значение other * tr.matrix().template topRows<Dim>()
1493 Возвращает res
```

<a id="sym-1796773"></a>

## Eigen::internal::transform_transform_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1508 · function

```
ResultType Eigen::internal::transform_transform_product_impl::run(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1508–1515

```
1510 Объявляет — ResultType res;
1511 Записывает в res.linear() значение lhs.linear() * rhs.linear()
1512 Записывает в res.translation() значение lhs.linear() * rhs.translation() + lhs.translation()
1513 Вызывает res.makeAffine()
1514 Возвращает res
```

<a id="sym-1796774"></a>

## Eigen::internal::transform_transform_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1524 · function

```
ResultType Eigen::internal::transform_transform_product_impl::run(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1524–1527

```
1526 Возвращает ResultType( lhs.matrix() * rhs.matrix() )
```

<a id="sym-1796775"></a>

## Eigen::internal::transform_transform_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1536 · function

```
ResultType Eigen::internal::transform_transform_product_impl::run(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1536–1542

```
1538 Объявляет — ResultType res;
1539 Записывает в res.matrix().template topRows<Dim>() значение lhs.matrix() * rhs.matrix()
1540 Записывает в res.matrix().row(Dim) значение rhs.matrix().row(Dim)
1541 Возвращает res
```

<a id="sym-1796776"></a>

## Eigen::internal::transform_transform_product_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/Transform.h, строка 1551 · function

```
ResultType Eigen::internal::transform_transform_product_impl::run(const Lhs & lhs,const Rhs & rhs)
```

AST · строки 1551–1556

```
1553 Объявляет — ResultType res(lhs.matrix().template leftCols<Dim>() * rhs.matrix());
1554 Обновляет res.matrix().col(Dim) операцией += с lhs.matrix().col(Dim)
1555 Возвращает res
```

<a id="sym-1796777"></a>

## Eigen::Translation::Translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 54 · function

```
EIGEN_DEVICE_FUNC Eigen::Translation::Translation()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1796778"></a>

## Eigen::Translation::Translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 56 · function

```
EIGEN_DEVICE_FUNC Eigen::Translation::Translation(const Scalar & sx,const Scalar & sy)
```

AST · строки 56–61

```
58 Вызывает eigen_assert(Dim==2)
59 Записывает в m_coeffs.x() значение sx
60 Записывает в m_coeffs.y() значение sy
```

<a id="sym-1796779"></a>

## Eigen::Translation::Translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 63 · function

```
EIGEN_DEVICE_FUNC Eigen::Translation::Translation(const Scalar & sx,const Scalar & sy,const Scalar & sz)
```

AST · строки 63–69

```
65 Вызывает eigen_assert(Dim==3)
66 Записывает в m_coeffs.x() значение sx
67 Записывает в m_coeffs.y() значение sy
68 Записывает в m_coeffs.z() значение sz
```

<a id="sym-1796780"></a>

## Eigen::Translation::Translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 71 · function

```
EIGEN_DEVICE_FUNC Eigen::Translation::Translation(const VectorType & vector)
```

Границы Ctags · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-1796781"></a>

## Eigen::Translation::x

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 74 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Translation::x() const
```

Возвращает результат m_coeffs.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает m_coeffs.x()
```

<a id="sym-1796782"></a>

## Eigen::Translation::y

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 76 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Translation::y() const
```

Возвращает результат m_coeffs.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает m_coeffs.y()
```

<a id="sym-1796783"></a>

## Eigen::Translation::z

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 78 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::Translation::z() const
```

Возвращает результат m_coeffs.z без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–78

```
78 Возвращает m_coeffs.z()
```

<a id="sym-1796784"></a>

## Eigen::Translation::x

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 81 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Translation::x()
```

Возвращает результат m_coeffs.x без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает m_coeffs.x()
```

<a id="sym-1796785"></a>

## Eigen::Translation::y

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 83 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Translation::y()
```

Возвращает результат m_coeffs.y без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 83–83

```
83 Возвращает m_coeffs.y()
```

<a id="sym-1796786"></a>

## Eigen::Translation::z

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 85 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::Translation::z()
```

Возвращает результат m_coeffs.z без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает m_coeffs.z()
```

<a id="sym-1796787"></a>

## Eigen::Translation::vector

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 87 · function

```
EIGEN_DEVICE_FUNC const VectorType & Eigen::Translation::vector() const
```

Границы Ctags · строки 87–87

```
87 Возвращает m_coeffs
```

<a id="sym-1796788"></a>

## Eigen::Translation::vector

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 88 · function

```
EIGEN_DEVICE_FUNC VectorType & Eigen::Translation::vector()
```

Границы Ctags · строки 88–88

```
88 Возвращает m_coeffs
```

<a id="sym-1796789"></a>

## Eigen::Translation::translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 90 · function

```
EIGEN_DEVICE_FUNC const VectorType & Eigen::Translation::translation() const
```

Границы Ctags · строки 90–90

```
90 Возвращает m_coeffs
```

<a id="sym-1796790"></a>

## Eigen::Translation::translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 91 · function

```
EIGEN_DEVICE_FUNC VectorType & Eigen::Translation::translation()
```

Границы Ctags · строки 91–91

```
91 Возвращает m_coeffs
```

<a id="sym-1796791"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 94 · function

```
EIGEN_DEVICE_FUNC Translation Eigen::Translation::operator *(const Translation & other) const
```

Возвращает результат Translation с аргументами m_coeffs + other.m_coeffs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–95

```
95 Возвращает Translation(m_coeffs + other.m_coeffs)
```

<a id="sym-1796792"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 98 · prototype

```
EIGEN_DEVICE_FUNC AffineTransformType Eigen::Translation::operator *(const UniformScaling<Scalar> & other) const
```

Комментарий исходника

```
Concatenates a translation and a uniform scaling
```

<a id="sym-1796793"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 102 · prototype

```
EIGEN_DEVICE_FUNC AffineTransformType Eigen::Translation::operator *(const EigenBase<OtherDerived> & linear) const
```

Комментарий исходника

```
Concatenates a translation and a linear transformation
```

<a id="sym-1796794"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 106 · function

```
EIGEN_DEVICE_FUNC IsometryTransformType Eigen::Translation::operator *(const RotationBase<Derived,Dim> & r) const
```

AST · строки 106–107

```
107 Возвращает *this * IsometryTransformType(r)
```

<a id="sym-1796795"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 112 · function

```
EIGEN_DEVICE_FUNC AffineTransformType Eigen::operator *(const EigenBase<OtherDerived> & linear,const Translation & t)
```

AST · строки 112–121

```
114 Объявляет — AffineTransformType res;
115 Вызывает res.matrix().setZero()
116 Записывает в res.linear() значение linear.derived()
117 Записывает в res.translation() значение linear.derived() * t.m_coeffs
118 Вызывает res.matrix().row(Dim).setZero()
119 Записывает в res(Dim,Dim) значение Scalar(1)
120 Возвращает res
```

<a id="sym-1796796"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 125 · function

```
EIGEN_DEVICE_FUNC Transform<Scalar,Dim,Mode> Eigen::Translation::operator *(const Transform<Scalar,Dim,Mode,Options> & t) const
```

AST · строки 125–130

```
127 Объявляет — Transform<Scalar,Dim,Mode> res = t;
128 Вызывает res.pretranslate(m_coeffs)
129 Возвращает res
```

<a id="sym-1796797"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 135 · function

```
internal::enable_if<Derived::IsVectorAtCompileTime,VectorType>::type Eigen::Translation::operator *(const MatrixBase<Derived> & vec) const
```

AST · строки 135–136

```
136 Возвращает m_coeffs + vec.derived()
```

<a id="sym-1796798"></a>

## Eigen::Translation::inverse

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 139 · function

```
Translation Eigen::Translation::inverse() const
```

Возвращает результат Translation с аргументами -m_coeffs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает Translation(-m_coeffs)
```

<a id="sym-1796799"></a>

## Eigen::Translation::Identity

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 141 · function

```
const Translation Eigen::Translation::Identity()
```

AST · строки 141–141

```
141 Возвращает Translation(VectorType::Zero())
```

<a id="sym-1796800"></a>

## Eigen::Translation::cast

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 149 · function

```
EIGEN_DEVICE_FUNC typename internal::cast_return_type<Translation,Translation<NewScalarType,Dim>>::type Eigen::Translation::cast() const
```

AST с фрагментами · строки 149–150

```
150 Возвращает typename internal::cast_return_type<Translation,Translation<NewScalarType,Dim> >::type(*this)
```

<a id="sym-1796801"></a>

## Eigen::Translation::Translation

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 154 · function

```
EIGEN_DEVICE_FUNC Eigen::Translation::Translation(const Translation<OtherScalarType,Dim> & other)
```

AST · строки 154–155

```
155 Записывает в m_coeffs значение other.vector().template cast<Scalar>()
```

<a id="sym-1796802"></a>

## Eigen::Translation::isApprox

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 161 · function

```
EIGEN_DEVICE_FUNC bool Eigen::Translation::isApprox(const Translation & other,const typename NumTraits<Scalar>::Real & prec=NumTraits<Scalar>::dummy_precision ()) const
```

Возвращает результат m_coeffs.isApprox с аргументами other.m_coeffs, prec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–162

```
162 Возвращает m_coeffs.isApprox(other.m_coeffs, prec)
```

<a id="sym-1796803"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 176 · function

```
EIGEN_DEVICE_FUNC typename Translation<Scalar,Dim>::AffineTransformType Eigen::Translation::operator *(const UniformScaling<Scalar> & other) const
```

AST · строки 176–184

```
178 Объявляет — AffineTransformType res;
179 Вызывает res.matrix().setZero()
180 Вызывает res.linear().diagonal().fill(other.factor())
181 Записывает в res.translation() значение m_coeffs
182 Записывает в res(Dim,Dim) значение Scalar(1)
183 Возвращает res
```

<a id="sym-1796804"></a>

## Eigen::Translation::operator *

Source/ThirdParty/Eigen/Eigen/src/Geometry/Translation.h, строка 189 · function

```
EIGEN_DEVICE_FUNC typename Translation<Scalar,Dim>::AffineTransformType Eigen::Translation::operator *(const EigenBase<OtherDerived> & linear) const
```

AST · строки 189–198

```
191 Объявляет — AffineTransformType res;
192 Вызывает res.matrix().setZero()
193 Записывает в res.linear() значение linear.derived()
194 Записывает в res.translation() значение m_coeffs
195 Вызывает res.matrix().row(Dim).setZero()
196 Записывает в res(Dim,Dim) значение Scalar(1)
197 Возвращает res
```

<a id="sym-1796805"></a>

## Eigen::umeyama

Source/ThirdParty/Eigen/Eigen/src/Geometry/Umeyama.h, строка 95 · function

```
internal::umeyama_transform_matrix_type<Derived,OtherDerived>::type Eigen::umeyama(const MatrixBase<Derived> & src,const MatrixBase<OtherDerived> & dst,bool with_scaling=true)
```

AST с фрагментами · строки 95–162

```
97 Операция — typedef typename internal::umeyama_transform_matrix_type<Derived, OtherDerived>::type TransformationMatrixType;
98 Операция — typedef typename internal::traits<TransformationMatrixType>::Scalar Scalar;
99 Операция — typedef typename NumTraits<Scalar>::Real RealScalar;
101 Вызывает EIGEN_STATIC_ASSERT(!NumTraits<Scalar>::IsComplex, NUMERIC_TYPE_MUST_BE_REAL)
102 Вызывает EIGEN_STATIC_ASSERT((internal::is_same<Scalar, typename internal::traits<OtherDerived>::Scalar>::value), YOU_MIXED_DIFFERENT_NUMERIC_TYPES__YOU_NEED_TO_USE_THE_CAST_METHOD_OF_MATRIXBASE_TO_CAST_NUMERIC_TYPES_EXPLICITLY)
105 Операция — enum { Dimension = EIGEN_SIZE_MIN_PREFER_DYNAMIC(Derived::RowsAtCompileTime, OtherDerived::RowsAtCompileTime) }
107 Операция — typedef Matrix<Scalar, Dimension, 1> VectorType;
108 Операция — typedef Matrix<Scalar, Dimension, Dimension> MatrixType;
109 Операция — typedef typename internal::plain_matrix_type_row_major<Derived>::type RowMajorMatrixType;
111 Объявляет — const Index m = src.rows();
112 Объявляет — const Index n = src.cols();
115 Объявляет — const RealScalar one_over_n = RealScalar(1) / static_cast<RealScalar>(n);
118 Объявляет — const VectorType src_mean = src.rowwise().sum() * one_over_n;
119 Объявляет — const VectorType dst_mean = dst.rowwise().sum() * one_over_n;
122 Объявляет — const RowMajorMatrixType src_demean = src.colwise() - src_mean;
123 Объявляет — const RowMajorMatrixType dst_demean = dst.colwise() - dst_mean;
126 Объявляет — const Scalar src_var = src_demean.rowwise().squaredNorm().sum() * one_over_n;
129 Объявляет — const MatrixType sigma = one_over_n * dst_demean * src_demean.transpose();
131 Объявляет — JacobiSVD<MatrixType> svd(sigma, ComputeFullU | ComputeFullV);
134 Объявляет — TransformationMatrixType Rt = TransformationMatrixType::Identity(m+1,m+1);
137 Объявляет — VectorType S = VectorType::Ones(m);
139 Если ( svd.matrixU().determinant() * svd.matrixV().determinant() < 0 )
140   Записывает в S(m-1) значение -1
143 Записывает в Rt.block(0,0,m,m).noalias() значение svd.matrixU() * S.asDiagonal() * svd.matrixV().transpose()
145 Если (with_scaling)
148   Объявляет — const Scalar c = Scalar(1)/src_var * svd.singularValues().dot(S);
151   Записывает в Rt.col(m).head(m) значение dst_mean
152   Обновляет Rt.col(m).head(m).noalias() операцией -= с c*Rt.topLeftCorner(m,m)*src_mean
153   Обновляет Rt.block(0,0,m,m) операцией *= с c
155 Иначе
157   Записывает в Rt.col(m).head(m) значение dst_mean
158   Обновляет Rt.col(m).head(m).noalias() операцией -= с Rt.topLeftCorner(m,m)*src_mean
161 Возвращает Rt
```

<a id="sym-1796806"></a>

## Eigen::internal::quat_product::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/arch/Geometry_SIMD.h, строка 26 · function

```
Quaternion<float> Eigen::internal::quat_product::run(const QuaternionBase<Derived> & _a,const QuaternionBase<OtherDerived> & _b)
```

AST · строки 26–46

```
28 Объявляет — evaluator<typename Derived::Coefficients> ae(_a.coeffs());
29 Объявляет — evaluator<typename OtherDerived::Coefficients> be(_b.coeffs());
30 Объявляет — Quaternion<float> res;
31 Объявляет — const float neg_zero = numext::bit_cast<float>(0x80000000u);
32 Объявляет — const float arr[4] = {0.f, 0.f, 0.f, neg_zero};
33 Объявляет — const Packet4f mask = ploadu<Packet4f>(arr);
34 Объявляет — Packet4f a = ae.template packet<AAlignment,Packet4f>(0);
35 Объявляет — Packet4f b = be.template packet<BAlignment,Packet4f>(0);
36 Объявляет — Packet4f s1 = pmul(vec4f_swizzle1(a,1,2,0,2),vec4f_swizzle1(b,2,0,1,2));
37 Объявляет — Packet4f s2 = pmul(vec4f_swizzle1(a,3,3,3,1),vec4f_swizzle1(b,0,1,2,1));
38 Вызывает pstoret<float,Packet4f,ResAlignment>( &res.x(), padd(psub(pmul(a,vec4f_swizzle1(b,3,3,3,3)), pmul(vec4f_swizzle1(a,2,0,1,0), vec4f_swizzle1(b,1,2,0,0))), pxor(mask,padd(s1,s2))))
45 Возвращает res
```

<a id="sym-1796807"></a>

## Eigen::internal::quat_conj::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/arch/Geometry_SIMD.h, строка 55 · function

```
Quaternion<float> Eigen::internal::quat_conj::run(const QuaternionBase<Derived> & q)
```

AST · строки 55–64

```
57 Объявляет — evaluator<typename Derived::Coefficients> qe(q.coeffs());
58 Объявляет — Quaternion<float> res;
59 Объявляет — const float neg_zero = numext::bit_cast<float>(0x80000000u);
60 Объявляет — const float arr[4] = {neg_zero, neg_zero, neg_zero,0.f};
61 Объявляет — const Packet4f mask = ploadu<Packet4f>(arr);
62 Вызывает pstoret<float,Packet4f,ResAlignment>(&res.x(), pxor(mask, qe.template packet<traits<Derived>::Alignment,Packet4f>(0)))
63 Возвращает res
```

<a id="sym-1796808"></a>

## Eigen::internal::cross3_impl::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/arch/Geometry_SIMD.h, строка 75 · function

```
plain_matrix_type<VectorLhs>::type Eigen::internal::cross3_impl::run(const VectorLhs & lhs,const VectorRhs & rhs)
```

AST · строки 75–86

```
77 Объявляет — evaluator<VectorLhs> lhs_eval(lhs);
78 Объявляет — evaluator<VectorRhs> rhs_eval(rhs);
79 Объявляет — Packet4f a = lhs_eval.template packet<traits<VectorLhs>::Alignment,Packet4f>(0);
80 Объявляет — Packet4f b = rhs_eval.template packet<traits<VectorRhs>::Alignment,Packet4f>(0);
81 Объявляет — Packet4f mul1 = pmul(vec4f_swizzle1(a,1,2,0,3),vec4f_swizzle1(b,2,0,1,3));
82 Объявляет — Packet4f mul2 = pmul(vec4f_swizzle1(a,2,0,1,3),vec4f_swizzle1(b,1,2,0,3));
83 Объявляет — typename plain_matrix_type<VectorLhs>::type res;
84 Вызывает pstoret<float,Packet4f,ResAlignment>(&res.x(),psub(mul1,mul2))
85 Возвращает res
```

<a id="sym-1796809"></a>

## Eigen::internal::quat_product::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/arch/Geometry_SIMD.h, строка 101 · function

```
Quaternion<double> Eigen::internal::quat_product::run(const QuaternionBase<Derived> & _a,const QuaternionBase<OtherDerived> & _b)
```

AST · строки 101–138

```
103 Объявляет — Quaternion<double> res;
105 Объявляет — evaluator<typename Derived::Coefficients> ae(_a.coeffs());
106 Объявляет — evaluator<typename OtherDerived::Coefficients> be(_b.coeffs());
108 Объявляет — const double* a = _a.coeffs().data();
109 Объявляет — Packet2d b_xy = be.template packet<BAlignment,Packet2d>(0);
110 Объявляет — Packet2d b_zw = be.template packet<BAlignment,Packet2d>(2);
111 Объявляет — Packet2d a_xx = pset1<Packet2d>(a[0]);
112 Объявляет — Packet2d a_yy = pset1<Packet2d>(a[1]);
113 Объявляет — Packet2d a_zz = pset1<Packet2d>(a[2]);
114 Объявляет — Packet2d a_ww = pset1<Packet2d>(a[3]);
117 Объявляет — Packet2d t1, t2;
124 Записывает в t1 значение padd(pmul(a_ww, b_xy), pmul(a_yy, b_zw))
125 Записывает в t2 значение psub(pmul(a_zz, b_xy), pmul(a_xx, b_zw))
126 Вызывает pstoret<double,Packet2d,ResAlignment>(&res.x(), paddsub(t1, preverse(t2)))
133 Записывает в t1 значение psub(pmul(a_ww, b_zw), pmul(a_yy, b_xy))
134 Записывает в t2 значение padd(pmul(a_zz, b_zw), pmul(a_xx, b_xy))
135 Вызывает pstoret<double,Packet2d,ResAlignment>(&res.z(), preverse(paddsub(preverse(t1), t2)))
137 Возвращает res
```

<a id="sym-1796810"></a>

## Eigen::internal::quat_conj::run

Source/ThirdParty/Eigen/Eigen/src/Geometry/arch/Geometry_SIMD.h, строка 147 · function

```
Quaternion<double> Eigen::internal::quat_conj::run(const QuaternionBase<Derived> & q)
```

AST · строки 147–159

```
149 Объявляет — evaluator<typename Derived::Coefficients> qe(q.coeffs());
150 Объявляет — Quaternion<double> res;
151 Объявляет — const double neg_zero = numext::bit_cast<double>(0x8000000000000000ull);
152 Объявляет — const double arr1[2] = {neg_zero, neg_zero};
153 Объявляет — const double arr2[2] = {neg_zero, 0.0};
154 Объявляет — const Packet2d mask0 = ploadu<Packet2d>(arr1);
155 Объявляет — const Packet2d mask2 = ploadu<Packet2d>(arr2);
156 Вызывает pstoret<double,Packet2d,ResAlignment>(&res.x(), pxor(mask0, qe.template packet<traits<Derived>::Alignment,Packet2d>(0)))
157 Вызывает pstoret<double,Packet2d,ResAlignment>(&res.z(), pxor(mask2, qe.template packet<traits<Derived>::Alignment,Packet2d>(2)))
158 Возвращает res
```

<a id="sym-1796811"></a>

## Eigen::internal::make_block_householder_triangular_factor

Source/ThirdParty/Eigen/Eigen/src/Householder/BlockHouseholder.h, строка 51 · function

```
void Eigen::internal::make_block_householder_triangular_factor(TriangularFactorType & triFactor,const VectorsType & vectors,const CoeffsType & hCoeffs)
```

AST · строки 51–79

```
53 Объявляет — const Index nbVecs = vectors.cols();
54 Вызывает eigen_assert(triFactor.rows() == nbVecs && triFactor.cols() == nbVecs && vectors.rows()>=nbVecs)
56 Цикл — for(Index i = nbVecs-1; i >=0 ; --i)
58   Объявляет — Index rs = vectors.rows() - i - 1;
59   Объявляет — Index rt = nbVecs-i-1;
61   Если (rt>0)
63     Записывает в triFactor.row(i).tail(rt).noalias() значение -hCoeffs(i) * vectors.col(i).tail(rs).adjoint() * vectors.bottomRightCorner(rs, rt).template triangularView<UnitLower>()
68     Цикл — for(Index j=nbVecs-1; j>i; --j)
70       Объявляет — typename TriangularFactorType::Scalar z = triFactor(i,j);
71       Записывает в triFactor(i,j) значение z * triFactor(j,j)
72       Если (nbVecs-j-1>0)
73         Обновляет triFactor.row(i).tail(nbVecs-j-1) операцией += с z * triFactor.row(j).tail(nbVecs-j-1)
77   Записывает в triFactor(i,i) значение hCoeffs(i)
```

<a id="sym-1796812"></a>

## Eigen::internal::apply_block_householder_on_the_left

Source/ThirdParty/Eigen/Eigen/src/Householder/BlockHouseholder.h, строка 86 · function

```
void Eigen::internal::apply_block_householder_on_the_left(MatrixType & mat,const VectorsType & vectors,const CoeffsType & hCoeffs,bool forward)
```

AST · строки 86–104

```
88 Операция — enum { TFactorSize = MatrixType::ColsAtCompileTime }
89 Объявляет — Index nbVecs = vectors.cols();
90 Объявляет — Matrix<typename MatrixType::Scalar, TFactorSize, TFactorSize, RowMajor> T(nbVecs,nbVecs);
92 Если (forward)
92   Вызывает make_block_householder_triangular_factor(T, vectors, hCoeffs)
93 Иначе
93   Вызывает make_block_householder_triangular_factor(T, vectors, hCoeffs.conjugate())
94 Объявляет — const TriangularView<const VectorsType, UnitLower> V(vectors);
97 Объявляет — Matrix<typename MatrixType::Scalar,VectorsType::ColsAtCompileTime,MatrixType::ColsAtCompileTime, (VectorsType::MaxColsAtCompileTime==1 && MatrixType::MaxColsAtCompileTime!=1)?RowMajor:ColMajor, VectorsType::MaxColsAtCompileTime,MatrixType::MaxColsAtCompileTime> tmp = V.adjoint() * mat;
101 Если (forward)
101   Записывает в tmp значение T.template triangularView<Upper>() * tmp
102 Иначе
102   Записывает в tmp значение T.template triangularView<Upper>().adjoint() * tmp
103 Обновляет mat.noalias() операцией -= с V * tmp
```

<a id="sym-1796813"></a>

## Eigen::MatrixBase::makeHouseholderInPlace

Source/ThirdParty/Eigen/Eigen/src/Householder/Householder.h, строка 43 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::makeHouseholderInPlace(Scalar & tau,RealScalar & beta)
```

AST · строки 43–47

```
45 Объявляет — VectorBlock<Derived, internal::decrement_size<Base::SizeAtCompileTime>::ret> essentialPart(derived(), 1, size()-1);
46 Вызывает makeHouseholder(essentialPart, tau, beta)
```

<a id="sym-1796814"></a>

## Eigen::MatrixBase::makeHouseholder

Source/ThirdParty/Eigen/Eigen/src/Householder/Householder.h, строка 67 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::makeHouseholder(EssentialPart & essential,Scalar & tau,RealScalar & beta) const
```

AST с фрагментами · строки 67–96

```
72 Объявляет — using std::sqrt;
73 Объявляет — using numext::conj;
75 Вызывает EIGEN_STATIC_ASSERT_VECTOR_ONLY(EssentialPart)
76 Объявляет — VectorBlock<const Derived, EssentialPart::SizeAtCompileTime> tail(derived(), 1, size()-1);
78 Объявляет — RealScalar tailSqNorm = size()==1 ? RealScalar(0) : tail.squaredNorm();
79 Объявляет — Scalar c0 = coeff(0);
80 Объявляет — const RealScalar tol = (std::numeric_limits<RealScalar>::min)();
82 Если (tailSqNorm <= tol && numext::abs2(numext::imag(c0))<=tol)
84   Записывает в tau значение RealScalar(0)
85   Записывает в beta значение numext::real(c0)
86   Вызывает essential.setZero()
88 Иначе
90   Записывает в beta значение sqrt(numext::abs2(c0) + tailSqNorm)
91   Если (numext::real(c0)>=RealScalar(0))
92     Записывает в beta значение -beta
93   Записывает в essential значение tail / (c0 - beta)
94   Записывает в tau значение conj((beta - c0) / beta)
```

<a id="sym-1796815"></a>

## Eigen::MatrixBase::applyHouseholderOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Householder/Householder.h, строка 116 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyHouseholderOnTheLeft(const EssentialPart & essential,const Scalar & tau,Scalar * workspace)
```

AST · строки 116–134

```
121 Если (rows() == 1)
123   Обновляет *this операцией *= с Scalar(1)-tau
125 Иначе
125   Если (tau!=Scalar(0))
127     Объявляет — Map<typename internal::plain_row_type<PlainObject>::type> tmp(workspace,cols());
128     Объявляет — Block<Derived, EssentialPart::SizeAtCompileTime, Derived::ColsAtCompileTime> bottom(derived(), 1, 0, rows()-1, cols());
129     Записывает в tmp.noalias() значение essential.adjoint() * bottom
130     Обновляет tmp операцией += с this->row(0)
131     Обновляет this->row(0) операцией -= с tau * tmp
132     Обновляет bottom.noalias() операцией -= с tau * essential * tmp
```

<a id="sym-1796816"></a>

## Eigen::MatrixBase::applyHouseholderOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Householder/Householder.h, строка 154 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyHouseholderOnTheRight(const EssentialPart & essential,const Scalar & tau,Scalar * workspace)
```

AST · строки 154–172

```
159 Если (cols() == 1)
161   Обновляет *this операцией *= с Scalar(1)-tau
163 Иначе
163   Если (tau!=Scalar(0))
165     Объявляет — Map<typename internal::plain_col_type<PlainObject>::type> tmp(workspace,rows());
166     Объявляет — Block<Derived, Derived::RowsAtCompileTime, EssentialPart::SizeAtCompileTime> right(derived(), 0, 1, rows(), cols()-1);
167     Записывает в tmp.noalias() значение right * essential
168     Обновляет tmp операцией += с this->col(0)
169     Обновляет this->col(0) операцией -= с tau * tmp
170     Обновляет right.noalias() операцией -= с tau * tmp * essential.adjoint()
```

<a id="sym-1796817"></a>

## Eigen::internal::hseq_side_dependent_impl::essentialVector

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 90 · function

```
EIGEN_DEVICE_FUNC const EssentialVectorType Eigen::internal::hseq_side_dependent_impl::essentialVector(const HouseholderSequenceType & h,Index k)
```

AST · строки 90–94

```
92 Объявляет — Index start = k+1+h.m_shift;
93 Возвращает Block<const VectorsType,Dynamic,1>(h.m_vectors, start, k, h.rows()-start, 1)
```

<a id="sym-1796818"></a>

## Eigen::internal::hseq_side_dependent_impl::essentialVector

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 102 · function

```
const EssentialVectorType Eigen::internal::hseq_side_dependent_impl::essentialVector(const HouseholderSequenceType & h,Index k)
```

AST · строки 102–106

```
104 Объявляет — Index start = k+1+h.m_shift;
105 Возвращает Block<const VectorsType,1,Dynamic>(h.m_vectors, k, start, 1, h.rows()-start).transpose()
```

<a id="sym-1796819"></a>

## Eigen::HouseholderSequence::HouseholderSequence

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 183 · function

```
EIGEN_DEVICE_FUNC Eigen::HouseholderSequence::HouseholderSequence(const VectorsType & v,const CoeffsType & h)
```

AST · строки 183–187

```
184 Инициализирует — : m_vectors(v), m_coeffs(h), m_reverse(false), m_length(v.diagonalSize()), m_shift(0)
186 Пустое тело функции.
```

<a id="sym-1796820"></a>

## Eigen::HouseholderSequence::HouseholderSequence

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 191 · function

```
EIGEN_DEVICE_FUNC Eigen::HouseholderSequence::HouseholderSequence(const HouseholderSequence & other)
```

AST · строки 191–198

```
192 Инициализирует — : m_vectors(other.m_vectors), m_coeffs(other.m_coeffs), m_reverse(other.m_reverse), m_length(other.m_length), m_shift(other.m_shift)
197 Пустое тело функции.
```

<a id="sym-1796821"></a>

## Eigen::HouseholderSequence::rows

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 205 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::HouseholderSequence::rows() const
```

Границы Ctags · строки 205–205

```
205 Возвращает Side==OnTheLeft ? m_vectors.rows() : m_vectors.cols()
```

<a id="sym-1796822"></a>

## Eigen::HouseholderSequence::cols

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 212 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::HouseholderSequence::cols() const
```

Возвращает результат rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 212–212

```
212 Возвращает rows()
```

<a id="sym-1796823"></a>

## Eigen::HouseholderSequence::essentialVector

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 229 · function

```
EIGEN_DEVICE_FUNC const EssentialVectorType Eigen::HouseholderSequence::essentialVector(Index k) const
```

AST · строки 229–233

```
231 Вызывает eigen_assert(k >= 0 && k < m_length)
232 Возвращает internal::hseq_side_dependent_impl<VectorsType,CoeffsType,Side>::essentialVector(*this, k)
```

<a id="sym-1796824"></a>

## Eigen::HouseholderSequence::transpose

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 236 · function

```
TransposeReturnType Eigen::HouseholderSequence::transpose() const
```

AST · строки 236–242

```
238 Возвращает TransposeReturnType(m_vectors.conjugate(), m_coeffs) .setReverseFlag(!m_reverse) .setLength(m_length) .setShift(m_shift)
```

<a id="sym-1796825"></a>

## Eigen::HouseholderSequence::conjugate

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 245 · function

```
ConjugateReturnType Eigen::HouseholderSequence::conjugate() const
```

AST · строки 245–251

```
247 Возвращает ConjugateReturnType(m_vectors.conjugate(), m_coeffs.conjugate()) .setReverseFlag(m_reverse) .setLength(m_length) .setShift(m_shift)
```

<a id="sym-1796826"></a>

## Eigen::HouseholderSequence::conjugateIf

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 259 · function

```
EIGEN_DEVICE_FUNC typename internal::conditional<Cond,ConjugateReturnType,ConstHouseholderSequence>::type Eigen::HouseholderSequence::conjugateIf() const
```

AST · строки 259–263

```
261 Операция — typedef typename internal::conditional<Cond,ConjugateReturnType,ConstHouseholderSequence>::type ReturnType;
262 Возвращает ReturnType(m_vectors.template conjugateIf<Cond>(), m_coeffs.template conjugateIf<Cond>())
```

<a id="sym-1796827"></a>

## Eigen::HouseholderSequence::adjoint

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 266 · function

```
AdjointReturnType Eigen::HouseholderSequence::adjoint() const
```

AST · строки 266–272

```
268 Возвращает AdjointReturnType(m_vectors, m_coeffs.conjugate()) .setReverseFlag(!m_reverse) .setLength(m_length) .setShift(m_shift)
```

<a id="sym-1796828"></a>

## Eigen::HouseholderSequence::inverse

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 275 · function

```
AdjointReturnType Eigen::HouseholderSequence::inverse() const
```

Возвращает результат adjoint без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–275

```
275 Возвращает adjoint()
```

<a id="sym-1796829"></a>

## Eigen::HouseholderSequence::evalTo

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 280 · function

```
EIGEN_DEVICE_FUNC void Eigen::HouseholderSequence::evalTo(DestType & dst) const
```

AST · строки 280–285

```
282 Объявляет — Matrix<Scalar, DestType::RowsAtCompileTime, 1, AutoAlign|ColMajor, DestType::MaxRowsAtCompileTime, 1> workspace(rows());
284 Вызывает evalTo(dst, workspace)
```

<a id="sym-1796830"></a>

## Eigen::HouseholderSequence::evalTo

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 290 · function

```
EIGEN_DEVICE_FUNC void Eigen::HouseholderSequence::evalTo(Dest & dst,Workspace & workspace) const
```

AST · строки 290–338

```
292 Вызывает workspace.resize(rows())
293 Объявляет — Index vecs = m_length;
294 Если (internal::is_same_dense(dst,m_vectors))
297   Вызывает dst.diagonal().setOnes()
298   Вызывает dst.template triangularView<StrictlyUpper>().setZero()
299   Цикл — for(Index k = vecs-1; k >= 0; --k)
301     Объявляет — Index cornerSize = rows() - k - m_shift;
302     Если (m_reverse)
303       Вызывает dst.bottomRightCorner(cornerSize, cornerSize) .applyHouseholderOnTheRight(essentialVector(k), m_coeffs.coeff(k), workspace.data())
305     Иначе
306       Вызывает dst.bottomRightCorner(cornerSize, cornerSize) .applyHouseholderOnTheLeft(essentialVector(k), m_coeffs.coeff(k), workspace.data())
310     Вызывает dst.col(k).tail(rows()-k-1).setZero()
313   Цикл — for(Index k = 0; k<cols()-vecs ; ++k)
314     Вызывает dst.col(k).tail(rows()-k-1).setZero()
316 Иначе
316   Если (m_length>BlockSize)
318     Вызывает dst.setIdentity(rows(), rows())
319     Если (m_reverse)
320       Вызывает applyThisOnTheLeft(dst,workspace,true)
321     Иначе
322       Вызывает applyThisOnTheLeft(dst,workspace,true)
324   Иначе
326     Вызывает dst.setIdentity(rows(), rows())
327     Цикл — for(Index k = vecs-1; k >= 0; --k)
329       Объявляет — Index cornerSize = rows() - k - m_shift;
330       Если (m_reverse)
331         Вызывает dst.bottomRightCorner(cornerSize, cornerSize) .applyHouseholderOnTheRight(essentialVector(k), m_coeffs.coeff(k), workspace.data())
333       Иначе
334         Вызывает dst.bottomRightCorner(cornerSize, cornerSize) .applyHouseholderOnTheLeft(essentialVector(k), m_coeffs.coeff(k), workspace.data())
```

<a id="sym-1796831"></a>

## Eigen::HouseholderSequence::applyThisOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 341 · function

```
void Eigen::HouseholderSequence::applyThisOnTheRight(Dest & dst) const
```

AST · строки 341–345

```
343 Объявляет — Matrix<Scalar,1,Dest::RowsAtCompileTime,RowMajor,1,Dest::MaxRowsAtCompileTime> workspace(dst.rows());
344 Вызывает applyThisOnTheRight(dst, workspace)
```

<a id="sym-1796832"></a>

## Eigen::HouseholderSequence::applyThisOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 349 · function

```
void Eigen::HouseholderSequence::applyThisOnTheRight(Dest & dst,Workspace & workspace) const
```

AST · строки 349–358

```
351 Вызывает workspace.resize(dst.rows())
352 Цикл — for(Index k = 0; k < m_length; ++k)
354   Объявляет — Index actual_k = m_reverse ? m_length-k-1 : k;
355   Вызывает dst.rightCols(rows()-m_shift-actual_k) .applyHouseholderOnTheRight(essentialVector(actual_k), m_coeffs.coeff(actual_k), workspace.data())
```

<a id="sym-1796833"></a>

## Eigen::HouseholderSequence::applyThisOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 361 · function

```
void Eigen::HouseholderSequence::applyThisOnTheLeft(Dest & dst,bool inputIsIdentity=false) const
```

AST · строки 361–365

```
363 Объявляет — Matrix<Scalar,1,Dest::ColsAtCompileTime,RowMajor,1,Dest::MaxColsAtCompileTime> workspace;
364 Вызывает applyThisOnTheLeft(dst, workspace, inputIsIdentity)
```

<a id="sym-1796834"></a>

## Eigen::HouseholderSequence::applyThisOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 369 · function

```
void Eigen::HouseholderSequence::applyThisOnTheLeft(Dest & dst,Workspace & workspace,bool inputIsIdentity=false) const
```

AST · строки 369–413

```
371 Если (inputIsIdentity && m_reverse)
372   Записывает в inputIsIdentity значение false
374 Если (m_length>=BlockSize && dst.cols()>1)
377   Объявляет — Index blockSize = m_length<Index(2*BlockSize) ? (m_length+1)/2 : Index(BlockSize);
378   Цикл — for(Index i = 0; i < m_length; i+=blockSize)
380     Объявляет — Index end = m_reverse ? (std::min)(m_length,i+blockSize) : m_length-i;
381     Объявляет — Index k = m_reverse ? i : (std::max)(Index(0),end-blockSize);
382     Объявляет — Index bs = end-k;
383     Объявляет — Index start = k + m_shift;
385     Операция — typedef Block<typename internal::remove_all<VectorsType>::type,Dynamic,Dynamic> SubVectorsType;
386     Объявляет — SubVectorsType sub_vecs1(m_vectors.const_cast_derived(), Side==OnTheRight ? k : start, Side==OnTheRight ? start : k, Side==OnTheRight ? bs : m_vectors.rows()-start, Side==OnTheRight ? m_vectors.cols()-start : bs);
390     Объявляет — typename internal::conditional<Side==OnTheRight, Transpose<SubVectorsType>, SubVectorsType&>::type sub_vecs(sub_vecs1);
392     Объявляет — Index dstStart = dst.rows()-rows()+m_shift+k;
393     Объявляет — Index dstRows = rows()-m_shift-k;
394     Объявляет — Block<Dest,Dynamic,Dynamic> sub_dst(dst, dstStart, inputIsIdentity ? dstStart : 0, dstRows, inputIsIdentity ? dstRows : dst.cols());
399     Вызывает apply_block_householder_on_the_left(sub_dst, sub_vecs, m_coeffs.segment(k, bs), !m_reverse)
402 Иначе
404   Вызывает workspace.resize(dst.cols())
405   Цикл — for(Index k = 0; k < m_length; ++k)
407     Объявляет — Index actual_k = m_reverse ? k : m_length-k-1;
408     Объявляет — Index dstStart = rows()-m_shift-actual_k;
409     Вызывает dst.bottomRightCorner(dstStart, inputIsIdentity ? dstStart : dst.cols()) .applyHouseholderOnTheLeft(essentialVector(actual_k), m_coeffs.coeff(actual_k), workspace.data())
```

<a id="sym-1796835"></a>

## Eigen::HouseholderSequence::operator *

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 423 · function

```
internal::matrix_type_times_scalar_type<Scalar,OtherDerived>::Type Eigen::HouseholderSequence::operator *(const MatrixBase<OtherDerived> & other) const
```

AST · строки 423–429

```
425 Объявляет — typename internal::matrix_type_times_scalar_type<Scalar, OtherDerived>::Type res(other.template cast<typename internal::matrix_type_times_scalar_type<Scalar,OtherDerived>::ResultScalar>());
427 Вызывает applyThisOnTheLeft(res, internal::is_identity<OtherDerived>::value && res.rows()==res.cols())
428 Возвращает res
```

<a id="sym-1796836"></a>

## Eigen::HouseholderSequence::setLength

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 443 · function

```
EIGEN_DEVICE_FUNC HouseholderSequence & Eigen::HouseholderSequence::setLength(Index length)
```

Границы Ctags · строки 443–447

```
445 Записывает в m_length значение length
446 Возвращает *this
```

<a id="sym-1796837"></a>

## Eigen::HouseholderSequence::setShift

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 461 · function

```
EIGEN_DEVICE_FUNC HouseholderSequence & Eigen::HouseholderSequence::setShift(Index shift)
```

Границы Ctags · строки 461–465

```
463 Записывает в m_shift значение shift
464 Возвращает *this
```

<a id="sym-1796838"></a>

## Eigen::HouseholderSequence::length

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 468 · function

```
EIGEN_DEVICE_FUNC Index Eigen::HouseholderSequence::length() const
```

AST · строки 468–468

```
468 Возвращает m_length
```

<a id="sym-1796839"></a>

## Eigen::HouseholderSequence::shift

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 471 · function

```
EIGEN_DEVICE_FUNC Index Eigen::HouseholderSequence::shift() const
```

AST · строки 471–471

```
471 Возвращает m_shift
```

<a id="sym-1796840"></a>

## Eigen::HouseholderSequence::setReverseFlag

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 488 · function

```
HouseholderSequence & Eigen::HouseholderSequence::setReverseFlag(bool reverse)
```

Границы Ctags · строки 488–492

```
490 Записывает в m_reverse значение reverse
491 Возвращает *this
```

<a id="sym-1796841"></a>

## Eigen::HouseholderSequence::reverseFlag

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 494 · function

```
bool Eigen::HouseholderSequence::reverseFlag() const
```

AST · строки 494–494

```
494 Возвращает m_reverse
```

<a id="sym-1796842"></a>

## Eigen::operator *

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 513 · function

```
internal::matrix_type_times_scalar_type<typename VectorsType::Scalar,OtherDerived>::Type Eigen::operator *(const MatrixBase<OtherDerived> & other,const HouseholderSequence<VectorsType,CoeffsType,Side> & h)
```

AST · строки 513–519

```
515 Объявляет — typename internal::matrix_type_times_scalar_type<typename VectorsType::Scalar,OtherDerived>::Type res(other.template cast<typename internal::matrix_type_times_scalar_type<typename VectorsType::Scalar,OtherDerived>::ResultScalar>());
517 Вызывает h.applyThisOnTheRight(res)
518 Возвращает res
```

<a id="sym-1796843"></a>

## Eigen::householderSequence

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 526 · function

```
HouseholderSequence<VectorsType,CoeffsType> Eigen::householderSequence(const VectorsType & v,const CoeffsType & h)
```

AST · строки 526–529

```
528 Возвращает HouseholderSequence<VectorsType,CoeffsType,OnTheLeft>(v, h)
```

<a id="sym-1796844"></a>

## Eigen::rightHouseholderSequence

Source/ThirdParty/Eigen/Eigen/src/Householder/HouseholderSequence.h, строка 538 · function

```
HouseholderSequence<VectorsType,CoeffsType,OnTheRight> Eigen::rightHouseholderSequence(const VectorsType & v,const CoeffsType & h)
```

AST · строки 538–541

```
540 Возвращает HouseholderSequence<VectorsType,CoeffsType,OnTheRight>(v, h)
```

<a id="sym-1796845"></a>

## Eigen::DiagonalPreconditioner::DiagonalPreconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 47 · function

```
Eigen::DiagonalPreconditioner::DiagonalPreconditioner()
```

AST · строки 47–47

```
47 Инициализирует — : m_isInitialized(false)
47 Пустое тело функции.
```

<a id="sym-1796846"></a>

## Eigen::DiagonalPreconditioner::DiagonalPreconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 50 · function

```
Eigen::DiagonalPreconditioner::DiagonalPreconditioner(const MatType & mat)
```

AST · строки 50–53

```
50 Инициализирует — : m_invdiag(mat.cols())
52 Вызывает compute(mat)
```

<a id="sym-1796847"></a>

## Eigen::DiagonalPreconditioner::rows

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 55 · function

```
EIGEN_CONSTEXPR Index Eigen::DiagonalPreconditioner::rows() const
```

Возвращает результат m_invdiag.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–55

```
55 Возвращает m_invdiag.size()
```

<a id="sym-1796848"></a>

## Eigen::DiagonalPreconditioner::cols

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 56 · function

```
EIGEN_CONSTEXPR Index Eigen::DiagonalPreconditioner::cols() const
```

Возвращает результат m_invdiag.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–56

```
56 Возвращает m_invdiag.size()
```

<a id="sym-1796849"></a>

## Eigen::DiagonalPreconditioner::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 59 · function

```
DiagonalPreconditioner & Eigen::DiagonalPreconditioner::analyzePattern(const MatType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 59–62

```
61 Возвращает *this
```

<a id="sym-1796850"></a>

## Eigen::DiagonalPreconditioner::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 65 · function

```
DiagonalPreconditioner & Eigen::DiagonalPreconditioner::factorize(const MatType & mat)
```

Границы Ctags · строки 65–79

```
67 Вызывает m_invdiag.resize(mat.cols())
68 Цикл — for(int j=0; j<mat.outerSize(); ++j)
70   Объявляет — typename MatType::InnerIterator it(mat,j);
71   Цикл с условием — while(it && it.index()!=j)
71     Операция — ++it
72   Если (it && it.index()==j && it.value()!=Scalar(0))
73     Записывает в m_invdiag(j) значение Scalar(1)/it.value()
74   Иначе
75     Записывает в m_invdiag(j) значение Scalar(1)
77 Записывает в m_isInitialized значение true
78 Возвращает *this
```

<a id="sym-1796851"></a>

## Eigen::DiagonalPreconditioner::compute

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 82 · function

```
DiagonalPreconditioner & Eigen::DiagonalPreconditioner::compute(const MatType & mat)
```

Возвращает результат factorize с аргументами mat. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–85

```
84 Возвращает factorize(mat)
```

<a id="sym-1796852"></a>

## Eigen::DiagonalPreconditioner::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 89 · function

```
void Eigen::DiagonalPreconditioner::_solve_impl(const Rhs & b,Dest & x) const
```

AST · строки 89–92

```
91 Записывает в x значение m_invdiag.array() * b.array()
```

<a id="sym-1796853"></a>

## Eigen::DiagonalPreconditioner::solve

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 95 · function

```
const Solve<DiagonalPreconditioner,Rhs> Eigen::DiagonalPreconditioner::solve(const MatrixBase<Rhs> & b) const
```

AST · строки 95–101

```
97 Вызывает eigen_assert(m_isInitialized && "DiagonalPreconditioner is not initialized.")
98 Вызывает eigen_assert(m_invdiag.size()==b.rows() && "DiagonalPreconditioner::solve(): invalid number of rows of the right hand side matrix b")
100 Возвращает Solve<DiagonalPreconditioner, Rhs>(*this, b.derived())
```

<a id="sym-1796854"></a>

## Eigen::DiagonalPreconditioner::info

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 103 · function

```
ComputationInfo Eigen::DiagonalPreconditioner::info()
```

AST · строки 103–103

```
103 Возвращает Success
```

<a id="sym-1796855"></a>

## Eigen::LeastSquareDiagonalPreconditioner::LeastSquareDiagonalPreconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 136 · function

```
Eigen::LeastSquareDiagonalPreconditioner::LeastSquareDiagonalPreconditioner()
```

AST · строки 136–136

```
136 Инициализирует — : Base()
136 Пустое тело функции.
```

<a id="sym-1796856"></a>

## Eigen::LeastSquareDiagonalPreconditioner::LeastSquareDiagonalPreconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 139 · function

```
Eigen::LeastSquareDiagonalPreconditioner::LeastSquareDiagonalPreconditioner(const MatType & mat)
```

AST · строки 139–142

```
139 Инициализирует — : Base()
141 Вызывает compute(mat)
```

<a id="sym-1796857"></a>

## Eigen::LeastSquareDiagonalPreconditioner::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 145 · function

```
LeastSquareDiagonalPreconditioner & Eigen::LeastSquareDiagonalPreconditioner::analyzePattern(const MatType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 145–148

```
147 Возвращает *this
```

<a id="sym-1796858"></a>

## Eigen::LeastSquareDiagonalPreconditioner::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 151 · function

```
LeastSquareDiagonalPreconditioner & Eigen::LeastSquareDiagonalPreconditioner::factorize(const MatType & mat)
```

Границы Ctags · строки 151–180

```
154 Вызывает m_invdiag.resize(mat.cols())
155 Если (MatType::IsRowMajor)
157   Вызывает m_invdiag.setZero()
158   Цикл — for(Index j=0; j<mat.outerSize(); ++j)
160     Цикл — for(typename MatType::InnerIterator it(mat,j); it; ++it)
161       Обновляет m_invdiag(it.index()) операцией += с numext::abs2(it.value())
163   Цикл — for(Index j=0; j<mat.cols(); ++j)
164     Если (numext::real(m_invdiag(j))>RealScalar(0))
165       Записывает в m_invdiag(j) значение RealScalar(1)/numext::real(m_invdiag(j))
167 Иначе
169   Цикл — for(Index j=0; j<mat.outerSize(); ++j)
171     Объявляет — RealScalar sum = mat.col(j).squaredNorm();
172     Если (sum>RealScalar(0))
173       Записывает в m_invdiag(j) значение RealScalar(1)/sum
174     Иначе
175       Записывает в m_invdiag(j) значение RealScalar(1)
178 Записывает в Base::m_isInitialized значение true
179 Возвращает *this
```

<a id="sym-1796859"></a>

## Eigen::LeastSquareDiagonalPreconditioner::compute

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 183 · function

```
LeastSquareDiagonalPreconditioner & Eigen::LeastSquareDiagonalPreconditioner::compute(const MatType & mat)
```

Возвращает результат factorize с аргументами mat. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 183–186

```
185 Возвращает factorize(mat)
```

<a id="sym-1796860"></a>

## Eigen::LeastSquareDiagonalPreconditioner::info

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 188 · function

```
ComputationInfo Eigen::LeastSquareDiagonalPreconditioner::info()
```

AST · строки 188–188

```
188 Возвращает Success
```

<a id="sym-1796861"></a>

## Eigen::IdentityPreconditioner::IdentityPreconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 204 · function

```
Eigen::IdentityPreconditioner::IdentityPreconditioner()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1796862"></a>

## Eigen::IdentityPreconditioner::IdentityPreconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 207 · function

```
Eigen::IdentityPreconditioner::IdentityPreconditioner(const MatrixType &)
```

AST · строки 207–207

```
207 Пустое тело функции.
```

<a id="sym-1796863"></a>

## Eigen::IdentityPreconditioner::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 210 · function

```
IdentityPreconditioner & Eigen::IdentityPreconditioner::analyzePattern(const MatrixType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 210–210

```
210 Возвращает *this
```

<a id="sym-1796864"></a>

## Eigen::IdentityPreconditioner::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 213 · function

```
IdentityPreconditioner & Eigen::IdentityPreconditioner::factorize(const MatrixType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 213–213

```
213 Возвращает *this
```

<a id="sym-1796865"></a>

## Eigen::IdentityPreconditioner::compute

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 216 · function

```
IdentityPreconditioner & Eigen::IdentityPreconditioner::compute(const MatrixType &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 216–216

```
216 Возвращает *this
```

<a id="sym-1796866"></a>

## Eigen::IdentityPreconditioner::solve

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 219 · function

```
const Rhs & Eigen::IdentityPreconditioner::solve(const Rhs & b) const
```

Границы Ctags · строки 219–219

```
219 Возвращает b
```

<a id="sym-1796867"></a>

## Eigen::IdentityPreconditioner::info

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BasicPreconditioners.h, строка 221 · function

```
ComputationInfo Eigen::IdentityPreconditioner::info()
```

AST · строки 221–221

```
221 Возвращает Success
```

<a id="sym-1796868"></a>

## Eigen::internal::bicgstab

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BiCGSTAB.h, строка 29 · function

```
bool Eigen::internal::bicgstab(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond,Index & iters,typename Dest::RealScalar & tol_error)
```

AST · строки 29–107

```
33 Объявляет — using std::sqrt;
34 Объявляет — using std::abs;
35 Операция — typedef typename Dest::RealScalar RealScalar;
36 Операция — typedef typename Dest::Scalar Scalar;
37 Операция — typedef Matrix<Scalar,Dynamic,1> VectorType;
38 Объявляет — RealScalar tol = tol_error;
39 Объявляет — Index maxIters = iters;
41 Объявляет — Index n = mat.cols();
42 Объявляет — VectorType r = rhs - mat * x;
43 Объявляет — VectorType r0 = r;
45 Объявляет — RealScalar r0_sqnorm = r0.squaredNorm();
46 Объявляет — RealScalar rhs_sqnorm = rhs.squaredNorm();
47 Если (rhs_sqnorm == 0)
49   Вызывает x.setZero()
50   Возвращает true
52 Объявляет — Scalar rho = 1;
53 Объявляет — Scalar alpha = 1;
54 Объявляет — Scalar w = 1;
56 Объявляет — VectorType v = VectorType::Zero(n), p = VectorType::Zero(n);
57 Объявляет — VectorType y(n), z(n);
58 Объявляет — VectorType kt(n), ks(n);
60 Объявляет — VectorType s(n), t(n);
62 Объявляет — RealScalar tol2 = tol*tol*rhs_sqnorm;
63 Объявляет — RealScalar eps2 = NumTraits<Scalar>::epsilon()*NumTraits<Scalar>::epsilon();
64 Объявляет — Index i = 0;
65 Объявляет — Index restarts = 0;
67 Цикл с условием — while ( r.squaredNorm() > tol2 && i<maxIters )
69   Объявляет — Scalar rho_old = rho;
71   Записывает в rho значение r0.dot(r)
72   Если (abs(rho) < eps2*r0_sqnorm)
76     Записывает в r значение rhs - mat * x
77     Записывает в r0 значение r
78     Записывает в rho значение r0_sqnorm = r.squaredNorm()
79     Если (restarts++ == 0)
80       Записывает в i значение 0
82   Объявляет — Scalar beta = (rho/rho_old) * (alpha / w);
83   Записывает в p значение r + beta * (p - w * v)
85   Записывает в y значение precond.solve(p)
87   Записывает в v.noalias() значение mat * y
89   Записывает в alpha значение rho / r0.dot(v)
90   Записывает в s значение r - alpha * v
92   Записывает в z значение precond.solve(s)
93   Записывает в t.noalias() значение mat * z
95   Объявляет — RealScalar tmp = t.squaredNorm();
96   Если (tmp>RealScalar(0))
97     Записывает в w значение t.dot(s) / tmp
98   Иначе
99     Записывает в w значение Scalar(0)
100   Обновляет x операцией += с alpha * y + w * z
101   Записывает в r значение s - w * t
102   Операция — ++i
104 Записывает в tol_error значение sqrt(r.squaredNorm()/rhs_sqnorm)
105 Записывает в iters значение i
106 Возвращает true
```

<a id="sym-1796869"></a>

## Eigen::BiCGSTAB::BiCGSTAB

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BiCGSTAB.h, строка 175 · function

```
Eigen::BiCGSTAB::BiCGSTAB()
```

AST · строки 175–175

```
175 Инициализирует — : Base()
175 Пустое тело функции.
```

<a id="sym-1796870"></a>

## Eigen::BiCGSTAB::BiCGSTAB

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BiCGSTAB.h, строка 188 · function

```
Eigen::BiCGSTAB::BiCGSTAB(const EigenBase<MatrixDerived> & A)
```

AST · строки 188–188

```
188 Инициализирует — : Base(A.derived())
188 Пустое тело функции.
```

<a id="sym-1796871"></a>

## Eigen::BiCGSTAB::~BiCGSTAB

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BiCGSTAB.h, строка 190 · function

```
Eigen::BiCGSTAB::~BiCGSTAB()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1796872"></a>

## Eigen::BiCGSTAB::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/BiCGSTAB.h, строка 194 · function

```
void Eigen::BiCGSTAB::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 194–204

```
196 Записывает в m_iterations значение Base::maxIterations()
197 Записывает в m_error значение Base::m_tolerance
199 Объявляет — bool ret = internal::bicgstab(matrix(), b, x, Base::m_preconditioner, m_iterations, m_error);
201 Записывает в m_info значение (!ret) ? NumericalIssue : m_error <= Base::m_tolerance ? Success : NoConvergence
```

<a id="sym-1796873"></a>

## Eigen::internal::conjugate_gradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/ConjugateGradient.h, строка 28 · function

```
EIGEN_DONT_INLINE void Eigen::internal::conjugate_gradient(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond,Index & iters,typename Dest::RealScalar & tol_error)
```

AST · строки 28–91

```
32 Объявляет — using std::sqrt;
33 Объявляет — using std::abs;
34 Операция — typedef typename Dest::RealScalar RealScalar;
35 Операция — typedef typename Dest::Scalar Scalar;
36 Операция — typedef Matrix<Scalar,Dynamic,1> VectorType;
38 Объявляет — RealScalar tol = tol_error;
39 Объявляет — Index maxIters = iters;
41 Объявляет — Index n = mat.cols();
43 Объявляет — VectorType residual = rhs - mat * x;
45 Объявляет — RealScalar rhsNorm2 = rhs.squaredNorm();
46 Если (rhsNorm2 == 0)
48   Вызывает x.setZero()
49   Записывает в iters значение 0
50   Записывает в tol_error значение 0
51   Завершает вызов без значения
53 Объявляет — const RealScalar considerAsZero = (std::numeric_limits<RealScalar>::min)();
54 Объявляет — RealScalar threshold = numext::maxi(RealScalar(tol*tol*rhsNorm2),considerAsZero);
55 Объявляет — RealScalar residualNorm2 = residual.squaredNorm();
56 Если (residualNorm2 < threshold)
58   Записывает в iters значение 0
59   Записывает в tol_error значение sqrt(residualNorm2 / rhsNorm2)
60   Завершает вызов без значения
63 Объявляет — VectorType p(n);
64 Записывает в p значение precond.solve(residual)
66 Объявляет — VectorType z(n), tmp(n);
67 Объявляет — RealScalar absNew = numext::real(residual.dot(p));
68 Объявляет — Index i = 0;
69 Цикл с условием — while(i < maxIters)
71   Записывает в tmp.noalias() значение mat * p
73   Объявляет — Scalar alpha = absNew / p.dot(tmp);
74   Обновляет x операцией += с alpha * p
75   Обновляет residual операцией -= с alpha * tmp
77   Записывает в residualNorm2 значение residual.squaredNorm()
78   Если (residualNorm2 < threshold)
79     Выходит из ближайшего цикла или switch — break;
81   Записывает в z значение precond.solve(residual)
83   Объявляет — RealScalar absOld = absNew;
84   Записывает в absNew значение numext::real(residual.dot(z))
85   Объявляет — RealScalar beta = absNew / absOld;
86   Записывает в p значение z + beta * p
87   Операция — i++
89 Записывает в tol_error значение sqrt(residualNorm2 / rhsNorm2)
90 Записывает в iters значение i
```

<a id="sym-1796874"></a>

## Eigen::ConjugateGradient::ConjugateGradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/ConjugateGradient.h, строка 179 · function

```
Eigen::ConjugateGradient::ConjugateGradient()
```

AST · строки 179–179

```
179 Инициализирует — : Base()
179 Пустое тело функции.
```

<a id="sym-1796875"></a>

## Eigen::ConjugateGradient::ConjugateGradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/ConjugateGradient.h, строка 192 · function

```
Eigen::ConjugateGradient::ConjugateGradient(const EigenBase<MatrixDerived> & A)
```

AST · строки 192–192

```
192 Инициализирует — : Base(A.derived())
192 Пустое тело функции.
```

<a id="sym-1796876"></a>

## Eigen::ConjugateGradient::~ConjugateGradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/ConjugateGradient.h, строка 194 · function

```
Eigen::ConjugateGradient::~ConjugateGradient()
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-1796877"></a>

## Eigen::ConjugateGradient::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/ConjugateGradient.h, строка 198 · function

```
void Eigen::ConjugateGradient::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 198–221

```
200 Операция — typedef typename Base::MatrixWrapper MatrixWrapper;
201 Операция — typedef typename Base::ActualMatrixType ActualMatrixType;
202 Операция — enum { TransposeInput = (!MatrixWrapper::MatrixFree) && (UpLo==(Lower|Upper)) && (!MatrixType::IsRowMajor) && (!NumTraits<Scalar>::IsComplex) }
208 Операция — typedef typename internal::conditional<TransposeInput,Transpose<const ActualMatrixType>, ActualMatrixType const&>::type RowMajorWrapper;
209 Вызывает EIGEN_STATIC_ASSERT(EIGEN_IMPLIES(MatrixWrapper::MatrixFree,UpLo==(Lower|Upper)),MATRIX_FREE_CONJUGATE_GRADIENT_IS_COMPATIBLE_WITH_UPPER_UNION_LOWER_MODE_ONLY)
210 Операция — typedef typename internal::conditional<UpLo==(Lower|Upper), RowMajorWrapper, typename MatrixWrapper::template ConstSelfAdjointViewReturnType<UpLo>::Type >::type SelfAdjointWrapper;
215 Записывает в m_iterations значение Base::maxIterations()
216 Записывает в m_error значение Base::m_tolerance
218 Объявляет — RowMajorWrapper row_mat(matrix());
219 Вызывает internal::conjugate_gradient(SelfAdjointWrapper(row_mat), b, x, Base::m_preconditioner, m_iterations, m_error)
220 Записывает в m_info значение m_error <= Base::m_tolerance ? Success : NoConvergence
```

<a id="sym-1796878"></a>

## Eigen::IncompleteCholesky::IncompleteCholesky

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 73 · function

```
Eigen::IncompleteCholesky::IncompleteCholesky()
```

AST · строки 73–73

```
73 Инициализирует — : m_initialShift(1e-3),m_analysisIsOk(false),m_factorizationIsOk(false)
73 Пустое тело функции.
```

<a id="sym-1796879"></a>

## Eigen::IncompleteCholesky::IncompleteCholesky

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 78 · function

```
Eigen::IncompleteCholesky::IncompleteCholesky(const MatrixType & matrix)
```

AST · строки 78–81

```
78 Инициализирует — : m_initialShift(1e-3),m_analysisIsOk(false),m_factorizationIsOk(false)
80 Вызывает compute(matrix)
```

<a id="sym-1796880"></a>

## Eigen::IncompleteCholesky::rows

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 84 · function

```
EIGEN_CONSTEXPR Index Eigen::IncompleteCholesky::rows() const
```

Возвращает результат m_L.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 84–84

```
84 Возвращает m_L.rows()
```

<a id="sym-1796881"></a>

## Eigen::IncompleteCholesky::cols

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 87 · function

```
EIGEN_CONSTEXPR Index Eigen::IncompleteCholesky::cols() const
```

Возвращает результат m_L.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 87–87

```
87 Возвращает m_L.cols()
```

<a id="sym-1796882"></a>

## Eigen::IncompleteCholesky::info

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 98 · function

```
ComputationInfo Eigen::IncompleteCholesky::info() const
```

AST · строки 98–102

```
100 Вызывает eigen_assert(m_isInitialized && "IncompleteCholesky is not initialized.")
101 Возвращает m_info
```

<a id="sym-1796883"></a>

## Eigen::IncompleteCholesky::setInitialShift

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 106 · function

```
void Eigen::IncompleteCholesky::setInitialShift(RealScalar shift)
```

Выполняет присваивание m_initialShift из shift. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в m_initialShift значение shift
```

<a id="sym-1796884"></a>

## Eigen::IncompleteCholesky::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 111 · function

```
void Eigen::IncompleteCholesky::analyzePattern(const MatrixType & mat)
```

AST · строки 111–122

```
113 Объявляет — OrderingType ord;
114 Объявляет — PermutationType pinv;
115 Вызывает ord(mat.template selfadjointView<UpLo>(), pinv)
116 Если (pinv.size()>0)
116   Записывает в m_perm значение pinv.inverse()
117 Иначе
117   Вызывает m_perm.resize(0)
118 Вызывает m_L.resize(mat.rows(), mat.cols())
119 Записывает в m_analysisIsOk значение true
120 Записывает в m_isInitialized значение true
121 Записывает в m_info значение Success
```

<a id="sym-1796885"></a>

## Eigen::IncompleteCholesky::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 132 · prototype

```
void Eigen::IncompleteCholesky::factorize(const MatrixType & mat)
```

Комментарий исходника

```
\brief Performs the numerical factorization of the input matrix \a mat

The method analyzePattern() or compute() must have been called beforehand
with a matrix having the same pattern.

\sa compute(), analyzePattern()
```

<a id="sym-1796886"></a>

## Eigen::IncompleteCholesky::compute

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 141 · function

```
void Eigen::IncompleteCholesky::compute(const MatrixType & mat)
```

AST · строки 141–145

```
143 Вызывает analyzePattern(mat)
144 Вызывает factorize(mat)
```

<a id="sym-1796887"></a>

## Eigen::IncompleteCholesky::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 149 · function

```
void Eigen::IncompleteCholesky::_solve_impl(const Rhs & b,Dest & x) const
```

AST · строки 149–160

```
151 Вызывает eigen_assert(m_factorizationIsOk && "factorize() should be called first")
152 Если (m_perm.rows() == b.rows())
152   Записывает в x значение m_perm * b
153 Иначе
153   Записывает в x значение b
154 Записывает в x значение m_scale.asDiagonal() * x
155 Записывает в x значение m_L.template triangularView<Lower>().solve(x)
156 Записывает в x значение m_L.adjoint().template triangularView<Upper>().solve(x)
157 Записывает в x значение m_scale.asDiagonal() * x
158 Если (m_perm.rows() == b.rows())
159   Записывает в x значение m_perm.inverse() * x
```

<a id="sym-1796888"></a>

## Eigen::IncompleteCholesky::matrixL

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 163 · function

```
const FactorType & Eigen::IncompleteCholesky::matrixL() const
```

Границы Ctags · строки 163–163

```
163 Вызывает eigen_assert("m_factorizationIsOk")
163 Возвращает m_L
```

<a id="sym-1796889"></a>

## Eigen::IncompleteCholesky::scalingS

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 166 · function

```
const VectorRx & Eigen::IncompleteCholesky::scalingS() const
```

Границы Ctags · строки 166–166

```
166 Вызывает eigen_assert("m_factorizationIsOk")
166 Возвращает m_scale
```

<a id="sym-1796890"></a>

## Eigen::IncompleteCholesky::permutationP

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 169 · function

```
const PermutationType & Eigen::IncompleteCholesky::permutationP() const
```

Границы Ctags · строки 169–169

```
169 Вызывает eigen_assert("m_analysisIsOk")
169 Возвращает m_perm
```

<a id="sym-1796891"></a>

## Eigen::IncompleteCholesky::updateList

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 181 · prototype

```
void Eigen::IncompleteCholesky::updateList(Ref<const VectorIx> colPtr,Ref<VectorIx> rowIdx,Ref<VectorSx> vals,const Index & col,const Index & jk,VectorIx & firstElt,VectorList & listCol)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796893)

<a id="sym-1796892"></a>

## Eigen::IncompleteCholesky::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 190 · function

```
void Eigen::IncompleteCholesky::factorize(const _MatrixType & mat)
```

AST · строки 190–370

```
192 Объявляет — using std::sqrt;
193 Вызывает eigen_assert(m_analysisIsOk && "analyzePattern() should be called first")
198 Если (m_perm.rows() == mat.rows() )
201   Объявляет — FactorType tmp(mat.rows(), mat.cols());
202   Записывает в tmp значение mat.template selfadjointView<_UpLo>().twistedBy(m_perm)
203   Записывает в m_L.template selfadjointView<Lower>() значение tmp.template selfadjointView<Lower>()
205 Иначе
207   Записывает в m_L.template selfadjointView<Lower>() значение mat.template selfadjointView<_UpLo>()
210 Объявляет — Index n = m_L.cols();
211 Объявляет — Index nnz = m_L.nonZeros();
212 Объявляет — Map<VectorSx> vals(m_L.valuePtr(), nnz);
213 Объявляет — Map<VectorIx> rowIdx(m_L.innerIndexPtr(), nnz);
214 Объявляет — Map<VectorIx> colPtr( m_L.outerIndexPtr(), n+1);
215 Объявляет — VectorIx firstElt(n-1);
216 Объявляет — VectorList listCol(n);
217 Объявляет — VectorSx col_vals(n);
218 Объявляет — VectorIx col_irow(n);
219 Объявляет — VectorIx col_pattern(n);
220 Вызывает col_pattern.fill(-1)
221 Объявляет — StorageIndex col_nnz;
225 Вызывает m_scale.resize(n)
226 Вызывает m_scale.setZero()
227 Цикл — for (Index j = 0; j < n; j++)
228   Цикл — for (Index k = colPtr[j]; k < colPtr[j+1]; k++)
230     Обновляет m_scale(j) операцией += с numext::abs2(vals(k))
231     Если (rowIdx[k]!=j)
232       Обновляет m_scale(rowIdx[k]) операцией += с numext::abs2(vals(k))
235 Записывает в m_scale значение m_scale.cwiseSqrt().cwiseSqrt()
237 Цикл — for (Index j = 0; j < n; ++j)
238   Если (m_scale(j)>(std::numeric_limits<RealScalar>::min)())
239     Записывает в m_scale(j) значение RealScalar(1)/m_scale(j)
240   Иначе
241     Записывает в m_scale(j) значение 1
246 Объявляет — RealScalar mindiag = NumTraits<RealScalar>::highest();
247 Цикл — for (Index j = 0; j < n; j++)
249   Цикл — for (Index k = colPtr[j]; k < colPtr[j+1]; k++)
250     Обновляет vals[k] операцией *= с (m_scale(j)*m_scale(rowIdx[k]))
251   Вызывает eigen_internal_assert(rowIdx[colPtr[j]]==j && "IncompleteCholesky: only the lower triangular part must be stored")
252   Записывает в mindiag значение numext::mini(numext::real(vals[colPtr[j]]), mindiag)
255 Объявляет — FactorType L_save = m_L;
257 Объявляет — RealScalar shift = 0;
258 Если (mindiag <= RealScalar(0.))
259   Записывает в shift значение m_initialShift - mindiag
261 Записывает в m_info значение NumericalIssue
264 Объявляет — int iter = 0;
265 Тело цикла — do
268   Цикл — for (Index j = 0; j < n; j++)
269     Обновляет vals[colPtr[j]] операцией += с shift
272   Объявляет — Index j=0;
273   Цикл — for (; j < n; ++j)
277     Объявляет — Scalar diag = vals[colPtr[j]];
278     Записывает в col_nnz значение 0
279     Цикл — for (Index i = colPtr[j] + 1; i < colPtr[j+1]; i++)
281       Объявляет — StorageIndex l = rowIdx[i];
282       Записывает в col_vals(col_nnz) значение vals[i]
283       Записывает в col_irow(col_nnz) значение l
284       Записывает в col_pattern(l) значение col_nnz
285       Операция — col_nnz++
288     Объявляет — typename std::list<StorageIndex>::iterator k;
290     Цикл — for(k = listCol[j].begin(); k != listCol[j].end(); k++)
292       Объявляет — Index jk = firstElt(*k);
293       Вызывает eigen_internal_assert(rowIdx[jk]==j)
294       Объявляет — Scalar v_j_jk = numext::conj(vals[jk]);
296       Обновляет jk операцией += с 1
297       Цикл — for (Index i = jk; i < colPtr[*k+1]; i++)
299         Объявляет — StorageIndex l = rowIdx[i];
300         Если (col_pattern[l]<0)
302           Записывает в col_vals(col_nnz) значение vals[i] * v_j_jk
303           Записывает в col_irow[col_nnz] значение l
304           Записывает в col_pattern(l) значение col_nnz
305           Операция — col_nnz++
307         Иначе
308           Обновляет col_vals(col_pattern[l]) операцией -= с vals[i] * v_j_jk
310       Вызывает updateList(colPtr,rowIdx,vals, *k, jk, firstElt, listCol)
315     Если (numext::real(diag) <= 0)
317       Если (++iter>=10)
318         Завершает вызов без значения
321       Записывает в shift значение numext::maxi(m_initialShift,RealScalar(2)*shift)
323       Записывает в vals значение Map<const VectorSx>(L_save.valuePtr(), nnz)
324       Записывает в rowIdx значение Map<const VectorIx>(L_save.innerIndexPtr(), nnz)
325       Записывает в colPtr значение Map<const VectorIx>(L_save.outerIndexPtr(), n+1)
326       Вызывает col_pattern.fill(-1)
327       Цикл — for(Index i=0; i<n; ++i)
328         Вызывает listCol[i].clear()
330       Выходит из ближайшего цикла или switch — break;
333     Объявляет — RealScalar rdiag = sqrt(numext::real(diag));
334     Записывает в vals[colPtr[j]] значение rdiag
335     Цикл — for (Index k = 0; k<col_nnz; ++k)
337       Объявляет — Index i = col_irow[k];
339       Обновляет col_vals(k) операцией /= с rdiag
341       Обновляет vals[colPtr[i]] операцией -= с numext::abs2(col_vals(k))
345     Объявляет — Index p = colPtr[j+1] - colPtr[j] - 1 ;
346     Объявляет — Ref<VectorSx> cvals = col_vals.head(col_nnz);
347     Объявляет — Ref<VectorIx> cirow = col_irow.head(col_nnz);
348     Вызывает internal::QuickSplit(cvals,cirow, p)
350     Объявляет — Index cpt = 0;
351     Цикл — for (Index i = colPtr[j]+1; i < colPtr[j+1]; i++)
353       Записывает в vals[i] значение col_vals(cpt)
354       Записывает в rowIdx[i] значение col_irow(cpt)
356       Записывает в col_pattern(col_irow(cpt)) значение -1
357       Операция — cpt++
360     Объявляет — Index jk = colPtr(j)+1;
361     Вызывает updateList(colPtr,rowIdx,vals,j,jk,firstElt,listCol)
364   Если (j==n)
366     Записывает в m_factorizationIsOk значение true
367     Записывает в m_info значение Success
265 Условие продолжения — (m_info!=Success)
```

<a id="sym-1796893"></a>

## Eigen::IncompleteCholesky::updateList

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteCholesky.h, строка 373 · function

```
void Eigen::IncompleteCholesky::updateList(Ref<const VectorIx> colPtr,Ref<VectorIx> rowIdx,Ref<VectorSx> vals,const Index & col,const Index & jk,VectorIx & firstElt,VectorList & listCol)
```

AST · строки 373–390

```
375 Если (jk < colPtr(col+1) )
377   Объявляет — Index p = colPtr(col+1) - jk;
378   Объявляет — Index minpos;
379   Вызывает rowIdx.segment(jk,p).minCoeff(&minpos)
380   Обновляет minpos операцией += с jk
381   Если (rowIdx(minpos) != rowIdx(jk))
384     Вызывает std::swap(rowIdx(jk),rowIdx(minpos))
385     Вызывает std::swap(vals(jk),vals(minpos))
387   Записывает в firstElt(col) значение internal::convert_index<StorageIndex,Index>(jk)
388   Вызывает listCol[rowIdx(jk)].push_back(internal::convert_index<StorageIndex,Index>(col))
```

<a id="sym-1796894"></a>

## Eigen::internal::QuickSplit

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 29 · function

```
Index Eigen::internal::QuickSplit(VectorV & row,VectorI & ind,Index ncut)
```

AST · строки 29–62

```
31 Операция — typedef typename VectorV::RealScalar RealScalar;
32 Объявляет — using std::swap;
33 Объявляет — using std::abs;
34 Объявляет — Index mid;
35 Объявляет — Index n = row.size();
36 Объявляет — Index first, last ;
38 Операция — ncut--
39 Записывает в first значение 0
40 Записывает в last значение n-1
41 Если (ncut < first || ncut > last )
41   Возвращает 0
43 Тело цикла — do
44   Записывает в mid значение first
45   Объявляет — RealScalar abskey = abs(row(mid));
46   Цикл — for (Index j = first + 1; j <= last; j++)
47     Если ( abs(row(j)) > abskey)
48       Операция — ++mid
49       Вызывает swap(row(mid), row(j))
50       Вызывает swap(ind(mid), ind(j))
54   Вызывает swap(row(mid), row(first))
55   Вызывает swap(ind(mid), ind(first))
57   Если (mid > ncut)
57     Записывает в last значение mid - 1
58   Иначе
58     Если (mid < ncut )
58       Записывает в first значение mid + 1
43 Условие продолжения — (mid != ncut )
61 Возвращает 0
```

<a id="sym-1796895"></a>

## Eigen::IncompleteLUT::IncompleteLUT

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 119 · function

```
Eigen::IncompleteLUT::IncompleteLUT()
```

AST · строки 119–122

```
120 Инициализирует — : m_droptol(NumTraits<Scalar>::dummy_precision()), m_fillfactor(10), m_analysisIsOk(false), m_factorizationIsOk(false)
122 Пустое тело функции.
```

<a id="sym-1796896"></a>

## Eigen::IncompleteLUT::IncompleteLUT

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 125 · function

```
Eigen::IncompleteLUT::IncompleteLUT(const MatrixType & mat,const RealScalar & droptol=NumTraits<Scalar>::dummy_precision (),int fillfactor=10)
```

AST · строки 125–131

```
126 Инициализирует — : m_droptol(droptol),m_fillfactor(fillfactor), m_analysisIsOk(false),m_factorizationIsOk(false)
129 Вызывает eigen_assert(fillfactor != 0)
130 Вызывает compute(mat)
```

<a id="sym-1796897"></a>

## Eigen::IncompleteLUT::rows

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 133 · function

```
EIGEN_CONSTEXPR Index Eigen::IncompleteLUT::rows() const
```

Возвращает результат m_lu.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 133–133

```
133 Возвращает m_lu.rows()
```

<a id="sym-1796898"></a>

## Eigen::IncompleteLUT::cols

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 135 · function

```
EIGEN_CONSTEXPR Index Eigen::IncompleteLUT::cols() const
```

Возвращает результат m_lu.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 135–135

```
135 Возвращает m_lu.cols()
```

<a id="sym-1796899"></a>

## Eigen::IncompleteLUT::info

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 142 · function

```
ComputationInfo Eigen::IncompleteLUT::info() const
```

AST · строки 142–146

```
144 Вызывает eigen_assert(m_isInitialized && "IncompleteLUT is not initialized.")
145 Возвращает m_info
```

<a id="sym-1796900"></a>

## Eigen::IncompleteLUT::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 149 · prototype

```
void Eigen::IncompleteLUT::analyzePattern(const MatrixType & amat)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 162](symbols-1797.md#sym-1796902)

<a id="sym-1796901"></a>

## Eigen::IncompleteLUT::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 152 · prototype

```
void Eigen::IncompleteLUT::factorize(const MatrixType & amat)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 163](symbols-1797.md#sym-1796902)

<a id="sym-1796902"></a>

## Eigen::IncompleteLUT::compute

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 160 · function

```
IncompleteLUT & Eigen::IncompleteLUT::compute(const MatrixType & amat)
```

Границы Ctags · строки 160–165

```
162 Вызывает analyzePattern(amat)
163 Вызывает factorize(amat)
164 Возвращает *this
```

<a id="sym-1796903"></a>

## Eigen::IncompleteLUT::setDroptol

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 167 · prototype

```
void Eigen::IncompleteLUT::setDroptol(const RealScalar & droptol)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796907)

<a id="sym-1796904"></a>

## Eigen::IncompleteLUT::setFillfactor

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 168 · prototype

```
void Eigen::IncompleteLUT::setFillfactor(int fillfactor)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796908)

<a id="sym-1796905"></a>

## Eigen::IncompleteLUT::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 171 · function

```
void Eigen::IncompleteLUT::_solve_impl(const Rhs & b,Dest & x) const
```

AST · строки 171–177

```
173 Записывает в x значение m_Pinv * b
174 Записывает в x значение m_lu.template triangularView<UnitLower>().solve(x)
175 Записывает в x значение m_lu.template triangularView<Upper>().solve(x)
176 Записывает в x значение m_P * x
```

<a id="sym-1796906"></a>

## Eigen::IncompleteLUT::keep_diag::operator () 

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 183 · function

```
bool Eigen::IncompleteLUT::keep_diag::operator () (const Index & row,const Index & col,const Scalar &) const
```

Результат определяет оператор != для левого операнда row и правого операнда col.

AST · строки 183–186

```
185 Возвращает row!=col
```

<a id="sym-1796907"></a>

## Eigen::IncompleteLUT::setDroptol

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 206 · function

```
void Eigen::IncompleteLUT::setDroptol(const RealScalar & droptol)
```

Выполняет присваивание this->m_droptol из droptol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в this->m_droptol значение droptol
```

<a id="sym-1796908"></a>

## Eigen::IncompleteLUT::setFillfactor

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 216 · function

```
void Eigen::IncompleteLUT::setFillfactor(int fillfactor)
```

Выполняет присваивание this->m_fillfactor из fillfactor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в this->m_fillfactor значение fillfactor
```

<a id="sym-1796909"></a>

## Eigen::IncompleteLUT::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 223 · function

```
void Eigen::IncompleteLUT::analyzePattern(const _MatrixType & amat)
```

AST · строки 223–240

```
229 Объявляет — SparseMatrix<Scalar,ColMajor, StorageIndex> mat1 = amat;
230 Объявляет — SparseMatrix<Scalar,ColMajor, StorageIndex> mat2 = amat.transpose();
233 Объявляет — SparseMatrix<Scalar,ColMajor, StorageIndex> AtA = mat2 + mat1;
234 Объявляет — AMDOrdering<StorageIndex> ordering;
235 Вызывает ordering(AtA,m_P)
236 Записывает в m_Pinv значение m_P.inverse()
237 Записывает в m_analysisIsOk значение true
238 Записывает в m_factorizationIsOk значение false
239 Записывает в m_isInitialized значение true
```

<a id="sym-1796910"></a>

## Eigen::IncompleteLUT::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IncompleteLUT.h, строка 244 · function

```
void Eigen::IncompleteLUT::factorize(const _MatrixType & amat)
```

AST · строки 244–449

```
246 Объявляет — using std::sqrt;
247 Объявляет — using std::swap;
248 Объявляет — using std::abs;
249 Объявляет — using internal::convert_index;
251 Вызывает eigen_assert((amat.rows() == amat.cols()) && "The factorization should be done on a square matrix")
252 Объявляет — Index n = amat.cols();
253 Вызывает m_lu.resize(n,n)
255 Объявляет — Vector u(n) ;
256 Объявляет — VectorI ju(n);
257 Объявляет — VectorI jr(n);
260 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
261 Объявляет — SparseMatrix<Scalar,RowMajor, StorageIndex> mat;
262 Записывает в mat значение amat.twistedBy(m_Pinv)
265 Вызывает jr.fill(-1)
266 Вызывает ju.fill(0)
267 Вызывает u.fill(0)
270 Объявляет — Index fill_in = (amat.nonZeros()*m_fillfactor)/n + 1;
271 Если (fill_in > n)
271   Записывает в fill_in значение n
274 Объявляет — Index nnzL = fill_in/2;
275 Объявляет — Index nnzU = nnzL;
276 Вызывает m_lu.reserve(n * (nnzL + nnzU + 1))
279 Цикл — for (Index ii = 0; ii < n; ii++)
283   Объявляет — Index sizeu = 1;
284   Объявляет — Index sizel = 0;
285   Записывает в ju(ii) значение convert_index<StorageIndex>(ii)
286   Вложенное определение — u(ii) = 0;
287   Записывает в jr(ii) значение convert_index<StorageIndex>(ii)
288   Объявляет — RealScalar rownorm = 0;
290   Объявляет — typename FactorType::InnerIterator j_it(mat, ii);
291   Цикл — for (; j_it; ++j_it)
293     Объявляет — Index k = j_it.index();
294     Если (k < ii)
297       Записывает в ju(sizel) значение convert_index<StorageIndex>(k)
298       Записывает в u(sizel) значение j_it.value()
299       Записывает в jr(k) значение convert_index<StorageIndex>(sizel)
300       Операция — ++sizel
302     Иначе
302       Если (k == ii)
304         Записывает в u(ii) значение j_it.value()
306       Иначе
309         Объявляет — Index jpos = ii + sizeu;
310         Записывает в ju(jpos) значение convert_index<StorageIndex>(k)
311         Записывает в u(jpos) значение j_it.value()
312         Записывает в jr(k) значение convert_index<StorageIndex>(jpos)
313         Операция — ++sizeu
315     Обновляет rownorm операцией += с numext::abs2(j_it.value())
319   Если (rownorm==0)
321     Записывает в m_info значение NumericalIssue
322     Завершает вызов без значения
325   Записывает в rownorm значение sqrt(rownorm)
328   Объявляет — Index jj = 0;
329   Объявляет — Index len = 0;
330   Цикл с условием — while (jj < sizel)
334     Объявляет — Index k;
335     Объявляет — Index minrow = ju.segment(jj,sizel-jj).minCoeff(&k);
336     Обновляет k операцией += с jj
337     Если (minrow != ju(jj))
340       Объявляет — Index j = ju(jj);
341       Вызывает swap(ju(jj), ju(k))
342       Записывает в jr(minrow) значение convert_index<StorageIndex>(jj)
343       Записывает в jr(j) значение convert_index<StorageIndex>(k)
344       Вызывает swap(u(jj), u(k))
347     Записывает в jr(minrow) значение -1
350     Объявляет — typename FactorType::InnerIterator ki_it(m_lu, minrow);
351     Цикл с условием — while (ki_it && ki_it.index() < minrow)
351       Операция — ++ki_it
352     Вызывает eigen_internal_assert(ki_it && ki_it.col()==minrow)
353     Объявляет — Scalar fact = u(jj) / ki_it.value();
356     Если (abs(fact) <= m_droptol)
358       Операция — jj++
359       Переходит к следующей итерации — continue;
363     Операция — ++ki_it
364     Цикл — for (; ki_it; ++ki_it)
366       Объявляет — Scalar prod = fact * ki_it.value();
367       Объявляет — Index j = ki_it.index();
368       Объявляет — Index jpos = jr(j);
369       Если (jpos == -1)
371         Объявляет — Index newpos;
372         Если (j >= ii)
374           Записывает в newpos значение ii + sizeu
375           Операция — sizeu++
376           Вызывает eigen_internal_assert(sizeu<=n)
378         Иначе
380           Записывает в newpos значение sizel
381           Операция — sizel++
382           Вызывает eigen_internal_assert(sizel<=ii)
384         Записывает в ju(newpos) значение convert_index<StorageIndex>(j)
385         Записывает в u(newpos) значение -prod
386         Записывает в jr(j) значение convert_index<StorageIndex>(newpos)
388       Иначе
389         Обновляет u(jpos) операцией -= с prod
392     Записывает в u(len) значение fact
393     Записывает в ju(len) значение convert_index<StorageIndex>(minrow)
394     Операция — ++len
396     Операция — jj++
400   Цикл — for(Index k = 0; k <sizeu; k++)
400     Записывает в jr(ju(ii+k)) значение -1
405   Записывает в sizel значение len
406   Записывает в len значение (std::min)(sizel, nnzL)
407   Объявляет — typename Vector::SegmentReturnType ul(u.segment(0, sizel));
408   Объявляет — typename VectorI::SegmentReturnType jul(ju.segment(0, sizel));
409   Вызывает internal::QuickSplit(ul, jul, len)
412   Вызывает m_lu.startVec(ii)
413   Цикл — for(Index k = 0; k < len; k++)
414     Записывает в m_lu.insertBackByOuterInnerUnordered(ii,ju(k)) значение u(k)
418   Если (u(ii) == Scalar(0))
419     Записывает в u(ii) значение sqrt(m_droptol) * rownorm
420   Записывает в m_lu.insertBackByOuterInnerUnordered(ii, ii) значение u(ii)
424   Записывает в len значение 0
425   Цикл — for(Index k = 1; k < sizeu; k++)
427     Если (abs(u(ii+k)) > m_droptol * rownorm )
429       Операция — ++len
430       Записывает в u(ii + len) значение u(ii + k)
431       Записывает в ju(ii + len) значение ju(ii + k)
434   Записывает в sizeu значение len + 1
435   Записывает в len значение (std::min)(sizeu, nnzU)
436   Объявляет — typename Vector::SegmentReturnType uu(u.segment(ii+1, sizeu-1));
437   Объявляет — typename VectorI::SegmentReturnType juu(ju.segment(ii+1, sizeu-1));
438   Вызывает internal::QuickSplit(uu, juu, len)
441   Цикл — for(Index k = ii + 1; k < ii + len; k++)
442     Записывает в m_lu.insertBackByOuterInnerUnordered(ii,ju(k)) значение u(k)
444 Вызывает m_lu.finalize()
445 Вызывает m_lu.makeCompressed()
447 Записывает в m_factorizationIsOk значение true
448 Записывает в m_info значение Success
```

<a id="sym-1796911"></a>

## Eigen::internal::is_ref_compatible_impl::any_conversion::any_conversion

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 24 · prototype

```
Eigen::internal::is_ref_compatible_impl::any_conversion::any_conversion(const volatile T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796912"></a>

## Eigen::internal::is_ref_compatible_impl::any_conversion::any_conversion

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 25 · prototype

```
Eigen::internal::is_ref_compatible_impl::any_conversion::any_conversion(T &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796913"></a>

## Eigen::internal::is_ref_compatible_impl::test

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 31 · prototype

```
yes Eigen::internal::is_ref_compatible_impl::test(const Ref<const T> &,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796914"></a>

## Eigen::internal::is_ref_compatible_impl::test

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 33 · prototype

```
no Eigen::internal::is_ref_compatible_impl::test(any_conversion<T>,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1796915"></a>

## Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 63 · function

```
Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper()
```

AST · строки 63–65

```
64 Инициализирует — : m_dummy(0,0), m_matrix(m_dummy)
65 Пустое тело функции.
```

<a id="sym-1796916"></a>

## Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 68 · function

```
Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper(const InputType & mat)
```

AST · строки 68–70

```
69 Инициализирует — : m_matrix(mat)
70 Пустое тело функции.
```

<a id="sym-1796917"></a>

## Eigen::internal::generic_matrix_wrapper::matrix

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 72 · function

```
const ActualMatrixType & Eigen::internal::generic_matrix_wrapper::matrix() const
```

Границы Ctags · строки 72–75

```
74 Возвращает m_matrix
```

<a id="sym-1796918"></a>

## Eigen::internal::generic_matrix_wrapper::grab

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 78 · function

```
void Eigen::internal::generic_matrix_wrapper::grab(const EigenBase<MatrixDerived> & mat)
```

AST с фрагментами · строки 78–82

```
80 Операция — m_matrix.~Ref<const MatrixType>()
81 Операция — ::new (&m_matrix) Ref<const MatrixType>(mat.derived())
```

<a id="sym-1796919"></a>

## Eigen::internal::generic_matrix_wrapper::grab

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 84 · function

```
void Eigen::internal::generic_matrix_wrapper::grab(const Ref<const MatrixType> & mat)
```

AST с фрагментами · строки 84–91

```
86 Если (&(mat.derived()) != &m_matrix)
88   Операция — m_matrix.~Ref<const MatrixType>()
89   Операция — ::new (&m_matrix) Ref<const MatrixType>(mat)
```

<a id="sym-1796920"></a>

## Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 113 · function

```
Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper()
```

AST · строки 113–115

```
114 Инициализирует — : mp_matrix(0)
115 Пустое тело функции.
```

<a id="sym-1796921"></a>

## Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 117 · function

```
Eigen::internal::generic_matrix_wrapper::generic_matrix_wrapper(const MatrixType & mat)
```

AST · строки 117–119

```
118 Инициализирует — : mp_matrix(&mat)
119 Пустое тело функции.
```

<a id="sym-1796922"></a>

## Eigen::internal::generic_matrix_wrapper::matrix

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 121 · function

```
const ActualMatrixType & Eigen::internal::generic_matrix_wrapper::matrix() const
```

Границы Ctags · строки 121–124

```
123 Возвращает *mp_matrix
```

<a id="sym-1796923"></a>

## Eigen::internal::generic_matrix_wrapper::grab

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 126 · function

```
void Eigen::internal::generic_matrix_wrapper::grab(const MatrixType & mat)
```

AST · строки 126–129

```
128 Записывает в mp_matrix значение &mat
```

<a id="sym-1796924"></a>

## Eigen::IterativeSolverBase::IterativeSolverBase

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 166 · function

```
Eigen::IterativeSolverBase::IterativeSolverBase()
```

Передаёт управление init без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает init()
```

<a id="sym-1796925"></a>

## Eigen::IterativeSolverBase::IterativeSolverBase

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 182 · function

```
Eigen::IterativeSolverBase::IterativeSolverBase(const EigenBase<MatrixDerived> & A)
```

AST · строки 182–187

```
183 Инициализирует — : m_matrixWrapper(A.derived())
185 Вызывает init()
186 Вызывает compute(matrix())
```

<a id="sym-1796926"></a>

## Eigen::IterativeSolverBase::~IterativeSolverBase

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 189 · function

```
Eigen::IterativeSolverBase::~IterativeSolverBase()
```

AST · строки 189–189

```
189 Пустое тело функции.
```

<a id="sym-1796927"></a>

## Eigen::IterativeSolverBase::analyzePattern

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 197 · function

```
Derived & Eigen::IterativeSolverBase::analyzePattern(const EigenBase<MatrixDerived> & A)
```

Границы Ctags · строки 197–205

```
199 Вызывает grab(A.derived())
200 Вызывает m_preconditioner.analyzePattern(matrix())
201 Записывает в m_isInitialized значение true
202 Записывает в m_analysisIsOk значение true
203 Записывает в m_info значение m_preconditioner.info()
204 Возвращает derived()
```

<a id="sym-1796928"></a>

## Eigen::IterativeSolverBase::factorize

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 217 · function

```
Derived & Eigen::IterativeSolverBase::factorize(const EigenBase<MatrixDerived> & A)
```

Границы Ctags · строки 217–225

```
219 Вызывает eigen_assert(m_analysisIsOk && "You must first call analyzePattern()")
220 Вызывает grab(A.derived())
221 Вызывает m_preconditioner.factorize(matrix())
222 Записывает в m_factorizationIsOk значение true
223 Записывает в m_info значение m_preconditioner.info()
224 Возвращает derived()
```

<a id="sym-1796929"></a>

## Eigen::IterativeSolverBase::compute

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 238 · function

```
Derived & Eigen::IterativeSolverBase::compute(const EigenBase<MatrixDerived> & A)
```

Границы Ctags · строки 238–247

```
240 Вызывает grab(A.derived())
241 Вызывает m_preconditioner.compute(matrix())
242 Записывает в m_isInitialized значение true
243 Записывает в m_analysisIsOk значение true
244 Записывает в m_factorizationIsOk значение true
245 Записывает в m_info значение m_preconditioner.info()
246 Возвращает derived()
```

<a id="sym-1796930"></a>

## Eigen::IterativeSolverBase::rows

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 250 · function

```
EIGEN_CONSTEXPR Index Eigen::IterativeSolverBase::rows() const
```

Границы Ctags · строки 250–250

```
250 Возвращает matrix().rows()
```

<a id="sym-1796931"></a>

## Eigen::IterativeSolverBase::cols

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 253 · function

```
EIGEN_CONSTEXPR Index Eigen::IterativeSolverBase::cols() const
```

Границы Ctags · строки 253–253

```
253 Возвращает matrix().cols()
```

<a id="sym-1796932"></a>

## Eigen::IterativeSolverBase::tolerance

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 258 · function

```
RealScalar Eigen::IterativeSolverBase::tolerance() const
```

AST · строки 258–258

```
258 Возвращает m_tolerance
```

<a id="sym-1796933"></a>

## Eigen::IterativeSolverBase::setTolerance

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 265 · function

```
Derived & Eigen::IterativeSolverBase::setTolerance(const RealScalar & tolerance)
```

Границы Ctags · строки 265–269

```
267 Записывает в m_tolerance значение tolerance
268 Возвращает derived()
```

<a id="sym-1796934"></a>

## Eigen::IterativeSolverBase::preconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 272 · function

```
Preconditioner & Eigen::IterativeSolverBase::preconditioner()
```

Границы Ctags · строки 272–272

```
272 Возвращает m_preconditioner
```

<a id="sym-1796935"></a>

## Eigen::IterativeSolverBase::preconditioner

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 275 · function

```
const Preconditioner & Eigen::IterativeSolverBase::preconditioner() const
```

Границы Ctags · строки 275–275

```
275 Возвращает m_preconditioner
```

<a id="sym-1796936"></a>

## Eigen::IterativeSolverBase::maxIterations

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 281 · function

```
Index Eigen::IterativeSolverBase::maxIterations() const
```

AST · строки 281–284

```
283 Возвращает (m_maxIterations<0) ? 2*matrix().cols() : m_maxIterations
```

<a id="sym-1796937"></a>

## Eigen::IterativeSolverBase::setMaxIterations

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 289 · function

```
Derived & Eigen::IterativeSolverBase::setMaxIterations(Index maxIters)
```

Границы Ctags · строки 289–293

```
291 Записывает в m_maxIterations значение maxIters
292 Возвращает derived()
```

<a id="sym-1796938"></a>

## Eigen::IterativeSolverBase::iterations

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 296 · function

```
Index Eigen::IterativeSolverBase::iterations() const
```

AST · строки 296–300

```
298 Вызывает eigen_assert(m_isInitialized && "ConjugateGradient is not initialized.")
299 Возвращает m_iterations
```

<a id="sym-1796939"></a>

## Eigen::IterativeSolverBase::error

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 305 · function

```
RealScalar Eigen::IterativeSolverBase::error() const
```

AST · строки 305–309

```
307 Вызывает eigen_assert(m_isInitialized && "ConjugateGradient is not initialized.")
308 Возвращает m_error
```

<a id="sym-1796940"></a>

## Eigen::IterativeSolverBase::solveWithGuess

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 318 · function

```
const SolveWithGuess<Derived,Rhs,Guess> Eigen::IterativeSolverBase::solveWithGuess(const MatrixBase<Rhs> & b,const Guess & x0) const
```

AST · строки 318–323

```
320 Вызывает eigen_assert(m_isInitialized && "Solver is not initialized.")
321 Вызывает eigen_assert(derived().rows()==b.rows() && "solve(): invalid number of rows of the right hand side matrix b")
322 Возвращает SolveWithGuess<Derived, Rhs, Guess>(derived(), b.derived(), x0)
```

<a id="sym-1796941"></a>

## Eigen::IterativeSolverBase::info

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 326 · function

```
ComputationInfo Eigen::IterativeSolverBase::info() const
```

AST · строки 326–330

```
328 Вызывает eigen_assert(m_isInitialized && "IterativeSolverBase is not initialized.")
329 Возвращает m_info
```

<a id="sym-1796942"></a>

## Eigen::IterativeSolverBase::_solve_with_guess_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 334 · function

```
void Eigen::IterativeSolverBase::_solve_with_guess_impl(const Rhs & b,SparseMatrixBase<DestDerived> & aDest) const
```

AST · строки 334–364

```
336 Вызывает eigen_assert(rows()==b.rows())
338 Объявляет — Index rhsCols = b.cols();
339 Объявляет — Index size = b.rows();
340 Операция — DestDerived& dest(aDest.derived())
341 Операция — typedef typename DestDerived::Scalar DestScalar;
342 Объявляет — Eigen::Matrix<DestScalar,Dynamic,1> tb(size);
343 Объявляет — Eigen::Matrix<DestScalar,Dynamic,1> tx(cols());
346 Объявляет — typename DestDerived::PlainObject tmp(cols(),rhsCols);
347 Объявляет — ComputationInfo global_info = Success;
348 Цикл — for(Index k=0; k<rhsCols; ++k)
350   Записывает в tb значение b.col(k)
351   Записывает в tx значение dest.col(k)
352   Вызывает derived()._solve_vector_with_guess_impl(tb,tx)
353   Записывает в tmp.col(k) значение tx.sparseView(0)
357   Если (m_info==NumericalIssue)
358     Записывает в global_info значение NumericalIssue
359   Иначе
359     Если (m_info==NoConvergence)
360       Записывает в global_info значение NoConvergence
362 Записывает в m_info значение global_info
363 Вызывает dest.swap(tmp)
```

<a id="sym-1796943"></a>

## Eigen::IterativeSolverBase::_solve_with_guess_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 368 · function

```
internal::enable_if<Rhs::ColsAtCompileTime!=1&& DestDerived::ColsAtCompileTime!=1>::type Eigen::IterativeSolverBase::_solve_with_guess_impl(const Rhs & b,MatrixBase<DestDerived> & aDest) const
```

AST · строки 368–389

```
370 Вызывает eigen_assert(rows()==b.rows())
372 Объявляет — Index rhsCols = b.cols();
373 Операция — DestDerived& dest(aDest.derived())
374 Объявляет — ComputationInfo global_info = Success;
375 Цикл — for(Index k=0; k<rhsCols; ++k)
377   Объявляет — typename DestDerived::ColXpr xk(dest,k);
378   Объявляет — typename Rhs::ConstColXpr bk(b,k);
379   Вызывает derived()._solve_vector_with_guess_impl(bk,xk)
383   Если (m_info==NumericalIssue)
384     Записывает в global_info значение NumericalIssue
385   Иначе
385     Если (m_info==NoConvergence)
386       Записывает в global_info значение NoConvergence
388 Записывает в m_info значение global_info
```

<a id="sym-1796944"></a>

## Eigen::IterativeSolverBase::_solve_with_guess_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 393 · function

```
internal::enable_if<Rhs::ColsAtCompileTime==1||DestDerived::ColsAtCompileTime==1>::type Eigen::IterativeSolverBase::_solve_with_guess_impl(const Rhs & b,MatrixBase<DestDerived> & dest) const
```

AST · строки 393–396

```
395 Вызывает derived()._solve_vector_with_guess_impl(b,dest.derived())
```

<a id="sym-1796945"></a>

## Eigen::IterativeSolverBase::_solve_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 400 · function

```
void Eigen::IterativeSolverBase::_solve_impl(const Rhs & b,Dest & x) const
```

AST · строки 400–404

```
402 Вызывает x.setZero()
403 Вызывает derived()._solve_with_guess_impl(b,x)
```

<a id="sym-1796946"></a>

## Eigen::IterativeSolverBase::init

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 407 · function

```
void Eigen::IterativeSolverBase::init()
```

AST · строки 407–414

```
409 Записывает в m_isInitialized значение false
410 Записывает в m_analysisIsOk значение false
411 Записывает в m_factorizationIsOk значение false
412 Записывает в m_maxIterations значение -1
413 Записывает в m_tolerance значение NumTraits<Scalar>::epsilon()
```

<a id="sym-1796947"></a>

## Eigen::IterativeSolverBase::matrix

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 419 · function

```
const ActualMatrixType & Eigen::IterativeSolverBase::matrix() const
```

Возвращает результат m_matrixWrapper.matrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 419–422

```
421 Возвращает m_matrixWrapper.matrix()
```

<a id="sym-1796948"></a>

## Eigen::IterativeSolverBase::grab

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/IterativeSolverBase.h, строка 425 · function

```
void Eigen::IterativeSolverBase::grab(const InputType & A)
```

Передаёт управление m_matrixWrapper.grab с аргументами A. Сам вызов записан как отдельная инструкция.

AST · строки 425–428

```
427 Вызывает m_matrixWrapper.grab(A)
```

<a id="sym-1796949"></a>

## Eigen::internal::least_square_conjugate_gradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/LeastSquareConjugateGradient.h, строка 28 · function

```
EIGEN_DONT_INLINE void Eigen::internal::least_square_conjugate_gradient(const MatrixType & mat,const Rhs & rhs,Dest & x,const Preconditioner & precond,Index & iters,typename Dest::RealScalar & tol_error)
```

AST · строки 28–92

```
32 Объявляет — using std::sqrt;
33 Объявляет — using std::abs;
34 Операция — typedef typename Dest::RealScalar RealScalar;
35 Операция — typedef typename Dest::Scalar Scalar;
36 Операция — typedef Matrix<Scalar,Dynamic,1> VectorType;
38 Объявляет — RealScalar tol = tol_error;
39 Объявляет — Index maxIters = iters;
41 Объявляет — Index m = mat.rows(), n = mat.cols();
43 Объявляет — VectorType residual = rhs - mat * x;
44 Объявляет — VectorType normal_residual = mat.adjoint() * residual;
46 Объявляет — RealScalar rhsNorm2 = (mat.adjoint()*rhs).squaredNorm();
47 Если (rhsNorm2 == 0)
49   Вызывает x.setZero()
50   Записывает в iters значение 0
51   Записывает в tol_error значение 0
52   Завершает вызов без значения
54 Объявляет — RealScalar threshold = tol*tol*rhsNorm2;
55 Объявляет — RealScalar residualNorm2 = normal_residual.squaredNorm();
56 Если (residualNorm2 < threshold)
58   Записывает в iters значение 0
59   Записывает в tol_error значение sqrt(residualNorm2 / rhsNorm2)
60   Завершает вызов без значения
63 Объявляет — VectorType p(n);
64 Записывает в p значение precond.solve(normal_residual)
66 Объявляет — VectorType z(n), tmp(m);
67 Объявляет — RealScalar absNew = numext::real(normal_residual.dot(p));
68 Объявляет — Index i = 0;
69 Цикл с условием — while(i < maxIters)
71   Записывает в tmp.noalias() значение mat * p
73   Объявляет — Scalar alpha = absNew / tmp.squaredNorm();
74   Обновляет x операцией += с alpha * p
75   Обновляет residual операцией -= с alpha * tmp
76   Записывает в normal_residual значение mat.adjoint() * residual
78   Записывает в residualNorm2 значение normal_residual.squaredNorm()
79   Если (residualNorm2 < threshold)
80     Выходит из ближайшего цикла или switch — break;
82   Записывает в z значение precond.solve(normal_residual)
84   Объявляет — RealScalar absOld = absNew;
85   Записывает в absNew значение numext::real(normal_residual.dot(z))
86   Объявляет — RealScalar beta = absNew / absOld;
87   Записывает в p значение z + beta * p
88   Операция — i++
90 Записывает в tol_error значение sqrt(residualNorm2 / rhsNorm2)
91 Записывает в iters значение i
```

<a id="sym-1796950"></a>

## Eigen::LeastSquaresConjugateGradient::LeastSquaresConjugateGradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/LeastSquareConjugateGradient.h, строка 166 · function

```
Eigen::LeastSquaresConjugateGradient::LeastSquaresConjugateGradient()
```

AST · строки 166–166

```
166 Инициализирует — : Base()
166 Пустое тело функции.
```

<a id="sym-1796951"></a>

## Eigen::LeastSquaresConjugateGradient::LeastSquaresConjugateGradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/LeastSquareConjugateGradient.h, строка 179 · function

```
Eigen::LeastSquaresConjugateGradient::LeastSquaresConjugateGradient(const EigenBase<MatrixDerived> & A)
```

AST · строки 179–179

```
179 Инициализирует — : Base(A.derived())
179 Пустое тело функции.
```

<a id="sym-1796952"></a>

## Eigen::LeastSquaresConjugateGradient::~LeastSquaresConjugateGradient

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/LeastSquareConjugateGradient.h, строка 181 · function

```
Eigen::LeastSquaresConjugateGradient::~LeastSquaresConjugateGradient()
```

AST · строки 181–181

```
181 Пустое тело функции.
```

<a id="sym-1796953"></a>

## Eigen::LeastSquaresConjugateGradient::_solve_vector_with_guess_impl

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/LeastSquareConjugateGradient.h, строка 185 · function

```
void Eigen::LeastSquaresConjugateGradient::_solve_vector_with_guess_impl(const Rhs & b,Dest & x) const
```

AST · строки 185–192

```
187 Записывает в m_iterations значение Base::maxIterations()
188 Записывает в m_error значение Base::m_tolerance
190 Вызывает internal::least_square_conjugate_gradient(matrix(), b, x, Base::m_preconditioner, m_iterations, m_error)
191 Записывает в m_info значение m_error <= Base::m_tolerance ? Success : NoConvergence
```

<a id="sym-1796954"></a>

## Eigen::SolveWithGuess::SolveWithGuess

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 49 · function

```
Eigen::SolveWithGuess::SolveWithGuess(const Decomposition & dec,const RhsType & rhs,const GuessType & guess)
```

AST · строки 49–51

```
50 Инициализирует — : m_dec(dec), m_rhs(rhs), m_guess(guess)
51 Пустое тело функции.
```

<a id="sym-1796955"></a>

## Eigen::SolveWithGuess::rows

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 54 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::SolveWithGuess::rows() const
```

Возвращает результат m_dec.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 54–54

```
54 Возвращает m_dec.cols()
```

<a id="sym-1796956"></a>

## Eigen::SolveWithGuess::cols

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 56 · function

```
EIGEN_DEVICE_FUNC EIGEN_CONSTEXPR Index Eigen::SolveWithGuess::cols() const
```

Возвращает результат m_rhs.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 56–56

```
56 Возвращает m_rhs.cols()
```

<a id="sym-1796957"></a>

## Eigen::SolveWithGuess::dec

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 58 · function

```
EIGEN_DEVICE_FUNC const Decomposition & Eigen::SolveWithGuess::dec() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_dec
```

<a id="sym-1796958"></a>

## Eigen::SolveWithGuess::rhs

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 59 · function

```
EIGEN_DEVICE_FUNC const RhsType & Eigen::SolveWithGuess::rhs() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_rhs
```

<a id="sym-1796959"></a>

## Eigen::SolveWithGuess::guess

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 60 · function

```
EIGEN_DEVICE_FUNC const GuessType & Eigen::SolveWithGuess::guess() const
```

Границы Ctags · строки 60–60

```
60 Возвращает m_guess
```

<a id="sym-1796960"></a>

## Eigen::SolveWithGuess::coeff

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 68 · prototype

```
Scalar Eigen::SolveWithGuess::coeff(Index row,Index col) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796961"></a>

## Eigen::SolveWithGuess::coeff

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 69 · prototype

```
Scalar Eigen::SolveWithGuess::coeff(Index i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1796962"></a>

## Eigen::internal::evaluator::evaluator

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 83 · function

```
Eigen::internal::evaluator::evaluator(const SolveType & solve)
```

AST · строки 83–89

```
84 Инициализирует — : m_result(solve.rows(), solve.cols())
86 Операция — ::new (static_cast<Base*>(this)) Base(m_result)
87 Записывает в m_result значение solve.guess()
88 Вызывает solve.dec()._solve_with_guess_impl(solve.rhs(), m_result)
```

<a id="sym-1796963"></a>

## Eigen::internal::Assignment::run

Source/ThirdParty/Eigen/Eigen/src/IterativeLinearSolvers/SolveWithGuess.h, строка 101 · function

```
void Eigen::internal::Assignment::run(DstXprType & dst,const SrcXprType & src,const internal::assign_op<Scalar,Scalar> &)
```

AST · строки 101–110

```
103 Объявляет — Index dstRows = src.rows();
104 Объявляет — Index dstCols = src.cols();
105 Если ((dst.rows()!=dstRows) || (dst.cols()!=dstCols))
106   Вызывает dst.resize(dstRows, dstCols)
108 Записывает в dst значение src.guess()
109 Вызывает src.dec()._solve_with_guess_impl(src.rhs(), dst/*, src.guess()*/)
```

<a id="sym-1796964"></a>

## Eigen::JacobiRotation::JacobiRotation

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 41 · function

```
EIGEN_DEVICE_FUNC Eigen::JacobiRotation::JacobiRotation()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1796965"></a>

## Eigen::JacobiRotation::JacobiRotation

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 45 · function

```
EIGEN_DEVICE_FUNC Eigen::JacobiRotation::JacobiRotation(const Scalar & c,const Scalar & s)
```

AST · строки 45–45

```
45 Инициализирует — : m_c(c), m_s(s)
45 Пустое тело функции.
```

<a id="sym-1796966"></a>

## Eigen::JacobiRotation::c

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 47 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::JacobiRotation::c()
```

Границы Ctags · строки 47–47

```
47 Возвращает m_c
```

<a id="sym-1796967"></a>

## Eigen::JacobiRotation::c

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 48 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::JacobiRotation::c() const
```

AST · строки 48–48

```
48 Возвращает m_c
```

<a id="sym-1796968"></a>

## Eigen::JacobiRotation::s

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 49 · function

```
EIGEN_DEVICE_FUNC Scalar & Eigen::JacobiRotation::s()
```

Границы Ctags · строки 49–49

```
49 Возвращает m_s
```

<a id="sym-1796969"></a>

## Eigen::JacobiRotation::s

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 50 · function

```
EIGEN_DEVICE_FUNC Scalar Eigen::JacobiRotation::s() const
```

AST · строки 50–50

```
50 Возвращает m_s
```

<a id="sym-1796970"></a>

## Eigen::JacobiRotation::operator *

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 54 · function

```
EIGEN_DEVICE_FUNC JacobiRotation Eigen::JacobiRotation::operator *(const JacobiRotation & other)
```

AST · строки 54–59

```
56 Объявляет — using numext::conj;
57 Возвращает JacobiRotation(m_c * other.m_c - conj(m_s) * other.m_s, conj(m_c * conj(other.m_s) + conj(m_s) * conj(other.m_c)))
```

<a id="sym-1796971"></a>

## Eigen::JacobiRotation::transpose

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 63 · function

```
EIGEN_DEVICE_FUNC JacobiRotation Eigen::JacobiRotation::transpose() const
```

AST · строки 63–63

```
63 Объявляет — using numext::conj;
63 Возвращает JacobiRotation(m_c, -conj(m_s))
```

<a id="sym-1796972"></a>

## Eigen::JacobiRotation::adjoint

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 67 · function

```
EIGEN_DEVICE_FUNC JacobiRotation Eigen::JacobiRotation::adjoint() const
```

AST · строки 67–67

```
67 Объявляет — using numext::conj;
67 Возвращает JacobiRotation(conj(m_c), -m_s)
```

<a id="sym-1796973"></a>

## Eigen::JacobiRotation::makeJacobi

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 71 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::JacobiRotation::makeJacobi(const MatrixBase<Derived> &,Index p,Index q)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796979)

<a id="sym-1796974"></a>

## Eigen::JacobiRotation::makeJacobi

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 73 · prototype

```
EIGEN_DEVICE_FUNC bool Eigen::JacobiRotation::makeJacobi(const RealScalar & x,const Scalar & y,const RealScalar & z)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796978)

<a id="sym-1796975"></a>

## Eigen::JacobiRotation::makeGivens

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 76 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::JacobiRotation::makeGivens(const Scalar & p,const Scalar & q,Scalar * r=0)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796980)

<a id="sym-1796976"></a>

## Eigen::JacobiRotation::makeGivens

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 80 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::JacobiRotation::makeGivens(const Scalar & p,const Scalar & q,Scalar * r,internal::true_type)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796981)

<a id="sym-1796977"></a>

## Eigen::JacobiRotation::makeGivens

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 82 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::JacobiRotation::makeGivens(const Scalar & p,const Scalar & q,Scalar * r,internal::false_type)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796982)

<a id="sym-1796978"></a>

## Eigen::JacobiRotation::makeJacobi

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 94 · function

```
EIGEN_DEVICE_FUNC bool Eigen::JacobiRotation::makeJacobi(const RealScalar & x,const Scalar & y,const RealScalar & z)
```

AST · строки 94–125

```
96 Объявляет — using std::sqrt;
97 Объявляет — using std::abs;
99 Объявляет — RealScalar deno = RealScalar(2)*abs(y);
100 Если (deno < (std::numeric_limits<RealScalar>::min)())
102   Записывает в m_c значение Scalar(1)
103   Записывает в m_s значение Scalar(0)
104   Возвращает false
106 Иначе
108   Объявляет — RealScalar tau = (x-z)/deno;
109   Объявляет — RealScalar w = sqrt(numext::abs2(tau) + RealScalar(1));
110   Объявляет — RealScalar t;
111   Если (tau>RealScalar(0))
113     Записывает в t значение RealScalar(1) / (tau + w)
115   Иначе
117     Записывает в t значение RealScalar(1) / (tau - w)
119   Объявляет — RealScalar sign_t = t > RealScalar(0) ? RealScalar(1) : RealScalar(-1);
120   Объявляет — RealScalar n = RealScalar(1) / sqrt(numext::abs2(t)+RealScalar(1));
121   Записывает в m_s значение - sign_t * (numext::conj(y) / abs(y)) * abs(t) * n
122   Записывает в m_c значение n
123   Возвращает true
```

<a id="sym-1796979"></a>

## Eigen::JacobiRotation::makeJacobi

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 139 · function

```
EIGEN_DEVICE_FUNC bool Eigen::JacobiRotation::makeJacobi(const MatrixBase<Derived> & m,Index p,Index q)
```

AST · строки 139–142

```
141 Возвращает makeJacobi(numext::real(m.coeff(p,p)), m.coeff(p,q), numext::real(m.coeff(q,q)))
```

<a id="sym-1796980"></a>

## Eigen::JacobiRotation::makeGivens

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 162 · function

```
EIGEN_DEVICE_FUNC void Eigen::JacobiRotation::makeGivens(const Scalar & p,const Scalar & q,Scalar * r)
```

AST с фрагментами · строки 162–165

```
164 Фрагмент с неоднозначным синтаксисом — makeGivens(p, q, r, typename internal::conditional<NumTraits<Scalar>::IsComplex, internal::true_type, internal::false_type>::type())
164 Операция — ;
```

<a id="sym-1796981"></a>

## Eigen::JacobiRotation::makeGivens

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 171 · function

```
EIGEN_DEVICE_FUNC void Eigen::JacobiRotation::makeGivens(const Scalar & p,const Scalar & q,Scalar * r,internal::true_type)
```

AST · строки 171–226

```
173 Объявляет — using std::sqrt;
174 Объявляет — using std::abs;
175 Объявляет — using numext::conj;
177 Если (q==Scalar(0))
179   Записывает в m_c значение numext::real(p)<0 ? Scalar(-1) : Scalar(1)
180   Записывает в m_s значение 0
181   Если (r)
181     Записывает в *r значение m_c * p
183 Иначе
183   Если (p==Scalar(0))
185     Записывает в m_c значение 0
186     Записывает в m_s значение -q/abs(q)
187     Если (r)
187       Записывает в *r значение abs(q)
189   Иначе
191     Объявляет — RealScalar p1 = numext::norm1(p);
192     Объявляет — RealScalar q1 = numext::norm1(q);
193     Если (p1>=q1)
195       Объявляет — Scalar ps = p / p1;
196       Объявляет — RealScalar p2 = numext::abs2(ps);
197       Объявляет — Scalar qs = q / p1;
198       Объявляет — RealScalar q2 = numext::abs2(qs);
200       Объявляет — RealScalar u = sqrt(RealScalar(1) + q2/p2);
201       Если (numext::real(p)<RealScalar(0))
202         Записывает в u значение -u
204       Записывает в m_c значение Scalar(1)/u
205       Записывает в m_s значение -qs*conj(ps)*(m_c/p2)
206       Если (r)
206         Записывает в *r значение p * u
208     Иначе
210       Объявляет — Scalar ps = p / q1;
211       Объявляет — RealScalar p2 = numext::abs2(ps);
212       Объявляет — Scalar qs = q / q1;
213       Объявляет — RealScalar q2 = numext::abs2(qs);
215       Объявляет — RealScalar u = q1 * sqrt(p2 + q2);
216       Если (numext::real(p)<RealScalar(0))
217         Записывает в u значение -u
219       Записывает в p1 значение abs(p)
220       Записывает в ps значение p/p1
221       Записывает в m_c значение p1/u
222       Записывает в m_s значение -conj(ps) * (q/u)
223       Если (r)
223         Записывает в *r значение ps * u
```

<a id="sym-1796982"></a>

## Eigen::JacobiRotation::makeGivens

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 231 · function

```
EIGEN_DEVICE_FUNC void Eigen::JacobiRotation::makeGivens(const Scalar & p,const Scalar & q,Scalar * r,internal::false_type)
```

AST · строки 231–268

```
233 Объявляет — using std::sqrt;
234 Объявляет — using std::abs;
235 Если (q==Scalar(0))
237   Записывает в m_c значение p<Scalar(0) ? Scalar(-1) : Scalar(1)
238   Записывает в m_s значение Scalar(0)
239   Если (r)
239     Записывает в *r значение abs(p)
241 Иначе
241   Если (p==Scalar(0))
243     Записывает в m_c значение Scalar(0)
244     Записывает в m_s значение q<Scalar(0) ? Scalar(1) : Scalar(-1)
245     Если (r)
245       Записывает в *r значение abs(q)
247   Иначе
247     Если (abs(p) > abs(q))
249       Объявляет — Scalar t = q/p;
250       Объявляет — Scalar u = sqrt(Scalar(1) + numext::abs2(t));
251       Если (p<Scalar(0))
252         Записывает в u значение -u
253       Записывает в m_c значение Scalar(1)/u
254       Записывает в m_s значение -t * m_c
255       Если (r)
255         Записывает в *r значение p * u
257     Иначе
259       Объявляет — Scalar t = p/q;
260       Объявляет — Scalar u = sqrt(Scalar(1) + numext::abs2(t));
261       Если (q<Scalar(0))
262         Записывает в u значение -u
263       Записывает в m_s значение -Scalar(1)/u
264       Записывает в m_c значение -t * m_s
265       Если (r)
265         Записывает в *r значение q * u
```

<a id="sym-1796983"></a>

## Eigen::internal::apply_rotation_in_the_plane

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 283 · prototype

```
EIGEN_DEVICE_FUNC void Eigen::internal::apply_rotation_in_the_plane(DenseBase<VectorX> & xpr_x,DenseBase<VectorY> & xpr_y,const JacobiRotation<OtherScalar> & j)
```

[Разбор связанной реализации](symbols-1797.md#sym-1796988)

<a id="sym-1796984"></a>

## Eigen::MatrixBase::applyOnTheLeft

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 295 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyOnTheLeft(Index p,Index q,const JacobiRotation<OtherScalar> & j)
```

AST · строки 295–300

```
297 Объявляет — RowXpr x(this->row(p));
298 Объявляет — RowXpr y(this->row(q));
299 Вызывает internal::apply_rotation_in_the_plane(x, y, j)
```

<a id="sym-1796985"></a>

## Eigen::MatrixBase::applyOnTheRight

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 311 · function

```
EIGEN_DEVICE_FUNC void Eigen::MatrixBase::applyOnTheRight(Index p,Index q,const JacobiRotation<OtherScalar> & j)
```

AST · строки 311–316

```
313 Объявляет — ColXpr x(this->col(p));
314 Объявляет — ColXpr y(this->col(q));
315 Вызывает internal::apply_rotation_in_the_plane(x, y, j.transpose())
```

<a id="sym-1796986"></a>

## Eigen::internal::apply_rotation_in_the_plane_selector::run

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 325 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::apply_rotation_in_the_plane_selector::run(Scalar * x,Index incrx,Scalar * y,Index incry,Index size,OtherScalar c,OtherScalar s)
```

AST · строки 325–336

```
327 Цикл — for(Index i=0; i<size; ++i)
329   Объявляет — Scalar xi = *x;
330   Объявляет — Scalar yi = *y;
331   Записывает в *x значение c * xi + numext::conj(s) * yi
332   Записывает в *y значение -s * xi + numext::conj(c) * yi
333   Обновляет x операцией += с incrx
334   Обновляет y операцией += с incry
```

<a id="sym-1796987"></a>

## Eigen::internal::apply_rotation_in_the_plane_selector::run

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 343 · function

```
void Eigen::internal::apply_rotation_in_the_plane_selector::run(Scalar * x,Index incrx,Scalar * y,Index incry,Index size,OtherScalar c,OtherScalar s)
```

AST с фрагментами · строки 343–448

```
345 Операция — enum { PacketSize = packet_traits<Scalar>::size, OtherPacketSize = packet_traits<OtherScalar>::size }
349 Операция — typedef typename packet_traits<Scalar>::type Packet;
350 Операция — typedef typename packet_traits<OtherScalar>::type OtherPacket;
353 Если (SizeAtCompileTime == Dynamic && ((incrx==1 && incry==1) || PacketSize == 1))
356   Операция — enum { Peeling = 2 }
358   Объявляет — Index alignedStart = internal::first_default_aligned(y, size);
359   Объявляет — Index alignedEnd = alignedStart + ((size-alignedStart)/PacketSize)*PacketSize;
361   Объявляет — const OtherPacket pc = pset1<OtherPacket>(c);
362   Объявляет — const OtherPacket ps = pset1<OtherPacket>(s);
363   Объявляет — conj_helper<OtherPacket,Packet,NumTraits<OtherScalar>::IsComplex,false> pcj;
364   Объявляет — conj_helper<OtherPacket,Packet,false,false> pm;
366   Цикл — for(Index i=0; i<alignedStart; ++i)
368     Объявляет — Scalar xi = x[i];
369     Объявляет — Scalar yi = y[i];
370     Записывает в x[i] значение c * xi + numext::conj(s) * yi
371     Записывает в y[i] значение -s * xi + numext::conj(c) * yi
374   Операция — Scalar* EIGEN_RESTRICT px = x + alignedStart
375   Операция — Scalar* EIGEN_RESTRICT py = y + alignedStart
377   Если (internal::first_default_aligned(x, size)==alignedStart)
379     Цикл — for(Index i=alignedStart; i<alignedEnd; i+=PacketSize)
381       Объявляет — Packet xi = pload<Packet>(px);
382       Объявляет — Packet yi = pload<Packet>(py);
383       Вызывает pstore(px, padd(pm.pmul(pc,xi),pcj.pmul(ps,yi)))
384       Вызывает pstore(py, psub(pcj.pmul(pc,yi),pm.pmul(ps,xi)))
385       Обновляет px операцией += с PacketSize
386       Обновляет py операцией += с PacketSize
389   Иначе
391     Объявляет — Index peelingEnd = alignedStart + ((size-alignedStart)/(Peeling*PacketSize))*(Peeling*PacketSize);
392     Цикл — for(Index i=alignedStart; i<peelingEnd; i+=Peeling*PacketSize)
394       Объявляет — Packet xi = ploadu<Packet>(px);
395       Объявляет — Packet xi1 = ploadu<Packet>(px+PacketSize);
396       Объявляет — Packet yi = pload <Packet>(py);
397       Объявляет — Packet yi1 = pload <Packet>(py+PacketSize);
398       Вызывает pstoreu(px, padd(pm.pmul(pc,xi),pcj.pmul(ps,yi)))
399       Вызывает pstoreu(px+PacketSize, padd(pm.pmul(pc,xi1),pcj.pmul(ps,yi1)))
400       Вызывает pstore (py, psub(pcj.pmul(pc,yi),pm.pmul(ps,xi)))
401       Вызывает pstore (py+PacketSize, psub(pcj.pmul(pc,yi1),pm.pmul(ps,xi1)))
402       Обновляет px операцией += с Peeling*PacketSize
403       Обновляет py операцией += с Peeling*PacketSize
405     Если (alignedEnd!=peelingEnd)
407       Объявляет — Packet xi = ploadu<Packet>(x+peelingEnd);
408       Объявляет — Packet yi = pload <Packet>(y+peelingEnd);
409       Вызывает pstoreu(x+peelingEnd, padd(pm.pmul(pc,xi),pcj.pmul(ps,yi)))
410       Вызывает pstore (y+peelingEnd, psub(pcj.pmul(pc,yi),pm.pmul(ps,xi)))
414   Цикл — for(Index i=alignedEnd; i<size; ++i)
416     Объявляет — Scalar xi = x[i];
417     Объявляет — Scalar yi = y[i];
418     Записывает в x[i] значение c * xi + numext::conj(s) * yi
419     Записывает в y[i] значение -s * xi + numext::conj(c) * yi
424 Иначе
424   Если (SizeAtCompileTime != Dynamic && MinAlignment>0)
426     Объявляет — const OtherPacket pc = pset1<OtherPacket>(c);
427     Объявляет — const OtherPacket ps = pset1<OtherPacket>(s);
428     Объявляет — conj_helper<OtherPacket,Packet,NumTraits<OtherPacket>::IsComplex,false> pcj;
429     Объявляет — conj_helper<OtherPacket,Packet,false,false> pm;
430     Операция — Scalar* EIGEN_RESTRICT px = x
431     Операция — Scalar* EIGEN_RESTRICT py = y
432     Цикл — for(Index i=0; i<size; i+=PacketSize)
434       Объявляет — Packet xi = pload<Packet>(px);
435       Объявляет — Packet yi = pload<Packet>(py);
436       Вызывает pstore(px, padd(pm.pmul(pc,xi),pcj.pmul(ps,yi)))
437       Вызывает pstore(py, psub(pcj.pmul(pc,yi),pm.pmul(ps,xi)))
438       Обновляет px операцией += с PacketSize
439       Обновляет py операцией += с PacketSize
444   Иначе
446     Вызывает apply_rotation_in_the_plane_selector<Scalar,OtherScalar,SizeAtCompileTime,MinAlignment,false>::run(x,incrx,y,incry,size,c,s)
```

<a id="sym-1796988"></a>

## Eigen::internal::apply_rotation_in_the_plane

Source/ThirdParty/Eigen/Eigen/src/Jacobi/Jacobi.h, строка 453 · function

```
EIGEN_DEVICE_FUNC void Eigen::internal::apply_rotation_in_the_plane(DenseBase<VectorX> & xpr_x,DenseBase<VectorY> & xpr_y,const JacobiRotation<OtherScalar> & j)
```

AST с фрагментами · строки 453–477

```
455 Операция — typedef typename VectorX::Scalar Scalar;
456 Объявляет — const bool Vectorizable = (int(VectorX::Flags) & int(VectorY::Flags) & PacketAccessBit) && (int(packet_traits<Scalar>::size) == int(packet_traits<OtherScalar>::size));
459 Вызывает eigen_assert(xpr_x.size() == xpr_y.size())
460 Объявляет — Index size = xpr_x.size();
461 Объявляет — Index incrx = xpr_x.derived().innerStride();
462 Объявляет — Index incry = xpr_y.derived().innerStride();
464 Операция — Scalar* EIGEN_RESTRICT x = &xpr_x.derived().coeffRef(0)
465 Операция — Scalar* EIGEN_RESTRICT y = &xpr_y.derived().coeffRef(0)
467 Объявляет — OtherScalar c = j.c();
468 Объявляет — OtherScalar s = j.s();
469 Если (c==OtherScalar(1) && s==OtherScalar(0))
470   Завершает вызов без значения
472 Вызывает apply_rotation_in_the_plane_selector< Scalar,OtherScalar, VectorX::SizeAtCompileTime, EIGEN_PLAIN_ENUM_MIN(evaluator<VectorX>::Alignment, evaluator<VectorY>::Alignment), Vectorizable>::run(x,incrx,y,incry,size,c,s)
```

<a id="sym-1796989"></a>

## Eigen::klu_solve

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 34 · function

```
int Eigen::klu_solve(klu_symbolic * Symbolic,klu_numeric * Numeric,Index ldim,Index nrhs,double B[],klu_common * Common,double)
```

AST · строки 34–36

```
35 Возвращает klu_solve(Symbolic, Numeric, internal::convert_index<int>(ldim), internal::convert_index<int>(nrhs), B, Common)
```

<a id="sym-1796990"></a>

## Eigen::klu_solve

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 38 · function

```
int Eigen::klu_solve(klu_symbolic * Symbolic,klu_numeric * Numeric,Index ldim,Index nrhs,std::complex<double> B[],klu_common * Common,std::complex<double>)
```

AST · строки 38–40

```
39 Возвращает klu_z_solve(Symbolic, Numeric, internal::convert_index<int>(ldim), internal::convert_index<int>(nrhs), &numext::real_ref(B[0]), Common)
```

<a id="sym-1796991"></a>

## Eigen::klu_tsolve

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 42 · function

```
int Eigen::klu_tsolve(klu_symbolic * Symbolic,klu_numeric * Numeric,Index ldim,Index nrhs,double B[],klu_common * Common,double)
```

AST · строки 42–44

```
43 Возвращает klu_tsolve(Symbolic, Numeric, internal::convert_index<int>(ldim), internal::convert_index<int>(nrhs), B, Common)
```

<a id="sym-1796992"></a>

## Eigen::klu_tsolve

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 46 · function

```
int Eigen::klu_tsolve(klu_symbolic * Symbolic,klu_numeric * Numeric,Index ldim,Index nrhs,std::complex<double> B[],klu_common * Common,std::complex<double>)
```

AST · строки 46–48

```
47 Возвращает klu_z_tsolve(Symbolic, Numeric, internal::convert_index<int>(ldim), internal::convert_index<int>(nrhs), &numext::real_ref(B[0]), 0, Common)
```

<a id="sym-1796993"></a>

## Eigen::klu_factor

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 50 · function

```
klu_numeric * Eigen::klu_factor(int Ap[],int Ai[],double Ax[],klu_symbolic * Symbolic,klu_common * Common,double)
```

Возвращает результат klu_factor с аргументами Ap, Ai, Ax, Symbolic, Common. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–52

```
51 Возвращает klu_factor(Ap, Ai, Ax, Symbolic, Common)
```

<a id="sym-1796994"></a>

## Eigen::klu_factor

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 54 · function

```
klu_numeric * Eigen::klu_factor(int Ap[],int Ai[],std::complex<double> Ax[],klu_symbolic * Symbolic,klu_common * Common,std::complex<double>)
```

AST · строки 54–56

```
55 Возвращает klu_z_factor(Ap, Ai, &numext::real_ref(Ax[0]), Symbolic, Common)
```

<a id="sym-1796995"></a>

## Eigen::KLU::KLU

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 84 · function

```
Eigen::KLU::KLU()
```

AST · строки 84–88

```
85 Инициализирует — : m_dummy(0,0), mp_matrix(m_dummy)
87 Вызывает init()
```

<a id="sym-1796996"></a>

## Eigen::KLU::KLU

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 91 · function

```
Eigen::KLU::KLU(const InputMatrixType & matrix)
```

AST · строки 91–96

```
92 Инициализирует — : mp_matrix(matrix)
94 Вызывает init()
95 Вызывает compute(matrix)
```

<a id="sym-1796997"></a>

## Eigen::KLU::~KLU

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 98 · function

```
Eigen::KLU::~KLU()
```

AST · строки 98–102

```
100 Если (m_symbolic)
100   Вызывает klu_free_symbolic(&m_symbolic,&m_common)
101 Если (m_numeric)
101   Вызывает klu_free_numeric(&m_numeric,&m_common)
```

<a id="sym-1796998"></a>

## Eigen::KLU::rows

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 104 · function

```
EIGEN_CONSTEXPR Index Eigen::KLU::rows() const
```

Возвращает результат mp_matrix.rows без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 104–104

```
104 Возвращает mp_matrix.rows()
```

<a id="sym-1796999"></a>

## Eigen::KLU::cols

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 105 · function

```
EIGEN_CONSTEXPR Index Eigen::KLU::cols() const
```

Возвращает результат mp_matrix.cols без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 105–105

```
105 Возвращает mp_matrix.cols()
```

<a id="sym-1797000"></a>

## Eigen::KLU::info

Source/ThirdParty/Eigen/Eigen/src/KLUSupport/KLUSupport.h, строка 112 · function

```
ComputationInfo Eigen::KLU::info() const
```

AST · строки 112–116

```
114 Вызывает eigen_assert(m_isInitialized && "Decomposition is not initialized.")
115 Возвращает m_info
```

